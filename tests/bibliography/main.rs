//! Given/When/Then tests of `tools/bibliography.py --check`, each on a small sample tree.
//! Each test builds its own folder under the target folder and runs in well under a second.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SRC: &str = "/// Alpha.\npub fn alpha<T>(x: T) -> T {\n    x\n}\n\n/// Beta.\npub fn beta<T>(x: T) -> T {\n    x\n}\n";
const WORKS: &str = "[smith2000]\nkind = \"paper\"\nauthors = [\"Smith, A.\"]\ntitle = \"A title\"\nyear = 2000\nchecked = \"no\"\n";
const FUNCS: &str = "[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/a.md#alpha\"\nrefs = [{ work = \"smith2000\", locator = \"missing\", read = \"none\", role = \"formula\" }]\n\n[\"beta\"]\nkind = \"definition\"\nmethod = \"docs/methods/a.md#beta\"\n";
const METHODS: &str = "# a\n\n## alpha\n\nSteps.\n\n## beta\n\n**Definition.** beta is x.\n";

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    fs::write(path, text).expect("write");
}

fn sample(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("bib-{name}"));
    let _ = fs::remove_dir_all(&root);
    write(&root, "src/a.rs", SRC);
    write(&root, "docs/bibliography/works.toml", WORKS);
    write(&root, "docs/bibliography/functions.toml", FUNCS);
    write(&root, "docs/methods/a.md", METHODS);
    write(&root, "docs/missing-citations.txt", "alpha\tnot read\n");
    write(&root, "docs/bibliography/first-gaps.txt", "alpha\n");
    root
}

fn run(root: &Path, mode: &str) -> (bool, String) {
    let out = Command::new("python3")
        .args([
            "-I",
            concat!(env!("CARGO_MANIFEST_DIR"), "/tools/bibliography.py"),
            mode,
            "--root",
        ])
        .arg(root)
        .output()
        .expect("python3 runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn good(name: &str) -> PathBuf {
    let root = sample(name);
    assert!(run(&root, "--write").0);
    let (ok, err) = run(&root, "--check");
    assert!(ok, "{err}");
    root
}

fn fails(root: &Path, words: &[&str]) {
    let (ok, err) = run(root, "--check");
    assert!(!ok, "the check should fail");
    for w in words {
        assert!(err.contains(w), "{w} not in: {err}");
    }
}

#[test]
fn given_a_clean_sample_when_checked_then_it_passes_and_rustdoc_has_references() {
    let root = good("clean");
    let src = fs::read_to_string(root.join("src/a.rs")).expect("src");
    assert!(src.contains("/// # References"));
    assert!(src.contains("Gap: not read."));
}

#[test]
fn given_a_new_public_function_with_no_entry_when_checked_then_it_names_the_function() {
    let root = good("noentry");
    write(&root, "src/a.rs", &format!("{SRC}\npub fn gamma() {{}}\n"));
    fails(&root, &["gamma: no entry"]);
}

#[test]
fn given_a_gap_function_missing_from_the_gap_list_when_checked_then_it_fails() {
    let root = good("notlisted");
    write(&root, "docs/missing-citations.txt", "");
    fails(&root, &["alpha: is not complete"]);
}

#[test]
fn given_a_gap_name_not_in_first_gaps_when_checked_then_it_fails() {
    let root = good("notfirst");
    write(&root, "docs/bibliography/first-gaps.txt", "");
    fails(
        &root,
        &["alpha: is in missing-citations.txt but not in first-gaps.txt"],
    );
}

#[test]
fn given_a_complete_function_in_the_gap_list_when_checked_then_it_fails() {
    let root = good("completegap");
    write(&root, "docs/missing-citations.txt", "alpha\tx\nbeta\tx\n");
    write(&root, "docs/bibliography/first-gaps.txt", "alpha\nbeta\n");
    fails(
        &root,
        &["beta: is complete but is in missing-citations.txt"],
    );
}

#[test]
fn given_a_gap_name_not_in_src_when_checked_then_it_fails() {
    let root = good("nosrc");
    write(&root, "docs/missing-citations.txt", "alpha\tx\nzeta\tx\n");
    write(&root, "docs/bibliography/first-gaps.txt", "alpha\nzeta\n");
    fails(
        &root,
        &["zeta: is in missing-citations.txt but does not exist in src/"],
    );
}

#[test]
fn given_a_ref_to_an_unknown_work_when_checked_then_it_fails() {
    let root = good("nowork");
    write(
        &root,
        "docs/bibliography/functions.toml",
        &FUNCS.replace("smith2000", "nobody1999"),
    );
    fails(&root, &["nobody1999"]);
}

#[test]
fn given_a_via_ref_without_a_via_work_when_checked_then_it_fails() {
    let root = good("novia");
    let funcs = FUNCS.replace(
        "locator = \"missing\", read = \"none\"",
        "locator = \"p. 1\", read = \"via\"",
    );
    write(&root, "docs/bibliography/functions.toml", &funcs);
    fails(&root, &["read via needs `via`"]);
}

#[test]
fn given_a_direct_ref_without_a_locator_when_checked_then_it_fails() {
    let root = good("noloc");
    let funcs = FUNCS.replace("read = \"none\"", "read = \"direct\"");
    write(&root, "docs/bibliography/functions.toml", &funcs);
    fails(&root, &["needs a locator"]);
}

#[test]
fn given_a_missing_heading_when_checked_then_it_fails() {
    let root = good("nohead");
    write(&root, "docs/methods/a.md", "# a\n\n## alpha\n\nSteps.\n");
    fails(&root, &["beta: method must be docs/methods"]);
}

#[test]
fn given_a_hand_edited_generated_file_when_checked_then_it_is_written_again() {
    let root = good("handedit");
    write(&root, "docs/bibliography/works.bib", "edited\n");
    let (ok, err) = run(&root, "--check");
    assert!(ok, "{err}");
    let bib = fs::read_to_string(root.join("docs/bibliography/works.bib")).expect("bib");
    assert!(bib.contains("smith2000"), "{bib}");
}

#[test]
fn given_a_spec_that_reads_more_than_the_register_when_checked_then_it_fails() {
    let root = good("spec");
    write(
        &root,
        "spec/a.yaml",
        "citations:\n  - source: \"Smith\"\n    work: smith2000\n    locator: \"p. 1\"\n    read: direct\n",
    );
    fails(
        &root,
        &["read direct for smith2000, but the register says none"],
    );
}
