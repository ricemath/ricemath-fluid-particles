I will inspect the rules and batch API, reduce the 470-line change to at most 400 lines, and preserve scalar bit identity, length errors and the API.
I will run the focused batch tests and the configured project gate before finishing.
The implementation already shares a scalar unary kernel; I am reducing repeated documentation and test setup while retaining all assertions.
Focused batch tests passed in 0.1 seconds; the documentation audit required restoring the Precision label. The full gate is running.
The gate exposed required README labels; those are preserved. I grouped candidate rows by reason and kept every named candidate and test case.
All 27 focused tests pass. Total additions are 396 lines, including documentation and these notes; the full offline gate is in progress.
- 2026-12-14T23:01:05Z launcher: no commit for 60 s; 365 s elapsed. Files changed so far: README.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/worker-notes/demand-f6dbb2f2b95748ecb3f04d8e06d5766b.md, go/README.md, perl/Changes, perl/LICENSE, perl/MANIFEST, perl/Makefile.PL.
The full gate passed workspace tests and is running no_std checks; the batch contract still passes in both precisions.
Rust, no_std, C, WebAssembly and Python checks passed; remaining binding checks are running with no further code edits.
The gate stopped at a read-only staticcheck cache; I am rerunning unchanged code with XDG_CACHE_HOME in /tmp.
The cache-adjusted gate has passed Rust, no_std and C checks again; the candidate inventory remains complete after grouping common reasons.
Go lint/tests/cross-builds passed. The Git shim truncated the standalone-module tar stream; I am rerunning with /usr/bin first in PATH and the writable cache.
- 2026-12-14T23:06:12Z launcher: no commit for 60 s; 672 s elapsed. Files changed so far: README.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/worker-notes/demand-f6dbb2f2b95748ecb3f04d8e06d5766b.md, go/README.md, perl/Changes, perl/LICENSE, perl/MANIFEST, perl/Makefile.PL.
The system-Git rerun is progressing through bindings; all code and fixture checks remain green and no gate configuration changed.
Standalone Go validation passed with system Git. Perl lint is green so far; MATLAB and Excel remain in the full gate.
Perl and its standalone package passed; MATLAB lint and Octave tests are passing. The remaining binding checks are running.
- 2026-12-14T23:09:45Z launcher: no commit for 60 s; 885 s elapsed. Files changed so far: README.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/worker-notes/demand-f6dbb2f2b95748ecb3f04d8e06d5766b.md, go/README.md, perl/Changes, perl/LICENSE, perl/MANIFEST, perl/Makefile.PL.
