#!/bin/bash
# Im Arbeitsverzeichnis des Projekts nach dem gemeinsamen Build aufrufen.
set -euo pipefail
python3 app/audit.py --release
export LC_ALL=C.UTF-8
d=/tmp/ulapp
m=/tmp/ulmac
for cmd in "$d/tool" "$m/mkfs" "$m/dmg" "$m/hfs";do test -x "$cmd";done
test -s "$d/runtime"
test -s "$m/aarch64.tgz"
test -s "$m/x64.tgz"
(cd app && bash build.sh)
mkdir -p "$d/AppDir"
cp app/release14/AppRun app/release14/menu.sh "$d/AppDir/"
chmod +x "$d/AppDir/"{AppRun,menu.sh}
cp app/{Launcher.jar,flat.jar,gson.jar,logo.png,unitedlizard,apache.txt,lucide.txt,GPL.txt,LGPL.txt,MIT.txt,HINWEISE.txt,credits.txt,Spielhilfe.txt} "$d/AppDir/"
cp -a app/lin/{runtime,horizon,versions} "$d/AppDir/"
cp app/release14/unitedlizard-horizon.desktop "$d/AppDir/"
mkdir -p "$d/AppDir/usr/share/applications" "$d/AppDir/usr/share/icons/hicolor/512x512/apps"
cp app/release14/unitedlizard-horizon.desktop "$d/AppDir/usr/share/applications/"
cp app/logo.png "$d/AppDir/usr/share/icons/hicolor/512x512/apps/unitedlizard-horizon.png"
ln -sf logo.png "$d/AppDir/unitedlizard-horizon.png"
bash app/release14/buildlinux
bash app/release14/test
bash app/release14/windows
true # Reuse reviewed local inputs only.
python3 app/release14/mac.py
bash app/release14/dmg
app/seven/usr/lib/7zip/7z t UnitedLizard-Horizon-1.1-RC5-macOS-Universal.dmg
