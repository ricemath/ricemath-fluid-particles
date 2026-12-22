//! Given/When/Then checks of the fixed lint standard and its rejection self-test.

use std::process::Command;

#[test]
fn given_ruff_standard_when_compared_with_packet_then_no_package_exceptions() {
    let expected = concat!(
        "line-length = 100\n\n",
        "[lint]\n",
        "select = [\"ALL\"]\n",
        "ignore = [\"D203\", \"D213\", \"COM812\", \"ISC001\", \"N802\", ",
        "\"N803\", \"N806\", \"PLR2004\", \"CPY001\", \"INP001\", \"S101\", \"T201\"]\n",
    );
    assert_eq!(include_str!("../tools/lint/ruff.toml"), expected);
}

fn run_checker(arguments: &[&str]) {
    let output = match Command::new("python3")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-I", "tools/lint/check_lints.py"])
        .args(arguments)
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

#[test]
fn given_repository_when_checked_then_configs_and_baselines_match() {
    run_checker(&[]);
}

#[test]
fn given_self_test_when_mutated_then_lint_weakening_is_rejected() {
    run_checker(&["--self-test"]);
}
