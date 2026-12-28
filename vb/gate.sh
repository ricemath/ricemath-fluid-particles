#!/usr/bin/env bash
# Visual Basic gate: strict build, tests in Visual Basic and the example of the page.
set -euo pipefail
here=${BASH_SOURCE[0]%/*}
[ "$here" = "${BASH_SOURCE[0]}" ] && here=.
cd "$here/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
fail() { echo "vb/gate.sh: $*" >&2; exit 1; }

echo "== Visual Basic: C library and replay data"
cargo build --release --offline --locked -p ricemath-fluid-particles-capi
lib="$PWD/target/release/libricemath_fluid_particles_capi.so"
[ -f "$lib" ] || fail "the C library was not built"
mkdir -p target/vb/nosrc target/vb/page
cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-particles-wasm --example fixture_results \
  > target/vb/fixture_results.tsv

echo "== Visual Basic: build without a package source"
for project in vb/tests/RiceMath.FluidParticles.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet build "$project" --nologo -v q -c Release -warnaserror -p:RestoreSources="$PWD/target/vb/nosrc"
done

echo "== Visual Basic: tests"
RICEMATH_FLUID_PARTICLES_LIB="$lib" timeout 100s dotnet run --no-build -c Release \
  --project vb/tests/RiceMath.FluidParticles.Vb.Tests.vbproj -- \
  target/vb/fixture_results.tsv tests/data/uncertain_reference.tsv

echo "== Visual Basic: the example of the page"
python3 -I - <<'PAGE'
import pathlib
import re

text = pathlib.Path("vb/README.md").read_text(encoding="utf-8")
code = re.search(r"```vb\n(.*?)```", text, re.DOTALL)
output = re.search(r"Output:\s*```text\n(.*?)```", text, re.DOTALL)
assert code and output, "the page has no example or no output"
pathlib.Path("target/vb/page/Program.vb").write_text(code.group(1), encoding="utf-8")
pathlib.Path("target/vb/page/expected.txt").write_text(output.group(1), encoding="utf-8")
PAGE
cmp -s target/vb/page/Program.vb vb/example/Program.vb || fail "the example of the page is not vb/example/Program.vb"
RICEMATH_FLUID_PARTICLES_LIB="$lib" timeout 100s dotnet run --no-build -c Release \
  --project vb/example/Example.vbproj > target/vb/page/actual.txt
diff target/vb/page/expected.txt target/vb/page/actual.txt || fail "the output of the example differs from the page"
echo "Visual Basic: tests and the example of the page passed"
