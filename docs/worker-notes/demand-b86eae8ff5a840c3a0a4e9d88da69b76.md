# Worker notes demand-b86eae8ff5a840c3a0a4e9d88da69b76
- Plan: replace macos-13 -> macos-15-intel and macos-14 -> macos-15 in wheels.yml and python/tests/test_pyo3_wheel.py.
- Add a gate.sh step that fails when a workflow file names macos-13 or macos-14, plus a node test in .github/workflows/gate-prerequisites.mjs.
- Then run tools/gate.sh; last line must be GATE GREEN.
- 2026-12-08T20:22:07Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/worker-notes/demand-b86eae8ff5a840c3a0a4e9d88da69b76.md, python/tests/test_pyo3_wheel.py, tools/gate.sh.
- 2026-12-08T20:23:07Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/worker-notes/demand-b86eae8ff5a840c3a0a4e9d88da69b76.md, python/tests/test_pyo3_wheel.py, tools/gate.sh.
- 2026-12-08T20:24:08Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/worker-notes/demand-b86eae8ff5a840c3a0a4e9d88da69b76.md, python/tests/test_pyo3_wheel.py, tools/gate.sh.
- 2026-12-08T20:25:09Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/worker-notes/demand-b86eae8ff5a840c3a0a4e9d88da69b76.md, python/tests/test_pyo3_wheel.py, tools/gate.sh.
- 2026-12-08T20:26:09Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/wheels.yml, docs/worker-notes/demand-b86eae8ff5a840c3a0a4e9d88da69b76.md, python/tests/test_pyo3_wheel.py, tools/gate.sh.
