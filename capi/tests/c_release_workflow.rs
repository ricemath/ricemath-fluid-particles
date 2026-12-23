//! Checks of `.github/workflows/c-release.yml` and of the prebuilt archive section of the docs.
use std::fs;
use std::path::Path;

fn read(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(rel)).unwrap_or_default()
}

/// Returns every problem found in a workflow text. An empty list means the text is good.
fn problems(wf: &str) -> Vec<String> {
    let mut out = Vec::new();
    for t in ["\"v*\"", "\"c-v*\"", "workflow_dispatch:"] {
        if !wf.contains(t) {
            out.push(format!("missing trigger {t}"));
        }
    }
    for line in wf.lines() {
        let l = line.trim_start().trim_start_matches("- ");
        if let Some(rest) = l.strip_prefix("uses:") {
            let spec = rest.split_whitespace().next().unwrap_or("");
            let sha = spec.rsplit('@').next().unwrap_or("");
            if !spec.contains('@') || sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit())
            {
                out.push(format!("action not pinned: {line}"));
            }
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "SHA256SUMS.txt",
    ] {
        if !wf.contains(t) {
            out.push(format!("missing {t}"));
        }
    }
    // The release job must run only on a tag push.
    let release = wf.split("\n  release:").nth(1).unwrap_or("");
    let cond = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .unwrap_or("");
    if !cond.contains("github.event_name == 'push'") || cond.contains("workflow_dispatch") {
        out.push("release job is not gated on push".to_string());
    }
    out
}

#[test]
fn workflow_is_good() {
    let p = problems(&read(".github/workflows/c-release.yml"));
    assert!(p.is_empty(), "{p:?}");
}

#[test]
fn workflow_check_catches_dispatch_release() {
    let wf = read(".github/workflows/c-release.yml").replace("github.event_name == 'push' && ", "");
    assert_ne!(problems(&wf).len(), 0, "check must fail");
}

#[test]
fn workflow_check_catches_removed_pin() {
    let wf = read(".github/workflows/c-release.yml")
        .replace("@3d3c42e5aac5ba805825da76410c181273ba90b1", "@v7");
    assert_ne!(problems(&wf).len(), 0, "check must fail");
}

/// Returns every problem found in the text of `.github/workflows/nuget.yml`.
fn nuget_problems(wf: &str) -> Vec<String> {
    let mut out = Vec::new();
    if !wf.contains("tags: [\"v*\"]") || !wf.contains("workflow_dispatch:") {
        out.push("missing trigger".to_string());
    }
    for line in wf.lines() {
        let l = line.trim_start().trim_start_matches("- ");
        if let Some(rest) = l.strip_prefix("uses:") {
            let spec = rest.split_whitespace().next().unwrap_or("");
            let sha = spec.rsplit('@').next().unwrap_or("");
            if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
                out.push(format!("action not pinned: {line}"));
            }
            if spec.starts_with("ricemath/") {
                out.push(format!("workflow of another repository: {line}"));
            }
        }
    }
    let publish = wf.split("\n  publish:").nth(1).unwrap_or("");
    let cond = publish
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .unwrap_or("");
    if !cond.contains("github.ref_type == 'tag'") || !cond.contains("refs/tags/v") {
        out.push("publish job is not gated on a v tag".to_string());
    }
    if !publish.contains("environment: nuget") || !publish.contains("secrets.NUGET_API_KEY") {
        out.push("publish job lacks the environment or secret".to_string());
    }
    if wf.matches("nuget push").count() != 1 || !publish.contains("nuget push") {
        out.push("only the publish job may push".to_string());
    }
    out
}

#[test]
fn nuget_workflow_is_good() {
    let p = nuget_problems(&read(".github/workflows/nuget.yml"));
    assert!(p.is_empty(), "{p:?}");
}

#[test]
fn nuget_check_catches_dispatch_publish() {
    let wf = read(".github/workflows/nuget.yml").replace("github.ref_type == 'tag' && ", "");
    assert_ne!(nuget_problems(&wf).len(), 0, "check must fail");
}

#[test]
fn nuget_check_catches_removed_pin() {
    let wf = read(".github/workflows/nuget.yml")
        .replace("@3d3c42e5aac5ba805825da76410c181273ba90b1", "@v7");
    assert_ne!(nuget_problems(&wf).len(), 0, "check must fail");
}

#[test]
fn nuget_check_catches_foreign_workflow() {
    let wf = read(".github/workflows/nuget.yml")
        + "\n      - uses: ricemath/x/.github/workflows/a.yml@main\n";
    assert_ne!(nuget_problems(&wf).len(), 0, "check must fail");
}

#[test]
fn docs_have_prebuilt_archives() {
    let d = read("docs/c-api.md");
    for t in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-fluid-particles/releases",
        "ricemath-fluid-particles-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(d.contains(t), "docs miss {t}");
    }
}
