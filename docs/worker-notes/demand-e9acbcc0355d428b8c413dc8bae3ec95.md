Review finding: java_measured failed because javac on the reviewer machine treats the FFM API as preview (JDK < 22).
Fix: tests/java_measured.rs detects the javac major version and passes --enable-preview --release N (javac and java) when N < 22.
The test passes here on JDK 25. Full gate run started afterwards.
