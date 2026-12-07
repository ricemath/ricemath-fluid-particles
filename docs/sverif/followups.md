KEY_TAIL: SVERIF-FIX-R3-1-CORE-EXTREMES
TITLE: Add finite-extreme and pair-precedence checks
SIZE: m
DEPENDS_ON: none
TEXT: Resolve F3 (D3.1, D3.2, D3.4-D3.8, D3.10-D3.12, D3.14-D3.17, D3.18): the other 58 functions: negative finite, signed zero, subnormal, MIN_POSITIVE and MAX per argument in both types; invalid-pair precedence; shape lower-domain neighbors. No ignored test exists for these; add checks and keep tools/gate.sh green. If a check shows wrong code, record an ignored failing test and do not fix src/.
Files it may change: tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each of the 58 remaining functions, when every scalar argument takes a finite extreme in f32 and f64, then the result or the exact Error payload is asserted.
2. Given every invalid argument pair, when the function runs, then the documented first error is returned in both types.
3. Given the shape lower-domain neighbors, when they run, then the typed neighbors give the documented results.

KEY_TAIL: SVERIF-FIX-R3-2-BINDINGS-ERRORS
TITLE: Complete binding boundary and error matrices
SIZE: m
DEPENDS_ON: none
TEXT: Resolve F3 (D5.2, D5.4, D5.6, D5.8, D5.10, D5.5): C, cgo, ctypes, wasm and pure Go: error kinds, success clearing, finite extremes and genuine iteration exhaustion; fresh O/X/P inventory for pure Go. No ignored test exists for these; add checks and keep tools/gate.sh green. If a check shows wrong code, record an ignored failing test and do not fix src/.
Files it may change: capi/tests/replay.rs, go/cgo/fluidparticlescgo_test.go, go/terminal_test.go, python/tests/test_replay.py, wasm/tests/replay.mjs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each binding, when an invalid input or a boundary input is passed, then the error kind equals the core Error kind.
2. Given each inverse API, when the iteration limit is exhausted, then NoConvergence is returned and success clears the error.
3. Given pure Go, when the fresh points replay, then every present function and type is checked against O and X.

KEY_TAIL: SVERIF-FIX-R3-3-COMMON-REPLAY
TITLE: Move later suites to the shared replay
SIZE: m
DEPENDS_ON: none
TEXT: Resolve F3 (D7.3): later suites with local replay code in tests/ and the binding suites. No ignored test exists for these; add checks and keep tools/gate.sh green. If a check shows wrong code, record an ignored failing test and do not fix src/.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each later suite, when it replays rows, then it calls common::replay or a binding equivalent.
2. Given each binding, when the report is read, then O, X, P and error coverage is stated per function and type.
