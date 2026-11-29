# Architecture

WallSway separates wallpaper management from desktop controls.

| Component | Responsibility |
|---|---|
| Rust engine (`src/`) | Wallhaven discovery, wallpaper selection, image validation, history, favorites, cache and rotation scheduling |
| PySide6 GUI (`packaging/desktop/wallsway-gui`) | Preferences, previews, history and favorites, tray controls |
| systemd user service | Background rotation daemon |
| Session D-Bus | KDE wallpaper integration and native StatusNotifierItem tray integration |
| Desktop portal | System color scheme detection |

The GUI invokes the Rust command-line interface. Configuration is stored in TOML, GUI preferences in an INI file and persistent wallpaper state in JSON. Favorites are stored separately from the managed cache. See the [README](../README.md) for data locations.

Normal mode does not score or filter candidates by appearance. Other modes select wallpapers according to their appearance; Follow System uses the desktop color scheme. History helps avoid repetition, with eligible older wallpapers available as a fallback. Background prefetch prepares candidates without applying them while rotation is paused.
