# Worker notes: FPART-PYTHON-PYO3-PYRMFLUIDPARTICLES-1

Plan: new package python/pyo3 (cdylib, pyo3 0.30.1 exact pin, cached offline), root Cargo.toml gets
only `exclude = ["python/pyo3"]`. Exception classes are built in module init from a Python source
string (pyo3 create_exception cannot give two bases such as FluidParticlesError + ValueError).
Rust maps core Error -> status (kind + 256*(position+1)) -> class, as capi/_errors.py do.
Tests: Rust manifest tests in python/pyo3/tests (project rule: no pytest-bdd), and a plain
python test in python/tests that compares the classes with _errors.py when the module is built.

- started; read _errors.py, src/error.rs, capi status encoding.
