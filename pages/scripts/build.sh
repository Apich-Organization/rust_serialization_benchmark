#!/usr/bin/env bash
set -euo pipefail
export MSYS_NO_PATHCONV=1
cd "$(dirname "$0")/.."

MODE="${1:-release}"

echo "▸ building client bundle (wasm)"
if [ "$MODE" = "dev" ]; then
  trunk build --features hydrate
else
  trunk build --release --features hydrate -M
fi
rm -f build/pkg/index.html

echo "▸ prerendering pages"
cargo run --quiet --features ssr --bin ssg -- dist /pkg/apich-benchmark-site.js /assets/css/style.css

echo "▸ done: $(find dist -name 'index.html' | wc -l) pages"
