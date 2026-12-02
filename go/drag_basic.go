package fluidparticles

// StokesDragCoefficient returns dimensionless Cd = 24/re for 0 < re <= 1. Errors: InvalidInputError for nonfinite/nonpositive re, OutOfRangeError above the range, and NoValueError for a nonfinite result.
func StokesDragCoefficient[T Float](re T) (T, error) {
	if err := checkReynolds(re, 1); err != nil {
		return 0, err
	}
	return value((fromF64[T](24) / re) * fromF64[T](1 + 0x1p-40))
}

// OseenDragCoefficient returns dimensionless Cd = 24/re + 4.5 for 0 < re <= 5. Errors: InvalidInputError for nonfinite/nonpositive re, OutOfRangeError above the range, and NoValueError for a nonfinite result.
func OseenDragCoefficient[T Float](re T) (T, error) {
	if err := checkReynolds(re, 5); err != nil {
		return 0, err
	}
	return value(fromF64[T](24)/re + fromF64[T](4.5))
}

// SchillerNaumannDragCoefficient returns dimensionless Cd = (24/re)(1+0.15 re^0.687) for 0 < re <= 1000. Errors: InvalidInputError for nonfinite/nonpositive re, OutOfRangeError above the range, NoValueError for a nonfinite result.
func SchillerNaumannDragCoefficient[T Float](re T) (T, error) {
	if err := checkReynolds(re, 1000); err != nil {
		return 0, err
	}
	s := fromF64[T](24) / re
	return value(s * (1 + T(fromF64[T](0.15)*powf(re, fromF64[T](0.687)))))
}
