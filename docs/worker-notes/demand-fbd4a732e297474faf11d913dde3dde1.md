Implement the optional cgo package against the existing C header and pure Go API.
Write agreement, error isolation, callback and benchmark tests before wrappers.
Keep edits within the four package files, Go documentation and this required note.
Validate focused Go tests, benchmark once, then run the declared project gate.
Tests written first; initial compilation fails on missing wrappers as intended. Implementing C dispatch and synchronous handle-backed callbacks.
