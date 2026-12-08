Mutants not caught before this row: 1. Killed by this row: 0. Listed as equivalent: 1.

# Mutants of `src/terminal.rs`

## Equivalent mutants

| Location | Mutation | Why no test can see it |
| --- | --- | --- |
| `src/terminal.rs` line 103, column 18, `terminal_reynolds_number`, `halvings += 1` | `+=` to `*=` | `Float` is sealed to `f32` and `f64`, so halving `lo` reaches 0 and returns the underflow error (checked just before the limit) in fewer than `MAX_HALVINGS` = 2200 steps, which means the limit that reads `halvings` never fires with either operator. |

The same mutant has an entry in `3-fluidization-terminal.md`. The test
`lower_bracket_search_stops_at_underflow_before_the_halving_limit` in
`tests/mutants_3_fluidization_terminal.rs` checks the bound for `f32` and `f64` from the largest
start, so this row adds no test.
