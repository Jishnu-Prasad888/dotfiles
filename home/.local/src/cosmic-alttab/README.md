# cosmic-alttab

An Alt+Tab switcher for the [COSMIC desktop](https://system76.com/cosmic) that shows a live picture of every window, so you can see what is going on in an app before switching to it.

- Windows in most recently used order, with icon and title
- A ✕ on every picture closes that window without leaving the switcher
- Colours follow your COSMIC theme
- Pictures stay in memory and are never saved

| Keys | Action |
| --- | --- |
| Alt+Tab, Super+Tab | Next window |
| Add Shift | Previous window |
| Arrow keys | Move left, right, up or down between the pictures |
| Enter, or let go of Alt/Super | Switch |
| Esc | Cancel |

Pictures show whatever is open in your windows, including while you share your whole screen.

## Install

Needs Rust and about 3 GB of disk space while building. Made and tested on Pop!_OS 24.04 with COSMIC 1.11.

```sh
sudo apt install build-essential pkg-config libwayland-dev libxkbcommon-dev
./install.sh
```

Set `CARGO_TARGET_DIR` to build on another drive. The script installs to `~/.local/bin`, starts the switcher at login and points COSMIC's window switcher shortcuts at it.

To get COSMIC's own switcher back:

```sh
./install.sh --uninstall
```

## Changing the look

Preview sizes are in `grid()` in `src/main.rs`; colours and corners are at the top of that file. How often pictures refresh is at the top of `src/wayland.rs`. Start it with `ALTTAB_HOLD=1` to keep the switcher open without holding Alt.

## How it works

A small background process keeps track of windows through COSMIC's toplevel protocols. Pictures are only taken while the switcher is open, shrunk straight to the size shown, and redrawn only when they changed; windows that stand still are checked once a second. It draws in software (no `wgpu` feature in libcosmic), which keeps the background process around 30 MB.

## Credits and licence

GPL-3.0-only. The window capture code is adapted from `cosmic-app-list` in [pop-os/cosmic-applets](https://github.com/pop-os/cosmic-applets), and the key handling follows [pop-os/cosmic-launcher](https://github.com/pop-os/cosmic-launcher), both by System76.
