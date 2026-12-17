Gate re-run at the declared head: every step before "Excel: custom functions under Node over the wasm module" passes.
That step fails only with 'no custom function for powerLawParticleReynoldsNumber' (the allowed failure; the continuation task adds the Excel bindings).
gate.sh stops at the first failing step, so steps after Excel were not run here. No code change made.
