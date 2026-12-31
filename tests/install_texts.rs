//! Given package install pages, when their text is checked, then registry status is not stated as a fact.

use std::process::Command;

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

#[test]
fn package_install_pages_use_versioned_commands_before_source_steps() {
    if !std::path::Path::new("csharp/README.md").is_file() {
        println!("language folders are not in this crate copy; install page check skipped");
        return;
    }

    let csharp = read("csharp/README.md");
    let csharp_command = csharp
        .find("dotnet add package RiceMath.FluidParticles --version 0.1.2")
        .unwrap();
    let csharp_fallback = csharp
        .find("If the registry does not have this version")
        .unwrap();
    assert!(csharp_command < csharp_fallback);

    let java = read("java/README.md");
    let java_maven = java.find("<version>0.1.2</version>").unwrap();
    let java_gradle = java
        .find("implementation 'com.ricemath:ricemath-fluid-particles:0.1.2'")
        .unwrap();
    let java_fallback = java
        .find("If the registry does not have this version")
        .unwrap();
    assert!(java_maven < java_fallback);
    assert!(java_gradle < java_fallback);

    let vb = read("vb/README.md");
    assert!(vb.contains("Build the Visual Basic example from the source folder"));
    assert!(!vb.contains("No release yet"));
    let perl = read("docs/perl.md");
    assert!(!perl.contains("did not exist yet"));

    let self_test = Command::new("python3")
        .args(["-I", "tools/check_pages.py", "--self-test"])
        .output()
        .expect("python3");
    assert!(
        self_test.status.success(),
        "{}",
        String::from_utf8_lossy(&self_test.stdout)
    );
}
