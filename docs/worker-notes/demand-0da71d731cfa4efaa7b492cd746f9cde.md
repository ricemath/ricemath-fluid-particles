Implement the permanent public-function rustdoc section check and integrate it into the gate.
Keep the work packet unchanged; preserve the existing API, fixtures, and lint policy.
Start with a failing Rust regression test, then verify missing sections and Result errors.
Run the project gate including strict rustdoc link checking before handoff.
Rust regression tests added before implementation; strict rustdoc already exists in the gate. Found missing sections on DragLaw::re_max and four fluidization fits; these need documentation, not exemptions.
Implemented the stdlib checker and gate step; four Rust regression tests pass in 0.17 seconds. Corrected the earlier finding: DragLaw::re_max already had all sections; only four fluidization fits required documentation additions. Existing s <<cut 38 chars by kit>>

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 14 bytes)
First full gate ended GATE GREEN, including strict rustdoc and embedded no_std build. Added edge coverage for generic callback bounds, nested attributes, raw byte strings, and indented code; the raw-string regression failed before its fix.  <<cut 30 chars by kit>>

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 6 bytes)
