Implement the C ABI fixture replay in capi/tests/replay.rs after reading the repository rules and signatures.
Compare all fixture inputs against the Rust core, including output bits, status positions, and error details.
Prove detection with the requested temporary Rouse mutation, restore it, then run the configured gate.
Keep fixtures and production code unchanged in the final result; record counts and timing here for the launcher.
Read the fixture reader, terminal/law variants, C signatures, and gate; designing a shared precision dispatch table with independent fixture-status checks and dirty-detail comparisons.
- 2026-12-02T11:12:57Z launcher: no commit for 60 s; 123 s elapsed. Files changed so far: docs/worker-notes/demand-a48d9d9fa4a647a1bdfec9899b7284a1.md.
Wrote the replay test with all 36 functions in a shared dispatch table, callback error tracking, core/detail/marker comparisons, and fixture coverage counts; running the focused test before mutation verification.
Focused tests passed: f64 2162 rows/592 errors (0.0499 s), f32 2160 rows/604 errors (0.0378 s), both with zero callback-origin errors; checking clippy and strengthening zero-detail float-bit checks.
Clippy passed. Requested temporary Rouse-to-Swamee-Ojha mutation was detected: replay failed with 26 f64 and 25 f32 differences naming rouse_drag_coefficient; restored capi/src/lib.rs byte-for-byte. Running the full configured gate next.
Full gate passed fixture integrity, specs, formatting, clippy, lint-standard self-tests, C lint, Python and shell lint; now running workspace tests. Confirmed the temporary mutation left no C-source diff.
Workspace test compilation is still running after the lint stages passed; no new failures or implementation changes. Waiting for gate completion before final handoff.
Workspace tests and doctests passed, including the restored replay test; generated validation report matches the committed report. Gate has reached no_std host tests.
no_std host tests and all 62 no_std doctests passed; documentation builds are in progress. Replay implementation remains 335 lines, no dependencies or fixture changes.
COMPLETE: tools/gate.sh exited 0 with last line GATE GREEN, including workspace/no_std tests, docs, microcontroller builds and 120 C smoke checks. Final replay covers f64 2162/592 and f32 2160/604 rows/errors in about 0.05 s total; mutation detected 26/25 Rouse differences and was restored. Launcher commit note: preserve these counts, timing, and mutation evidence; only replay test plus required worker notes were added.
