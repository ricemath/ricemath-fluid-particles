Implement the Python binding thread tests, checked example, and user documentation.
Keep edits within the task paths, plus this required progress note.
Verify the example against the C documentation and replay concurrent calls against serial results.
Run the configured Python checks and full project gate; leave git writes to the launcher.

Confirmed empty CodeGraph index; inspected replay decoders, native ABI, C example, and configured gate. Next: write tests before example and docs.
Wrote thread and example tests first. Building the C library and native reference output to verify expected missing-document failures before implementation.
Thread test passed; example prints identical C output. Addressing strict Python lint and writing API documentation with every public export.
Added example and complete API document; copied output from an actual example run. Ruff checks and format checks pass. Next: all Python tests, then the full gate.
