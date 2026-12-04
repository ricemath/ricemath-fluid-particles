Implement MATLAB two-output error details and complete fixture replay within the authorized language-chain extension.
Read the plan, binding code, fixture producer and replay format before changing behavior.
Write error tests first, run focused Octave checks, then run the declared project gate.
Preserve generated provenance and report replay counts and elapsed Octave time.
Progress: existing error tests expose missing two-output wrappers; checking fixture coverage against the generated C catalog before implementation.
Implemented generated two-output wrappers, C detail copying, and full R/END replay validation. Existing tests first failed on too many outputs; focused checks and lint are next.
Focused error tests: 4/4 pass. Replay and strict C lint running; reduced helper complexity by extracting argument validation without lint exceptions.
Error behavior and lint pass; full gate started. Owner scope decision pending because the supplied producer covers 36 names while MATLAB exposes 49, and named fixtures also contain unbound APIs.
Full gate first stopped on two Python generator line lengths; fixed both without a lint waiver. Replay runtime is being measured.
Strict C compiler and generated-file consistency checks pass. Shared producer still has 4322 rows; replay coverage intentionally checks all 49 currently bound functions rather than silently skipping absent ones.
Initial full Octave run: 4322 rows, zero status/bit/detail differences; coverage fails on 13 absent bound functions. Elapsed 113.21 s, so callback validation overhead was reduced and a bounded rerun started.
Replay optimization: decode argument hex as one matrix per row; removed timeout-created Octave workspace artifact. All supplied rows previously matched exactly; missing catalog coverage remains blocked on owner scope.
Compressed wrapper output forwarding to respect the 400-line limit. Full gate passed Rust/no_std/C/Python checks, then stopped on the read-only staticcheck cache; rerunning with XDG_CACHE_HOME inside target/. Owner question recorded in NEEDS_OWNER.json.
Optimized replay completed in 46.99 s: 4322 rows, zero differences, expected coverage failure at f64 di_felice_wall_factor. Awaiting owner authorization to resolve shared-producer/gate scope; no producer or protected consumer edits made.
Final wrapper form rechecked: all four error blocks pass in 0.79 s. Latest gate overlapped a generator edit and detected its transient line-length issue; the corrected generator passes ruff and a clean final gate run is started.
Scope decision remains required: kept the producer, C API, gate and other consumers unchanged. Error implementation and exact replay checker are complete; final coverage cannot pass with the current stream.
Final review: all four error blocks pass; generator check, ruff, MATLAB style/lint/metrics and strict GCC pass. Replay matches 4322 rows in 46.99 s; catalog completion awaits the recorded owner scope decision.
Gate progress: Go static analysis passed with workspace-local cache; race checks running. No edits to the C API, gate, fixture files or shared consumers. Owner decision file is present for the fixture coverage boundary.
