Implement the minimum-fluidization row using the existing module contract and spec.
Write replay and property tests first and confirm they fail on the missing functions.
Use the prescribed stable roots, update only the spec status, and run the project gate.
Keep changes within the three row files and this required worker note; do not alter fixtures.
Read the plan, provenance, module contract, spec, shared checks, and gate; new Rust tests fail with unresolved imports for all four missing functions, as required. Next implement the stable formulas.
Implemented the prescribed stable Ergun root and shared rationalized fit, public documentation/examples, and spec status. Focused tests pass: 8 tests, both types, all fixture counts and properties; next run the full gate.
Complete: tools/gate.sh exited 0 with final line GATE GREEN, including clippy, fixture integrity, specs, default/no_std tests, doctests, documentation, and thumbv7em-none-eabihf build. All replay rows passed without fixture changes; only row files and required worker notes changed.
