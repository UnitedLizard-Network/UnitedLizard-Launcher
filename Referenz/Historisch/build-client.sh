#!/usr/bin/env bash
export HORIZON_GAME_BUILD_ID=0342a42bd8279d6d5ba4b06ef6f3271b797f5667
set -eu
root="$PWD"
tag=nightly-2026-12-25-0342a42
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tar -xzf client-source.tar.gz -C "$work" --strip-components=1
patch --batch --fuzz=0 -p1 -d "$work" < "$root/port/horizon-clipboard.patch"
cd "$work"
export CARGO_PROFILE_FAST_OPT_LEVEL=1 CARGO_PROFILE_FAST_INCREMENTAL=false CARGO_PROFILE_FAST_DEBUG=0 CARGO_PROFILE_FAST_STRIP=debuginfo CARGO_PROFILE_FAST_CODEGEN_UNITS=64
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-1} RUSTFLAGS=''
cargo build --config profile.fast.package.horizon-client.opt-level=0 --config profile.fast.package.horizon-client.codegen-units=256 --locked --profile fast -p horizon-game --bin horizon-client
install -m755 target/fast/horizon-client "$root/lin/versions/$tag/horizon-client"
export WINDRES=x86_64-w64-mingw32-windres AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar
cargo build --config profile.fast.package.horizon-client.opt-level=0 --config profile.fast.package.horizon-client.codegen-units=256 --locked --profile fast -p horizon-game --bin horizon-client --target x86_64-pc-windows-gnu
install -m755 target/x86_64-pc-windows-gnu/fast/horizon-client.exe "$root/win/versions/$tag/horizon-client.exe"
