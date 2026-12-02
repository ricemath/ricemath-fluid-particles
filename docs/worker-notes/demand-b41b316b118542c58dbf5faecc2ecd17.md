Fix the reported Python example-test type-check finding.
Keep changes within the assigned test and this required work record.
Run focused Python validation and the declared project gate.
Changed the API-table test to read runtime exports through vars(fp), preserving coverage without requiring a stub edit. Pyright reports zero errors; ruff passes.
Validation complete: pyright zero errors, ruff checks and formatting pass, all 193 Python tests pass, and tools/gate.sh exits zero with GATE GREEN. Only the assigned test and this work record changed.
