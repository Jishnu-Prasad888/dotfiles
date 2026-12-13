//! cosmic-focus <app_id> [command...]
//! Focus (and unminimize) the first window whose app_id matches on COSMIC.
//! If none exists and a command is given, run it. Exit 0 if focused/launched, 1 otherwise.

use cosmic_protocols::toplevel_info::v1::client::{zcosmic_toplevel_handle_v1, zcosmic_toplevel_info_v1};
use cosmic_protocols::toplevel_management::v1::client::zcosmic_toplevel_manager_v1;
use wayland_client::{
    Connection, Dispatch, QueueHandle, event_created_child,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_registry, wl_seat},
};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{
    ext_foreign_toplevel_handle_v1::{self, ExtForeignToplevelHandleV1},
    ext_foreign_toplevel_list_v1::{self, ExtForeignToplevelListV1},
};

#[derive(Default)]
struct State {
    toplevels: Vec<(ExtForeignToplevelHandleV1, Option<String>)>,
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<ExtForeignToplevelListV1, ()> for State {
    fn event(s: &mut Self, _: &ExtForeignToplevelListV1, ev: ext_foreign_toplevel_list_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let ext_foreign_toplevel_list_v1::Event::Toplevel { toplevel } = ev {
            s.toplevels.push((toplevel, None));
        }
    }
    event_created_child!(State, ExtForeignToplevelListV1, [
        ext_foreign_toplevel_list_v1::EVT_TOPLEVEL_OPCODE => (ExtForeignToplevelHandleV1, ()),
    ]);
}

impl Dispatch<ExtForeignToplevelHandleV1, ()> for State {
    fn event(s: &mut Self, h: &ExtForeignToplevelHandleV1, ev: ext_foreign_toplevel_handle_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let ext_foreign_toplevel_handle_v1::Event::AppId { app_id } = ev {
            if let Some(t) = s.toplevels.iter_mut().find(|(t, _)| t == h) {
                t.1 = Some(app_id);
            }
        }
    }
}

macro_rules! ignore {
    ($($t:ty),*) => {$(
        impl Dispatch<$t, ()> for State {
            fn event(_: &mut Self, _: &$t, _: <$t as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
        }
    )*};
}
ignore!(
    zcosmic_toplevel_info_v1::ZcosmicToplevelInfoV1,
    zcosmic_toplevel_handle_v1::ZcosmicToplevelHandleV1,
    zcosmic_toplevel_manager_v1::ZcosmicToplevelManagerV1,
    wl_seat::WlSeat
);

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(app_id) = args.first().cloned() else {
        eprintln!("usage: cosmic-focus <app_id> [command...]");
        std::process::exit(2);
    };
    if std::env::var_os("COSMIC_FOCUS_LIST").is_some() {
        let _ = list();
        return;
    }
    if focus(&app_id).unwrap_or_else(|e| {
        eprintln!("cosmic-focus: {e}");
        false
    }) {
        return;
    }
    if args.len() > 1 {
        match std::process::Command::new(&args[1]).args(&args[2..]).spawn() {
            Ok(_) => return,
            Err(e) => eprintln!("cosmic-focus: failed to launch {}: {e}", args[1]),
        }
    }
    std::process::exit(1);
}

fn collect() -> Result<(Connection, wayland_client::EventQueue<State>, wayland_client::globals::GlobalList, State), Box<dyn std::error::Error>> {
    let conn = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<State>(&conn)?;
    let qh = queue.handle();
    let _list: ExtForeignToplevelListV1 = globals.bind(&qh, 1..=1, ())?;
    let mut state = State::default();
    queue.roundtrip(&mut state)?;
    queue.roundtrip(&mut state)?;
    Ok((conn, queue, globals, state))
}

fn list() -> Result<(), Box<dyn std::error::Error>> {
    let (_, _, _, state) = collect()?;
    for (_, id) in &state.toplevels {
        println!("{}", id.as_deref().unwrap_or("?"));
    }
    Ok(())
}

fn focus(app_id: &str) -> Result<bool, Box<dyn std::error::Error>> {
    let (_conn, mut queue, globals, mut state) = collect()?;
    let qh = queue.handle();
    let Some(ext) = state.toplevels.iter().find(|(_, id)| id.as_deref() == Some(app_id)).map(|(t, _)| t.clone()) else {
        return Ok(false);
    };
    let info: zcosmic_toplevel_info_v1::ZcosmicToplevelInfoV1 = globals.bind(&qh, 2..=3, ())?;
    let mgr: zcosmic_toplevel_manager_v1::ZcosmicToplevelManagerV1 = globals.bind(&qh, 1..=4, ())?;
    let seat: wl_seat::WlSeat = globals.bind(&qh, 1..=1, ())?;
    let handle = info.get_cosmic_toplevel(&ext, &qh, ());
    mgr.unset_minimized(&handle);
    mgr.activate(&handle, &seat);
    queue.roundtrip(&mut state)?;
    Ok(true)
}
