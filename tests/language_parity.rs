//! Regression coverage for independent language gap registers.

use std::path::Path;
use std::process::Command;

// Given gap lists in temporary trees, when the checker self-test runs, then updates only
// shrink grouped or single-name lines, preserve other bytes, reject invalid registers,
// and merge independent language edits without a conflict.
#[test]
fn language_gap_files_shrink_and_merge_independently() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/check_language_functions.py");
    if !script.is_file() {
        assert!(!root.join(".git").exists(), "language checker is missing");
        return;
    }
    let output = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg("--self-test")
        .current_dir(root)
        .output()
        .expect("Python runs the language gap regression checks");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
