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

- **Panel and dock**: own layout, plus the sysinfo and clip-keep applets (both in `flatpaks.txt`).
- **Themes**: the current one is in `home/.config/cosmic`. Saved ones are in `home/.theme-backups`; switch with `~/.theme-backups/restore-{original,teal,pink,light-pink,soft-dark-pink}.sh`.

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
