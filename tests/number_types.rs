//! The exact input numbers of the public API: integers, ratios and pairs (`ExactNumber`).

use ricemath_fluid_particles::{ExactNumber, Fraction};

#[test]
fn integer_2_53_plus_1_is_refused_as_f64() {
    // Given the integer 2^53 + 1, when it is changed to f64, then the result is None, not a rounded number.
    assert_eq!((9_007_199_254_740_992_i64 + 1).to_f64(), None);
}

#[test]
fn pair_one_third_equals_the_fraction_one_third() {
    // Given the pair (1, 3) and the Fraction 1/3, when both are read, then they are equal.
    let third = Fraction::new(1, 3).unwrap();
    assert_eq!((1_i64, 3_i64).to_fraction(), Some(third));
}

#[test]
fn pair_with_zero_denominator_is_refused() {
    assert_eq!((1_i64, 0_i64).to_fraction(), None);
}
