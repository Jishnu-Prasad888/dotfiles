# cosmic-alttab

Alt+Tab switcher for COSMIC that shows a picture of every window.

Build and install (needs about 3 GB for the build; set `CARGO_TARGET_DIR` to use another drive):

    cargo build --release --locked
    install -m755 target/release/cosmic-alttab ~/.local/bin/

It runs in the background from `~/.config/autostart/cosmic-alttab.desktop`. The shortcuts point at it in
`~/.config/cosmic/com.system76.CosmicSettings.Shortcuts/v1/system_actions`; delete that file to get COSMIC's own switcher back.

The ✕ on a picture asks that window to close, like its own close button, so apps can still ask about unsaved work.

Preview sizes are in `grid()` in `src/main.rs`; colours and corners are at the top of that file. How often pictures refresh is at the top of `src/wayland.rs`.

To stay light, pictures are only taken while the switcher is open, shrunk straight to the size shown, and redrawn only when they changed; windows that stand still are checked once a second. It draws in software (no `wgpu` feature in libcosmic), which keeps the background process around 30 MB.
Start it with `ALTTAB_HOLD=1` to keep the switcher open without holding Alt.
