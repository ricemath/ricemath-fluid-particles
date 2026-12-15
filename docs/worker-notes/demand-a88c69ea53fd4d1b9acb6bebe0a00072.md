Read the plan and repository rules before changing SIMD code.
Check the merged batch implementation and add matching NEON kernels if selected.
Require the ARM64 build and emulator tools in the gate and prerequisite checks.
Run focused batch tests and the declared gate; record any environment limitation.
The merge includes NEON kernels and gate commands; prerequisite tests fail because ARM64 stubs are absent. Added the two tool names, target, and CI install entries. ARM64 batch tests are building.
