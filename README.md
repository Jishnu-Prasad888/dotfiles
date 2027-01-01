# dotfiles

Personal config for Pop!_OS 24.04 (COSMIC, zsh + oh-my-zsh + p10k).

- `home/` mirrors `$HOME` — shell rc files, git config, COSMIC settings (keyboard shortcuts, panel, theme, window rules), autostart entries, VS Code / Sublime / Warp settings, btop/htop, Claude Code settings.
- `home/.claude/skills` — my own Claude Code skills:
  - `isometric-render`: realistic isometric 3D pictures, modelled in Blender from Python. Needs `uv`; the first run downloads Blender's Python module.
  - `isometric-diagram`: labelled diagrams of layered systems, as React or SVG.
  - `permission-levels`: roles and access levels as nested rings.
- `home/dconf-dump.ini` — `dconf dump /` (restore with `dconf load / < home/dconf-dump.ini`).
- `obsidian/keep-file-explorer` — my Obsidian plugin that stops Ctrl+W from closing the file explorer, and brings it back at startup if it is missing (install under Restore).
- `flatpaks.txt` — installed Flatpak apps (install commands under Restore).

## What differs from stock COSMIC

- **Find the pointer**: double-tap Left Ctrl (Right Ctrl is the Compose key) and a ring closes in on the mouse pointer, like on Windows. COSMIC runs `cursor-ring` on each lone Ctrl tap; source in `home/.local/share/cursor-ring`, with colour, size and timing at the top of `cursor-ring.c`.
- **Focus or launch**: `cosmic-focus <app_id> [command]` raises an app's window, or starts the app if it isn't open. Source in `home/.local/src/cosmic-focus`.
- **Alt+Tab with previews**: `cosmic-alttab` replaces COSMIC's switcher and shows a live picture of every window, most recently used first. Source and tuning notes in `home/.local/src/cosmic-alttab`.
  - Alt+Tab or Super+Tab moves forward, with Shift backward; hold Tab to keep moving; the arrow keys move in all four directions, and Enter, Esc and the mouse work too. The ✕ on a picture closes that window without leaving the switcher.
  - Holding Tab needs `cosmic-alttab-held` installed once with `sudo` (see Restore); it only checks whether Tab and Alt, Super or Ctrl are still held. Without it, each press is one step. If the switcher ever loses its connection to the display, it restarts itself and the next Alt+Tab works.
  - It starts at login from `home/.config/autostart/cosmic-alttab.desktop`. `com.system76.CosmicSettings.Shortcuts/v1/system_actions` points the shortcuts at it and falls back to COSMIC's switcher if it isn't installed.
  - Pictures stay in memory only, but they show whatever is open, including while you share your screen.
- **Nudge windows**: Super+Alt+arrow moves the focused floating window 40px; keep holding the arrow and it glides until you let go. COSMIC has no command for this, so `cosmic-nudge` does a tiny Super+drag with a virtual mouse, which makes the pointer jump to the window. It leaves maximized, fullscreen and screen-filling windows alone. Source in `home/.local/src/cosmic-nudge`.
  - `cosmic-nudge restore` (Super+Shift+M) un-maximizes the focused window and leaves other windows alone.
  - For another step size, add a number to the shortcut's command, e.g. `cosmic-nudge left 20`.
  - Gliding needs `cosmic-nudge-held` installed once with `sudo` (see Restore), because COSMIC doesn't tell programs when a shortcut key is let go. It is setgid `input` and only checks whether Super, Alt and that arrow are still held. Without it, each press moves one step; `sudo rm /usr/local/bin/cosmic-nudge-held` goes back to that.
  - It needs write access to `/dev/uinput`, which the `steam-devices` package gives the logged-in user.
  - These shortcuts replace COSMIC's "switch to display" on the same keys. To undo, delete the four "Nudge window" entries in COSMIC's keyboard shortcuts.
- **Shortcuts** (`com.system76.CosmicSettings.Shortcuts/v1/custom`):

  | Keys | Action |
  | --- | --- |
  | Left Ctrl twice | Find the pointer |
  | Super+Space | Look |
  | Super+V | Clipboard history (clip-keep applet) |
  | Super+. | Emoji picker (Smile) |
  | Super+Shift+S | Flameshot |
  | Super+E | Home folder |
  | Super+H | Herdr |
  | Super+K | Google Keep (Brave web app); replaces COSMIC's "focus window above" |
  | Super+O | Obsidian |
  | Super+I | Ink |
  | Super+Ctrl+S | Sublime Text |
  | Super+Shift+T | Warp |
  | Super+Ctrl+Left / Right | Move window to the left / right display |
  | Super+Alt+arrows | Nudge the window 40px; hold to glide |
  | Super+Shift+M | Restore a maximized window to its earlier size (Super+M maximizes) |

- **Panel** (`com.system76.CosmicPanel.Panel/v1`): a 32px bar with square corners, flush with the top of the screen so it wastes no space.
  - Left: apps icon, numbered workspaces, CPU/RAM/temperature (sysinfo applet).
  - Centre: clock with the weekday.
  - Right: app tray, clipboard history (clip-keep applet), media controls and sound, Bluetooth, network, battery percentage, notifications, power.

  The sysinfo and clip-keep applets are in `flatpaks.txt`; the rest come with COSMIC. The settings behind it, as paths under `home/.config/cosmic`:

  | File | Value | Effect |
  | --- | --- | --- |
  | `com.system76.CosmicPanel.Panel/v1/plugins_wings` | list | Applets on the left and right, in order |
  | `com.system76.CosmicPanel.Panel/v1/opacity` | `0.85` | Solid enough to keep text readable over a bright wallpaper |
  | `com.system76.CosmicPanel.Panel/v1/anchor_gap`, `margin` | `false`, `0` | No gap around the bar |
  | `com.system76.CosmicPanel.Panel/v1/border_radius_override` | `Some(0)` | Square corners |
  | `com.system76.CosmicPanelButton/v1/configs` | `Some(Icon)` | Apps button as an icon instead of text |
  | `com.system76.CosmicAppletTime/v1/show_weekday` | `true` | Weekday in the clock |
  | `com.system76.CosmicAppletBattery/v1/show_percentage` | `true` | Battery percentage |
  | `com.system76.CosmicAppletAudio/v1/show_media_controls_in_top_panel` | `true` | Previous, pause and next icons while a media player is open |

- **Dock** (`com.system76.CosmicPanel.Dock/v1`): a small translucent bar with rounded corners, floating above the bottom edge. It holds the launcher, the app list and minimized windows; Workspaces and App Library are only in the top panel. It hides when a window overlaps it and comes back when the pointer touches the bottom edge. The main settings, one file each:

  | File | Value | Effect |
  | --- | --- | --- |
  | `size` | `M` | 40px icons |
  | `opacity` | `0.65` | Translucent background |
  | `border_radius_override` | `Some(18)` | Rounded corners |
  | `border_width` | `1.0` | Thin outline |
  | `margin` | `8` | Gap below the dock |
  | `padding_override`, `spacing` | `Some(4)`, `4` | Room around and between icons |
  | `autohide` | `OnOverlap` | `Never` keeps it visible, `Always` hides it on an empty desktop too |
  | `exclusive_zone` | `false` | Set to `true` with `autohide` `Never` so windows stop above the dock |
  | `autohide_behavior` | `unhide_delay: 20`, `wait_time: 500` | Milliseconds before it shows and hides; raise `unhide_delay` if it pops up by accident |

  Changes apply as soon as a file is saved. cosmic-panel 1.11 reads `border_radius_override` and `padding_override`; the older `border_radius` and `padding` files are leftovers.
- **Herdr** (`home/.config/herdr-app`): Herdr's own layout with a darker Atom One Dark theme (`one-dusk`), letters for spaces, gaps between panes, and an agent inbox mod.
  - Ctrl+Shift+A opens the inbox: every agent, most urgent first, with the end of its screen and a line to reply.
  - Ctrl+Shift+Enter starts Claude Code in a new tab, Ctrl+Alt+H/J/K/L resizes the pane, and Ctrl+Shift+Home/End jumps to the top or bottom of the scrollback.
- **Themes**: the current one is in `home/.config/cosmic`. Saved ones are in `home/.theme-backups`; switch with `~/.theme-backups/restore-{original,teal,pink,light-pink,soft-dark-pink}.sh`.
  These also bring back the old dock saved with each theme. To get the current dock back, run this from the repo:

  ```sh
  cp -a home/.config/cosmic/com.system76.CosmicPanel.Dock ~/.config/cosmic/
  ```

## Update the backup

```sh
./sync.sh && git add -A && git commit -m "sync" && git push
```

## Back to default

```sh
./reset-to-default.sh all        # or: dock, panel, switcher
```

This puts back COSMIC's own settings for that part and leaves everything else alone. Resetting the panel takes the sysinfo and clip-keep applets off the bar but doesn't uninstall them.

To get the customised version back, run the matching lines from the repo:

```sh
cd home/.config
cp -a cosmic/com.system76.CosmicPanel.Dock ~/.config/cosmic/                      # dock
cp -a cosmic/com.system76.{CosmicPanel.Panel,CosmicPanelButton,CosmicAppletTime,CosmicAppletBattery,CosmicAppletAudio} ~/.config/cosmic/   # panel
cp -a autostart/cosmic-alttab.desktop ~/.config/autostart/                        # switcher
cp -a cosmic/com.system76.CosmicSettings.Shortcuts/v1/system_actions ~/.config/cosmic/com.system76.CosmicSettings.Shortcuts/v1/
```

The switcher also has to be built again (see Restore), then log out and back in.

For the dock and panel as they were before the December 2026 restyle, which wasn't COSMIC's default either:

```sh
git archive dcca3af home/.config/cosmic/com.system76.CosmicPanel.{Dock,Panel} | tar x --strip-components=1 -C ~
rm -f ~/.config/cosmic/com.system76.CosmicPanel.{Dock,Panel}/v1/{border_radius_override,border_width,padding_override}
```

## Restore

```sh
cp -a home/. ~/
flatpak remote-add --user --if-not-exists cosmic https://apt.pop-os.org/cosmic/cosmic.flatpakrepo
grep -vE 'cosmic_utils|cosmic-ext' flatpaks.txt | xargs flatpak install -y flathub
grep -E 'cosmic_utils|cosmic-ext' flatpaks.txt | xargs flatpak install -y cosmic

# build the small COSMIC tools (cosmic-focus, cosmic-nudge and cosmic-alttab also need Rust)
sudo apt install build-essential pkg-config libwayland-dev wayland-protocols libcairo2-dev libxkbcommon-dev
make -C ~/.local/share/cursor-ring install
cargo install --locked --path ~/.local/src/cosmic-focus --root ~/.local
cargo install --locked --path ~/.local/src/cosmic-nudge --root ~/.local   # also: sudo apt install steam-devices
sudo install -o root -g input -m 2755 ~/.local/bin/cosmic-nudge-held /usr/local/bin/   # hold to glide
# needs about 5 GB while building; set CARGO_TARGET_DIR to use another drive
cargo install --locked --path ~/.local/src/cosmic-alttab --root ~/.local
sudo install -o root -g input -m 2755 ~/.local/bin/cosmic-alttab-held /usr/local/bin/   # hold Tab to keep moving
```

With Herdr installed and open, choose its theme once: `herdr-app do app.theme --name one-dusk`.

To install the Obsidian plugin, copy it into a vault, restart Obsidian and turn on Keep File Explorer under Settings → Community plugins:

```sh
mkdir -p "<vault>/.obsidian/plugins" && cp -r obsidian/keep-file-explorer "<vault>/.obsidian/plugins/"
```

Log out and back in afterwards. Some files contain absolute `/home/jishnu` paths, so a different username needs those edited.

Not in this repo, install or copy separately: wallpapers, fonts, and the apps the shortcuts and launchers open that aren't Flatpaks (Look, Ink, Herdr, Sublime Text, Warp, TaskManagerOG).

Skills made by others are installed separately. The git config has no email address, so set it after restoring: `git config --global user.email <address>`.

Secrets (`.ssh`, `.git-credentials`, `gh` tokens, shell history) are intentionally not included.
