#!/bin/sh
# Builds Money Grove for Windows from Linux, and its installer.
# Needs: Rust (nightly features through RUSTC_BOOTSTRAP), the x86_64-pc-windows-gnu target and rust-src,
# MinGW-w64 (x86_64-w64-mingw32-gcc and g++) and NSIS (makensis).
set -e
cd "$(dirname "$0")"
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
export RUSTC_BOOTSTRAP=1
mkdir -p build out
# The core's checks run on this computer; the program itself is built for Windows.
(cd ../core && cargo test --target "$(rustc -vV | sed -n 's/host: //p')" -Z build-std=std,panic_abort)
cargo build --release
cp "${CARGO_TARGET_DIR:-target}/x86_64-pc-windows-gnu/release/MoneyGrove.exe" "build/Money Grove.exe"
cp "README.txt" build/
cp "help/Money Grove Help.html" build/
makensis -V2 -DVERSION="$VERSION" -DOUTDIR="$PWD/out" -DBUILD="$PWD/build" installer/MoneyGrove.nsi
echo "Built out/Money Grove Setup $VERSION.exe"
