# Worker notes: FPART-X34-NON-NEWTONIAN-FLUIDS-BUBBLES-MLXL

- Found: the 16 number-input functions are already in MATLAB, Excel (Office.js) and XLL, with replay tests.
- Missing: `basset_history_force` and `particle_trajectory_step`. They are not in the C ABI or wasm, which these three call, and `capi/` and `wasm/` are not in the task scope.
- Plan: correct the stale text in the x34 doc, file an owner question, run tools/gate.sh.
