package fluidparticles

// TerminalReynoldsNumber solves Cd(Re) Re^2 = 4 Ar / 3; all quantities are dimensionless.
// The drag callback must have Cd >= 24/Re and increasing Cd Re^2 up to reMax.
// InvalidInputError names invalid ar or re_max; OutOfRangeError names ar above the law range.
// NoValueError reports target overflow or bracket underflow; callback errors propagate unchanged.
func TerminalReynoldsNumber[T Float](ar, reMax T, drag func(T) (T, error)) (T, error) {
	if err := checkNonNegative("ar", ar); err != nil {
		return 0, err
	}
	if err := checkPositive("re_max", reMax); err != nil {
		return 0, err
	}
	if ar <= 0 {
		return 0, nil
	}
	target, err := value((ar * 4) / 3)
	if err != nil {
		return 0, err
	}
	h := func(re T) (T, error) {
		cd, e := drag(re)
		if e != nil {
			return 0, e
		}
		return cd * re * re, nil
	}
	hi := fmin(target/24, reMax)
	atHi, err := h(hi)
	if err != nil {
		return 0, err
	}
	if atHi < target {
		hi = reMax
		atHi, err = h(hi)
		if err != nil {
			return 0, err
		}
		if atHi < target {
			return 0, &OutOfRangeError{"ar", "the terminal Reynolds number is above the range of the drag law"}
		}
	}
	lo, hi, err := terminalLowerBracket(hi, target, h)
	if err != nil {
		return 0, err
	}
	return terminalBisect(lo, hi, target, h)
}

func terminalBisect[T Float](lo, hi, target T, h func(T) (T, error)) (T, error) {
	for step := 0; step < 200; step++ {
		mid := lo + (hi-lo)/2
		if mid <= lo || mid >= hi {
			break
		}
		atMid, e := h(mid)
		if e != nil {
			return 0, e
		}
		if atMid < target {
			lo = mid
		} else {
			hi = mid
		}
	}
	atLo, err := h(lo)
	if err != nil {
		return 0, err
	}
	atHi, err := h(hi)
	if err != nil {
		return 0, err
	}
	if abs(atLo-target) < abs(atHi-target) {
		return value(lo)
	}
	return value(hi)
}

func terminalLowerBracket[T Float](hi, target T, h func(T) (T, error)) (T, T, error) {
	lo := hi / 2
	for halvings := 0; ; halvings++ {
		if lo <= 0 {
			return 0, 0, &NoValueError{"the lower end of the bracket underflowed to 0"}
		}
		if halvings >= 2200 {
			return 0, 0, &NoValueError{"the lower end of the bracket was not found"}
		}
		atLo, err := h(lo)
		if err != nil {
			return 0, 0, err
		}
		if atLo >= target {
			hi = lo
			lo /= 2
		} else {
			return lo, hi, nil
		}
	}
}

// TerminalVelocity returns terminal speed (SI: m/s), (Re/diameter)(mu/rhoFluid).
// Physical inputs must be positive and use consistent units; equal densities give zero.
// InvalidInputError names invalid physical inputs or re_max; NoValueError reports overflow or
// an unrepresentable bracket; OutOfRangeError names ar beyond the law range. Drag errors propagate.
func TerminalVelocity[T Float](diameter, rhoParticle, rhoFluid, mu, g, reMax T, drag func(T) (T, error)) (T, error) {
	ar, err := ArchimedesNumber(diameter, rhoParticle, rhoFluid, mu, g)
	if err != nil {
		return 0, err
	}
	re, err := TerminalReynoldsNumber(ar, reMax, drag)
	if err != nil {
		return 0, err
	}
	return value((re / diameter) * (mu / rhoFluid))
}

// StokesTerminalVelocity returns g d^2 |rhoParticle-rhoFluid|/(18 mu), a speed (SI: m/s).
// Inputs are finite and positive in consistent units. InvalidInputError names the first invalid
// input; OutOfRangeError names diameter when Re > 1; NoValueError reports a nonfinite speed.
func StokesTerminalVelocity[T Float](diameter, rhoParticle, rhoFluid, mu, g T) (T, error) {
	if err := checkOrderedInputs("diameter rho_particle rho_fluid mu g", []int{2, 2, 2, 2, 2}, diameter, rhoParticle, rhoFluid, mu, g); err != nil {
		return 0, err
	}
	v := g * diameter * (diameter / mu) * abs(rhoParticle-rhoFluid) / 18
	re := rhoFluid * v * diameter / mu
	if re > 1 {
		return 0, &OutOfRangeError{"diameter", "the particle Reynolds number is above the range of Stokes' law"}
	}
	return value(v)
}
