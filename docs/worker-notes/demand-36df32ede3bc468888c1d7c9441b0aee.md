Implement the transient Stokes functions and their replay and property tests.
Read the repository plan, module contract, spec, and shared validation helpers first.
Write the tests first and confirm that the missing functions cause failure.
Keep the change within the three task files plus these required worker notes; run the project gate.
Confirmed the new tests fail with unresolved imports for all three missing functions; implemented the documented operation order and distance series, and changed only the spec status.
Focused tests passed (11 tests, 0.09 s); both fixture replays meet the required counts. Formatting, Clippy, lint checks, fixture integrity, specs, and default-feature gate tests passed; completing no_std and documentation checks.
Completed: tools/gate.sh exited 0 with GATE GREEN, including all default/no_std tests, doctests, documentation, and microcontroller build. Only the three task files and these required notes were edited; fixtures and shared infrastructure were unchanged.
