Audit public numerical documentation and examples against implementation and repository policy.
Document actual precision behavior and enumerate discrepancies without changing numerical code.
Clarify implemented release scope and inertial voidage admissibility; keep citations honest.
Add documentation checks, run focused Rust tests, then run tools/gate.sh.
Added acceptance checks first for per-function precision/doctests, later implemented inventory, and inertial algebraic output above one; focused tests are compiling.
The new documentation audit fails as expected on missing Precision sections; documented all function arithmetic paths and converted four prose examples to doctests. Clarified both voidage estimates and later module-only API scope; no numerical code changed.
Added precision-policy page with per-module D45 discrepancy inventory; corrected unread-source locators without inventing citations. Focused documentation and scope checks rerun; doctests and gate are next.
A bulk documentation edit accidentally matched constant declarations inside module text examples; corrected those comments and moved re_max precision docs before its attribute. First gate stopped at that doc-section issue; rerunning the gate after correction.
Focused tests pass (14 documentation and 8 verification tests). Added a compiled constants example inventory; gate passed prerequisites, spec/doc checks, formatting and clippy and is running binding checks.
All 66 Rust doctests pass. Compiled constant examples cover every numerical f64 constant and verify their dimensionless documentation; the full gate has reached workspace tests after lint checks.
Tightened the constants inventory check to require the units/precision comment immediately before each constant; no extra fixture values or dependencies introduced.
Workspace tests and validation-report comparison passed; gate is now checking no_std. Condensed repeated precision wording to keep this row within the 800-line limit; all changes remain documentation-only in src.
Source comparison against the historical review base finds only the pre-existing fluid-sphere implementation change; this row preserves all other non-comment Rust content. Full workspace/no_std checks continue; final formatting check passes.
Correction: the historical-source comparison is inconclusive because the command output contains shortened-file markers; it is not evidence of code equality. Edits in this row were confined to comments in src. Gate passed Rust/no_std, rustdoc, C and wasm checks and is continuing through bindings.
Gate passed Python binding tests (193 tests) and is running Go lint. Rerunning clippy and focused tests after the final comment wording and constants-audit edits.
Gate stopped in staticcheck because its default cache is on a read-only filesystem. Rerunning with writable temporary cache/runtime directories; no gate checks will be weakened.
- 2026-12-07T01:21:56Z launcher: no commit for 60 s; 490 s elapsed. Files changed so far: PLAN.md, docs/guide/index.md, docs/precision-policy.md, docs/worker-notes/demand-4b9f12f0e1ca4ea9a37ce5122c23cb8a.md, spec/bed_voidage.yaml, spec/drag_basic.yaml, spec/drag_curve.yaml, spec/drag_more_curve.yaml, spec/drag_more_shape.yaml, spec/drag_shape.yaml, spec/drag_simple.yaml, spec/fluidization.yaml.
Monitoring the full gate rerun with writable temporary caches; all implementation and documentation edits are complete, and focused tests/clippy pass.
Monitoring the full gate rerun with writable temporary caches; all implementation and documentation edits are complete, and focused tests/clippy pass.
Writable-cache rerun passed Go staticcheck/golangci-lint, race tests and benchmarks; cross builds are in progress. Monitoring resumed after an empty console-output notification interrupted the polling helper, not the gate.
Full gate still running with writable temporary caches; focused tests and final clippy passed. Waiting for remaining cross-build/binding checks before handoff.
Full gate still running with writable temporary caches; focused tests and final clippy passed. Waiting for remaining cross-build/binding checks before handoff.
Full gate still running with writable temporary caches; focused tests and final clippy passed. Waiting for remaining cross-build/binding checks before handoff.
Full gate still running with writable temporary caches; focused tests and final clippy passed. Waiting for remaining cross-build/binding checks before handoff.
Gate reached the last XLL Wine harness after all prior checks passed, then failed because wineserver creates runtime state under read-only /run/user/1000 despite the writable XDG_RUNTIME_DIR. Checking environment-only options; no repository gate change.
