//! Dependency-free batch measurements and documentation checks.

#[test]
fn benchmark_document_has_all_measurements_and_commands() {
    // Given the report, when read, then each law/type/size has three timings and repeat commands.
    let report = std::fs::read_to_string("docs/benchmarks.md").unwrap();
    assert!(report.contains("cargo test --offline --locked -j 2 --release --bench batch"));
    assert!(report.contains("--features simd"));
    assert!(report.contains("Processor family:"));
    assert!(report.contains("Compiler:"));
    assert!(report.contains("| Function | Type | Elements | Scalar loop ns/element | Scalar batch ns/element | SIMD batch ns/element |"));
    let rows: Vec<_> = report.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(rows.len(), 18);
    for law in ["stokes", "oseen", "rouse"] {
        for kind in ["f32", "f64"] {
            for count in ["64", "1000", "100000"] {
                let prefix = format!("| `{law}_drag_coefficient_batch` | {kind} | {count} |");
                let row = rows.iter().find(|row| row.starts_with(&prefix)).unwrap();
                let cells: Vec<_> = row.split('|').map(str::trim).collect();
                assert_eq!(cells.len(), 8);
                for cell in cells.iter().skip(4).take(3) {
                    let time: f64 = cell.parse().unwrap();
                    assert!(time.is_finite() && time > 0.0);
                }
            }
        }
    }
}

#[test]
fn readme_explains_simd_and_unchanged_bits() {
    // Given the README, when read, then it names the feature, the batch laws and the bit guarantee.
    let readme = include_str!("../README.md");
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("off by default"));
    assert!(readme.contains("same bits as the scalar function"));
    for name in ["Stokes", "Oseen", "Rouse", "AVX2", "NEON", "docs/benchmarks.md"] {
        assert!(readme.contains(name));
    }
}
