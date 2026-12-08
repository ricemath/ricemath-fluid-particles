# demand-3f9c41c9a8ab4bf2a1cdec4f4ddd8d3e

Plan: an earlier run (ee0c8329) already wrote 0.1.1 in every package and the gate check
(tools/gate.sh "python version" step with a self-test). This run verifies: git grep for 0.1.0
(only history text remains), cargo metadata --locked on both lock files, then tools/gate.sh.
Fix only what the gate shows.

- Checked git grep: remaining 0.1.0 lines are CHANGELOG, PLAN.md and release-checklist history. Next: cargo metadata, gate.
