#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
: "${SOLIDCRAFT_REF:=v0.70.0}"
mkdir -p wit package dist
if [ ! -s wit/plugin.wit ]; then
  echo "Fetching SolidCraft WIT from ${SOLIDCRAFT_REF}..."
  curl -fL "https://raw.githubusercontent.com/tangency-labs/solidcraft/${SOLIDCRAFT_REF}/crates/craft-plugin/wit/plugin.wit" -o wit/plugin.wit
fi
rustup target add wasm32-unknown-unknown
if ! command -v wasm-tools >/dev/null 2>&1; then cargo install wasm-tools; fi
cargo build --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/woodnest_pro.wasm -o package/woodnest-pro.wasm
cp package/plugin.json dist/plugin.json
cp package/woodnest-pro.wasm dist/woodnest-pro.wasm
mkdir -p dist/woodnest-pro
cp package/plugin.json package/woodnest-pro.wasm dist/woodnest-pro/
if command -v solidcraft-cli >/dev/null 2>&1; then
  solidcraft-cli plugin check dist/woodnest-pro
  solidcraft-cli plugin test . --require-cases
else
  echo "ERROR: solidcraft-cli not found. Package not certified; install the CLI matching the host version." >&2
  exit 2
fi
(cd dist/woodnest-pro && zip -q -r ../woodnest-pro.zip plugin.json woodnest-pro.wasm)
echo "Validated package: dist/woodnest-pro.zip"
