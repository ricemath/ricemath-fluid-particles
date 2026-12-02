package fluidparticles

// StokesRelaxationTime returns rhoParticle diameter^2/(18 mu), in consistent units (SI: s).
// Errors: InvalidInputError names the first invalid input; NoValueError reports overflow.
func StokesRelaxationTime[T Float](diameter, rhoParticle, mu T) (T, error) {
	if err := checkOrderedInputs("diameter rho_particle mu", []int{2, 2, 2}, diameter, rhoParticle, mu); err != nil {
		return 0, err
	}
	return value(rhoParticle * diameter * (diameter / mu) / 18)
}

// StokesTransientVelocity returns v0 exp(-time/tau)+vTerminal (1-exp(-time/tau)),
// in consistent units (SI: m/s, time and tau in s). InvalidInputError names the first
// nonfinite input, negative time or nonpositive tau; NoValueError reports overflow.
func StokesTransientVelocity[T Float](time, tau, v0, vTerminal T) (T, error) {
	if err := checkOrderedInputs("time tau v0 v_terminal", []int{1, 2, 0, 0}, time, tau, v0, vTerminal); err != nil {
		return 0, err
	}
	x := time / tau
	p := -expM1(-x)
	return value(T(v0*exp(-x)) + T(vTerminal*p))
}

// StokesTransientDistance integrates the Stokes transient velocity from zero to time:
// vTerminal time+(v0-vTerminal) tau (1-exp(-time/tau)), a signed distance (SI: m).
// A series avoids cancellation below time/tau=1/2. InvalidInputError names the first
// nonfinite input, negative time or nonpositive tau; NoValueError reports overflow.
func StokesTransientDistance[T Float](time, tau, v0, vTerminal T) (T, error) {
	if err := checkOrderedInputs("time tau v0 v_terminal", []int{1, 2, 0, 0}, time, tau, v0, vTerminal); err != nil {
		return 0, err
	}
	x := time / tau
	p := -expM1(-x)
	if x < 0.5 {
		term := x * x / 2
		q := term
		for k := 3; k <= 41; k++ {
			term = -term * x / T(k)
			q += term
			if abs(term) <= epsilon[T]()*abs(q) {
				break
			}
		}
		return value(tau * (T(v0*p) + T(vTerminal*q)))
	}
	return value(T(tau*v0*p) + T(vTerminal*(time-T(tau*p))))
}
