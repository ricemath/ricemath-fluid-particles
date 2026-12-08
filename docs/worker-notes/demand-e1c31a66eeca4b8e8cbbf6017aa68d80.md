# Worker notes: FPART-PYPI-VERSION-0-1-1-IN-THE-WHOLE-TREE

Plan: bump every current-version statement of this repository's packages from 0.1.0 to 0.1.1
(Cargo.toml files, own entries in Cargo.lock files, pyproject, CITATION.cff, language folders,
gate wheel name, install docs, version tests). Keep 0.1.0 history text. Add a gate check that
python/pyproject.toml version equals root Cargo.toml version, update docs/python-release.md.

- Start: grep the tree for 0.1.0.
- Bumped Cargo.toml (root, capi, wasm, python/pyo3), own Cargo.lock entries (root, python/pyo3),
  pyproject, CITATION.cff, go, perl, matlab DESCRIPTION, excel manifest/package + its test, wasm/js,
  docs/perl.md, docs/matlab.md, tools/python_wheel.sh wheel name.
- Added gate step "python version" with a built-in self-test (mismatch must fail, equal must pass).
  The gate's node regression tests are in .github/workflows/ (another row owns it), so the test stays in gate.sh.
- Direct `cargo metadata --locked` calls needed approval; the gate runs cargo with the edited locks instead.
- Last: bash tools/gate.sh ended with GATE GREEN. Remaining 0.1.0 lines are CHANGELOG/PLAN/checklist history.
- 2026-12-08T20:50:46Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, docs/matlab.md, docs/perl.md, docs/python-release.md, docs/worker-notes/demand-e1c31a66eeca4b8e8cbbf6017aa68d80.md, excel/manifest.xml, excel/package.json, excel/tests/addin.test.ts, go/fluidparticles.go.
- 2026-12-08T20:51:46Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, docs/matlab.md, docs/perl.md, docs/python-release.md, docs/worker-notes/demand-e1c31a66eeca4b8e8cbbf6017aa68d80.md, excel/manifest.xml, excel/package.json, excel/tests/addin.test.ts, go/fluidparticles.go.
- 2026-12-08T20:52:47Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, docs/matlab.md, docs/perl.md, docs/python-release.md, docs/worker-notes/demand-e1c31a66eeca4b8e8cbbf6017aa68d80.md, excel/manifest.xml, excel/package.json, excel/tests/addin.test.ts, go/fluidparticles.go.
- 2026-12-08T20:53:48Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, docs/matlab.md, docs/perl.md, docs/python-release.md, docs/worker-notes/demand-e1c31a66eeca4b8e8cbbf6017aa68d80.md, excel/manifest.xml, excel/package.json, excel/tests/addin.test.ts, go/fluidparticles.go.
- 2026-12-08T20:54:49Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, docs/matlab.md, docs/perl.md, docs/python-release.md, docs/worker-notes/demand-e1c31a66eeca4b8e8cbbf6017aa68d80.md, excel/manifest.xml, excel/package.json, excel/tests/addin.test.ts, go/fluidparticles.go.
- 2026-12-08T20:55:50Z launcher: no commit for 61 s; 455 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, docs/matlab.md, docs/perl.md, docs/python-release.md, docs/worker-notes/demand-e1c31a66eeca4b8e8cbbf6017aa68d80.md, excel/manifest.xml, excel/package.json, excel/tests/addin.test.ts, go/fluidparticles.go.
- 2026-12-08T20:56:51Z launcher: no commit for 60 s; 516 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, docs/matlab.md, docs/perl.md, docs/python-release.md, docs/worker-notes/demand-e1c31a66eeca4b8e8cbbf6017aa68d80.md, excel/manifest.xml, excel/package.json, excel/tests/addin.test.ts, go/fluidparticles.go.
- 2026-12-08T20:57:51Z launcher: no commit for 60 s; 576 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, docs/matlab.md, docs/perl.md, docs/python-release.md, docs/worker-notes/demand-e1c31a66eeca4b8e8cbbf6017aa68d80.md, excel/manifest.xml, excel/package.json, excel/tests/addin.test.ts, go/fluidparticles.go.
