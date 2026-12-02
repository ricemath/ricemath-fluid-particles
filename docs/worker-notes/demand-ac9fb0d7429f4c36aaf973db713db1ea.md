Review the existing Go terminal and shape implementation and its tests.
Reduce the prior 607-line change to the required 400-line budget through shared helpers and table-driven tests.
Preserve public behavior, fixture replay coverage, and error checks; run focused tests and the project gate.
The current four Go files total 607 lines. Shared fixture replay can replace the custom readers; optional property-test ports will be reduced as the task permits.
Replaced separate extra-fixture readers with one reader and retained all ten fixture replays plus terminal input edge cases. The original focused race tests passed; now reducing the remaining 17 lines.
The compact replay initially failed to compile because choose accepts only Float; corrected string and count selection. Focused race tests are rerunning; production formulas remain unchanged.
