#!/bin/sh
set -eu
umask 077
image=$1
case "$image" in /*) ;; *) exit 0;; esac
[ -x "$image" ] && [ -f "$image" ] || exit 0
case "${XDG_DATA_HOME:-}" in /*) root=$XDG_DATA_HOME;; *) root=$HOME/.local/share;; esac
menu=$root/applications
assets=$root/unitedlizard-horizon/appimage
icon=$assets/unitedlizard.png
entry=$menu/unitedlizard-horizon.desktop
case "$image$root" in *'
'*|*"$(printf '\r')"*) echo 'Unzulässiger Zeilenumbruch im Dateipfad' >&2; exit 1;; esac
mkdir -p "$assets" "$menu"
# A private staging directory on the destination filesystem prevents partial installs.
apps="$HOME/Applications"
mkdir -p "$apps"
if command -v flock >/dev/null;then
 exec 8>"$assets/install.lock"
 flock -w 120 8
fi
dest="$apps/UnitedLizard-1.1-RC5.AppImage"
if [ ! "$image" -ef "$dest" ];then
 if [ -L "$dest" ] || { [ -e "$dest" ] && { [ ! -f "$dest" ] || ! cmp -s "$image" "$dest"; }; };then
  digest=$(sha256sum <"$image" | cut -c1-16)
  dest="$apps/UnitedLizard-1.1-RC5-$digest.AppImage"
 fi
 if [ ! -e "$dest" ] && [ ! -L "$dest" ];then
  stage=$(mktemp -d "$apps/.ul-install-XXXXXXXX")
  trap 'rm -rf "$stage"' EXIT
  cp -- "$image" "$stage/image"
  chmod 755 "$stage/image"
  cmp -s "$image" "$stage/image"
  mv -nT "$stage/image" "$dest"
  rm -rf "$stage"
  trap - EXIT
 fi
 [ ! -L "$dest" ] && [ -f "$dest" ] && cmp -s "$image" "$dest" || exit 1
fi
[ -x "$dest" ] || chmod u+x "$dest"
image=$dest
if [ -L "$entry" ];then echo "Verknüpfung ist ein symbolischer Link, übersprungen" >&2;exit 1;fi
if [ -e "$entry" ] && ! grep -Fxq 'X-UnitedLizard-AppImage=true' "$entry";then
 if grep -Fxq "Exec=\"$HOME/.local/opt/unitedlizard-horizon/unitedlizard\"" "$entry" && grep -Fxq 'Name=UnitedLizard Launcher' "$entry";then
  if [ ! -e "$assets/installer.desktop.bak" ];then cp -n "$entry" "$assets/installer.desktop.bak";fi
 else
  echo 'Eigener Menüeintrag bleibt unverändert' >&2;exit 0
 fi
fi
tmp=$(mktemp -d "$assets/.update-XXXXXXXX")
trap 'rm -rf "$tmp"' EXIT
if ! cmp -s logo.png "$icon";then
 cp logo.png "$tmp/logo.png"
 mv -fT "$tmp/logo.png" "$icon"
fi
# Escape Exec quoting first, then desktop string escapes.
exe=$(printf '%s' "$image" | sed 's/[\\"$`]/\\&/g;s/%/%%/g;s/\\/\\\\/g')
png=$(printf '%s' "$icon" | sed 's/\\/\\\\/g')
mode=
case "$PWD" in */appimage_extracted_*) mode=' --appimage-extract-and-run';; esac
cat >"$tmp/entry.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=UnitedLizard Launcher
Comment=UnitedLizard Night 1.1 RC5
Exec="$exe"$mode
Icon=$png
Terminal=false
Categories=Game;
StartupWMClass=Launcher
StartupNotify=true
X-UnitedLizard-AppImage=true
EOF
if ! cmp -s "$tmp/entry.desktop" "$entry";then
 mv -fT "$tmp/entry.desktop" "$entry"
 echo 'UnitedLizard im Anwendungsmenü registriert'
 if command -v update-desktop-database >/dev/null;then update-desktop-database "$menu" || :;fi
fi
