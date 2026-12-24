Review finding: java_measured failed because javac on the reviewer machine treats the FFM API as preview (JDK < 22).
Fix: tests/java_measured.rs detects the javac major version and passes --enable-preview --release N (javac and java) when N < 22.
The test passes here on JDK 25. Full gate run started afterwards.
- 2026-12-24T22:20:12Z launcher: no commit for 60 s; 696 s elapsed. Files changed so far: docs/worker-notes/demand-e9acbcc0355d428b8c413dc8bae3ec95.md, tests/java_measured.rs.
