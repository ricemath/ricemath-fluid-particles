//! The review gate scope keeps its own rules: the self-test of `tools/gate_scope.py` must pass on
//! `tools/gate.sh`. The test passes with a message when python3 or the program is not there,
//! because the crate package has no `tools/` folder.
use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate_scope.py");
    if !script.exists() {
        eprintln!("gate_scope self-test skipped: tools/gate_scope.py is not in this package");
        return;
    }
    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("gate_scope self-test skipped: python3 is not installed");
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn gate_scope_change_rules() {
    // Given representative changed paths, when review scope is chosen, then only their
    // languages and dependencies run; unknown and core paths retain the whole gate.
    let root = env!("CARGO_MANIFEST_DIR");
    if !Path::new(root).join("tools/gate_scope.py").exists()
        || Command::new("python3").arg("--version").output().is_err()
    {
        return;
    }
    let out = Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"
import runpy
scope = runpy.run_path('tools/gate_scope.py')
kept = scope['kept']
for paths, want in (
    (['php/src/a.php', 'tools/gate.d/25-php.sh'], {'php'}),
    (['tools/language_gaps/go.txt'], {'go'}),
    (['tools/lint/ruff-python.toml'], {'python'}),
    (['tests/gate_scope.rs'], {'rust'}),
    (['README.md', 'AGENTS.md', 'docs/precision-policy.md'], set()),
    (['src/lib.rs'], None),
    (['capi/src/lib.rs'], None),
    (['tools/gate.d/10-basics.sh'], None),
    (['unknown.file'], None),
):
    assert kept(paths) == want, (paths, kept(paths), want)
"#,
        ])
        .current_dir(root)
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "gate scope change rules failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
