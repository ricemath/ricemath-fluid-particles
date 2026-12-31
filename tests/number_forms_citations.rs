//! Generated forms inherit citations; handwritten functions still need their own entries.

use std::process::Command;

#[test]
fn generated_forms_inherit_citations_without_hiding_handwritten_functions() {
    // Given generated and handwritten forms, when scanned, then only generated files are excluded.
    let script = r#"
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
"#;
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
