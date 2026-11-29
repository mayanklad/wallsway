Name: wallsway
Version: 1.0.0
Release: 1%{?dist}
Summary: Appearance-aware wallpaper rotation for KDE Plasma
License: MIT
Source0: %{name}-%{version}.tar.gz
BuildRequires: cargo, rust, gcc
Requires: python3-pyside6, python3-dbus, python3-gobject, systemd
%description
Wallhaven wallpaper rotation with appearance-aware selection and Qt controls.
%prep
%autosetup
%build
cargo build --release --offline --locked
%install
install -Dm755 target/release/wallsway %{buildroot}%{_bindir}/wallsway
install -Dm755 packaging/desktop/wallsway-gui %{buildroot}%{_bindir}/wallsway-gui
install -Dm644 packaging/desktop/wallsway.desktop %{buildroot}%{_datadir}/applications/wallsway.desktop
install -Dm644 packaging/systemd/wallsway.service %{buildroot}%{_userunitdir}/wallsway.service
sed -i 's|%%h/.local/bin/wallsway|/usr/bin/wallsway|' %{buildroot}%{_userunitdir}/wallsway.service
for mode in default light dark; do
    install -Dm644 assets/branding/tray/$mode.png %{buildroot}%{_datadir}/wallsway/branding/tray/$mode.png
done
install -Dm644 assets/branding/app/icon-128.png %{buildroot}%{_datadir}/wallsway/branding/app/icon-128.png
for size in 16 24 32 48 64 128 256 512; do
    install -Dm644 assets/branding/app/icon-$size.png %{buildroot}%{_datadir}/icons/hicolor/${size}x${size}/apps/wallsway.png
done
%check
cargo test --offline --locked
%files
%license LICENSE
%{_bindir}/wallsway
%{_bindir}/wallsway-gui
%{_datadir}/applications/wallsway.desktop
%{_userunitdir}/wallsway.service

%{_datadir}/wallsway/branding/
%{_datadir}/icons/hicolor/*/apps/wallsway.png
