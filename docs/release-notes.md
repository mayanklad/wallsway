# WallSway v1.0.0

A desktop that flows with you. WallSway brings automatic Wallhaven wallpaper rotation, five appearance modes, history, favorites and native tray controls to KDE Plasma 6 on Wayland.

Normal mode does not filter or weight wallpapers by appearance. Follow System adapts to the desktop color scheme. Successful manual changes restart the active countdown; pause and resume preserve user control.

## Platform support

The supported installation method is the per-user source installer on Fedora KDE Plasma 6 Wayland. Other desktop environments and distributions have not been validated. RPM packaging is experimental; prebuilt binaries are not provided.

## Installation and data

See the [installation guide](../README.md). Quit WallSway before upgrading or uninstalling. Standard uninstall preserves preferences, history, favorites and cache; confirmed purge permanently removes application-owned data.

## Dependency information

The Rust dependency inventory is available in [third-party-rust.tsv](third-party-rust.tsv). See [licensing](licensing.md) for third-party terms. The locked dependency set includes maintenance advisories for zbus_names 4.3.5, zvariant 5.15.1 and zvariant_derive 5.15.1 (RUSTSEC-2026-0371, RUSTSEC-2026-0370 and RUSTSEC-2026-0372 respectively), as reported by the dependency audit. Advisory status can change.
