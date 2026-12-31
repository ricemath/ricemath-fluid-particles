# Number-form generation limitations

The fifteen assigned modules list 80 plain numerical functions. Their generic plain functions accept both `f32` and `f64`; 77 generated ratio forms accept exact ratios and integers of 32 or 64 bits. The lists record existing measured forms and explain each missing form. Seven formulas use exact arithmetic and return `Fraction`; the other enabled ratio forms round each input once to `f64` and return the plain result.

The signature parser now recognizes callback bounds and counts opening brackets without counting spaces. These are the two parser corrections authorized for this task. Generated code remains unchanged by hand.

Three ratio/integer forms are disabled because their generated code does not compile:

- `terminal::terminal_reynolds_number`: the generated signature refers to the callback type `F` without declaring it.
- `terminal::terminal_velocity`: the generated signature refers to the callback type `F` without declaring it.
- `particle_motion::particle_trajectory_step`: the generated file imports `Fn` from the parent module, where it is not defined.

Their native generic forms remain available. Their missing measured forms are marked `uncertain: to do`, as are the missing measured forms of `law::drag_coefficient`, `law::settling_velocity` and `particle_motion::basset_history_force`.

Generated declarations inherit their plain function's citations, documentation and validation pins. Repository readers exclude generated files or their declared names; handwritten functions retain the existing checks, including handwritten names ending in `_f32` or `_ratio`.
