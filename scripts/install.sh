#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")/.."
if [[ $EUID -eq 0 ]]; then echo 'Run this installer as your desktop user, not root.' >&2; exit 1; fi
for tool in cargo rustc python3 systemctl install; do
    command -v "$tool" >/dev/null || { echo "Required command missing: $tool" >&2; exit 1; }
done
python3 -c 'import tomllib; import PySide6.QtWidgets; import dbus.service; from dbus.mainloop.glib import DBusGMainLoop; from gi.repository import GLib' || { echo 'Required Python modules missing. On Fedora install python3-pyside6 python3-dbus python3-gobject and use Python 3.11+.' >&2; exit 1; }
systemctl --user show-environment >/dev/null || { echo 'A working systemd user session is required.' >&2; exit 1; }
# Require the tested dependency graph.
[[ -f Cargo.lock ]] || { echo "Cargo.lock missing; obtain a complete source archive." >&2; exit 1; }
cargo build --release --locked
cargo test --all-targets --locked
bin="$HOME/.local/bin"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
config="${XDG_CONFIG_HOME:-$HOME/.config}"
# Migrate the old daemon-only login preference to desktop autostart.
legacy_autostart=false
if systemctl --user is-enabled --quiet wallsway.service; then legacy_autostart=true; fi
if systemctl --user is-active --quiet wallsway.service; then systemctl --user stop wallsway.service; fi
install -Dm755 target/release/wallsway "$bin/wallsway"
install -Dm755 packaging/desktop/wallsway-gui "$bin/wallsway-gui"
for mode in default light dark; do
    install -Dm644 "assets/branding/tray/$mode.png" "$data/wallsway/branding/tray/$mode.png"
done
install -Dm644 assets/branding/app/icon-128.png "$data/wallsway/branding/app/icon-128.png"
for size in 16 24 32 48 64 128 256 512; do
    install -Dm644 "assets/branding/app/icon-$size.png" "$data/icons/hicolor/${size}x${size}/apps/wallsway.png"
done
install -Dm644 packaging/desktop/wallsway.desktop "$data/applications/wallsway.desktop"
# Desktop launchers do not necessarily inherit ~/.local/bin in PATH.
python3 - "$data/applications/wallsway.desktop" "$bin/wallsway-gui" <<'PYCODE'
import sys
from pathlib import Path
p = Path(sys.argv[1])
exe = sys.argv[2].replace("\\", "\\\\").replace('"', '\\"').replace("%", "%%")
p.write_text(p.read_text().replace("Exec=wallsway-gui", 'Exec="' + exe + '"'))
PYCODE
install -Dm644 packaging/systemd/wallsway.service "$config/systemd/user/wallsway.service"
systemctl --user daemon-reload
if "$legacy_autostart"; then
    install -Dm644 "$data/applications/wallsway.desktop" "$config/autostart/wallsway.desktop"
    sed -i '/^Exec=/s/$/ --autostart/' "$config/autostart/wallsway.desktop"
    systemctl --user disable wallsway.service
fi
printf 'Installed WallSway. Launch from the application menu or %s/wallsway-gui. Rotation is not started automatically.\n' "$bin"
