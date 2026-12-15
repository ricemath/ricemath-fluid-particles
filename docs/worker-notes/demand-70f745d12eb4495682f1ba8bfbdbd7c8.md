I will preserve the existing Ada hindered port and its acceptance tests. I will fix the retained formatting finding and reduce additions below 400 lines.
I will run focused Ada checks and tools/gate.sh to verify the result.
Formatting passes locally; the focused AUnit hindered test passes. The first suite run used a wrong version argument; I will use Cargo.toml for the next run.
I shortened two private input checks with equivalent expression functions; all seven AUnit tests and the Ada formatting check pass after rebuilding.
The full gate has passed lint, fixture integrity, Rust/C tests and SIMD checks so far; I am waiting for the remaining checks.
The gate also passed C smoke, WebAssembly replay and Python tests; remaining language checks are still running.
The gate stopped on a read-only Staticcheck cache. I will rerun with Go lint caches under target/.
The rerun has reached Go checks with writable cache paths; Ada formatting and fixture coverage remain intact.
Go lint and race tests passed. The gate then stopped in the standalone Go copy because tar received an invalid archive; I am checking the tool environment.
The Git shim truncated the archive. System Git produces a readable archive, so the unchanged gate is rerunning with /usr/bin first in PATH.
- 2026-12-15T07:55:04Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, CHANGELOG.md, ada/src/hindered.adb, ada/src/hindered.ads, ada/tests/hindered_tests.adb, ada/tests/simple_tests.adb, docs/worker-notes/demand-70f745d12eb4495682f1ba8bfbdbd7c8.md, src/batch.rs, src/simd/aarch64.rs, src/simd/mod.rs, tests/batch.rs.
Ada formatting, all seven AUnit tests and all 13 GNATprove checks passed in the gate; gnatcheck is unavailable and was skipped.
Perl tests and MATLAB tests passed. I removed two redundant comments for budget space; Ada formatting still passes.
System Node lacks TypeScript support. I will override only Git in PATH and keep the original Node; the shorter wall-ratio check passes all rebuilt Ada tests.
The corrected environment passes the standalone Go check and Ada formatting/proof checks again; the full gate continues.
- 2026-12-15T07:59:06Z launcher: no commit for 60 s; 634 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, CHANGELOG.md, ada/src/hindered.adb, ada/src/hindered.ads, ada/tests/hindered_tests.adb, ada/tests/simple_tests.adb, docs/worker-notes/demand-70f745d12eb4495682f1ba8bfbdbd7c8.md, src/batch.rs, src/simd/aarch64.rs, src/simd/mod.rs, tests/batch.rs.
The rerun passed all Ada and Perl tests and has reached MATLAB; no source failure has appeared.
Excel tests passed. Wine cannot write its runtime directory; I will rerun with XDG_RUNTIME_DIR under target/.
A removed blank line failed formatting during budget cleanup. I restored canonical formatting and restarted the gate with the corrected environment.
- 2026-12-15T08:02:07Z launcher: no commit for 60 s; 815 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, CHANGELOG.md, ada/src/hindered.adb, ada/src/hindered.ads, ada/tests/hindered_tests.adb, ada/tests/simple_tests.adb, docs/worker-notes/demand-70f745d12eb4495682f1ba8bfbdbd7c8.md, src/batch.rs, src/simd/aarch64.rs, src/simd/mod.rs, tests/batch.rs.
The final rerun passed Ada formatting, all seven AUnit tests and all 13 proof checks; the remaining checks continue.
Perl passed again; MATLAB is finishing before the Excel and Wine checks with the corrected runtime directory.
Finished: the row is within 400 net added lines including these notes. Ada tests, formatting and proof pass; the full gate stops only on Wine access to read-only /run/user/1000 despite the runtime override. gnatcheck is unavailable.
