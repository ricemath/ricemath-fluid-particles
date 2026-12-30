# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| scipy (`scipy.optimize.brentq`) | 1.18.1 | BSD-3-Clause | documentation | route X values of the terminal velocity; source not read |
| fluids (`drag_sphere`, `v_terminal`, `Ergun`, `KTA`) | 1.3.1 | MIT | documentation only | route X values: the functions were CALLED from the owner's oracle environment; the source was NOT read |
| The papers and books cited in `spec/*.yaml` | as published | papers and books (cite, no text copied) | text | named as the sources of the correlations; not read for the seed (`read: none`) |
<!-- parts -->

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

## Citations of the correlations

The table shows the sources that `spec/*.yaml` and the README name. The "Read" column tells what was read for this repository.

| Source | Used for | Read |
|---|---|---|
| Stokes (1851) | `stokes_drag_coefficient`, Stokes terminal velocity and transient settling | none |
| Oseen (1910) | `oseen_drag_coefficient` | none |
| Schiller and Naumann (1933) | `schiller_naumann_drag_coefficient` | none |
| Rouse (1938) | `rouse_drag_coefficient` | none |
| Clift and Gauvin | `clift_gauvin_drag_coefficient` | none |
| Haider and Levenspiel (1989) | `haider_levenspiel_drag_coefficient`, `haider_levenspiel_shape_drag_coefficient` | none |
| Ganser (1993) | `ganser_drag_coefficient` | none |
| Cheng (2009) | `cheng_drag_coefficient` | none |
| Khan and Richardson (1987) | `khan_richardson_drag_coefficient` | none |
| Swamee and Ojha (1991) | `swamee_ojha_drag_coefficient` | none |
| Morrison (2013) | `morrison_drag_coefficient` | none |
| Richardson and Zaki (1954) | `richardson_zaki_exponent`, `hindered_settling_velocity`, `expanded_bed_voidage` | none |
| Garside and Al-Dibouni (1977) | `garside_al_dibouni_exponent` | none |
| Rowe (1987) | `rowe_exponent` | none |
| Ergun (1952) | `ergun_pressure_gradient`, `ergun_superficial_velocity`, `ergun_minimum_fluidization_reynolds` | none |
| Kozeny (1927) and Carman (1937) | `kozeny_carman_pressure_gradient` | none |
| KTA 3102.3 (1981) | `kta_pressure_gradient` | none |
| Wen and Yu (1966) | `wen_yu_minimum_fluidization_reynolds` | none |
| Chitester and others (1984) | `chitester_minimum_fluidization_reynolds` | none |
| Grace (1982) | `grace_minimum_fluidization_reynolds` | none |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
