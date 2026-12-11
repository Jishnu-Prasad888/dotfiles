#!/usr/bin/env bash
# Copy personal config from $HOME into this repo (home/ mirrors $HOME layout).
set -euo pipefail
cd "$(dirname "$0")"
DEST=home
rm -rf "$DEST"; mkdir -p "$DEST"

paths=(
  # shell
  .zshrc .zshenv .p10k.zsh .profile .bashrc .bash_logout .inputrc
  # git
  .gitconfig .config/git/ignore
  # desktop (COSMIC shortcuts, panel, theme, window rules...)
  .config/cosmic .config/autostart .config/mimeapps.list .config/cosmic-mimeapps.list
  .config/user-dirs.dirs
  # editors / terminals / tools
  .config/Code/User/settings.json .config/Code/User/keybindings.json
  .config/sublime-text/Packages/User
  .config/warp-terminal/settings.toml .config/warp-terminal/user_preferences.json
  .config/btop/btop.conf .config/btop/themes .config/htop/htoprc
  # Claude Code
  .claude/CLAUDE.md .claude/settings.json
  # own scripts
  .local/bin/taskmanagerog-root
)

for p in "${paths[@]}"; do
  if [ -e "$HOME/$p" ]; then
    mkdir -p "$DEST/$(dirname "$p")"
    cp -a "$HOME/$p" "$DEST/$p"
  else
    echo "skip (missing): $p"
  fi
done

# dconf (GTK/GNOME app settings)
command -v dconf >/dev/null && dconf dump / > "$DEST/dconf-dump.ini" || true
# installed flatpaks, for reinstall reference
command -v flatpak >/dev/null && flatpak list --app --columns=application > flatpaks.txt || true

find "$DEST" \( -name '*.bak' -o -name '*.log' -o -name '*.pre-*' \) -delete
echo "synced."
