#!/usr/bin/env bash
# Build, test and run the example of the Swift package. Run from any folder.
set -euo pipefail
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

cd "$(dirname "${BASH_SOURCE[0]}")/.."

fail() { echo "Swift gate: $*" >&2; exit 1; }
root=$PWD
lib="$root/target/release"
work="$root/target/swift"
mkdir -p "$work"

echo "Swift: the wrapper files agree with the C headers"
python3 -I tools/gen_swift.py --check

if grep -q 'unsafeFlags' swift/Package.swift; then fail "Package.swift has unsafeFlags"; fi
if git ls-files --error-unmatch swift/.build >/dev/null 2>&1; then fail "swift/.build is tracked"; fi

echo "Swift: build the C library"
cargo build --release --offline --locked -p ricemath-fluid-particles-capi
[ -f "$lib/libricemath_fluid_particles_capi.so" ] || fail "the C library was not built"

echo "Swift: write the replay data"
cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-particles-wasm --example fixture_results \
  > "$work/fixture_results.tsv"
[ -s "$work/fixture_results.tsv" ] || fail "the replay data is empty"

flags=(--package-path swift --scratch-path "$work" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$lib" -Xlinker -rpath -Xlinker "$lib")

echo "Swift: tests"
RICEMATH_REPLAY_FILE="$work/fixture_results.tsv" swift test "${flags[@]}" 2>&1 | tee "$work/test.log"
grep -Eq 'Executed [1-9][0-9]* tests?, with 0 failures' "$work/test.log" \
  || fail "no executed test, or a failed test"
if grep -Eqi 'skipped|XCTSkip' "$work/test.log"; then fail "a test was skipped"; fi
grep -q 'replay: ' "$work/test.log" || fail "the replay did not run"

echo "Swift: the example of the page"
python3 -I - "$work" <<'PY'
import re
import sys
from pathlib import Path

work = Path(sys.argv[1])
page = Path("swift/README.md").read_text(encoding="utf-8")
part = page.split("## Complete example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```swift\n(.*?)```", part, re.DOTALL)
out = re.search(r"```text\n(.*?)```", part, re.DOTALL)
if code is None or out is None:
    sys.exit("the page has no example or no output block")
source = Path("swift/Sources/RiceMathFluidParticlesExample/main.swift").read_text(encoding="utf-8")
if code.group(1) != source:
    sys.exit("the example on the page differs from main.swift")
(work / "expected.txt").write_text(out.group(1), encoding="utf-8")
PY
swift run "${flags[@]}" RiceMathFluidParticlesExample > "$work/actual.txt"
diff "$work/expected.txt" "$work/actual.txt" || fail "the output of the example differs from the page"
echo "Swift: gate passed"
