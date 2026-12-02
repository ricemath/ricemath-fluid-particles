package fluidparticles

import "math"

// Abs and the conversions are exact; sqrt is correctly rounded (also for float32).
// Exp, exp_m1, ln, log10 and powf use Go math algorithms rather than Rust libm;
// float32 calls compute in float64 and round back, agreeing within fixture bounds.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return T(0x1p-23)
	}
	return T(0x1p-52)
}
func fromF64[T Float](v float64) T { return T(v) }
func fmin[T Float](a, b T) T {
	if a < b {
		return a
	}
	return b
}

func fmax[T Float](a, b T) T {
	if a > b {
		return a
	}
	return b
}
func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func abs[T Float](x T) T         { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T         { return T(math.Exp(float64(x))) }

//nolint:revive // Matches the explicitly required Rust helper spelling.
func exp_m1[T Float](x T) T  { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T      { return T(math.Log(float64(x))) }
func log10[T Float](x T) T   { return T(math.Log10(float64(x))) }
func powf[T Float](x, p T) T { return T(math.Pow(float64(x), float64(p))) }
func inputCheck(prior error, ok bool, name, reason string) error {
	if prior != nil {
		return prior
	}
	if !ok {
		return &InvalidInputError{name, reason}
	}
	return nil
}

func checkFinite[T Float](name string, v T) error {
	return inputCheck(nil, isFinite(v), name, "must be finite")
}

func checkNonNegative[T Float](name string, v T) error {
	return inputCheck(checkFinite(name, v), v >= 0, name, "must be at least 0")
}

func checkPositive[T Float](name string, v T) error {
	return inputCheck(checkNonNegative(name, v), v > 0, name, "must be greater than 0")
}

func checkOpenUnit[T Float](name string, v T) error {
	return inputCheck(checkPositive(name, v), v < 1, name, "must be less than 1")
}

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
