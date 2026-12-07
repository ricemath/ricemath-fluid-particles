# Worker notes: FPART-PYTHON-PYO3-PYRMFLUIDPARTICLES-1

Plan: new package python/pyo3 (cdylib, pyo3 0.30.1 exact pin, cached offline), root Cargo.toml gets
only `exclude = ["python/pyo3"]`. Exception classes are built in module init from a Python source
string (pyo3 create_exception cannot give two bases such as FluidParticlesError + ValueError).
Rust maps core Error -> status (kind + 256*(position+1)) -> class, as capi/_errors.py do.
Tests: Rust manifest tests in python/pyo3/tests (project rule: no pytest-bdd), and a plain
python test in python/tests that compares the classes with _errors.py when the module is built.

- started; read _errors.py, src/error.rs, capi status encoding.
- 2026-12-07T19:51:35Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-d9f2878ecaa04860aaa65f44d7310acf.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/conftest.py, python/tests/test_pyo3_errors.py, python/tests/test_pyo3_package.py.
- 2026-12-07T19:52:36Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-d9f2878ecaa04860aaa65f44d7310acf.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/conftest.py, python/tests/test_pyo3_errors.py, python/tests/test_pyo3_package.py.
- 2026-12-07T19:53:36Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-d9f2878ecaa04860aaa65f44d7310acf.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/conftest.py, python/tests/test_pyo3_errors.py, python/tests/test_pyo3_package.py.
- 2026-12-07T19:54:37Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-d9f2878ecaa04860aaa65f44d7310acf.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/conftest.py, python/tests/test_pyo3_errors.py, python/tests/test_pyo3_package.py.
- 2026-12-07T19:55:37Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-d9f2878ecaa04860aaa65f44d7310acf.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/conftest.py, python/tests/test_pyo3_errors.py, python/tests/test_pyo3_package.py.
