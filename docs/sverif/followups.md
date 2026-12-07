KEY_TAIL: SVERIF-FIX-R2-1-EMPIRICAL-PRECISION
TITLE: Apply the published coefficient precision rule
SIZE: m
DEPENDS_ON: none
TEXT: Resolve F2/D2.20, starting with Schiller-Naumann and the fluidization fits. Enable empirical_f32_rounds_once in tests/sverif.rs. Use docs/precision-policy.md to inventory the remaining caller-type empirical paths; preserve domains, typed branch boundaries, libm use and fixture bounds. Stop at a useful module boundary within 40 minutes and create a dependent continuation with each unfinished module named; do not claim D2.20 closed until all empirical paths comply.
Files it may change: src/drag_basic.rs, src/fluidization.rs, tests/drag_basic.rs, tests/fluidization.rs, tests/sverif.rs, docs/precision-policy.md, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given f32 Schiller-Naumann inputs including Re=10, when the empirical formula runs, then the enabled empirical_f32_rounds_once in tests/sverif.rs agrees bitwise with a single-rounded f64 evaluation.
2. Given f32 fluidization fits, when independent oracle cases run in tests/fluidization.rs, then coefficient evaluation follows D45 and existing domain and error contracts pass.
3. Given the precision inventory, when docs/precision-policy.md is reviewed, then every unfinished empirical module is named in a specific dependent continuation and D2.20 stays open for those modules.

KEY_TAIL: SVERIF-FIX-R2-2-BED-ADMISSIBILITY
TITLE: Resolve the inertial bed voidage acceptance gap
SIZE: m
DEPENDS_ON: none
TEXT: Resolve F2/D3.19: the documented algebraic fit accepts p=0.01 and returns e>1, while the original criterion requires a physical bed voidage. Implement an explicit admissibility error policy consistent with downstream bed inputs and document the valid algebraic versus physical ranges. Enable inertial_voidage_is_physically_admissible after adapting it to the defined rejection contract; update documented_inertial_voidage_admissibility to match. Do not change fixture values or conceal the criterion by marking documentation alone as physical proof.
Files it may change: src/fluidization.rs, spec/bed_voidage.yaml, tests/bed_voidage.rs, tests/sverif.rs, docs/precision-policy.md, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given accepted physical sphericity inputs, when the inertial fit succeeds, then the result is in the documented physical voidage interval in tests/sverif.rs::inertial_voidage_is_physically_admissible for both types.
2. Given p=0.01 and typed neighbors of the admissibility boundary, when the fit is called, then the defined rejection or valid physical result is checked with complete error payloads in tests/bed_voidage.rs.
3. Given the domain policy, when spec/bed_voidage.yaml and docs/precision-policy.md are compared with tests/sverif.rs, then the accepted/rejected regions agree and neither physical nor algebraic coverage is overstated.

KEY_TAIL: SVERIF-FIX-R2-3-CORE-EDGE-MATRIX
TITLE: Complete the remaining core edge checks
SIZE: m
DEPENDS_ON: none
TEXT: Resolve the remaining edge portion of F3: D3.1, D3.2, D3.4-D3.8, D3.10-D3.12, D3.14-D3.18. Reuse passing nonfinite_payload, endpoint_neighbors and regime_neighbors. No ignored regression is enabled by this tests-only row. Build independently classified finite-extreme, invalid-pair and derived-neighbor cases; do not infer expected errors from the core. Split unfinished modules into an explicit dependent continuation at 40 minutes.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each scalar argument and both types, when negative finite values, signed zeros, smallest subnormal, MIN_POSITIVE, MAX and paired invalid arguments run, then named domain/range/value results and precedence are checked in tests/sverif.rs.
2. Given shape, packed-bed, terminal and transient boundaries, when exact points and both typed neighbors run, then independently classified results and full payloads pass in tests/sverif.rs.
3. Given the original D3 matrix, when coverage is counted, then every missing case is either tested in tests/sverif.rs or explicitly named in a dependent continuation; no missing case is marked yes.

KEY_TAIL: SVERIF-FIX-R2-4-INDEPENDENT-ROUTES
TITLE: Complete independent bed and inverse routes
SIZE: m
DEPENDS_ON: none
TEXT: Resolve F3/D2.1, D2.22 and core D7.3 gaps. Add independent bed X and all-law inverse O/X cases using permitted oracle dependencies; retain generated input uniqueness and existing bounds. Record D1.25/D5.12 catalog and pending-row evidence as SKIPPED until permitted evidence is supplied in the repository; do not access the task service. No ignored regression is enabled by this row. Keep source provenance explicit and never substitute same-coefficient arithmetic for direct coefficient-source verification.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given fresh bed inputs for both types, when tests/sverif.rs replays generated O and independent X, then every bed function has retained X evidence within the existing spec bounds.
2. Given each present DragLaw, when independent roots and velocities run in tests/sverif.rs, then force balance and velocity reconstruction pass the inverse bounds for both types.
3. Given unavailable catalog or pending-row evidence, when docs/sverif/report.md is read, then the exact missing source remains SKIPPED and no absent binding is silently treated as complete.

KEY_TAIL: SVERIF-FIX-R2-5-BINDING-VALIDATION
TITLE: Complete independent binding and error coverage
SIZE: m
DEPENDS_ON: none
TEXT: Resolve remaining F3/D5.1-D5.10 and binding D7.3 gaps. Preserve C independent_all_exports, cgo TestIndependentFreshPoints/TestLiveNoConvergence and ctypes test_independent_fresh_points/test_live_callback_no_convergence. Prioritize independent wasm replay for its 49 present functions, then complete named boundary/error matrices without adding binding declarations. No ignored SVERIF regression is enabled by this row. At 40 minutes create a dependent continuation for any remaining binding and name its exact cases.
Files it may change: wasm/tests/replay.mjs, capi/tests/replay.rs, go/cgo/fluidparticlescgo_test.go, go/terminal_test.go, python/tests/test_replay.py, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given every present wasm function/type, when wasm/tests/replay.mjs runs, then generated independent oracle bounds pass in addition to native bit comparisons.
2. Given each binding's supported failure paths, when boundary tests run in capi/tests/replay.rs, go/cgo/fluidparticlescgo_test.go, go/terminal_test.go and python/tests/test_replay.py, then full public errors and success clearing are checked; unsupported paths have explicit reasons.
3. Given callback NoConvergence propagation, when the named tests run, then the report distinguishes callback errors from genuine iteration exhaustion and names any remaining binding coverage in a dependent continuation.

KEY_TAIL: SVERIF-FIX-R2-6-LOCAL-GATE
TITLE: Make the verification gate work with local temporary folders
SIZE: m
DEPENDS_ON: none
TEXT: Resolve F3/D7.7 after reproducing the current gate failure. Make the MATLAB package temporary-folder test compatible with the required checkout-local TMPDIR and ensure the XLL Wine runtime uses a writable run-local directory if needed. Keep every gate step, offline requirement, fixture check and lint configuration intact; no live-service, credential, pause or deployment changes. No ignored SVERIF regression is enabled by this row.
Files it may change: matlab/tests/test_pkg.m, tools/gate.sh, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given checkout-local TMPDIR and cache folders, when matlab/tests/test_pkg.m runs through tools/gate.sh, then package tests pass without requiring an external temporary folder.
2. Given writable run-local runtime folders, when tools/gate.sh runs the XLL harness, then the harness passes without changing installed tools or live services.
3. Given the full checkout-local gate command, when tools/gate.sh completes, then it exits zero and prints GATE GREEN as its last line.
