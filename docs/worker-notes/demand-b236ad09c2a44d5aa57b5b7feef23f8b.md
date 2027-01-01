Resolve the retained language coverage merge conflict while preserving both sides.
Inspect the MATLAB gate failure and the existing Java fixes before changing code.
Run focused language, coverage, page, and generator checks; leave the full gate to the factory.
Preserved the COBOL alias rows and Excel technical exclusions in alphabetical order. Java compile inputs already include MotionTest; reproducing the MATLAB checks next.
Coverage and page checks pass. The first MEX link ran before the release archive finished; retrying after the build completes, then running verbose MATLAB blocks for the actual assertion.
Seven focused Rust checks pass, including both retained Java failures and last-eleven-gap coverage. MATLAB motion blocks pass; its package/replay checks are still running. Cross-language generation exposed a Kotlin parser crash on the new Java array return type, which needs a compatible generator update.
Updated the MATLAB scalar replay inventory to name the two motion functions covered by the dedicated x34 replay. Added Kotlin primitive-array type mappings and regenerated its functions, README and exclusions; generator checks now pass.
MATLAB style and metrics pass. The aggregate Octave run hit the local 55-second timeout after package checks; rerunning the slow scalar replay on its own. mw-test rejects Rust paths with a pytest-only --collect-only option, so the direct focused cargo results are the usable evidence. Installed fpm lacks --build-dir; using direct gfortran compilation for the motion test.
