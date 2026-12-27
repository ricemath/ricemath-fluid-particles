//! Given a Linux build of the C library, when it is linked, then its SONAME is the short name,
//! and a program linked with the full path of the file needs only the short name.
#![cfg(target_os = "linux")]
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

const SHORT: &str = "libricemath_fluid_particles_capi.so";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn target_dir() -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => root().join(dir),
        None => root().join("target"),
    }
}

/// Builds the package itself, so that an old file in the target folder is not used.
fn built_library() -> PathBuf {
    let status = Command::new(env!("CARGO"))
        .current_dir(root())
        .args(["build", "--offline", "-p", "ricemath-fluid-particles-capi"])
        .status()
        .ok();
    assert!(
        status.is_some_and(|s| s.success()),
        "cargo build of the C library failed"
    );
    let file = target_dir().join("debug").join(SHORT);
    assert!(file.is_file(), "missing {}", file.display());
    file
}

/// The text of `readelf -d` for `file`.
fn dynamic_section(file: &Path) -> String {
    let out = Command::new("readelf").arg("-d").arg(file).output().ok();
    let text = out
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
    assert!(text.is_some(), "readelf failed on {}", file.display());
    text.unwrap_or_default()
}

/// The names between brackets on the lines that contain `label`.
fn bracketed(text: &str, label: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.contains(label))
        .filter_map(|l| l.split('[').nth(1)?.split(']').next().map(str::to_owned))
        .collect()
}

#[test]
fn soname_is_the_short_name() {
    let file = built_library();
    let names = bracketed(&dynamic_section(&file), "Library soname:");
    assert_eq!(
        names,
        vec![SHORT.to_owned()],
        "SONAME of {}",
        file.display()
    );
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() {
    if !tool_present("cc", "--version") || !tool_present("readelf", "--version") {
        return;
    }
    let file = built_library();
    let dir = target_dir().join("soname-test");
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("test folder: {e}"));
    let source = dir.join("main.c");
    std::fs::write(&source, "int main(void) { return 0; }\n")
        .unwrap_or_else(|e| panic!("source: {e}"));
    let program = dir.join("linked-by-path");
    // The program uses no symbol of the library, so --no-as-needed keeps the NEEDED entry.
    let status = Command::new("cc")
        .arg(&source)
        .arg("-Wl,--no-as-needed")
        .arg(&file)
        .arg("-Wl,--as-needed")
        .arg("-o")
        .arg(&program)
        .status()
        .ok();
    assert!(
        status.is_some_and(|s| s.success()),
        "link by full path failed"
    );
    let needed = bracketed(&dynamic_section(&program), "Shared library:");
    assert!(needed.iter().any(|n| n == SHORT), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "a NEEDED entry names a folder: {needed:?}"
    );
}
