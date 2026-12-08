Mutants not caught before this row: 10; killed by this row: 8; listed as equivalent: 2.

# Mutants of drag_shape, numbers, terminal and fluidization

The tests are in `tests/mutants_2_drag_shape_numbers.rs`. I applied each killed mutant below by
hand, one at a time. The new tests failed with it and passed with the real code.

## Killed

| Location | Mutation | Test that fails |
| --- | --- | --- |
| `src/drag_shape.rs` `hadamard_rybczynski_terminal_velocity`, `re = rho_fluid * speed * diameter / mu` | `*` to `+` | `hadamard_rigid_limit_exactly_at_the_limit_is_accepted` |
| same line | `/` to `*` | `hadamard_bubble_above_the_limit_is_refused` |
| same function, `re > STOKES_RE_MAX` | `>` to `==` | `hadamard_bubble_above_the_limit_is_refused` |
| same comparison | `>` to `>=` | `hadamard_rigid_limit_exactly_at_the_limit_is_accepted` |
| `src/numbers.rs` `ferguson_church_dimensionless_velocity`, `!viscous.is_finite() \|\| !inertial.is_finite()` | delete first `!` | `ferguson_church_viscous_term_overflows` |
| same condition | `\|\|` to `&&` | both `ferguson_church_*_overflows` tests |
| same condition | delete second `!` | `ferguson_church_inertial_term_overflows` |
| `src/terminal.rs` `stokes_terminal_velocity`, `re > STOKES_RE_MAX` | `>` to `>=` | `stokes_reynolds_exactly_at_the_limit_is_accepted` |

## Equivalent

| Location | Mutation | Why no test can tell it from the real code |
| --- | --- | --- |
| `src/terminal.rs` `terminal_reynolds_number`, `halvings += 1` | `+=` to `*=` | The bracket starts at most at `re_max <= T::MAX` (below 2^1024 for f64 and 2^128 for f32), so the halving loop sets `lo` to 0 and returns the underflow error after at most about 2100 halvings, before `halvings` can reach `MAX_HALVINGS = 2200`. |
| `src/fluidization.rs` `wen_yu_voidage_viscous`, `150 (1 - mid) < rhs mid^3` | `<` to `<=` | The two forms are different only when the two rounded sides are exactly equal at a midpoint; that midpoint is then a root of the rounded residual, either branch keeps it as an end of the bracket, and the 128 halvings close on it, so the returned midpoint rounds to the same value. |
