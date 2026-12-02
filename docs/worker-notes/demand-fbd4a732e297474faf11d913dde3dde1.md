Implement the optional cgo package against the existing C header and pure Go API.
Write agreement, error isolation, callback and benchmark tests before wrappers.
Keep edits within the four package files, Go documentation and this required note.
Validate focused Go tests, benchmark once, then run the declared project gate.
Tests written first; initial compilation fails on missing wrappers as intended. Implementing C dispatch and synchronous handle-backed callbacks.
C bridge and all 72 numerical wrappers are written; static-library build and focused race tests are in progress.
Reviewing the generated wrapper surface and reducing line count to the 800-line limit; focused race compilation is still running.
Consolidated precision replay tables and C dispatch to fit the code budget; fixed two lint findings without exceptions.
