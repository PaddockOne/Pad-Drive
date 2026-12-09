#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked -p glassftp-web --target wasm32-unknown-unknown --release
mkdir -p dist/pkg
if [ -x .tools/bin/wasm-bindgen ]; then
  .tools/bin/wasm-bindgen --target web --out-dir dist/pkg target/wasm32-unknown-unknown/release/glassftp_web.wasm
else
  wasm-bindgen --target web --out-dir dist/pkg target/wasm32-unknown-unknown/release/glassftp_web.wasm
fi
cp assets/index.html assets/boot.js assets/bridge.js assets/style.css assets/pad-theme.css assets/favicon.svg assets/logo.svg dist/
mkdir -p dist/fonts
cp assets/fonts/* dist/fonts/

cp assets/pad-switcher.css assets/pad-navigation.js assets/pad-navigation.css assets/pad-suite-links.json assets/lucide-license.txt dist/
mkdir -p dist/suite-logos
cp assets/suite-logos/* dist/suite-logos/
