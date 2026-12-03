I will add regression tests for the listed terminal, float, packed-bed, and transient mutants.
I will preserve production code and generated fixtures, and document equivalent mutants with code-based reasons.
I will run focused tests, mutation checks when available, and the project gate before finishing.
The CodeGraph index has no symbols; direct file reads supply the missing source. Cargo-mutants 27.1.0 is available and the baseline run has started (326 mutants).
Added the first focused tests: signed-zero tie bits, ordered f32 min/max, logarithm domain behavior, exact packed-bed upper limits, and solver evaluation counts. Focused compilation is running.
The first five regression tests pass in less than 0.01 seconds. Exact solver roots expose evaluation-count changes; the halving counter appears unreachable because floating-point underflow occurs before 2200 halvings.
Nine focused tests now pass, including transient series-boundary bits and solver midpoint/residual ties. The full mutation scan is slow; I will restart it with the completed tests and use targeted checks to establish the listed mutants independently.
Restarted the full requested mutation command with all nine tests present and debug information disabled to reduce rebuild cost. Clippy passes for the new tests; the full gate is now running independently.
The focused mutation scan covers float operations and packed-bed/transient boundaries. Terminal source locations have moved since the supplied report, so I am matching its operators at their current locations rather than trusting old line numbers.
Added the lower-residual root case and recorded final closure arguments at an exact midpoint. These distinguish residual operator changes and equality-branch changes even when returned root bits agree. Restarted mutation checks against the final ten tests.
The equivalent-mutant table and regression mapping are written. The first focused mutation subset has caught six mutants without misses; full-suite build work is still running.
