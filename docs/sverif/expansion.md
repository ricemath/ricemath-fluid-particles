# Expansion after release 0.1

This is a scoped proposal, not a change to the release plan or an authorization to implement.
Evidence: `PLAN.md` (scope exclusions and C1–C11), `PROVENANCE.md`, all 19 `spec/*.yaml`
files, root re-exports in `src/lib.rs`, and `docs/sverif/dod.md` (especially D1, D5–D7).
SKIPPED: fluids 1.3.1 documentation, adjacent-module names/docstrings, and source papers;
no permitted local copy was supplied and this session prohibits research network access.
No download was attempted under that restriction. No upstream source was read.
The candidate set is repository-derived, not a complete upstream catalog.

## Source and licence checks

`PROVENANCE.md` records fluids 1.3.1 as MIT, documentation only; it does not authorize
reading its implementation. It records mpmath 1.4.1 and numpy 2.5.5 as BSD-3-Clause,
and scipy 1.18.1 (`scipy.optimize.brentq`) as BSD-3-Clause. These are the pinned
oracle tools below. Licences here are checked against that register, not a fresh download.
Repository spec relations are under the repository's MIT OR Apache-2.0 terms; underlying
paper/book text is not licensed for copying. Paper citations retain `read: none` and
`locator: missing`. No new empirical correlation, coefficient, measured dataset or reference value is supplied.
Any future measured/table data needs a separate source-terms check by the owner before use.
Unregistered papers or documentation require a licence check and provenance row before reading.

## Sizing and common requirements

All signatures below are sketches: `T: Float`, return `Result<T, Error>` unless shown, consistent units.
`d`, `rp`, `rf`, `mu`, `g` mean diameter, particle/fluid densities, dynamic viscosity, gravity;
`e` is voidage, `p` sphericity, `u` superficial velocity, `h` bed height. Names in the drafts
are spelled out. All FLUID-6 candidates belong to ricemath-fluid-particles.

A core estimate of 1–2 m rows includes one Rust function, spec, oracle generator work,
generated f32/f64 fixtures and O/X/P tests; split at that boundary if writing exceeds 40 minutes.
`B` adds six m rows per function: C, wasm/JS, pure Go, Go cgo, ctypes and pyo3, one each.
Pyo3 is absent per D5.11, so its first addition also needs 1–2 prerequisite m rows and
owner approval of any binding dependencies; its estimate is provisional, not release scope.
Thus `1+B` means seven m rows, `2+B` eight, plus any pyo3 prerequisite.
Other present bindings (MATLAB, Perl, Excel, XLL) need an owner coverage decision and separate rows;
these estimates do not silently include them. No SIMD/batch ABI or new core dependency is assumed.
All core work remains allocation-free, no_std, libm-only, range-checked and unit-neutral.
New test cases must run under one minute; no Petri change or whole-board read is needed.
Generators must produce fixtures independently of the crate; authorizes no fixture edit in this row.

## Candidates

Every row states a user reason and its repository evidence. O means mpmath at 70 digits
(60 only where inherited explicitly); X means independent pinned numpy/scipy or a documented
fluids call, never the wrapper under test; P means algebraic/physical properties.
Research estimates are additional m rows and cannot guarantee a formula before source review.

| ID / kind / owner | Name and Rust signature sketch | User reason and source | Source and licence | Oracle route | Size in m rows | Needs and original exclusion |
| --- | --- | --- | --- | --- | --- | --- |
| C1 Convenience / FLUID-6 | `drag_coefficient_from_velocity(law: DragLaw<T>, velocity:T, d:T, rf:T, mu:T)` | Users know slip velocity and properties rather than Re; compose `spec/numbers.yaml` and `spec/law.yaml`. | Repository relations, dual licence; fluids 1.3.1 MIT is a possible documented X call only. | O: substitute Re in each law; X: numpy and fluids where supported; P: velocity sign symmetry, law limits. | 1+B | No new tools; decide derived error names and zero-speed singularity. |
| C2 Convenience / FLUID-6 | `ergun_pressure_drop(d:T, e:T, u:T, rf:T, mu:T, h:T)` | Column designers want a drop over a height, not Pa/m; `spec/packed_bed.yaml` gives the gradient. | Repository relation, dual licence; Ergun (1952), unread paper, no text copied; fluids 1.3.1 MIT. | O: height times Ergun; X: numpy direct expression (fluids only after L docs check); P: linear height, increasing speed. | 1+B | No new tools; select nonnegative-height contract and overflow behavior. |
| C3 Convenience / FLUID-6 | `wen_yu_minimum_fluidization_velocity(d:T, rp:T, rf:T, mu:T, g:T)` | Bed users have properties and need a speed; `spec/fluidization.yaml` and `spec/numbers.yaml` supply both relations. | Repository relations, dual licence; Wen and Yu (1966), unread paper; numpy 2.5.5 BSD-3-Clause for X. | O: solve Wen-Yu balance for speed; X: numpy root; P: Re round trip and neutral buoyancy. | 2+B | No new tools; require rp >= rf for a bed; decide tiny-Ar scaling and density ordering. |
| C4 Convenience / FLUID-6 | `ferguson_church_terminal_velocity(d:T, rp:T, rf:T, mu:T, g:T, c1:T, c2:T)` | Sediment users want dimensional speed from the existing dimensionless fit; `spec/settling_numbers.yaml`. | Repository relation, dual licence; underlying citation has no verified bibliography; numpy 2.5.5 BSD-3-Clause. | O: dimensional force expression at 70 digits; X: numpy dimensional expression; P: dimensionless round trip, viscous/inertial limits. | 2+B | No new tools; stable scaling required near equal densities; coefficients stay caller inputs, no default dataset. |
| C5 Convenience / FLUID-6 | `hindered_velocity_from_solids_fraction(v_terminal:T, solids_fraction:T, n:T)` | Suspension users specify solids fraction rather than voidage; `spec/hindered.yaml` gives v = v_t e^n. | Repository relation, dual licence; Richardson and Zaki (1954), unread paper; numpy 2.5.5 BSD-3-Clause. | O: v_t (1-c)^n; X: numpy log1p expression; P: endpoints, sign, monotonic concentration for positive speed. | 1+B + 1 shared-helper | Requires an authorized Float log1p helper row for stable small-c evaluation; exclude c=1 as existing voidage does; preserve signed velocity. |
| S1 Sibling / FLUID-6 | `clift_piecewise_drag_coefficient(re:T)` | Fill the explicitly named missing sphere curve for comparisons; `PLAN.md` scope adjustment 4. | fluids 1.3.1 MIT documentation pending; primary source unidentified here, terms need check. | O: source-verified pieces; X: fluids if documented; P: branch bounds and creeping limit where applicable. | 2+B + 1–2 research | Original disagreement with commonly quoted form still unresolved; read primary source before any formula or draft. |
| S2 Sibling / FLUID-6 | `flemmer_banks_drag_coefficient(re:T)` | Offer the named alternative sphere fit; `PLAN.md` scope adjustment 4. | fluids 1.3.1 MIT documentation pending; primary paper/terms unverified. | O: verified fit; X: fluids if documented; P: positivity and source range. | 1–2+B + 1 research | Original value disagreement still holds; source-paper reconciliation required. |
| S3 Sibling / FLUID-6 | `carman_pressure_gradient(d:T, e:T, u:T, rf:T, mu:T)` | Compare a distinct packed-bed fit, not the existing Kozeny-Carman law; `PLAN.md` scope adjustment 4 and `spec/packed_bed.yaml`. | fluids 1.3.1 MIT documentation pending; exact Carman paper identity/terms need verification. | O: verified pressure form; X: numpy or documented fluids; P: low-speed limit, increasing speed. | 1–2+B + 1 research | Original disagreement still holds; identify the distinct correlation before drafting. Other packed-bed fits remain an unenumerated upstream gap. |
| A1 Adjacent / FLUID-6 | `random_bed_voidage(d:T, tube_diameter:T, p:T)` | Packing geometry is often known before voidage needed by Ergun; `PLAN.md` exclusion and `spec/bed_voidage.yaml`. | Repository topic only, dual licence; no selected fit, upstream docs/primary data terms unverified. | O/X: selected fit after research; P: physical voidage bounds and geometry limits. | 2+B + 2 research | Original random-bed omission still holds: Wen-Yu limiting fluidization voidages do not predict random packing. Any measured packing data needs owner terms check. |
| A2 Adjacent / FLUID-6 | `oriented_particle_terminal_velocity(d:T, rp:T, rf:T, mu:T, g:T, aspect_ratio:T, angle:T)` | A shape user's orientation may evolve or be prescribed; `PLAN.md` exclusion and `spec/drag_more_shape.yaml`. | Repository topic only, dual licence; no selected orientation paper/data; terms pending. | O: chosen fixed-orientation force balance; X: scipy root; P: symmetry and sphere limit if supported. | 2+B + 2 research | Original orientation-rule exclusion still holds; shape coefficients with supplied crosswise geometry do not define orientation dynamics. Scope fixed orientation first. |
| A3 Adjacent / FLUID-6, rheology inputs owned elsewhere | `power_law_terminal_velocity(d:T, rp:T, rf:T, consistency:T, flow_index:T, g:T)` | Newtonian viscosity inputs cannot describe shear-dependent settling; `PLAN.md` non-Newtonian exclusion. | Repository topic only, dual licence; no selected correlation/source, source terms pending. | O: selected generalized force balance; X: scipy root; P: Newtonian limit. | 2+B + 2–3 research | Exclusion still holds; decide generalized Re and validity. Rheology/property catalog crate ID unavailable here: owner must assign it; no property-crate dependency approved. |
| A4 Adjacent / FLUID-6 | `deformable_drop_terminal_velocity(d:T, rp:T, rf:T, mu:T, mu_particle:T, surface_tension:T, g:T)` | Users outside creeping spherical flow need deformation effects; `PLAN.md` bubble/drop exclusion and `spec/fluid_sphere.yaml`. | Repository topic only, dual licence; no selected deformation source or data, terms pending. | O/X: selected correlation and independent solve; P: spherical creeping limit. | 2+B + 2–3 research | Exclusion is partly superseded by Hadamard-Rybczynski; deformable/finite-Re regimes still absent. Owner must choose regimes, contamination model and data rights. |
| A5 Adjacent / trajectory/integration catalog crate, ID pending | `particle_trajectory_step(time_step:T, position:T, velocity:T, fluid_velocity:T, d:T, rp:T, rf:T, mu:T, g:T) -> Result<(T,T), Error>` | Users need position in changing flow, beyond the closed Stokes transient; `PLAN.md` trajectory exclusion and `spec/transient.yaml`. | Repository topic only, dual licence; no selected integrator/source, terms pending. | O: analytic Stokes benchmark; X: independent numerical integration after tool/source approval; P: convergence and zero time step. | 2–4 core + B + 2 research | Exclusion still holds; owner assigns integration crate before API work. No new solver tool or dependency approved; fixed-step scalar sketch only. |
| A6 Adjacent / particle-dynamics catalog crate, ID pending | `basset_history_force(times: &[T], slip_acceleration: &[T], d:T, rf:T, mu:T)` | Accelerating small particles may need omitted history force; `PLAN.md` exclusion and `spec/transient.yaml` no-history assumption. | Repository topic only, dual licence; no selected quadrature/source/data, terms pending. | O: analytic convolution cases after definition; X: approved independent quadrature; P: zero acceleration and time refinement. | 3–4 core + B + 2 research | Exclusion still holds; owner assigns catalog crate and slice/ABI contract. No hidden stored history or allocation; caller owns all samples. |

## Drafts and readiness

The five convenience candidates have drafts below `proposed/`, in the existing spec shape with
`status: proposed`. Their relations need no new source research; source-text verification remains
unclaimed just as in the input specs. Draft tests are future Rust test paths and named scenarios,
not claims of executed tests. Fixture paths are reservations, not files or hand-entered values.
C5 also requires a separately authorized shared Float log1p helper; it uses the existing libm
dependency. Core estimates assume coefficients follow each existing function's precision convention;
the implementation spec must state that convention explicitly (D6.2) before authoring.
Implementing them needs separately authorized generator/shared API rows because ordinary function
rows cannot edit those paths. Error precedence, public names and binding scope require owner selection.
Sibling and adjacent proposals deliberately have no invented formulas or premature draft specs.

## Ranked start order and decisions before work starts

1. C2 — `ergun_pressure_drop`, draft `proposed/ergun_pressure_drop.yaml`: confirm zero height is valid, gradient errors precede height scaling, and binding coverage.
2. C3 — `wen_yu_minimum_fluidization_velocity`, draft `proposed/wen_yu_minimum_fluidization_velocity.yaml`: approve bed density ordering, neutral-buoyancy zero and scaling requirements.
3. C1 — `drag_coefficient_from_velocity`, draft `proposed/drag_coefficient_from_velocity.yaml`: approve derived error fields, zero-speed InvalidInput and existing DragLaw variants only.
4. C5 — `hindered_velocity_from_solids_fraction`, draft `proposed/hindered_velocity_from_solids_fraction.yaml`: approve c in [0,1), a shared Float log1p helper row, stable small-c evaluation and signed-speed contract.
5. C4 — `ferguson_church_terminal_velocity`, draft `proposed/ferguson_church_terminal_velocity.yaml`: approve explicit coefficients, zero-density-contrast path and two-row numerical implementation.
6. S3 — Carman: identify primary correlation and resolve the recorded disagreement; approve provenance research.
7. S2 — Flemmer-Banks: verify paper, range and discrepant value before implementation sizing is final.
8. S1 — piecewise Clift: verify branch boundaries and all disagreements before authorizing a formula.
9. A1 — random bed voidage: choose packing geometry/fit and clear any data terms.
10. A2 — oriented particle: choose fixed orientation and geometry convention, without adding rotation dynamics.
11. A4 — deformable drops: select physical regimes, contamination assumptions and independently usable source/data.
12. A3 — non-Newtonian settling: assign property ownership and choose viscosity/Re conventions and correlation.
13. A5 — trajectories: assign catalog crate and approve integrator, error budget, ABI and bounded scope.
14. A6 — Basset force: assign catalog crate and approve quadrature, caller-supplied history and data layout.
