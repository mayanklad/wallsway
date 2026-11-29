# Packaging and platform support

WallSway supports per-user source installation on Fedora KDE Plasma 6 Wayland. See the [README](../README.md) for dependencies and installation instructions.

The installer uses the bundled Cargo.lock and builds and tests with locked dependencies. It installs the application under the user's home directory, with desktop integration and a systemd user service. Python and Qt dependencies are supplied by the operating system.

The RPM specification is experimental and is not a supported installation method. System-wide installation and autostart paths have not been validated. Prebuilt binaries are not provided.

See [third-party licensing](licensing.md) for distribution terms.
