#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tar -xzf client-source.tar.gz -C "$work" --strip-components=1
patch --batch --fuzz=0 -p1 -d "$work" < "$root/port/horizon-clipboard.patch"
cp -r port/united "$work/united"
grep -q 'Screen::Paused => "paused"' "$work/crates/horizon-client/src/game.rs" || { echo "Menükennung in Horizon prüfen"; exit 1; }
cd "$work"
rustup toolchain install 1.99.1 --profile minimal --component rust-src --target wasm32-unknown-unknown
CARGO_PROFILE_DEV_DEBUG=0 RUSTFLAGS='' cargo build -p cargo-horizon-mod --locked
cd united
CARGO_PROFILE_DEV_DEBUG=0 RUSTFLAGS='' cargo +1.99.1 test
../target/debug/cargo-horizon-mod build --wasm
cp target/horizon-mod/unitedlizard.hmod "$root/builtin/"
echo 'Mod fertig. Im Projektordner bash build.sh starten.'
