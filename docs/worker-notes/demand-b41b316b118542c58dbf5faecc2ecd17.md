Implement the Python binding thread tests, checked example, and user documentation.
Keep edits within the task paths, plus this required progress note.
Verify the example against the C documentation and replay concurrent calls against serial results.
Run the configured Python checks and full project gate; leave git writes to the launcher.

Confirmed empty CodeGraph index; inspected replay decoders, native ABI, C example, and configured gate. Next: write tests before example and docs.
Wrote thread and example tests first. Building the C library and native reference output to verify expected missing-document failures before implementation.
Thread test passed; example prints identical C output. Addressing strict Python lint and writing API documentation with every public export.
Added example and complete API document; copied output from an actual example run. Ruff checks and format checks pass. Next: all Python tests, then the full gate.
All 193 Python tests pass in 2.04 s. Full gate has passed fixtures, specs, formatting, clippy and lint stages; Rust test compilation is running. Verified gate and Cargo.lock unchanged against dependency head; removed an extra changelog blank line.
Scope review confirms only the seven task files and required notes changed. README, CHANGELOG and PLAN match the requested narrow edits; all 193 Python tests pass. Full gate has passed standard Rust tests and is checking no_std.
Complete: full tools/gate.sh exited 0 with final line GATE GREEN; 193 Python tests passed in 2.22 s. Ruff and format checks pass, diff whitespace is clean, and tools/gate.sh and Cargo.lock are unchanged. All requested files are ready for launcher commit.
