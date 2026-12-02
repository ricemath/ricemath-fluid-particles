Reduce the existing Go law and transient implementation to the enforced 400-line budget.
Read repository scope and current tests before editing; preserve all implemented functions and replay coverage.
Run focused Go tests and tools/gate.sh after the reduction; change only task files and this required note.
Inspected all four Go files, Rust behavior, replay helpers, and gate; 629 Go lines require consolidation.
Consolidated sphere dispatch/ranges and reused test registries; focused race tests are running. Optional transient property ports are omitted to meet 400 lines.
Focused race tests passed; all 802 fixture rows and all 62 API mappings remain. Starting the full gate.
Gate reached Go linting; staticcheck cache was read-only. Rerun uses a writable cache under /tmp; named transient validation tests are retained.
The rerun has passed Rust tests and documentation checks; final change count is 398 added lines before this progress note.
Go lint requested exhaustive sphere cases and a constant-block comment; fixed both without exceeding the budget and restarted the gate.
Finished: focused race tests pass; full gate exits 0 with GATE GREEN; 399 added lines including this required note, with seven optional transient property ports omitted.
