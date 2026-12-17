# Fortran binding work notes

I will add an iso_c_binding Fortran module under fortran/ that calls capi/include/ricemath_fluidparticles.h, plus fpm.toml, src/, test/, and fortran/README.md. Tests replay repository fixtures (or C results). tools/gate.sh will build and test Fortran with gfortran and fpm on PATH. User page will match other language pages and leave under-construction.

Why: owner request is a Fortran binding laid out like python/ and go/, gated, and documented for ricemath.com users.
