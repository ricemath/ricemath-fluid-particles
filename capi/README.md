# C library

See `docs/c-api.md` for the full page.

## Number types

Each function takes `double`. Most functions also have `_f32` (`float`), `_ratio` (the struct
`rm_ratio { int64_t num; int64_t den; }`) and `_i64` (`int64_t`, with no silent change to `double`).
A denominator of 0, an integer that `double` cannot hold (for example 2^53 + 1) and a result that
does not fit are errors. `docs/number-forms.tsv` lists the forms. The functions with a law code,
a callback or a list (`drag_coefficient`, `settling_velocity`, `terminal_reynolds_number`,
`terminal_velocity`, `basset_history_force`, `particle_trajectory_step`) have no `_ratio` or `_i64` form.

Example: `rm_fluidparticles_stokes_drag_coefficient_ratio((rm_ratio){1, 2}, &out, NULL)` gives
`48/1`; `rm_fluidparticles_stokes_drag_coefficient_i64(1, &out, NULL)` gives `24/1`.
