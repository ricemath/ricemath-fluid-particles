//! Batch contracts: exact scalar bits/errors, independent fixture routes, and atomic length checks.
mod common;

use ricemath_fluid_particles::{
    BatchError, Error, batch_kernel, oseen_drag_coefficient as oseen,
    oseen_drag_coefficient_batch as oseen_batch, rouse_drag_coefficient as rouse,
    rouse_drag_coefficient_batch as rouse_batch, stokes_drag_coefficient as stokes,
    stokes_drag_coefficient_batch as stokes_batch,
};

type Scalar<T> = fn(T) -> Result<T, Error>;
type Batch<T> = fn(&[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

// Given either length mismatch, no output lane may change.
fn length_errors<T: ricemath_fluid_particles::Float>(batch: Batch<T>) {
    for (input_len, output_len) in [(0, 1), (1, 0), (63, 64), (65, 64), (200, 201), (201, 200)] {
        let re = vec![T::HALF; input_len];
        let sentinel = Ok(T::ZERO);
        let mut out = vec![sentinel; output_len];
        assert_eq!(
            batch(&re, &mut out),
            Err(BatchError::LengthMismatch {
                input_len,
                output_len,
            })
        );
        assert_eq!(out, vec![sentinel; output_len]);
    }
}

macro_rules! precision_tests {
    ($test:ident, $ty:ty, $bits:ty) => {
        #[test]
        fn $test() {
            let names = ["stokes", "oseen", "rouse"];
            let scalars: [Scalar<$ty>; 3] = [stokes, oseen, rouse];
            let batches: [Batch<$ty>; 3] = [stokes_batch, oseen_batch, rouse_batch];
            let table = common::Table::read::<$ty>();
            for ((name, scalar), batch) in names.into_iter().zip(scalars).zip(batches) {
                let name = &format!("{name}_drag_coefficient");
                let check = |re: &[$ty]| {
                    let mut out = vec![Ok(-7.0); re.len()];
                    batch(re, &mut out).unwrap();
                    for (&input, got) in re.iter().zip(out) {
                        assert_eq!(got.map(<$ty>::to_bits), scalar(input).map(<$ty>::to_bits));
                    }
                };
                // Given independent O/X/P rows, batching must retain every route and error.
                let report = common::replay::<$ty, _>(name, |_, args| {
                    let mut out = [Ok(0.0)];
                    batch(&args[..1], &mut out).unwrap();
                    out[0]
                });
                assert!(report.rows > 0 && report.x_rows > 0 && report.error_rows > 0);
                let inputs: Vec<$ty> = table
                    .rows
                    .iter()
                    .filter(|row| row[table.col("function")] == *name)
                    .map(|row| common::args::<$ty>(&table, row)[0])
                    .collect();
                // Given each row at every offset, chunk boundaries must preserve bits/errors.
                for count in [0, 1, 3, 4, 5, 7, 8, 9, 63, 64, 65, 200] {
                    for offset in 0..inputs.len() {
                        let re: Vec<_> = (0..count)
                            .map(|lane| inputs[(offset + lane) % inputs.len()])
                            .collect();
                        check(&re);
                    }
                }
                // Given one bad lane, all other lanes (including the tail) still run.
                for bad in [<$ty>::NAN, <$ty>::INFINITY, -1.0, 0.0, -0.0, <$ty>::MAX] {
                    for position in [0, 63, 64, 65, 199] {
                        let mut re = vec![0.5; 200];
                        re[position] = bad;
                        check(&re);
                    }
                }
                // Given generated bit patterns and offset slices, vector loads preserve every lane.
                let mut bits: $bits = 1;
                let samples: Vec<$ty> = (0..4096)
                    .map(|_| {
                        bits = bits.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        <$ty>::from_bits(bits)
                    })
                    .collect();
                for offset in 0..8 {
                    check(&samples[offset..]);
                }
                for low in 1..=16 {
                    check(&[<$ty>::from_bits(low); 17]);
                }
                length_errors(batch);
            }
        }
    };
}

precision_tests!(f64_lanes_match_scalar_bits_and_errors, f64, u64);
precision_tests!(f32_lanes_match_scalar_bits_and_errors, f32, u32);

#[test]
fn given_scalar_implementation_when_queried_then_scalar_is_reported() {
    let expected = if cfg!(all(
        feature = "simd",
        feature = "std",
        target_arch = "x86_64"
    )) && std::env::var_os("RICEMATH_FORCE_SCALAR").is_none()
        && avx2_available()
    {
        "avx2"
    } else {
        "scalar"
    };
    assert_eq!(batch_kernel(), expected);
    let error = BatchError::LengthMismatch {
        input_len: 2,
        output_len: 1,
    };
    let _: &dyn core::error::Error = &error;
    assert_eq!(
        error.to_string(),
        "batch length mismatch: input 2, output 1"
    );
}

fn avx2_available() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}

#[cfg(all(feature = "simd", feature = "std"))]
#[test]
fn given_forced_scalar_when_batch_tests_run_then_bits_and_errors_match() {
    if std::env::var_os("RICEMATH_FORCE_SCALAR").is_some() {
        return;
    }
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .env("RICEMATH_FORCE_SCALAR", "1")
        .args([
            "--skip",
            "given_forced_scalar_when_batch_tests_run_then_bits_and_errors_match",
        ])
        .status()
        .unwrap();
    assert!(status.success());
}
