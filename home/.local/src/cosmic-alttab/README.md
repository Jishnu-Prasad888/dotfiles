# cosmic-alttab

Alt+Tab switcher for COSMIC that shows a picture of every window.

Build and install (needs about 3 GB for the build; set `CARGO_TARGET_DIR` to use another drive):

    cargo build --release --locked
    install -m755 target/release/cosmic-alttab ~/.local/bin/

It runs in the background from `~/.config/autostart/cosmic-alttab.desktop`. The shortcuts point at it in
`~/.config/cosmic/com.system76.CosmicSettings.Shortcuts/v1/system_actions`; delete that file to get COSMIC's own switcher back.

Preview sizes are in `grid()` in `src/main.rs`; colours, corners and refresh rate are at the top of that file.
Start it with `ALTTAB_HOLD=1` to keep the switcher open without holding Alt.
