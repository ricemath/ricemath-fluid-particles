# Arithmetic precision and admissibility

`f32` and `f64` normally compute in caller type `T`, including solvers and transient series.
Coefficients, exponents and bounds convert through `T::from_f64` before use;
constant-only expressions inside it (such as `1.75 * 0.0408`) first evaluate in `f64`.
Transcendentals use matching `libm` functions; dispatch/closures retain the law's policy.
The four later settling-number functions in `numbers` use binary-scaled `f64` products
and roots before conversion to `T`; checks and density differences use `T`, as does
Ferguson-Church's term combination. They do not widen every operation.

Public constants are dimensionless `f64` parameters with no read errors. Range endpoints
are inclusive crate choices converted to `T`; Ferguson-Church coefficients are positive
empirical parameters. `DragLaw::re_max` does not validate shape parameters. `Float`
primitives may produce NaN/infinity; numerical `Result` functions check their documented
inputs and reject nonfinite final values with `NoValue`, but generally permit finite
underflow to zero. Fixture bounds cover sampled inputs/scales, not physical accuracy or correct rounding.

## D45 discrepancies deferred to implementation

D45 targets empirical evaluation in `f64` followed by one rounding for `f32` results.
Done (FPART-SVERIF-FIX-R2-1): `drag_basic` Schiller-Naumann, the seven `fluidization`
minimum-fluidization fits (Wen-Yu, Chitester, Grace, Richardson, Saxena-Vogel, Babu,
Thonglimp) and the inertial Wen-Yu voidage evaluate in `f64` with `libm`, then round once.
The caller-type empirical paths below do not implement D45 yet; D2.20 stays open for them.
A dependent continuation task must name each module in the table below. A change must
preserve domains, branch boundaries, validation bounds and binding agreement.

| Module | Empirical paths currently evaluated in `T` |
|---|---|
| `drag_curve` | Clift-Gauvin, Haider-Levenspiel, Morrison, Almedeij, Ceylan |
| `drag_simple` | Cheng, Khan-Richardson, Swamee-Ojha, Rouse, Engelund-Hansen, Graf, Mikhailov-Freire |
| `drag_shape` | Haider-Levenspiel shape polynomials, Ganser factors, Holzer-Sommerfeld, Tran-Cong |
| `hindered` | Richardson-Zaki branches/thresholds, Garside-Al-Dibouni, Rowe; Francis, Haberman-Sayre, Munroe, Di Felice |
| `packed_bed` | Ergun, KTA, Kozeny-Carman gradients and Ergun inverse |
| `fluidization` | Ergun balance; the viscous Wen-Yu voidage (128 bisection steps in `T`) |
| `numbers` | Ferguson-Church coefficients/term combination, despite scaled `f64` products/roots |
| `law`, `terminal` | Inherit empirical law precision; solver iterations use `T` |

Stokes/Oseen, dimensionless definitions, fluid-sphere viscosity relations, transient
integration, bed identities and generic hindered settling/inversion use caller-type
arithmetic; this does not claim D45 requires widening those definitions or algorithms.

## Bed voidage admissibility

`fluidization::wen_yu_voidage_inertial(p)` accepts finite `0 < p <= 1` and computes
`(1.75 * 0.0408 / p)^(1/3)`. Physical `0 < e < 1` mathematically requires `p > 0.0714`.
A result `e >= 1` (for example `p=0.01` in both types) is rejected with `OutOfRange` named
`sphericity`; it is never clamped. The test uses the result in the caller type, so typed
rounding to exactly 1 near the boundary is rejected too. The algebraic range `p > 0` is wider
than the physical range `p > 0.0714`; only the physical range is returned.
The viscous estimate uses 128 bisection steps
in `T`, has no separate admissibility/convergence check, and can round to one for tiny `p`.
No source paper was read: the spec retains `read: none`, `locator: missing`.

`tests/doc_examples.rs` audits all numerical functions and constants; Rust doctests run
all function examples. `tests/sverif.rs` checks later scope and inertial admissibility.
F2 documentation is addressed; D45 implementation remains open. Historical review
reports record their original audit, not a claim that all findings are now fixed.
