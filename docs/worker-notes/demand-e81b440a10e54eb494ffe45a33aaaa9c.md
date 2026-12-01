Implement the four sphere drag fits from the existing module contract.
Write replay and route P tests first and confirm they fail on the stub.
Limit code changes to drag_simple source, tests, and spec; keep fixtures intact.
Run the focused tests and the declared gate, and record the outcome here.
Confirmed the new tests fail with unresolved imports on the stub; implemented the specified methods and range checks, with focused verification next.
Focused tests pass (8 tests, including replay for both types); the gate has passed fixture integrity, specs, formatting, clippy, lint checks, and standard-mode tests. Awaiting no_std and documentation checks.
Completed: tools/gate.sh exited 0 with GATE GREEN, including no_std tests, doctests, warning-free documentation, and the microcontroller build. All requested code and tests are written; fixture and shared infrastructure files were unchanged.
