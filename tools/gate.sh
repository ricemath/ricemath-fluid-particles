#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
fail() {
  printf 'gate: ERROR: %s\n' "$*" >&2
  exit 1
}
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local installed line found=0
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  while IFS= read -r line || [ -n "$line" ]; do
    if [ "$line" = "$1" ]; then
      found=1
    fi
  done <<< "$installed"
  if [ "$found" -ne 1 ]; then
    fail "required Rust target $1 is not installed (rustup target add $1)"
  fi
}
check_workflow_pins() {
  local dir="$1" workflow line restore=0
  local uses_re='^[[:space:]]*(-[[:space:]]*)?uses:'
  local pin_re='^[[:space:]]*(-[[:space:]]*)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)*@[0-9a-fA-F]{40} # [^[:space:]].*$'
  if ! shopt -q nullglob; then
    restore=1
  fi
  shopt -s nullglob
  if [ -d "$dir" ]; then
    for workflow in "$dir"/*.yml; do
      while IFS= read -r line || [ -n "$line" ]; do
        if [[ "$line" =~ $uses_re ]] && [[ ! "$line" =~ $pin_re ]]; then
          fail "workflow action is not pinned by full commit hash: ${workflow}: ${line}"
        fi
      done < "$workflow"
    done
  fi
  if [ "$restore" -eq 1 ]; then
    shopt -u nullglob
  fi
}

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove \
  python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
for module in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$module" ] || fail "required JavaScript module $module is missing"
done
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
check_workflow_pins .github/workflows

step "wheels.yml publishes on py-v* tags only, through the pypi environment"
python3 -I - <<'PYWHEELS'
import pathlib
import re
import sys

text = pathlib.Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
errors = []
on_block = re.search(r"^on:\n((?:  .*\n|\n)+?)^\S", text + "\n", re.M)
triggers = on_block.group(1) if on_block else ""
if 'tags: ["py-v*"]' not in triggers:
    errors.append("wheels.yml must trigger on tags py-v*")
if not re.search(r"^  workflow_dispatch:", triggers, re.M):
    errors.append("wheels.yml must keep workflow_dispatch")
if re.search(r'"v\*"', text):
    errors.append("wheels.yml must not trigger on the v* tag")
jobs = re.split(r"^  (?=[A-Za-z0-9_-]+:\n)", text.split("\njobs:\n", 1)[1], flags=re.M)
blocks = {}
for job in jobs:
    name = job.split(":", 1)[0].strip()
    if name:
        blocks[name] = job
if "publish" not in blocks:
    errors.append("wheels.yml must have a publish job")
else:
    publish = blocks["publish"]
    needs = re.search(r"^    needs: \[(.*)\]", publish, re.M)
    build_jobs = [name for name in blocks if name != "publish"]
    if not needs or not build_jobs:
        errors.append("publish must need the build jobs")
    else:
        for name in [item.strip() for item in needs.group(1).split(",")]:
            if name not in build_jobs:
                errors.append(f"publish needs unknown job {name}")
        if set(build_jobs) - {item.strip() for item in needs.group(1).split(",")}:
            errors.append("publish must need every build job")
    if "startsWith(github.ref, 'refs/tags/py-v')" not in publish:
        errors.append("publish must run only for refs/tags/py-v")
    if "name: pypi\n      url: https://pypi.org/p/pyrmathfluidparticles\n" not in publish:
        errors.append("publish must use environment pypi with the pyrmathfluidparticles url")
    if "pattern: wheels-*" not in publish or "merge-multiple: true" not in publish:
        errors.append("publish must download the wheels-* artifacts")
    if "python/pyproject.toml" not in publish or "GITHUB_REF_NAME#py-v" not in publish:
        errors.append("publish must check the version against the tag")
    if "pyrmathfluidparticles-*" not in publish:
        errors.append("publish must check the dist file names")
    if "pypa/gh-action-pypi-publish@" not in publish or "packages-dir: dist" not in publish:
        errors.append("publish must publish with pypa/gh-action-pypi-publish")
for name, job in blocks.items():
    if ("id-token: write" in job) != (name == "publish"):
        errors.append(f"id-token: write is allowed only in publish, found in {name}")
if "secrets." in text:
    errors.append("wheels.yml must not use secrets")
if errors:
    for error in errors:
        print(f"wheels.yml: {error}", file=sys.stderr)
    sys.exit(1)
PYWHEELS

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PYRELEASE'
import json
import pathlib
import re
import sys

try:
    citation = pathlib.Path("CITATION.cff").read_text(encoding="utf-8")
    metadata = json.loads(pathlib.Path(".zenodo.json").read_text(encoding="utf-8"))

    def scalar(key):
        values = re.findall(r"^" + re.escape(key) + r":\s*([^\n]+)$", citation, re.M)
        if len(values) != 1:
            raise ValueError(f"CITATION.cff must have one {key}")
        value = values[0].strip()
        if value.startswith('"'):
            return json.loads(value)
        if value.startswith("'") and value.endswith("'"):
            return value[1:-1].replace("''", "'")
        return value

    if scalar("cff-version") != "1.2.0":
        raise ValueError("CITATION.cff cff-version must be 1.2.0")
    title = scalar("title")
    if not isinstance(title, str) or not title.strip() or metadata.get("title") != title:
        raise ValueError("release titles must be nonempty and equal")
    if scalar("license") != "MIT OR Apache-2.0" or metadata.get("license") != "MIT OR Apache-2.0":
        raise ValueError("release licenses must be MIT OR Apache-2.0")
    for key in ("doi", "publication_date"):
        if metadata.get(key) != "":
            raise ValueError(f".zenodo.json {key} must be empty")
    creators = metadata.get("creators")
    if not isinstance(creators, list) or not creators:
        raise ValueError(".zenodo.json must have creators")
    if any(not isinstance(creator, dict) or creator.get("orcid") != "" for creator in creators):
        raise ValueError(".zenodo.json creator orcid must be empty")
    for key, value in re.findall(r"^\s*(?:-\s*)?(orcid|doi|date-released):([^\n]*)$", citation, re.M):
        if value.strip() != '""':
            raise ValueError(f"CITATION.cff {key} must be absent or an empty quoted string")
except (OSError, ValueError, AttributeError) as error:
    print(f"release files: {error}", file=sys.stderr)
    sys.exit(1)
PYRELEASE

step "crates.io package: file list and size"
python3 -I - <<'PYPACKAGE'
import os
import subprocess
import sys
import tarfile
import tempfile

# Each path outside src/, tests/ and examples/ that a test reads (Cargo.toml, key include).
EXTRA = ()
FILES = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def fail(message):
    print(f"crates.io package: {message}", file=sys.stderr)
    sys.exit(1)


def allowed(path):
    if path in FILES or path.startswith(("src/", "tests/", "examples/")):
        return True
    for extra in EXTRA:
        if "*" not in extra and path == extra:
            return True
        folder, _, suffix = extra.partition("*")
        if "*" in extra and path.startswith(folder) and path.endswith(suffix) \
                and "/" not in path[len(folder):]:
            return True
    return False


try:
    run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                         capture_output=True, text=True, check=False)
except OSError as error:
    fail(f"cargo package --list failed: {error}")
if run.returncode != 0:
    fail(f"cargo package --list failed (exit {run.returncode}): {run.stderr.strip()}")
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f"path is not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"required path is missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f"the archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PYPACKAGE

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public functions have Usage, Examples, See also, and Result Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort); do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'; b='PY''RM'
old_prefix_hits=$(git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' || true)
if [ -n "$old_prefix_hits" ]; then printf '%s\n' "$old_prefix_hits"; fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report equals docs/validation-report.json"
mkdir -p target
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-fluid-particles-capi
mkdir -p target/capi
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_fluid_particles_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-fluid-particles-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_fluid_particles_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_fluid_particles_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_fluid_particles_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.out
diff -u target/capi/example.expected target/capi/example.out
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.out
diff -u target/capi/example.expected target/capi/example-shared.out

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-fluid-particles-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_fluid_particles_wasm.wasm target/wasm/ricemath_fluid_particles_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_fluid_particles_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-fluid-particles-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_fluid_particles_wasm.wasm < target/wasm/fixture_results.tsv

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_fluid_particles_wasm.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff-python.toml python && ruff format --config tools/lint/ruff-python.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-fluid-particles-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_PARTICLES_LIB="$PWD/target/release/libricemath_fluid_particles_capi.so" RICEMATH_FLUID_PARTICLES_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: pyo3 module tests (python/pyo3, pyrmathfluidparticles._native_pyo3) under pytest"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_PARTICLES_LIB="$PWD/target/release/libricemath_fluid_particles_capi.so" RICEMATH_FLUID_PARTICLES_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests/test_pyo3_package.py python/tests/test_pyo3_parity.py python/tests/test_pyo3_errors.py
step "Python: maturin wheel (pyo3 module and ctypes layer) build, install in a fresh venv, replay"
# The gate allows no missing-tool skip path (gate-prerequisites.mjs), so a missing maturin fails.
bash tools/python_wheel.sh
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort)
step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do perl -Iperl/lib -c "$f"; done
for f in $(echo "$PERL_FILES" | grep '\.pm$'); do podchecker -warnings -warnings "$f"; done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
for f in $PERL_FILES; do perlcritic --profile perl/.perlcriticrc --severity 3 "$f"; done
if grep -rnE '## *no critic' perl | grep -vE '## *no critic *\([A-Za-z:]+\) -- .+'; then
  echo "FAIL: ## no critic needs a named policy and a reason"; exit 1
fi
step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-fluid-particles-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-fluid-particles-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_FLUID_PARTICLES_LIB="$PWD/target/release/libricemath_fluid_particles_capi.so" RICEMATH_FLUID_PARTICLES_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
bad=$(grep -rn 'mh:ignore_style' matlab --include='*.m' | grep -v 'mh:ignore_style -- [^ ]' || true)
if [ -n "$bad" ]; then echo "mh:ignore_style without a reason:"; echo "$bad"; exit 1; fi
bad=$(grep -rn 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\(mh_metric, "[a-z_]+", "[^"]+"\)' || true)
if [ -n "$bad" ]; then echo "pragma Justify without a reason:"; echo "$bad"; exit 1; fi
mh_style matlab
mh_lint matlab
mh_metric --ci matlab
step "MATLAB: MEX gateway C lint"
OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
M_INC="-I capi/include -I matlab/src -I matlab/generated -isystem $OCT_INC"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC
# cppcheck uses -I for includes and -i to exclude system headers from file checks.
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -I capi/include -I matlab/src -I matlab/generated -I "$OCT_INC" -i "$OCT_INC" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-fluid-particles-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_particles_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidparticles_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-fluid-particles-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_FLUID_PARTICLES_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
step "Excel: functions.json matches the JSDoc"
if [ ! -f excel/tools/addin.mjs ]; then
  echo "SKIPPED: excel/tools/addin.mjs is not present; functions.json check"
else
  node excel/tools/addin.mjs functions-json --check
fi
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'PYEXCEL'
import pathlib
import re
import sys

valid = re.compile(r"^\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*$")
failed = False
for path in sorted(pathlib.Path("excel").rglob("*")):
    if path.suffix not in {".ts", ".js", ".mjs"}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if "eslint-disable" in line and not valid.fullmatch(line):
            print(f"{path}:{number}: eslint-disable needs a named rule and -- <reason>")
            failed = True
if failed:
    sys.exit(1)
PYEXCEL
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ ! -f excel/manifest.xml ] || [ ! -f excel/tools/addin.mjs ]; then
  echo "SKIPPED: excel/manifest.xml or excel/tools/addin.mjs is not present; manifest check"
else
  node excel/tools/addin.mjs check-manifest
fi
step "Excel: custom functions under Node over the wasm module"
RICEMATH_FLUID_PARTICLES_WASM="$PWD/target/wasm/ricemath_fluid_particles_wasm.wasm" RICEMATH_FLUID_PARTICLES_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ ! -f excel/tools/addin.mjs ]; then
  echo "SKIPPED: excel/tools/addin.mjs is not present; add-in build"
else
  node excel/tools/addin.mjs build target/excel/dist
fi


XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-particles-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-particles-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_fluid_particles_capi.a"
$XLL_CC $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_fluidparticles.xll
$XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE=$($XLL_CC -print-sysroot)/include
if [ ! -d "$XLL_INCLUDE" ]; then XLL_INCLUDE="/usr/x86_64-w64-mingw32/include"; fi
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-fluid-particles-wasm --example fixture_results > target/xll/fixture_results.tsv
mkdir -p target/xll/wine target/xll/tmp
TMPDIR="$PWD/target/xll/tmp" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_fluidparticles.xll target/xll/fixture_results.tsv tests/fixtures

printf '\nGATE GREEN\n'
