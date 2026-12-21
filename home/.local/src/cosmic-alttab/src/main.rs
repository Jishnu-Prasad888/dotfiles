// SPDX-License-Identifier: GPL-3.0-only
// Window handling and Alt-release detection follow pop-os/cosmic-launcher, Copyright System76.
//! Alt+Tab switcher that shows a live picture of every window.

mod wayland;

use clap::Parser;
use cosmic::app::{Core, CosmicFlags, Settings, Task};
use cosmic::cctk::cosmic_protocols::toplevel_info::v1::client::zcosmic_toplevel_handle_v1::State;
use cosmic::cctk::sctk::reexports::calloop::channel::Sender;
use cosmic::cctk::wayland_protocols::ext::foreign_toplevel_list::v1::client::ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1 as Handle;
use cosmic::dbus_activation::Details;
use cosmic::desktop::fde;
use cosmic::iced::core::text::{Ellipsize, EllipsizeHeightLimit};
use cosmic::iced::event::listen_raw;
use cosmic::iced::id::Id;
use cosmic::iced::keyboard::{self, Key, Modifiers, key::Named};
use cosmic::iced::platform_specific::runtime::wayland::layer_surface::SctkLayerSurfaceSettings;
use cosmic::iced::platform_specific::shell::commands::layer_surface::{
    Anchor, KeyboardInteractivity, destroy_layer_surface,
};
use cosmic::iced::runtime::core::event::wayland::LayerEvent;
use cosmic::iced::runtime::core::event::{PlatformSpecific, wayland as wl_event};
use cosmic::iced::runtime::core::layout::Limits;
use cosmic::iced::widget::image::Handle as Picture;
use cosmic::iced::widget::{Column, Image, Row, Stack, container, row};
use cosmic::iced::{
    Alignment, Border, Color, ContentFit, Event, Length, Shadow, Subscription, window,
};
use cosmic::surface::action::{LiveSettings, app_layer_shell};
use cosmic::theme::{Button, Container};
use cosmic::widget::{autosize, button, icon, text};
use cosmic::Element;
use serde::{Deserialize, Serialize};
use std::fmt::Display;
use std::str::FromStr;
use std::collections::HashMap;
use std::process::{Child, Stdio};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

// Look of the switcher. Colours follow the COSMIC theme.
const GAP: f32 = 8.0;
const PAD: f32 = 8.0;
const OPACITY: f32 = 0.92;
const PANEL_RADIUS: f32 = 18.0;
const TILE_RADIUS: f32 = 12.0;

// Holding Tab: how long before it starts to repeat, and the pause between steps.
const REPEAT_DELAY: Duration = Duration::from_millis(400);
const REPEAT_EVERY: Duration = Duration::from_millis(130);
/// If the switcher is not focused this long after opening, its connection to the
/// display has broken (see `watchdog`).
const FOCUS_TIMEOUT: Duration = Duration::from_millis(1500);
const HELD: &str = "/usr/local/bin/cosmic-alttab-held";

static AUTOSIZE_ID: LazyLock<Id> = LazyLock::new(|| Id::new("alttab-autosize"));

#[derive(Parser, Debug, Serialize, Deserialize, Clone)]
#[command(version, about)]
struct Args {
    #[clap(subcommand)]
    subcommand: Option<Command>,
}

#[derive(Debug, Serialize, Deserialize, Clone, clap::Subcommand)]
enum Command {
    /// Open the switcher, or move to the next window
    AltTab,
    /// Open the switcher, or move to the previous window
    ShiftAltTab,
    /// Close the switcher without switching
    Close,
}

impl Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", serde_json::to_string(self).map_err(|_| std::fmt::Error)?)
    }
}

impl FromStr for Command {
    type Err = serde_json::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        serde_json::from_str(s)
    }
}

impl CosmicFlags for Args {
    type SubCommand = Command;
    type Args = Vec<String>;
    fn action(&self) -> Option<&Command> {
        self.subcommand.as_ref()
    }
}

struct Win {
    handle: Handle,
    title: String,
    app_id: String,
    active: bool,
    icon: icon::Handle,
    picture: Option<(Picture, f32, f32)>,
}

/// Tab being held down, for as long as the helper runs. Without the helper installed,
/// every press is a single step.
struct Hold {
    helper: Child,
    forward: bool,
    next: Instant,
}

impl Hold {
    fn new(forward: bool) -> Option<Self> {
        let helper = std::process::Command::new(HELD)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
            .ok()?;
        Some(Self {
            helper,
            forward,
            next: Instant::now() + REPEAT_DELAY,
        })
    }

    fn active(&mut self) -> bool {
        matches!(self.helper.try_wait(), Ok(None))
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        // It may be setgid, but it still runs as this user, so this is allowed.
        let _ = self.helper.kill();
        let _ = self.helper.wait();
    }
}

struct App {
    core: Core,
    surface: window::Id,
    open: bool,
    /// Most recently used first.
    windows: Vec<Win>,
    /// Order shown, fixed while the switcher is open.
    shown: Vec<Handle>,
    focused: usize,
    hold: Option<Hold>,
    /// When the switcher was opened, until it gets the keyboard.
    opening: Option<Instant>,
    tx: Option<Sender<wayland::Request>>,
    entries: Vec<fde::DesktopEntry>,
    locales: Vec<String>,
    icons: HashMap<String, icon::Handle>,
}

#[derive(Debug, Clone)]
enum Message {
    Wayland(wayland::Update),
    Layer(LayerEvent, window::Id),
    Next,
    Previous,
    Up,
    Down,
    Pick(usize),
    CloseWindow(Handle),
    Confirm,
    AltReleased,
    Cancel,
    HoldTick,
    Watchdog,
}

/// Picture size and tiles per row, so that many windows still fit on screen.
fn grid(count: usize) -> (f32, f32, usize) {
    match count {
        0..=10 => (264.0, 165.0, if count <= 5 { 5 } else { count.div_ceil(2) }),
        11..=18 => (232.0, 145.0, 6),
        _ => (176.0, 110.0, 8),
    }
}

/// The tile above or below tile `i`, going round at the top and bottom. Rows are centred,
/// so in a shorter last row this is the nearest tile on screen, not the same column.
fn vertical(i: usize, count: usize, per_row: usize, down: bool) -> usize {
    let rows = count.div_ceil(per_row);
    if rows < 2 {
        return i;
    }
    let len = |row: usize| per_row.min(count - row * per_row);
    let (row, column) = (i / per_row, i % per_row);
    let target = (row + if down { 1 } else { rows - 1 }) % rows;
    // Twice the distance from the row's left end to the same spot in the target row.
    let spot = (2 * column + len(target)).saturating_sub(len(row));
    target * per_row + (spot / 2).min(len(target) - 1)
}

impl App {
    fn request(&self, request: wayland::Request) {
        if let Some(tx) = &self.tx
            && tx.send(request).is_err()
        {
            tracing::error!("wayland thread is gone");
        }
    }

    fn find_icon(&mut self, app_id: &str) -> icon::Handle {
        if let Some(icon) = self.icons.get(app_id) {
            return icon.clone();
        }
        let icon = self.load_icon(app_id);
        self.icons.insert(app_id.to_string(), icon.clone());
        icon
    }

    fn load_icon(&mut self, app_id: &str) -> icon::Handle {
        let id = fde::unicase::Ascii::new(app_id);
        if fde::find_app_by_id(&self.entries, id).is_none() {
            // Perhaps installed since the last look.
            self.entries = fde::desktop_entries(&self.locales);
        }
        let name = fde::find_app_by_id(&self.entries, id)
            .and_then(|entry| entry.icon())
            .unwrap_or(app_id);
        if name.starts_with('/') {
            return icon::from_path(name.into());
        }
        icon::from_name(name)
            .prefer_svg(true)
            .size(32)
            .fallback(Some(icon::IconFallback::Names(vec![
                "application-x-executable".into(),
            ])))
            .handle()
    }

    fn step(&mut self, forward: bool) -> Task<Message> {
        if self.open {
            let n = self.shown.len();
            if n > 0 {
                self.focused = (self.focused + if forward { 1 } else { n - 1 }) % n;
            }
            return Task::none();
        }
        if self.windows.is_empty() {
            return Task::none();
        }
        self.shown = self.windows.iter().map(|w| w.handle.clone()).collect();
        let n = self.shown.len();
        // Start on the previous window, unless nothing is focused right now.
        self.focused = if !forward {
            n - 1
        } else if self.windows[0].active {
            1 % n
        } else {
            0
        };
        let (width, height, _) = grid(n);
        self.request(wayland::Request::Watch(self.shown.clone(), (width, height)));
        self.open = true;
        self.opening = Some(Instant::now());
        cosmic::surface::surface_task(app_layer_shell(
            |_: &App| LiveSettings {
                padding: None,
                corners: None,
                blur: None,
            },
            move |app: &mut App| SctkLayerSurfaceSettings {
                id: app.surface,
                keyboard_interactivity: KeyboardInteractivity::Exclusive,
                anchor: Anchor::empty(),
                namespace: "alt-tab".into(),
                size: None,
                size_limits: Limits::NONE.min_width(1.0).min_height(1.0),
                exclusive_zone: -1,
                ..Default::default()
            },
            None,
        ))
    }

    /// A press of the switcher's own shortcut, which may turn out to be held.
    fn press(&mut self, forward: bool) -> Task<Message> {
        let task = self.step(forward);
        self.hold = if self.open { Hold::new(forward) } else { None };
        task
    }

    fn hold_tick(&mut self) -> Task<Message> {
        let Some(hold) = &mut self.hold else {
            return Task::none();
        };
        if !hold.active() {
            self.hold = None;
        } else if Instant::now() >= hold.next {
            hold.next = Instant::now() + REPEAT_EVERY;
            let forward = hold.forward;
            return self.step(forward);
        }
        Task::none()
    }

    /// A message from the display server can break the toolkit's connection to it, and
    /// the toolkit then only logs errors, so the switcher would answer Alt+Tab but never
    /// show up again. Start afresh instead; the next Alt+Tab works.
    fn watchdog(&mut self) {
        if self.opening.is_some_and(|at| at.elapsed() >= FOCUS_TIMEOUT) {
            tracing::error!("not focused after opening; restarting");
            self.hold = None;
            if let Ok(exe) = std::env::current_exe() {
                use std::os::unix::process::CommandExt;
                let err = std::process::Command::new(exe).exec();
                tracing::error!("restart failed: {err}");
            }
            std::process::exit(1);
        }
    }

    fn close(&mut self) -> Task<Message> {
        self.hold = None;
        self.opening = None;
        self.shown.clear();
        self.focused = 0;
        if std::mem::take(&mut self.open) {
            self.request(wayland::Request::StopWatching);
            destroy_layer_surface(self.surface)
        } else {
            Task::none()
        }
    }

    fn confirm(&mut self) -> Task<Message> {
        if !self.open {
            return Task::none();
        }
        if let Some(handle) = self.shown.get(self.focused) {
            self.request(wayland::Request::Activate(handle.clone()));
        }
        self.close()
    }

    fn window_update(&mut self, update: wayland::Update) -> Task<Message> {
        match update {
            wayland::Update::Init(tx) => self.tx = Some(tx),
            wayland::Update::Window(info) => {
                let active = info.state.contains(&State::Activated);
                let pos = self
                    .windows
                    .iter()
                    .position(|w| w.handle == info.foreign_toplevel);
                let index = if let Some(i) = pos {
                    if self.windows[i].app_id != info.app_id {
                        self.windows[i].icon = self.find_icon(&info.app_id);
                        self.windows[i].app_id.clone_from(&info.app_id);
                    }
                    self.windows[i].title.clone_from(&info.title);
                    i
                } else {
                    let icon = self.find_icon(&info.app_id);
                    self.windows.push(Win {
                        handle: info.foreign_toplevel.clone(),
                        title: info.title.clone(),
                        app_id: info.app_id.clone(),
                        active: false,
                        icon,
                        picture: None,
                    });
                    self.windows.len() - 1
                };
                let became_active = active && !self.windows[index].active;
                self.windows[index].active = active;
                if became_active {
                    let win = self.windows.remove(index);
                    self.windows.insert(0, win);
                }
            }
            wayland::Update::Closed(handle) => {
                self.windows.retain(|w| w.handle != handle);
                if let Some(i) = self.shown.iter().position(|h| *h == handle) {
                    self.shown.remove(i);
                    if i < self.focused {
                        self.focused -= 1;
                    }
                    self.focused = self.focused.min(self.shown.len().saturating_sub(1));
                    if self.shown.is_empty() {
                        return self.close();
                    }
                }
            }
            wayland::Update::Picture(handle, w, h, pixels) => {
                if let Some(win) = self.windows.iter_mut().find(|win| win.handle == handle) {
                    win.picture = Some((Picture::from_rgba(w, h, pixels), w as f32, h as f32));
                }
            }
        }
        Task::none()
    }

    fn tile<'a>(&'a self, i: usize, win: &'a Win, width: f32, height: f32) -> Element<'a, Message> {
        let selected = i == self.focused;
        let preview: Element<'_, Message> = if let Some((picture, w, h)) = &win.picture {
            // Never enlarge small windows.
            let scale = (width / w).min(height / h).min(1.0);
            Image::new(picture.clone())
                .content_fit(ContentFit::Contain)
                .width(Length::Fixed((w * scale).round()))
                .height(Length::Fixed((h * scale).round()))
                .into()
        } else {
            icon(win.icon.clone()).size(64).into()
        };
        let label = row![
            icon(win.icon.clone()).size(20),
            text::body(win.title.lines().next().unwrap_or_default().to_string())
                .ellipsize(Ellipsize::End(EllipsizeHeightLimit::Lines(1))),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let tile = button::custom(
            Column::new()
                .spacing(8)
                .width(Length::Fixed(width))
                .align_x(Alignment::Center)
                .push(
                    container(preview)
                        .center_x(Length::Fixed(width))
                        .center_y(Length::Fixed(height)),
                )
                .push(container(label).center_x(Length::Fixed(width))),
        )
        .padding(PAD)
        .on_press(Message::Pick(i))
        .class(Button::Custom {
            active: Box::new(move |_, t| tile_style(t, selected, false)),
            hovered: Box::new(move |_, t| tile_style(t, selected, true)),
            pressed: Box::new(move |_, t| tile_style(t, selected, true)),
            disabled: Box::new(move |t| tile_style(t, selected, false)),
        });

        let close = button::custom(icon::from_name("window-close-symbolic").size(16))
            .padding(6)
            .on_press(Message::CloseWindow(win.handle.clone()))
            .class(Button::Custom {
                active: Box::new(|_, t| close_style(t, false)),
                hovered: Box::new(|_, t| close_style(t, true)),
                pressed: Box::new(|_, t| close_style(t, true)),
                disabled: Box::new(|t| close_style(t, false)),
            });
        // Drawn over the tile's top right corner, and gets clicks before the tile.
        Stack::new()
            .push(tile)
            .push(
                container(close)
                    .padding(PAD / 2.0)
                    .align_right(Length::Fill),
            )
            .into()
    }
}

fn close_style(theme: &cosmic::Theme, hovered: bool) -> button::Style {
    let t = theme.cosmic();
    let mut style = button::Catalog::active(theme, false, false, &Button::Text);
    let (background, foreground) = if hovered {
        (t.destructive_color().into(), t.on_destructive_color().into())
    } else {
        let base = Color::from(t.background(theme.transparent).base);
        (Color { a: 0.85, ..base }, t.on_bg_color().into())
    };
    style.background = Some(background.into());
    style.border_radius = 14.0.into();
    style.border_width = 0.0;
    style.outline_width = 0.0;
    style.text_color = Some(foreground);
    style.icon_color = Some(foreground);
    style
}

fn tile_style(theme: &cosmic::Theme, selected: bool, hovered: bool) -> button::Style {
    let t = theme.cosmic();
    let accent = Color::from(t.accent_color());
    let on = Color::from(t.on_bg_color());
    let mut style = button::Catalog::active(theme, false, false, &Button::Text);
    style.background = if selected {
        Some(Color { a: 0.28, ..accent }.into())
    } else if hovered {
        Some(Color { a: 0.08, ..on }.into())
    } else {
        None
    };
    style.border_radius = TILE_RADIUS.into();
    style.border_width = if selected { 2.0 } else { 0.0 };
    style.border_color = accent;
    style.outline_width = 0.0;
    style.text_color = Some(on);
    style.icon_color = Some(on);
    style
}

fn switch_key_released(modifiers: Modifiers) -> bool {
    !modifiers.alt() && !modifiers.logo() && !modifiers.control()
}

impl cosmic::Application for App {
    type Message = Message;
    type Executor = cosmic::executor::single::Executor;
    type Flags = Args;
    const APP_ID: &'static str = "local.alttab.CosmicAltTab";

    fn init(mut core: Core, _: Args) -> (Self, Task<Message>) {
        core.set_app_type(cosmic::core::AppType::System);
        core.set_keyboard_nav(false);
        let locales = fde::get_languages_from_env();
        let app = App {
            core,
            surface: window::Id::unique(),
            open: false,
            windows: Vec::new(),
            shown: Vec::new(),
            focused: 0,
            hold: None,
            opening: None,
            tx: None,
            entries: fde::desktop_entries(&locales),
            locales,
            icons: HashMap::new(),
        };
        (app, Task::none())
    }

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Wayland(update) => return self.window_update(update),
            Message::Layer(LayerEvent::Unfocused, id) if id == self.surface => {
                return self.close();
            }
            Message::Layer(LayerEvent::Focused, id) if id == self.surface => {
                if std::env::var_os("ALTTAB_LOG_FOCUS").is_some() {
                    eprintln!("focused {:?} after opening", self.opening.map(|at| at.elapsed()));
                }
                self.opening = None;
            }
            Message::Layer(..) => {}
            Message::Next if self.open => return self.step(true),
            Message::Previous if self.open => return self.step(false),
            Message::Next | Message::Previous => {}
            Message::Up | Message::Down => {
                let count = self.shown.len();
                let down = matches!(message, Message::Down);
                self.focused = vertical(self.focused, count, grid(count).2, down);
            }
            Message::Pick(i) => {
                self.focused = i;
                return self.confirm();
            }
            // The tile goes away once the window has really closed; an app may
            // ask about unsaved work first.
            Message::CloseWindow(handle) => self.request(wayland::Request::Close(handle)),
            Message::Confirm => return self.confirm(),
            Message::AltReleased => {
                // Testing aid: ALTTAB_HOLD=1 keeps the switcher open without Alt held.
                if std::env::var_os("ALTTAB_HOLD").is_none() {
                    return self.confirm();
                }
            }
            Message::Cancel => return self.close(),
            Message::HoldTick => return self.hold_tick(),
            Message::Watchdog => self.watchdog(),
        }
        Task::none()
    }

    fn dbus_activation(&mut self, msg: cosmic::dbus_activation::Message) -> Task<Message> {
        if let Details::ActivateAction { action, .. } = msg.msg {
            return match Command::from_str(&action) {
                Ok(Command::AltTab) => self.press(true),
                Ok(Command::ShiftAltTab) => self.press(false),
                Ok(Command::Close) => self.close(),
                Err(_) => Task::none(),
            };
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        text::body("").into()
    }

    fn view_window(&self, id: window::Id) -> Element<'_, Message> {
        if id != self.surface {
            return text::body("").into();
        }
        let (width, height, per_row) = grid(self.shown.len());
        let mut rows = Column::new().spacing(GAP).align_x(Alignment::Center);
        for (r, chunk) in self.shown.chunks(per_row).enumerate() {
            let mut line = Row::new().spacing(GAP);
            for (c, handle) in chunk.iter().enumerate() {
                if let Some(win) = self.windows.iter().find(|w| w.handle == *handle) {
                    line = line.push(self.tile(r * per_row + c, win, width, height));
                }
            }
            rows = rows.push(line);
        }
        let panel = container(rows)
            .padding(16)
            .class(Container::Custom(Box::new(|theme| {
                let t = theme.cosmic();
                let base = Color::from(t.background(theme.transparent).base);
                container::Style {
                    text_color: Some(t.on_bg_color().into()),
                    icon_color: Some(t.on_bg_color().into()),
                    background: Some(Color { a: OPACITY, ..base }.into()),
                    border: Border {
                        radius: PANEL_RADIUS.into(),
                        width: 1.0,
                        color: t.bg_divider().into(),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                }
            })));
        autosize::autosize(panel, AUTOSIZE_ID.clone()).into()
    }

    fn subscription(&self) -> Subscription<Message> {
        let hold = if self.hold.is_some() {
            cosmic::iced::time::every(Duration::from_millis(20)).map(|_| Message::HoldTick)
        } else {
            Subscription::none()
        };
        let watchdog = if self.opening.is_some() {
            cosmic::iced::time::every(Duration::from_millis(250)).map(|_| Message::Watchdog)
        } else {
            Subscription::none()
        };
        Subscription::batch([
            hold,
            watchdog,
            wayland::subscription().map(Message::Wayland),
            listen_raw(|event, _, _| match event {
                Event::PlatformSpecific(PlatformSpecific::Wayland(wl_event::Event::Layer(
                    e,
                    _,
                    id,
                ))) => Some(Message::Layer(e, id)),
                Event::Keyboard(keyboard::Event::KeyReleased {
                    key: Key::Named(Named::Alt | Named::Super | Named::Control),
                    ..
                }) => Some(Message::AltReleased),
                Event::Keyboard(
                    keyboard::Event::KeyReleased { modifiers, .. }
                    | keyboard::Event::ModifiersChanged(modifiers),
                ) if switch_key_released(modifiers) => Some(Message::AltReleased),
                Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) => match key {
                    Key::Named(Named::ArrowLeft) => Some(Message::Previous),
                    Key::Named(Named::ArrowRight) => Some(Message::Next),
                    Key::Named(Named::ArrowUp) => Some(Message::Up),
                    Key::Named(Named::ArrowDown) => Some(Message::Down),
                    Key::Named(Named::Enter) => Some(Message::Confirm),
                    Key::Named(Named::Escape) => Some(Message::Cancel),
                    _ => None,
                },
                _ => None,
            }),
        ])
    }
}

fn main() -> cosmic::iced::Result {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("error")),
        )
        .init();
    cosmic::app::run_single_instance::<App>(
        Settings::default()
            .antialiasing(true)
            .client_decorations(true)
            .debug(false)
            .default_text_size(16.0)
            .scale_factor(1.0)
            .no_main_window(true)
            .exit_on_close(false),
        Args::parse(),
    )
}

#[cfg(test)]
mod tests {
    use super::vertical;

    #[test]
    fn full_rows_keep_the_column() {
        assert_eq!(vertical(1, 12, 6, true), 7);
        assert_eq!(vertical(7, 12, 6, false), 1);
        assert_eq!(vertical(8, 18, 6, true), 14);
    }

    #[test]
    fn short_centred_rows_go_to_the_nearest_tile() {
        // 16 tiles: 6, 6 and 4, so the last row starts one column further in.
        assert_eq!(vertical(6, 16, 6, true), 12);
        assert_eq!(vertical(7, 16, 6, true), 12);
        assert_eq!(vertical(8, 16, 6, true), 13);
        assert_eq!(vertical(11, 16, 6, true), 15);
        assert_eq!(vertical(12, 16, 6, false), 7);
        assert_eq!(vertical(15, 16, 6, false), 10);
    }

    #[test]
    fn goes_round_and_stays_in_range() {
        assert_eq!(vertical(1, 12, 6, false), 7);
        assert_eq!(vertical(7, 12, 6, true), 1);
        assert_eq!(vertical(2, 4, 5, true), 2);
        assert_eq!(vertical(0, 0, 5, true), 0);
        for count in 1..60 {
            for per_row in 1..9 {
                for i in 0..count {
                    for down in [true, false] {
                        assert!(vertical(i, count, per_row, down) < count);
                    }
                }
            }
        }
    }
}
