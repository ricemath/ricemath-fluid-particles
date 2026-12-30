//! Given the Ada docs, the coverage check and the scope doc, when they are read, then the table of
//! `docs/ada.md` is current, lists each function with both calls, and the exemption list is empty.
use std::fs;
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn run(args: &[&str]) -> std::process::Output {
    Command::new("python3")
        .arg("-I")
        .args(args)
        .output()
        .expect("python3 runs")
}

#[test]
fn generated_table_is_current() {
    if !tool_present("python3", "--version") {
        return;
    }
    let out = run(&["tools/gen_ada_uncertain_docs.py", "--check"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn coverage_check_passes_on_the_repository() {
    if !tool_present("python3", "--version") {
        return;
    }
    let out = run(&["tools/check_ada_coverage.py"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn each_row_has_plain_and_measured_call() {
    let doc = fs::read_to_string("docs/ada.md").expect("docs/ada.md");
    let start = doc.find("<!-- ada-uncertain:start").expect("start");
    let end = doc.find("<!-- ada-uncertain:end").expect("end");
    let rows: Vec<&str> = doc[start..end]
        .lines()
        .filter(|l| l.starts_with("| `"))
        .collect();
    assert_eq!(rows.len(), 74);
    for row in rows {
        assert!(row.contains("_M"), "no measured call: {row}");
        assert_eq!(row.matches(" => ").count() % 2, 0, "{row}");
    }
}

#[test]
fn scope_doc_and_script_both_have_no_exemption() {
    let script = fs::read_to_string("tools/check_ada_coverage.py").expect("script");
    assert!(script.contains("EXEMPT: dict[str, str] = {}"));
    let scope = fs::read_to_string("docs/uncertainty-scope.md").expect("scope");
    assert!(scope.contains("exemption list (`EXEMPT` in that file) is empty"));
}

#[test]
fn changelog_has_an_entry() {
    // CHANGELOG.md is a joined file: ask tools/parts.py for its text.
    let shown = std::process::Command::new("python3")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-I", "tools/parts.py", "--show", "CHANGELOG.md"])
        .output()
        .expect("python3 runs");
    assert!(shown.status.success(), "parts.py --show failed");
    let log = String::from_utf8_lossy(&shown.stdout).into_owned();
    assert!(log.contains("Ada docs: `docs/ada.md` has a table"));
}
