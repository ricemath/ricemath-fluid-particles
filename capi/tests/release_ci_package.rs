//! Checks that `.github/workflows/release-ci.yml` tests the unpacked crate package in each job.
use std::fs;
use std::path::Path;

fn workflow() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(".github/workflows/release-ci.yml")).unwrap_or_default()
}

/// The text of one job: from its `  name:` line to the next job or the end.
fn job<'a>(wf: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    let start = wf.find(&head).map_or(0, |i| i + 1);
    let rest = &wf[start..];
    let after = &rest[head.len() - 1..];
    let end = after
        .match_indices("\n  ")
        .find(|(i, _)| {
            after[i + 3..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic())
        })
        .map_or(rest.len(), |(i, _)| head.len() - 1 + i);
    &rest[..end]
}

#[test]
fn each_job_tests_the_unpacked_package() {
    // Given the workflow, when each of its three jobs is read, then it packs, unpacks and tests.
    let wf = workflow();
    for name in ["native", "musl", "emulated"] {
        let text = job(&wf, name);
        assert!(
            text.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(text.contains("tar -xzf"), "{name}");
        assert!(text.contains("unpacked"), "{name}");
        assert!(
            text.contains("\"$LIB_CRATE\"-"),
            "{name} does not use LIB_CRATE"
        );
    }
    assert!(job(&wf, "native").contains("cargo test --release --config"));
    assert!(job(&wf, "musl").contains("cargo test --release --config"));
    assert!(job(&wf, "emulated").contains("cross test --release --target ${{ matrix.target }}"));
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    // Given the native and Alpine jobs, when read, then each fails unless exactly one .crate file exists.
    let wf = workflow();
    assert!(job(&wf, "native").contains("\"${#crates[@]}\" -ne 1"));
    assert!(job(&wf, "native").contains("expected exactly one .crate file"));
    assert!(job(&wf, "musl").contains("\"$#\" -ne 1"));
    assert!(job(&wf, "musl").contains("expected exactly one .crate file"));
    assert!(job(&wf, "musl").contains("${CARGO_TARGET_DIR:-target}"));
}

#[test]
fn windows_path_goes_through_cygpath() {
    // Given the native job, when read, then the unpack folder is converted with cygpath on Windows.
    let wf = workflow();
    let native = job(&wf, "native");
    assert!(native.contains(
        "if [ \"$RUNNER_OS\" = Windows ]; then pkg_dir=\"$(cygpath -u \"$pkg_dir\")\"; fi"
    ));
}

#[test]
fn emulated_job_uses_the_cross_config() {
    // Given the emulated job, when read, then CROSS_CONFIG names a file that has the two native runners.
    let wf = workflow();
    assert!(job(&wf, "emulated").contains("CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\""));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let cross = fs::read_to_string(root.join(".github/cross.toml")).unwrap_or_default();
    for target in [
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "s390x-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "powerpc64le-unknown-linux-gnu",
    ] {
        assert!(cross.contains(&format!("[target.{target}]")), "{target}");
    }
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let at = cross.find(&format!("[target.{target}]")).unwrap_or(0);
        let table = cross[at..].lines().take(2).collect::<Vec<_>>().join("\n");
        assert!(table.contains("runner = \"native\""), "{target}");
    }
}
