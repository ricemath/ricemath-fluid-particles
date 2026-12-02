Implement the remaining C exports for settling, beds, drag laws and callbacks.
Read the plan and existing C boundary helpers, then add tests before implementation.
Preserve error detail ordering, callback safety and the existing core mathematics.
Run the focused C API tests and the repository gate; record results here.
Read the C boundary helpers and core signatures; adding parity and error-path tests before exports.
The tests failed on the base with missing exports as intended. Added all exports; correcting typed null pointers in the new test macro before rerunning.
