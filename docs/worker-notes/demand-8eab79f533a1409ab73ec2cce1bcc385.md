Plan: gate-setup.sh fetches every Cargo.lock (python/pyo3 was missing) and installs maturin (used by tools/python_wheel.sh, was missing).
Add tests in gate-prerequisites.mjs: fail if a gate tool is not in the setup, or a Cargo.lock is not fetched.
Done: setup edits. Next: tests, bash -n, run node test.
