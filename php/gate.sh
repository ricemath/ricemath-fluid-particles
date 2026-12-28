#!/usr/bin/env bash
# Gate of the PHP package. A missing php is the only reason to skip; every other fault is an error.
set -euo pipefail
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."

fail() { echo "PHP gate failed: $*" >&2; exit 1; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')"
php -d ffi.enable=1 -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail 'extension_loaded("ffi") is false'

echo "PHP: generated files are current"
python3 -I tools/gen_php.py --check

echo "PHP: build the C library"
cargo build --release --offline --locked -p ricemath-fluid-particles-capi
library="$PWD/target/release/libricemath_fluid_particles_capi.so"
[ -f "$library" ] || fail "the C library is missing: $library"

echo "PHP: write the replay data"
mkdir -p target/php
cargo run --offline --locked --quiet -p ricemath-fluid-particles-wasm --example fixture_results > target/php/fixture_results.tsv

echo "PHP: syntax of each file"
while IFS= read -r file; do
  php -l "$file" >/dev/null || fail "syntax error in $file"
done < <(find php -name '*.php' | sort)

export RICEMATH_FLUID_PARTICLES_LIB="$library"
for test in coverage errors loader replay page; do
  echo "PHP: test $test"
  if [ "$test" = replay ]; then
    timeout 100s php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$test.php" target/php/fixture_results.tsv
  else
    timeout 100s php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$test.php"
  fi
done
echo "PHP: all checks passed"
