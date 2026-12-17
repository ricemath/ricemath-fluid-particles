package fluidparticles

import "strings"

// checkPositives checks that every value is positive; names is a comma list.
func checkPositives[T Float](names string, vals ...T) error {
	for i, n := range strings.Split(names, ",") {
		if err := checkPositive(n, vals[i]); err != nil {
			return err
		}
	}
	return nil
}

func checkFlowIndex[T Float](n T) error {
	if err := checkPositive("flow_index", n); err != nil {
		return err
	}
	if n < fromF64[T](0.1) || n > 1 {
		return &OutOfRangeError{"flow_index", "must be from 0.1 to 1"}
	}
	return nil
}

func powerLawCorrection[T Float](n T, amu bool) T {
	c := fromF64[T]
	power := powf(c(3), c(1.5)*(n-1))
	tail := (n + 2) * (2*n + 1)
	if amu {
		top := (((c(33)*n-c(63))*n-c(11))*n+c(97))*n + c(16)
		return power * top / (c(4) * n * (n + 1) * tail)
	}
	return power * ((c(29)-c(22)*n)*n + 2) / (n * tail)
}

func powerLawDrag[T Float](re, n T, amu bool) (T, error) {
	if err := checkReynolds(re, 1); err != nil {
		return 0, err
	}
	if err := checkFlowIndex(n); err != nil {
		return 0, err
	}
	return value(fromF64[T](24) * powerLawCorrection(n, amu) / re)
}

func powerLawTerminal[T Float](diameter, rhoParticle, rhoFluid, consistency, n, g T, amu bool) (T, error) {
	if err := checkPositives("diameter,rho_particle,rho_fluid,consistency,g",
		diameter, rhoParticle, rhoFluid, consistency, g); err != nil {
		return 0, err
	}
	if err := checkFlowIndex(n); err != nil {
		return 0, err
	}
	if rhoParticle < rhoFluid {
		return 0, &InvalidInputError{"rho_particle", "must be at least the fluid density"}
	}
	base := g * (rhoParticle - rhoFluid) / consistency * powf(diameter, n+1) /
		(fromF64[T](18) * powerLawCorrection(n, amu))
	speed, err := value(powf(base, 1/n))
	if err != nil {
		return 0, err
	}
	re := rhoFluid * powf(speed, 2-n) * powf(diameter, n) / consistency
	if re > 1 {
		return 0, &OutOfRangeError{"diameter", "the Reynolds number is above 1 (not creeping flow)"}
	}
	return speed, nil
}

// PowerLawParticleReynoldsNumber returns rho*|v|^(2-n)*d^n/K (dimensionless).
func PowerLawParticleReynoldsNumber[T Float](velocity, diameter, rhoFluid, consistency, flowIndex T) (T, error) {
	if err := checkNonNegative("velocity", abs(velocity)); err != nil {
		return 0, err
	}
	if err := checkPositives("diameter,rho_fluid,consistency,flow_index",
		diameter, rhoFluid, consistency, flowIndex); err != nil {
		return 0, err
	}
	speed := powf(abs(velocity), 2-flowIndex)
	return value(rhoFluid / consistency * speed * powf(diameter, flowIndex))
}

// PowerLawDragCoefficientAMU returns the creeping-flow power-law drag coefficient
func PowerLawDragCoefficientAMU[T Float](re, flowIndex T) (T, error) {
	return powerLawDrag(re, flowIndex, true)
}

// PowerLawDragCoefficientKMY is PowerLawDragCoefficientAMU with the KMY factor.
func PowerLawDragCoefficientKMY[T Float](re, flowIndex T) (T, error) {
	return powerLawDrag(re, flowIndex, false)
}

// PowerLawTerminalVelocityAMU returns the creeping-flow terminal velocity in a power-law fluid.
func PowerLawTerminalVelocityAMU[T Float](diameter, rhoParticle, rhoFluid, consistency, flowIndex, g T) (T, error) {
	return powerLawTerminal(diameter, rhoParticle, rhoFluid, consistency, flowIndex, g, true)
}

// PowerLawTerminalVelocityKMY is PowerLawTerminalVelocityAMU with the KMY factor.
func PowerLawTerminalVelocityKMY[T Float](diameter, rhoParticle, rhoFluid, consistency, flowIndex, g T) (T, error) {
	return powerLawTerminal(diameter, rhoParticle, rhoFluid, consistency, flowIndex, g, false)
}

// GravityYieldNumber returns yieldStress/(g*d*|rhoParticle-rhoFluid|) (dimensionless).
func GravityYieldNumber[T Float](yieldStress, diameter, rhoParticle, rhoFluid, g T) (T, error) {
	if err := checkNonNegative("yield_stress", yieldStress); err != nil {
		return 0, err
	}
	if err := checkPositives("diameter,rho_particle,rho_fluid,g", diameter, rhoParticle, rhoFluid, g); err != nil {
		return 0, err
	}
	drho := abs(rhoParticle - rhoFluid)
	if drho <= 0 {
		return 0, &InvalidInputError{"rho_particle", "must differ from the fluid density"}
	}
	return value(yieldStress / (g * diameter * drho))
}
