Will fix the reported type and repeated-append findings in tools/sverif/edge_points.py.
Will preserve the oracle mathematics and generated values, and use the existing verification workflow.
Will run focused lint and verification checks; the factory owns the full gate run.
Reproduced both pyright errors and both refurb findings before editing. Changed numeric annotations to mp.mpf and grouped adjacent appends; now checking lint and generator equivalence.
The first annotation attempt exposed mpmath's dynamic mp.mpf alias to pyright; using its concrete mpf class for annotations instead. mw-test cannot collect this Rust suite (--collect-only is unsupported), so running the named cargo test directly. The supplied base commit is unavailable locally; numeric equivalence will be checked against the stored generated rows.
All 78 regenerated data rows match the stored table byte for byte; all 33 SVERIF tests pass with none ignored. mpmath exports do not supply a usable concrete type to pyright, so the final annotation uses a small protocol for float conversion, absolute value and comparison.
