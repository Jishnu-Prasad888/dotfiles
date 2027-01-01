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
  .config/nvim
  # Herdr: only what I changed; the app writes the rest itself
  .config/herdr-app/{settings.json,keys.json,AGENTS.local.md}
  .config/herdr-app/themes/one-dusk.json
  .config/herdr-app/mods/agent-inbox/{main.js,mod.json}
  # Claude Code
  .claude/CLAUDE.md .claude/settings.json
  # my own skills, listed one by one because this repo is public
  .claude/skills/{isometric-diagram,isometric-render,permission-levels}
  # own scripts and tools (source only; README says how to build them)
  .local/bin/taskmanagerog-root
  .local/share/cursor-ring/{cursor-ring.c,Makefile,wlr-layer-shell-unstable-v1.xml}
  .local/src/cosmic-focus/{Cargo.toml,Cargo.lock,.gitignore,src}
  .local/src/cosmic-nudge/{Cargo.toml,Cargo.lock,.gitignore,src}
  .local/src/cosmic-alttab/{Cargo.toml,Cargo.lock,.gitignore,LICENSE,README.md,install.sh,src}
  # launchers for manually installed apps
  .local/share/applications/{taskmanagerog,herdr-app,sublime_text}.desktop
)

# Saved COSMIC themes: only the parts their restore.sh scripts read. The rest of
# each snapshot is unrelated settings and file-manager bookmarks.
cd "$HOME"
shopt -s nullglob
for t in .theme-backups/*/; do
  paths+=("$t"restore.sh "$t"gtk-4.0 "$t"gtk-3.0/gtk.css)
  for c in "$t"cosmic/com.system76.Cosmic{Theme.*,Term,Panel.Dock}; do paths+=("$c"); done
done
paths+=(.theme-backups/restore-*.sh)
shopt -u nullglob
cd "$OLDPWD"

for p in "${paths[@]}"; do
  if [ -e "$HOME/$p" ] || [ -L "$HOME/$p" ]; then
    mkdir -p "$DEST/$(dirname "$p")"
    cp -a "$HOME/$p" "$DEST/$p"
  else
    echo "skip (missing): $p"
  fi
done

# my own Obsidian plugin; the vault is outside $HOME, so it gets its own folder.
# If the drive isn't mounted, the copy already in the repo stays.
plugin="${OBSIDIAN_VAULT:-/mnt/NewVolume/obsidian vault/Just-Stuff}/.obsidian/plugins/keep-file-explorer"
if [ -d "$plugin" ]; then
  mkdir -p obsidian/keep-file-explorer
  cp "$plugin"/{main.js,manifest.json} obsidian/keep-file-explorer/
else
  echo "skip (missing): $plugin"
fi

# dconf (GTK/GNOME app settings)
command -v dconf >/dev/null && dconf dump / > "$DEST/dconf-dump.ini" || true
# installed flatpaks, for reinstall reference
command -v flatpak >/dev/null && flatpak list --app --columns=application > flatpaks.txt || true

# this repo is public: leave the email address out of the git config
[ ! -f "$DEST/.gitconfig" ] || sed -i '/^[[:space:]]*email[[:space:]]*=/d' "$DEST/.gitconfig"

find "$DEST" -name __pycache__ -prune -exec rm -rf {} +
find "$DEST" \( -name '*.bak' -o -name '*.log' -o -name '*.pre-*' \) -delete
echo "synced."
