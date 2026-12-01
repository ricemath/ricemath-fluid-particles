//! Independent replay and property checks for the additional sphere drag fits.
use ricemath_fluid_particles::drag_simple::{
    engelund_hansen_drag_coefficient, graf_drag_coefficient, mikhailov_freire_drag_coefficient,
};
use ricemath_fluid_particles::{Error, Float};

fn drag<T: Float>(name: &str, re: T) -> Result<T, Error> {
    match name {
        "engelund_hansen_drag_coefficient" => engelund_hansen_drag_coefficient(re),
        "graf_drag_coefficient" => graf_drag_coefficient(re),
        "mikhailov_freire_drag_coefficient" => mikhailov_freire_drag_coefficient(re),
        _ => panic!("unknown function {name}"),
    }
}

fn replay<T: Float>(data: &str, errors: usize) {
    let mut counts = [0; 3];
    let mut error_count = 0;
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 6);
        let [name, input, error, oracle, factor, external] = fields[..] else {
            panic!("invalid row {line}");
        };
        let index = match name {
            "engelund_hansen_drag_coefficient" => 0,
            "graf_drag_coefficient" => 1,
            "mikhailov_freire_drag_coefficient" => 2,
            _ => panic!("unknown function {name}"),
        };
        counts[index] += 1;
        let result = drag(name, T::from_f64(input.parse().unwrap()));
        if error != "-" {
            error_count += 1;
            assert!(
                match (error, result) {
                    ("InvalidInput", Err(Error::InvalidInput { name: "re", .. }))
                    | ("OutOfRange", Err(Error::OutOfRange { name: "re", .. }))
                    | ("NoValue", Err(Error::NoValue { .. })) => true,
                    _ => false,
                },
                "{line}: {result:?}"
            );
        } else {
            let o: f64 = oracle.parse().unwrap();
            let k: f64 = factor.parse().unwrap();
            let x: f64 = external.parse().unwrap();
            let y = result.unwrap().to_f64();
            assert!(
                (y - o).abs() <= k * T::EPSILON.to_f64() * o.abs(),
                "{line}: {y}"
            );
            assert!((x - o).abs() <= 1e-6 * o.abs(), "{line}");
        }
    }
    assert_eq!(counts, [20; 3]);
    assert_eq!(error_count, errors);
}

// Given generated rows, when each fit runs, then its O/X bounds and named errors hold.
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/drag_more_simple.tsv"), 15);
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/drag_more_simple_f32.tsv"), 18);
}

fn properties<T: Float>() {
    for name in ["engelund_hansen_drag_coefficient", "graf_drag_coefficient"] {
        let re = T::from_f64(1e-12);
        let limit = drag(name, re).unwrap() * re / T::from_f64(24.0);
        assert!((limit - T::ONE).abs().to_f64() < 1e-5);
        let mut previous = T::MAX;
        for re in [1e-12, 1e-6, 0.1, 1.0, 100.0, 1e4, 2e5] {
            let cd = drag(name, T::from_f64(re)).unwrap();
            assert!(cd < previous);
            previous = cd;
        }
    }
    for i in 0..=1000 {
        let re = 10.0_f64.powf(-12.0 + f64::from(i) * (118_300.0_f64.log10() + 12.0) / 1000.0);
        assert!(
            mikhailov_freire_drag_coefficient(T::from_f64(re.min(118_300.0))).unwrap() > T::ZERO
        );
    }
}

// Given valid Reynolds numbers, when the fits run, then the route P properties hold.
#[test]
fn route_p() {
    properties::<f64>();
    properties::<f32>();
}
