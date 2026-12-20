// SPDX-License-Identifier: GPL-3.0-only
// Adapted from cosmic-app-list in pop-os/cosmic-applets, Copyright 2023 System76.
//! Tracks open windows, captures pictures of them and activates them.

use std::os::fd::AsFd;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

use cosmic::cctk::cosmic_protocols::toplevel_management::v1::client::zcosmic_toplevel_manager_v1;
use cosmic::cctk::screencopy::{
    CaptureFrame, CaptureOptions, CaptureSession, CaptureSource, Capturer, FailureReason, Formats,
    Frame, ScreencopyFrameData, ScreencopyFrameDataExt, ScreencopyHandler, ScreencopySessionData,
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

/// Captured pictures are scaled down to fit this box.
const MAX_W: f32 = 560.0;
const MAX_H: f32 = 350.0;

#[derive(Clone, Debug)]
pub enum Update {
    Init(calloop::channel::Sender<Request>),
    Window(Box<ToplevelInfo>),
    Closed(Handle),
    Picture(Handle, u32, u32, Bytes),
}

#[derive(Clone, Debug)]
pub enum Request {
    Capture(Handle),
    Activate(Handle),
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

    fn capture(&self, handle: Handle) {
        let tx = self.tx.clone();
        let capture = Capture {
            qh: self.qh.clone(),
            conn: self.conn.clone(),
            wl_shm: self.shm_state.wl_shm().clone(),
            capturer: self.screencopy_state.capturer().clone(),
        };
        std::thread::spawn(move || {
            let Some(img) = capture.picture(&handle) else {
                tracing::debug!("could not capture a window");
                return;
            };
            let (w, h) = img.dimensions();
            let _ = tx.unbounded_send(Update::Picture(
                handle,
                w,
                h,
                Bytes::from_owner(img.into_vec()),
            ));
        });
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
    fn wait_while<F: FnMut(&SessionInner) -> bool>(
        &self,
        mut f: F,
    ) -> MutexGuard<'_, SessionInner> {
        self.condvar
            .wait_timeout_while(self.inner.lock().unwrap(), Duration::from_secs(1), |data| {
                !data.stopped && f(data)
            })
            .unwrap()
            .0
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
    capturer: Capturer,
}

impl Capture {
    fn picture(&self, handle: &Handle) -> Option<image::RgbaImage> {
        let session = Arc::new(Session::default());
        let capture_session = self
            .capturer
            .create_session(
                &CaptureSource::Toplevel(handle.clone()),
                CaptureOptions::empty(),
                &self.qh,
                SessionData {
                    session: session.clone(),
                    session_data: ScreencopySessionData::default(),
                },
            )
            .ok()?;
        self.conn.flush().ok()?;

        let formats = session
            .wait_while(|data| data.formats.is_none())
            .formats
            .take()?;
        let (width, height) = formats.buffer_size;
        if width == 0
            || height == 0
            || !formats.shm_formats.contains(&wl_shm::Format::Abgr8888)
        {
            return None;
        }

        let fd = rustix::fs::memfd_create(
            c"alttab-preview",
            rustix::fs::MemfdFlags::CLOEXEC,
        )
        .ok()?;
        let len = width.checked_mul(height)?.checked_mul(4)?;
        rustix::fs::ftruncate(&fd, len.into()).ok()?;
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
        capture_session.capture(
            &buffer,
            &[],
            &self.qh,
            FrameData {
                frame_data: ScreencopyFrameData::default(),
                session: capture_session.clone(),
            },
        );
        let res = if self.conn.flush().is_ok() {
            session.wait_while(|data| data.res.is_none()).res.take()
        } else {
            None
        };
        pool.destroy();
        buffer.destroy();
        if !matches!(res, Some(Ok(()))) {
            return None;
        }

        // SAFETY: the memfd is private to this process and the compositor has
        // finished writing the frame.
        let map = unsafe { memmap2::Mmap::map(&fd).ok()? };
        let full = image::ImageBuffer::<image::Rgba<u8>, &[u8]>::from_raw(width, height, &map[..])?;
        let scale = (MAX_W / width as f32).min(MAX_H / height as f32).min(1.0);
        Some(image::imageops::resize(
            &full,
            ((width as f32 * scale).round() as u32).max(1),
            ((height as f32 * scale).round() as u32).max(1),
            image::imageops::FilterType::Triangle,
        ))
    }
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
            calloop::channel::Event::Msg(Request::Capture(h)) => state.capture(h),
            calloop::channel::Event::Msg(Request::Activate(h)) => state.activate(&h),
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
