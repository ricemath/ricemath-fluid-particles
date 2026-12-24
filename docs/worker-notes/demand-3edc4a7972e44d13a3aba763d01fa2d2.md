Start: inspect java/src for existing Measured/Propagate, check if overloads exist already.
Plan: extend tools/gen_java_propagate.py to emit Measured overloads in a marked block at end of FluidParticles.java delegating to Propagation (null corr); add Java test, README section, rust test check.
