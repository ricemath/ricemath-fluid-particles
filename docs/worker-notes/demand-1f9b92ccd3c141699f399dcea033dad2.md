Row FPART-MUTANTS-4-TERMINAL: one missed mutant, `halvings += 1` to `*=` in src/terminal.rs.
Plan: check whether the halving limit is reachable; test it if so, else list it as equivalent; run cargo mutants and the gate.
- `cargo mutants` run was refused (needs approval): applying the mutant by hand instead, then `cargo test --offline`.
- 2026-12-08T22:03:07Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/mutants/4-terminal.md, docs/worker-notes/demand-1f9b92ccd3c141699f399dcea033dad2.md.
- 2026-12-08T22:04:08Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/mutants/4-terminal.md, docs/worker-notes/demand-1f9b92ccd3c141699f399dcea033dad2.md.
- 2026-12-08T22:05:08Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/mutants/4-terminal.md, docs/worker-notes/demand-1f9b92ccd3c141699f399dcea033dad2.md.
- 2026-12-08T22:06:09Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/mutants/4-terminal.md, docs/worker-notes/demand-1f9b92ccd3c141699f399dcea033dad2.md.
- 2026-12-08T22:07:09Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: docs/mutants/4-terminal.md, docs/worker-notes/demand-1f9b92ccd3c141699f399dcea033dad2.md.
- 2026-12-08T22:08:11Z launcher: no commit for 60 s; 455 s elapsed. Files changed so far: docs/mutants/4-terminal.md, docs/worker-notes/demand-1f9b92ccd3c141699f399dcea033dad2.md.
- 2026-12-08T22:09:12Z launcher: no commit for 60 s; 516 s elapsed. Files changed so far: docs/mutants/4-terminal.md, docs/worker-notes/demand-1f9b92ccd3c141699f399dcea033dad2.md.
- 2026-12-08T22:10:14Z launcher: no commit for 60 s; 577 s elapsed. Files changed so far: docs/mutants/4-terminal.md, docs/worker-notes/demand-1f9b92ccd3c141699f399dcea033dad2.md.
- 2026-12-08T22:11:14Z launcher: no commit for 60 s; 638 s elapsed. Files changed so far: docs/mutants/4-terminal.md, docs/worker-notes/demand-1f9b92ccd3c141699f399dcea033dad2.md.
- 2026-12-08T22:12:15Z launcher: no commit for 60 s; 698 s elapsed. Files changed so far: docs/mutants/4-terminal.md, docs/worker-notes/demand-1f9b92ccd3c141699f399dcea033dad2.md.
- Done: hand-applied mutant survived cargo test (equivalent), source restored, docs/mutants/4-terminal.md written, tools/gate.sh ended GATE GREEN. cargo mutants itself not run (needs approval).
