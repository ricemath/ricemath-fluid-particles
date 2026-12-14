I will inspect the existing batch implementation and the repository rules.
This attempt addresses the 470-line finding by reducing the counted change to at most 400 lines.
I will preserve scalar bit identity, length-error behavior, and the existing public API.
I will run the focused batch tests and the configured project gate before finishing.
The implementation already shares a scalar unary kernel; I am reducing repeated documentation and test setup while retaining all assertions.
Focused batch tests passed in 0.1 seconds; the documentation audit required restoring the Precision label. The full gate is running.
The gate exposed required README labels; those are preserved. I grouped candidate rows by reason and kept every named candidate and test case.
All 27 focused tests pass. Total additions are 396 lines, including documentation and these notes; the full offline gate is in progress.
