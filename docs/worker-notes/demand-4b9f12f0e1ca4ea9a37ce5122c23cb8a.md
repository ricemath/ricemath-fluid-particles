Inspect the existing documentation row and its changed-line budget.
Keep precision, admissibility, and example coverage while reducing duplicated text.
Run focused Rust tests and tools/gate.sh after the reduction.
Found repeated per-function precision paragraphs as the main budget cost; shorten them while retaining explicit policy and all doctests.
Shortened precision documentation and merged constant auditing into the existing source traversal. Doctests pass; corrected the audit to exclude the nonnumeric VERSION constant.
Focused tests: 23 passed; doctests: 66 passed. Full gate running with a writable XDG runtime directory; removing duplicate standard-section and invalid-input checks to leave budget headroom.
Gate found Markdown list-continuation lint errors; moved compact precision paragraphs before See also headings, preserving paragraph boundaries without added blank lines.
Clippy now passes; source comparison confirms code and signatures unchanged apart from documentation and blank lines. Gate rerun is in progress.
Verified source changes directly from the diff: every added/removed source line is documentation or whitespace; whole-blob comparison was unsuitable because the reader truncates large blobs.
Gate has passed workspace tests and validation-report comparison; no_std, documentation, and binding checks are next.
Gate passed Rust/no_std/docs, C, wasm, and Python checks; inspecting the remaining binding-stage failure.
Staticcheck failed on its default read-only cache; rerunning the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/.
Gate rerun with local runtime/cache directories remains in progress; no source or signature changes were needed.
Go and Perl checks passed with local caches; MATLAB and XLL checks remain in the gate.
MATLAB package tests passed; awaiting the final gate stages. Current change remains 383 net added lines including work notes.
- 2026-12-07T01:36:59Z launcher: no commit for 60 s; 516 s elapsed. Files changed so far: PLAN.md, docs/guide/index.md, docs/precision-policy.md, docs/worker-notes/demand-4b9f12f0e1ca4ea9a37ce5122c23cb8a.md, spec/bed_voidage.yaml, spec/drag_basic.yaml, spec/drag_curve.yaml, spec/drag_more_curve.yaml, spec/drag_more_shape.yaml, spec/drag_shape.yaml, spec/drag_simple.yaml, spec/fluidization.yaml.
Final gate result: every preceding stage passed, including MATLAB, Excel, and XLL build/lints; Wine harness cannot create /run/user/1000/wine/server-* on the read-only filesystem even with XDG_RUNTIME_DIR set.
Finished the documentation budget reduction; focused tests and doctests pass, numerical code/signatures remain unchanged. The only incomplete verification is the environment-blocked Wine harness and final GATE GREEN.
