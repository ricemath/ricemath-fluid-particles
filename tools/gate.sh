#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$HOME/.local/rlang/bin:$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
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

ada_checks() {
  local tool before after out status
  local dir
  for dir in /usr/share/gpr /usr/local/share/gpr "$HOME/.local/share/gpr"; do
    GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}$dir"
  done
  export GPR_PROJECT_PATH
  before=$(find ada -type f -exec sha256sum {} + | LC_ALL=C sort)
  export ADA_BUILD_ROOT="$PWD/target/ada"
  mkdir -p "$ADA_BUILD_ROOT/tests/obj" "$ADA_BUILD_ROOT/tests/bin"
  cat > "$ADA_BUILD_ROOT/tests.gpr" <<ADA_TEST_PROJECT
with "aunit";
with "$PWD/ada/ricemath_fluid_particles.gpr";
project Tests is
   for Source_Dirs use ("$PWD/ada/tests", "$PWD/ada/examples");
   for Object_Dir use "$ADA_BUILD_ROOT/tests/obj";
   for Exec_Dir use "$ADA_BUILD_ROOT/tests/bin";
   for Main use ("run_tests.adb");
   package Compiler renames Ricemath_Fluid_Particles.Compiler;
end Tests;
ADA_TEST_PROJECT
  for tool in gprbuild gnatformat gnatcheck gnatprove AUnit; do
    step "Ada: $tool"
    case "$tool" in
      gprbuild | AUnit)
        command -v gprbuild >/dev/null 2>&1 || fail "required tool gprbuild is not installed (Ada step $tool)"
        if [ "$tool" = AUnit ] && ! gprls -P "$ADA_BUILD_ROOT/tests.gpr" -s >/dev/null 2>&1; then
          fail "required tool AUnit is not installed: aunit.gpr is not on GPR_PROJECT_PATH"
        fi ;;
      *)
        if ! command -v "$tool" >/dev/null 2>&1; then
          printf 'SKIPPED: %s\n' "$tool"
          continue
        fi ;;
    esac
    case "$tool" in
      gprbuild) nice -n 10 gprbuild -p -j2 -P ada/ricemath_fluid_particles.gpr ;;
      gnatformat) gnatformat --check --no-project ada/src/*.ad? ada/tests/*.ad? ;;
      gnatcheck) (cd ada && nice -n 10 gnatcheck -P ricemath_fluid_particles.gpr -U \
          -o "$ADA_BUILD_ROOT/gnatcheck.out" \
          -rules -from=gnatcheck.rules) ;;
      gnatprove) nice -n 10 gnatprove -P ada/ricemath_fluid_particles.gpr -j2 \
          --level=2 --mode=silver --checks-as-errors=on --warnings=error \
          --timeout=5 ;;
      AUnit)
        nice -n 10 gprbuild -p -f -j2 -P "$ADA_BUILD_ROOT/tests.gpr"
        out="$ADA_BUILD_ROOT/tests/run_tests.out"
        status=0
        timeout 50s "$ADA_BUILD_ROOT/tests/bin/run_tests" "$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)" > "$out" 2>&1 || status=$?
        cat "$out"
        [ "$status" -eq 0 ] || fail "Ada tests failed (exit status $status)"
        grep -Eq 'Total Tests Run: +[1-9]' "$out" || fail "Ada tests: no test count in the output" ;;
    esac
  done
  after=$(find ada -type f -exec sha256sum {} + | LC_ALL=C sort)
  [ "$before" = "$after" ] || fail "Ada tools left files under ada/"
}
ada_regression_checks() {
node --input-type=module <<'ADA_GATE_TESTS'
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { spawnSync } from "node:child_process";
const gate = readFileSync("tools/gate.sh", "utf8");
const helper = gate.slice(gate.indexOf("\nada_checks() {"), gate.indexOf("\nada_regression_checks() {"));
// Given no gprbuild, when Ada runs, then the gprbuild step fails and names the tool.
const run = spawnSync("bash", ["-c", `set -euo pipefail
step() { :; }
fail() { printf 'gate: ERROR: %s\\n' "$*" >&2; exit 1; }
command() {
  if [ "$*" = '-v gprbuild' ]; then return 1; fi
  builtin command "$@"
}
${helper}
ada_checks
printf 'GATE GREEN\\n'
`], { encoding: "utf8", timeout: 5000 });
assert.notEqual(run.status, 0);
assert.match(run.stderr, /required tool gprbuild is not installed/);
assert.doesNotMatch(run.stdout, /SKIPPED: (?:gprbuild|AUnit)|GATE GREEN/);
// Given no AUnit project, when the AUnit step runs, then it fails and names AUnit.
const run2 = spawnSync("bash", ["-c", `set -euo pipefail
step() { :; }
fail() { printf 'gate: ERROR: %s\\n' "$*" >&2; exit 1; }
gprbuild() { return 0; }
gprls() { return 1; }
gnatformat() { return 0; }
gnatcheck() { return 0; }
gnatprove() { return 0; }
nice() { shift 2; "$@"; }
${helper}
ada_checks
printf 'GATE GREEN\\n'
`], { encoding: "utf8", timeout: 5000 });
assert.notEqual(run2.status, 0);
assert.match(run2.stderr, /required tool AUnit is not installed/);
assert.doesNotMatch(run2.stdout, /GATE GREEN/);
assert.match(helper, /\/usr\/share\/gpr \/usr\/local\/share\/gpr/);
assert.ok(gate.lastIndexOf("\nada_checks\n") > gate.lastIndexOf('step "Go:'));
assert.match(helper, /\[ "\$before" = "\$after" \]/);
assert.match(helper, /--level=2 --mode=silver --checks-as-errors=on/);
assert.match(helper, /cd ada && nice -n 10 gnatcheck -P ricemath_fluid_particles\.gpr/);
assert.match(helper, /-rules -from=gnatcheck\.rules/);
// Given Rust metadata and constants, when Ada is read, then all values match.
const version = readFileSync("Cargo.toml", "utf8").match(/^version = "([^"]+)"/m)[1];
const ada = readFileSync("ada/src/ricemath_fluid_particles.ads", "utf8");
assert.ok(readFileSync("ada/alire.toml", "utf8").includes(`version = "${version}"`));
assert.ok(ada.includes(`Version : constant String := "${version}";`));
const actual = new Map([...ada.matchAll(/(\w+)\s*: constant Real :=\s*F64 \(([^)]+)\);/g)].map(([, n, v]) => [n.toUpperCase(), Number(v.replaceAll("_", ""))]));
const expected = new Map();
for (const f of readdirSync("src").filter(f => f.endsWith(".rs"))) {
  for (const [, n, v] of readFileSync(`src/${f}`, "utf8").matchAll(/^pub const (\w+): f64 = ([^;]+);/gm)) expected.set(n, Number(v.replaceAll("_", "")));
}
assert.deepEqual(actual, expected);
console.log("Ada gate regression checks passed");
ADA_GATE_TESTS
}
scratch_build_checks() {
  # Scratch, build and object files must never be tracked. Without git, check the copy's own files.
  local pattern='(^|/)[^/]*[.](orig|tmp)$|(^|/)[.]grok-write-|(^|/)[.]scratch[^/]*/|^perl/blib/|^perl/pm_to_blib|^perl/MYMETA[.]|^python/build/|(^|/)obj/|[.](o|so|a|dll|exe|class|pyc)$'
  local files bad
  if git rev-parse --git-dir >/dev/null 2>&1; then
    files=$(git ls-files)
  else
    files=$(cd . && shopt -s globstar nullglob dotglob && for f in **/*; do
      if [ -f "$f" ]; then printf '%s\n' "$f"; fi
    done | grep -v '^target/' || true)
  fi
  bad=$(printf '%s\n' "$files" | grep -E "$pattern" || true)
  [ -z "$bad" ] || fail "tracked scratch or build files: $bad"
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

check_workflow_runners() {
  local dir="$1" workflow
  if [ -d "$dir" ] && grep -n -E 'macos-1[34]([^0-9]|$)' "$dir"/*.yml 2>/dev/null; then
    fail "workflow names a retired macOS runner (macos-13 or macos-14); use macos-15-intel or macos-15"
  fi
}

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc gfortran go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove \
  python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier \
  qemu-aarch64 aarch64-linux-gnu-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu; do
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

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "no scratch or build file is tracked"
scratch_build_checks

step "workflow actions are pinned by full commit hash"
check_workflow_pins .github/workflows

step "workflow files do not name retired macOS runners"
check_workflow_runners .github/workflows

step "wheels workflow publishes on py-v tags with trusted publishing"
node --input-type=module <<'WHEELS_PUBLISH'
import { readFileSync } from 'node:fs';
const text = readFileSync('.github/workflows/wheels.yml', 'utf8');
const fail = (why) => { console.error(`gate: ERROR: wheels.yml: ${why}`); process.exitCode = 1; };
if (!/^\s*tags:\s*\[["']py-v\*["']\]\s*$/m.test(text)) fail("trigger must be tags ['py-v*']");
if (/["']v\*["']/.test(text)) fail("the v* tag trigger must be removed");
if (!/^\s*workflow_dispatch:/m.test(text)) fail("workflow_dispatch trigger is missing");
const jobs = text.split(/^  (?=[a-z][a-z-]*:\s*$)/m).slice(1);
const publish = jobs.find((j) => j.startsWith('publish:'));
if (!publish) fail("job publish is missing");
else {
  if (!/needs:\s*wheels\b/.test(publish)) fail("publish must need the build job wheels");
  if (!/startsWith\(github\.ref, 'refs\/tags\/py-v'\)/.test(publish)) fail("publish must run only on refs/tags/py-v");
  if (!/name:\s*pypi\b/.test(publish) || !/url:\s*https:\/\/pypi\.org\/p\/pyrmathfluidparticles\b/.test(publish)) fail("publish environment must be pypi with the pyrmathfluidparticles url");
  if (!/python3 .*pyproject\.toml/.test(publish)) fail("publish must check the version in python/pyproject.toml");
  if (!/pypa\/gh-action-pypi-publish@/.test(publish)) fail("publish must use pypa/gh-action-pypi-publish");
  if (!/^\s*id-token:\s*write\b/m.test(publish)) fail("publish needs id-token: write");
}
for (const block of jobs) {
  const name = block.split(':')[0];
  if (name !== 'publish' && /id-token:\s*write/.test(block)) fail(`only publish may hold id-token: write (found in ${name})`);
}
WHEELS_PUBLISH

step "workflow action pins (offline)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "npm workflow: publish only on npm-v tags from environment npm"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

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

step "python version: python/pyproject.toml equals the root Cargo.toml"
python3 -I - <<'PYVERSION'
import pathlib
import sys
import tempfile
import tomllib


def check(root):
    """Return an error text when the two versions differ, else None."""
    try:
        cargo = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
        python = tomllib.loads((root / "python" / "pyproject.toml").read_text(encoding="utf-8"))
        crate = cargo["package"]["version"]
        package = python["project"]["version"]
    except (OSError, KeyError, tomllib.TOMLDecodeError) as error:
        return f"cannot read the versions: {error}"
    if crate != package:
        return f"python/pyproject.toml version {package} differs from Cargo.toml version {crate}"
    return None


# Self-test: a copy whose pyproject version differs from the crate version must fail.
with tempfile.TemporaryDirectory() as scratch:
    copy = pathlib.Path(scratch)
    (copy / "python").mkdir()
    (copy / "Cargo.toml").write_text('[package]\nname = "x"\nversion = "1.2.3"\n', encoding="utf-8")
    (copy / "python" / "pyproject.toml").write_text('[project]\nname = "x"\nversion = "1.2.4"\n', encoding="utf-8")
    if check(copy) is None:
        sys.exit("python version: the check accepts different versions")
    (copy / "python" / "pyproject.toml").write_text('[project]\nname = "x"\nversion = "1.2.3"\n', encoding="utf-8")
    if check(copy) is not None:
        sys.exit("python version: the check rejects equal versions")

error = check(pathlib.Path("."))
if error is not None:
    sys.exit(f"python version: {error}")
PYVERSION

step "checked copy of the shared number crate matches its SNAPSHOT"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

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

step "crates.io package: tests run from the unpacked package with no python3, node or git"
# The package is what a user downloads. Its tests must not read the repository or start another program.
# Until ricemath-core 0.1.3 is published, the checked copy in vendor/ stands in for it (patch on the command line).
gate_root="$PWD"
CORE_PATCH="patch.crates-io.ricemath-core.path=\"$PWD/vendor/generated/num-core\""
cargo package --no-verify --allow-dirty --offline --config "$CORE_PATCH"
pkg_crates=(target/package/ricemath-fluid-particles-*.crate)
if [ "${#pkg_crates[@]}" -ne 1 ] || [ ! -f "${pkg_crates[0]}" ]; then echo "GATE: expected exactly one .crate file" >&2; exit 1; fi
pkg_root="$(python3 -I -c 'import tempfile; print(tempfile.mkdtemp(prefix="fpart-package-"))')"
pkg_log="$pkg_root/test.log"
pkg_status=0
mkdir -p "$pkg_root/unpacked" "$pkg_root/bin" target/package-test
python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "${pkg_crates[0]}" "$pkg_root/unpacked"
# The files of a .crate keep an old fixed mtime. Set it to now, so that cargo never reuses a test binary
# that an earlier unpack left in target/package-test (it holds the path of that old folder).
python3 -I -c '
import os, sys
for base, _dirs, names in os.walk(sys.argv[1]):
    for name in names:
        os.utime(os.path.join(base, name))' "$pkg_root/unpacked"
for tool in cargo rustc cc gcc ld as ar; do
  found="$(command -v "$tool" || true)"
  if [ -n "$found" ]; then ln -s "$found" "$pkg_root/bin/$tool"; fi
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" > "$pkg_root/bin/$tool"
  chmod +x "$pkg_root/bin/$tool"
done
pkg_dirs=("$pkg_root"/unpacked/ricemath-fluid-particles-*)
(cd "${pkg_dirs[0]}" && PATH="$pkg_root/bin" CARGO_TARGET_DIR="$gate_root/target/package-test" \
  cargo test --offline --config "$CORE_PATCH") > "$pkg_log" 2>&1 || pkg_status=$?
if [ "$pkg_status" -ne 0 ]; then cat "$pkg_log"; fi
pkg_total="$(python3 -I -c '
import re, sys
text = open(sys.argv[1], encoding="utf-8", errors="replace").read()
print(sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", text)))' "$pkg_log")"
python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$pkg_root"
echo "package tests passed: $pkg_total"
if [ "$pkg_status" -ne 0 ]; then echo "GATE: tests of the unpacked package failed" >&2; exit 1; fi
if [ "$pkg_total" -eq 0 ]; then echo "GATE: no test ran in the unpacked package" >&2; exit 1; fi

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each C uncertainty form has an Ada overload (standard-library check)"
python3 -I tools/check_ada_coverage.py
python3 -I tools/gen_ada_uncertain_docs.py --check

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py
step "Bibliography register"
python3 -I tools/bibliography.py --check
cargo test --offline --locked $J --test bibliography

step "public functions have Usage, Examples, See also, and Result Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "third-party licence texts: NOTICE is current (standard-library check)"
python3 -I tools/third_party_notices.py --check
python3 -I - <<'PYNOTICE'
import json
import pathlib
import re

root = pathlib.Path(".")
# The npm package and the C archive copy NOTICE with the licence files (same bytes as the root).
pack = json.loads((root / "wasm/js/package.json").read_text(encoding="utf-8"))
if "NOTICE" not in pack.get("files", []):
    raise SystemExit("notice: wasm/js/package.json files list does not name NOTICE")
if not re.search(r"for f in .*\bNOTICE\b", (root / "wasm/build-npm.sh").read_text(encoding="utf-8")):
    raise SystemExit("notice: wasm/build-npm.sh does not copy NOTICE")
if not re.search(r"cp LICENSE-MIT LICENSE-APACHE NOTICE ", (root / ".github/workflows/c-release.yml").read_text(encoding="utf-8")):
    raise SystemExit("notice: c-release.yml does not copy NOTICE into the C archive")
# The python package: the copies in python/ are git-ignored and must equal the root files.
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    copy = root / "python" / name
    if copy.exists() and copy.read_bytes() != (root / name).read_bytes():
        raise SystemExit(f"notice: python/{name} differs from the root {name}")
print("notice: npm, C archive and python copies name NOTICE")
PYNOTICE

step "cargo fmt --check"
cargo fmt --all --check

# Keep Java checks after the bootstrap checks, whose regression tests use a fixed stub toolchain.
for tool in java javac javadoc jar; do
  require_tool "$tool"
done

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
old_prefix_hits=$(git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/' || true)
if [ -n "$old_prefix_hits" ]; then printf '%s\n' "$old_prefix_hits"; fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

export RICEMATH_REPO_TESTS=1
step "cargo test"
cargo test --offline --locked $J --workspace

step "batch benchmark documentation"
cargo test --offline --locked $J --bench batch

step "validation report equals docs/validation-report.json"
mkdir -p target
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "SIMD: clippy, batch tests and no_std fallback"
cargo clippy --offline --locked $J --features simd --all-targets -- -D warnings
cargo test --offline --locked $J --features simd --test batch
RICEMATH_FORCE_SCALAR=1 cargo test --offline --locked $J --features simd --test batch
cargo test --offline --locked $J --features simd --doc
cargo test --offline --locked $J --no-default-features --features simd --test batch

step "SIMD: clippy and batch tests for aarch64 (NEON) under qemu"
cargo clippy --offline --locked $J --features simd --target aarch64-unknown-linux-gnu --all-targets -- -D warnings
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
  cargo test --offline --locked $J --features simd --target aarch64-unknown-linux-gnu --test batch

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_java_propagate.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-fluid-particles-capi
mkdir -p target/capi
node --test java/maven-workflow.test.mjs
step "Java: Maven metadata and Cargo version agree"
python3 -I - <<'JAVA_POM'
import pathlib
import tomllib
import xml.etree.ElementTree as ET

root = ET.parse("java/pom.xml").getroot()
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
def value(path):
    text = root.findtext(path, namespaces=ns)
    assert text and text.strip(), f"missing Maven metadata: {path}"
    return text.strip()
assert value("m:modelVersion") == "4.0.0"
assert value("m:groupId") == "com.ricemath"
assert value("m:artifactId") == "ricemath-fluid-particles"
assert value("m:version") == tomllib.loads(pathlib.Path("Cargo.toml").read_text())["package"]["version"]
for path in ("m:name", "m:description", "m:url", "m:developers/m:developer/m:name",
             "m:scm/m:connection", "m:scm/m:developerConnection", "m:scm/m:url"):
    value(path)
assert {e.text for e in root.findall("m:licenses/m:license/m:name", ns)} == {"MIT", "Apache-2.0"}
assert not root.findall(".//m:dependency", ns), "Java package must have no dependencies"
plugins = {e.findtext("m:artifactId", namespaces=ns): e for e in root.findall("m:build/m:plugins/m:plugin", ns)}
for plugin, goal in (("maven-source-plugin", "jar-no-fork"), ("maven-javadoc-plugin", "jar")):
    assert any(e.text == goal for e in plugins[plugin].findall(".//m:goal", ns))
print("Java POM: Central metadata, source and javadoc jars, no dependencies, Cargo version")
JAVA_POM

step "Java: Java 22 FFM binding, strict compilation and documentation"
mkdir -p target/java/classes target/java/main-classes target/java/javadoc
javac --release 22 -Xlint:all -Werror -d target/java/main-classes java/src/main/java/com/ricemath/fluidparticles/*.java
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/fluidparticles/*.java java/src/test/java/com/ricemath/fluidparticles/*.java
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java/javadoc java/src/main/java/com/ricemath/fluidparticles/*.java
cargo run --offline --locked $J --quiet -p ricemath-fluid-particles-wasm --example fixture_results > target/java/fixture_results.tsv
step "Java: header coverage, replay, errors, callbacks, four threads, loader and user page"
for test in BindingTest ReplayTest LoaderTest PageTest; do
  if [ "$test" = LoaderTest ]; then
    java_input="$PWD/target/release/libricemath_fluid_particles_capi.so"
  else
    java_input=target/java/fixture_results.tsv
  fi
  timeout 50s java --enable-native-access=ALL-UNNAMED -XX:-UsePerfData \
    -Dricemath.fluid-particles.lib="$PWD/target/release/libricemath_fluid_particles_capi.so" \
    -cp target/java/classes "com.ricemath.fluidparticles.$test" "$java_input"
done

timeout 50s java --enable-native-access=ALL-UNNAMED -XX:-UsePerfData \
  -Dricemath.fluid-particles.lib="$PWD/target/release/libricemath_fluid_particles_capi.so" \
  -cp target/java/classes com.ricemath.fluidparticles.OverloadTest tests/data/uncertain_reference.tsv

step "Java: bundled jar replay without native overrides or library paths"
java_platform=$(java --enable-native-access=ALL-UNNAMED -XX:-UsePerfData \
  -Dricemath.fluid-particles.lib="$PWD/target/release/libricemath_fluid_particles_capi.so" \
  -cp target/java/classes com.ricemath.fluidparticles.LoaderTest platform)
mkdir -p "target/java/resources/native/$java_platform"
cp target/release/libricemath_fluid_particles_capi.so "target/java/resources/native/$java_platform/"
jar --create --file target/java/ricemath-fluid-particles.jar \
  -C target/java/main-classes . -C target/java/resources native \
  -C . LICENSE-MIT -C . LICENSE-APACHE -C . NOTICE
mkdir -p target/java/test-classes
javac --release 22 -Xlint:all -Werror -cp target/java/ricemath-fluid-particles.jar \
  -d target/java/test-classes java/src/test/java/com/ricemath/fluidparticles/*.java
jar --create --file target/java/replay-tests.jar -C target/java/test-classes .
env -u RICEMATH_FLUID_PARTICLES_LIB -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS \
  -u _JAVA_OPTIONS -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  timeout 50s java --enable-native-access=ALL-UNNAMED -XX:-UsePerfData \
  -cp target/java/ricemath-fluid-particles.jar:target/java/replay-tests.jar \
  com.ricemath.fluidparticles.ReplayTest target/java/fixture_results.tsv

step "C#: build without a package source, format check, replay tests"
require_tool dotnet
dotnet build csharp/tests/RiceMath.FluidParticles.Tests.csproj --nologo -v q -c Release
dotnet format csharp/tests/RiceMath.FluidParticles.Tests.csproj --verify-no-changes --no-restore
env RICEMATH_FLUID_PARTICLES_LIB="$PWD/target/release/libricemath_fluid_particles_capi.so" \
  timeout 50s dotnet run --no-build -c Release --project csharp/tests/RiceMath.FluidParticles.Tests.csproj -- target/java/fixture_results.tsv

step "C#: pack the NuGet package for this platform, replay the tests against it"
case "$(uname -m)" in
  x86_64) nuget_rid=linux-x64 ;;
  aarch64|arm64) nuget_rid=linux-arm64 ;;
  *) echo "GATE: no NuGet runtime id for $(uname -m)" >&2; exit 1 ;;
esac
cargo_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
mkdir -p "target/nuget/stage/runtimes/$nuget_rid/native" target/nuget/pkg
cp target/release/libricemath_fluid_particles_capi.so "target/nuget/stage/runtimes/$nuget_rid/native/"
dotnet pack csharp/src/RiceMath.FluidParticles.csproj --nologo -v q -c Release \
  -p:NativeStage="$PWD/target/nuget/stage" -o target/nuget/pkg
nupkg="target/nuget/pkg/RiceMath.FluidParticles.$cargo_version.nupkg"
test -s "$nupkg" || { echo "GATE: $nupkg is missing: the C# version differs from Cargo.toml" >&2; exit 1; }
unzip -p "$nupkg" RiceMath.FluidParticles.nuspec > target/nuget/package.nuspec
for field in "<id>RiceMath.FluidParticles</id>" "<version>$cargo_version</version>" \
  '<license type="expression">MIT OR Apache-2.0</license>' "<readme>README.md</readme>" \
  '<repository type="git" url="https://github.com/ricemath/ricemath-fluid-particles"' \
  "<projectUrl>https://ricemath.com/</projectUrl>"; do
  grep -qF "$field" target/nuget/package.nuspec || { echo "GATE: nuspec lacks $field" >&2; exit 1; }
done
if grep -Eq "<dependency " target/nuget/package.nuspec; then echo "GATE: the package has a dependency" >&2; exit 1; fi
unzip -l "$nupkg" > target/nuget/list.txt
grep -Eq "runtimes/$nuget_rid/native/libricemath_fluid_particles_capi.so" target/nuget/list.txt
grep -Eq "lib/net10.0/RiceMath.FluidParticles.xml" target/nuget/list.txt
# A private package cache: a cached older package of the same version must not hide the new one.
export NUGET_PACKAGES="$PWD/target/nuget/cache-$$"
dotnet build csharp/package-test/RiceMath.FluidParticles.PackageTests.csproj --nologo -v q -c Release \
  -p:RestoreSources="$PWD/target/nuget/pkg" -p:PackageVersion="$cargo_version"
env -u RICEMATH_FLUID_PARTICLES_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  timeout 50s dotnet run --no-build -c Release --project csharp/package-test/RiceMath.FluidParticles.PackageTests.csproj -- target/java/fixture_results.tsv

step "C#: csharp/pack.sh builds the package, checks it, replays the fixtures against it"
unset NUGET_PACKAGES
bash csharp/pack.sh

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
node --test wasm/tests/readme.mjs
python3 -I tools/gen_wasm_propagate.py --check
python3 -I tools/gen_wasm_dts.py --check
node wasm/tests/uncertain.mjs target/wasm/ricemath_fluid_particles_wasm.wasm
node wasm/tests/missing.mjs target/wasm/ricemath_fluid_particles_wasm.wasm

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
step "Python: pyright verifytypes reports 100 percent type completeness of pyrmathfluidparticles"
require_tool pyright
mkdir -p target/python
PYTHONPATH=python pyright --verifytypes pyrmathfluidparticles --ignoreexternal | tee target/python/verifytypes.txt
grep -q 'Type completeness score: 100%' target/python/verifytypes.txt || fail "pyright verifytypes: type completeness is below 100 percent"
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-fluid-particles-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_PARTICLES_LIB="$PWD/target/release/libricemath_fluid_particles_capi.so" RICEMATH_FLUID_PARTICLES_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: pyo3 module tests (python/pyo3, pyrmathfluidparticles._native_pyo3) under pytest"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_PARTICLES_LIB="$PWD/target/release/libricemath_fluid_particles_capi.so" RICEMATH_FLUID_PARTICLES_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests/test_pyo3_package.py python/tests/test_pyo3_parity.py python/tests/test_pyo3_errors.py
step "Python: maturin wheel (pyo3 module and ctypes layer) build, install in a fresh venv, replay"
# The gate allows no missing-tool skip path (gate-prerequisites.mjs), so a missing maturin fails.
bash tools/python_wheel.sh
step "Python: source package holds the Rust sources and no built library; install it with no C library and replay"
python3 -I tools/gen_keep.py --check
python3 -I -c 'import pathlib, sys; [p.unlink() for p in pathlib.Path(sys.argv[1]).glob("*")] if pathlib.Path(sys.argv[1]).is_dir() else None' target/sdist-out
mkdir -p target/sdist-out
(cd python && maturin sdist --out ../target/sdist-out >/dev/null 2>&1) || fail "maturin sdist failed"
python3 -I - target/sdist-out <<'PYSDIST'
import pathlib
import sys
import tarfile

archives = sorted(pathlib.Path(sys.argv[1]).glob("pyrmathfluidparticles-*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"sdist: expected one source package, found {[p.name for p in archives]}")
with tarfile.open(archives[0]) as tar:
    names = [name.split("/", 1)[1] for name in tar.getnames() if "/" in name]
for prefix in ("src/", "capi/src/", "python/pyo3/src/"):
    if not any(name.startswith(prefix) and name.endswith(".rs") for name in names):
        sys.exit(f"sdist: no Rust source under {prefix}")
for need in ("Cargo.toml", "Cargo.lock", "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE"):
    if need not in names:
        sys.exit(f"sdist: {need} is missing")
built = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd")) or "/_lib/" in n]
if built:
    sys.exit(f"sdist: built files in the source package: {built}")
print(f"sdist: {archives[0].name} holds {len(names)} files, no built library")
PYSDIST
bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv
step "Python: free-threaded feature checks with the normal Python"
(cd python/pyo3 && CARGO_TARGET_DIR="$OLDPWD/target/pyo3" cargo check --offline --locked --no-default-features --features free-threaded)
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
step "Go: uncertainty coverage test and generated user page"
cargo test --offline --locked $J --test go_uncertain_coverage
python3 tools/gen_go_uncertain_docs.py --check
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -Eq '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/$(basename "$f")" || fail "fixture copy differs: $f and tests/fixtures/$(basename "$f")"
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/fluid-particles
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$tmp"
step "Ada: gate regression tests"
ada_regression_checks
ada_checks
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
step "Perl: standalone CPAN tarball test outside the repository"
cpan_lib="$PWD/target/release/libricemath_fluid_particles_capi.so"
cpan_src=$(mktemp -d)
cpan_out=$(mktemp -d)
cp -R perl/. "$cpan_src/"
(cd "$cpan_src" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$cpan_src/Math-RiceMath-FluidParticles-v0.1.2.tar.gz" -C "$cpan_out"
(cd "$cpan_out/Math-RiceMath-FluidParticles-v0.1.2" && perl Makefile.PL && RICEMATH_FLUID_PARTICLES_LIB="$cpan_lib" make test)
rm -rf "$cpan_src" "$cpan_out"
# cobc must compile with the system C compiler that has libcob.h, not a cross compiler earlier on PATH.
[ -x /usr/bin/gcc ] && export COB_CC=/usr/bin/gcc
step "COBOL: cobc is GnuCOBOL 3 or later"
require_tool cobc
cobc_major=$(cobc --version | sed -n '1s/.* \([0-9][0-9]*\)\.[0-9].*/\1/p')
[ "${cobc_major:-0}" -ge 3 ] || fail "required tool cobc must be GnuCOBOL 3 or later"
step "COBOL: replay.cob matches the C header"
python3 -I cobol/tools/gen_replay.py --check
step "COBOL: build and run the example and the replay of the fixture results (cobol/)"
mkdir -p target/cobol
cargo run --offline --locked $J --quiet -p ricemath-fluid-particles-wasm --example fixture_results > target/cobol/fixture_results.tsv
cobc -x -free -fstatic-call -I cobol/copy -o target/cobol/example cobol/examples/example.cob -L target/release -lricemath_fluid_particles_capi
cobc -x -free -fstatic-call -I cobol/copy -o target/cobol/replay cobol/tests/replay.cob -L target/release -lricemath_fluid_particles_capi
LD_LIBRARY_PATH="$PWD/target/release" target/cobol/example | diff -u cobol/examples/example.out -
python3 -I cobol/tools/gen_uncertain.py --check
cobc -x -free -fstatic-call -I cobol/copy -o target/cobol/measured cobol/examples/measured.cob -L target/release -lricemath_fluid_particles_capi
cobc -x -free -fstatic-call -I cobol/copy -o target/cobol/uncertain cobol/tests/uncertain.cob -L target/release -lricemath_fluid_particles_capi
LD_LIBRARY_PATH="$PWD/target/release" target/cobol/measured | diff -u cobol/examples/measured.out -
LD_LIBRARY_PATH="$PWD/target/release" target/cobol/uncertain
LD_LIBRARY_PATH="$PWD/target/release" RICEMATH_FLUID_PARTICLES_RESULTS="$PWD/target/cobol/fixture_results.tsv" target/cobol/replay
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
CC=/usr/bin/gcc CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_particles_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidparticles_mex.mex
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

step "R: generated files match the C header (r/)"
python3 -I r/tools/gen.py --check
step "R: build the package, testthat (fixtures, C results, errors) and the example"
require_tool R
require_tool Rscript
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
cargo build --offline --locked $J --release -p ricemath-fluid-particles-capi
bash r/tools/test.sh

step "Fortran: generated sources match the C header (fortran/)"
python3 -I fortran/tools/gen.py --check
step "Fortran: fpm build and fixture replay (fortran/)"
require_tool fpm
cargo build --offline --locked $J --release -p ricemath-fluid-particles-capi
export LIBRARY_PATH="$PWD/target/release${LIBRARY_PATH:+:$LIBRARY_PATH}"
export LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export RICEMATH_FLUIDPARTICLES_ROOT="$PWD"
nice -n 10 fpm test --compiler gfortran --build-dir "$PWD/target/fortran" \
  --flag "-std=f2018 -Wall -Wextra" \
  --link-flag "-L$PWD/target/release -Wl,-rpath,$PWD/target/release" \
  --directory fortran

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: uncertainty coverage test and generated examples"
cargo test --offline --locked $J --test xll_uncertain_coverage
python3 -I tools/gen_xll_uncertain_docs.py --check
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

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done

step "user pages: plain words, Languages line, footer, banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

printf '\nGATE GREEN\n'
