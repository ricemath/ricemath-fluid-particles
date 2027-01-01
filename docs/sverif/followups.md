# Follow-ups after recheck 4

Grade B. What is open:

| Finding | Open item | Needed |
| --- | --- | --- |
| F4 (B) | `tests/doc_examples.rs::readme_and_guide_links_resolve_to_repository_files` fails: README.md line 14 links to docs/pages/bibliography.md, which does not exist. | Add the bibliography page (from the spec citations, read:none kept as is) or correct the link; then run `cargo test --offline --locked --test doc_examples`. |
| F3 (B) | wasm (`wasm/tests/replay.mjs`), cgo (`go/cgo`) and ctypes (`python/tests/test_replay.py`) repairs were not re-run: the built packages are not in this checkout. | Run these suites with the built packages and record the result. |

Limits (keep their grade, not closable here):

- D1.25: the pinned `fluids` catalog is not available offline and may not be guessed.
- D5.12: the pending status of missing binding functions needs task-service state that this row may not read.
