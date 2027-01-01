SVERIF recheck 3, 2026-12-08; base ad71208426be36506a0a2306a8f79a132fbe450d. Grade B: F1 and F2 are closed; F3 remains partly open. Grouped IDs share only the stated evidence, not an exhaustive correctness claim.

| Statement IDs | Outcome | Evidence |
| --- | --- | --- |
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18, D1.19, D1.20 | yes | tests/sverif.rs compiles every one of 62 functions for both types; tests/doc_examples.rs compiles original root exports; check_specs: 19 specs, 62 implemented functions. |
| D1.21, D1.22, D1.23, D1.24, D1.27, D1.28 | yes | Float/Error/DragLaw definitions and constant declarations match specs; tests/law.rs and law_more.rs exercise dispatch. Core forbids unsafe, depends only on libm; std/no_std and thumb builds pass. Stub scan (todo!, unimplemented!, panic! in src/) has no matches. |
| D1.25 | SKIPPED | `python3 -I -c 'import mpmath'` works, `import fluids` fails with ModuleNotFoundError: the pinned upstream catalog is not available. Not counted as a pass. |
| D2.1 | yes | Closed in recheck 3: this statement needs O and the numpy/scipy X mirror, not `fluids`. fresh_f64, fresh_f32 and bed_rows_keep_independent_x pass; all 48 bed rows keep X. |
| D5.12 | SKIPPED | Inventory: the cgo and ctypes suites assert 36 present functions and the wasm suite 49, of 62 core functions. Whether each missing name is pending under an open row needs task state that this row does not read, so the pending status is unconfirmed. |
| D1.26 | yes | PLAN.md preserves the stated exclusions and pending-paper reasons; no scope change here. |
| D2.2, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D2.17, D2.18, D2.19 | yes | fresh_f64/fresh_f32: six target-rounded independent O points per function; 694 retained X cells overall; original route scales and independent mirror bound rules, using common::within/eps/finish. Existing full-law replays supplement fresh Stokes dispatch samples. |
| D2.20 | yes | Closed in recheck 2: empirical_f32_rounds_once is enabled and passes. Earlier failure (recheck 1) at Re=10: actual bits 1082447241, single-rounded f64 formula bits 1082447240. docs/precision-policy.md explicitly defers D45 implementation; disclosure does not satisfy this criterion. |
| D2.21 | yes | All spec citations retain read:none and locator:missing; no direct coefficient-source verification is claimed. |
| D2.22 | yes | `every_law_inverse_roots_and_velocities` covers all 18 present DragLaw variants (Ceylan has no variant) in f64 and f32 at three Re fractions: the root Re is chosen first, the inputs are derived from it, then settling_velocity must return it (velocity reconstruction, 1e-9 f64, 2e-3 f32 relative) and Cd Re^2 must equal 4/3 Ar at the returned root. Where Cd Re^2 is not monotone (Morrison, drag crisis) several roots exist, so only the force balance is asserted. Cd comes from the crate's forward law, which the fresh replay checks against O and X; no coefficient is re-typed. |
| D3.1, D3.18 | no | F3 open (B), narrowed: finite_extreme_matrix and finite_extreme_matrix_remaining pass for all 62 functions and both types (finite result, or an error that names an argument or a documented derived quantity); extreme_viscosity_factor passes. Still missing: finite answers at the extremes are not compared with O, the exact error kind is not asserted for valid extremes, and the derived Re = 1 limit of hadamard_rybczynski_terminal_velocity has no SVERIF neighbor check. |
| D3.2 | yes | Closed in recheck 3: invalid_pair_precedence and invalid_pair_precedence_remaining pass for every argument pair of all 62 functions in both types. |
| D3.4 | yes | Closed in recheck 3: endpoint_neighbors (0.026 and 0.1 with exact OutOfRange payload), shape_upper_neighbors (upper 1) and shape_lower_neighbors pass. |
| D3.6, D3.7 | yes | Closed in recheck 3: endpoint_neighbors (KTA voidage 0.36/0.42), packed_bed_derived_neighbors (both sides of Re' 1, 1e5 and 10) and packed_bed_exact_limits (the limits themselves) pass. |
| D3.8 | yes | Closed in recheck 3: terminal_root_endpoints (Ar = 0, root at re_max, root above it, invalid re_max) and terminal_boundary_neighbors (Stokes Re = 1) pass. |
| D3.15 | yes | Closed in recheck 3: hindered_endpoints passes; tests/hindered.rs velocity_sign_and_domain_errors covers the sign and above-terminal NoValue. |
| D3.16 | yes | Closed in recheck 3: tests/wall_factor.rs (ratio 0 gives exactly 1, invalid ratio, Re 0 and MAX) and finite_extreme_matrix_remaining pass; the gate runs both. |
| D3.5 | no | F3 open (B): shape_lower_neighbors and the extreme matrix enforce the domains, but the neighbor above 1 of crosswise_sphericity is not probed and small-input results are not compared with O. |
| D3.10, D3.11, D3.12, D3.14, D3.17 | no | F3 open (B): branch, finiteness and domain checks exist (transient_branch_neighbors, tests/drag_simple.rs, fixtures), but fresh O values at the named small, large and cancelling inputs are not generated or compared. |
| D3.3, D3.13 | yes | endpoint_neighbors passes endpoint and both typed neighbors for all 20 drag correlations; regime_neighbors independently checks the Richardson-Zaki branches at 0.2, 1, 200 and 500 and their neighbors in both types. |
| D3.9, D3.20 | yes | closure_errors_preserve_payloads passes every full core Error payload through the public terminal solver in f32 and f64; existing fixture tests supply real domain/range/overflow triggers. |
| D3.19 | yes | wen_yu_voidage_inertial now rejects e >= 1 with OutOfRange (sphericity); inertial_voidage_is_physically_admissible is enabled and passes in both types. Earlier note: F2 domain documentation closed: documented_inertial_voidage_admissibility passes in both types and the spec now explicitly permits finite algebraic e >= 1. The original physical-admissibility criterion remains unmet: p=0.01 returns e > 1, and downstream bed calls reject it. This is an intentional documented policy, not proof of physical admissibility. |
| D4.1, D4.2, D4.3, D4.4, D4.5, D4.6, D4.7, D4.8, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16, D4.17, D4.18, D4.19 | yes | Existing tests named by the 19 specs run P identities and replay monotonic groups for both types; law/law_more compare dispatch bits; transient, settling_numbers, fluidization_more and wall_factor exercise their stated limits. This evidence does not imply exhaustive D3 coverage. |
| D4.9 | yes | F1 closed: extreme_viscosity_factor and tests/fluid_sphere.rs properties/replay_rows pass; the factor increases from 2/3 and rounds to 1 at MAX. Independent mpmath rational evaluation confirms the limiting rounded value in both types. |
| D4.20, D4.21 | yes | units_and_solids_inventory checks sign and coherent SI-to-centimetre/gram conversion, h(1-e) conservation and unchanged fluidized-bed pressure drop. |
| D5.1, D5.3, D5.7, D5.9 | yes | C independent_all_exports covers 62 functions in both types with independent bounds, plus existing C/Rust bit replay. wasm check-types and replay cover all 49 declared functions/namespaces against native bits. cgo TestIndependentFreshPoints and ctypes test_independent_fresh_points cover all 36 present functions per type; their existing fixture replay and callback tests preserve C results. Missing later declarations are tracked under D5.12; independent per-binding route completeness is D7.3. |
| D5.5 | no | F3 open (B): `go test -run 'PureGoFreshPointsOX|InverseIteration' .` in go/ passes (TestInverseIterationExhaustionNoConvergence is skipped). The table of that test lists 36 functions; pure Go also exports others of the 62 (for example AlmedeijDragCoefficient, GrafDragCoefficient, WenYuVoidageInertial, FrancisWallFactor, StokesNumber), which have no fresh O/X replay. This corrects the R3-2 wording 'all present'. Exhaustion returns NoValue as the rustdoc of src/terminal.rs says, so the skipped test is not a code defect. |
| D5.2, D5.4, D5.6, D5.8, D5.10 | no | F3 open (B): fix row R3-2 added pure Go checks only; the C, wasm, cgo and ctypes error matrices did not grow. Live callback NoConvergence (cgo, ctypes), C input details and success clearing, one wasm error assertion and Go TestErrors do not cover every kind. |
| D5.11 | yes | Assessed only the specified base surfaces: Rust, C, wasm/JS, pure Go, cgo and ctypes. Absent pyo3/SIMD surfaces are not defects. |
| D6.1, D6.2, D6.4, D6.5 | yes | F2 documentation closed: tests/doc_examples.rs passes all 15 tests, including public_numerical_functions_have_precision_and_compiled_examples and public_numerical_constants_have_documented_units_and_examples; 66 Rust doctests pass. check_fn_docs prints public function rustdoc sections: ok. documented_later_scope_matches_implemented_specs passes; PLAN and precision-policy document later APIs, binding limits and actual arithmetic. |
| D6.3 | yes | PROVENANCE.md and spec citations distinguish unread/missing sources; no source locator or direct verification is invented. |
| D6.6 | yes | Rust doctests and tests/doc_examples.rs use consistent units and distinguish signed transient quantities from terminal magnitudes. |
| D7.1, D7.2, D7.4, D7.6 | yes | MANIFEST passes; oracle modules never call the crate. Fresh values are generated before Rust replay; input tuples are rejected against both reference directories after target rounding. Existing scales/bound rules are preserved. replay_guard.rs rejects deliberately incorrect results. |
| D7.3 | no | F3 open (B): later_suites_call_common_replay stays ignored (nine suites keep a local replay); the binding coverage table of the R3-3 section still applies. |
| D7.5 | yes | Every omission is explicit. The SVERIF regressions empirical_f32_rounds_once (D2.20) and inertial_voidage_is_physically_admissible (D3.19) are enabled and not ignored. Fresh X remains absent in two tiny-gradient Ergun inverse rows (742 of 744 rows retain X); no missing cell is counted as a passing X check. |
| D7.7 | yes | Closed in recheck 2: the gate now ends GATE GREEN (see the last section). Earlier failure (recheck 1): the required local gate reproduces the MATLAB package-test failure: test_pkg at line 19 calls build_pkg under checkout-local TMPDIR, which rejects it with output folder must be outside the checkout. test_pkg reports 1 of 2 passed. Rust/C/wasm/Python/Go/Perl steps reached before this failure pass. Full gate completion is not claimed; the independent XLL retry also fails at Wine runtime creation as recorded below. |
| D7.8 | yes | The predecessor SVERIF-1 dod.md has 117 unique statement rows and 129 lines; its document-only scope belongs to that row. This separately authorized verification row leaves dod.md unchanged. |

F1 (C originally; CLOSED; D3.1, D3.18, D4.9): the representable extreme-viscosity defect is fixed. `cargo test --offline --locked -j 2 --test sverif` passes extreme_viscosity_factor, already enabled by the fix row. Tests cover both MAX factors/drag calls and the f64 terminal rigid limit; independent O70 evaluation of tools/oracle/gen_fluid_sphere.py::factor rounds to 1 for both typed MAX inputs. Residual edge-matrix gaps belong to F3, not the closed defect.

F2 (B originally; CLOSED): D6.1/D6.2/D6.4/D6.5 documentation, D2.20 (empirical_f32_rounds_once passes) and D3.19 (inertial_voidage_is_physically_admissible passes).

F3 (B; OPEN in part): open statements after recheck 3 are D3.1, D3.5, D3.10, D3.11, D3.12, D3.14, D3.17, D3.18 (edge values against O), D5.2, D5.4, D5.5, D5.6, D5.8, D5.10 (bindings) and D7.3 (shared replay). Only D7.3 has an ignored failing test; the others are missing checks, not reproduced numerical failures.

Recheck commands: `cargo test --offline --locked -j 2 --test sverif` gives 10 passed, 2 ignored, 0 failed, 0.03 s. Explicit `empirical_f32_rounds_once -- --ignored` gives 1 failed in 0.00 s at Re=10; its one-bit difference is evidence for D2.20, not a widened fixture tolerance. `cargo fmt --all --check` passes.

Independent oracle retry: default `python3 -I` lacks mpmath; the isolated fallback imports mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 but lacks fluids. A read-only O70 rerun using tools/sverif/fresh_points.py helper relations and available tools/oracle modules recomputes 252 stored rows across 21 functions (bed, fluid sphere, shape, fluidization fits, wall factors and settling numbers), all within unchanged stored bounds. Full generator/upstream X/catalog retry remains SKIPPED because fluids is missing. No generated file or fixture was rewritten; remaining 492 stored O rows are replayed, not claimed regenerated.

Validation inventory: 744 stored fresh rows, 62 functions, six points per type/function and 742 retained X cells (the 48 bed X cells were generated by `--fill-bed-x`; only the x column of those rows changed). Oracle and replay evidence is numerical evidence, not direct paper/coefficient verification. Existing read:none/missing citations remain unchanged. No new coverage percentage is claimed; the prior 97.54% measurement belongs to the original review base.

Gate retry: `mkdir -p target/sverif-tmp target/sverif-cache` followed by `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" nice -n 10 bash tools/gate.sh`. The gate exits 1 after the MATLAB suite; numerical MATLAB replay still reports 4662 rows and zero differences. The package failure prevents a green result; no GATE GREEN is claimed. This recheck cannot change matlab/ or tools/gate.sh. The R2 local-gate row names the necessary follow-up; later Excel/XLL steps are not counted as verified by the full-gate attempt. A separate retry executes the unchanged XLL gate steps with checkout-local temporary, cache and XDG_RUNTIME_DIR folders: Windows static-library build, cross build and lint pass; the Wine harness exits 1 because wineserver still attempts to create its server directory in a read-only default runtime location. No Wine harness success is claimed.

R2-5 wasm update: wasm/tests/replay.mjs now also replays tests/sverif/generated/fresh_points.tsv through all 49 present wasm functions in both types (588 independent O/X rows, bound scale*k*eps), in addition to native bit comparison; every function must have an f64 and an f32 point. Callback functions (terminal_velocity, terminal_reynolds_number) run with the Stokes law and re_max 1, the same seed as the C test.
R2-5 callback errors: ctypes test_live_callback_no_convergence and cgo TestLiveNoConvergence stay unchanged. They show that a callback error propagates as NoConvergence; they do not show genuine iteration exhaustion in the solver. That case is not claimed here.
R2-5 continuation (not done in this row): full public error and success-clearing matrices for capi/tests/replay.rs, go/cgo/fluidparticlescgo_test.go, go/terminal_test.go and python/tests/test_replay.py, per-argument finite-extreme cases, and a genuine iteration-exhaustion case for the inverse APIs in each binding. No SVERIF regression is enabled by this row.

SVERIF: B 2026-12-06 7733290ac1f513aab3afd69cfc480310d46dfcdc

F3/D7.7: matlab/tests/test_pkg.m now picks its temporary folder outside the checkout when TMPDIR is checkout-local (build_pkg rejects in-checkout folders). tools/gate.sh runs the XLL wine harness with a run-local TMPDIR under target/xll/tmp. Gate result: GATE GREEN.

## Recheck 2

Every test of tests/sverif.rs is enabled: `cargo test --offline --test sverif` gives 20 passed, 0 ignored, 0 failed (0.64 s). No ignored failing test remains.

Closed in recheck 2 with this evidence: F2/D2.20 (empirical_f32_rounds_once passes), D3.19 (inertial_voidage_is_physically_admissible passes), D7.7 (local gate, GATE GREEN).

SKIPPED statements D1.25, D2.1, D5.12: `python3 -I -c 'import mpmath'` works (mpmath 1.3.0), but `import fluids` fails with ModuleNotFoundError, so the catalog and pending-row evidence stay unavailable. Still SKIPPED, never counted as a pass.

Still open (grade B, F3): D3.1/D3.18 and D3.2..D3.17 finite extremes and invalid-pair precedence for the other 58 functions, shape lower-domain neighbors, cross-argument domains; D5.2/D5.4/D5.5/D5.6/D5.8/D5.10 binding boundary and error matrices and genuine iteration exhaustion; D7.3 per-binding O/X/P coverage. No failing test reproduces these: they are missing checks. Follow-ups: docs/sverif/followups.md.

SVERIF: B 2026-12-06 83aedbcd4ea0d43030532e3a898ce9144f009b17

## R3-3 shared replay (F3, D7.3)

Row FPART-SVERIF-FIX-R3-3 may change only tests/sverif.rs and this report, so the later suites themselves are not moved. tests/sverif.rs now holds three checks. `row_suite_scan_is_complete` (passes) lists every row-replaying suite of `tests/` and fails when a new suite is not listed. `later_suites_call_common_replay` is **ignored and fails** when run with `--ignored`: nine later suites keep a local replay over `tests/data/` and do not call common::replay: bed_voidage, drag_more_curve, drag_more_shape, drag_more_simple, fluid_sphere, fluidization_more, law_more, settling_numbers, wall_factor. common::replay reads only tests/fixtures/values.tsv (37 functions), and rows may not edit tests/common/, so the fix needs a row that may edit those nine suites and tests/common/. `binding_suites_use_shared_replay` (passes) checks that each binding suite reads the shared generated rows (the binding equivalent of common::replay). `cargo test --offline --locked -j 2 --test sverif`: 22 passed, 1 ignored, 0 failed (0.62 s). No src/ file is changed.

Binding route coverage per function and type. Function sets: S37 = the 37 functions of tests/fixtures/values.tsv; F62 = all 62 functions of tests/sverif/generated/fresh_points.tsv; W49 = the 49 present wasm functions; B36 = the 36 present cgo/ctypes functions. Each cell holds for f64 and for f32 unless it says otherwise.

| Binding (suite) | O | X | P | Errors |
| --- | --- | --- | --- | --- |
| Rust core (tests/*.rs) | S37 by common::replay; the other 25 functions by local replays (D7.3 open) and F62 fresh | S37 where the row has x; F62 fresh where x is kept (742 of 744 cells) | S37 mono column by common::replay; the 9 later suites by local properties tests | S37 error rows; NaN/infinity names for F62 (fresh replay); finite extremes for 4 functions only |
| C (capi/tests/replay.rs) | S37 fixture rows and F62 fresh | F62 fresh where x is kept | not independent: bit equality with Rust only | S37 error rows; input details and success clearing for F62 (independent_all_exports); no full matrix |
| wasm (wasm/tests/replay.mjs) | W49 fresh, native bits for W49 | W49 fresh where x is kept | not independent: native bit equality only | not demonstrated per function |
| cgo (go/cgo) | S37 fixture agreement and B36 fresh | B36 fresh where x is kept | not independent: C bit equality only | live callback NoConvergence for the 2 inverse functions; no full matrix |
| ctypes (python/tests/test_replay.py) | fixture rows (test_fixture_rows_replay) and B36 fresh | B36 fresh where x is kept | not independent: C bit equality only | live callback NoConvergence for the 2 inverse functions; no full matrix |
| pure Go (go/fluidparticles_test.go) | S37 fixture tables (values.tsv, values_f32.tsv) | fixture x only; no fresh points | not demonstrated | TestErrors and fixture error rows; no full matrix |

D7.3 stays **no** (F3 open, grade B): the nine local Rust replays, independent P for every binding, fresh points for the functions outside W49 (wasm), B36 (cgo/ctypes) and pure Go, and full error matrices are not done.

## Recheck 3

`cargo test --offline --locked -j 2 --test sverif`: 29 passed, 0 failed, 1 ignored (later_suites_call_common_replay, F3, D7.3). New tests of this recheck: packed_bed_exact_limits, terminal_root_endpoints, hindered_endpoints. No src/ file is changed and no generated row is rewritten.

Closed: D2.1, D3.2, D3.4, D3.6, D3.7, D3.8, D3.15, D3.16. Still SKIPPED: D1.25 (no `fluids`), D5.12 (pending status unconfirmed). Still open: finding F3, grade B; follow-ups are in docs/sverif/followups.md.

SVERIF: B 2026-12-08 ad71208426be36506a0a2306a8f79a132fbe450d

## Open-finding repairs

The current disposition, proof commands and reachability limits are in
`docs/sverif/followups.md`. The historical findings above remain a record of the
checks on their named inputs. This repair does not assign a grade.

New independent edge rows are generated by `tools/sverif/edge_points.py` with
mpmath at 180 digits and target-rounded inputs. SVERIF now compares their values
or representability errors, probes the missing crosswise-sphericity neighbor,
and derives the fluid-sphere terminal boundary from Re=g/12. Supplemental row
driving and O-bound checks use the shared helpers; their X/P checks and schema
bounds are retained. The ignored shared-replay regression is enabled.

Pure Go fresh replay now requires all 62 scoped functions. Native error/detail
and success-clearing matrices were added for C, wasm, cgo and ctypes, and the
Go constructor error test covers all 18 scoped laws in both precisions. The
obsolete skipped Go expectation of NoConvergence on bracket exhaustion was
removed: the documented exhaustion error is NoValue. Callback NoConvergence is
checked separately and is not called genuine solver iteration exhaustion.

D1.25 still needs the unavailable permitted upstream catalog. D5.12 still needs
task-service state, which this session is forbidden to read. Neither is counted
as passing. A full gate result is left to the factory, as required by this
session; the focused checks are recorded in the follow-up document.

## Recheck 4

Base 9c51f5b42300c3c11a6b3bc169f6bfe7f445cf1b. Commands run here, offline, with the results seen:

| Statements | Outcome | Evidence |
| --- | --- | --- |
| D3.1, D3.5, D3.10, D3.11, D3.12, D3.14, D3.17, D3.18, D7.3 (F3, Rust) | yes | `cargo test --offline --locked -j 2 --test sverif` -> 33 passed, 0 failed, 0 ignored (includes edge_oracle_values, crosswise_upper_neighbor, fluid_sphere_terminal_boundary_neighbors, later_suites_call_common_replay). Closed. |
| D3.16, D3.15 | yes | `cargo test --offline --locked -j 2 --test wall_factor --test hindered` -> 7 and 2 passed. |
| D5.2 (C) | yes | `cargo test --offline --locked -j 2 --manifest-path capi/Cargo.toml --test replay` -> 8 passed. Closed. |
| D5.5, D5.6 (pure Go) | yes | `go test -run 'PureGoFreshPointsOX|InverseIteration|TestEveryLawErrorDetails' .` in go/ -> ok. Closed. |
| D5.4, D5.8, D5.10 (wasm, cgo, ctypes) | SKIPPED | wasm replay needs a built package (`node tests/replay.mjs` gets no module path), ctypes needs the built `pyrmathfluidparticles` module, and go/cgo has no runnable test without the built C library here. The repair claims are not confirmed in this recheck and are not counted as a pass. |
| D6.1, D6.2, D6.4, D6.5 | no | New finding F4: `cargo test --offline --locked -j 2 --test doc_examples` -> 15 passed, 1 failed: readme_and_guide_links_resolve_to_repository_files, `README.md: broken link .../docs/pages/bibliography.md`. The file docs/pages/bibliography.md does not exist (docs/pages holds examples.md, functions.md, under-construction.md). |
| D1.25 | SKIPPED | `python3 -I -c 'import mpmath'` works; `import fluids` fails with ModuleNotFoundError. Limit: the permitted pinned catalog is not available and may not be replaced by a guess. It keeps its grade. |
| D5.12 | SKIPPED | Needs task-service state that this row may not read. Limit: unconfirmed, no pass claimed. |

F3: closed for Rust, C and pure Go. The wasm, cgo and ctypes parts are unconfirmed (not re-run here), so they stay open at grade B until a run with the built packages confirms them.

F4 (B, OPEN): README link to a missing bibliography page; `doc_examples` fails. No code is corrected in this row; see docs/sverif/followups.md.

SVERIF: B 2027-01-01 9c51f5b42300c3c11a6b3bc169f6bfe7f445cf1b
