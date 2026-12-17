package fluidparticles

func checkDiameterRatio[T Float](ratio T) error {
	if err := checkPositive("diameter_ratio", ratio); err != nil {
		return err
	}
	if ratio > fromF64[T](0.5) {
		return &OutOfRangeError{"diameter_ratio", "must be at most 0.5"}
	}
	return nil
}

// RandomBedVoidageJeschar returns 0.375+0.34*d/D (dimensionless) for d/D in (0,0.5].
// Errors: InvalidInputError, OutOfRangeError.
func RandomBedVoidageJeschar[T Float](diameterRatio T) (T, error) {
	if err := checkDiameterRatio(diameterRatio); err != nil {
		return 0, err
	}
	return fromF64[T](0.375) + T(fromF64[T](0.34)*diameterRatio), nil
}

// RandomBedVoidageDixon returns 0.4+0.05*r+0.412*r^2 (dimensionless) for r=d/D in (0,0.5].
// Errors: InvalidInputError, OutOfRangeError.
func RandomBedVoidageDixon[T Float](diameterRatio T) (T, error) {
	if err := checkDiameterRatio(diameterRatio); err != nil {
		return 0, err
	}
	linear := fromF64[T](0.05) + T(fromF64[T](0.412)*diameterRatio)
	return fromF64[T](0.4) + T(linear*diameterRatio), nil
}
