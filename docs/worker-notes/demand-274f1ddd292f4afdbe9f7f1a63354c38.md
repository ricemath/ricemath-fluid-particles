Implement the C ABI workspace member described by the work packet, keeping formulas in the core crate.
Read the plan, repository rules, existing signatures, and lint requirements before implementation.
Write unit tests first, prove the missing-crate failure, then implement scalar wrappers and status helpers.
Run focused tests and tools/gate.sh; preserve the authorized file scope and record results here.
The test-only file failed as required because Cargo could not find the C API package. Added the workspace member and wrappers; the initial 30 parity tests pass. First f64 drag rows overflow f32, so those cases verify matching errors and unchanged outputs; add successful f32 fixture cases next.
All 48 focused tests and workspace Clippy pass. Const slice patterns avoid indexing exceptions in the static version string; no lint baseline change is needed. Running the full project gate next.
The gate has passed fixture/spec checks, formatting, Clippy, lint self-tests, and Python/shell checks. Added a focused panic-containment test to verify status 6 leaves output unchanged; finishing workspace and no_std verification.
The first full gate ended GATE GREEN, and all 48 no_std C API unit tests passed. A subsequent doc capitalization edit also changed the Archimedes symbol; corrected it immediately and rerunning the gate on the final files, including the panic test.
Final verification complete: tools/gate.sh exited 0 with last line GATE GREEN; 49 C API tests pass with std and 48 without default features. The C API also builds for thumbv7em-none-eabihf without std (Cargo drops the unsupported cdylib type there). Root diffs match the packet exactly, no lint exception was added, and the complete change stays below 400 added lines. Ready for launcher handoff.
