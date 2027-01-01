# Language coverage

Each language folder of this library should have each function of the C header. A function that
a language does not have yet is in `tools/language_gaps/LANGUAGE.txt`; other tasks write these functions.
Names with the same first word (before the first `_`) share a line, sorted with one space
between names; lines are sorted too. Single-name lines are also accepted.
A function that a language cannot have, or has with another name, is in the table below with the
reason. The gate runs `tools/check_language_functions.py` to keep this page and the list true.

| language | function | reason |
| --- | --- | --- |
| cobol | almedeij_drag_coefficient_u | the name is RM-ALMEDEIJ-DRAG-COEFFICIENT-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | babu_minimum_fluidization_reynolds_u | the name is RM-BABU-MINIMUM-FLUIDIZATION-REYNOLDS-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | bed_height_at_voidage_u | the name is RM-BED-HEIGHT-AT-VOIDAGE-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | bubble_drag_coefficient_tomiyama_clean_u | the name is RM-BUBBLE-DRAG-COEFFICIENT-TOMIYAMA-CLEAN-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | bubble_drag_coefficient_tomiyama_contaminated_u | the name is RM-BUBBLE-DRAG-COEFFICIENT-TOMIYAMA-CONTAMINATED-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | ceylan_drag_coefficient_u | the name is RM-CEYLAN-DRAG-COEFFICIENT-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | davies_taylor_bubble_velocity_u | the name is RM-DAVIES-TAYLOR-BUBBLE-VELOCITY-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | di_felice_wall_factor_u | the name is RM-DI-FELICE-WALL-FACTOR-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | dimensionless_diameter_u | the name is RM-DIMENSIONLESS-DIAMETER-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | dimensionless_velocity_u | the name is RM-DIMENSIONLESS-VELOCITY-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | distorted_drag_coefficient_ishii_zuber_u | the name is RM-DISTORTED-DRAG-COEFFICIENT-ISHII-ZUBER-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | engelund_hansen_drag_coefficient_u | the name is RM-ENGELUND-HANSEN-DRAG-COEFFICIENT-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | ferguson_church_dimensionless_velocity_u | the name is RM-FERGUSON-CHURCH-DIMENSIONLESS-VELOCITY-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | fluidized_bed_pressure_drop_u | the name is RM-FLUIDIZED-BED-PRESSURE-DROP-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | francis_wall_factor_u | the name is RM-FRANCIS-WALL-FACTOR-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | grace_terminal_velocity_u | the name is RM-GRACE-TERMINAL-VELOCITY-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | graf_drag_coefficient_u | the name is RM-GRAF-DRAG-COEFFICIENT-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | gravity_yield_number_u | the name is RM-GRAVITY-YIELD-NUMBER-U (the array uncertainty call in RMUNCERTAIN) |
| cobol | haberman_sayre_wall_factor_u | the name is RM-HABERMAN-SAYRE-WALL-FACTOR-U (the array uncertainty call in RMUNCERTAIN) |
| excel | basset_history_force | The WebAssembly scalar call interface accepts a fixed count of numbers; it cannot pass a velocity history buffer and its length. See docs/excel.md, Particle motion. |
| excel | particle_trajectory_step | A worksheet function cannot supply the native drag callback through the scalar WebAssembly interface, which returns one number rather than four state components. See docs/excel.md, Particle motion. |
| excel-xll | basset_history_force | The XLL numeric argument ABI accepts double scalars, with no worksheet range or history-buffer input. The C function needs an array and its length. |
| excel-xll | particle_trajectory_step | The XLL worksheet ABI accepts numeric arguments; it cannot accept the C drag callback and its context. The C function also needs state and fluid-velocity buffers. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
