Implement caller-owned C error details in the existing wrapper and append the required repository guidance.
Read the plan, provenance and wrapper before changing code; add regression tests before implementation.
Preserve status codes and output behavior, then run focused C wrapper tests, no_std check and the declared gate.
- 2026-12-02T08:54:05Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-d72f55ac8bdb4ce593903a1bc407e8d9.md.
Added layout, text, error/success and concurrency regression tests; focused tests fail on the base because detail types and final arguments are absent. Implementing compact Fault conversion and the final write boundary next.
All 55 C wrapper tests pass, including error details for both precisions. The plain host no_std check fails on the existing firmware-only panic handler and host unwind mode; keep genuine no_std support and validate with panic-abort after extending handler availability.
The no_std C wrapper check passes with RUSTFLAGS='-C panic=abort'; its panic handler now covers all non-test no_std targets. The full gate has passed workspace tests and fixture/report checks and is completing no_std/doc/cross-target checks.
Gate completed with GATE GREEN; the 32-bit thumb no_std C wrapper check also passes with panic-abort. Final review extended panic-detail verification to both scalar precisions; rerunning the gate for that last test change.
Completed all 30 export signatures, compact Fault conversion, zero-filled UTF-8 details, final write handling, both-precision panic tests and AGENTS guidance. Final gate passes with GATE GREEN; host and thumb no_std checks pass with RUSTFLAGS='-C panic=abort' (the plain host command requires abort mode).
