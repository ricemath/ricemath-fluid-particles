# Release 0.1.0 owner checklist

Release preparation publishes nothing. The owner performs the first publish and makes the tag.
Before step 1, review the open points below and choose whether the package should hold the fixtures.

1. In `Cargo.toml`, remove `publish = false` after approving the release and package contents.
2. Run `tools/gate.sh`; require exit 0 and the last line `GATE GREEN`.
3. Run `cargo package --offline --locked --list` and review the final file list from a clean checkout.
4. Run `cargo publish --dry-run` and check the packaged crate.
5. Run `cargo publish` for the first release of the name.
6. Tag the published release `v0.1.0`.

## Open points for the owner

The seed's missing implementations and unmet tolerances are resolved: all 36 functions are
implemented, with measured replay results in `docs/validation-report.json`. The remaining items from
`PLAN.md` ("Not measured or not done in the seed") are:

- C8 coefficients have not been checked against their papers or an independent package.
  These are Oseen, Schiller-Naumann, Haider-Levenspiel shape polynomials, Ganser, Richardson-Zaki,
  Garside-Al-Dibouni, Rowe, Wen-Yu (33.7, 0.0408), Chitester (28.7, 0.0494), Grace (27.2, 0.0408).
  Route X there uses numpy of the same form, so it checks the method rather than the coefficients.
  Owner decision before publish: accept this disclosed limitation, or defer publication until source
  papers are checked. No new coefficient verification or owner acceptance is claimed here.
  A paper review must update the spec citation to `read: direct`; coefficient changes need a new
  generator run by the owner (C8).
- No comparison with printed tables or measured settling data.
- Route S of transient velocity is skipped above `t = 50 tau`; route O alone covers those rows.
- MSRV 1.85 is declared and checked by clippy's `incompatible_msrv`, but has no 1.85 toolchain build.
- No CI workflow; adding one is an owner step. No C ABI, WebAssembly or other language binding.
- Speed has not been measured.

## Package contents from this checkout

Command run during preparation: `cargo package --offline --locked --list --allow-dirty`.
The list below is its output. `Cargo.toml.orig` is supplied by Cargo when packaging.
The fixture files are about 0.2 MB; the owner decides whether to retain them in the package.
The final clean-checkout list should be reviewed again after that decision.

`tests/fixtures/` and `tools/` are both included in this package, as listed below.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-db44d21f4b9f4947862a05998a6a8796.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/drag_basic.yaml`
- `spec/drag_curve.yaml`
- `spec/drag_shape.yaml`
- `spec/drag_simple.yaml`
- `spec/fluidization.yaml`
- `spec/hindered.yaml`
- `spec/law.yaml`
- `spec/numbers.yaml`
- `spec/packed_bed.yaml`
- `spec/terminal.yaml`
- `spec/transient.yaml`
- `src/drag_basic.rs`
- `src/drag_curve.rs`
- `src/drag_shape.rs`
- `src/drag_simple.rs`
- `src/error.rs`
- `src/float.rs`
- `src/fluidization.rs`
- `src/hindered.rs`
- `src/law.rs`
- `src/lib.rs`
- `src/numbers.rs`
- `src/packed_bed.rs`
- `src/terminal.rs`
- `src/transient.rs`
- `tests/common/mod.rs`
- `tests/drag_basic.rs`
- `tests/drag_curve.rs`
- `tests/drag_shape.rs`
- `tests/drag_simple.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/fluidization.rs`
- `tests/hindered.rs`
- `tests/law.rs`
- `tests/numbers.rs`
- `tests/packed_bed.rs`
- `tests/replay_guard.rs`
- `tests/terminal.rs`
- `tests/transient.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`

## crates.io package

Gate step `crates.io package: file list and size`, output line: not yet recorded for the final
`include` list (see "Proof" below). The line has the form
`crates.io package: <count> files, archive <bytes> bytes`.

Extra paths of the `include` list in `Cargo.toml` (tuple `EXTRA` of the gate step): none.
The package holds the crate and the tests of its functions, not the tests of the repository
(owner decision 2026-12-07). The tests of the crate read only files under `tests/`.

Files left out with a `!` entry at the end of `include`, and why:

- `tests/sverif.rs`: uses `include_str!` on `PLAN.md`, `docs/`, `spec/`, the Go and Python tests and
  the nested packages `capi/` and `wasm/` (`cargo package` never packs a nested package).
- `tests/doc_examples.rs`: reads `docs/guide/` and checks README links to repository files.
- `tests/fn_docs.rs`: runs `tools/lint/check_fn_docs.py`.
- `tests/lint_standard.rs`: reads `tools/lint/ruff.toml` and runs `tools/lint/check_lints.py` on the
  `[workspace]` tables, which the `Cargo.toml` rewritten by `cargo package` does not have.
- `examples/validation_report.rs`: uses `include_str!` on `docs/validation-report.json`.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-fluid-particles`, Settings, Trusted Publishing: add repository
   `ricemath/ricemath-fluid-particles-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository Settings, Environments: add the environment `crates-io` with required reviewers.
3. Later versions: set `version` in `Cargo.toml`, merge, push the tag `v<version>`. The workflow
   `.github/workflows/release.yml` runs the gate, checks the tag and publishes only a version that is
   not on crates.io.

Proof (run once, not a gate step):

- `cargo package --allow-dirty --offline`, last line:
  `Finished dev profile [unoptimized + debuginfo] target(s) in 0.22s`
- `cargo test --offline` in a copy of `package/ricemath-fluid-particles-0.1.0/` outside the
  repository, last line: `warning: build failed, waiting for other jobs to finish...` (FAIL).
  - `tests/sverif.rs` does not compile: it uses `include_str!` on `capi/tests/replay.rs`,
    `wasm/tests/replay.mjs` and `wasm/examples/fixture_results.rs`. `capi/` and `wasm/` are separate
    packages, and `cargo package` never packs files of a nested package, so no `include` entry helps.
  - `tests/lint_standard.rs` fails (2 tests): `cargo package` writes a normalized `Cargo.toml` with no
    `[workspace]` tables, and `tools/lint/check_lints.py` then reports a lint standard mismatch.
  - Every other test target and the doc tests pass in the copy.
  - The fix needs a change of `tests/sverif.rs` and `tests/lint_standard.rs`, which this row may not
    make. Open point for the owner.
