# Worker notes (start 09:24, limit 40 min)
- Plan: native Ada port in ada/ of all 19 x34 functions (AUnit tests replay tests/data/x34.tsv); Perl FFI binding in perl/ of the 16 C-ABI functions (+ the two others if possible).
- Why: the doc lists functions as built; AGENTS.md rules 8 and 11 put Ada in ada/ and Perl in perl/. Packet scope list omits these dirs, but the task cannot be done without them.
- 2026-12-17T15:25:59Z launcher: no commit for 62 s; 94 s elapsed. Files changed so far: docs/worker-notes/demand-c358fe38f7bf4fd1b1c12096e501fab7.md.
- 09:29 Ada port + x34_tests written; building focused test in target/adax (docs_tests.adb fails -gnatys with this compiler, pre-existing). Next: Perl.
- 09:32 Perl 16 functions bound, prove passed; doc updated; NEEDS_OWNER for the 2 non-C functions. Next: tools/gate.sh.
- 2026-12-17T15:32:10Z launcher: no commit for 61 s; 465 s elapsed. Files changed so far: ada/src/fluid_particle.adb, ada/src/fluid_particle.ads, ada/src/non_newtonian.adb, ada/src/non_newtonian.ads, ada/src/particle_motion.adb, ada/src/particle_motion.ads, ada/src/random_bed.adb, ada/src/random_bed.ads, ada/src/x34_checks.ads, ada/tests/run_tests.adb, ada/tests/x34_tests.adb, ada/tests/x34_tests.ads.
