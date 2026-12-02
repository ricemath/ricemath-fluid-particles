Reduce the Go numbers and packed-bed implementation to the 400-line budget.
Preserve exported APIs, validation order, fixture replays, and property coverage.
Change only the four task Go files and this required worker note.
Run focused Go tests and the declared project gate before handoff.
Inspection found 581 lines; ordered validation and test tables can share existing checkDomain/replay helpers. CodeGraph has no indexed symbols, so source reads are required.
Shared ordered domain validation and function descriptors reduce the four Go files from 581 to 493 lines; focused race tests started. Next consolidate duplicate test execution and error-order checks.
All race tests passed after the initial refactor. A string passed to the numeric-only choose helper caused a compile failure during fixture-loader consolidation; replaced it with an explicit suffix branch. Consolidating descriptor metadata preserves all property ports.
The four Go files are now 393 lines (188 fewer); fixture replays and property ports remain. Focused and full Go race tests pass. The full project gate is running.
Gate has passed Rust, C, WebAssembly, and Python checks and is reaching Go checks. Only the four task Go files and the required worker note were edited.
Gate stopped because staticcheck could not write its default cache in the read-only home directory. Rerunning with tool caches under /tmp; no source change is needed.
Complete: four Go task files total 393 lines, down from 581. All property ports and fixture replays remain; full tools/gate.sh passed with final line GATE GREEN using writable /tmp tool caches. No git write, push, or publish was run.
