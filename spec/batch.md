# Batch API specification

status: implemented

Row: FPART-SIMD-1-BATCH-API-SCALAR-KERNELS.
Module: `batch`. Types: `f32`, `f64`.

These slice adapters have no new numerical formula or coefficients. Their scalar
functions define each lane, including input validation order, range, precision,
operation order, and the complete error. The scalar YAML specifications remain
the source of the independent generated reference data.

| Public function | Scalar specification | Signature |
|---|---|---|
| `stokes_drag_coefficient_batch` | `drag_basic.yaml`, `stokes_drag_coefficient` | `pub fn stokes_drag_coefficient_batch<T: Float>(re: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>` |
| `oseen_drag_coefficient_batch` | `drag_basic.yaml`, `oseen_drag_coefficient` | `pub fn oseen_drag_coefficient_batch<T: Float>(re: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>` |
| `rouse_drag_coefficient_batch` | `drag_simple.yaml`, `rouse_drag_coefficient` | `pub fn rouse_drag_coefficient_batch<T: Float>(re: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>` |
| `batch_kernel` | No numerical formula | `pub const fn batch_kernel() -> &'static str` |

For equal slice lengths, each batch returns `Ok(())`. It writes every output
lane, including scalar errors. Empty slices succeed. An invalid lane does not
stop another lane. Successful results have exactly the bits of the scalar call.
There is no fused multiply-add or change in arithmetic order.

For unequal slice lengths, each batch returns
`BatchError::LengthMismatch { input_len: re.len(), output_len: out.len() }`.
It writes nothing. `BatchError` implements `Display` and `core::error::Error`.
`batch_kernel()` returns `"scalar"`. No SIMD implementation or feature is added
in this part. The kernel uses borrowed chunks of at most 64 lanes. It needs no
heap allocation, dependency, or unsafe code and works without `std`.

Validation: `tests/batch.rs`, both `given_f64_lanes_when_batched_then_scalar_bits_and_errors`
and `given_f32_lanes_when_batched_then_scalar_bits_and_errors`:

- O: replay every selected scalar row from `values.tsv` and `values_f32.tsv`
  through the batch adapter with `tests/common::replay`; compare with the
  independent mpmath oracle, using the existing row bounds.
- X: the same replay checks the independent float64 reference column.
- P: the same replay checks monotonicity. Compare scalar and batch result bits
  and complete errors at lengths 0, 1, 63, 64, 65 and 200, rotating every fixture
  row through every offset. Isolate NaN, infinity, negative, signed zero and
  above-range inputs at chunk boundaries and the final lane. For shorter and
  longer output slices, check the typed lengths and unchanged output.

`given_scalar_implementation_when_queried_then_scalar_is_reported` checks the
kernel name and the length error's standard error interface and display text.
Citations: the scalar specifications apply; no additional source text was read
(`read: none`, `locator: missing`).
