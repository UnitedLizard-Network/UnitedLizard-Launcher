#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
case "${1:-}" in
  linux|windows)
    cd out/desktop
    export HORIZON_GAME_BUILD_ID=0342a42bd8279d6d5ba4b06ef6f3271b797f5667
    export CARGO_PROFILE_FAST_OPT_LEVEL=1 CARGO_PROFILE_FAST_INCREMENTAL=false CARGO_PROFILE_FAST_DEBUG=0 CARGO_PROFILE_FAST_STRIP=debuginfo CARGO_PROFILE_FAST_CODEGEN_UNITS=64
    export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-1} RUSTFLAGS=''
    flags=()
    if [[ $1 == windows ]]; then
      export WINDRES=x86_64-w64-mingw32-windres AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar
      flags+=(--target x86_64-pc-windows-gnu --config profile.fast.package.windows.opt-level=0 --config profile.fast.package.windows.codegen-units=256)
    fi
    cargo build --config profile.fast.package.horizon-client.opt-level=0 --config profile.fast.package.horizon-client.codegen-units=256 --locked --profile fast -p horizon-game --bin horizon-client "${flags[@]}"
    ;;
  launcher)
    cd out/launcher/launcher
    HORIZON_LAUNCHER_VERSION=0.2.131 HORIZON_LAUNCHER_TAG=launcher@0.2.131 cargo build --locked --release
    ;;
  desktop-mod|mac-mod)
    cd "out/${1%-mod}"
    export CARGO_PROFILE_DEV_DEBUG=0 RUSTFLAGS=''
    cargo build --locked -p cargo-horizon-mod
    cd united
    cargo +1.99.1 test --locked
    ../target/debug/cargo-horizon-mod build --wasm
    ;;
  *) echo "native.sh linux|windows|launcher|desktop-mod|mac-mod" >&2; exit 2 ;;
esac
