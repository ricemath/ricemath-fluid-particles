Mutants not caught before this row: 2. Killed by this row: 1. Listed as equivalent: 1.

# Mutants of `src/fluidization.rs` and `src/terminal.rs`

Killed: `src/fluidization.rs`, `wen_yu_voidage_viscous`, bisection test `<` to `<=`. The tests
`viscous_voidage_tie_points_belong_to_the_low_end_f32` and `_f64` in
`tests/mutants_3_fluidization_terminal.rs` sweep sphericity `k / 1000` and find voidages where the
balance is exactly 0 in the working precision; the mutant returns the value one step below.

## Equivalent mutants

| Location | Mutation | Why no test can see it |
| --- | --- | --- |
| `src/terminal.rs`, `terminal_reynolds_number`, `halvings += 1` in the lower-bracket loop | `+=` to `*=` (the count stays 0, so the `halvings >= MAX_HALVINGS` exit never fires) | `Float` is sealed to `f32` and `f64`, and `lo` starts at most `f64::MAX / 2` < 2^1023 and halves each step, so it is 0 (the underflow exit just above) after at most 2098 halvings, before the count can reach `MAX_HALVINGS` = 2200. |

The test `lower_bracket_search_stops_at_underflow_before_the_halving_limit` shows this bound: with
a drag law that is never below the target and the largest start, the search ends at the underflow
error after fewer than 2200 drag calls.
