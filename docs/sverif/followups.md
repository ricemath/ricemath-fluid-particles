# Repairs of the independent-check findings

This is the disposition of every open or skipped statement in recheck 3 of
`report.md`. It records proof and limits, without assigning a grade. Historical
recheck sections in the report describe their own earlier inputs.

| Finding / statements | Disposition and proof |
| --- | --- |
| F1; D4.9 | repaired previously; `tests/sverif.rs::extreme_viscosity_factor` remains enabled. `edge_oracle_values` adds independent 180-digit evaluations at zero, MIN_POSITIVE and MAX viscosity contrast for both types, including terminal velocity. |
| F2; D2.20, D3.19, D6.1, D6.2, D6.4, D6.5 | repaired previously; `empirical_f32_rounds_once`, `inertial_voidage_is_physically_admissible` and the documentation tests remain enabled. No new numerical-policy claim is made. |
| F3; D3.1, D3.18 | repaired for the reported edge-oracle gap: `edge_oracle_values`, `extreme_viscosity_factor`, `finite_extreme_matrix`, `finite_extreme_matrix_remaining` and `fluid_sphere_terminal_boundary_neighbors`. The new terminal boundary test derives Re=g/12 for its chosen inputs and checks the exact endpoint and each typed neighbor. The extreme matrices cover every argument of the 62 scoped functions; the new O table supplements them for the named difficult values, rather than claiming an oracle value for every Cartesian combination. |
| F3; D3.5 | repaired: `crosswise_upper_neighbor` checks the previously missing neighbor above one in both types; `edge_oracle_values` adds tiny shape factors and diameter ratios, and near-one factors. `shape_lower_neighbors` and `shape_upper_neighbors` retain domain checks. |
| F3; D3.10, D3.11 | repaired: `edge_oracle_values` replays generated tiny-Re Stokes, Morrison and Swamee-Ojha results, including representable f64 results and f32 NoValue on overflow. Existing fixture replays retain the exact 1e-38 input. |
| F3; D3.12 | repaired: `edge_oracle_values` adds fresh small-Archimedes Wen-Yu, Chitester and Grace points and tiny-gradient Ergun inverses, evaluated with the defining root at 180 digits. Existing fluidization and supplemental-fit fixtures retain the other fits and their small-input limits. |
| F3; D3.14 | repaired: `edge_oracle_values` compares velocity and distance with the independent exponential relation at tiny time, both typed neighbors of time/tau=0.5, the endpoint, and large time. The distance includes a subnormal f32 output. |
| F3; D3.17 | repaired: `edge_oracle_values` adds adjacent target-type densities for dimensionless diameter and velocity; `tests/settling_numbers.rs::replay_rows_and_route_p` retains equal-density, zero-diameter and zero Ferguson-Church cases. Extreme-argument checks remain in the SVERIF matrices. |
| F3; D5.2 | repaired for reachable C errors: `capi/tests/replay.rs::error_kind_matrix_and_clearing` checks full detail, unchanged output on failure, success clearing, null output, and all eight kind names in both precisions. Existing `input_checks` and `independent_all_exports` cover all scoped input positions. `capi/src/lib.rs` unit tests `helpers_and_strings` and `panic_preserves_output` cover the mapping and caught-panic path. The C numeric callback returns a scalar, not a core Error; it cannot inject NoConvergence. Bracket exhaustion returns NoValue by contract. UnknownError has a name but no numerical trigger. These are reachability limits, not invented passing live calls. |
| F3; D5.4 | repaired: `wasm/tests/replay.mjs` checks live InvalidInput, OutOfRange and NoValue details and a subsequent successful call in both types; every STATUS value has its public exception representation checked, and invalid module bytes reject load. JS law-only calls have no callback to inject NoConvergence; null native pointers and a Rust panic cannot be produced through this public JS interface. The representation checks are not presented as live occurrences of those kinds. |
| F3; D5.5 | repaired: `go/terminal_test.go::TestPureGoFreshPointsOX` explicitly requires 62 scoped functions and replays all six independent O/X points per function and type. The earlier 36-entry table fails that inventory assertion. `TestInverseIterationExhaustion` asserts the documented NoValue contract in both types; the obsolete skipped test expecting a different contract was removed. |
| F3; D5.6 | repaired: `go/fluidparticles_test.go::TestEveryLawErrorDetails` checks all 18 constructors against their direct correlations, asserting errors.Is/As, kind, field and exact reason for negative, zero, NaN and above-range Reynolds inputs in both types. Existing `TestErrors` covers all four error types and wrapping; exhaustion remains NoValue. |
| F3; D5.8 | repaired: `go/cgo/fluidparticlescgo_test.go::TestNativeErrorMatrixAndSuccess` checks three native error categories and success after each in both types. `TestLiveNoConvergence` exercises all four inverse callback paths and preserves the exact error object; `TestCallbackRecovery` covers panic/error return to Go. C null-pointer and caught-panic status cannot be requested through the pointer-owning scalar Go API. |
| F3; D5.10 | repaired: `python/tests/test_replay.py::test_native_error_matrix_and_success` checks native exception class, public base classes, kind, position, field and exact reason, followed by success, in both types. `test_live_callback_no_convergence` checks both inverse functions and precisions with exact callback-error identity. Native pointer failures cannot be requested through these pointer-owning Python functions. |
| F3; D7.3 | repaired: all nine original supplemental suites, plus x34 and uncertain, now call `common::replay_data` to drive rows and `common::replay_value` for O comparisons. Schema adapters retain their original column decoding, bounds, error assertions, counts and X/P checks. The previously failing `later_suites_call_common_replay` is enabled. `row_suite_scan_is_complete` still checks the suite inventory. |
| D1.25 (SKIPPED) | Cannot be closed in this repository offline: the permitted pinned fluids 1.3.1 public catalog is not supplied, and `import fluids` is unavailable. No upstream source was read, no catalog was guessed, and no pass is claimed. The existing PLAN exclusions remain applicable. |
| D5.12 (SKIPPED) | Cannot be closed from repository facts: the criterion asks whether missing declarations have pending task rows. This requires indexed task-service state; this session forbids access to the REST API or live services. Local binding tests prove their declared inventories, not task status. No pending-row claim or pass is made. |

## Numerical limits and reproducibility

`python3 tools/sverif/edge_points.py` generates
`tests/sverif/generated/edge_points.tsv` from the spec relations and the existing
independent shape oracle. It never imports or calls the crate or bindings. Inputs
are rounded to the target type before the 180-digit evaluation. The table header
records generator, date, package versions and precision. No reference value was
typed by hand. The original fixture files and their MANIFEST are unchanged.

The edge replay uses a fixed 64-epsilon relative budget, with two smallest
subnormal units as an absolute allowance. Four elementary products/sums can each
round by half a subnormal unit; a relative-only bound would incorrectly reject a
correct subnormal transient distance. This allowance is stated explicitly and is
not inferred from a maximum observed crate error. Existing fixture bounds are
unchanged. At MAX viscosity contrast, the independent rational formula rounds
to the rigid-sphere limit of one; it is not a bare finiteness assertion.

## Focused validation

- Rust SVERIF and all eleven adapted supplemental suites: passing; no ignored SVERIF test.
- C replay: eight tests passing, including the new native error matrix.
- Go scoped fresh points, exhaustion and all-law errors: passing.
- cgo native matrix, callback recovery, live NoConvergence, fresh points and fixture replay: passing.
- wasm replay: 4822 fixture rows and 904 independent oracle rows passing.
- ctypes replay: 13 tests passing.

The full `tools/gate.sh` run is reserved for the factory by the session rule.
It has not been run here; these focused results do not claim `GATE GREEN`.

## Author post-check repairs

- pyright `reportArgumentType` at oracle classification and serialization: repaired.
  `SupportsFloat` states the conversion required for serialization, and
  `mp.fabs` keeps magnitude comparison at arbitrary precision.
  `pyright tools/sverif/edge_points.py` reports zero errors;
  the original `object` annotations reproduce both reported errors.
- refurb `FURB113` at the shape and viscosity case pairs: repaired by grouping
  each pair in `rows.extend`. `refurb tools/sverif/edge_points.py` passes;
  the original adjacent appends reproduce both findings.
- Regenerating into a temporary directory reproduces all 78 stored numerical
  rows byte for byte (excluding the environment/date header). No fixture or
  numerical bound changed. `cargo test --offline --locked -j 2 --test sverif`
  passes all 33 tests, including `edge_oracle_values`, with none ignored.

- vulture unused `__gt__` and `other`: repaired by removing the custom
  `OracleValue` protocol and reusing `SupportsFloat` with `mp.fabs`.
  `vulture tools/sverif/edge_points.py` exits 0 without findings; the
  original protocol reproduces both findings. No lint exception was added.
