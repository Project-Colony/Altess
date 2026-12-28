# Package the Ubuntu 22.04 build without stripping or modifying its binaries.
%global __os_install_post %{nil}
%global _build_id_links none
%global debug_package %{nil}

Name:           altess
Version:        %{altess_version}
Release:        1
Summary:        Unofficial Steam client written in Rust
License:        GPL-3.0-or-later AND MIT
URL:            https://github.com/Project-Colony/Altess
Source0:        Altess-Linux-x86_64.tar.gz
ExclusiveArch:  x86_64
Requires:       libglvnd-glx, libxkbcommon, libxkbcommon-x11
Requires:       libX11, libXcursor, libXi, libXrandr, libwayland-client
Recommends:     (ffmpeg-free or ffmpeg)
Recommends:     pulseaudio-libs
Recommends:     webkit2gtk4.1

%description
Altess is a native Steam client with store, library, downloads, friends
and chat, and game launching with Steam features.

%prep
%setup -q -n Altess-Linux-x86_64

%install
install -d "%{buildroot}/opt/altess" "%{buildroot}%{_bindir}"
install -pm755 altess steamhost libVkLayer_altess_overlay.so libaltess_htmlsurface.so altess-html-helper "%{buildroot}/opt/altess/"
if [ -f libSDL3.so.0 ]; then
    install -pm755 libSDL3.so.0 "%{buildroot}/opt/altess/"
fi
for dll in steamclient64.dll steamclient32.dll; do
    if [ -f "$dll" ]; then
        install -pm644 "$dll" "%{buildroot}/opt/altess/"
    fi
done
ln -s ../../opt/altess/altess "%{buildroot}%{_bindir}/altess"
install -Dm644 icon-256.png "%{buildroot}%{_datadir}/icons/hicolor/256x256/apps/altess.png"
install -Dm644 altess-icon.svg "%{buildroot}%{_datadir}/icons/hicolor/scalable/apps/altess.svg"
install -Dm644 /dev/stdin "%{buildroot}%{_datadir}/applications/altess.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=Altess
GenericName=Steam client
Comment=Unofficial Steam client written in Rust
Exec=altess
Icon=altess
Terminal=false
Categories=Game;
StartupWMClass=Altess
StartupNotify=true
SingleMainWindow=true
DESKTOP

%files
%license LICENSE LICENSE-MIT
%doc README.md
/opt/altess/
%{_bindir}/altess
%{_datadir}/applications/altess.desktop
%{_datadir}/icons/hicolor/256x256/apps/altess.png
%{_datadir}/icons/hicolor/scalable/apps/altess.svg
