// SPDX-License-Identifier: GPL-3.0-only
// Adapted from cosmic-app-list in pop-os/cosmic-applets, Copyright 2023 System76.
//! Tracks open windows, captures pictures of them and activates them.

use std::os::fd::AsFd;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

use cosmic::cctk::cosmic_protocols::toplevel_management::v1::client::zcosmic_toplevel_manager_v1;
use cosmic::cctk::screencopy::{
    CaptureFrame, CaptureOptions, CaptureSession, CaptureSource, FailureReason, Formats,
    Frame, Rect, ScreencopyFrameData, ScreencopyFrameDataExt, ScreencopyHandler, ScreencopySessionData,
    ScreencopySessionDataExt, ScreencopyState,
};
use cosmic::cctk::sctk::{
    self,
    output::{OutputHandler, OutputState},
    reexports::{calloop, calloop_wayland_source::WaylandSource},
    registry::{ProvidesRegistryState, RegistryState},
    seat::{Capability, SeatHandler, SeatState},
    shm::{Shm, ShmHandler},
};
use cosmic::cctk::toplevel_info::{ToplevelInfo, ToplevelInfoHandler, ToplevelInfoState};
use cosmic::cctk::toplevel_management::{ToplevelManagerHandler, ToplevelManagerState};
use cosmic::cctk::wayland_client::{
    Connection, Dispatch, QueueHandle, WEnum,
    globals::registry_queue_init,
    protocol::{wl_buffer, wl_output, wl_seat::WlSeat, wl_shm, wl_shm::WlShm, wl_shm_pool},
};
use cosmic::cctk::wayland_protocols::ext::foreign_toplevel_list::v1::client::ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1 as Handle;
use cosmic::cctk::workspace::{WorkspaceHandler, WorkspaceState};
use cosmic::cctk::{self};
use cosmic::iced::{Subscription, core::Bytes, stream};
use futures::channel::mpsc::{UnboundedSender, unbounded};
use futures::{SinkExt, StreamExt};

/// Time between two pictures of a window that is changing.
const MIN_INTERVAL: Duration = Duration::from_millis(500);
/// Windows that stand still are checked less and less often, down to this.
const MAX_INTERVAL: Duration = Duration::from_secs(1);
/// Give up on windows that do not produce a first picture.
const FIRST_FRAME: Duration = Duration::from_secs(1);

#[derive(Clone, Debug)]
pub enum Update {
    Init(calloop::channel::Sender<Request>),
    Window(Box<ToplevelInfo>),
    Closed(Handle),
    Picture(Handle, u32, u32, Bytes),
}

#[derive(Clone, Debug)]
pub enum Request {
    /// Keep sending pictures of these windows, scaled to fit the given size.
    Watch(Vec<Handle>, (f32, f32)),
    StopWatching,
    Activate(Handle),
    /// Ask the window to close, as its own close button would.
    Close(Handle),
}

pub fn subscription() -> Subscription<Update> {
    Subscription::run_with("alttab-wayland", |_| {
        stream::channel(
            50,
            |mut output: futures::channel::mpsc::Sender<Update>| async move {
                let (req_tx, req_rx) = calloop::channel::channel();
                let (tx, mut rx) = unbounded();
                std::thread::spawn(move || {
                    if let Err(err) = run(tx, req_rx) {
                        tracing::error!("wayland thread failed: {err}");
                    }
                    // Without this thread the switcher is useless; the next
                    // shortcut press starts a fresh process.
                    std::process::exit(1);
                });
                _ = output.send(Update::Init(req_tx)).await;
                while let Some(update) = rx.next().await {
                    _ = output.send(update).await;
                }
                futures::future::pending::<()>().await;
            },
        )
    })
}

struct AppData {
    exit: bool,
    tx: UnboundedSender<Update>,
    conn: Connection,
    qh: QueueHandle<Self>,
    output_state: OutputState,
    workspace_state: WorkspaceState,
    toplevel_info_state: ToplevelInfoState,
    toplevel_manager_state: ToplevelManagerState,
    screencopy_state: ScreencopyState,
    registry_state: RegistryState,
    seat_state: SeatState,
    shm_state: Shm,
    watched: Vec<Arc<Session>>,
}

impl AppData {
    fn send_window(&self, handle: &Handle) {
        if let Some(info) = self.toplevel_info_state.info(handle) {
            let _ = self
                .tx
                .unbounded_send(Update::Window(Box::new(info.clone())));
        }
    }

    fn activate(&self, handle: &Handle) {
        let toplevel = self
            .toplevel_info_state
            .info(handle)
            .and_then(|info| info.cosmic_toplevel.clone());
        if let (Some(toplevel), Some(seat)) = (toplevel, self.seat_state.seats().next()) {
            self.toplevel_manager_state
                .manager
                .activate(&toplevel, &seat);
        }
    }

    fn close(&self, handle: &Handle) {
        if let Some(toplevel) = self
            .toplevel_info_state
            .info(handle)
            .and_then(|info| info.cosmic_toplevel.clone())
        {
            self.toplevel_manager_state.manager.close(&toplevel);
        }
    }

    /// Highest scale of the connected displays, so that pictures stay sharp.
    fn scale(&self) -> f32 {
        self.output_state
            .outputs()
            .filter_map(|output| {
                let info = self.output_state.info(&output)?;
                let mode = info.modes.iter().find(|mode| mode.current)?;
                let (w, h) = info.logical_size?;
                // The longest side is the same however the display is rotated.
                Some(mode.dimensions.0.max(mode.dimensions.1) as f32 / w.max(h).max(1) as f32)
            })
            .fold(1.0, f32::max)
    }

    fn watch(&mut self, windows: Vec<Handle>, fit: (f32, f32)) {
        self.stop_watching();
        let scale = self.scale();
        for handle in windows {
            let session = Arc::new(Session::default());
            let Ok(capture_session) = self.screencopy_state.capturer().create_session(
                &CaptureSource::Toplevel(handle.clone()),
                CaptureOptions::empty(),
                &self.qh,
                SessionData {
                    session: session.clone(),
                    session_data: ScreencopySessionData::default(),
                },
            ) else {
                continue;
            };
            self.watched.push(session.clone());
            let tx = self.tx.clone();
            let capture = Capture {
                qh: self.qh.clone(),
                conn: self.conn.clone(),
                wl_shm: self.shm_state.wl_shm().clone(),
                fit: (fit.0 * scale, fit.1 * scale),
            };
            std::thread::spawn(move || {
                capture.watch(&session, &capture_session, |w, h, pixels| {
                    tx.unbounded_send(Update::Picture(handle.clone(), w, h, pixels))
                        .is_ok()
                });
                drop(capture_session);
                let _ = capture.conn.flush();
            });
        }
        let _ = self.conn.flush();
    }

    fn stop_watching(&mut self) {
        for session in self.watched.drain(..) {
            session.update(|data| data.stopped = true);
        }
    }
}

impl OutputHandler for AppData {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
}

impl WorkspaceHandler for AppData {
    fn workspace_state(&mut self) -> &mut WorkspaceState {
        &mut self.workspace_state
    }
    fn done(&mut self) {}
}

impl ProvidesRegistryState for AppData {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }
    sctk::registry_handlers!();
}

impl SeatHandler for AppData {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat_state
    }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat) {}
    fn new_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat, _: Capability) {}
    fn remove_capability(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: WlSeat,
        _: Capability,
    ) {
    }
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat) {}
}

impl ToplevelManagerHandler for AppData {
    fn toplevel_manager_state(&mut self) -> &mut ToplevelManagerState {
        &mut self.toplevel_manager_state
    }
    fn capabilities(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: Vec<WEnum<zcosmic_toplevel_manager_v1::ZcosmicToplelevelManagementCapabilitiesV1>>,
    ) {
    }
}

impl ToplevelInfoHandler for AppData {
    fn toplevel_info_state(&mut self) -> &mut ToplevelInfoState {
        &mut self.toplevel_info_state
    }
    fn new_toplevel(&mut self, _: &Connection, _: &QueueHandle<Self>, handle: &Handle) {
        self.send_window(handle);
    }
    fn update_toplevel(&mut self, _: &Connection, _: &QueueHandle<Self>, handle: &Handle) {
        self.send_window(handle);
    }
    fn toplevel_closed(&mut self, _: &Connection, _: &QueueHandle<Self>, handle: &Handle) {
        let _ = self.tx.unbounded_send(Update::Closed(handle.clone()));
    }
}

impl ShmHandler for AppData {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm_state
    }
}

#[derive(Default)]
struct SessionInner {
    formats: Option<Formats>,
    res: Option<Result<(), WEnum<FailureReason>>>,
    stopped: bool,
}

#[derive(Default)]
struct Session {
    condvar: Condvar,
    inner: Mutex<SessionInner>,
}

impl Session {
    fn of(session: &CaptureSession) -> Option<&Self> {
        Some(&session.data::<SessionData>()?.session)
    }
    fn update<F: FnOnce(&mut SessionInner)>(&self, f: F) {
        f(&mut self.inner.lock().unwrap());
        self.condvar.notify_all();
    }
    /// Waits while `f` holds. `None` once the session is stopped or time runs out.
    fn wait<F: FnMut(&SessionInner) -> bool>(
        &self,
        limit: Option<Duration>,
        mut f: F,
    ) -> Option<MutexGuard<'_, SessionInner>> {
        let inner = self.inner.lock().unwrap();
        let running = |data: &mut SessionInner| !data.stopped && f(data);
        let inner = if let Some(limit) = limit {
            let (inner, timeout) = self
                .condvar
                .wait_timeout_while(inner, limit, running)
                .unwrap();
            if timeout.timed_out() {
                return None;
            }
            inner
        } else {
            self.condvar.wait_while(inner, running).unwrap()
        };
        (!inner.stopped).then_some(inner)
    }

    /// Sleeps, but returns `None` at once when the session is stopped.
    fn pause(&self, time: Duration) -> Option<()> {
        let inner = self.inner.lock().unwrap();
        let (inner, _) = self
            .condvar
            .wait_timeout_while(inner, time, |data| !data.stopped)
            .unwrap();
        (!inner.stopped).then_some(())
    }
}

#[derive(Default)]
struct SessionData {
    session: Arc<Session>,
    session_data: ScreencopySessionData,
}

impl ScreencopySessionDataExt for SessionData {
    fn screencopy_session_data(&self) -> &ScreencopySessionData {
        &self.session_data
    }
}

struct FrameData {
    frame_data: ScreencopyFrameData,
    session: CaptureSession,
}

impl ScreencopyFrameDataExt for FrameData {
    fn screencopy_frame_data(&self) -> &ScreencopyFrameData {
        &self.frame_data
    }
}

impl ScreencopyHandler for AppData {
    fn screencopy_state(&mut self) -> &mut ScreencopyState {
        &mut self.screencopy_state
    }
    fn init_done(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        session: &CaptureSession,
        formats: &Formats,
    ) {
        if let Some(s) = Session::of(session) {
            s.update(|data| data.formats = Some(formats.clone()));
        }
    }
    fn ready(&mut self, _: &Connection, _: &QueueHandle<Self>, frame: &CaptureFrame, _: Frame) {
        if let Some(s) = frame
            .data::<FrameData>()
            .and_then(|d| Session::of(&d.session))
        {
            s.update(|data| data.res = Some(Ok(())));
        }
    }
    fn failed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        frame: &CaptureFrame,
        reason: WEnum<FailureReason>,
    ) {
        if let Some(s) = frame
            .data::<FrameData>()
            .and_then(|d| Session::of(&d.session))
        {
            s.update(|data| data.res = Some(Err(reason)));
        }
    }
    fn stopped(&mut self, _: &Connection, _: &QueueHandle<Self>, session: &CaptureSession) {
        if let Some(s) = Session::of(session) {
            s.update(|data| data.stopped = true);
        }
    }
}

impl Dispatch<wl_shm_pool::WlShmPool, ()> for AppData {
    fn event(
        _: &mut Self,
        _: &wl_shm_pool::WlShmPool,
        _: wl_shm_pool::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_buffer::WlBuffer, ()> for AppData {
    fn event(
        _: &mut Self,
        _: &wl_buffer::WlBuffer,
        _: wl_buffer::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

struct Capture {
    qh: QueueHandle<AppData>,
    conn: Connection,
    wl_shm: WlShm,
    /// Pictures are scaled down to fit this box.
    fit: (f32, f32),
}

/// Shared memory the compositor draws a window into.
struct Frames {
    pool: wl_shm_pool::WlShmPool,
    buffer: wl_buffer::WlBuffer,
    map: memmap2::Mmap,
    width: u32,
    height: u32,
    fresh: bool,
}

impl Drop for Frames {
    fn drop(&mut self) {
        self.buffer.destroy();
        self.pool.destroy();
    }
}

impl Capture {
    fn frames(&self, formats: &Formats) -> Option<Frames> {
        let (width, height) = formats.buffer_size;
        if width == 0 || height == 0 || !formats.shm_formats.contains(&wl_shm::Format::Abgr8888) {
            return None;
        }
        let fd = rustix::fs::memfd_create(c"alttab-preview", rustix::fs::MemfdFlags::CLOEXEC).ok()?;
        let len = width.checked_mul(height)?.checked_mul(4)?;
        rustix::fs::ftruncate(&fd, len.into()).ok()?;
        // SAFETY: the memfd is private to this process and the compositor, and
        // is only read between frames.
        let map = unsafe { memmap2::Mmap::map(&fd).ok()? };
        let pool = self
            .wl_shm
            .create_pool(fd.as_fd(), i32::try_from(len).ok()?, &self.qh, ());
        let buffer = pool.create_buffer(
            0,
            width as i32,
            height as i32,
            width as i32 * 4,
            wl_shm::Format::Abgr8888,
            &self.qh,
            (),
        );
        Some(Frames {
            pool,
            buffer,
            map,
            width,
            height,
            fresh: true,
        })
    }

    /// Sends a picture of the window now and again whenever it changes, until stopped.
    /// The compositor may send frames without any change, so identical pictures are
    /// dropped here; only real changes cause a redraw.
    fn watch(
        &self,
        session: &Session,
        capture_session: &CaptureSession,
        mut send: impl FnMut(u32, u32, Bytes) -> bool,
    ) -> Option<()> {
        let mut frames: Option<Frames> = None;
        let mut last = Bytes::new();
        let mut interval = MIN_INTERVAL;
        loop {
            // New formats arrive at the start and when the window is resized.
            let formats = session
                .wait(frames.is_none().then_some(FIRST_FRAME), |data| {
                    frames.is_none() && data.formats.is_none()
                })?
                .formats
                .take();
            if let Some(formats) = formats {
                frames = Some(self.frames(&formats)?);
            }
            let buf = frames.as_mut()?;
            let damage = [Rect {
                x: 0,
                y: 0,
                width: buf.width as i32,
                height: buf.height as i32,
            }];
            capture_session.capture(
                &buf.buffer,
                // The buffer already holds the previous frame after the first one.
                if buf.fresh { &damage } else { &[] },
                &self.qh,
                FrameData {
                    frame_data: ScreencopyFrameData::default(),
                    session: capture_session.clone(),
                },
            );
            self.conn.flush().ok()?;
            let res = session
                .wait(buf.fresh.then_some(FIRST_FRAME), |data| data.res.is_none())?
                .res
                .take()?;
            if res.is_err() {
                // Most likely resized: start over with the new size.
                frames = None;
                continue;
            }
            buf.fresh = false;
            let (w, h, pixels) = shrink(&buf.map, buf.width, buf.height, self.fit);
            if pixels == last {
                interval = (interval * 2).min(MAX_INTERVAL);
            } else {
                last = Bytes::from(pixels);
                interval = MIN_INTERVAL;
                if !send(w, h, last.clone()) {
                    return None;
                }
            }
            session.pause(interval)?;
        }
    }
}

/// Averages blocks of pixels so the picture fits the box. Never enlarges.
fn shrink(src: &[u8], width: u32, height: u32, fit: (f32, f32)) -> (u32, u32, Vec<u8>) {
    let scale = (fit.0 / width as f32).min(fit.1 / height as f32).min(1.0);
    let w = ((width as f32 * scale).round() as u32).max(1);
    let h = ((height as f32 * scale).round() as u32).max(1);
    if (w, h) == (width, height) {
        return (w, h, src.to_vec());
    }
    let edge = |i: u32, from: u32, to: u32| (u64::from(i) * u64::from(from) / u64::from(to)) as usize;
    let columns: Vec<(usize, usize)> = (0..w)
        .map(|x| {
            let start = edge(x, width, w);
            (start, edge(x + 1, width, w).max(start + 1) - start)
        })
        .collect();
    let stride = width as usize * 4;
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    let mut sums = vec![[0u32; 4]; w as usize];
    for y in 0..h {
        let top = edge(y, height, h);
        let bottom = edge(y + 1, height, h).max(top + 1);
        sums.fill([0; 4]);
        for line in src[top * stride..bottom * stride].chunks_exact(stride) {
            let mut rest = line;
            for (sum, &(_, n)) in sums.iter_mut().zip(&columns) {
                let (block, tail) = rest.split_at(n * 4);
                rest = tail;
                for px in block.chunks_exact(4) {
                    for c in 0..4 {
                        sum[c] += u32::from(px[c]);
                    }
                }
            }
        }
        for (sum, &(_, n)) in sums.iter().zip(&columns) {
            let count = (n * (bottom - top)) as u32;
            out.extend(sum.map(|c| ((c + count / 2) / count) as u8));
        }
    }
    (w, h, out)
}

fn run(tx: UnboundedSender<Update>, rx: calloop::channel::Channel<Request>) -> anyhow::Result<()> {
    let conn = Connection::connect_to_env()?;
    let (globals, event_queue) = registry_queue_init(&conn)?;
    let mut event_loop = calloop::EventLoop::<AppData>::try_new()?;
    let qh = event_queue.handle();
    let handle = event_loop.handle();
    WaylandSource::new(conn.clone(), event_queue)
        .insert(handle.clone())
        .map_err(|err| err.error)?;
    handle
        .insert_source(rx, |event, (), state| match event {
            calloop::channel::Event::Msg(Request::Watch(windows, fit)) => state.watch(windows, fit),
            calloop::channel::Event::Msg(Request::StopWatching) => state.stop_watching(),
            calloop::channel::Event::Msg(Request::Activate(h)) => state.activate(&h),
            calloop::channel::Event::Msg(Request::Close(h)) => state.close(&h),
            calloop::channel::Event::Closed => state.exit = true,
        })
        .map_err(|err| anyhow::anyhow!("{err}"))?;

    let registry_state = RegistryState::new(&globals);
    let mut data = AppData {
        exit: false,
        tx,
        conn,
        output_state: OutputState::new(&globals, &qh),
        workspace_state: WorkspaceState::new(&registry_state, &qh),
        toplevel_info_state: ToplevelInfoState::new(&registry_state, &qh),
        toplevel_manager_state: ToplevelManagerState::new(&registry_state, &qh),
        screencopy_state: ScreencopyState::new(&globals, &qh),
        registry_state,
        seat_state: SeatState::new(&globals, &qh),
        shm_state: Shm::bind(&globals, &qh)?,
        watched: Vec::new(),
        qh,
    };
    while !data.exit {
        event_loop.dispatch(None, &mut data)?;
    }
    Ok(())
}

sctk::delegate_seat!(AppData);
sctk::delegate_registry!(AppData);
sctk::delegate_shm!(AppData);
sctk::delegate_output!(AppData);
cctk::delegate_toplevel_info!(AppData);
cctk::delegate_workspace!(AppData);
cctk::delegate_toplevel_manager!(AppData);
cctk::delegate_screencopy!(AppData);
