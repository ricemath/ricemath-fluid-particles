Port the ten terminal and shape drag functions into four new Go files.
Write fixture replay and Rust property test ports before implementation.
Preserve Rust validation order and floating-point operation order.
Run focused Go tests and the declared project gate; leave changes on disk for the launcher.
Read Rust implementations and replay helpers; CodeGraph has zero indexed files, so source reads are required.
- 2026-12-02T20:57:28Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-ac9fb0d7429f4c36aaf973db713db1ea.md.
Wrote all replay and Rust property ports before implementation; extra fixture counts are 129 and 74, matching Rust tests.
Initial tests failed on absent APIs as required. Implemented ten functions and started focused race tests.
All requested property ports fit in 579 lines before extra solver edge checks. Full gate started; fixture and spec checks passed.
Focused tests exposed two test-port issues: fluid-sphere X rows intentionally bypass the Re-limited API, and a generic maximum-value case needs inspection. Correcting tests to Rust semantics.
Focused race suite passed: 310 main rows plus 129 shape and 74 fluid-sphere rows per precision; all property ports and solver edge checks pass.
Focused tests are green. Split bisection into a helper and addressed lint findings without exceptions; lint cache uses writable /tmp.
golangci-lint passes with zero issues. Gate passed Rust/C/Wasm/Python checks, then staticcheck could not write its default cache; rerunning gate with writable temporary caches.
Final diff review confirms four new Go files plus the launcher-required worker notes, 620 lines total; no existing API, fixture, dependency, or configuration file changed.
Gate now passes staticcheck, golangci-lint, all Go race tests and benchmarks; waiting for its five platform cross builds and big-endian vet.
Complete: tools/gate.sh exited 0 with GATE GREEN using writable temporary lint caches. All ten APIs, both-precision fixture replays, every requested Rust property port, and extra solver edge tests are written; no ports omitted.
