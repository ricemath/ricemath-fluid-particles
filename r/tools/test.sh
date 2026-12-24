#!/usr/bin/env bash
# Build the R package in a new folder under target/ and run its tests. Run by tools/gate.sh.
set -euo pipefail
cd "$(dirname "$0")/../.."
mkdir -p target/r
work=$(mktemp -d "$PWD/target/r/run.XXXXXX")
mkdir "$work/lib"
cp -R r "$work/pkg"
export RICEMATH_FLUIDPARTICLES_INCLUDE="$PWD/capi/include"
export RICEMATH_FLUIDPARTICLES_LIB="$PWD/target/release/libricemath_fluid_particles_capi.a"
R CMD INSTALL -l "$work/lib" "$work/pkg" >"$work/install.out" 2>&1 || { cat "$work/install.out"; exit 1; }
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include r/tools/c_results.c \
  "$RICEMATH_FLUIDPARTICLES_LIB" -ldl -lpthread -lm -o "$work/c_results"
"$work/c_results" >"$work/c_results.tsv"
export R_LIBS="$work/lib${R_LIBS:+:$R_LIBS}"
export RICEMATH_FLUIDPARTICLES_C_RESULTS="$work/c_results.tsv"
export RICEMATH_FLUIDPARTICLES_FIXTURES="$PWD/tests/fixtures"
export RICEMATH_FLUIDPARTICLES_DATA="$PWD/tests/data"
Rscript -e 'testthat::test_dir("r/tests/testthat", package = "ricemathfluidparticles", load_package = "installed", stop_on_failure = TRUE, stop_on_warning = TRUE)'
Rscript r/tests/example.R >"$work/example.out"
diff -u r/tests/example.out "$work/example.out"
