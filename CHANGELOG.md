# Release notes

## Unreleased

- Ada: the gate now builds and runs the AUnit tests (it adds `/usr/share/gpr` and two more folders to `GPR_PROJECT_PATH`, fails and names the tool when gprbuild or AUnit is missing, and keeps the exit status); `docs/ada.md` gained the four shape-drag sections that its test needed; no Ada function result changed.
- CI: the `gate` workflow runs on pushes to `main`, `dev-*` and `release/**` and on tags, not on every task branch push; a new push to a branch cancels its older gate run, except for tags and release branches.
- Particle motion: Go and Ada already had `basset_history_force` and `particle_trajectory_step`; a Go test now checks invalid input and the pages list them. WebAssembly and Excel do not offer them (array input, four-number result, callback); the pages say so.
- Tests: `cargo test` passes with Rust only. The tests that start `cc`, `c++`, `python3`, `nm`, `cobc`, `gfortran`, `javac` or `java` use `tool_present` (`tests/tool_present/mod.rs`, `capi/tests/tool_present/mod.rs`), print a SKIP line when the program is missing and fail when `RICEMATH_REPO_TESTS=1` (the gate sets it). C tests are Unix only.
- C library: new exports `rm_fluidparticles_basset_history_force` and `rm_fluidparticles_particle_trajectory_step` (and `_f32` forms) with a caller array, a drag callback and a status code; the header generator, `docs/c-api.md` and `capi/tests/particle_motion.rs` (replay of `tests/data/x34.tsv`) cover them. The language bindings over the C library do not have them yet.
- Excel XLL: `tests/xll_uncertain_coverage.rs` (in the gate) reads the C uncertainty header and fails, naming the function, when a function with a `_u` or `_propagate` form has no `_U` form in `excel-xll/`; `docs/excel-xll.md` has a generated table (`tools/gen_xll_uncertain_docs.py`) with a plain call and a `_U` call for each of the functions. The plain calls do not change.
- Perl: 13 functions that Perl lacked (`almedeij_drag_coefficient` to `wen_yu_voidage_viscous`) are bound with their `_f32` twins and the uncertainty form; the replay test now binds all 65 functions and `perl/t/11-coverage.t` reads the C header and fails, naming a function that Perl lacks. Fortran: the 30 functions that had no `Measured` form now have one (`fortran/tools/gen.py` fails when a `_u` function of the C header has none).
- C#: each of the 74 in-scope methods has an overload with the same name that takes `Measured` arguments and returns `MeasuredResult` (`Value`, `StdDev`, `Gradient`, `Warnings`, `IsAvailable`), and a method with the ending `Propagate` for spans and a correlation matrix. New error kinds `BadStdDev`, `BadCorrelation` and `Unavailable`. `csharp/tools/gen_uncertain.py` writes the methods; `tests/csharp_propagate.rs` checks the coverage; the test program replays `tests/data/uncertain_reference.tsv`. Plain calls do not change. Added to `csharp/README.md` and the guide.
- Guide: new page `docs/guide/numbers-with-an-uncertainty.md` (when to use it, `std_dev`, warnings, unavailable outputs, correlated inputs, first order). README.md has a later section with the plain and the measured call side by side. `docs/pages/functions.md` lists the measured form, warnings and unavailable outputs of each in-scope function. Plain calls do not change.
- Ada docs: `docs/ada.md` has a table of the 74 functions with a `Measured` overload, each with one plain call and one call with an uncertainty (result value, standard deviation, gradient and note). `tools/gen_ada_uncertain_docs.py` writes the table from `ada/src/`; the gate checks it for drift. `docs/uncertainty-scope.md` states that the exemption list of `tools/check_ada_coverage.py` is empty. `tests/ada_docs_uncertainty.rs` checks the table, the scope text and this entry.
- Ada: the 66 remaining uncertainty forms have a `Measured` overload (`Uncertain.Propagate_Numeric`: central-difference gradient, no `near_limit` note yet because no input limits are set). `Haider_Levenspiel_Shape_`, `Ganser_`, `Holzer_Sommerfeld_` and `Tran_Cong_Drag_Coefficient` are ported to `Drag_Simple`. `Transient` checks no longer raise `Constraint_Error` on a later bad input. `tools/check_ada_coverage.py` reports 74 of 74.
- Go: `tests/go_uncertain_coverage.rs` (in the gate) reads the C uncertainty header and fails, naming the function, when a function with a `_u` or `_propagate` form has no `U` or `Propagate` form in `go/`; a test case removes one form from a copy and expects the failure. `tools/gen_go_uncertain_docs.py` writes the function table of `docs/go.md` (plain call, `U` call, `Propagate` call for 74 functions); the gate checks it for drift.

- Go: U and Propagate forms (native Go, no cgo) for the first 23 of the 45 in-scope functions that go/ lacked, sorted by C name (`babu_minimum_fluidization_reynolds` to `kta_pressure_gradient`), in `go/uncertain_bed.go` and `go/uncertain_bed_api.go`. Plain calls do not change.
- Go: U and Propagate forms for the other 22 in-scope functions (`mendelson_bubble_velocity` to `wen_yu_voidage_viscous`), in `go/uncertain_more.go` and `go/uncertain_more_api.go`. Go now has U and Propagate forms for every in-scope function with a `_u` or `_propagate` form in the C headers; none is left out. Plain calls do not change.
- Ada: `Clift_Gauvin_Drag_Coefficient`, `Haider_Levenspiel_Drag_Coefficient`, `Morrison_Drag_Coefficient`, `Almedeij_Drag_Coefficient` and `Ceylan_Drag_Coefficient` (package `Drag_Curve`) have a `Measured` overload with the exact gradient, the `near_limit` note and the same value bits as the plain call; tested against `tests/data/uncertain_reference.tsv`.
- Ada: `Dimensionless_Diameter`, `Dimensionless_Velocity`, `Ferguson_Church_Dimensionless_Velocity`, `Stokes_Number` (package `Numbers`), `Ergun_Superficial_Velocity`, `Ergun_Pressure_Gradient`, `Kta_Pressure_Gradient`, `Kozeny_Carman_Pressure_Gradient` (`Fluidization`), `Hadamard_Rybczynski_Factor`, `Hadamard_Rybczynski_Drag_Coefficient` and `Hadamard_Rybczynski_Terminal_Velocity` (`Drag_Simple`) are added, each replayed against the reference files in `tests/data/` and `tests/fixtures/`. The Ganser, Holzer-Sommerfeld, Haider-Levenspiel shape and Tran-Cong coefficients stay under the kinds of `Drag_Law`.
- Python: `wheels.yml` builds a source package (`extra-sdist`, no built C library, not on PyPI yet) and wheels for free-threaded Python 3.14t (`extra-freethreaded-*`); the pyo3 module keeps the C functions and the ctypes layer loads them from it as a last step.
- COBOL: copybook `RMUNCERTAIN` has `-U` entries for the first 44 in-scope double precision functions; they call the C `_propagate` functions with tables by reference and return a gradient and a note (`near_limit` as success). Plain calls do not change. `cobol/tools/gen_uncertain.py` generates the copybook and the check program from `tests/data/uncertain_reference.tsv`; the other 30 functions follow in a continuation task.
- COBOL: `-U` entries for 10 more functions (`bubble_drag_coefficient_tomiyama_clean` to `francis_wall_factor` in ASCII order), generated by `cobol/tools/gen_uncertain.py` and checked against `tests/data/uncertain_reference.tsv`; 20 functions remain.
- COBOL: `-U` entries for 10 more functions (`grace_terminal_velocity` to `munroe_wall_factor` in ASCII order), generated by `cobol/tools/gen_uncertain.py` and checked against `tests/data/uncertain_reference.tsv`; 10 functions remain.
- COBOL: `-U` entries for the last 10 functions (`power_law_drag_coefficient_amu` to `tran_cong_drag_coefficient`); every in-scope double precision function now has one. The test `tests/cobol_uncertain_coverage.rs` reads the C header and fails when a function with an uncertainty form has none in `cobol/`.
- C release: archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 (Linux and Windows, built without fused multiply-add and replayed against the baseline results); the normal archives stay baseline.
- Python, JavaScript, Excel add-in and Excel XLL: the C library functions that these folders lacked are added (13 in Python, JavaScript and the add-in, 14 in the XLL), each with a test against the reference data of `tests/data/` and one invalid input.
- Fortran: the first 44 in-scope double precision functions have a measured form behind the same generic name (`rm_measured(value, std_dev)` inputs, optional `correlation`, `rm_measured_result` with gradient and `note_text`). Plain calls and their result bits are unchanged; the other 30 functions and the single precision forms follow in a continuation task (owner limit of 50 new functions).
- Excel (add-in and XLL): 61 functions have a `_U` form that takes one standard deviation for each input and returns a row of value, std_dev and note (`near_limit` warning as text); a bad std_dev shows `#NUM!`, an unavailable result `#N/A`. Existing formulas do not change. `excel/tools/gen_uncertain.mjs` generates `excel/src/functions_u.ts`; the add-in and XLL tests compare with `tests/data/uncertain_reference.tsv`.
- Gate: the NuGet check writes the `unzip -l` listing once to `target/nuget/list.txt` and tests both entries against it, so `grep -q` no longer closes a pipe early and the gate no longer ends with exit 141. The checks are unchanged.
- R: the existing functions accept S3 `uncertain` objects in scalar positions through the C propagation forms; plain calls are unchanged and no Imports entry is added.
- Add optional measured inputs, analytic uncertainty and full-gradient forms for fifteen Rust sphere drag laws and the Eötvös number. Plain calls retain their signatures and result bits.
- Add `_u` and `_propagate` forms for fifteen more Rust functions: Reynolds, Archimedes and Stokes numbers, the dimensionless diameter and velocity, the packed-bed pressure gradients, the random-bed voidages, the Stokes terminal velocity, the Kawase and Moo-Young terminal velocity and the gravity yield number. Plain calls are unchanged.

## Unreleased

- Go: `tests/go_uncertain_coverage.rs` (in the gate) reads the C uncertainty header and fails, naming the function, when a function with a `_u` or `_propagate` form has no `U` or `Propagate` form in `go/`; a test case removes one form from a copy and expects the failure. `tools/gen_go_uncertain_docs.py` writes the function table of `docs/go.md` (plain call, `U` call, `Propagate` call for 74 functions); the gate checks it for drift.

- Go: U and Propagate forms (native Go, no cgo) for the first 23 of the 45 in-scope functions that go/ lacked, sorted by C name (`babu_minimum_fluidization_reynolds` to `kta_pressure_gradient`), in `go/uncertain_bed.go` and `go/uncertain_bed_api.go`. Plain calls do not change. The other 22 (`mendelson_bubble_velocity` to `wen_yu_voidage_viscous`) follow in a continuation task.
- Tests and docs only: `tests/plain_api_unchanged.rs` pins the plain signatures, the C header and the result bits; `docs/uncertainty-scope.md` lists the functions, limits and seams for uncertain numbers; `benches/plain_calls.rs` times plain calls. No library change.

## 0.1.2 (2026-12-14)

- Rust: Stokes, Oseen and Rouse batch functions accept slices and return each scalar result with identical bits. Length errors leave output unchanged. `batch_kernel()` returns `"scalar"`.
- Rust: with the `simd` feature, ARM64 builds use NEON kernels (`batch_kernel()` returns `"neon"`) with the same result bits. The gate checks them under qemu-aarch64.

## 0.1.1 (2026-12-13)

- Python: `pyrmathfluidparticles` 0.1.1 is on PyPI (2026-12-13). It calls the C library through `ctypes` and uses only the Python standard library. Every test value gives the same bits as the Rust core.
- JavaScript and TypeScript: `@ricemath/fluid-particles` 0.1.1 is on npm (2026-12-12). It runs the WebAssembly module and gives the same bits as the native build.
- Rust: `ricemath-fluid-particles` 0.1.1 is on crates.io (2026-12-08).
- C library: a static and a shared library, with the header `capi/include/ricemath_fluidparticles.h`. Each function exists in `f64` and in `f32`. The static library works without the Rust standard library. You build it from a checkout; it is not in a package registry.
- Perl, MATLAB and Octave, and Excel: you build them from a checkout of this repository; they are not in a package registry.
- Go: a pure Go package `fluidparticles` is in the `go/` folder. It is not released yet, so `go get` does not work. Build it from a checkout, as `docs/go.md` shows.

## 0.1.0 (2026-12-08)

First release of the Rust crate `ricemath-fluid-particles` on crates.io.

- It has 36 functions. They work with `f32` and with `f64`.
- Drag coefficient of a sphere: `stokes_drag_coefficient`, `oseen_drag_coefficient`, `schiller_naumann_drag_coefficient`, `clift_gauvin_drag_coefficient`, `haider_levenspiel_drag_coefficient`, `morrison_drag_coefficient`, `cheng_drag_coefficient`, `khan_richardson_drag_coefficient`, `swamee_ojha_drag_coefficient` and `rouse_drag_coefficient`.
- Drag coefficient of a particle that is not round: `haider_levenspiel_shape_drag_coefficient` and `ganser_drag_coefficient`.
- Dimensionless numbers: `particle_reynolds_number`, `packed_bed_reynolds_number` and `archimedes_number`.
- Terminal velocity: `terminal_reynolds_number`, `terminal_velocity` and `stokes_terminal_velocity`.
- Settling over time: `stokes_relaxation_time`, `stokes_transient_velocity` and `stokes_transient_distance`.
- Hindered settling and bed expansion: `richardson_zaki_exponent`, `garside_al_dibouni_exponent`, `rowe_exponent`, `hindered_settling_velocity` and `expanded_bed_voidage`.
- Packed bed: `ergun_pressure_gradient`, `kta_pressure_gradient`, `kozeny_carman_pressure_gradient` and `ergun_superficial_velocity`.
- Minimum fluidization: `ergun_minimum_fluidization_reynolds`, `wen_yu_minimum_fluidization_reynolds`, `chitester_minimum_fluidization_reynolds` and `grace_minimum_fluidization_reynolds`.
- Choose the drag law with one value: `DragLaw`, `drag_coefficient` and `settling_velocity`.
- A function outside the range of its method returns an error. The crate never extrapolates.
- The crate works without the Rust standard library (`no_std`), does not allocate memory, and gives the same bits on every platform.
- [`docs/validation-report.json`](docs/validation-report.json) gives the largest error of each function and number type.
