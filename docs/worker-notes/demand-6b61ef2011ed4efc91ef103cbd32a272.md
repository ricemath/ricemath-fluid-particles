Implement the two remaining MATLAB terminal wrappers within the named files.
Read the plan, C contract, and existing gateway before changing behavior.
Write shape and callback regression tests first, then regenerate wrappers.
Run focused MATLAB checks and the declared gate; record any environment limits.
The header has callback exports only, no slice/buffer exports; the initial three Octave blocks fail on the missing wrappers as expected.
Implemented per-call callback guards and generated dispatch support; generation exposed the callback typedef precision mapping, which I am correcting before focused builds.
Generated both wrappers and built the native library; focused Octave execution is running. Expected-bit checks consume the existing Rust fixture-results run rather than typed fixture values.
