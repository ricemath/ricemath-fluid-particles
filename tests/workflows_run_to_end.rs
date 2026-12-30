//! Given each release workflow, when it is read, then each program that it calls is installed in an earlier
//! step of the same job, each `LIB_` name that is used is defined, and each job with Java has setup-java.
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

const SETUP_JAVA: &str = "actions/setup-java@b6effb05e454b25005698d916606bdc6ffcbf961";

fn workflows_dir() -> Option<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        eprintln!("no .github/workflows folder here (unpacked crate); check skipped");
        None
    }
}

/// Splits a workflow into (job name, lines) at the 2-space keys under `jobs:`.
fn jobs(text: &str) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), Vec::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push(line.to_string());
        }
    }
    out
}

fn is_comment(line: &str) -> bool {
    line.trim_start().starts_with('#')
}

fn calls(line: &str, program: &str) -> bool {
    !is_comment(line)
        && !line.trim_start().starts_with("- name:")
        && line.split_whitespace().any(|w| w == program)
}

fn calls_pytest(line: &str) -> bool {
    if is_comment(line) {
        return false;
    }
    let w: Vec<&str> = line.split_whitespace().collect();
    w.windows(2).any(|p| p[0] == "-m" && p[1] == "pytest") || w.first() == Some(&"pytest")
}

fn installs_pytest(line: &str) -> bool {
    !is_comment(line) && line.contains("install") && line.split_whitespace().any(|w| w == "pytest")
}

/// Returns one message per fault found in the text of the workflow `name`.
fn check(name: &str, text: &str) -> Vec<String> {
    let mut faults = Vec::new();
    // Each `LIB_` name that is used must be defined as `LIB_X:` in the file.
    for line in text.lines().filter(|l| !is_comment(l)) {
        let mut rest = line;
        while let Some(i) = rest.find("LIB_") {
            let tail = &rest[i..];
            let len = tail
                .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
                .unwrap_or(tail.len());
            let var = &tail[..len];
            let defined = text
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{var}:")));
            if !defined {
                faults.push(format!("{name}: {var} is used and not defined"));
            }
            rest = &tail[len..];
        }
    }
    for (job, lines) in jobs(text) {
        let has = |f: &dyn Fn(&str) -> bool, before: usize| lines[..before].iter().any(|l| f(l));
        for (i, l) in lines.iter().enumerate() {
            if calls(l, "cpanm") && !l.contains("apt-get") {
                let ok = has(&|x| x.contains("install -y cpanminus"), i)
                    && has(&|x| x.contains("PERL5LIB=") && x.contains("GITHUB_ENV"), i);
                if !ok {
                    faults.push(format!(
                        "{name}/{job}: cpanm is called without an earlier install with PERL5LIB"
                    ));
                }
            }
            if calls_pytest(l) && !has(&installs_pytest, i + 1) {
                faults.push(format!(
                    "{name}/{job}: pytest is called without an earlier install"
                ));
            }
            if ["javac", "java", "mvn"].iter().any(|p| calls(l, p))
                && !has(&|x| x.contains(SETUP_JAVA), i)
            {
                faults.push(format!(
                    "{name}/{job}: Java is used without an earlier setup-java step"
                ));
            }
            if !is_comment(l) && l.contains("JAVA_HOME_") {
                faults.push(format!(
                    "{name}/{job}: a JAVA_HOME_ name is used; use the setup-java step"
                ));
            }
        }
    }
    faults
}

#[test]
fn every_workflow_is_complete() {
    let Some(dir) = workflows_dir() else { return };
    let mut all = Vec::new();
    for entry in fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) == Some("yml") {
            let text = fs::read_to_string(&path).unwrap();
            all.extend(check(path.file_name().unwrap().to_str().unwrap(), &text));
        }
    }
    assert!(all.is_empty(), "workflow faults:\n{}", all.join("\n"));
}

#[test]
fn an_undefined_lib_name_fails_and_is_named() {
    let bad =
        "env:\n  LIB_A: x\njobs:\n  t:\n    steps:\n      - run: echo \"$LIB_A $LIB_MISSING\"\n";
    let faults = check("bad.yml", bad);
    assert_eq!(
        faults,
        vec!["bad.yml: LIB_MISSING is used and not defined".to_string()]
    );
}

#[test]
fn missing_installs_are_found() {
    let bad = "jobs:\n  t:\n    steps:\n      - run: cpanm --notest X\n      - run: python -m pytest -q\n      - run: mvn package\n";
    assert_eq!(check("bad.yml", bad).len(), 3);
    let good = format!(
        "jobs:\n  t:\n    steps:\n      - run: |\n          sudo apt-get install -y cpanminus\n          echo \"PERL5LIB=x\" >> \"$GITHUB_ENV\"\n      - run: cpanm X\n      - run: pip install pytest\n      - run: python -m pytest\n      - uses: {SETUP_JAVA} # v5\n      - run: mvn package\n"
    );
    assert_eq!(check("good.yml", &good).len(), 0);
}
