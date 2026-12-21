#!/usr/bin/env bash
# Build cosmic-alttab, start it at login and point Alt+Tab and Super+Tab at it.
# Usage: ./install.sh [--uninstall]
set -euo pipefail
cd "$(dirname "$0")"
bin="$HOME/.local/bin/cosmic-alttab"
autostart="$HOME/.config/autostart/cosmic-alttab.desktop"
actions="$HOME/.config/cosmic/com.system76.CosmicSettings.Shortcuts/v1/system_actions"

if [ "${1:-}" = --uninstall ]; then
  if [ -e "$actions" ] && grep -q cosmic-alttab "$actions"; then
    if [ "$(grep -c '^ *[A-Za-z]*:' "$actions")" -le 2 ]; then
      rm -f "$actions"
    else
      echo "Other shortcuts are set in $actions; remove the two cosmic-alttab lines by hand."
    fi
  fi
  rm -f "$autostart" "$bin" "$bin-held"
  pkill -u "$(id -u)" -f "^$bin" || true
  echo "Removed. COSMIC's own switcher is back."
  if [ -e /usr/local/bin/cosmic-alttab-held ]; then
    echo "Also run: sudo rm /usr/local/bin/cosmic-alttab-held"
  fi
  exit
fi

cargo build --release --locked
install -Dm755 "${CARGO_TARGET_DIR:-target}/release/cosmic-alttab" "$bin"
install -Dm755 "${CARGO_TARGET_DIR:-target}/release/cosmic-alttab-held" "$bin-held"

mkdir -p "$(dirname "$autostart")" "$(dirname "$actions")"
cat > "$autostart" <<EOF
[Desktop Entry]
Type=Application
Name=Alt+Tab switcher
Comment=COSMIC window switcher with previews
Exec=$bin
Icon=preferences-system-windows
Terminal=false
NoDisplay=true
EOF

if [ -e "$actions" ] && ! grep -q cosmic-alttab "$actions"; then
  echo "You already have custom system actions in $actions."
  echo "Add these two lines to it yourself:"
  echo "    WindowSwitcher: \"$bin alt-tab || cosmic-launcher alt-tab\","
  echo "    WindowSwitcherPrevious: \"$bin shift-alt-tab || cosmic-launcher shift-alt-tab\","
else
  cat > "$actions" <<EOF
{
    WindowSwitcher: "$bin alt-tab || cosmic-launcher alt-tab",
    WindowSwitcherPrevious: "$bin shift-alt-tab || cosmic-launcher shift-alt-tab",
}
EOF
fi

pkill -u "$(id -u)" -f "^$bin" || true
setsid "$bin" >/dev/null 2>&1 &
echo "Installed. Try Alt+Tab."
if ! cmp -s "$bin-held" /usr/local/bin/cosmic-alttab-held; then
  echo "To keep moving while Tab is held down, also run (see README.md):"
  echo "    sudo install -o root -g input -m 2755 $bin-held /usr/local/bin/"
fi
