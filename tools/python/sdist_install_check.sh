#!/usr/bin/env bash
# Install the source package in a new virtual environment with no C library and replay the fixtures.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail
folder="${1:?folder with the .tar.gz}"
results="${2:?results file}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
folder="$(cd "$folder" && pwd)"
results="$(cd "$(dirname "$results")" && pwd)/$(basename "$results")"
sdists=("$folder"/pyrmathfluidparticles-*.tar.gz)
[ "${#sdists[@]}" -eq 1 ] && [ -f "${sdists[0]}" ] || { echo "sdist check: expected one .tar.gz in $folder" >&2; exit 1; }
sdist="${sdists[0]}"
work="$(mktemp -d)"
trap 'python3 -I -c "import shutil,sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$work"' EXIT
unset RICEMATH_FLUID_PARTICLES_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
if [ -x "$work/venv/bin/python" ]; then vpy="$work/venv/bin/python"; else vpy="$work/venv/Scripts/python"; fi
if "$vpy" -c 'import maturin' >/dev/null 2>&1; then
  "$vpy" -m pip install -q --no-deps --no-build-isolation "$sdist"
else
  # maturin is a program only: unpack, build the wheel offline, install it.
  mkdir "$work/unpacked"
  tar -xzf "$sdist" -C "$work/unpacked"
  src=("$work/unpacked"/*/)
  (cd "${src[0]}" && CARGO_TARGET_DIR="$work/target" maturin build --release --offline --out "$work/wheels")
  "$vpy" -m pip install -q --no-deps "$work"/wheels/*.whl
fi
cd "$work"
site="$("$vpy" -I -c 'import importlib.util as u, pathlib; print(pathlib.Path(u.find_spec("pyrmathfluidparticles").origin).parent)')"
if [ -e "$site/_lib" ]; then
  echo "sdist check: _lib/ exists in the install: $site/_lib" >&2
  exit 1
fi
# The ctypes layer must have loaded the module file.
"$vpy" -I -c '
import pyrmathfluidparticles._native as n
module = n.module_file()
assert module is not None, "module file not found"
assert n.LIB._name == str(module), f"ctypes layer loaded {n.LIB._name}, not {module}"
print("sdist check: C functions loaded from", module)
'
RICEMATH_FLUID_PARTICLES_RESULTS="$results" "$vpy" -m pytest -q -p no:cacheprovider --rootdir "$work" --noconftest \
  "$root/python/tests/test_replay.py"
