# Troubleshooting

## Installation fails

Run the installer as your regular desktop user. Check the dependency command in the README and use the system Python with PySide6, dbus-python and PyGObject installed. A working systemd user session is required.

## Rotation or tray issues

Inspect the service without changing it:

```sh
systemctl --user status wallsway.service --no-pager
journalctl --user -u wallsway.service -n 100 --no-pager
~/.local/bin/wallsway status
```

Check Pause/Resume, internet access and search filters. Narrow searches may exhaust eligible wallpapers; broaden filters if necessary. Follow System depends on the desktop portal. Quit from the tray before upgrading or uninstalling.

## Preserve your data

Back up the configuration and data directories listed in the README before troubleshooting. Do not delete state or favorites as a first troubleshooting step. Cache eviction is independent of history and favorites.

When reporting an issue, include Fedora and Plasma versions, WallSway version, reproduction steps and relevant logs. Remove personal paths or sensitive details before sharing logs publicly.

GUI preferences are stored in `~/.config/wallsway/gui.conf`; backend preferences in `~/.config/wallsway/config.toml`. Standard uninstall preserves both. Purge is destructive and requires confirmation.
