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
