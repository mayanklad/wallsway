![WallSway](assets/branding/social/github-banner.png)

# WallSway

A desktop that flows with you.

WallSway is a wallpaper manager for KDE Plasma 6 on Wayland, with a Rust backend, Qt 6 desktop controls and Wallhaven discovery. WallSway is distributed as source code for local installation.

## Features

- Automatic rotation, manual Next and Previous, and persistent Pause/Resume.
- Five wallpaper modes: Normal (no appearance filtering), Light, Dark, Balanced and Follow System.
- Wallhaven search URLs or custom search filters, with SFW defaults.
- History, favorites, blacklist, cache management and background prefetch.
- Native tray controls, optional login autostart and independent tray icon styles.
- Successful manual changes and interval changes restart the active countdown. Resume keeps the current wallpaper and starts a full interval.

## Install on Fedora KDE

Use a regular desktop user, not root. A Plasma 6 Wayland session, working user systemd and session D-Bus, internet access, Python 3.11+ and a recent stable Rust toolchain supporting edition 2024 are required.

```sh
sudo dnf install cargo rust gcc python3-pyside6 python3-dbus python3-gobject
```

Extract the source archive, enter the `wallsway` directory and run:

```sh
./scripts/install.sh
```

Launch WallSway from the application menu or `~/.local/bin/wallsway-gui`. The installer builds and tests before replacing installed files. Other distributions and desktop environments have not been validated.

## Usage

Choose a wallpaper mode and search preferences, set the rotation interval and save. Close the window to keep WallSway in the tray; Quit stops the GUI and rotation service. Pause stops automatic changes but leaves manual controls available. Favorites are stored separately from the cache. History is used for repetition avoidance; when unseen candidates are exhausted, an older eligible wallpaper may be reused.

For CLI commands, run `~/.local/bin/wallsway --help`.

## Upgrade or uninstall

Quit WallSway from its tray before running the installer from a fresh source directory. No uninstall is needed for upgrades. To remove the installed application, quit it and run `./scripts/uninstall.sh`. Preferences, history, favorites and cache are retained. Use `./scripts/uninstall.sh --purge` to permanently remove application-owned data after confirmation, or `--help` for options. Quit the GUI before either mode; removal aborts if it is still running.

Default data locations (XDG overrides are supported):

| Purpose | Location |
|---|---|
| Backend configuration | `~/.config/wallsway/config.toml` |
| GUI preferences | `~/.config/wallsway/gui.conf` |
| State | `~/.local/share/wallsway/state.json` |
| Favorites | `~/.local/share/wallsway/favorites/` |
| Cache | `~/.cache/wallsway/` |

## Documentation

- [Troubleshooting](docs/troubleshooting.md)
- [Architecture](docs/architecture.md)
- [Packaging and platform support](docs/packaging.md)
- [Third-party licensing](docs/licensing.md)
- [Release notes](docs/release-notes.md)
- [Changelog](CHANGELOG.md)

## License

WallSway source is MIT licensed; see [LICENSE](LICENSE). Third-party dependencies retain their own licenses. Wallpapers are subject to their respective rights; WallSway is not affiliated with Wallhaven or KDE.

Legacy Qt preferences in `~/.config/WallSway/WallSway.conf` are copied on first launch if the new file is absent; the original is retained as a backup until purge. An empty runtime lock may remain for safe single-instance coordination.
