Resolve the retained language coverage merge conflict while preserving both sides.
Inspect the MATLAB gate failure and the existing Java fixes before changing code.
Run focused language, coverage, page, and generator checks; leave the full gate to the factory.
Preserved the COBOL alias rows and Excel technical exclusions in alphabetical order. Java compile inputs already include MotionTest; reproducing the MATLAB checks next.
Coverage and page checks pass. The first MEX link ran before the release archive finished; retrying after the build completes, then running verbose MATLAB blocks for the actual assertion.
