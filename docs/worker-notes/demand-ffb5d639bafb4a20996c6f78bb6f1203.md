I will read the plan and C ABI, then add the wasm crate with tests written first.
The implementation will dispatch to the C library and preserve its error details.
I will verify native bit equality, build the wasm module, check its imports, and run the project gate.
Only the task's named paths and this required worker note will change.
Tests were written first and failed because the wasm package did not exist; added the crate and generated dispatch from the C replay order, then started native verification.
First native build exposed lint failures; compact internal dispatch errors avoid large-error exceptions except on the task-required public call signature, recorded in the permitted baseline.
All 36 native f64/f32 parity checks and error tests pass in 0.14 seconds; clippy passes. The ABI document is written; compacting boilerplate for the line limit before the gate.
Release wasm build succeeded: Node reported imports [] and module size 138903 bytes. Gate passed formatting, clippy and lint checks and is running workspace tests.
Final: native tests pass (0.20 seconds); Node ABI smoke passes both precisions and all 12 laws with callbacks; imports [], module 138903 bytes; gate reached GATE GREEN; public inline C-detail lint exception documented in the baseline.
