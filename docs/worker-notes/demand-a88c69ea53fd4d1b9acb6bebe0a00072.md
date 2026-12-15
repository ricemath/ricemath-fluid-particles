Read the plan and repository rules before changing SIMD code.
Check the merged batch implementation and add matching NEON kernels if selected.
Require the ARM64 build and emulator tools in the gate and prerequisite checks.
Run focused batch tests and the declared gate; record any environment limitation.
The merge includes NEON kernels and gate commands; prerequisite tests fail because ARM64 stubs are absent. Added the two tool names, target, and CI install entries. ARM64 batch tests are building.
ARM64 batch tests passed under QEMU, including f32/f64 bits and errors. Added package-provider mappings so setup tests recognize qemu-user and gcc-aarch64-linux-gnu. The full gate is running.
All 98 prerequisite regressions pass, including missing ARM64 tools and target. Full gate passed format, core clippy, lint-policy checks, and shell/JavaScript lint; it is running the project tests.
