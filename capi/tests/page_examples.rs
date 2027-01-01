//! Compile and run each example of `docs/c-api.md` and compare its output with the page.
#![cfg(test)]

use core::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

const HEADER: &str =
    "#include \"ricemath_fluidparticles.h\"\n#include <math.h>\n#include <stdio.h>\n\n";

struct Block {
    kind: String,
    code: String,
    expected: String,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn take_fence<'a>(lines: &mut impl Iterator<Item = &'a str>) -> Result<String, String> {
    let open = lines.next().ok_or("missing code fence")?;
    if !open.starts_with("```") {
        return Err(format!("expected a code fence, found {open:?}"));
    }
    let body: Vec<&str> = lines.take_while(|line| *line != "```").collect();
    Ok(body.join("\n"))
}

fn blocks(page: &str) -> Result<Vec<Block>, String> {
    let mut found = Vec::new();
    let mut lines = page.lines();
    while let Some(line) = lines.next() {
        let kind = match line {
            "<!-- example -->" => "example",
            "<!-- program -->" => "program",
            "<!-- prelude -->" => "prelude",
            _ => continue,
        };
        let code = take_fence(&mut lines)?;
        let expected = if kind == "prelude" {
            String::new()
        } else {
            take_fence(&mut lines)?
        };
        found.push(Block {
            kind: kind.to_string(),
            code,
            expected,
        });
    }
    Ok(found)
}

fn build_library(root: &Path) -> Result<PathBuf, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let status = Command::new(cargo)
        .args([
            "build",
            "--release",
            "--offline",
            "--locked",
            "-p",
            "ricemath-fluid-particles-capi",
        ])
        .current_dir(root)
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("cargo build of the C library failed".to_string());
    }
    Ok(root.join("target/release/libricemath_fluid_particles_capi.a"))
}

fn compile_and_run(
    root: &Path,
    library: &Path,
    name: &str,
    source: &str,
) -> Result<String, String> {
    let dir = root.join("target/capi-page");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let c_file = dir.join(format!("{name}.c"));
    let exe = dir.join(name);
    fs::write(&c_file, source).map_err(|e| e.to_string())?;
    let cc = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-I"])
        .arg(root.join("capi/include"))
        .arg(&c_file)
        .arg(library)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .map_err(|e| e.to_string())?;
    if !cc.status.success() {
        return Err(format!(
            "cc failed for {name}: {}",
            String::from_utf8_lossy(&cc.stderr)
        ));
    }
    let run = Command::new(&exe).output().map_err(|e| e.to_string())?;
    if !run.status.success() {
        return Err(format!("{name} exited with an error"));
    }
    Ok(String::from_utf8_lossy(&run.stdout).into_owned())
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn page_examples_print_what_the_page_shows() -> Result<(), String> {
    // Given the examples of docs/c-api.md, when each one is compiled and run, then its output is the block after it.
    let root = root();
    let page = fs::read_to_string(root.join("docs/c-api.md")).map_err(|e| e.to_string())?;
    let all = blocks(&page)?;
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let library = build_library(&root)?;
    let prelude: Vec<&Block> = all.iter().filter(|b| b.kind == "prelude").collect();
    assert_eq!(prelude.len(), 1, "the page has one prelude block");
    let prelude_code = prelude.iter().map(|b| b.code.as_str()).collect::<String>();
    let examples: Vec<&Block> = all.iter().filter(|b| b.kind == "example").collect();
    assert!(
        examples.len() >= 80,
        "each of the 80 functions has an example"
    );

    let mut source = format!("{HEADER}{prelude_code}\n\n");
    let mut main = String::from("int main(void) {\n");
    for (i, block) in examples.iter().enumerate() {
        write!(
            source,
            "static void ex_{i}(void) {{\n{}\n}}\n\n",
            block.code
        )
        .map_err(|e| e.to_string())?;
        write!(main, "    (void)printf(\"=== {i}\\n\");\n    ex_{i}();\n")
            .map_err(|e| e.to_string())?;
    }
    main.push_str("    return 0;\n}\n");
    source.push_str(&main);
    let output = compile_and_run(&root, &library, "examples", &source)?;
    let mut parts = output.split("=== ").skip(1);
    for (i, block) in examples.iter().enumerate() {
        let part = parts.next().ok_or("missing output")?;
        let (head, text) = part.split_once('\n').ok_or("bad output")?;
        assert_eq!(head, i.to_string());
        assert_eq!(
            text.trim_end(),
            block.expected,
            "example {i}:\n{}",
            block.code
        );
    }

    for (i, block) in all.iter().filter(|b| b.kind == "program").enumerate() {
        let out = compile_and_run(
            &root,
            &library,
            &format!("program{i}"),
            &format!("{}\n", block.code),
        )?;
        assert_eq!(out.trim_end(), block.expected, "program {i}");
    }
    Ok(())
}

#[test]
fn page_has_a_section_for_each_function_of_the_header() -> Result<(), String> {
    // Given the header, when its functions are compared with the page, then each has a section.
    let root = root();
    let page = fs::read_to_string(root.join("docs/c-api.md")).map_err(|e| e.to_string())?;
    let header = fs::read_to_string(root.join("capi/include/ricemath_fluidparticles.h"))
        .map_err(|e| e.to_string())?;
    let mut count = 0;
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_fluidparticles_") else {
            continue;
        };
        let name = rest.split('(').next().unwrap_or_default();
        if name.ends_with("_f32")
            || name.ends_with("_ratio")
            || name.ends_with("_i64")
            || name == "error_kind"
        {
            continue;
        }
        count += 1;
        assert!(
            page.contains(&format!("\n### `{name}`\n")),
            "no section for {name}"
        );
        assert!(
            page.contains(&format!("](#{name})")),
            "no index link for {name}"
        );
    }
    assert_eq!(count, 80);
    Ok(())
}
