Will fix the reported type and repeated-append findings in tools/sverif/edge_points.py.
Will preserve the oracle mathematics and generated values, and use the existing verification workflow.
Will run focused lint and verification checks; the factory owns the full gate run.
Reproduced both pyright errors and both refurb findings before editing. Changed numeric annotations to mp.mpf and grouped adjacent appends; now checking lint and generator equivalence.
