I will read the plan and C ABI, then add the wasm crate with tests written first.
The implementation will dispatch to the C library and preserve its error details.
I will verify native bit equality, build the wasm module, check its imports, and run the project gate.
Only the task's named paths and this required worker note will change.
Tests were written first and failed because the wasm package did not exist; added the crate and generated dispatch from the C replay order, then started native verification.
First native build exposed lint failures; compact internal dispatch errors avoid large-error exceptions except on the task-required public call signature, recorded in the permitted baseline.
