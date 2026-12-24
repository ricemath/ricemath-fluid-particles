# Worker notes: FPART-UNCERTAIN-05-JAVASCRIPT-PERL-MATLAB-1 (JavaScript part)
- Plan: wasm exports a shared `propagate` call over the C `_propagate` functions (values, std_devs, optional correlation).
- A generator tools/gen_wasm_propagate.py writes wasm/src/propagate_table.rs from the dispatch rows (no hand edit).
- JS: same-name functions keep the all-number fast path; a record `{value, stdDev}` goes to propagate (independent inputs).
- Tests: Node script wasm/tests/uncertain.mjs reads tests/data/uncertain_reference.tsv; the gate runs it.
- Docs: wasm/js/README.md and docs/wasm.md get a later uncertainty section.
- 2026-12-24T03:54:06Z launcher: no commit for 60 s; 455 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/commit1.txt, docs/worker-notes/demand-b305eba5eede457ead6252eb5eae0748.md, tools/gate.sh, tools/gen_wasm_dts.py, tools/gen_wasm_propagate.py, wasm/js/README.md, wasm/js/fluid-particles.d.ts, wasm/js/fluid-particles.js, wasm/src/lib.rs, wasm/src/propagate_table.rs, wasm/tests/check-types.mjs.
- 2026-12-24T03:55:07Z launcher: no commit for 60 s; 516 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/commit1.txt, docs/worker-notes/demand-b305eba5eede457ead6252eb5eae0748.md, tools/gate.sh, tools/gen_wasm_dts.py, tools/gen_wasm_propagate.py, wasm/js/README.md, wasm/js/fluid-particles.d.ts, wasm/js/fluid-particles.js, wasm/src/lib.rs, wasm/src/propagate_table.rs, wasm/tests/check-types.mjs.
