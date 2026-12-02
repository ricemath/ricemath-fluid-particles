Port the seven dimensionless numbers and four packed-bed functions to Go.
Write table-driven fixture replays and Rust property-test ports first.
Preserve validation order, arithmetic rounding, and existing Go conventions.
Run focused race tests and the declared gate; keep changes within the four Go files plus this required record.
Confirmed empty CodeGraph index; read Rust algorithms and Go replay helpers. Next write tests before implementation.
Replay tests written first; initial build checks missing APIs. Implemented all eleven functions with Rust validation and scaling. Next finish property tests and run replays.
Completed property-test ports for scaling, force balance, settling limits, bed inversion, monotonicity, ranges and validation order. Focused race tests started.
Lint found missing explicit generic type on the replay1 call; fixed it. Full gate is running; all requested property-test groups fit below 800 lines.
All 822 primary fixture rows pass for both types. Settling files actually contain 143 rows each, not the packet stated 142; corrected test count only, with fixtures unchanged. Go lint reports zero issues.
Focused race tests pass: 822 primary rows and 143 settling rows per type, plus every requested Rust property-test group. Gate continues through no_std checks; no fixture or existing Go file changed.
Focused race suite passed in 0.246 seconds of test work. Full gate passed Rust, no_std, C and WebAssembly phases; waiting for final Go checks. Diff contains only four new Go files and this required notes file.
Gate reached Go staticcheck, then stopped because its default cache is read-only. Rerunning the unchanged gate with tool caches under ignored target/go5-cache.
Rerun passed all Rust/C/WebAssembly/Python phases and Go build, vet and formatting. Go analysis is now using writable caches; awaiting race tests and cross builds.
Go staticcheck and golangci-lint passed with zero issues; complete race suite passed. Gate now checks all five cross-build targets and big-endian vet.
All runtime and lint checks are green; cross compilation remains active with no reported failure. No additional source changes needed.
Finished: gate exited 0 with GATE GREEN, including race tests and all cross builds. All eleven APIs and requested property-test ports implemented; 822 primary plus 143 settling fixture rows per type pass. Only four new Go files and this required record differ from base.
