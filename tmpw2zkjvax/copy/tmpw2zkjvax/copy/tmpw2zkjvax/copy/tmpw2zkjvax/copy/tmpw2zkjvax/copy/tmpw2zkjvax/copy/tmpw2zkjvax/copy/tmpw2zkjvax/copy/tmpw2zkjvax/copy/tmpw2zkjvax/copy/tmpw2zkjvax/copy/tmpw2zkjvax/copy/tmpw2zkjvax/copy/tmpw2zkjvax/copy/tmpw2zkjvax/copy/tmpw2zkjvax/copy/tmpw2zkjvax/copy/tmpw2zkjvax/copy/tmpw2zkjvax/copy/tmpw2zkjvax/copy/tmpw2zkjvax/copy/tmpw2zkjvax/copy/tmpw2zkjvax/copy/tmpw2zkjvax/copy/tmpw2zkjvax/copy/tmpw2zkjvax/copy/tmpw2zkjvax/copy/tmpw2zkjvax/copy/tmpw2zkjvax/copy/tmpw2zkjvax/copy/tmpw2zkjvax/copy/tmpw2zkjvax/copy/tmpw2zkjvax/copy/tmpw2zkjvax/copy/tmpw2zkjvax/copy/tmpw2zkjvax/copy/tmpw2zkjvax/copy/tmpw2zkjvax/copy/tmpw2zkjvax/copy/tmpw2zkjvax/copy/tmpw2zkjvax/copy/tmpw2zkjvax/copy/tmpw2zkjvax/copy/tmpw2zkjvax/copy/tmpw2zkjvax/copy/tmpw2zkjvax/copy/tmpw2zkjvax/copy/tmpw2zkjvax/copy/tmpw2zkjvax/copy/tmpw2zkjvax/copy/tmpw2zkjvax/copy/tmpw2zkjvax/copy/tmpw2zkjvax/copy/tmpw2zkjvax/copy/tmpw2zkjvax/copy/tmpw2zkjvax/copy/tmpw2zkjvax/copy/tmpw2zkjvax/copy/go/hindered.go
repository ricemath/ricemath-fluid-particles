package fluidparticles

// RichardsonZakiExponent returns the dimensionless exponent for dimensionless re
// and particle/vessel diameter wallRatio in [0,1): 4.65+19.5w below Re 0.2,
// (4.35+17.5w)Re^-0.03 below 1, (4.45+18w)Re^-0.1 below 200,
// 4.45Re^-0.1 below 500, and 2.39 thereafter.
// Errors: InvalidInputError for nonfinite/negative re or invalid wall_ratio,
// checked in argument order; NoValueError for a nonfinite result.
func RichardsonZakiExponent[T Float](re T, wallRatio T) (T, error) {
	if err := checkNonNegative("re", re); err != nil {
		return 0, err
	}
	if err := checkWallRatio(wallRatio); err != nil {
		return 0, err
	}
	var n T
	switch {
	case re < fromF64[T](0.2):
		n = fromF64[T](4.65) + T(fromF64[T](19.5)*wallRatio)
	case re < 1:
		n = (fromF64[T](4.35) + T(fromF64[T](17.5)*wallRatio)) * powf(re, fromF64[T](-0.03))
	case re < 200:
		n = (fromF64[T](4.45) + T(fromF64[T](18)*wallRatio)) * powf(re, fromF64[T](-0.1))
	case re < 500:
		n = fromF64[T](4.45) * powf(re, fromF64[T](-0.1))
	default:
		n = fromF64[T](2.39)
	}
	return value(n)
}

// GarsideAlDibouniExponent returns the dimensionless exponent (5.1+2.7a)/(1+a),
// a=0.1Re^0.9, for dimensionless re >= 0.
// Errors: InvalidInputError for nonfinite/negative re; NoValueError for a nonfinite result.
func GarsideAlDibouniExponent[T Float](re T) (T, error) {
	if err := checkNonNegative("re", re); err != nil {
		return 0, err
	}
	a := fromF64[T](0.1) * powf(re, fromF64[T](0.9))
	return value((fromF64[T](5.1) + T(fromF64[T](2.7)*a)) / (1 + a))
}

// RoweExponent returns the dimensionless exponent (4.7+0.41b)/(1+0.175b),
// b=Re^0.75, for dimensionless re >= 0.
// Errors: InvalidInputError for nonfinite/negative re; NoValueError for a nonfinite result.
func RoweExponent[T Float](re T) (T, error) {
	if err := checkNonNegative("re", re); err != nil {
		return 0, err
	}
	b := powf(re, fromF64[T](0.75))
	return value((fromF64[T](4.7) + T(fromF64[T](0.41)*b)) / (1 + T(fromF64[T](0.175)*b)))
}

// HinderedSettlingVelocity returns vTerminal*voidage^n in the velocity units of
// vTerminal, preserving its sign. Voidage in (0,1] and n >= 0 are dimensionless.
// Errors: InvalidInputError for nonfinite v_terminal, invalid voidage or
// nonfinite/negative n, in argument order; NoValueError for a nonfinite result.
func HinderedSettlingVelocity[T Float](vTerminal T, voidage T, n T) (T, error) {
	if err := checkFinite("v_terminal", vTerminal); err != nil {
		return 0, err
	}
	if err := checkPositive("voidage", voidage); err != nil {
		return 0, err
	}
	if voidage > 1 {
		return 0, &InvalidInputError{"voidage", "must be at most 1"}
	}
	if err := checkNonNegative("n", n); err != nil {
		return 0, err
	}
	return value(vTerminal * powf(voidage, n))
}

// ExpandedBedVoidage returns dimensionless (velocity/vTerminal)^(1/n).
// Velocity >= 0 and vTerminal > 0 use matching velocity units; n > 0 is dimensionless.
// Errors: InvalidInputError for nonfinite or out-of-domain arguments, in argument
// order; NoValueError if velocity exceeds v_terminal or the result is nonfinite.
func ExpandedBedVoidage[T Float](velocity T, vTerminal T, n T) (T, error) {
	if err := checkNonNegative("velocity", velocity); err != nil {
		return 0, err
	}
	if err := checkPositive("v_terminal", vTerminal); err != nil {
		return 0, err
	}
	if err := checkPositive("n", n); err != nil {
		return 0, err
	}
	if velocity > vTerminal {
		return 0, &NoValueError{"the velocity exceeds the terminal velocity; particles are carried out"}
	}
	return value(powf(velocity/vTerminal, 1/n))
}

func checkWallRatio[T Float](wallRatio T) error {
	if err := checkNonNegative("wall_ratio", wallRatio); err != nil {
		return err
	}
	if wallRatio >= 1 {
		return &InvalidInputError{"wall_ratio", "must be less than 1"}
	}
	return nil
}

// FrancisWallFactor returns dimensionless ((1-w)/(1-0.475w))^4, where
// wallRatio is particle/tube diameter in [0,1), using matching diameter units.
// Errors: InvalidInputError for invalid wall_ratio; NoValueError for a nonfinite result.
func FrancisWallFactor[T Float](wallRatio T) (T, error) {
	if err := checkWallRatio(wallRatio); err != nil {
		return 0, err
	}
	base := (1 - wallRatio) / (1 - T(fromF64[T](0.475)*wallRatio))
	square := base * base
	return value(square * square)
}

// HabermanSayreWallFactor returns dimensionless
// (1-2.105w+2.0865w^3-1.7068w^5+0.72603w^6)/(1-0.75857w^5), where
// wallRatio is particle/tube diameter in [0,1), using matching diameter units.
// Errors: InvalidInputError for invalid wall_ratio; NoValueError for a nonfinite result.
func HabermanSayreWallFactor[T Float](wallRatio T) (T, error) {
	if err := checkWallRatio(wallRatio); err != nil {
		return 0, err
	}
	w := wallRatio
	high := (T(fromF64[T](0.72603)*w) - fromF64[T](1.7068)) * w * w
	middle := (high + fromF64[T](2.0865)) * w * w
	numerator := T((middle-fromF64[T](2.105))*w) + 1
	return value(numerator / (1 - T(fromF64[T](0.75857)*w*w*w*w*w)))
}

// MunroeWallFactor returns dimensionless 1-w^1.5, where wallRatio is
// particle/tube diameter in [0,1), using matching diameter units.
// Errors: InvalidInputError for invalid wall_ratio; NoValueError for a nonfinite result.
func MunroeWallFactor[T Float](wallRatio T) (T, error) {
	if err := checkWallRatio(wallRatio); err != nil {
		return 0, err
	}
	return value(1 - powf(wallRatio, fromF64[T](1.5)))
}

// DiFeliceWallFactor returns dimensionless ((1-w)/(1-0.33w))^a,
// a=(3.3+0.085Re)/(1+0.1Re), for dimensionless re >= 0 and particle/tube
// diameter wallRatio in [0,1), using matching diameter units.
// Errors: InvalidInputError for invalid arguments, in argument order;
// NoValueError for a nonfinite result.
func DiFeliceWallFactor[T Float](re T, wallRatio T) (T, error) {
	if err := checkNonNegative("re", re); err != nil {
		return 0, err
	}
	if err := checkWallRatio(wallRatio); err != nil {
		return 0, err
	}
	exponent := (fromF64[T](3.3) + T(fromF64[T](0.085)*re)) / (1 + T(fromF64[T](0.1)*re))
	base := (1 - wallRatio) / (1 - T(fromF64[T](0.33)*wallRatio))
	return value(powf(base, exponent))
}
