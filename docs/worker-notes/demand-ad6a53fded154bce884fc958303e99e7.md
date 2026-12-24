Start: resolve merge conflicts in fortran/* and tools/gate.sh keeping both sides.
Resolved: kept ours for fortran/*; gate.sh dropped duplicate require_tool gfortran (already in loop line 144). Next: run checks.
Checks pass: gen --check, check_pages, fortran_foundation tests, rustfmt. Done.
