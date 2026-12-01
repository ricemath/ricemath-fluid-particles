# Worker notes demand-92272ecf3aa34e5dabad936bbc3ec9ab

- Plan: the merged dev-001 added functions that fail `tools/lint/check_fn_docs.py`; add `# Usage`, `# Examples`, `# See also` to their doc comments (docs only).
- Checker listed five functions (two in `drag_curve.rs`, three in `drag_simple.rs`); docs added and committed (c94c051).
- `tools/gate.sh` was refused by the permission layer; ran checks one at a time instead.
- Passed: fn-docs, fmt, clippy, lint standard v1, specs, fixtures, cargo test (workspace and no-default-features).
- Not run: cargo doc with warnings as errors (refused), full gate, validation report compare, no_std target build, C/JS/Python/shell lint.
- Done.
