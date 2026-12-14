//! Batch contracts: exact scalar bits/errors, independent fixture routes, and atomic length checks.
mod common;

use ricemath_fluid_particles::{
    BatchError, Error, batch_kernel, oseen_drag_coefficient, oseen_drag_coefficient_batch,
    rouse_drag_coefficient, rouse_drag_coefficient_batch, stokes_drag_coefficient,
    stokes_drag_coefficient_batch,
};

type Scalar<T> = fn(T) -> Result<T, Error>;
type Batch<T> = fn(&[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

macro_rules! precision_tests {
    ($test:ident, $ty:ty) => {
        #[test]
        fn $test() {
            let functions: [(&str, Scalar<$ty>, Batch<$ty>); 3] = [
                (
                    "stokes_drag_coefficient",
                    stokes_drag_coefficient,
                    stokes_drag_coefficient_batch,
                ),
                (
                    "oseen_drag_coefficient",
                    oseen_drag_coefficient,
                    oseen_drag_coefficient_batch,
                ),
                (
                    "rouse_drag_coefficient",
                    rouse_drag_coefficient,
                    rouse_drag_coefficient_batch,
                ),
            ];
            let table = common::Table::read::<$ty>();
            for (name, scalar, batch) in functions {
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
                    .filter(|row| row[table.col("function")] == name)
                    .map(|row| common::args::<$ty>(&table, row)[0])
                    .collect();
                // Given each row at every offset, chunk boundaries must preserve bits/errors.
                for count in [0, 1, 63, 64, 65, 200] {
                    for offset in 0..inputs.len() {
                        let re: Vec<_> = inputs
                            .iter()
                            .cycle()
                            .skip(offset)
                            .take(count)
                            .copied()
                            .collect();
                        let mut out = vec![Ok(-7.0); count];
                        batch(&re, &mut out).unwrap();
                        for (&input, got) in re.iter().zip(out) {
                            match (scalar(input), got) {
                                (Ok(want), Ok(actual)) => {
                                    assert_eq!(actual.to_bits(), want.to_bits())
                                }
                                (want, actual) => assert_eq!(actual, want),
                            }
                        }
                    }
                }
                // Given one bad lane, all other lanes (including the tail) still run.
                for bad in [<$ty>::NAN, <$ty>::INFINITY, -1.0, 0.0, -0.0, <$ty>::MAX] {
                    for position in [0, 63, 64, 65, 199] {
                        let mut re = vec![0.5; 200];
                        re[position] = bad;
                        let mut out = vec![Ok(-7.0); re.len()];
                        batch(&re, &mut out).unwrap();
                        for (&input, got) in re.iter().zip(out) {
                            match (scalar(input), got) {
                                (Ok(want), Ok(actual)) => {
                                    assert_eq!(actual.to_bits(), want.to_bits())
                                }
                                (want, actual) => assert_eq!(actual, want),
                            }
                        }
                    }
                }
                // Given either length mismatch, no output lane may change.
                for (input_len, output_len) in
                    [(0, 1), (1, 0), (63, 64), (65, 64), (200, 201), (201, 200)]
                {
                    let re = vec![0.5; input_len];
                    let sentinel = Err(Error::InvalidInput {
                        name: "sentinel",
                        reason: "unchanged",
                    });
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
        }
    };
}

precision_tests!(
    given_f64_lanes_when_batched_then_scalar_bits_and_errors,
    f64
);
precision_tests!(
    given_f32_lanes_when_batched_then_scalar_bits_and_errors,
    f32
);

#[test]
fn given_scalar_implementation_when_queried_then_scalar_is_reported() {
    assert_eq!(batch_kernel(), "scalar");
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
