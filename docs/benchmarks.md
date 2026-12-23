# Batch measurements

Measured on 2026-12-15. Processor family: Intel Xeon E5 v4 (Broadwell), x86-64.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
The SIMD build selected `avx2`. These are host measurements. NEON was not timed.

Each row gives nanoseconds per element. Lower is faster.
The scalar loop and scalar batch columns come from the build without `simd`.
The SIMD batch column comes from the build with `simd`.
Both builds use the default `std` feature and the release profile.
The crate and its dependency versions are fixed by `Cargo.lock`.
No target CPU override was used.

| Function | Type | Elements | Scalar loop ns/element | Scalar batch ns/element | SIMD batch ns/element |
| --- | --- | ---: | ---: | ---: | ---: |
| `stokes_drag_coefficient_batch` | f32 | 64 | 10.603 | 9.545 | 8.307 |
| `stokes_drag_coefficient_batch` | f32 | 1000 | 10.542 | 12.132 | 7.611 |
| `stokes_drag_coefficient_batch` | f32 | 100000 | 11.071 | 12.832 | 7.085 |
| `oseen_drag_coefficient_batch` | f32 | 64 | 10.182 | 9.219 | 5.548 |
| `oseen_drag_coefficient_batch` | f32 | 1000 | 10.216 | 11.859 | 7.494 |
| `oseen_drag_coefficient_batch` | f32 | 100000 | 10.723 | 12.669 | 8.026 |
| `rouse_drag_coefficient_batch` | f32 | 64 | 11.140 | 10.305 | 7.364 |
| `rouse_drag_coefficient_batch` | f32 | 1000 | 11.182 | 11.698 | 7.232 |
| `rouse_drag_coefficient_batch` | f32 | 100000 | 11.416 | 12.417 | 7.026 |
| `stokes_drag_coefficient_batch` | f64 | 64 | 10.082 | 6.101 | 8.926 |
| `stokes_drag_coefficient_batch` | f64 | 1000 | 10.179 | 5.783 | 5.418 |
| `stokes_drag_coefficient_batch` | f64 | 100000 | 10.252 | 5.405 | 6.430 |
| `oseen_drag_coefficient_batch` | f64 | 64 | 9.841 | 6.125 | 6.582 |
| `oseen_drag_coefficient_batch` | f64 | 1000 | 9.957 | 5.879 | 6.354 |
| `oseen_drag_coefficient_batch` | f64 | 100000 | 10.289 | 5.678 | 9.415 |
| `rouse_drag_coefficient_batch` | f64 | 64 | 11.971 | 8.046 | 9.914 |
| `rouse_drag_coefficient_batch` | f64 | 1000 | 11.494 | 8.252 | 11.969 |
| `rouse_drag_coefficient_batch` | f64 | 100000 | 11.896 | 10.152 | 12.110 |

SIMD gave a smaller gain than the lane count might suggest.
The f32 batch gains range from about 1.15 to 1.81 times the scalar batch.
Most f64 batches are slower with SIMD. For example, Oseen at 100,000 elements
is about 1.66 times slower. Stokes at 1,000 f64 elements is about 1.07 times faster.
These results do not support a general speed claim. Frequency, load and compiler
choices affect timings. Compare the reported kernel names before comparing runs.

## Repeat

Run these commands from the repository root. They need no new dependency.
The test harness runs the benchmark program in `benches/batch.rs`.
The timing test is ignored in normal test runs.

```sh
env -u RICEMATH_FORCE_SCALAR nice -n 10 cargo test --offline --locked -j 2 --release --bench batch -- --ignored --nocapture
env -u RICEMATH_FORCE_SCALAR nice -n 10 cargo test --offline --locked -j 2 --release --bench batch --features simd -- --ignored --nocapture
```

Each output row contains the law, type, element count, active kernel, scalar loop
time and batch time. Use the first run for the two scalar columns.
Use the second run for the SIMD column only if it reports `avx2` or `neon`.
A `scalar` result means that the SIMD kernel was not selected.
The scalar loop is also timed in the second run as a comparison for run variation.

Inputs repeat Reynolds numbers from 0.01 to 1.00 in steps of 0.01.
All inputs are valid for each law. Invalid lanes are not timed.
The program allocates inputs and result buffers before timing.
Both paths write one `Result` per element. Both use function pointers.
Black boxes keep inputs and outputs visible to the compiler.
The batch time includes dispatch, shape checks and lane checks.
Each path runs once to warm up. The reported time is the median of seven samples.
Each sample processes about two million elements. No file access is timed.
The program checks every output against scalar result bits before timing.
The kernels keep scalar operation order. They use no fused multiply-add.

## Check the document

Given this report, when `benchmark_document_has_all_measurements_and_commands`
runs in `benches/batch.rs`, then it checks all 18 rows, their positive finite
measurements, the table format and the repeat commands.
Given the README, when `readme_explains_simd_and_unchanged_bits` runs in that file,
then it checks the feature example and the scalar bit guarantee.

```sh
nice -n 10 cargo test --offline --locked -j 2 --bench batch
```

The repository gate runs these checks without the timing program.

## Plain scalar calls (before uncertain numbers)

These numbers are the cost of one plain call at the current head. A later change that adds
uncertainty must keep them. Measured on 2026-12-23. Processor family: Intel Xeon E5 v4
(Broadwell), x86-64. Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).

Method: `benches/plain_calls.rs`, release build, no dependency. Each sample runs two million
calls with the argument changed by a small step, behind `black_box`. One sample warms up; the
reported time is the median of seven samples.

```sh
cargo test --offline --locked --release --bench plain_calls -- --ignored --nocapture
```

| Function | Type | ns per call |
| --- | --- | --- |
| `schiller_naumann_drag_coefficient` | f64 | 88.72 |
| `particle_reynolds_number` | f64 | 3.77 |
| `stokes_terminal_velocity` | f64 | 13.13 |

Given this report, when `plain_call_benchmark_is_documented` runs in `benches/plain_calls.rs`,
then it checks the three rows and the command.
