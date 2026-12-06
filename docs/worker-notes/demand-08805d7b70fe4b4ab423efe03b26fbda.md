I will check each release definition against the repository and record concrete evidence.
I will generate independent fresh oracle points and add Rust replay and edge checks.
Implementation, existing fixtures and oracle modules stay unchanged.
I will run focused tests and the configured gate, then record findings and bounded follow-ups.
Read the plan, provenance, all acceptance statements and shared replay bounds; default Python lacks oracle packages, so I am locating a local oracle environment before generating independent points.
The base gate passed fixture/spec/doc checks and is running binding checks. Fresh generation will reuse oracle definitions, with explicit target rounding and duplicate exclusion against both reference directories.
Added the Rust dispatcher for every spec function and started the required failing replay test before its generated input exists. Found cached mpmath/fluids; offline installer hit a shared read-only cache lock, so I will use local package paths in the task venv.
Local cached oracle packages are usable without a download. Wrote a six-point-per-function generator and all-spec Rust replay; next I am checking generated bounds, edge failures, and binding inventories.
The first focused test failed because generated data was absent, as intended. Cached numpy requires Python 3.13; recreated the task-local venv with that interpreter and compacted the Rust dispatcher to stay within the row line budget.
Coverage tooling is installed; a library-only baseline measured 29.40% lines (not correctness evidence). Resolved mixed cached Python ABIs by selecting Python 3.14 packages; improving generator lint structure before replaying fresh data.
Added closure propagation for all four core errors and a coherent-unit/solids-inventory property. Found a concrete extreme-viscosity overflow candidate and added its ignored reproducer; focused replay is now running.
The fresh generator exposed compact spec signatures; I am correcting parameter extraction rather than changing specs. Existing C/wasm/Python/Go checks pass; identified a finite extreme Hadamard-Rybczynski factor that overflows internally.
All generator lint checks pass. Corrected generic closure parsing in terminal specs; oracle generation now reaches each function. The baseline gate has also passed Go cross builds and is checking the remaining language surfaces.
Generated 744 fresh O rows: six per function for each of 62 functions in both precisions; 694 retain independent X values. Generator and Rust clippy pass. Focused tests are waiting on the shared build lock while the gate finishes binding checks.
- 2026-12-06T23:25:25Z launcher: no commit for 60 s; 730 s elapsed. Files changed so far: docs/worker-notes/demand-08805d7b70fe4b4ab423efe03b26fbda.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
Focused tests pass (5 enabled, 1 ignored); the ignored F1 reproducer fails as required. Wrote all-statement report and three grouped follow-ups. The prescribed gate failed MATLAB because TMPDIR is inside the checkout; rerunning with an isolated external task temporary directory and the local cache.
