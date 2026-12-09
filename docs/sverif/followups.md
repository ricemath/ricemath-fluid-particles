KEY_TAIL: SVERIF-FIX-R4-1-CORE-EDGE-ORACLE
TITLE: Compare edge values with the oracle
SIZE: m
DEPENDS_ON: none
TEXT: Resolve F3 (D3.1, D3.5, D3.10, D3.11, D3.12, D3.14, D3.17, D3.18). Generate edge rows with mpmath from tools/sverif/fresh_points.py. No ignored test exists for these. If a check shows wrong code, record an ignored failing test and do not fix src/.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/edge_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given generated edge rows for the named small, large, cancelling and extreme inputs, when they replay in f32 and f64, then each value or error kind equals the O result.
2. Given the neighbor above 1 of crosswise_sphericity, when it runs, then InvalidInput names it.
3. Given the derived Re = 1 limit of hadamard_rybczynski_terminal_velocity, when both typed neighbors run, then the documented value or OutOfRange follows.

KEY_TAIL: SVERIF-FIX-R4-2-C-WASM-ERRORS
TITLE: Complete the C and wasm error matrices
SIZE: m
DEPENDS_ON: none
TEXT: Resolve F3 (D5.2, D5.4). No ignored test exists for these. If a check shows wrong code, record an ignored failing test and do not fix src/.
Files it may change: capi/tests/replay.rs, wasm/tests/replay.mjs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each C error kind that a call can reach and a success, when it occurs, then the code, kind name and detail match the header.
2. Given each wasm error category, when it occurs, then FluidParticlesError keeps the status, field and reason of the core error.

KEY_TAIL: SVERIF-FIX-R4-3-GO-FRESH-ERRORS
TITLE: Complete the Go fresh points and errors
SIZE: m
DEPENDS_ON: none
TEXT: Resolve F3 (D5.5, D5.6, D5.8). Exhaustion returns NoValue as documented; expect that. No ignored test of tests/sverif.rs exists for these. If a check shows wrong code, record an ignored failing test and do not fix src/.
Files it may change: go/terminal_test.go, go/fluidparticles_test.go, go/cgo/fluidparticlescgo_test.go, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given every numerical function that pure Go exports, when the fresh points replay in both types, then each value is within the bound of O and X.
2. Given each pure Go law constructor and error kind, when an invalid input runs, then the kind, field and reason are asserted.
3. Given each cgo error kind that a call can reach, when it occurs, then the Go error keeps kind, field and reason.

KEY_TAIL: SVERIF-FIX-R4-4-CTYPES-ERRORS
TITLE: Complete the ctypes error matrix
SIZE: m
DEPENDS_ON: none
TEXT: Resolve F3 (D5.10). No ignored test exists for this. If a check shows wrong code, record an ignored failing test and do not fix src/.
Files it may change: python/tests/test_replay.py, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each of the four core error variants, when a ctypes call raises it, then the exception class, base class and details are asserted.
2. Given a success after an error, when it returns, then no stale error is reported.

KEY_TAIL: SVERIF-FIX-R4-5-SHARED-REPLAY
TITLE: Move the nine local replays to common
SIZE: m
DEPENDS_ON: none
TEXT: Resolve F3 (D7.3); turns on later_suites_call_common_replay. The row needs the owner's permission to edit tests/common/ (AGENTS.md says rows may not).
Files it may change: tests/common/mod.rs, tests/bed_voidage.rs, tests/drag_more_curve.rs, tests/drag_more_shape.rs, tests/drag_more_simple.rs, tests/fluid_sphere.rs, tests/fluidization_more.rs, tests/law_more.rs, tests/settling_numbers.rs, tests/wall_factor.rs, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the nine suites, when they replay rows, then they call the shared replay with the same rows and bounds.
2. Given later_suites_call_common_replay without its ignore mark, when it runs, then it passes.
