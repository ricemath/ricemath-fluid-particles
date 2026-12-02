Review the existing Go terminal and shape implementation and its tests.
Reduce the prior 607-line change to the required 400-line budget through shared helpers and table-driven tests.
Preserve public behavior, fixture replay coverage, and error checks; run focused tests and the project gate.
The current four Go files total 607 lines. Shared fixture replay can replace the custom readers; optional property-test ports will be reduced as the task permits.
Replaced separate extra-fixture readers with one reader and retained all ten fixture replays plus terminal input edge cases. The original focused race tests passed; now reducing the remaining 17 lines.
The compact replay initially failed to compile because choose accepts only Float; corrected string and count selection. Focused race tests are rerunning; production formulas remain unchanged.
Restored independent fluid-sphere force evaluation for X rows beyond the API range. The first gate reached Go lint, then failed on read-only staticcheck cache; rerunning with temporary lint caches.
Focused race tests pass. Split extra-row replay to satisfy the statement limit and restored cleaned fixture paths for gosec; retained 391 Go lines and rerunning the final gate.
Completed: 391 Go lines (400 including these notes), all ten dual-precision fixture replays retained, focused and full Go race tests passed, lint passed, and tools/gate.sh ended GATE GREEN. Optional standalone Rust property ports were omitted to meet the budget.
