#!/usr/bin/env bash
# Restores the theme exactly as it was before the "Lost Vista" retheme (2026-10-16).
# Only touches what was changed; other settings are left alone.
# Files are overwritten in place (COSMIC watches these dirs, so they are never deleted wholesale).
set -euo pipefail
B="/home/jishnu/.theme-backups/20261016-174520-before-lost-vista"
sync_dir() {  # sync_dir SRC DST : make DST's files identical to SRC's
  local src="$1" dst="$2"
  mkdir -p "$dst"
  (cd "$dst" && find . -type f) | while read -r f; do
    [ -e "$src/$f" ] || rm -f "$dst/$f"
  done
  cp -a "$src/." "$dst/"
}
for d in com.system76.CosmicTheme.Dark com.system76.CosmicTheme.Dark.Builder com.system76.CosmicTerm com.system76.CosmicPanel.Dock com.system76.CosmicTheme.Light com.system76.CosmicTheme.Light.Builder com.system76.CosmicTheme.Mode; do
  sync_dir "$B/cosmic/$d" "$HOME/.config/cosmic/$d"
done
sync_dir "$B/gtk-4.0" "$HOME/.config/gtk-4.0"
cp -a "$B/gtk-3.0/gtk.css" "$HOME/.config/gtk-3.0/gtk.css"
gsettings set org.gnome.desktop.interface color-scheme prefer-dark 2>/dev/null || true
gsettings set org.gnome.desktop.interface gtk-theme adw-gtk3-dark 2>/dev/null || true
echo "Restored. Log out and back in (or restart apps) if anything looks stale."
