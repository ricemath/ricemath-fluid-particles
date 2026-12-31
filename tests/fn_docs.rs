//! Given/When/Then regression checks for the public-function documentation lint.

use std::io::Write;
use std::process::{Command, Stdio};

fn check(source: &str) -> Option<std::process::Output> {
    let mut child = match Command::new("python3")
        .args([
            "-I",
            "-c",
            "import pathlib, runpy, sys; ns = runpy.run_path(sys.argv[1]); faults = ns['check_source'](pathlib.Path('src/example.rs'), sys.stdin.read()); print(*faults, sep=chr(10)); sys.exit(bool(faults))",
            concat!(env!("CARGO_MANIFEST_DIR"), "/tools/lint/check_fn_docs.py"),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return None;
        }
    };
    child
        .stdin
        .take()
        .expect("stdin exists")
        .write_all(source.as_bytes())
        .expect("source written");
    Some(child.wait_with_output().expect("checker finishes"))
}

macro_rules! check {
    ($source:expr $(,)?) => {
        match check($source) {
            Some(output) => output,
            None => return,
        }
    };
}

#[test]
fn given_missing_sections_when_checked_then_report_function_line_and_sections() {
    let output = check!("/// Summary.\npub fn missing() -> Result<(), Error> { Ok(()) }\n");
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8(output.stdout).expect("UTF-8 diagnostics");
    assert!(text.contains("src/example.rs:2"), "{text}");
    for section in ["# Usage", "# Examples", "# See also", "# Errors"] {
        assert!(text.contains(section), "{text}");
    }
}

#[test]
fn given_documented_functions_when_checked_then_only_result_needs_errors() {
    let docs =
        "/// # Usage\n/// Call it.\n/// # Examples\n/// Example.\n/// # See also\n/// Related.\n";
    let output = check!(&format!("{docs}#[inline]\npub fn plain() -> f64 {{ 0.0 }}"));
    assert!(output.status.success(), "{output:?}");
    let output = check!(&format!(
        "{docs}#[cfg_attr(feature = \"std\", inline)]\n#[must_use]\npub const fn callback<F: Fn() -> Result<(), Error>>(f: F) -> bool {{ true }}"
    ));
    assert!(output.status.success(), "{output:?}");
    let signature = "pub fn fallible<T>(\n value: T,\n) -> core::result::Result<T, Error>\nwhere T: Copy { Ok(value) }";
    let output = check!(&format!("{docs}{signature}"));
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8(output.stdout).expect("UTF-8 diagnostics");
    assert!(text.contains("missing # Errors"), "{text}");
    let output = check!(&format!(
        "{docs}/// # Errors\n/// Invalid input.\n{signature}"
    ));
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_non_items_and_detached_docs_when_checked_then_only_real_items_count() {
    let output = check!(
        r##"
// pub fn comment() -> Result<(), Error> {}
/* outer /* nested */ pub fn comment() {} */
const TEXT: &str = r#"pub fn string() {}"#;
const BYTES: &[u8] = br#"quote: " pub fn raw_bytes() {}"#;
pub(crate) fn internal() {}
fn private() {}
"##,
    );
    assert!(output.status.success(), "{output:?}");
    let output = check!(
        "/// # Usage\n/// # Examples\n/// # See also\nconst X: u8 = 0;\npub fn detached() {}\n",
    );
    assert_eq!(output.status.code(), Some(1));
    let output = check!(
        "/// ```rust\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn fenced() {}\n",
    );
    assert_eq!(output.status.code(), Some(1));
    let output = check!(
        "///     # Usage\n///     # Examples\n///     # See also\npub fn indented_code() {}\n",
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn given_crate_when_checked_then_all_public_functions_pass() {
    let output = match Command::new("python3")
        .args([
            "-I",
            concat!(env!("CARGO_MANIFEST_DIR"), "/tools/lint/check_fn_docs.py"),
        ])
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_generated_forms_when_audited_then_handwritten_forms_still_need_docs() {
    let script = r"
import pathlib
import runpy
import tempfile

source = pathlib.Path('tools/lint/check_fn_docs.py').read_text()
with tempfile.TemporaryDirectory(dir='target') as directory:
    root = pathlib.Path(directory)
    (root / 'tools/lint').mkdir(parents=True)
    (root / 'src/generated/nested').mkdir(parents=True)
    tool = root / 'tools/lint/check_fn_docs.py'
    tool.write_text(source)
    (root / 'src/generated/forms.rs').write_text('pub fn auto_ratio() {}\n')
    (root / 'src/generated/nested/forms.rs').write_text('pub fn nested_f32() {}\n')
    main = runpy.run_path(str(tool))['main']
    assert main() == 0
    (root / 'src/manual.rs').write_text('pub fn manual_ratio() {}\n')
    assert main() == 1
";
    // Given generated forms, when audited, then only handwritten functions require their own docs.
    let output = Command::new("python3")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-I", "-c", script])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn generated_forms_inherit_citations_without_hiding_handwritten_functions() {
    // Given generated and handwritten forms, when scanned, then only generated files are excluded.
    let script = r"
import pathlib
import runpy
import tempfile

scan = runpy.run_path('tools/bibliography.py')['public_functions']
with tempfile.TemporaryDirectory(dir='target') as directory:
    root = pathlib.Path(directory)
    (root / 'src/generated/nested').mkdir(parents=True)
    (root / 'src/plain.rs').write_text(
        'pub fn plain() {}\npub fn manual_f32() {}\npub fn manual_ratio() {}\n'
    )
    (root / 'src/generated/forms.rs').write_text(
        'pub fn plain_f32() {}\npub fn plain_ratio() {}\n'
    )
    (root / 'src/generated/nested/forms.rs').write_text('pub fn nested_ratio() {}\n')
    assert set(scan(root)) == {'plain', 'manual_f32', 'manual_ratio'}, scan(root)
";
    let output = Command::new("python3")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-I", "-c", script])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

#[test]
fn generated_exports_follow_plain_pages_but_manual_forms_need_sections() {
    // Given generated and manual exports, when pages are checked, then only generated forms inherit sections.
    let script = r"
import pathlib
import runpy
import tempfile

check = runpy.run_path('tools/check_pages.py')['run']
with tempfile.TemporaryDirectory(dir='target') as directory:
    root = pathlib.Path(directory)
    (root / 'src/generated/nested').mkdir(parents=True)
    (root / 'docs/pages').mkdir(parents=True)
    (root / 'src/lib.rs').write_text(
        'pub use plain::{auto_ratio, auto_f32, manual_ratio, manual_f32};\n'
    )
    (root / 'src/generated/forms.rs').write_text('pub fn auto_ratio() {}\n')
    (root / 'src/generated/nested/forms.rs').write_text('pub fn auto_f32() {}\n')
    (root / 'docs/pages/functions.md').write_text('')
    faults = check(root)
    assert not any('auto_ratio' in f or 'auto_f32' in f for f in faults), faults
    assert any('no ### header for manual_ratio' in f for f in faults), faults
    assert any('no ### header for manual_f32' in f for f in faults), faults
";
    let output = Command::new("python3")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-I", "-c", script])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}
