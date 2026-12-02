Implement the remaining C exports for settling, beds, drag laws and callbacks.
Read the plan and existing C boundary helpers, then add tests before implementation.
Preserve error detail ordering, callback safety and the existing core mathematics.
Run the focused C API tests and the repository gate; record results here.
Read the C boundary helpers and core signatures; adding parity and error-path tests before exports.
The tests failed on the base with missing exports as intended. Added all exports; correcting typed null pointers in the new test macro before rerunning.
All 91 focused C API tests pass, covering both precisions, law codes, callback failures, null ordering and error details; running the full gate next.
The gate found one clippy issue in a test-local helper placement; replaced it with an import and rerunning the gate without lint exceptions.
