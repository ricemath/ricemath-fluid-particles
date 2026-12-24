# Worker notes: FPART-UNCERTAIN-05-JAVASCRIPT-PERL-MATLAB-1 (JavaScript part)
- Plan: wasm exports a shared `propagate` call over the C `_propagate` functions (values, std_devs, optional correlation).
- A generator tools/gen_wasm_propagate.py writes wasm/src/propagate_table.rs from the dispatch rows (no hand edit).
- JS: same-name functions keep the all-number fast path; a record `{value, stdDev}` goes to propagate (independent inputs).
- Tests: Node script wasm/tests/uncertain.mjs reads tests/data/uncertain_reference.tsv; the gate runs it.
- Docs: wasm/js/README.md and docs/wasm.md get a later uncertainty section.
