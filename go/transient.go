package fluidparticles

// StokesRelaxationTime returns rhoParticle diameter^2/(18 mu), in consistent units (SI: s).
// InvalidInputError names the first nonfinite/nonpositive diameter, rho_particle or mu;
// NoValueError reports a nonfinite result. Added mass and history force are omitted.
func StokesRelaxationTime[T Float](diameter, rhoParticle, mu T) (T, error) {
	if err := checkOrderedInputs("diameter rho_particle mu", []int{2, 2, 2}, diameter, rhoParticle, mu); err != nil {
		return 0, err
	}
	return value(rhoParticle * diameter * (diameter / mu) / 18)
}

// StokesTransientVelocity returns v0 exp(-time/tau)+vTerminal (1-exp(-time/tau)),
// a signed velocity (SI: m/s). Time and tau use consistent time units (SI: s).
// InvalidInputError names the first nonfinite input, negative time or nonpositive tau;
// NoValueError reports a nonfinite result. Velocities may have either sign.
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
// A series avoids cancellation below time/tau=1/2. Use consistent time and velocity units.
// InvalidInputError names the first nonfinite input, negative time or nonpositive tau;
// NoValueError reports a nonfinite result. Velocities may have either sign.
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
			q = q + term
			if abs(term) <= epsilon[T]()*abs(q) {
				break
			}
		}
		return value(tau * (T(v0*p) + T(vTerminal*q)))
	}
	return value(T(tau*v0*p) + T(vTerminal*(time-T(tau*p))))
}
