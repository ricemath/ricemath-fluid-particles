package fluidparticles

func checkBedInputs[T Float](diameter, voidage, flow, rhoFluid, mu T, flowName string) error {
	if err := checkPositive("diameter", diameter); err != nil {
		return err
	}
	if err := checkOpenUnit("voidage", voidage); err != nil {
		return err
	}
	if err := checkNonNegative(flowName, flow); err != nil {
		return err
	}
	if err := checkPositive("rho_fluid", rhoFluid); err != nil {
		return err
	}
	return checkPositive("mu", mu)
}

// ErgunPressureGradient returns (m/e^3)(v/d)(150 mu m/d + 1.75 rho_f v), m=1-e.
// Use consistent units; SI inputs m, m/s, kg/m^3, Pa s give Pa/m.
// Errors: InvalidInputError for nonpositive diameter, density or viscosity,
// voidage outside (0,1), or negative velocity, including nonfinite inputs;
// NoValueError for a nonfinite result. Checks follow argument order.
func ErgunPressureGradient[T Float](diameter T, voidage T, velocity T, rhoFluid T, mu T) (T, error) {
	if err := checkBedInputs(diameter, voidage, velocity, rhoFluid, mu, "velocity"); err != nil {
		return 0, err
	}
	m := 1 - voidage
	e3 := voidage * voidage * voidage
	viscous := fromF64[T](150) * mu * m / diameter
	inertial := fromF64[T](1.75) * rhoFluid * velocity
	return value((m / e3) * (velocity / diameter) * (viscous + inertial))
}

// KtaPressureGradient returns (160/Re' + 3 Re'^-0.1)(m/e^3)(rho_f v)(v/d), m=1-e.
// Use consistent units; SI inputs m, m/s, kg/m^3, Pa s give Pa/m.
// Errors: InvalidInputError for invalid inputs in argument order (as Ergun);
// OutOfRangeError for voidage outside [0.36,0.42], then Re' outside [1,1e5]
// named velocity; NoValueError for a nonfinite Reynolds number or result.
func KtaPressureGradient[T Float](diameter T, voidage T, velocity T, rhoFluid T, mu T) (T, error) {
	if err := checkBedInputs(diameter, voidage, velocity, rhoFluid, mu, "velocity"); err != nil {
		return 0, err
	}
	if voidage < fromF64[T](0.36) || voidage > fromF64[T](0.42) {
		return 0, &OutOfRangeError{"voidage", "outside the stated range of the KTA correlation"}
	}
	re, err := PackedBedReynoldsNumber(velocity, diameter, rhoFluid, mu, voidage)
	if err != nil {
		return 0, err
	}
	if re < 1 || re > fromF64[T](1e5) {
		return 0, &OutOfRangeError{"velocity", "the packed-bed Reynolds number is outside the stated range of the KTA correlation"}
	}
	m := 1 - voidage
	e3 := voidage * voidage * voidage
	psi := fromF64[T](160)/re + T(fromF64[T](3)*powf(re, fromF64[T](-0.1)))
	return value(psi * (m / e3) * (rhoFluid * velocity) * (velocity / diameter))
}

// KozenyCarmanPressureGradient returns (m/e^3)(v/d)(180 mu m/d), m=1-e.
// Use consistent units; SI inputs m, m/s, kg/m^3, Pa s give Pa/m.
// Errors: InvalidInputError for invalid inputs in argument order (as Ergun);
// OutOfRangeError named velocity for Re' > 10; NoValueError for a nonfinite
// Reynolds number or result. Zero velocity gives zero pressure gradient.
func KozenyCarmanPressureGradient[T Float](diameter T, voidage T, velocity T, rhoFluid T, mu T) (T, error) {
	if err := checkBedInputs(diameter, voidage, velocity, rhoFluid, mu, "velocity"); err != nil {
		return 0, err
	}
	re, err := PackedBedReynoldsNumber(velocity, diameter, rhoFluid, mu, voidage)
	if err != nil {
		return 0, err
	}
	if re > 10 {
		return 0, &OutOfRangeError{"velocity", "the packed-bed Reynolds number is above the stated range of the Kozeny-Carman correlation"}
	}
	m := 1 - voidage
	e3 := voidage * voidage * voidage
	return value((m / e3) * (velocity / diameter) * (fromF64[T](180) * mu * m / diameter))
}

// ErgunSuperficialVelocity returns the stable positive root 2(G/b)/(1+sqrt(1+q)),
// b=150 mu m^2/(e^3 d^2), q=(7 rho_f d/(150 mu m))(G/b), m=1-e.
// Use consistent units; SI inputs m, Pa/m, kg/m^3, Pa s give m/s.
// Errors: InvalidInputError for nonpositive diameter, density or viscosity,
// voidage outside (0,1), or negative gradient, including nonfinite inputs;
// NoValueError for a nonfinite result. Checks follow argument order.
func ErgunSuperficialVelocity[T Float](diameter T, voidage T, gradient T, rhoFluid T, mu T) (T, error) {
	if err := checkBedInputs(diameter, voidage, gradient, rhoFluid, mu, "gradient"); err != nil {
		return 0, err
	}
	m := 1 - voidage
	e3 := voidage * voidage * voidage
	b := fromF64[T](150) * mu * m * m / (e3 * diameter * diameter)
	q := (fromF64[T](7) * rhoFluid * diameter / (fromF64[T](150) * mu * m)) * (gradient / b)
	return value(2 * (gradient / b) / (1 + sqrt(1+q)))
}
