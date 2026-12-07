# Arithmetic precision and admissibility

The Rust API accepts `f32` and `f64`. Most functions compute in the caller type
`T`, converting decimal coefficients, exponents and range bounds with
`T::from_f64` before use. Constant-only expressions inside that conversion
(for example `1.75 * 0.0408` and `1.0 / 3.0`) are first evaluated in `f64`.
Transcendentals dispatch to the matching `libm` implementation. Solvers and
transient series also use `T`; dispatch functions preserve the selected law's
policy, and caller closures control their own arithmetic.

The exceptions are `numbers::dimensionless_diameter`, `dimensionless_velocity`,
`stokes_number` and `ferguson_church_dimensionless_velocity`: binary-scaled
products and roots use `f64`, followed by conversion to `T`. Input checks and
density differences use `T`; Ferguson-Church combines the scaled terms in `T`.
This also preserves small `f32` inputs while avoiding intermediate overflow.
It is not a blanket policy of evaluating every formula in `f64`.

Numerical constants are dimensionless `f64` values. Range constants describe
inclusive crate-selected endpoints; functions convert them to `T` for comparison.
Ferguson-Church coefficients are positive empirical parameters, not input range
limits. Reading constants cannot return an error; function errors are documented
with each function. `DragLaw::re_max` returns the selected bound in `T` without
validating the law's shape parameters. `Float` operations are primitive arithmetic
and may return NaN or infinity; numerical `Result` functions perform their stated
checks and reject nonfinite final values with `NoValue`. Finite underflow to zero
is not generally rejected. The error bounds in fixtures apply to their sampled
inputs and scales; they are not guarantees of physical accuracy or correct rounding.

## D45 discrepancies deferred to implementation

The review's D45 target is to evaluate empirical fits with published `f64`
coefficients in `f64`, then round once for an `f32` result. Current caller-type
formula evaluation does not implement that target. The following inventory names
the affected empirical paths; a separate implementation change must decide how
to preserve domains, branch boundaries, validation bounds and binding agreement.
No result or signature changes here, and passing fixture bounds do not settle D45.

| Module | Empirical paths currently evaluated in `T` |
|---|---|
| `drag_basic` | Schiller-Naumann (including the 0.687 exponent) |
| `drag_curve` | Clift-Gauvin, Haider-Levenspiel, Morrison, Almedeij, Ceylan |
| `drag_simple` | Cheng, Khan-Richardson, Swamee-Ojha, Rouse, Engelund-Hansen, Graf, Mikhailov-Freire |
| `drag_shape` | Haider-Levenspiel shape polynomials, Ganser factors, Holzer-Sommerfeld, Tran-Cong |
| `hindered` | Richardson-Zaki branch fits and thresholds, Garside-Al-Dibouni, Rowe; Francis, Haberman-Sayre, Munroe and Di Felice wall fits |
| `packed_bed` | Ergun, KTA and Kozeny-Carman gradients; Ergun inverse |
| `fluidization` | Ergun balance; Wen-Yu, Chitester, Grace, Richardson, Saxena-Vogel, Babu and Thonglimp root fits; both Wen-Yu limiting voidage estimates |
| `numbers` | Ferguson-Church coefficients/term combination remain in `T` even though its scaled products and roots use `f64` |
| `law`, `terminal` | Dispatch and inverse solves inherit the law's empirical precision; solver iteration remains a caller-type algorithm |

Stokes/Oseen arithmetic, dimensionless definitions, the fluid-sphere viscosity
relation, transient integration, bed height/pressure identities and generic
hindered-velocity/voidage inversion are caller-type definitions or algorithms.
Their rounding is documented without claiming that D45 requires widening them.
The four scaled settling functions are separately identified above rather than
claimed as final-only rounding implementations of every operation.

## Bed voidage admissibility

`fluidization::wen_yu_voidage_inertial(p)` validates finite `0 < p <= 1` and
returns the algebraic estimate `(1.75 * 0.0408 / p)^(1/3)`. Physically `0 < e < 1`
requires mathematically `p > 0.0714`. A finite estimate at or above one is not
clamped or rejected. At the boundary, typed rounding matters; callers must check
the actual result before passing it as physical bed voidage. For example, `p=0.01`
returns a finite value above one in both types. Bed height and pressure functions
reject such a voidage. A new rejection error or a narrower input domain would
change behavior and requires a separate implementation change.

The viscous estimate uses 128 bisection steps in `T`; it has no separate
admissibility/convergence check and can round to one at extremely small `p`.
No source paper has been read for either estimate: the constants remain commonly
quoted, with `read: none` and `locator: missing` in the spec. No physical validity
outside the admissible interval is implied by a finite algebraic result.

The per-function documentation audit runs in
`tests/doc_examples.rs::public_numerical_functions_have_precision_and_compiled_examples`;
Rust doctests compile and run each example. The scope and inertial behavior are
checked in `tests/sverif.rs::documented_later_scope_matches_implemented_specs` and
`documented_inertial_voidage_admissibility`. This resolves the documentation part
of F2; D45 implementation compliance remains open. The historical review report
is evidence of its original audit, not a current claim that all findings are fixed.
