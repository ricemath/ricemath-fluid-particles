//! Checks `docs/uncertainty-scope.md` against the public functions of `src/`.
//! The document is made by `python3 -I tools/oracle/gen_uncertainty_scope.py`.

use std::collections::BTreeSet;
use std::path::PathBuf;

/// The names of the public functions at the top level of each `src/*.rs` file.
fn public_functions() -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut files: Vec<PathBuf> = std::fs::read_dir("src")
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .collect();
    files.sort();
    for file in files {
        for line in std::fs::read_to_string(file).unwrap().lines() {
            let rest = line
                .strip_prefix("pub const fn ")
                .or_else(|| line.strip_prefix("pub fn "));
            if let Some(rest) = rest {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                names.insert(name);
            }
        }
    }
    names
}

#[test]
fn each_public_function_is_in_the_scope_table() {
    // Given the document, when compared with src/, then each function has a row that says
    // in scope, or not in scope with a reason.
    let doc = std::fs::read_to_string("docs/uncertainty-scope.md").unwrap();
    let functions = public_functions();
    assert!(functions.len() >= 70);
    for name in &functions {
        let prefix = format!("| `{name}` | ");
        let row = doc
            .lines()
            .find(|l| {
                l.starts_with(&prefix)
                    && (l.contains("| in scope |") || l.contains("| not in scope |"))
            })
            .unwrap_or_else(|| panic!("no scope row for {name}"));
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        assert!(cells.len() >= 6, "row of {name} is short");
        assert!(
            !cells[4].is_empty(),
            "row of {name} has no limits or reason"
        );
    }
}

#[test]
fn the_table_names_no_function_that_is_gone() {
    // Given the scope table, when compared with src/, then it names only existing functions.
    let doc = std::fs::read_to_string("docs/uncertainty-scope.md").unwrap();
    let functions = public_functions();
    for line in doc.lines() {
        if line.contains("| in scope |") || line.contains("| not in scope |") {
            let name = line.split('`').nth(1).unwrap();
            assert!(functions.contains(name), "{name} is not a public function");
        }
    }
}

#[test]
fn the_seam_table_has_a_verdict_for_each_seam() {
    // Given the seam table, when read, then each row ends with corner or jump.
    let doc = std::fs::read_to_string("docs/uncertainty-scope.md").unwrap();
    let rows: Vec<&str> = doc.lines().filter(|l| l.contains("`src/")).collect();
    assert!(rows.len() >= 10);
    for row in rows {
        assert!(
            row.ends_with("| corner |") || row.ends_with("| jump |"),
            "{row}"
        );
    }
}
