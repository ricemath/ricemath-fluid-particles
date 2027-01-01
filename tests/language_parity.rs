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

// Given the last eleven language gaps, when the generated registers are read, then every
// target is bound or has a specific technical exclusion and none remains in a gap list.
#[test]
fn last_motion_and_version_gaps_are_resolved() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/language_gaps").is_dir() {
        println!("SKIPPED: language registers are absent from the packaged crate");
        return;
    }
    let coverage = std::fs::read_to_string(root.join("docs/language-coverage.md"))
        .expect("language coverage table");
    for language in ["excel", "excel-xll", "fortran", "java", "matlab"] {
        let gaps =
            std::fs::read_to_string(root.join(format!("tools/language_gaps/{language}.txt")))
                .unwrap_or_default();
        for name in ["basset_history_force", "particle_trajectory_step"] {
            assert!(
                !gaps.split_whitespace().any(|gap| gap == name),
                "{language}: {name} still in the gap register"
            );
            if language.starts_with("excel") {
                assert!(coverage.contains(&format!("| {language} | {name} |")));
            }
        }
        if language == "excel-xll" {
            assert!(!gaps.split_whitespace().any(|gap| gap == "version"));
        }
    }
}
