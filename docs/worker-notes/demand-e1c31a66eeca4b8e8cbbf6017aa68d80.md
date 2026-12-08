# Worker notes: FPART-PYPI-VERSION-0-1-1-IN-THE-WHOLE-TREE

Plan: bump every current-version statement of this repository's packages from 0.1.0 to 0.1.1
(Cargo.toml files, own entries in Cargo.lock files, pyproject, CITATION.cff, language folders,
gate wheel name, install docs, version tests). Keep 0.1.0 history text. Add a gate check that
python/pyproject.toml version equals root Cargo.toml version, update docs/python-release.md.

- Start: grep the tree for 0.1.0.
