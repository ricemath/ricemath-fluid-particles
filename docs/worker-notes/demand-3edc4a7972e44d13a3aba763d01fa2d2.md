Start: inspect java/src for existing Measured/Propagate, check if overloads exist already.
Plan: extend tools/gen_java_propagate.py to emit Measured overloads in a marked block at end of FluidParticles.java delegating to Propagation (null corr); add Java test, README section, rust test check.
Generator extended, 74 overloads generated, javac ok. Next: OverloadTest.java, rust test, README, gate.
OverloadTest.java written and compiles; building capi to run it.
README, PageTest, gate step, rust test done; running javadoc, rust test, gate.
- 2026-12-24T11:01:07Z launcher: no commit for 61 s; 322 s elapsed. Files changed so far: docs/worker-notes/demand-3edc4a7972e44d13a3aba763d01fa2d2.md, java/README.md, java/src/main/java/com/ricemath/fluidparticles/FluidParticles.java, java/src/test/java/com/ricemath/fluidparticles/OverloadTest.java, java/src/test/java/com/ricemath/fluidparticles/PageTest.java, tests/java_propagate.rs, tools/gate.sh, tools/gen_java_propagate.py.
