This task adds user-facing rustdoc to the three public transient functions.
I will preserve summaries, signatures, behavior, tests, and fixtures.
I will check inputs and errors against the existing specs and code.
I will run doctests, cargo doc, and the project gate before finishing.
The CodeGraph index identifies this checkout but contains no symbols; I am reading the relevant source directly.
Added Usage, explicit Errors, root-path Examples, and See also sections; only rustdoc changed in the module. Next I will run doctests and the gate.
Initial compilation caught an editing mistake that removed velocity code. Restored bodies from the original base (HEAD advances with launcher snapshots); verified every non-rustdoc line matches the base.
All three transient doctests pass. The full project gate is running, including existing tests, no_std tests, fixture checks, and rustdoc warnings as errors.
Completed: all three functions have the requested sections and passing root-path doctests. The full gate ended GATE GREEN, including std/no_std tests, warning-free cargo doc, unchanged fixtures/report, and the microcontroller build. Final diff contains only transient rustdoc and this required work record.
