# PLAN: ricemath-fluid-particles

Status 2026-12-01: all rows of release 0.1 are done; the owner publishes. Release 0.1.0 is
ready for the owner, with validation recorded in `docs/validation-report.json`. Nothing is published;
`publish = false` remains in place. Row keys below use their tails (the service adds `FPART-`).
Plan source: the owner's `ricemathplan` directory (domains/fluid-fluids-aero.md row FLUID-6;
08-owner-decisions.md; 14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Scope of release 0.1

Particles in a fluid, for `f32` and `f64`:

- Dimensionless numbers: the particle Reynolds number, the Reynolds number of a packed bed
  (`Re / (1 - voidage)`) and the Archimedes number.
- The drag coefficient of a sphere: Stokes, Oseen, Schiller-Naumann (seed); Clift-Gauvin,
  Haider-Levenspiel (sphere form), Morrison; Cheng, Khan-Richardson, Swamee-Ojha, Rouse.
- The drag coefficient of a non-spherical particle from its sphericity: Haider-Levenspiel and Ganser
  (isometric particles).
- The terminal velocity: the inverse solve of the force balance `Cd(Re) Re^2 = 4 Ar / 3` with any drag
  law (a closure and the upper end of its range), and Stokes' closed form.
- Transient settling under Stokes drag: the relaxation time, the velocity and the distance after a time.
- Hindered settling and bed expansion: the exponents of Richardson-Zaki (with the wall ratio),
  Garside-Al-Dibouni and Rowe, `v = v_t e^n` and its inverse (the voidage of an expanded bed).
- Packed beds: the pressure gradient by Ergun, KTA and Kozeny-Carman, and the superficial velocity from
  the Ergun gradient (the stable root of the quadratic).
- Minimum fluidization: the Reynolds number from the Ergun balance (voidage and sphericity) and from
  the fits of Wen-Yu, Chitester and others, and Grace.
- One `DragLaw<T>` enum for every drag correlation, with `drag_coefficient(law, re)` and
  `settling_velocity(law, ...)`.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; dependency `libm` only, no dev-dependency, no other ricemath crate; lint standard v1
(`tools/lint/`) from the first commit.

Adjustments to the plan row (2026-12-01):

1. The plan row names `fluids` drag.py and packed_bed.py as sources. No `fluids` source was read: the
   Rust code is written from the mathematics. `fluids` 1.3.1 (MIT) was CALLED for route X values only
   (`drag_sphere`, `v_terminal`, `Ergun`, `KTA`), from the owner's oracle environment.
2. Properties (density, viscosity) are inputs. There is no dependency on a property crate.
3. Each correlation has a stated range (crate choices, in the specs and in `PLAN.md` design point C4).
   An input outside it is `Error::OutOfRange`, never an extrapolated value.
4. Not in 0.1: the piecewise Clift drag curve, Flemmer-Banks, Carman's packed-bed correlation and the
   other packed-bed fits, wall factors of the terminal velocity, non-Newtonian fluids, bubbles and drops,
   the voidage of a random bed, the terminal velocity of a non-spherical particle with its own orientation
   rules, dispersion and Basset (history) force, the integration of trajectories. A `fluids` method whose
   value did not agree with the commonly quoted form in the seed session (Clift's piecewise curve,
   Flemmer-Banks, Carman) is left out until a row reads its source paper.

## Later implemented Rust API

The release 0.1 inventory above is historical. The current Rust API has 62 numerical
functions. Later implemented specs supersede the historical exclusions for wall
factors, fluid spheres and the Wen-Yu limiting bed voidages. Random packed-bed
voidage and orientation-specific settling remain outside that implemented scope.
Later functions are public through their modules; the original 36 functions are
re-exported at the crate root. Binding coverage is separate from Rust coverage
(see `docs/sverif/report.md`); no complete later binding coverage is claimed.

- `spec/drag_more_curve.yaml`: `almedeij_drag_coefficient`, `ceylan_drag_coefficient`.
- `spec/drag_more_simple.yaml`: `engelund_hansen_drag_coefficient`, `graf_drag_coefficient`, `mikhailov_freire_drag_coefficient`.
- `spec/drag_more_shape.yaml`: `holzer_sommerfeld_drag_coefficient`, `tran_cong_drag_coefficient`.
- `spec/fluid_sphere.yaml`: `hadamard_rybczynski_factor`, `hadamard_rybczynski_drag_coefficient`, `hadamard_rybczynski_terminal_velocity`.
- `spec/fluidization_more.yaml`: `richardson_minimum_fluidization_reynolds`, `saxena_vogel_minimum_fluidization_reynolds`, `babu_minimum_fluidization_reynolds`, `thonglimp_minimum_fluidization_reynolds`.
- `spec/wall_factor.yaml`: `francis_wall_factor`, `haberman_sayre_wall_factor`, `munroe_wall_factor`, `di_felice_wall_factor`.
- `spec/settling_numbers.yaml`: `dimensionless_diameter`, `dimensionless_velocity`, `stokes_number`, `ferguson_church_dimensionless_velocity`.
- `spec/bed_voidage.yaml`: `wen_yu_voidage_inertial`, `wen_yu_voidage_viscous`, `fluidized_bed_pressure_drop`, `bed_height_at_voidage`.

Actual arithmetic precision and the open D45 discrepancies are documented in
`docs/precision-policy.md`. No numerical policy is changed by this documentation.

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float` (f32, f64) with `ZERO`, `ONE`, `TWO`, `HALF`, `NAN`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS` and `from_f64`, `to_f64`, `abs`, `min`, `max`, `sqrt`, `exp`, `exp_m1`, `ln`, `log10`, `powf`, `is_nan`, `is_finite`; the transcendental ones go through `libm`. |
| C2 | Units: the crate is unit-neutral. One consistent set per call (for example SI). `Re`, `Ar`, `Cd`, voidage, sphericity, exponents have no unit. Velocities of the drag functions are magnitudes; a terminal velocity is a magnitude (the particle moves down when heavier, up when lighter). |
| C3 | `Error` (`#[non_exhaustive]`, `Display`, `core::error::Error`): `InvalidInput { name, reason }` (an input outside its domain: not finite, negative, zero where a positive value is needed, voidage outside `(0, 1)`, sphericity outside `(0, 1]`, wall ratio outside `[0, 1)`), `OutOfRange { name, reason }` (a valid input outside the stated range of a correlation), `NoValue { reason }` (no value: overflow above the largest value of the type, a velocity above the terminal velocity in `expanded_bed_voidage`), `NoConvergence { reason }`. Checks come first, in the order of the arguments. Helpers in `crate::error`: `check_finite`, `check_non_negative`, `check_positive`, `check_open_unit`, `check_reynolds(re, re_max)`, `value`. |
| C4 | Stated ranges (crate choices; the specs give them): Stokes `Re <= 1`, Oseen 5, Schiller-Naumann 1000, Clift-Gauvin 3e5, Haider-Levenspiel 2.6e5, Morrison 1e6, Cheng 2e5, Khan-Richardson 1e5, Swamee-Ojha 1.5e5, Rouse 2e5; Haider-Levenspiel shape sphericity at least 0.026, Ganser 0.1 (and `Re <= 1e5`); KTA voidage in `[0.36, 0.42]` and `Re'` in `[1, 1e5]` (`OutOfRange` `voidage` and `velocity`); Kozeny-Carman `Re' <= 10`; `stokes_terminal_velocity` particle Reynolds number at most 1 (`OutOfRange` `diameter`); a terminal Reynolds number above `re_max` is `OutOfRange` `ar`. Each range end is a public constant of its module (`*_RE_MAX`, `*_SPHERICITY_MIN`). |
| C5 | Free functions with unique names (the correlation name first), so the crate root can re-export all of them. One public module per row, declared in the seed; a stub holds only its doc (row, signatures, method). The report row adds the root re-exports; no function row edits `src/lib.rs`. |
| C6 | The terminal velocity: no shared solver module. `terminal_reynolds_number` brackets from the Stokes root `t / 24` (every drag law here has `Cd >= 24 / Re`) and bisects (at most 200 steps, no allocation); the stub doc of `src/terminal.rs` gives the steps. `law::settling_velocity` calls it with the law and its `re_max`. |
| C7 | Stable forms (each stub doc states them): Morrison's fourth term as `0.411 x^0.06 / (1 + x^8)` with `x = 263000 / Re` (no overflow at a small Re in f32); Haider-Levenspiel `0.4251 Re / (Re + 6880.95)`; Swamee-Ojha in a factored form (no overflow of `(24 / Re)^4`); the minimum fluidization root as `c2 Ar / (sqrt(c1^2 + c2 Ar) + c1)` (no cancellation at a small Ar); the inverse Ergun root as `2 G / (b + sqrt(b^2 + 4 a G))`; the transient distance with a series of `x - (1 - exp(-x))` for `x < 0.5`; `exp_m1` for `1 - exp(-x)`. |
| C8 | Unchecked coefficients: the coefficients of Schiller-Naumann, Oseen, the Haider-Levenspiel shape polynomials, Ganser, Richardson-Zaki, Garside-Al-Dibouni, Rowe, Wen-Yu (33.7, 0.0408), Chitester (28.7, 0.0494) and Grace (27.2, 0.0408) were written from the commonly quoted forms; no paper was read and `fluids` was not called for them, so route X there is numpy of the same form (a check of the method, not of the coefficients). The sphere fits of `drag_curve` and `drag_simple`, Ergun and KTA agree with `fluids` to about 1e-15. A row that reads a source paper corrects the spec citation to `read: direct`; a coefficient change needs a new generator run (owner). |
| C9 | Accuracy: each fixture row holds its bound `|y - o| <= k eps scale`. `scale` is `|o|` plus the rounding terms of the inputs where the function amplifies them (the transient functions: the rounding of `x = t / tau`; the inverse functions: the condition of the root). `k` is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`), at least 16 (64 for the terminal velocity solvers). In the seed `k = 16` except Khan-Richardson (256 in f64, 128 in f32: the power 3.18 of a sum amplifies the rounding), the Haider-Levenspiel shape form (32), the terminal velocity functions (64) and two variants of `drag_coefficient` (32). |
| C10 | Fixtures: one file pair `tests/fixtures/values.tsv` (2162 rows) and `values_f32.tsv` (2160 rows) for all 36 functions, columns `function variant a1 a2 a3 a4 a5 error o o_dec scale k x mono`. Grids: Re from 1e-38 (Stokes) and 1e-12 to the range end and one step above; sphericity 0.026 to 1; Ar 0 to 1e10; terminal cases from 1 um to 5 mm particles in water and air; voidage 0.3 to 0.9; packed-bed velocities 1e-6 to 10 m/s; input error rows for each argument. A row within 1e-4 relative of a derived range boundary is not written. |
| C11 | `DragLaw<T>` (`#[non_exhaustive]`, `Clone`, `Copy`, `Debug`, `PartialEq`): one variant per sphere law and `HaiderLevenspielShape { sphericity }`, `Ganser { sphericity }`; the fixture variant text is the law in snake case (`ganser/0.7` with the sphericity). |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. Each spec cites the paper or
book of its correlation with `read: none` and locator `missing`. `fluids` (MIT) was called for values;
its source was not read (`PROVENANCE.md`).

| Route | What | Where |
|---|---|---|
| O | The published form in mpmath at 70 digits; for an inverse, `mpmath.findroot` of the forward relation (terminal velocity: `h(Re) / t - 1`, Illinois) | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath route: exact rational arithmetic (`fractions.Fraction`) where the form is rational; the published fit at 120 digits in exp/log form (an empirical fit has no independent derivation); closed roots or an own bisection for the inverse functions; the ODE integral and `mpmath.quad` for the transient functions. The generator stops when O and S differ by more than 1e-45 relative (largest: 1.5e-52) | the generator only |
| X | `fluids` 1.3.1 where it has the relation (`drag_sphere` methods, `v_terminal` with Stokes' law, `Ergun`, `KTA`), else numpy float64 of the textbook form or `scipy.optimize.brentq`; an `x` farther than 1e-6 scale from `o` is dropped | the `x` column |
| P | Properties: the `mono` column (Cd falls with Re, the gradient rises with the velocity, the minimum fluidization Re rises with Ar, the terminal velocity rises with the diameter), limits (`Cd -> 24 / Re`), order (Stokes at most Oseen), round trips of the inverse functions, the force balance at the terminal velocity, f32 against f64 | `tests/common/`, the test files |

Hard cases in the fixtures: `Re = 1e-38` (`24 / Re` is a value in f64 and `NoValue` in f32); `Re = 1e-12`
for Morrison and Swamee-Ojha (the published forms overflow in f32); `Ar = 1e-6` for the minimum
fluidization fits (the textbook root cancels); a small Ergun gradient (the textbook root cancels);
`t / tau` near 0 for the transient distance; the ends of each range and one step above (`OutOfRange`);
terminal Reynolds numbers above the range of the law. `tests/replay_guard.rs` proves that the textbook
forms fail those rows.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, `tests/common/` or `tools/`. The tolerances of the
stub functions come from a float mirror of the stated method, not from the code of the row. If a row cannot
meet a tolerance with a correct method, the author does not change the fixture and writes in the commit
message: the function, the fixture rows (variant, arguments), the largest measured error in units of the
fixture bound, and the method used. The owner then decides on a new generator run.

## Lint standard v1

This crate follows lint standard v1 (`tools/lint/`): the workspace lint tables of `Cargo.toml`,
`tools/lint/check_lints.py` (rules R1 to R6, with `--self-test`) and the lint steps of `tools/gate.sh`. New
code passes it, and no row weakens `tools/lint/` or the lint tables. The baseline holds one exception
(`src/float.rs`: the `f64` to `f32` cast of `from_f64`, an `#[expect]` with its reason) and an empty ruff
table except `S603` of `check_lints.py` (it runs ruff).

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `numbers`, `drag_basic`, oracle, fixtures, stubs, specs, gate | - |
| DRAG-CURVE-FITS | `drag_curve`: Clift-Gauvin, Haider-Levenspiel, Morrison | - |
| DRAG-SIMPLE-FITS | `drag_simple`: Cheng, Khan-Richardson, Swamee-Ojha, Rouse | - |
| DRAG-NON-SPHERICAL | `drag_shape`: Haider-Levenspiel shape form, Ganser | - |
| TERMINAL-VELOCITY | `terminal`: terminal Re (inverse solve), terminal velocity, Stokes velocity | - |
| STOKES-TRANSIENT-SETTLING | `transient`: relaxation time, velocity, distance | - |
| HINDERED-SETTLING | `hindered`: 3 exponents, hindered velocity, expanded bed voidage | - |
| PACKED-BED-PRESSURE-DROP | `packed_bed`: Ergun, KTA, Kozeny-Carman, Ergun inverse | - |
| MINIMUM-FLUIDIZATION | `fluidization`: Ergun balance, Wen-Yu, Chitester, Grace | - |
| DRAG-LAW-DISPATCH | `law`: `DragLaw`, `drag_coefficient`, `settling_velocity` | drag curve, drag simple, non-spherical, terminal rows |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 36 functions in f64 and f32, error details, generated header, C smoke test, fixture replay through C, input checks and thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | WebAssembly module `wasm/` with a plain C ABI, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | Python package `python/ricemath_fluid_particles` (ctypes over `capi/`), stubs, fixture replay with equal bits, thread test, docs/python.md | WASM-1 to -4 |

Each function row edits only its own module file and spec file and creates its own test file, so the
eight rows without a dependency run in parallel without conflicts.

## Not measured or not done in the seed

- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The float mirror
  uses the C library of the host, the crate uses `libm`; the factor 4 covers the difference.
- The coefficients of design point C8 are not checked against a paper or an independent package.
- No comparison with printed tables or measured settling data.
- Route S of the transient velocity is skipped above `t = 50 tau` (cancellation of the ODE integral);
  route O alone covers those rows.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step. The WebAssembly module `wasm/` and its JavaScript wrapper and the Python package `python/ricemath_fluid_particles` exist; they and the C library `capi/` are not published. The Fortran package `fortran/` calls that C library through `iso_c_binding`.
- Speed is not measured.
