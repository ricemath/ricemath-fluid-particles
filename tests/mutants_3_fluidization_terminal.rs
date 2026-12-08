//! Tests that kill the mutants of `src/fluidization.rs` and `src/terminal.rs` that the other
//! tests did not catch. See `docs/mutants/3-fluidization-terminal.md`.

use core::cell::Cell;
use ricemath_fluid_particles::fluidization::wen_yu_voidage_viscous;
use ricemath_fluid_particles::{Error, Float, terminal_reynolds_number};

/// The adjacent representable values of a positive value.
trait Adjacent: Float + core::fmt::Debug {
    fn down(self) -> Self;
    fn up(self) -> Self;
}
impl Adjacent for f32 {
    fn down(self) -> Self {
        Self::from_bits(self.to_bits() - 1)
    }
    fn up(self) -> Self {
        Self::from_bits(self.to_bits() + 1)
    }
}
impl Adjacent for f64 {
    fn down(self) -> Self {
        Self::from_bits(self.to_bits() - 1)
    }
    fn up(self) -> Self {
        Self::from_bits(self.to_bits() + 1)
    }
}

/// The Wen-Yu viscous-limit balance `150 (1 - e) - (2 * 33.7 / 0.0408) phi^2 e^3`, in the
/// precision `T`. It is positive below the root and negative above it.
fn balance<T: Float>(phi: T, e: T) -> T {
    let k = T::from_f64(2.0 * 33.7 / 0.0408) * (phi * phi);
    T::from_f64(150.0) * (T::ONE - e) - k * e * e * e
}

/// Checks the bisection contract at one sphericity: the result is one end of a bracket of
/// two adjacent values `[lo, next(lo)]` where the balance is `>= 0` at `lo` and `< 0` at
/// `next(lo)`. So a value where the balance is exactly 0 belongs to the low end. Returns
/// true when the balance is exactly 0 at the result or at a neighbour (a tie point).
fn check_bracket<T: Adjacent>(phi: T) -> bool {
    let r = wen_yu_voidage_viscous(phi).unwrap();
    assert!(r > T::ZERO && r < T::ONE, "phi {phi:?}: voidage {r:?}");
    let (b_down, b_r, b_up) = (
        balance(phi, r.down()),
        balance(phi, r),
        balance(phi, r.up()),
    );
    let low_end = b_r >= T::ZERO && b_up < T::ZERO;
    let high_end = b_down >= T::ZERO && b_r < T::ZERO;
    assert!(
        low_end || high_end,
        "phi {phi:?}: voidage {r:?} is not an end of a [>= 0, < 0] bracket \
         (balance {b_down:?}, {b_r:?}, {b_up:?})"
    );
    b_down == T::ZERO || b_r == T::ZERO || b_up == T::ZERO
}

/// Sweeps sphericity `k / 1000` for `k` in `1..=1000` and counts the tie points.
fn sweep<T: Adjacent>() -> u32 {
    let mut ties = 0;
    for k in 1..=1000u16 {
        if check_bracket(T::from_f64(f64::from(k) / 1000.0)) {
            ties += 1;
        }
    }
    ties
}

/// Kills `<` to `<=` in `wen_yu_voidage_viscous`: at a voidage where the balance is exactly 0
/// in the working precision, the real code keeps it as the low end (balance `>= 0`), while
/// the mutant moves the high end onto it and returns the value one step below.
#[test]
fn viscous_voidage_tie_points_belong_to_the_low_end_f32() {
    assert!(sweep::<f32>() > 0, "the sweep has no exact tie point");
}

/// The same contract in `f64`.
#[test]
fn viscous_voidage_tie_points_belong_to_the_low_end_f64() {
    assert!(sweep::<f64>() > 0, "the sweep has no exact tie point");
}

/// Supports the equivalent-mutant entry for `halvings += 1` to `halvings *= 1` in
/// `terminal_reynolds_number`: with a drag law whose force balance is never below the target,
/// the search for the lower bracket ends at the underflow check, after fewer than the 2200
/// halvings of the limit, even from the largest start that the inputs allow.
#[test]
fn lower_bracket_search_stops_at_underflow_before_the_halving_limit() {
    let calls = Cell::new(0u32);
    let drag = |_re: f64| -> Result<f64, Error> {
        calls.set(calls.get() + 1);
        Ok(f64::INFINITY)
    };
    let got = terminal_reynolds_number(f64::MAX / 4.0, f64::MAX, drag);
    match got {
        Err(Error::NoValue { reason }) => assert!(reason.contains("underflowed"), "{reason}"),
        other => panic!("expected the underflow NoValue, got {other:?}"),
    }
    // One call at the first `hi`, then one per lower-bracket test until `lo` is 0.
    assert!(
        calls.get() > 1000 && calls.get() < 2200,
        "drag calls {}",
        calls.get()
    );

    let calls32 = Cell::new(0u32);
    let drag32 = |_re: f32| -> Result<f32, Error> {
        calls32.set(calls32.get() + 1);
        Ok(f32::INFINITY)
    };
    let got32 = terminal_reynolds_number(f32::MAX / 4.0, f32::MAX, drag32);
    assert!(matches!(got32, Err(Error::NoValue { .. })), "{got32:?}");
    assert!(
        calls32.get() > 100 && calls32.get() < 2200,
        "drag calls {}",
        calls32.get()
    );
}
