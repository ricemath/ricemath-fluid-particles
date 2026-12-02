//! Given generated O/X rows, dispatch must preserve values, named errors and direct calls.
mod common;
use ricemath_fluid_particles::law::{DragLaw, drag_coefficient, settling_velocity};
use ricemath_fluid_particles::{
    Error, Float, drag_curve as c, drag_shape as h, drag_simple as s, terminal::terminal_velocity,
};

fn selected<T: Float>(name: &str, a: T, b: T) -> (DragLaw<T>, f64) {
    match name {
        "engelund_hansen" => (DragLaw::EngelundHansen, s::ENGELUND_HANSEN_RE_MAX),
        "graf" => (DragLaw::Graf, s::GRAF_RE_MAX),
        "mikhailov_freire" => (DragLaw::MikhailovFreire, s::MIKHAILOV_FREIRE_RE_MAX),
        "almedeij" => (DragLaw::Almedeij, c::ALMEDEIJ_RE_MAX),
        "holzer_sommerfeld" => (
            DragLaw::HolzerSommerfeld {
                sphericity: a,
                crosswise_sphericity: b,
            },
            h::HOLZER_SOMMERFELD_RE_MAX,
        ),
        "tran_cong" => (
            DragLaw::TranCong {
                diameter_ratio: a,
                circularity: b,
            },
            h::TRAN_CONG_RE_MAX,
        ),
        _ => panic!("unknown law {name}"),
    }
}
fn direct<T: Float>(name: &str, re: T, a: T, b: T) -> Result<T, Error> {
    match name {
        "engelund_hansen" => s::engelund_hansen_drag_coefficient(re),
        "graf" => s::graf_drag_coefficient(re),
        "mikhailov_freire" => s::mikhailov_freire_drag_coefficient(re),
        "almedeij" => c::almedeij_drag_coefficient(re),
        "holzer_sommerfeld" => h::holzer_sommerfeld_drag_coefficient(re, a, b),
        "tran_cong" => h::tran_cong_drag_coefficient(re, a, b),
        _ => panic!("unknown law {name}"),
    }
}
fn bits<T: Float>(value: Result<T, Error>) -> Result<u64, Error> {
    value.map(|v| v.to_f64().to_bits())
}
fn replay<T: Float>(data: &str) {
    let mut count = 0;
    for line in data.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        let arg = |i: usize| T::from_f64(common::num(f[i]));
        let (a, b) = (arg(2), arg(3));
        let (law, maximum) = selected(f[1], a, b);
        assert_eq!(
            law.re_max().to_f64().to_bits(),
            T::from_f64(maximum).to_f64().to_bits()
        );
        let got = if f[0] == "cd" {
            let got = drag_coefficient(law, arg(4));
            assert_eq!(bits(got), bits(direct(f[1], arg(4), a, b)), "{line}");
            got
        } else {
            let got = settling_velocity(law, arg(4), arg(5), arg(6), arg(7), arg(8));
            let want = terminal_velocity(
                arg(4),
                arg(5),
                arg(6),
                arg(7),
                arg(8),
                T::from_f64(maximum),
                |re| direct(f[1], re, a, b),
            );
            assert_eq!(bits(got), bits(want), "{line}");
            got
        };
        if f[9] != "-" {
            assert!(common::is_error(f[9], &got), "{line}: {got:?}");
        } else {
            let (o, k, x) = (common::num(f[10]), common::num(f[11]), common::num(f[12]));
            let y = got.unwrap().to_f64();
            let bound = k * common::eps::<T>() * o.abs();
            assert!((y - o).abs() <= bound, "{line}: {y}");
            assert!((x - o).abs() <= 1e-6 * o.abs(), "{line}");
            assert!((y - x).abs() <= bound + (x - o).abs(), "{line}");
            if T::MANTISSA_DIGITS == 24 {
                let (wide, _) = selected(f[1], a.to_f64(), b.to_f64());
                let z = if f[0] == "cd" {
                    drag_coefficient(wide, arg(4).to_f64())
                } else {
                    settling_velocity(
                        wide,
                        arg(4).to_f64(),
                        arg(5).to_f64(),
                        arg(6).to_f64(),
                        arg(7).to_f64(),
                        arg(8).to_f64(),
                    )
                }
                .unwrap();
                assert!((y - z).abs() <= 2.0 * bound, "{line}");
            }
        }
        count += 1;
    }
    assert_eq!(count, 76);
}
/// Given both float types, when all rows run, then O/X bounds, errors and P identities hold.
#[test]
fn replay_f64_and_f32() {
    replay::<f64>(include_str!("data/law_more.tsv"));
    replay::<f32>(include_str!("data/law_more_f32.tsv"));
}
