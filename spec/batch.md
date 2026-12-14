# Batch API specification

status: implemented

Row: FPART-SIMD-1-BATCH-API-SCALAR-KERNELS. Module: `batch`. Types: `f32`, `f64`.

Scalar functions define each lane's bits, errors, validation, range and operation order.
The scalar YAML specifications supply the independent generated reference data.

| Public function | Scalar specification | Signature |
|---|---|---|
| `stokes_drag_coefficient_batch` | `drag_basic.yaml`, `stokes_drag_coefficient` | `pub fn stokes_drag_coefficient_batch<T: Float>(re: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>` |
| `oseen_drag_coefficient_batch` | `drag_basic.yaml`, `oseen_drag_coefficient` | `pub fn oseen_drag_coefficient_batch<T: Float>(re: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>` |
| `rouse_drag_coefficient_batch` | `drag_simple.yaml`, `rouse_drag_coefficient` | `pub fn rouse_drag_coefficient_batch<T: Float>(re: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>` |
| `batch_kernel` | No numerical formula | `pub const fn batch_kernel() -> &'static str` |

Equal lengths return `Ok(())` and write every lane, including scalar errors.
Empty slices succeed. Invalid lanes do not stop other lanes. Arithmetic order is unchanged.
Unequal lengths return `BatchError::LengthMismatch { input_len: re.len(), output_len: out.len() }`
and write nothing. `BatchError` implements `Display` and `core::error::Error`.
`batch_kernel()` returns `"scalar"`. Borrowed chunks have at most 64 lanes.
No SIMD feature, allocation, dependency or unsafe code is added. `no_std` works.

Validation in `tests/batch.rs` for both `given_f64_lanes_when_batched_then_scalar_bits_and_errors`
and `given_f32_lanes_when_batched_then_scalar_bits_and_errors`:

- O: `tests/common::replay` checks all selected rows in `values.tsv` and `values_f32.tsv` against mpmath within existing bounds.
- X: replay checks the independent float64 reference column.
- P: replay checks monotonicity. Scalar bits and errors match at lengths 0, 1, 63, 64, 65 and 200 with every fixture offset.
  NaN, infinity, negative, signed zero and above-range lanes are isolated at chunk boundaries and the tail.
  Shorter and longer output slices report typed lengths and leave output unchanged.

`given_scalar_implementation_when_queried_then_scalar_is_reported` checks the kernel name, error interface and display.
Citations: scalar specifications apply; no new source text was read (`read: none`, `locator: missing`).

## Function selection

This first batch API keeps three comparable, one-input sphere drag laws.
Stokes and Oseen use division and simple arithmetic. Rouse adds a square root.
They cover different arithmetic costs without powers, iteration or extra input slices.
Other arithmetic candidates remain scalar to keep this first API small.
No speed increase is claimed for these scalar kernels.

| Candidate functions | Decision and reason |
|---|---|
| `stokes_drag_coefficient` | Chosen: one division, a common low-Reynolds baseline. |
| `oseen_drag_coefficient` | Chosen: fixed arithmetic with the same input layout as Stokes. |
| `rouse_drag_coefficient` | Chosen: fixed arithmetic and square root, with a wider Reynolds range. |
| `particle_reynolds_number`, `packed_bed_reynolds_number`, `archimedes_number` | Left out: arithmetic candidates, but need four or five input slices. |
| `dimensionless_diameter`, `dimensionless_velocity`, `stokes_number`, `ferguson_church_dimensionless_velocity` | Left out: scaled products use exponent handling and `powf`; the last also selects a stable branch. |
| `schiller_naumann_drag_coefficient`, `clift_gauvin_drag_coefficient`, `haider_levenspiel_drag_coefficient`, `morrison_drag_coefficient` | Left out: the fits use powers. |
| `cheng_drag_coefficient`, `khan_richardson_drag_coefficient`, `swamee_ojha_drag_coefficient` | Left out: the fits use powers or exponentials. |
| `almedeij_drag_coefficient`, `ceylan_drag_coefficient` | Left out: powers or exponentials dominate the fits. |
| `engelund_hansen_drag_coefficient`, `graf_drag_coefficient`, `mikhailov_freire_drag_coefficient` | Left out: valid arithmetic candidates; the three selected laws cover division, arithmetic and square root for this part. |
| `haider_levenspiel_shape_drag_coefficient`, `ganser_drag_coefficient`, `holzer_sommerfeld_drag_coefficient`, `tran_cong_drag_coefficient` | Left out: powers, exponentials or logarithms, with additional shape inputs. |
| `hadamard_rybczynski_factor`, `hadamard_rybczynski_drag_coefficient`, `hadamard_rybczynski_terminal_velocity` | Left out: arithmetic candidates from a separate fluid-sphere model; keep this part on solid-sphere drag. |
| `terminal_reynolds_number`, `terminal_velocity`, `settling_velocity` | Left out: iterative force-balance solve with early termination. |
| `stokes_terminal_velocity`, `stokes_relaxation_time` | Left out: arithmetic candidates, but need several physical-property input slices. |
| `stokes_transient_velocity`, `stokes_transient_distance` | Left out: exponential evaluation; distance also selects a small-time series. |
| `richardson_zaki_exponent`, `garside_al_dibouni_exponent`, `rowe_exponent`, `hindered_settling_velocity`, `expanded_bed_voidage` | Left out: powers or logarithms; Richardson-Zaki also selects Reynolds regimes. |
| `francis_wall_factor`, `haberman_sayre_wall_factor` | Left out: arithmetic candidates for confinement corrections, outside the selected sphere drag laws. |
| `munroe_wall_factor`, `di_felice_wall_factor` | Left out: powers. |
| `ergun_pressure_gradient`, `kozeny_carman_pressure_gradient`, `ergun_superficial_velocity` | Left out: arithmetic candidates, but need five input slices for bed properties. |
| `kta_pressure_gradient` | Left out: a fractional power and five physical inputs. |
| `ergun_minimum_fluidization_reynolds` | Left out: arithmetic and square root candidate, but adds voidage and sphericity slices. |
| `wen_yu_minimum_fluidization_reynolds`, `chitester_minimum_fluidization_reynolds`, `grace_minimum_fluidization_reynolds`, `richardson_minimum_fluidization_reynolds`, `saxena_vogel_minimum_fluidization_reynolds`, `babu_minimum_fluidization_reynolds`, `thonglimp_minimum_fluidization_reynolds` | Left out: valid arithmetic/root candidates; retain the three comparable sphere drag laws for this first part. |
| `wen_yu_voidage_inertial`, `wen_yu_voidage_viscous` | Left out: a fractional power or repeated bisection. |
| `fluidized_bed_pressure_drop`, `bed_height_at_voidage` | Left out: arithmetic candidates, but need several input slices for bed properties. |
| `drag_coefficient` | Left out: dispatches between laws with different arithmetic, including transcendental fits. |

