# Language coverage

Each language folder of this library should have each function of the C header. A function that
a language does not have yet is in `tools/language_gaps/LANGUAGE.txt`; other tasks write these functions.
Names with the same first word (before the first `_`) share a line, sorted with one space
between names; lines are sorted too. Single-name lines are also accepted.
A function that a language cannot have, or has with another name, is in the table below with the
reason. The gate runs `tools/check_language_functions.py` to keep this page and the list true.

| language | function | reason |
| --- | --- | --- |
| excel | basset_history_force | The WebAssembly scalar call interface accepts a fixed count of numbers; it cannot pass a velocity history buffer and its length. See docs/excel.md, Particle motion. |
| excel | particle_trajectory_step | A worksheet function cannot supply the native drag callback through the scalar WebAssembly interface, which returns one number rather than four state components. See docs/excel.md, Particle motion. |
| excel-xll | basset_history_force | The XLL numeric argument ABI accepts double scalars, with no worksheet range or history-buffer input. The C function needs an array and its length. |
| excel-xll | particle_trajectory_step | The XLL worksheet ABI accepts numeric arguments; it cannot accept the C drag callback and its context. The C function also needs state and fluid-velocity buffers. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
