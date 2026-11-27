#!/usr/bin/env bash
# Install Cost Projection for the current user and register it in the application menu.
# Usage: packaging/install.sh [--uninstall]
set -euo pipefail

APP_ID=cost_projection
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APPS_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
DESKTOP_FILE="$APPS_DIR/$APP_ID.desktop"
BIN="${CARGO_HOME:-$HOME/.cargo}/bin/$APP_ID"

refresh_menu() {
    command -v update-desktop-database >/dev/null && update-desktop-database "$APPS_DIR" || true
    command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true
}

if [[ "${1:-}" == "--uninstall" ]]; then
    rm -f "$DESKTOP_FILE"
    cargo uninstall "$APP_ID" || true
    refresh_menu
    echo "Uninstalled $APP_ID."
    exit 0
fi

cargo install --path "$ROOT" --locked

mkdir -p "$APPS_DIR"
sed "s|@BIN@|$BIN|" "$ROOT/packaging/$APP_ID.desktop" > "$DESKTOP_FILE"
chmod 644 "$DESKTOP_FILE"

if command -v desktop-file-validate >/dev/null; then
    desktop-file-validate "$DESKTOP_FILE"
fi
refresh_menu

echo "Installed $BIN"
echo "Menu entry: $DESKTOP_FILE"
