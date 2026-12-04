//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! textbook forms that cancel or overflow fail the fixture rows of the hard cases. The accept
//! tests feed the helper the fixture values themselves (no function of the crate), so they
//! prove that the bounds and the properties of the fixtures hold for exact data, for every
//! function of the plan.

mod common;

use std::collections::HashMap;

use common::{Table, opt};
use ricemath_fluid_particles::drag_basic::{
    schiller_naumann_drag_coefficient, stokes_drag_coefficient,
};
use ricemath_fluid_particles::{Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("schiller_naumann_drag_coefficient", |_, a| {
        schiller_naumann_drag_coefficient(a[0]).map(|v| v * (1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("stokes_drag_coefficient", |_, a| {
        stokes_drag_coefficient(a[0]).map(|v| v * (1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "expected InvalidInput:re")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("stokes_drag_coefficient", |_, a| Ok(24.0 / a[0]));
}

#[test]
#[should_panic(expected = "expected OutOfRange:re")]
fn replay_rejects_a_missing_range_check() {
    common::replay::<f64, _>("schiller_naumann_drag_coefficient", |_, a| {
        let re = a[0];
        if re.is_finite() && re > 0.0 {
            Ok(24.0 / re * (1.0 + 0.15 * re.powf(0.687)))
        } else {
            schiller_naumann_drag_coefficient(re)
        }
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("stokes_drag_coefficient", |_, a| {
        stokes_drag_coefficient(a[0]).map_err(|_| Error::InvalidInput {
            name: "diameter",
            reason: "",
        })
    });
}

/// The textbook form `sqrt(c1^2 + c2 Ar) - c1` cancels at a small `Ar`.
#[test]
#[should_panic(expected = "route O")]
fn replay_rejects_the_textbook_wen_yu_form() {
    common::replay::<f64, _>("wen_yu_minimum_fluidization_reynolds", |_, a| {
        if a[0] >= 0.0 && a[0].is_finite() {
            Ok((33.7_f64 * 33.7 + 0.0408 * a[0]).sqrt() - 33.7)
        } else {
            Err(Error::InvalidInput {
                name: "ar",
                reason: "",
            })
        }
    });
}

/// The textbook distance `vt t + (v0 - vt) tau (1 - exp(-t / tau))` cancels at a small
/// `t / tau`.
#[test]
#[should_panic(expected = "route O")]
fn replay_rejects_the_textbook_transient_distance() {
    common::replay::<f64, _>("stokes_transient_distance", |_, a| {
        let (t, tau, v0, vt) = (a[0], a[1], a[2], a[3]);
        let checks = [
            ("time", t >= 0.0 && t.is_finite()),
            ("tau", tau > 0.0 && tau.is_finite()),
            ("v0", v0.is_finite()),
            ("v_terminal", vt.is_finite()),
        ];
        match checks.iter().find(|(_, ok)| !ok) {
            Some(&(name, _)) => Err(Error::InvalidInput { name, reason: "" }),
            None => Ok(vt * t + (v0 - vt) * tau * (1.0 - (-t / tau).exp())),
        }
    });
}

/// The published Morrison form overflows in f32 at a small `Re` and gives NaN.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_published_morrison_form_in_f32() {
    common::replay::<f32, _>("morrison_drag_coefficient", |_, a| {
        let re = a[0];
        if !(re.is_finite() && re > 0.0) {
            return Err(Error::InvalidInput {
                name: "re",
                reason: "",
            });
        }
        if re > 1e6 {
            return Err(Error::OutOfRange {
                name: "re",
                reason: "",
            });
        }
        let (s, b, x) = (24.0 / re, re / 5.0, re / 263_000.0);
        Ok(s + 2.6 * b / (1.0 + b.powf(1.52))
            + 0.411 * x.powf(-7.94) / (1.0 + x.powf(-8.0))
            + re.powf(0.8) / 461_000.0)
    });
}

/// The textbook root `(-b + sqrt(b^2 + 4 a G)) / (2 a)` cancels at a small gradient.
#[test]
#[should_panic(expected = "route O")]
fn replay_rejects_the_textbook_ergun_inverse() {
    common::replay::<f64, _>("ergun_superficial_velocity", |_, a| {
        let (d, e, g, rho, mu) = (a[0], a[1], a[2], a[3], a[4]);
        let ok = d > 0.0 && e > 0.0 && e < 1.0 && g >= 0.0 && rho > 0.0 && mu > 0.0;
        if !(ok && [d, g, rho, mu].iter().all(|v| v.is_finite())) {
            return Err(Error::NoValue { reason: "" });
        }
        let aa = 1.75 * rho * (1.0 - e) / (e * e * e * d);
        let b = 150.0 * mu * (1.0 - e) * (1.0 - e) / (e * e * e * d * d);
        Ok((-b + (b * b + 4.0 * aa * g).sqrt()) / (2.0 * aa))
    });
}

/// The fixture values of each row, keyed by function, variant and the bits of the
/// arguments as `f64`: the oracle as a function.
struct Oracle {
    rows: HashMap<(String, String, Vec<u64>), Result<f64, Error>>,
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>();
        let (f, v, e, o) = (
            t.col("function"),
            t.col("variant"),
            t.col("error"),
            t.col("o"),
        );
        let mut rows = HashMap::new();
        for r in &t.rows {
            let bits = common::args::<T>(&t, r)
                .iter()
                .map(|x| x.to_f64().to_bits())
                .collect();
            let value = match r[e].as_str() {
                "-" => Ok(opt(&r[o]).unwrap()),
                "NoValue" => Err(Error::NoValue { reason: "" }),
                text => {
                    let name: &'static str =
                        String::leak(text.split(':').nth(1).unwrap().to_string());
                    if text.starts_with("OutOfRange:") {
                        Err(Error::OutOfRange { name, reason: "" })
                    } else {
                        Err(Error::InvalidInput { name, reason: "" })
                    }
                }
            };
            rows.insert((r[f].clone(), r[v].clone(), bits), value);
        }
        Self { rows }
    }

    fn get<T: Float>(&self, function: &str, variant: &str, args: &[T]) -> Result<T, Error> {
        let bits = args.iter().map(|x| x.to_f64().to_bits()).collect();
        self.rows[&(function.to_string(), variant.to_string(), bits)].map(T::from_f64)
    }
}

fn helpers_accept_the_oracle<T: Float>() -> usize {
    let oracle = Oracle::new::<T>();
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut names: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    names.sort();
    names.dedup();
    for name in &names {
        let r = common::replay::<T, _>(name, |v, a| oracle.get(name, v, a));
        assert!(r.worst <= 1.0, "{name}: {r:?}");
    }
    names.len()
}

#[test]
fn helpers_accept_the_f64_oracle() {
    assert_eq!(helpers_accept_the_oracle::<f64>(), 36);
}

#[test]
fn helpers_accept_the_f32_oracle() {
    assert_eq!(helpers_accept_the_oracle::<f32>(), 36);
}
