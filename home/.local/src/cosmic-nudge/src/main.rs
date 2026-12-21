//! cosmic-nudge left|right|up|down [pixels]
//! cosmic-nudge restore
//!
//! Moves the focused floating window a small step on COSMIC. The compositor has no
//! request for that, so a virtual mouse does a tiny Super+drag. The first call starts
//! a background process that keeps the virtual mouse ready for the next ones.
//!
//! While the arrow key stays down the window keeps gliding, if `cosmic-nudge-held` is
//! installed to tell when the key is let go. Without it, every press is a single step.

mod uinput;

use cosmic_protocols::toplevel_info::v1::client::{
    zcosmic_toplevel_handle_v1::{self, State as WindowState, ZcosmicToplevelHandleV1},
    zcosmic_toplevel_info_v1::ZcosmicToplevelInfoV1,
};
use cosmic_protocols::toplevel_management::v1::client::zcosmic_toplevel_manager_v1::ZcosmicToplevelManagerV1;
use std::error::Error;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread::sleep;
use std::time::{Duration, Instant};
use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy, QueueHandle, event_created_child,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_output::WlOutput, wl_registry},
};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{
    ext_foreign_toplevel_handle_v1::{self, ExtForeignToplevelHandleV1},
    ext_foreign_toplevel_list_v1::{self, ExtForeignToplevelListV1},
};
use wayland_protocols::xdg::xdg_output::zv1::client::{
    zxdg_output_manager_v1::ZxdgOutputManagerV1,
    zxdg_output_v1::{self, ZxdgOutputV1},
};

const STEP: i32 = 40;
/// Dragging closer than this to a screen edge would make COSMIC snap the window.
const EDGE: i32 = 48;
/// Most height that panels take up.
const PANELS: i32 = 120;
/// Presses that waited longer than this are dropped instead of moving the window late.
const STALE: Duration = Duration::from_millis(250);

/// How long a key must stay down before the window starts to glide.
const HOLD: Duration = Duration::from_millis(250);
/// Pause after a drag.
const SETTLE: Duration = Duration::from_millis(40);
/// Pause between the moves of a glide, each a quarter of a step.
const FRAME: Duration = Duration::from_millis(16);
const HELD: &str = "/usr/local/bin/cosmic-nudge-held";

struct Press {
    at: Instant,
    dx: i32,
    dy: i32,
}

/// The helper that runs for as long as the keys are held.
struct Hold(Option<Child>);

impl Hold {
    fn new(press: &Press) -> Self {
        let key = match (press.dx.signum(), press.dy.signum()) {
            (-1, _) => "left",
            (1, _) => "right",
            (_, -1) => "up",
            (_, 1) => "down",
            _ => return Self(None),
        };
        let child = Command::new(HELD)
            .arg(key)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn();
        Self(child.ok())
    }

    fn active(&mut self) -> bool {
        self.0
            .as_mut()
            .is_some_and(|child| matches!(child.try_wait(), Ok(None)))
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        if let Some(child) = &mut self.0 {
            // It may be setgid, but it still runs as this user, so this is allowed.
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

struct Window {
    ext: ExtForeignToplevelHandleV1,
    cosmic: ZcosmicToplevelHandleV1,
    states: Vec<u32>,
    /// Display, x, y, width, height; relative to the display.
    place: Option<(WlOutput, i32, i32, i32, i32)>,
}

struct State {
    info: ZcosmicToplevelInfoV1,
    windows: Vec<Window>,
    displays: Vec<(u32, WlOutput, ZxdgOutputV1, (i32, i32))>,
    outputs: ZxdgOutputManagerV1,
}

impl State {
    fn add_display(&mut self, name: u32, registry: &wl_registry::WlRegistry, qh: &QueueHandle<Self>) {
        let output: WlOutput = registry.bind(name, 1, qh, ());
        let xdg = self.outputs.get_xdg_output(&output, qh, ());
        self.displays.push((name, output, xdg, (0, 0)));
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        s: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        match event {
            wl_registry::Event::Global { name, interface, .. }
                if interface == WlOutput::interface().name =>
            {
                s.add_display(name, registry, qh);
            }
            wl_registry::Event::GlobalRemove { name } => s.displays.retain(|d| {
                if d.0 == name {
                    d.2.destroy();
                }
                d.0 != name
            }),
            _ => {}
        }
    }
}

impl Dispatch<ZxdgOutputV1, ()> for State {
    fn event(
        s: &mut Self,
        xdg: &ZxdgOutputV1,
        event: zxdg_output_v1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zxdg_output_v1::Event::LogicalSize { width, height } = event
            && let Some(display) = s.displays.iter_mut().find(|d| d.2 == *xdg)
        {
            display.3 = (width, height);
        }
    }
}

impl Dispatch<ExtForeignToplevelListV1, ()> for State {
    fn event(
        s: &mut Self,
        _: &ExtForeignToplevelListV1,
        event: ext_foreign_toplevel_list_v1::Event,
        (): &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let ext_foreign_toplevel_list_v1::Event::Toplevel { toplevel } = event {
            let cosmic = s.info.get_cosmic_toplevel(&toplevel, qh, ());
            s.windows.push(Window {
                ext: toplevel,
                cosmic,
                states: Vec::new(),
                place: None,
            });
        }
    }
    event_created_child!(State, ExtForeignToplevelListV1, [
        ext_foreign_toplevel_list_v1::EVT_TOPLEVEL_OPCODE => (ExtForeignToplevelHandleV1, ()),
    ]);
}

impl Dispatch<ExtForeignToplevelHandleV1, ()> for State {
    fn event(
        s: &mut Self,
        handle: &ExtForeignToplevelHandleV1,
        event: ext_foreign_toplevel_handle_v1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let ext_foreign_toplevel_handle_v1::Event::Closed = event {
            s.windows.retain(|w| {
                if w.ext == *handle {
                    w.cosmic.destroy();
                    w.ext.destroy();
                }
                w.ext != *handle
            });
        }
    }
}

impl Dispatch<ZcosmicToplevelHandleV1, ()> for State {
    fn event(
        s: &mut Self,
        handle: &ZcosmicToplevelHandleV1,
        event: zcosmic_toplevel_handle_v1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Some(window) = s.windows.iter_mut().find(|w| w.cosmic == *handle) else {
            return;
        };
        match event {
            zcosmic_toplevel_handle_v1::Event::State { state } => {
                window.states = state
                    .chunks_exact(4)
                    .map(|b| u32::from_ne_bytes([b[0], b[1], b[2], b[3]]))
                    .collect();
            }
            zcosmic_toplevel_handle_v1::Event::Geometry {
                output,
                x,
                y,
                width,
                height,
            } => window.place = Some((output, x, y, width, height)),
            _ => {}
        }
    }
}

macro_rules! ignore {
    ($($t:ty),*) => {$(
        impl Dispatch<$t, ()> for State {
            fn event(_: &mut Self, _: &$t, _: <$t as Proxy>::Event, (): &(), _: &Connection, _: &QueueHandle<Self>) {}
        }
    )*};
}
ignore!(ZcosmicToplevelInfoV1, ZxdgOutputManagerV1, WlOutput, ZcosmicToplevelManagerV1);

/// Where to grab a window that spans `start..start + len` on a display `size` long, and
/// where to drop it, keeping both on the window and away from the screen edges.
fn grab(start: i32, len: i32, size: i32, by: i32) -> Option<(i32, i32)> {
    let low = start.max(EDGE).max(EDGE - by);
    let high = (start + len - 1).min(size - EDGE).min(size - EDGE - by);
    (low <= high).then(|| {
        let from = (start + len / 2).clamp(low, high);
        (from, from + by)
    })
}

/// Whether a window covers the whole display, apart from panels. COSMIC does not mark
/// all of those as maximized, and dragging one would shrink it.
fn fills(width: i32, height: i32, display: (i32, i32)) -> bool {
    width >= display.0 - 8 && height >= display.1 - PANELS
}

/// The focused window's place and its display's size, if it is one that may be moved.
fn target(state: &mut State) -> Option<([&mut i32; 2], [i32; 2], [i32; 2])> {
    let window = state
        .windows
        .iter_mut()
        .find(|w| w.states.contains(&(WindowState::Activated as u32)))?;
    let fixed = [
        WindowState::Maximized,
        WindowState::Fullscreen,
        WindowState::Minimized,
    ];
    if fixed.iter().any(|s| window.states.contains(&(*s as u32))) {
        return None;
    }
    let (output, x, y, width, height) = window.place.as_mut()?;
    let size = state.displays.iter().find(|d| d.1 == *output)?.3;
    (!fills(*width, *height, size)).then_some(([x, y], [*width, *height], [size.0, size.1]))
}

/// Holds our own Super and the left button while `drag` moves the pointer. With Super it
/// is a window drag and never a click in the app, even if the real key is let go.
fn dragging(
    input: &mut uinput::Input,
    from: [i32; 2],
    size: [i32; 2],
    drag: impl FnOnce(&mut uinput::Input) -> std::io::Result<()>,
) -> std::io::Result<()> {
    input.super_key(true)?;
    input.point(from.into(), size.into())?;
    sleep(Duration::from_millis(8));
    input.button(true)?;
    sleep(Duration::from_millis(16));
    let moved = drag(input);
    sleep(Duration::from_millis(16));
    input.button(false)?;
    sleep(Duration::from_millis(4));
    input.super_key(false)?;
    // A drag that starts before COSMIC is done with this one would be ignored.
    sleep(SETTLE);
    moved
}

/// Moves the focused window one step.
fn nudge(state: &mut State, input: &mut uinput::Input, by: [i32; 2]) -> std::io::Result<()> {
    let Some((place, len, size)) = target(state) else {
        return Ok(());
    };
    let (Some((from_x, to_x)), Some((from_y, to_y))) = (
        grab(*place[0], len[0], size[0], by[0]),
        grab(*place[1], len[1], size[1], by[1]),
    ) else {
        return Ok(());
    };
    dragging(input, [from_x, from_y], size, |input| {
        input.point((to_x, to_y), size.into())
    })?;
    // COSMIC reports new positions with a delay; quick presses need them sooner.
    *place[0] += by[0];
    *place[1] += by[1];
    Ok(())
}

/// Where to grab a window for a glide, and how far it can go: from its far end, so that
/// the pointer has the most room before it reaches the edge of the screen.
fn runway(start: i32, len: i32, size: i32, direction: i32) -> Option<(i32, i32)> {
    let margin = (len / 4).min(24);
    let low = (start + margin).max(EDGE);
    let high = (start + len - 1 - margin).min(size - EDGE);
    (low <= high).then(|| match direction {
        1 => (low, size - EDGE - low),
        -1 => (high, high - EDGE),
        _ => ((start + len / 2).clamp(low, high), 0),
    })
}

/// Moves the focused window in one smooth drag until the key is let go, another one is
/// pressed or the edge of the screen is reached.
fn glide(
    state: &mut State,
    input: &mut uinput::Input,
    by: [i32; 2],
    hold: &mut Hold,
    presses: &Receiver<Press>,
) -> Result<Option<Press>, Box<dyn Error>> {
    let Some((place, len, size)) = target(state) else {
        return Ok(None);
    };
    let way = by.map(i32::signum);
    let axis = usize::from(way[0] == 0);
    let (Some((from_x, room_x)), Some((from_y, room_y))) = (
        runway(*place[0], len[0], size[0], way[0]),
        runway(*place[1], len[1], size[1], way[1]),
    ) else {
        return Ok(None);
    };
    let room = [room_x, room_y][axis];
    let speed = (by[axis].abs() / 4).max(1);
    let mut gone = 0;
    let mut next = None;
    if room == 0 {
        return Ok(None);
    }
    dragging(input, [from_x, from_y], size, |input| {
        while gone < room && hold.active() {
            gone = (gone + speed).min(room);
            input.point(
                (from_x + way[0] * gone, from_y + way[1] * gone),
                size.into(),
            )?;
            if let Ok(press) = presses.recv_timeout(FRAME) {
                next = Some(press);
                break;
            }
        }
        Ok(())
    })?;
    *place[axis] += way[axis] * gone;
    Ok(next)
}

/// Handles one press and returns the next one if it came in meanwhile.
fn press(
    queue: &mut EventQueue<State>,
    state: &mut State,
    input: &mut uinput::Input,
    press: &Press,
    presses: &Receiver<Press>,
) -> Result<Option<Press>, Box<dyn Error>> {
    queue.roundtrip(state)?;
    queue.roundtrip(state)?;
    if press.at.elapsed() >= STALE || target(state).is_none() {
        return Ok(None);
    }
    let by = [press.dx, press.dy];
    let mut hold = Hold::new(press);
    nudge(state, input, by)?;
    while hold.active() {
        if press.at.elapsed() >= HOLD {
            queue.roundtrip(state)?;
            queue.roundtrip(state)?;
            return glide(state, input, by, &mut hold, presses);
        }
        if let Ok(next) = presses.recv_timeout(Duration::from_millis(10)) {
            return Ok(Some(next));
        }
    }
    Ok(None)
}

fn serve(listener: &UnixListener) -> Result<(), Box<dyn Error>> {
    let conn = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<State>(&conn)?;
    let qh = queue.handle();
    let mut state = State {
        info: globals.bind(&qh, 2..=3, ())?,
        outputs: globals.bind(&qh, 1..=3, ())?,
        windows: Vec::new(),
        displays: Vec::new(),
    };
    for global in globals.contents().clone_list() {
        if global.interface == WlOutput::interface().name {
            state.add_display(global.name, globals.registry(), &qh);
        }
    }
    let _list: ExtForeignToplevelListV1 = globals.bind(&qh, 1..=1, ())?;
    let mut input = uinput::Input::new()?;
    // COSMIC needs a moment to pick up new input devices.
    sleep(Duration::from_millis(400));
    queue.roundtrip(&mut state)?;

    // Read Wayland events as they come, so that they never pile up between presses.
    let (tx, rx) = channel();
    let listener = listener.try_clone()?;
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut buf = [0; 8];
            let mut stream = stream;
            let _ = stream.set_read_timeout(Some(Duration::from_millis(100)));
            if stream.read_exact(&mut buf).is_ok() {
                let dx = i32::from_ne_bytes([buf[0], buf[1], buf[2], buf[3]]);
                let dy = i32::from_ne_bytes([buf[4], buf[5], buf[6], buf[7]]);
                if tx.send(Press { at: Instant::now(), dx, dy }).is_err() {
                    return;
                }
            }
        }
    });
    loop {
        match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(first) => {
                let mut next = Some(first);
                while let Some(now) = next {
                    next = press(&mut queue, &mut state, &mut input, &now, &rx)?;
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                queue.roundtrip(&mut state)?;
            }
            Err(err) => return Err(err.into()),
        }
    }
}

fn socket() -> std::io::Result<PathBuf> {
    // Only this user can reach the runtime folder.
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(|dir| PathBuf::from(dir).join("cosmic-nudge.sock"))
        .ok_or_else(|| std::io::Error::other("XDG_RUNTIME_DIR is not set"))
}

fn daemon() -> Result<(), Box<dyn Error>> {
    let path = socket()?;
    if UnixStream::connect(&path).is_ok() {
        return Ok(()); // already running
    }
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path)?;
    let result = serve(&listener);
    let _ = std::fs::remove_file(&path);
    result
}

fn send(dx: i32, dy: i32) -> std::io::Result<()> {
    let mut message = [0; 8];
    message[..4].copy_from_slice(&dx.to_ne_bytes());
    message[4..].copy_from_slice(&dy.to_ne_bytes());
    let path = socket()?;
    let mut started = false;
    for _ in 0..50 {
        match UnixStream::connect(&path) {
            Ok(mut stream) => return stream.write_all(&message),
            Err(err) if started && err.kind() == ErrorKind::PermissionDenied => return Err(err),
            Err(_) if !started => {
                started = true;
                Command::new(std::env::current_exe()?)
                    .arg("--daemon")
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .process_group(0)
                    .spawn()?;
            }
            Err(_) => {}
        }
        sleep(Duration::from_millis(20));
    }
    Err(std::io::Error::other("the background process did not start"))
}

/// Gives the focused window back the size it had before it was maximized. Windows that
/// are not maximized are left alone, unlike with COSMIC's maximize toggle.
fn restore() -> Result<(), Box<dyn Error>> {
    let conn = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<State>(&conn)?;
    let qh = queue.handle();
    let mut state = State {
        info: globals.bind(&qh, 2..=3, ())?,
        outputs: globals.bind(&qh, 1..=3, ())?,
        windows: Vec::new(),
        displays: Vec::new(),
    };
    let manager: ZcosmicToplevelManagerV1 = globals.bind(&qh, 1..=4, ())?;
    let _list: ExtForeignToplevelListV1 = globals.bind(&qh, 1..=1, ())?;
    // COSMIC sends window details on its next update, not in reply to the request.
    let start = Instant::now();
    queue.roundtrip(&mut state)?;
    let focused = |state: &State| {
        let active = WindowState::Activated as u32;
        state.windows.iter().any(|w| w.states.contains(&active))
    };
    while !focused(&state) && start.elapsed() < STALE * 2 {
        sleep(Duration::from_millis(10));
        queue.roundtrip(&mut state)?;
    }
    let has = |w: &Window, s: WindowState| w.states.contains(&(s as u32));
    if let Some(window) = state
        .windows
        .iter()
        .find(|w| has(w, WindowState::Activated) && has(w, WindowState::Maximized))
    {
        manager.unset_maximized(&window.cosmic);
        queue.roundtrip(&mut state)?;
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let step = args.get(1).map_or(Some(STEP), |s| s.parse().ok());
    let result = match (args.first().map(String::as_str), step) {
        (Some("--daemon"), _) => daemon(),
        (Some("restore"), _) => restore(),
        (Some("left"), Some(n)) => send(-n, 0).map_err(Into::into),
        (Some("right"), Some(n)) => send(n, 0).map_err(Into::into),
        (Some("up"), Some(n)) => send(0, -n).map_err(Into::into),
        (Some("down"), Some(n)) => send(0, n).map_err(Into::into),
        _ => {
            eprintln!("usage: cosmic-nudge left|right|up|down [pixels] | restore");
            std::process::exit(2);
        }
    };
    if let Err(err) = result {
        eprintln!("cosmic-nudge: {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_filling_windows_stay_put() {
        assert!(fills(1920, 1048, (1920, 1080)));
        assert!(fills(1920, 1080, (1920, 1080)));
        assert!(!fills(1280, 793, (1920, 1080)));
        assert!(!fills(960, 1048, (1920, 1080)));
    }

    #[test]
    fn grabs_stay_on_the_window_and_off_the_edges() {
        for len in [100, 500, 1900] {
            for start in -len..1920 {
                for by in [-40, 40] {
                    if let Some((from, to)) = grab(start, len, 1920, by) {
                        assert_eq!(to - from, by);
                        assert!((start..start + len).contains(&from));
                        assert!((EDGE..=1920 - EDGE).contains(&from));
                        assert!((EDGE..=1920 - EDGE).contains(&to));
                    }
                }
            }
        }
    }

    #[test]
    fn glides_start_on_the_window_and_end_off_the_edges() {
        for len in [100, 500, 1900] {
            for start in -len..1920 {
                for way in [-1, 1] {
                    if let Some((from, room)) = runway(start, len, 1920, way) {
                        assert!((start..start + len).contains(&from));
                        assert!(room >= 0);
                        assert!((EDGE..=1920 - EDGE).contains(&(from + way * room)));
                        let end = start + way * room;
                        assert!(grab(end, len, 1920, -way * 40).is_some());
                    }
                }
            }
        }
    }

    #[test]
    fn a_window_at_the_edge_can_always_come_back() {
        for by in [40, -40] {
            let mut start = 700;
            while grab(start, 500, 1920, by).is_some() {
                start += by;
            }
            assert!(start < 1920 && start + 500 > 0);
            assert!(grab(start, 500, 1920, -by).is_some());
        }
    }
}
