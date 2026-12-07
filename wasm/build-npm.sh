#!/usr/bin/env bash
# Build the wasm32-unknown-unknown module and fill wasm/js/ for `npm pack` / `npm publish`.
# The copied files (fluid-particles.wasm, LICENSE-MIT, LICENSE-APACHE, NOTICE) are git-ignored.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_fluid_particles_wasm.wasm" "$root/wasm/js/fluid-particles.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$f" "$root/wasm/js/$f"
done
echo "build-npm: wasm/js/fluid-particles.wasm and licence files ready"
