# dotfiles

Personal config for Pop!_OS 24.04 (COSMIC, zsh + oh-my-zsh + p10k).

- `home/` mirrors `$HOME` — shell rc files, git config, COSMIC settings (keyboard shortcuts, panel, theme, window rules), autostart entries, VS Code / Sublime / Warp settings, btop/htop, Claude Code settings.
- `home/dconf-dump.ini` — `dconf dump /` (restore with `dconf load / < home/dconf-dump.ini`).
- `flatpaks.txt` — installed Flatpak apps (install commands under Restore).

## What differs from stock COSMIC

- **Find the pointer**: double-tap Left Ctrl (Right Ctrl is the Compose key) and a ring closes in on the mouse pointer, like on Windows. COSMIC runs `cursor-ring` on each lone Ctrl tap; source in `home/.local/share/cursor-ring`, with colour, size and timing at the top of `cursor-ring.c`.
- **Focus or launch**: `cosmic-focus <app_id> [command]` raises an app's window, or starts the app if it isn't open. Source in `home/.local/src/cosmic-focus`.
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
  | Super+O | Obsidian |
  | Super+I | Ink |
  | Super+Ctrl+S | Sublime Text |
  | Super+Shift+T | Warp |
  | Super+Ctrl+Left / Right | Move window to the left / right display |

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
- **Themes**: the current one is in `home/.config/cosmic`. Saved ones are in `home/.theme-backups`; switch with `~/.theme-backups/restore-{original,teal,pink,light-pink,soft-dark-pink}.sh`.
  These also bring back the old dock saved with each theme. To get the current dock back, run this from the repo:

  ```sh
  cp -a home/.config/cosmic/com.system76.CosmicPanel.Dock ~/.config/cosmic/
  ```

## Update the backup

```sh
./sync.sh && git add -A && git commit -m "sync" && git push
```

## Restore

```sh
cp -a home/. ~/
flatpak remote-add --user --if-not-exists cosmic https://apt.pop-os.org/cosmic/cosmic.flatpakrepo
grep -vE 'cosmic_utils|cosmic-ext' flatpaks.txt | xargs flatpak install -y flathub
grep -E 'cosmic_utils|cosmic-ext' flatpaks.txt | xargs flatpak install -y cosmic

# build the two small COSMIC tools (cosmic-focus also needs Rust)
sudo apt install build-essential pkg-config libwayland-dev wayland-protocols libcairo2-dev
make -C ~/.local/share/cursor-ring install
cargo install --locked --path ~/.local/src/cosmic-focus --root ~/.local
```

Log out and back in afterwards. Some files contain absolute `/home/jishnu` paths, so a different username needs those edited.

Not in this repo, install or copy separately: wallpapers, fonts, and the apps the shortcuts and launchers open that aren't Flatpaks (Look, Ink, Herdr, Sublime Text, Warp, TaskManagerOG).

Secrets (`.ssh`, `.git-credentials`, `gh` tokens, shell history) are intentionally not included.
