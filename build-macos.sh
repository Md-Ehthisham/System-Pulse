#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release --locked
mkdir -p "dist/System Pulse.app/Contents/MacOS"
cp target/release/system-pulse "dist/System Pulse.app/Contents/MacOS/system-pulse"
cp mac/Info.plist "dist/System Pulse.app/Contents/Info.plist"
echo "dist/System Pulse.app"
