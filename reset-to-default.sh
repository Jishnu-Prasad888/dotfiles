#!/usr/bin/env bash
# Put COSMIC's own dock, top panel and Alt+Tab switcher back.
# Usage: ./reset-to-default.sh all|dock|panel|switcher
set -euo pipefail
C="$HOME/.config/cosmic"
STOCK=/usr/share/cosmic

# Files are overwritten in place because COSMIC watches these folders.
stock_bar() {  # stock_bar Dock|Panel
  local id="com.system76.CosmicPanel.$1" f
  mkdir -p "$C/$id/v1"
  cp "$STOCK/$id/v1/"* "$C/$id/v1/"
  for f in "$C/$id/v1/"*; do
    [ -e "$STOCK/$id/v1/${f##*/}" ] || rm -f "$f"
  done
}

dock() { stock_bar Dock; echo "Dock: back to default."; }

panel() {
  stock_bar Panel
  rm -f "$C/com.system76.CosmicPanelButton/v1/configs" \
        "$C/com.system76.CosmicAppletTime/v1/show_weekday" \
        "$C/com.system76.CosmicAppletBattery/v1/show_percentage" \
        "$C/com.system76.CosmicAppletAudio/v1/show_media_controls_in_top_panel"
  echo "Panel: back to default."
}

switcher() {
  rm -f "$C/com.system76.CosmicSettings.Shortcuts/v1/system_actions" \
        "$HOME/.config/autostart/cosmic-alttab.desktop" \
        "$HOME/.local/bin/cosmic-alttab"
  pkill -u "$(id -u)" -f "^$HOME/.local/bin/cosmic-alttab" || true
  echo "Alt+Tab: back to default."
}

case "${1:-}" in
  dock|panel|switcher) "$1" ;;
  all) dock; panel; switcher ;;
  *) echo "Usage: $0 all|dock|panel|switcher" >&2; exit 2 ;;
esac
