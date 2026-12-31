//! Generated number forms share the documentation and language coverage of the plain function.

use std::process::Command;

/// Repository checks need their source files and a working Python interpreter.
fn has_repository_python(source: &str) -> bool {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    root.join(source).is_file()
        && Command::new("python3")
            .arg("-V")
            .output()
            .is_ok_and(|output| output.status.success())
}

#[test]
fn public_page_reader_skips_only_declared_generated_forms() {
    if !has_repository_python("tools/check_pages.py") {
        return;
    }
    // Given generated forms, when a page reader runs, then handwritten names still require pages.
    let script = r"
import importlib.util
import pathlib
import tempfile
spec = importlib.util.spec_from_file_location('check_pages', 'tools/check_pages.py')
pages = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pages)
with tempfile.TemporaryDirectory() as folder:
    root = pathlib.Path(folder)
    generated = root / 'src/generated'
    generated.mkdir(parents=True)
    (generated / 'sample.rs').write_text(
        'pub fn sample_ratio(x: impl ExactNumber) {}\n'
        'pub fn sample_f32(x: f32) {}\n', encoding='utf-8')
    lib = 'pub use sample::{sample, sample_ratio, sample_f32, handwritten_ratio, handwritten_f32};'
    assert pages.public_functions(lib, root) == [
        'sample', 'handwritten_ratio', 'handwritten_f32']
";
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run the page reader regression");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn r_documentation_matches_its_generator() {
    if !has_repository_python("r/tools/gen.py") {
        return;
    }
    // Given the Rust exports, when the R generator checks its pages, then no file is stale.
    let output = Command::new("python3")
        .args(["-I", "r/tools/gen.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("check the R generated files");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
