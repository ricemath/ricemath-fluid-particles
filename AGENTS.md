# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, design points C1 to C11, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: mpmath, numpy, scipy and the documentation of the
   Python package `fluids` for the oracle; no text source was read for the formulas). To add a source:
   check its licence, then add a row to `PROVENANCE.md` first.
2. **Source denylist. Do not read, download, run or copy:** Numerical Recipes (any edition, book code or
   text), GSL and any other GPL or LGPL code.
   Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
   Write "the formula is published in ..."; never write that a paper makes a work public domain.
   A function whose only named source is a paid standard stays in `docs/missing-citations.txt` with the reason "only a paid standard; closed by the owner's decision of 2026-12-25", with a comment of the same words beside its code; do not extend it.
3. No upstream code is ported. Write the Rust code new from the mathematics in the spec and the stub doc.
   The plan names the Python package `fluids` (MIT) as a source: its functions were CALLED for route X
   values; its source was not read, and a row does not read it or write `fluids` code from memory.
4. Dependencies of the library: `libm` only. No other dependency, no dev-dependency and no other
   ricemath crate without the owner's approval. Tests may call `libm`.
   Owner exception 2026-12-25: the library may also depend on the shared number crate (alias `num_core`): the checked copy in `vendor/generated/num-core/`, written only by the factory import step, with `[patch.crates-io]` until version 0.1.3 is published, then its registry version. No other dependency.
5. Code and comments name no build box, no person other than the copyright holder and the authors of
   cited sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from the definitions in
   `tools/oracle/formulas.py` and `tools/oracle/mirror.py`. Never type a fixture value.
2. Rows may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture looks wrong, or a
   tolerance cannot be met with a correct method, report it in the commit message as `PLAN.md` ("Fixture
   rule for the rows") says. Do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Routes O and S (mpmath at 70 digits) and route X
   (`fluids`, numpy and scipy in float64) share no code with the crate. Route P is defined in the helpers
   of `tests/common/` and in the test files.
5. The fixture header names the generator, its version, the Python, mpmath, numpy, scipy and `fluids`
   versions, the date and the precision. The tolerance of each row is in the row; the rules are in the
   header and in the helper docs of `tests/common/`.
6. The generator needs mpmath, numpy, scipy and `fluids`. The gate does not run it and needs none of them.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<module>.rs`) and edits its own spec file (`spec/<module>.yaml`). It adds nothing to
   `src/lib.rs`, `src/float.rs`, `src/error.rs`, `src/numbers.rs`, `src/drag_basic.rs`, `tests/common/`,
   `tools/`, `README.md`, `PLAN.md` or `Cargo.toml`. It may call the crate-internal helpers of those files
   and the functions of the modules that its row depends on.
2. The stub module doc gives the signatures and the method to write. Keep them exactly.
3. When the functions of a spec exist, set `status: implemented` in it. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no
   `todo!()`, no `unimplemented!()`, no allocation in `src/`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary or the WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `#![forbid(unsafe_code)]`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in
   the repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the
   row that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section in
   `docs/methods/<module>.md` (or a line in `docs/missing-citations.txt` that says why it is a gap). The form is in
   `docs/bibliography/README.md`; `python3 -I tools/bibliography.py --write` makes the generated files and
   `--check` (in the gate) finds a missing entry. This rule lets a row edit those files.
9. Unit tests inside `src/` also run in the no_std mode: they use the `Float` trait or `libm`, not the
   float methods of `std`. Test files in `tests/` may use `std`.

SIMD exception: the off-by-default `simd` feature permits documented unsafe intrinsics only in `src/simd/`, with one exception on `mod simd` in `src/lib.rs`.

## 4. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, table, DOI or locator that you did not read. A missing
   locator is written `missing`. In the seed every citation is `read: none`: no paper or book was on the
   machine of the seed session; the formulas are the commonly quoted forms (`PLAN.md`, design point C8).

## 5. Lint standard v1

This crate follows lint standard v1 (`tools/lint/`); new code passes it, and no row weakens `tools/lint/`
or the lint tables.

1. The lint tables of `Cargo.toml`, `.cargo/config.toml` and the files of `tools/lint/` are fixed;
   `tools/lint/check_lints.py` (in the gate, with `--self-test`) checks them.
2. No `allow` lint attribute. Where a lint must be switched off, write
   `#[expect(<lint>, reason = "...")]` on the smallest item and add one to the count of that file in
   `tools/lint/baseline.txt`; a row that does this says why in its commit message. Prefer code that
   passes the lint.
3. No `noqa` comment in Python. `ruff` runs with `tools/lint/ruff-baseline.toml` over `tools/` and
   `tests/`.

## 6. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing. All transcendental math
   goes through `libm` (through the `Float` trait), so results are bit-identical on every platform.
3. Every public function has a spec in `spec/` with the routes O, X and P, all three tested through
   `tests/common/` and the test file of the spec.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked` and needs only cargo and python3 (standard library); ruff is used when it is installed.
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's
   tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The MATLAB/Octave functions (`ricemath.fluidparticles`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.
8. The Perl dist `perl/` (Math::RiceMath::FluidParticles) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.

9. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `FLUIDPARTICLES`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

10. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

11. Ada rows edit only `ada/`; this foundation row also edits this file and `tools/gate.sh`. Keep the Ada gate steps.
    The library has no Alire dependency. Tests use AUnit. Build with `ADA_BUILD_ROOT` under `target/ada`.
    Float units use `SPARK_Mode => Off` with a one-line reason; other library units use `On`.
    Lint exceptions use `pragma Annotate (GNATcheck, Exempt_On, "<rule>", "<reason>");` and matching `Exempt_Off` on the smallest scope.
    Recursion needs that reason. Each subprogram has at most 80 lines.

12. Java binding rows edit `java/`, `tools/gate.sh` and the user pages with their page checker.
    Use Java 22 FFM with no third-party package. Tests are plain Java programs, each under one
    minute. Keep `javac -Xlint:all -Werror` and `javadoc -Xdoclint:all` warning-free.
    Each call has a confined arena; callback exceptions return to Java after the C call.

12. Fortran rows edit only `fortran/` (this foundation row also edits this file, `PLAN.md`, `tools/gate.sh`, `tools/check_pages.py` and the Languages line of the user pages). The package is an `iso_c_binding` module over `capi/` with `fpm` and no other dependency. Keep the Fortran steps of `tools/gate.sh` green. Link the C library; do not copy its code.

13. Kotlin, PHP, Swift and Visual Basic: `kotlin/`, `php/`, `swift/` and `vb/` each have a package, tests, a page and their own `gate.sh`; a task of one language changes only its folder and its generator in `tools/`.

## 7. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, design points, routes, rows, later work |
| `src/float.rs`, `src/error.rs` | The float trait, the error type and the input checks (seed; rows do not edit) |
| `src/numbers.rs`, `src/drag_basic.rs` | The dimensionless numbers and the laws of Stokes, Oseen and Schiller-Naumann (seed) |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures and method |
| `tests/common/` | Fixture reader and replay helper (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The oracle formulas (mpmath), the float mirror (numpy) and the fixture generator |
| `tools/lint/` | Lint standard v1: configuration files, baselines and `check_lints.py` |
| `spec/` | One spec per function module |
| `docs/` | Generated reports (made by rows) |

## C library error details
The last argument of each fallible C function is a caller-owned detail pointer; null is allowed.
`rm_fluidparticles_error_kind`, `rm_fluidparticles_error_kind_name` and `rm_fluidparticles_version` have no detail argument.
Use compact `Fault` results and call `finish` after panic handling to write the whole detail once without reading it.
The order is null checks, core call, output on success, detail write, then return; success clears the detail.
The code gives the C argument position; `field` gives the core name even if absent from the C arguments.
Keep no stored error state; use one separate detail struct for each call in progress.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.

In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal. A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
