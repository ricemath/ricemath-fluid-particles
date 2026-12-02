package fluidparticles

import "math"

// Abs and widening to float64 are exact; narrowing rounds to nearest.
// Sqrt is correctly rounded and matches libm (also for float32).
// Exp, expM1, ln, log10 and powf use Go math algorithms rather than Rust libm;
// float32 calls compute in float64 and round back, agreeing within fixture bounds.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func choose[T Float](condition bool, a, b T) T {
	if condition {
		return a
	}
	return b
}
func epsilon[T Float]() T          { return choose(is32[T](), T(0x1p-23), T(0x1p-52)) }
func fromF64[T Float](v float64) T { return T(v) }
func fmin[T Float](a, b T) T       { return choose(a < b, a, b) }
func fmax[T Float](a, b T) T       { return choose(a > b, a, b) }
func isNaN[T Float](x T) bool      { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool   { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T           { return T(math.Exp(float64(x))) }
func expM1[T Float](x T) T         { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T            { return T(math.Log(float64(x))) }
func log10[T Float](x T) T         { return T(math.Log10(float64(x))) }
func powf[T Float](x, p T) T       { return T(math.Pow(float64(x), float64(p))) }

// Check domains in the same order as Rust: finite, nonnegative, positive, open unit.
func checkDomain[T Float](name string, v T, level int) error {
	checks := [...]bool{isFinite(v), level < 1 || v >= 0, level < 2 || v > 0, level < 3 || v < 1}
	for i, ok := range checks {
		if !ok {
			return &InvalidInputError{name, [...]string{"must be finite", "must be at least 0", "must be greater than 0", "must be less than 1"}[i]}
		}
	}
	return nil
}
func checkFinite[T Float](n string, v T) error      { return checkDomain(n, v, 0) }
func checkNonNegative[T Float](n string, v T) error { return checkDomain(n, v, 1) }
func checkPositive[T Float](n string, v T) error    { return checkDomain(n, v, 2) }
func checkOpenUnit[T Float](n string, v T) error    { return checkDomain(n, v, 3) }
func checkReynolds[T Float](re T, top float64) error {
	if err := checkPositive("re", re); err != nil {
		return err
	}
	if re > fromF64[T](top) {
		return &OutOfRangeError{"re", "above the upper end of the stated range of the correlation"}
	}
	return nil
}

func value[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{"the result is not a finite value of the type"}
	}
	return v, nil
}
