I will inspect the plan, existing Excel implementation, and gate before changing the authorized files.
I will preserve the existing API and use Node tests to verify dispatch and Excel error handling.
I will run focused checks and the project gate, recording limitations and timings here.
Existing Excel implementation is present. Focused Node run fails only because target/wasm has not been built; checking available tools and building next.
Built wasm successfully. Added positioned-status error coverage before changing production code; running the full gate and checking the existing strict TypeScript setup.
All seven wasm dispatch tests passed in 0.842 s; source tsc passes. Default JS prefix has no prettier or typescript-eslint and npm cache has none; no network or installation attempted. Full gate continues.
Added Node regression checks for missing-tool skips, package immutability, and malformed lint suppression diagnostics; these execute gate source without copying the repository or writing fixtures.
Full gate failed in unchanged lint-standard check: inherited tracked tmpw2zkjvax/copy recursively contains Rust files with exceptions absent from baseline. Owner forbids deleting outside task paths or changing lint baseline; preserving those files. Running the Excel gate block directly to finish authorized verification.
Excel gate block passed in 11.999 seconds with all nine Node tests passing; tsc source checking passed. ESLint, Prettier, and Node test type declarations are unavailable and were explicitly skipped. Recorded NEEDS_OWNER.json for the prohibited inherited-tree cleanup; no protected files changed.
Stopping with implementation complete and full-gate verification blocked by inherited recursive copies; owner cleanup authorization is required. No API changes were needed for the four named wrapper functions.
