# Fortran binding work notes

I will add an iso_c_binding Fortran module under fortran/ that calls capi/include/ricemath_fluidparticles.h, plus fpm.toml, src/, test/, and fortran/README.md. Tests replay repository fixtures (or C results). tools/gate.sh will build and test Fortran with gfortran and fpm on PATH. User page will match other language pages and leave under-construction.

Why: owner request is a Fortran binding laid out like python/ and go/, gated, and documented for ricemath.com users.

Read the C header (284 lines, iso_c_binding targets), fixtures in tests/fixtures/values.tsv plus tests/data, and user-page rules in tools/check_pages.py. fpm is at ~/.local/rlang/bin; gfortran is on PATH. Next: generate the module, tests, fpm.toml, gate step and README.
- 2026-12-17T14:15:40Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-7d8ed7aea9e547778d736aa9e0749dca.md.
- 2026-12-17T14:16:41Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-7d8ed7aea9e547778d736aa9e0749dca.md.
- 2026-12-17T14:17:41Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-7d8ed7aea9e547778d736aa9e0749dca.md.
- 2026-12-17T14:18:42Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/worker-notes/demand-7d8ed7aea9e547778d736aa9e0749dca.md.
- 2026-12-17T14:19:44Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: docs/worker-notes/demand-7d8ed7aea9e547778d736aa9e0749dca.md.
- 2026-12-17T14:20:45Z launcher: no commit for 60 s; 394 s elapsed. Files changed so far: docs/worker-notes/demand-7d8ed7aea9e547778d736aa9e0749dca.md.
- 2026-12-17T14:21:46Z launcher: no commit for 60 s; 456 s elapsed. Files changed so far: docs/worker-notes/demand-7d8ed7aea9e547778d736aa9e0749dca.md.
- 2026-12-17T14:22:47Z launcher: no commit for 60 s; 517 s elapsed. Files changed so far: docs/worker-notes/demand-7d8ed7aea9e547778d736aa9e0749dca.md.
- 2026-12-17T14:23:48Z launcher: no commit for 60 s; 578 s elapsed. Files changed so far: docs/worker-notes/demand-7d8ed7aea9e547778d736aa9e0749dca.md.
- 2026-12-17T14:24:50Z launcher: no commit for 60 s; 640 s elapsed. Files changed so far: docs/worker-notes/demand-7d8ed7aea9e547778d736aa9e0749dca.md.
- 2026-12-17T14:25:51Z launcher: no commit for 60 s; 701 s elapsed. Files changed so far: docs/worker-notes/demand-7d8ed7aea9e547778d736aa9e0749dca.md.
- 2026-12-17T14:27:53Z launcher: no commit for 60 s; 823 s elapsed. Files changed so far: docs/worker-notes/demand-7d8ed7aea9e547778d736aa9e0749dca.md.
- 2026-12-17T14:28:55Z launcher: no commit for 60 s; 885 s elapsed. Files changed so far: docs/worker-notes/demand-7d8ed7aea9e547778d736aa9e0749dca.md.
- 2026-12-17T14:29:57Z launcher: no commit for 60 s; 946 s elapsed. Files changed so far: docs/worker-notes/demand-7d8ed7aea9e547778d736aa9e0749dca.md.
