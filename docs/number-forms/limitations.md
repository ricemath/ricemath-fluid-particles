# Number-form generation limitations

The task requires leaving `tools/gen_number_forms.py` unchanged and disabling forms that do not compile.

The signature parser in `closing()` counts spaces as opening brackets. It consequently consumes code and documentation as parameters. Initial generated code failed `cargo check` at `src/generated/drag_shape.rs:14` with an unexpected closing delimiter.

All 78 listed ratio/integer forms are disabled with a reason, following that fallback. Native generic f32 and existing measured forms remain available. Exact eligible formulas and complete plain-function examples are retained for a corrected generator. No generated ratio comparison tests can run while these forms are disabled.

The public-function regular expression also omits `terminal_reynolds_number` and `terminal_velocity`: their generic `Fn(...)` bounds contain parentheses. Their list entries and forms require a generator correction authorized separately. This task does not change that tool.

## Functions with disabled ratio/integer forms

- `drag_basic`: `stokes_drag_coefficient`, `oseen_drag_coefficient`, `schiller_naumann_drag_coefficient`.

- `drag_curve`: `clift_gauvin_drag_coefficient`, `haider_levenspiel_drag_coefficient`, `morrison_drag_coefficient`, `almedeij_drag_coefficient`, `ceylan_drag_coefficient`.

- `drag_shape`: `hadamard_rybczynski_factor`, `hadamard_rybczynski_drag_coefficient`, `hadamard_rybczynski_terminal_velocity`, `haider_levenspiel_shape_drag_coefficient`, `ganser_drag_coefficient`, `holzer_sommerfeld_drag_coefficient`, `tran_cong_drag_coefficient`.

- `drag_simple`: `cheng_drag_coefficient`, `khan_richardson_drag_coefficient`, `swamee_ojha_drag_coefficient`, `rouse_drag_coefficient`, `engelund_hansen_drag_coefficient`, `graf_drag_coefficient`, `mikhailov_freire_drag_coefficient`.

- `fluid_particle`: `eotvos_number`, `morton_number`, `mendelson_bubble_velocity`, `davies_taylor_bubble_velocity`, `bubble_drag_coefficient_tomiyama_clean`, `bubble_drag_coefficient_tomiyama_contaminated`, `distorted_drag_coefficient_ishii_zuber`, `grace_terminal_velocity`.

- `fluidization`: `wen_yu_voidage_inertial`, `wen_yu_voidage_viscous`, `fluidized_bed_pressure_drop`, `bed_height_at_voidage`, `ergun_minimum_fluidization_reynolds`, `wen_yu_minimum_fluidization_reynolds`, `chitester_minimum_fluidization_reynolds`, `grace_minimum_fluidization_reynolds`, `richardson_minimum_fluidization_reynolds`, `saxena_vogel_minimum_fluidization_reynolds`, `babu_minimum_fluidization_reynolds`, `thonglimp_minimum_fluidization_reynolds`.

- `hindered`: `richardson_zaki_exponent`, `garside_al_dibouni_exponent`, `rowe_exponent`, `hindered_settling_velocity`, `expanded_bed_voidage`, `francis_wall_factor`, `haberman_sayre_wall_factor`, `munroe_wall_factor`, `di_felice_wall_factor`.

- `law`: `drag_coefficient`, `settling_velocity`.

- `non_newtonian`: `power_law_particle_reynolds_number`, `power_law_drag_coefficient_amu`, `power_law_drag_coefficient_kmy`, `power_law_terminal_velocity_amu`, `power_law_terminal_velocity_kmy`, `gravity_yield_number`.

- `numbers`: `particle_reynolds_number`, `packed_bed_reynolds_number`, `archimedes_number`, `dimensionless_diameter`, `dimensionless_velocity`, `stokes_number`, `ferguson_church_dimensionless_velocity`.

- `packed_bed`: `ergun_pressure_gradient`, `kta_pressure_gradient`, `kozeny_carman_pressure_gradient`, `ergun_superficial_velocity`.

- `particle_motion`: `basset_history_force`, `particle_trajectory_step`.

- `random_bed`: `random_bed_voidage_jeschar`, `random_bed_voidage_dixon`.

- `terminal`: `stokes_terminal_velocity`.

- `transient`: `stokes_relaxation_time`, `stokes_transient_velocity`, `stokes_transient_distance`.
