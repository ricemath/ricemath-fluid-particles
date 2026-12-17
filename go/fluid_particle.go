package fluidparticles

func densityDifference[T Float](rhoParticle, rhoFluid T) (T, error) {
	if err := checkPositive("rho_particle", rhoParticle); err != nil {
		return 0, err
	}
	if err := checkPositive("rho_fluid", rhoFluid); err != nil {
		return 0, err
	}
	return abs(rhoParticle - rhoFluid), nil
}

// EotvosNumber returns g*|drho|*d*(d/sigma) (dimensionless).
// Errors: InvalidInputError for nonpositive arguments; NoValueError.
func EotvosNumber[T Float](diameter, rhoParticle, rhoFluid, surfaceTension, g T) (T, error) {
	if err := checkPositive("diameter", diameter); err != nil {
		return 0, err
	}
	drho, err := densityDifference(rhoParticle, rhoFluid)
	if err != nil {
		return 0, err
	}
	if err := checkPositive("surface_tension", surfaceTension); err != nil {
		return 0, err
	}
	if err := checkPositive("g", g); err != nil {
		return 0, err
	}
	return value(g * drho * diameter * (diameter / surfaceTension))
}

// MortonNumber returns g*(|drho|/sigma)*(mu/sigma)^2*(mu/rhoFluid)^2 (dimensionless).
// Errors: InvalidInputError for nonpositive arguments; NoValueError.
func MortonNumber[T Float](rhoParticle, rhoFluid, mu, surfaceTension, g T) (T, error) {
	drho, err := densityDifference(rhoParticle, rhoFluid)
	if err != nil {
		return 0, err
	}
	if err := checkPositive("mu", mu); err != nil {
		return 0, err
	}
	if err := checkPositive("surface_tension", surfaceTension); err != nil {
		return 0, err
	}
	if err := checkPositive("g", g); err != nil {
		return 0, err
	}
	a := mu / surfaceTension
	b := mu / rhoFluid
	return value(g * (drho / surfaceTension) * (a * a) * (b * b))
}

// MendelsonBubbleVelocity returns sqrt(2*sigma/(rho*d)+g*d/2) in m/s.
// Errors: InvalidInputError for nonpositive arguments; NoValueError.
func MendelsonBubbleVelocity[T Float](diameter, rhoFluid, surfaceTension, g T) (T, error) {
	if err := checkPositive("diameter", diameter); err != nil {
		return 0, err
	}
	if err := checkPositive("rho_fluid", rhoFluid); err != nil {
		return 0, err
	}
	if err := checkPositive("surface_tension", surfaceTension); err != nil {
		return 0, err
	}
	if err := checkPositive("g", g); err != nil {
		return 0, err
	}
	return value(sqrt(2*surfaceTension/rhoFluid/diameter + g*diameter*fromF64[T](0.5)))
}

// DaviesTaylorBubbleVelocity returns (2/3)*sqrt(g*R) in m/s.
// Errors: InvalidInputError for nonpositive arguments; NoValueError.
func DaviesTaylorBubbleVelocity[T Float](curvatureRadius, g T) (T, error) {
	if err := checkPositive("curvature_radius", curvatureRadius); err != nil {
		return 0, err
	}
	if err := checkPositive("g", g); err != nil {
		return 0, err
	}
	return value(2 * sqrt(g*curvatureRadius) / fromF64[T](3))
}

func tomiyama[T Float](re, eotvos T, lead, limit float64, capped bool) (T, error) {
	if err := checkPositive("re", re); err != nil {
		return 0, err
	}
	if err := checkNonNegative("eotvos", eotvos); err != nil {
		return 0, err
	}
	c := fromF64[T]
	viscous := c(lead) / re * (1 + c(0.15)*powf(re, c(0.687)))
	if capped {
		viscous = fmin(viscous, c(limit)/re)
	}
	return value(fmax(viscous, c(8)/c(3)*(eotvos/(eotvos+c(4)))))
}

// BubbleDragCoefficientTomiyamaClean returns the drag coefficient of a clean bubble.
// Errors: InvalidInputError for re <= 0 or negative eotvos; NoValueError.
func BubbleDragCoefficientTomiyamaClean[T Float](re, eotvos T) (T, error) {
	return tomiyama(re, eotvos, 16, 48, true)
}

// BubbleDragCoefficientTomiyamaContaminated returns the drag coefficient of a contaminated bubble.
// Errors: InvalidInputError for re <= 0 or negative eotvos; NoValueError.
func BubbleDragCoefficientTomiyamaContaminated[T Float](re, eotvos T) (T, error) {
	return tomiyama(re, eotvos, 24, 0, false)
}

// DistortedDragCoefficientIshiiZuber returns (2/3)*sqrt(Eo).
// Errors: InvalidInputError for eotvos <= 0; NoValueError.
func DistortedDragCoefficientIshiiZuber[T Float](eotvos T) (T, error) {
	if err := checkPositive("eotvos", eotvos); err != nil {
		return 0, err
	}
	return value(2 * sqrt(eotvos) / fromF64[T](3))
}

// GraceTerminalVelocity returns the terminal velocity of a drop or bubble (m/s)
// for Morton number below 1e-3, Eo < 40, H > 2 and Re > 0.1.
// Errors: InvalidInputError, OutOfRangeError, NoValueError.
func GraceTerminalVelocity[T Float](diameter, rhoParticle, rhoFluid, mu, surfaceTension, g T) (T, error) {
	eo, err := EotvosNumber(diameter, rhoParticle, rhoFluid, surfaceTension, g)
	if err != nil {
		return 0, err
	}
	mo, err := MortonNumber(rhoParticle, rhoFluid, mu, surfaceTension, g)
	if err != nil {
		return 0, err
	}
	c := fromF64[T]
	if mo <= 0 {
		return 0, &InvalidInputError{"rho_particle", "the Morton number must be greater than 0"}
	}
	if mo >= c(1e-3) {
		return 0, &OutOfRangeError{"mu", "the Morton number must be below 1e-3"}
	}
	outside := &OutOfRangeError{"diameter", "needs Eo < 40, H > 2 and Re > 0.1"}
	group := powf(mo, c(-0.149))
	h := c(4) / c(3) * eo * group * powf(mu/c(0.0009), c(-0.14))
	if eo >= c(40) || h <= 2 {
		return 0, outside
	}
	var j T
	if h <= c(59.3) {
		j = c(0.94) * powf(h, c(0.757))
	} else {
		j = c(3.42) * powf(h, c(0.441))
	}
	re := group * (j - c(0.857))
	if re <= c(0.1) {
		return 0, outside
	}
	return value(mu / rhoFluid / diameter * re)
}
