#!/usr/bin/env bash
# Wheel step of tools/gate.sh: build the maturin wheel (pyo3 module and ctypes layer), install it
# in a fresh virtual environment, check that pyrmathfluidparticles._native_pyo3 is the module in use,
# and replay the fixtures through it. Offline. Needs target/python/fixture_results.tsv.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
ROOT="$(pwd)"
command -v maturin >/dev/null 2>&1 || {
  printf 'gate: ERROR: required tool maturin is missing (wheel step cannot run)\n' >&2
  exit 1
}
if [ ! -s target/python/fixture_results.tsv ]; then
  mkdir -p target/python
  cargo run --offline --locked --quiet -p ricemath-fluid-particles-wasm --example fixture_results \
    > target/python/fixture_results.tsv
fi

# The ctypes layer loads the C library from pyrmathfluidparticles/_lib/ (git-ignored build copy).
cargo build --offline --locked --release --quiet -p ricemath-fluid-particles-capi
mkdir -p python/pyrmathfluidparticles/_lib target/wheels
# The wheel carries the licence files and NOTICE (git-ignored copies in python/).
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$f" "python/$f"; done
cp target/release/libricemath_fluid_particles_capi.so python/pyrmathfluidparticles/_lib/
# maturin writes the wheel again under the same name; drop old wheels so exactly one remains.
python3 -I -c 'import pathlib, sys; [p.unlink() for p in pathlib.Path(sys.argv[1]).glob("*.whl")]' target/wheels
CARGO_TARGET_DIR="$ROOT/target/pyo3" maturin build --release --offline --quiet \
  -m python/pyo3/Cargo.toml --out target/wheels

python3 -I - target/wheels <<'PYWHEEL'
import pathlib
import sys
import zipfile

folder = pathlib.Path(sys.argv[1])
wheels = sorted(folder.glob("pyrmathfluidparticles-0.1.2-cp311-abi3-*.whl"))
others = sorted(p.name for p in folder.iterdir())
if len(wheels) != 1 or len(others) != 1:
    sys.exit(f"wheel: expected exactly one pyrmathfluidparticles-0.1.2-cp311-abi3-*.whl, found {others}")
archive = zipfile.ZipFile(wheels[0])
names = set(archive.namelist())
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    inside = [n for n in names if n.endswith("/" + name)]
    if len(inside) != 1 or archive.read(inside[0]) != pathlib.Path(name).read_bytes():
        sys.exit(f"wheel: {wheels[0].name} must hold {name} equal to the root file")
need = {
    "pyrmathfluidparticles/__init__.py",
    "pyrmathfluidparticles/_native.py",
    "pyrmathfluidparticles/_functions.py",
    "pyrmathfluidparticles/_laws.py",
    "pyrmathfluidparticles/_errors.py",
}
missing = sorted(need - names)
if missing:
    sys.exit(f"wheel: {wheels[0].name} misses ctypes layer files {missing}")
if not [n for n in names if n.startswith("pyrmathfluidparticles/_native_pyo3.") and ".abi3." in n]:
    sys.exit(f"wheel: {wheels[0].name} holds no abi3 pyrmathfluidparticles/_native_pyo3 module")
if not [n for n in names if n.startswith("pyrmathfluidparticles/_lib/") and "capi" in n]:
    sys.exit(f"wheel: {wheels[0].name} holds no C library under pyrmathfluidparticles/_lib/")
print(f"wheel: {wheels[0].name}")
PYWHEEL

python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install -q --no-deps --no-index target/wheels/pyrmathfluidparticles-0.1.2-cp311-abi3-*.whl
WHEEL="$(printf '%s\n' "$ROOT"/target/wheels/pyrmathfluidparticles-0.1.2-cp311-abi3-*.whl)"
# Run from target/ (outside python/) with no override and no import path: the installed wheel is tested.
(cd target && env -u RICEMATH_FLUID_PARTICLES_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_FLUID_PARTICLES_RESULTS="$ROOT/target/python/fixture_results.tsv" \
  RICEMATH_FLUID_PARTICLES_WHEEL="$WHEEL" \
  wheel-venv/bin/python -m pytest -q -p no:cacheprovider --rootdir . --noconftest \
  "$ROOT/python/tests/test_replay.py" "$ROOT/python/tests/test_pyo3_wheel.py")
