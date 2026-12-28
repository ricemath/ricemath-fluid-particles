#!/usr/bin/env bash
# Kotlin package gate: generated files, strict compilation, tests and the example of the page.
set -euo pipefail
here=${BASH_SOURCE[0]%/*}
[ "$here" = "${BASH_SOURCE[0]}" ] && here=.
cd "$here/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "kotlin/gate.sh: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is absent"
command -v java >/dev/null 2>&1 || fail "java is absent"
stdlib="$(dirname "$(dirname "$(readlink -f "$(command -v kotlinc)")")")/lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in $stdlib"

echo "== Kotlin: generated files are current"
python3 -I tools/gen_kotlin.py --check

echo "== Kotlin: C library and replay data"
cargo build --release --offline --locked -p ricemath-fluid-particles-capi
lib="$PWD/target/release/libricemath_fluid_particles_capi.so"
[ -f "$lib" ] || fail "the C library was not built"
mkdir -p target/kotlin/java target/kotlin/classes target/kotlin/example
cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-particles-wasm --example fixture_results \
  > target/kotlin/fixture_results.tsv

echo "== Kotlin: compile the Java sources and the Kotlin sources and tests"
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/fluidparticles/*.java
kotlinc -Werror -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes \
  kotlin/src/main/kotlin/com/ricemath/fluidparticles/kotlin/*.kt kotlin/src/test/kotlin/*.kt

run_java() {
  timeout 100s java --enable-native-access=ALL-UNNAMED -XX:-UsePerfData \
    -Dricemath.fluid-particles.lib="$lib" "$@"
}
classpath="target/kotlin/classes:target/kotlin/java:$stdlib"

echo "== Kotlin: tests"
for test in coverage errors page; do
  run_java -cp "$classpath" com.ricemath.fluidparticles.kotlin.TestMainKt "$test"
done
run_java -cp "$classpath" com.ricemath.fluidparticles.kotlin.TestMainKt replay \
  target/kotlin/fixture_results.tsv

echo "== Kotlin: the example of the page"
python3 -I - <<'PAGE'
import pathlib
import re

text = pathlib.Path("kotlin/README.md").read_text(encoding="utf-8")
code = re.search(r"```kotlin\n(.*?)```", text, re.DOTALL)
output = re.search(r"Output:\s*```text\n(.*?)```", text, re.DOTALL)
assert code and output, "the page has no example or no output"
pathlib.Path("target/kotlin/example/Example.kt").write_text(code.group(1), encoding="utf-8")
pathlib.Path("target/kotlin/example/expected.txt").write_text(output.group(1), encoding="utf-8")
PAGE
kotlinc -Werror -jvm-target 22 -cp target/kotlin/classes:target/kotlin/java \
  -d target/kotlin/example/classes target/kotlin/example/Example.kt
run_java -cp "target/kotlin/example/classes:$classpath" ExampleKt > target/kotlin/example/actual.txt
diff target/kotlin/example/expected.txt target/kotlin/example/actual.txt \
  || fail "the output of the example differs from the page"
echo "Kotlin: tests and the example of the page passed"
