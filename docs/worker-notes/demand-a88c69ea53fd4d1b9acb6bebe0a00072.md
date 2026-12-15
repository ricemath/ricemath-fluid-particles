Read the plan and repository rules before changing SIMD code.
Check the merged batch implementation and add matching NEON kernels if selected.
Require the ARM64 build and emulator tools in the gate and prerequisite checks.
Run focused batch tests and the declared gate; record any environment limitation.
The merge includes NEON kernels and gate commands; prerequisite tests fail because ARM64 stubs are absent. Added the two tool names, target, and CI install entries. ARM64 batch tests are building.
ARM64 batch tests passed under QEMU, including f32/f64 bits and errors. Added package-provider mappings so setup tests recognize qemu-user and gcc-aarch64-linux-gnu. The full gate is running.
All 98 prerequisite regressions pass, including missing ARM64 tools and target. Full gate passed format, core clippy, lint-policy checks, and shell/JavaScript lint; it is running the project tests.
- 2026-12-15T05:58:29Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, ada/src/drag_basic.adb, ada/src/drag_basic.ads, ada/src/drag_curve.adb, ada/src/drag_curve.ads, ada/src/ricemath_fluid_particles.ads, ada/tests/fixture_support.adb, ada/tests/fixture_support.ads, ada/tests/foundation_tests.adb, ada/tests/foundation_tests.ads, ada/tests/run_tests.adb.
Gate progress: == C library: no_std static library for thumbv7em-none-eabihf == C library: example of docs/c-api.md, static and shared library, output as in the document == WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)
Gate progress: == WebAssembly: example of docs/wasm.md, output as in the document == Python: ruff check and ruff format --check (python/) == Python: package tests under pytest (ctypes over the C library)
Gate progress: == Python: pyo3 module tests (python/pyo3, pyrmathfluidparticles._native_pyo3) under pytest == Python: maturin wheel (pyo3 module and ctypes layer) build, install in a fresh venv, replay
Gate progress: checks still running; waiting for the current build or test.
Gate progress: == Go: build, vet, standard library only (go/)
Gate progress: == Go: gofumpt -l and goimports -l print nothing == Go: staticcheck and golangci-lint
The gate passed SIMD, Rust, C, WebAssembly, and Python, then staticcheck could not write its cache outside the checkout. Rerun with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/; no repository code change is needed.
Gate with writable caches: == gate prerequisite regression tests
Gate with writable caches: == C library: no_std static library for thumbv7em-none-eabihf == C library: example of docs/c-api.md, static and shared library, output as in the document == WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)
Gate with writable caches: == Go: build, vet, standard library only (go/) == Go: gofumpt -l and goimports -l print nothing == Go: staticcheck and golangci-lint
Gate with writable caches: == Go: tests with the race detector, benchmarks once
Gate with writable caches: current checks are still running.
Gate with writable caches: current checks are still running.
Gate with writable caches: == Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x
Gate with writable caches: current checks are still running.
Gate with writable caches: == Go: the module alone (a copy of go/ outside the repository)
With writable caches, Go lint, race tests, benchmarks, and cross-builds pass. The gate stopped at the isolated Go module copy because tar rejected the archive input. Inspect the copy step and the selected tar command next.
The Git shim produces invalid archive output; /usr/bin/git produces a valid archive listing. Rerun the gate with system Git for read-only Git commands and writable caches. No gate source or tests are weakened.
Gate with system Git and writable caches: == Python: package name prefix is pyrmath == Python lint v1 == shell lint v1
Gate with system Git and writable caches: == cargo test == SIMD: clippy and batch tests for aarch64 (NEON) under qemu
Gate with system Git and writable caches: == Python: package tests under pytest (ctypes over the C library) == Python: pyo3 module tests (python/pyo3, pyrmathfluidparticles._native_pyo3) under pytest == Python: maturin wheel (pyo3 module and ctypes layer) build, install in a fresh venv, replay
Gate with system Git and writable caches: == Go: tests with the race detector, benchmarks once == Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x == Go: the module alone (a copy of go/ outside the repository)
Gate with system Git and writable caches: == Ada: AUnit == Perl: perl -c and podchecker (perl/) == Perl: perlcritic severity 3 with perl/.perlcriticrc
Gate with system Git and writable caches: == Perl: perltidy -st shows no change == Perl: tests under prove == Perl: standalone CPAN tarball test outside the repository
Gate with system Git and writable caches: == MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/) == MATLAB: MEX gateway C lint == MATLAB: mkoctfile --mex build and Octave tests
Gate with system Git and writable caches: current checks are still running.
Gate with system Git and writable caches: == Excel: functions.json matches the JSDoc == Excel: tsc --strict --noEmit == Excel: eslint (typescript-eslint strict) and prettier --check
Gate with system Git and writable caches: == Excel: add-in build == XLL: capi static library (windows-gnu) == XLL: cross build with -Werror
Gate with system Git and writable caches: == XLL: clang-tidy and cppcheck == XLL: UDF harness under wine
The gate reached XLL after passing the standalone Go copy, Perl, MATLAB replay, and Excel tests. Wine cannot write /run/user/1000. Give Wine a writable XDG_RUNTIME_DIR under target/ and rerun without changing the gate.
Final: all requested code is present. ARM64 clippy and QEMU batch tests pass; all 98 prerequisite tests pass. The full gate passed every stage before its final Wine harness, which cannot create /run/user/1000/wine on the read-only filesystem even with a writable XDG_RUNTIME_DIR. GATE GREEN was not reached. Source changes are the ARM64 prerequisite/stub/provider entries and CI install entries; no fixtures, dependencies, plans, or numerical kernels were changed in this continuation.
