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
    let rows: Vec<_> = report
        .lines()
        .filter(|line| line.starts_with("| `"))
        .collect();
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
    for name in [
        "Stokes",
        "Oseen",
        "Rouse",
        "AVX2",
        "NEON",
        "docs/benchmarks.md",
    ] {
        assert!(readme.contains(name));
    }
}

type Scalar<T> = fn(T) -> Result<T, ricemath_fluid_particles::Error>;
type Batch<T> = fn(
    &[T],
    &mut [Result<T, ricemath_fluid_particles::Error>],
) -> Result<(), ricemath_fluid_particles::BatchError>;

fn elapsed_per_element(mut run: impl FnMut(), count: u32) -> f64 {
    use core::hint::black_box;
    use std::time::Instant;
    let repeats = 2_000_000 / count;
    let mut samples = [0.0_f64; 7];
    run();
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..repeats {
            black_box(run());
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(count * repeats);
    }
    samples.sort_by(f64::total_cmp);
    samples.into_iter().nth(3).unwrap_or_default()
}

fn measure<T: ricemath_fluid_particles::Float>(
    writer: &mut impl std::io::Write,
    name: &str,
    kind: &str,
    scalar: Scalar<T>,
    batch: Batch<T>,
) -> Result<(), Box<dyn core::error::Error>> {
    use core::hint::black_box;
    use ricemath_fluid_particles::batch_kernel;
    for count in [64_u32, 1000, 100_000] {
        let input: Vec<_> = (0..count)
            .map(|index| T::from_f64(f64::from(index % 100 + 1) / 100.0))
            .collect();
        let mut output = vec![Ok(T::ZERO); input.len()];
        let expected: Vec<_> = input.iter().copied().map(scalar).collect();
        batch(&input, &mut output)?;
        // Check bits outside the timed region for every measured input.
        for (actual, reference) in output.iter().zip(&expected) {
            assert_eq!(
                actual.as_ref().map(|x| x.to_f64().to_bits()),
                reference.as_ref().map(|x| x.to_f64().to_bits())
            );
        }
        let scalar_ns = elapsed_per_element(
            || {
                for (&value, slot) in black_box(&input).iter().zip(&mut output) {
                    *slot = scalar(value);
                }
                black_box(&output);
            },
            count,
        );
        let batch_ns = elapsed_per_element(
            || {
                let result = batch(black_box(&input), black_box(&mut output));
                assert!(result.is_ok());
                black_box(&output);
            },
            count,
        );
        writeln!(
            writer,
            "| {name} | {kind} | {count} | {} | {scalar_ns:.3} | {batch_ns:.3} |",
            batch_kernel()
        )?;
    }
    Ok(())
}

#[test]
#[ignore = "timing program: run explicitly in release mode with --ignored --nocapture"]
fn measurements() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_fluid_particles::{
        oseen_drag_coefficient, oseen_drag_coefficient_batch, rouse_drag_coefficient,
        rouse_drag_coefficient_batch, stokes_drag_coefficient, stokes_drag_coefficient_batch,
    };
    let mut writer = std::io::stdout().lock();
    for (name, scalar, batch) in [
        (
            "stokes",
            stokes_drag_coefficient::<f32> as Scalar<f32>,
            stokes_drag_coefficient_batch::<f32> as Batch<f32>,
        ),
        (
            "oseen",
            oseen_drag_coefficient::<f32> as Scalar<f32>,
            oseen_drag_coefficient_batch::<f32> as Batch<f32>,
        ),
        (
            "rouse",
            rouse_drag_coefficient::<f32> as Scalar<f32>,
            rouse_drag_coefficient_batch::<f32> as Batch<f32>,
        ),
    ] {
        measure(&mut writer, name, "f32", scalar, batch)?;
    }
    for (name, scalar, batch) in [
        (
            "stokes",
            stokes_drag_coefficient::<f64> as Scalar<f64>,
            stokes_drag_coefficient_batch::<f64> as Batch<f64>,
        ),
        (
            "oseen",
            oseen_drag_coefficient::<f64> as Scalar<f64>,
            oseen_drag_coefficient_batch::<f64> as Batch<f64>,
        ),
        (
            "rouse",
            rouse_drag_coefficient::<f64> as Scalar<f64>,
            rouse_drag_coefficient_batch::<f64> as Batch<f64>,
        ),
    ] {
        measure(&mut writer, name, "f64", scalar, batch)?;
    }
    Ok(())
}
