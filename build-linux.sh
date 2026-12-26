#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release --locked
mkdir -p dist/linux
cp target/release/system-pulse dist/linux/system-pulse
echo "dist/linux/system-pulse"
