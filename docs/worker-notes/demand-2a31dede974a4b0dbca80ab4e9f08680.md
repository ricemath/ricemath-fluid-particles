Recheck the prior SVERIF findings against the merged fixes.
Read the plan, provenance, criteria, report, and follow-ups before judging evidence.
Run focused verification and independent oracle checks, then update the report and follow-ups.
Keep implementation and protected fixtures unchanged; finish with the configured gate.
Initial audit: viscosity test is enabled; documentation states D45 implementation remains deferred. Default isolated Python lacks mpmath; testing fallback and running focused checks next.
Focused SVERIF: 10 passed, zero ignored, 0.07 s. Added a pending D45 regression to retain executable evidence for F2; fallback numerical packages exist but fluids is absent. Gate is progressing through lint/build checks.
D45 regression explicitly fails at Re=10 by one f32 bit (1082447241 versus 1082447240); kept ignored under F2. C now independently replays 62 functions; cgo/ctypes fresh tests and live callback errors added, while wasm remains 49.
- 2026-12-07T02:27:31Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-2a31dede974a4b0dbca80ab4e9f08680.md, tests/sverif.rs.
Updated the statement table to grade B, closing F1 and documentation checks while preserving D45, physical-admissibility and incomplete-coverage findings. Recomputed O70 for 252 rows/21 functions without fluids; all unchanged bounds pass.
Wrote six R2 follow-up packets grouped by precision, bed policy, core edges, independent routes, binding validation and local gate. Added an ignored D3.19 regression so the remaining physical criterion has executable evidence.
Final focused suite: 10 passed, 2 ignored in 0.03 s; both ignored F2 tests were explicitly run and failed as expected. Closed declared numerical binding checks separately from broader independent-route completeness; gate has passed Rust, wasm and Python and is running Go checks.
Required local gate reaches MATLAB test_pkg and reproduces output-folder rejection under checkout-local TMPDIR. Protected implementation/test paths cannot be fixed in this recheck; recording D7.7 and the concrete gate follow-up instead of hiding the failure.
Gate exited 1 at MATLAB package validation; MATLAB numerical replay still reports 4662 rows and zero differences. Explicit ignored-test run confirms both F2 failures in 0.00 s. Retrying the previously unavailable XLL runtime check independently next.
The supplemental XLL retry first hit a shell invocation directory error, corrected immediately by preserving the gate script argument; Windows static-library compilation is now running with local runtime storage.
Final scope audit: only the report, follow-ups, SVERIF tests and required notes changed; protected paths and generated fixtures are unchanged. Schema/coverage checks found all 117 statement IDs exactly once and six valid R2 packets.
Finished: grade B, F1 closed, F2/F3 remaining findings and six R2 follow-ups recorded. Focused suite 10 passed/2 ignored; fmt, clippy and structure/scope checks pass. Full gate exits 1 at MATLAB; supplemental XLL build/lint pass but Wine runtime creation remains read-only despite local XDG_RUNTIME_DIR.
