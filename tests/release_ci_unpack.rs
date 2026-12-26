//! Given the unpacked crate folder of `release-ci.yml`, when the script lines that copy the number crate
//! run with sh, then the copy arrives in the one crate folder and no folder name holds a star.
#![cfg(test)]
#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const CRATE: &str = "ricemath-fluid-particles";

/// The script lines that the three jobs of `release-ci.yml` run after the unpack step (the Alpine
/// job sets `pkg_dir` first). They must stay identical to the workflow text, which the test checks.
const SCRIPT: &str = r#"set -- "$pkg_dir"/"$LIB_CRATE"-*
if [ "$#" -ne 1 ] || [ ! -f "$1/Cargo.toml" ]; then echo "expected exactly one unpacked crate folder with Cargo.toml"; exit 1; fi
crate_dir="$1"
mkdir -p "$crate_dir"/vendor/generated
cp -R vendor/generated/num-core "$crate_dir"/vendor/generated/
"#;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rm-ci-unpack-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Builds a work folder with the number crate in `vendor/generated/num-core` and the given unpacked
/// folders under `pkg/`; each folder gets a `Cargo.toml` when `with_manifest` is true.
fn setup(name: &str, folders: &[&str], with_manifest: bool) -> (PathBuf, PathBuf) {
    let work = scratch(name);
    let core = work.join("vendor/generated/num-core");
    fs::create_dir_all(&core).unwrap();
    fs::write(
        core.join("Cargo.toml"),
        "[package]\nname = \"ricemath-core\"\n",
    )
    .unwrap();
    let pkg = work.join("pkg");
    for f in folders {
        let dir = pkg.join(f);
        fs::create_dir_all(&dir).unwrap();
        if with_manifest {
            fs::write(dir.join("Cargo.toml"), "[package]\n").unwrap();
        }
    }
    (work, pkg)
}

fn run_script(work: &Path, pkg: &Path) -> bool {
    let status = Command::new("sh")
        .arg("-eu")
        .arg("-c")
        .arg(SCRIPT)
        .current_dir(work)
        .env("pkg_dir", pkg)
        .env("LIB_CRATE", CRATE)
        .status()
        .unwrap();
    status.success()
}

fn star_free(pkg: &Path) -> bool {
    fs::read_dir(pkg)
        .unwrap()
        .all(|e| !e.unwrap().file_name().to_string_lossy().contains('*'))
}

#[test]
fn workflows_hold_the_script_lines() {
    // Given both copies of the workflow, when their text is read, then every script line is there.
    for rel in [
        ".github/workflows/release-ci.yml",
        "docs/sources/ci-template/release-ci.yml",
    ] {
        let text = fs::read_to_string(root().join(rel)).unwrap();
        for line in SCRIPT.lines().map(str::trim).filter(|l| !l.is_empty()) {
            assert!(text.contains(line), "{rel} lacks the line: {line}");
        }
    }
}

#[test]
fn copy_arrives_in_the_one_crate_folder_without_a_star() {
    // Given one unpacked crate folder with a Cargo.toml, when the script lines run, then the crate
    // holds vendor/generated/num-core and no folder name holds a star.
    let (work, pkg) = setup("one", &[&format!("{CRATE}-0.1.0")], true);
    assert!(run_script(&work, &pkg));
    let copied = pkg.join(format!(
        "{CRATE}-0.1.0/vendor/generated/num-core/Cargo.toml"
    ));
    assert!(
        copied.is_file(),
        "num-core did not arrive in the crate folder"
    );
    assert!(star_free(&pkg), "a folder name holds a star");
    assert_eq!(fs::read_dir(&pkg).unwrap().count(), 1);
}

#[test]
fn two_crate_folders_stop_the_script() {
    // Given two unpacked crate folders, when the script lines run, then the script fails and copies nothing.
    let (work, pkg) = setup(
        "two",
        &[&format!("{CRATE}-0.1.0"), &format!("{CRATE}-0.1.1")],
        true,
    );
    assert!(!run_script(&work, &pkg));
    assert!(!pkg.join(format!("{CRATE}-0.1.0/vendor")).exists());
    assert!(star_free(&pkg));
}

#[test]
fn a_folder_without_cargo_toml_stops_the_script() {
    // Given one unpacked folder without a Cargo.toml, when the script lines run, then the script fails.
    let (work, pkg) = setup("nomanifest", &[&format!("{CRATE}-0.1.0")], false);
    assert!(!run_script(&work, &pkg));
    assert!(!pkg.join(format!("{CRATE}-0.1.0/vendor")).exists());
    assert!(star_free(&pkg));
}

#[test]
fn no_crate_folder_stops_the_script() {
    // Given no unpacked folder, when the script lines run, then the script fails and makes no star folder.
    let (work, pkg) = setup("none", &[], false);
    fs::create_dir_all(&pkg).unwrap();
    assert!(!run_script(&work, &pkg));
    assert!(star_free(&pkg));
}
