Review the existing Go row and its repository rules.
Reduce the four Go files to the enforced 400-line budget while preserving behavior and meaningful tests.
Run focused Go tests and the declared project gate; record outcomes here.
Consolidated fluidization validation into one table; reused fluidCall and preserved validation-order cases.
To meet the enforced cap, omitted standalone drag/fit limit and monotonicity property ports and bed-voidage properties; all fixture replays remain.
Focused race tests passed, including all 19 fixture replays and validation-order checks; running the full gate after final consolidation.
The gate exited 1 without terminal diagnostics; rerunning with direct output to identify the failing check.
Direct gate output confirms Rust, no_std, documentation and C checks passed; Go checks remain in progress.
Fixed the replay-count helper type error found by go vet; rerunning all Go race tests and the full gate.
All Go race tests passed; gate hit a read-only staticcheck cache. Retrying with lint caches under /tmp.
Finished: gate exited 0 with GATE GREEN using /tmp lint caches; all fixture replays remain, Go files total 388 lines.
