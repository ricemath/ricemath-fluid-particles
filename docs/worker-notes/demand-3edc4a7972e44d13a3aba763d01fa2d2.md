Start: inspect java/src for existing Measured/Propagate, check if overloads exist already.
Plan: extend tools/gen_java_propagate.py to emit Measured overloads in a marked block at end of FluidParticles.java delegating to Propagation (null corr); add Java test, README section, rust test check.
Generator extended, 74 overloads generated, javac ok. Next: OverloadTest.java, rust test, README, gate.
OverloadTest.java written and compiles; building capi to run it.
README, PageTest, gate step, rust test done; running javadoc, rust test, gate.
