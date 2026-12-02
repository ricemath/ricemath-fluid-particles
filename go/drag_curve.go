package fluidparticles

// CliftGauvinDragCoefficient returns dimensionless Cd = (24/re)(1+0.152 re^0.677)
// + 0.417/(1+5070 re^-0.94), 0 < re <= 3e5. Errors: InvalidInputError for
// nonfinite/nonpositive re, OutOfRangeError above range, NoValueError on overflow.
func CliftGauvinDragCoefficient[T Float](re T) (T, error) {
	if err := checkReynolds(re, 3e5); err != nil {
		return 0, err
	}
	s := fromF64[T](24) / re
	viscous := 1 + T(fromF64[T](0.152)*powf(re, fromF64[T](0.677)))
	wake := fromF64[T](0.417) / (1 + T(fromF64[T](5070)*powf(re, fromF64[T](-0.94))))
	return value(T(s*viscous) + wake)
}

// HaiderLevenspielDragCoefficient returns dimensionless Cd = (24/re)(1+0.1806 re^0.6459)
// + 0.4251 re/(re+6880.95), 0 < re <= 2.6e5. Errors: InvalidInputError for
// nonfinite/nonpositive re, OutOfRangeError above range, NoValueError on overflow.
func HaiderLevenspielDragCoefficient[T Float](re T) (T, error) {
	if err := checkReynolds(re, 2.6e5); err != nil {
		return 0, err
	}
	s := fromF64[T](24) / re
	viscous := 1 + T(fromF64[T](0.1806)*powf(re, fromF64[T](0.6459)))
	wake := fromF64[T](0.4251) * re / (re + fromF64[T](6880.95))
	return value(T(s*viscous) + wake)
}

// MorrisonDragCoefficient returns dimensionless Cd = 24/re + 2.6a/(1+a^1.52)
// + 0.411x^0.06/(1+x^8) + re^0.8/461000, a=re/5, x=re/263000, 0 < re <= 1e6.
// Errors: InvalidInputError for nonfinite/nonpositive re, OutOfRangeError above
// range, NoValueError on overflow.
func MorrisonDragCoefficient[T Float](re T) (T, error) {
	if err := checkReynolds(re, 1e6); err != nil {
		return 0, err
	}
	s, a, x := fromF64[T](24)/re, re/fromF64[T](5), re/fromF64[T](263000)
	second := fromF64[T](2.6) * a / (1 + powf(a, fromF64[T](1.52)))
	third := fromF64[T](0.411) * powf(x, fromF64[T](0.06)) / (1 + powf(x, fromF64[T](8)))
	fourth := powf(re, fromF64[T](0.8)) / fromF64[T](461000)
	return value(((s + second) + third) + fourth)
}

// AlmedeijDragCoefficient returns dimensionless Cd = (1/(1/(p1+p2)+1/p3)+p4)^0.1,
// p1=(24/re)^10+(21re^-0.67)^10+(4re^-0.33)^10+0.4^10,
// p2=1/((0.148re^0.11)^-10+0.5^-10), p3=(1.57e8re^-1.625)^10,
// p4=1/((6e-17re^2.63)^-10+0.2^-10), 0 < re <= 1e6. Errors: InvalidInputError
// for nonfinite/nonpositive re, OutOfRangeError above range, NoValueError on overflow.
func AlmedeijDragCoefficient[T Float](re T) (T, error) {
	if err := checkReynolds(re, 1e6); err != nil {
		return 0, err
	}
	ten := fromF64[T](10)
	a, b, c, d := fromF64[T](24)/re, fromF64[T](21)*powf(re, fromF64[T](-0.67)), fromF64[T](4)*powf(re, fromF64[T](-0.33)), fromF64[T](0.4)
	m := fmax(fmax(fmax(a, b), c), d)
	p1 := powf(a/m, ten) + powf(b/m, ten) + powf(c/m, ten) + powf(d/m, ten)
	scale := powf(m, ten)
	p2 := 1 / (powf(fromF64[T](0.148)*powf(re, fromF64[T](0.11)), -ten) + powf(fromF64[T](0.5), -ten))
	s1 := p1 + p2/scale
	s3 := powf(fromF64[T](1.57e8)*powf(re, fromF64[T](-1.625))/m, ten)
	p4 := 1 / (powf(fromF64[T](6e-17)*powf(re, fromF64[T](2.63)), -ten) + powf(fromF64[T](0.2), -ten))
	sum := 1/(1/s1+1/s3) + p4/scale
	return value(m * powf(sum, fromF64[T](0.1)))
}

// CeylanDragCoefficient returns dimensionless Cd = 1-0.5exp(0.182)
// +10.11re^(-2/3)exp(0.952re^-0.25)-0.03859re^(-4/3)exp(1.30re^-0.5)
// +0.037e-4re exp(-0.125e-4re)-0.116e-10re^2 exp(-0.444e-5re), 0.1 <= re <= 1e6.
// Errors: InvalidInputError for nonfinite/nonpositive re, OutOfRangeError outside
// range, NoValueError for a nonfinite result.
func CeylanDragCoefficient[T Float](re T) (T, error) {
	if err := checkReynolds(re, 1e6); err != nil {
		return 0, err
	}
	if re < fromF64[T](0.1) {
		return 0, &OutOfRangeError{"re", "below the lower end of the stated range of the correlation"}
	}
	first := 1 - T(fromF64[T](0.5)*exp(fromF64[T](0.182)))
	second := fromF64[T](10.11) * powf(re, fromF64[T](-2.0/3)) * exp(fromF64[T](0.952)*powf(re, fromF64[T](-0.25)))
	third := fromF64[T](0.03859) * powf(re, fromF64[T](-4.0/3)) * exp(fromF64[T](1.30)*powf(re, fromF64[T](-0.5)))
	fourth := fromF64[T](0.037e-4) * re * exp(fromF64[T](-0.125e-4)*re)
	fifth := fromF64[T](0.116e-10) * re * re * exp(fromF64[T](-0.444e-5)*re)
	return value((((first + second) - third) + fourth) - fifth)
}
