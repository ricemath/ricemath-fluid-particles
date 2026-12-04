# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| scipy (`scipy.optimize.brentq`) | 1.18.1 | BSD-3-Clause | documentation | route X values of the terminal velocity; source not read |
| fluids (`drag_sphere`, `v_terminal`, `Ergun`, `KTA`) | 1.3.1 | MIT | documentation only | route X values: the functions were CALLED from the owner's oracle environment; the source was NOT read |
| The papers and books cited in `spec/*.yaml` | as published | papers and books (cite, no text copied) | text | named as the sources of the correlations; not read for the seed (`read: none`) |

The Rust code is written new from the mathematical relations (the drag correlations as they are commonly
quoted, the force balance of a settling particle, the linear drag equation, the Richardson-Zaki relation,
the Ergun, KTA and Kozeny-Carman equations, the minimum fluidization balance). No upstream code is ported.
The stable forms of the stub docs (for example Morrison's fourth term as `0.411 x^0.06 / (1 + x^8)`, the
factored Swamee-Ojha form, the root `c2 Ar / (sqrt(c1^2 + c2 Ar) + c1)`, the series of the transient
distance) were derived in the seed session from these relations and checked against the oracle.

The Python package `fluids` (MIT, named by the plan as a source): its functions were called for values
only, to compute route X of the fixtures. No `fluids` source was read, translated or copied, and a row does
not read it. Where `fluids` has no matching relation, route X is numpy or scipy of the textbook form.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, or the source of `fluids`, while writing this repository. Nothing was downloaded.

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.
