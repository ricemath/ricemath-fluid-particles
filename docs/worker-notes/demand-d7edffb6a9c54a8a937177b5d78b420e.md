I will inspect the plan, existing Excel implementation, and gate before changing the authorized files.
I will preserve the existing API and use Node tests to verify dispatch and Excel error handling.
I will run focused checks and the project gate, recording limitations and timings here.
Existing Excel implementation is present. Focused Node run fails only because target/wasm has not been built; checking available tools and building next.
Built wasm successfully. Added positioned-status error coverage before changing production code; running the full gate and checking the existing strict TypeScript setup.
All seven wasm dispatch tests passed in 0.842 s; source tsc passes. Default JS prefix has no prettier or typescript-eslint and npm cache has none; no network or installation attempted. Full gate continues.
