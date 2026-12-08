# demand-3f9c41c9a8ab4bf2a1cdec4f4ddd8d3e

Plan: an earlier run (ee0c8329) already wrote 0.1.1 in every package and the gate check
(tools/gate.sh "python version" step with a self-test). This run verifies: git grep for 0.1.0
(only history text remains), cargo metadata --locked on both lock files, then tools/gate.sh.
Fix only what the gate shows.

- Checked git grep: remaining 0.1.0 lines are CHANGELOG, PLAN.md and release-checklist history. Next: cargo metadata, gate.
- 2026-12-08T21:08:29Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .github/workflows/gate-setup.sh, docs/worker-notes/demand-3f9c41c9a8ab4bf2a1cdec4f4ddd8d3e.md.
- 2026-12-08T21:09:30Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .github/workflows/gate-setup.sh, docs/worker-notes/demand-3f9c41c9a8ab4bf2a1cdec4f4ddd8d3e.md.
- 2026-12-08T21:10:30Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: .github/workflows/gate-setup.sh, docs/worker-notes/demand-3f9c41c9a8ab4bf2a1cdec4f4ddd8d3e.md.
- 2026-12-08T21:11:31Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: .github/workflows/gate-setup.sh, docs/worker-notes/demand-3f9c41c9a8ab4bf2a1cdec4f4ddd8d3e.md.
- 2026-12-08T21:12:32Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: .github/workflows/gate-setup.sh, docs/worker-notes/demand-3f9c41c9a8ab4bf2a1cdec4f4ddd8d3e.md.
- 2026-12-08T21:13:33Z launcher: no commit for 60 s; 394 s elapsed. Files changed so far: .github/workflows/gate-setup.sh, docs/worker-notes/demand-3f9c41c9a8ab4bf2a1cdec4f4ddd8d3e.md.
- 2026-12-08T21:14:34Z launcher: no commit for 60 s; 455 s elapsed. Files changed so far: .github/workflows/gate-setup.sh, docs/worker-notes/demand-3f9c41c9a8ab4bf2a1cdec4f4ddd8d3e.md.
- 2026-12-08T21:15:35Z launcher: no commit for 60 s; 516 s elapsed. Files changed so far: .github/workflows/gate-setup.sh, docs/worker-notes/demand-3f9c41c9a8ab4bf2a1cdec4f4ddd8d3e.md.
- The direct cargo metadata call was refused (permission). Did not retry. tools/gate.sh ran: last line GATE GREEN.
- .github/workflows/gate-setup.sh has no content diff (the gate run touched it). Another row owns workflows, so it is not committed.
- Last: no source change needed. The earlier commit ee0c8329 meets all criteria. Stop.
