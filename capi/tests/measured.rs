//! Given the measured C exports, these checks replay the reference in both precisions, compare
//! with the plain calls and build and run the C99 measured test.
use ricemath_fluid_particles::uncertain::Measured;
use ricemath_fluid_particles_capi::uncertain::{RmMeasured, RmMeasuredOut};
use ricemath_fluid_particles_capi::uncertain as u;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn numbers(cell: &str) -> Vec<f64> {
    cell.split(',').map(|x| x.trim().parse().unwrap()).collect()
}

/// One replayed call: the export in f64 and f32 checked against the core function.
type Replay = fn(&[f64], &[f64]) -> Option<f64>;

macro_rules! arm {
    ($f:path, $x:ident, $s:ident, 1) => { $f(m($x[0], $s[0])) };
    ($f:path, $x:ident, $s:ident, 2) => { $f(m($x[0], $s[0]), m($x[1], $s[1])) };
    ($f:path, $x:ident, $s:ident, 3) => { $f(m($x[0], $s[0]), m($x[1], $s[1]), m($x[2], $s[2])) };
    ($f:path, $x:ident, $s:ident, 4) => { $f(m($x[0], $s[0]), m($x[1], $s[1]), m($x[2], $s[2]), m($x[3], $s[3])) };
    ($f:path, $x:ident, $s:ident, 5) => { $f(m($x[0], $s[0]), m($x[1], $s[1]), m($x[2], $s[2]), m($x[3], $s[3]), m($x[4], $s[4])) };
    ($f:path, $x:ident, $s:ident, 6) => { $f(m($x[0], $s[0]), m($x[1], $s[1]), m($x[2], $s[2]), m($x[3], $s[3]), m($x[4], $s[4]), m($x[5], $s[5])) };
}

macro_rules! core_arm {
    ($f:path, $t:ty, $x:ident, $s:ident, $n:tt) => {{
        // `x` and `s` are narrowed to the precision under test.
        let xs: Vec<$t> = $x.iter().map(|v| *v as $t).collect();
        let ss: Vec<$t> = $s.iter().map(|v| *v as $t).collect();
        let g = |a: usize| Measured::new(xs[a], ss[a]).unwrap();
        core_arm!(@call $f, g, $n)
    }};
    (@call $f:path, $g:ident, 1) => { $f($g(0)) };
    (@call $f:path, $g:ident, 2) => { $f($g(0), $g(1)) };
    (@call $f:path, $g:ident, 3) => { $f($g(0), $g(1), $g(2)) };
    (@call $f:path, $g:ident, 4) => { $f($g(0), $g(1), $g(2), $g(3)) };
    (@call $f:path, $g:ident, 5) => { $f($g(0), $g(1), $g(2), $g(3), $g(4)) };
    (@call $f:path, $g:ident, 6) => { $f($g(0), $g(1), $g(2), $g(3), $g(4), $g(5)) };
}

fn m<T: Copy>(value: f64, std_dev: f64) -> RmMeasuredBoth<T> {
    RmMeasuredBoth { value, std_dev, marker: core::marker::PhantomData }
}

/// Narrowing holder so one `arm!` serves both precisions.
struct RmMeasuredBoth<T> {
    value: f64,
    std_dev: f64,
    marker: core::marker::PhantomData<T>,
}
