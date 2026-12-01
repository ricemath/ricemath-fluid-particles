Implement the permanent public-function rustdoc section check and integrate it into the gate.
Keep the work packet unchanged; preserve the existing API, fixtures, and lint policy.
Start with a failing Rust regression test, then verify missing sections and Result errors.
Run the project gate including strict rustdoc link checking before handoff.
