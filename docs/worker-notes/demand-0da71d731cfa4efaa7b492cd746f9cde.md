Implement the permanent public-function rustdoc section check and integrate it into the gate.
Keep the work packet unchanged; preserve the existing API, fixtures, and lint policy.
Start with a failing Rust regression test, then verify missing sections and Result errors.
Run the project gate including strict rustdoc link checking before handoff.
Rust regression tests added before implementation; strict rustdoc already exists in the gate. Found missing sections on DragLaw::re_max and four fluidization fits; these need documentation, not exemptions.
