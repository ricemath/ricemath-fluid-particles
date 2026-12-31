I will remove correctable lint exceptions in whole files from the top of the baseline.
I will preserve public APIs and numerical operations, and lower counts through a dedicated baseline part.
I will run focused tests, formatting, clippy, and lint checks; the factory owns the full gate run.
The baseline contains four exceptions; three are necessary rounding/SIMD cases. I removed the helper suppression first to verify clippy rejects its nine arguments, then will pass its dual result and warning as one pair.
Confirmed clippy fails with too_many_arguments (9/8) after suppression removal. Grouped each dual result with its warning, removed the baseline entry through a part, and retained the three justified rounding/SIMD exceptions. Baseline uncertainty/plain-API/lint tests passed before edits.
Workspace all-target clippy and formatting passed; lint self-test rejected all seven mutations. mw-test failed because its Rust command includes unsupported --collect-only; running the same named Rust targets directly with cargo.
