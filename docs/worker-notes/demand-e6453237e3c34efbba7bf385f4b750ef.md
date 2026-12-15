Port the numbers and packed-bed public APIs to the existing generic Ada library.
Read the repository plan and existing Ada patterns before making changes.
Write fixture replay and behavior tests first, then implement the formulas and checks.
Keep the change within the row budget and verify with the Ada tests and full gate.
The modules contain eleven public functions; complete ports and tests exceed 400 added lines. Use the authorized continuation boundary: port all numbers and their shared scaled arithmetic first; packed-bed remains for continuation.
- 2026-12-15T08:53:08Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: ada/tests/numbers_tests.adb, ada/tests/numbers_tests.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-e6453237e3c34efbba7bf385f4b750ef.md.
Confirmed the new AUnit test fails before implementation because numbers.ads is absent. Added the core dimensionless-number formulas; formatting found two long test lines. Check the final line budget before choosing the exact continuation boundary.
The formatted code fits the row budget for the three core numbers and complete Rust property/error tests. The four later settling-number functions and packed-bed package require continuation; no plan or fixture was changed. AUnit now builds with warnings as errors.
Focused AUnit passed all eight test cases in 0.497 seconds, including 294 core-number fixture rows across both precisions. Full tools/gate.sh is running; review confirms formula order and error text match Rust.
Added the remaining core Rust properties: diameter scaling, zero speed, and matching rising/settling density differences. The focused suite passes; full gate has passed fixture integrity, specs, formatting, Clippy, and lint-standard checks so far.
Final scope review: 364 added lines, four new Ada files, no fixture changes. Continue with binary scaling and dimensionless_diameter, dimensionless_velocity, stokes_number, Ferguson-Church; then the four packed-bed functions, both-precision replay, and Rust property tests.
Full gate continues through the Rust tests without a reported failure. No further source edits are needed; waiting for the binding and Ada gate stages.
The gate passed Rust, WebAssembly examples, 254 ctypes tests, and 33 native Python tests. It is building and checking the offline wheel before the remaining language gates.
Full gate stopped at Go staticcheck because its default cache is read-only. Rerun the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/ so the sandbox permits cache writes.
The gate rerun passed Rust, WebAssembly and Python again with writable cache paths. Source changes are complete; waiting for Go and subsequent gates.
Go staticcheck and golangci-lint now pass with zero issues using writable caches. The full gate has advanced to Go race tests and benchmarks.
The second full gate passed Go race tests, benchmarks, and cross builds, then failed extracting git archive output for the standalone Go test. Investigate the archive output and run the exact Ada gate function separately without changing protected gate code.
A fresh git archive is valid and lists all 56 entries, so the Go archive failure appears transient. The declared Ada gate passed regression checks, library compilation and formatting; proof checks are running. Retry the full gate with the same writable caches.
Declared Ada gate checks passed: regressions, compile, format, 13 proved checks, and eight AUnit cases. gnatcheck is unavailable and was skipped by the unchanged gate. Full gate retry is in progress.
The full gate retry is repeating the binding checks successfully. No source or test changes since the passing Ada gate; awaiting the standalone Go archive step.
Final: Ada checks and 294 fixture rows pass. Full gate cannot reach GATE GREEN here: git archive piped to tar reproducibly fails, although writing the archive to a file validates. Leave gate code unchanged. Remaining: four later numbers with scaled arithmetic, all four packed-bed functions, and their fixture/property tests.
