Previously uncaught: 21; killed by this row: 20; equivalent: 1.

## Equivalent mutant

| Location | Mutation | Reason |
|---|---|---|
| `src/terminal.rs:101`, `terminal_reynolds_number` (formerly line 97) | `halvings += 1` to `halvings *= 1` | For the sealed f32/f64 types, repeated division of a finite positive `lo` by two reaches zero in at most 2099 iterations, before `MAX_HALVINGS = 2200`, so the counter cannot affect a return or a drag evaluation. |

## Regression coverage

All new tests are in `tests/mutants_1_terminal_float.rs`; production source is unchanged.
The table uses current locations, with the original report locations in parentheses.

| Location | Mutations killed | Regression test |
|---|---|---|
| `float.rs:117` | `<` to `<=`, `<` to `==` | `float_order_and_equal_zero_bits` |
| `float.rs:121` | `>` to `>=`, `>` to `==` | `float_order_and_equal_zero_bits` |
| `float.rs:182` | `<` to `<=` | `float_order_and_equal_zero_bits` |
| `float.rs:186` | `>` to `>=` | `float_order_and_equal_zero_bits` |
| `float.rs:202` | `ln` to default zero | `natural_logarithm_has_nonzero_values_and_domain_behavior` |
| `packed_bed.rs:78` | `>` to `==`, `>` to `>=` | `packed_bed_upper_limits_are_inclusive` |
| `packed_bed.rs:96` | `>` to `>=` | `packed_bed_upper_limits_are_inclusive` |
| `terminal.rs:81` (77) | `/` to `*` | `terminal_starts_at_exact_stokes_bound` |
| `terminal.rs:82` (78) | `<` to `<=` | `terminal_starts_at_exact_stokes_bound` |
| `terminal.rs:84` (80) | `<` to `<=` | `terminal_fallback_accepts_exact_force_balance_at_limit` |
| `terminal.rs:115` (111) | `||` to `&&` | `terminal_starts_at_exact_stokes_bound` |
| `terminal.rs:118` (114) | `<` to `<=` | `terminal_exact_midpoint_keeps_upper_endpoint` |
| `terminal.rs:124` (120) | `-` to `+`, `-` to `/` | `terminal_smaller_lower_residual_selects_lower_neighbor` |
| `terminal.rs:126` (122) | `<` to `<=`, `<` to `==` | `terminal_equal_residuals_choose_upper_neighbor`, `terminal_smaller_lower_residual_selects_lower_neighbor` |
| `transient.rs:155` (102) | `<` to `<=` | `transient_half_relaxation_time_preserves_uniform_motion` |

Signed zeros distinguish equal operands by their result bits. Packed-bed inputs use exactly
representable Reynolds numbers at the upper limits and values above them. Solver tests use
exact rational roots, an algebraic root with tied endpoint residuals, and observable closure
call counts. Uniform transient motion has the exact displacement speed times time.

## Validation

The eleven regression tests pass in under one second in the focused integration test run.
Mutation validation uses cargo-mutants 27.1.0 with at most two compiler tasks, following the repository
CPU limit; the target selection and mutation order match the work packet.
