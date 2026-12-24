#!/usr/bin/env bash
# Network preparation for the runner; tools/gate.sh remains offline.
set -euo pipefail
cd "$(dirname "$0")/../.."

sudo apt-get update
sudo apt-get install -y build-essential clang-tidy cppcheck gfortran gcc-mingw-w64-x86-64 \
  libffi-platypus-perl octave-dev libperl-critic-perl libtest2-suite-perl \
  octave perltidy wine wine64 qemu-user gcc-aarch64-linux-gnu
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.9.6

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-audit --no-fund \
  eslint@9.39.5 prettier@3.10.1 @types/node@22.20.7 \
  typescript@5.9.3 typescript-eslint@8.74.0
export PATH="$HOME/.local/bin:$HOME/go/bin:$PATH"
printf '%s\n' "$HOME/.local/bin" "$HOME/go/bin" "$JS_TOOLS/node_modules/.bin" >> "$GITHUB_PATH"

export GOMAXPROCS=2 GOFLAGS=-p=2
nice -n 10 go install mvdan.cc/gofumpt@v0.8.0
nice -n 10 go install golang.org/x/tools/cmd/goimports@v0.31.0
nice -n 10 go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
nice -n 10 go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0

nice -n 10 cargo fetch --locked
nice -n 10 cargo fetch --locked --manifest-path capi/Cargo.toml
nice -n 10 cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
