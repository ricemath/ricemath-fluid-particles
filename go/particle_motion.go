package fluidparticles

import "math"

// BassetHistoryForce returns the Basset history force (N) from equally spaced
// relative-velocity samples (oldest first, step dt).
// Errors: InvalidInputError for fewer than 2 samples or invalid arguments; NoValueError.
func BassetHistoryForce[T Float](relativeVelocity []T, dt, diameter, rhoFluid, mu T) (T, error) {
	if len(relativeVelocity) < 2 {
		return 0, &InvalidInputError{"relative_velocity", "needs at least 2 samples"}
	}
	first := relativeVelocity[0]
	last := relativeVelocity[len(relativeVelocity)-1]
	if err := checkFinite("relative_velocity", first); err != nil {
		return 0, err
	}
	if err := checkFinite("relative_velocity", last); err != nil {
		return 0, err
	}
	if err := checkPositive("dt", dt); err != nil {
		return 0, err
	}
	if err := checkPositive("diameter", diameter); err != nil {
		return 0, err
	}
	if err := checkPositive("rho_fluid", rhoFluid); err != nil {
		return 0, err
	}
	if err := checkPositive("mu", mu); err != nil {
		return 0, err
	}
	var sum, age, root T
	newer := last
	for i := len(relativeVelocity) - 2; i >= 0; i-- {
		older := relativeVelocity[i]
		if err := checkFinite("relative_velocity", older); err != nil {
			return 0, err
		}
		age++
		next := sqrt(age)
		sum += (newer - older) / (next + root)
		root = next
		newer = older
	}
	integral := 2*sum/sqrt(dt) + first/(sqrt(dt)*root)
	factor := fromF64[T](1.5) * diameter * diameter * sqrt(fromF64[T](math.Pi)*rhoFluid*mu)
	return value(-(factor * integral))
}

// SphereInFluid holds the sphere and fluid data of a trajectory step (SI units).
type SphereInFluid[T Float] struct {
	Diameter, RhoParticle, RhoFluid, Mu, G T
	FluidVelocity                          [2]T
}

func addScaled[T Float](a, b [4]T, h T) [4]T {
	return [4]T{a[0] + h*b[0], a[1] + h*b[1], a[2] + h*b[2], a[3] + h*b[3]}
}

// ParticleTrajectoryStep advances state [x, y, vx, vy] by dt with one RK4 step,
// using dragLaw(re) for the drag coefficient.
// Errors: InvalidInputError for invalid arguments, errors of dragLaw, NoValueError.
func ParticleTrajectoryStep[T Float](state [4]T, sphere SphereInFluid[T], dt T, dragLaw func(T) (T, error)) ([4]T, error) {
	for _, part := range state {
		if err := checkFinite("state", part); err != nil {
			return state, err
		}
	}
	checks := []struct {
		name string
		v    T
		pos  bool
	}{
		{"diameter", sphere.Diameter, true},
		{"rho_particle", sphere.RhoParticle, true},
		{"rho_fluid", sphere.RhoFluid, true},
		{"mu", sphere.Mu, true},
		{"g", sphere.G, false},
		{"fluid_velocity", sphere.FluidVelocity[0], false},
		{"fluid_velocity", sphere.FluidVelocity[1], false},
		{"dt", dt, true},
	}
	for _, c := range checks {
		var err error
		if c.pos {
			err = checkPositive(c.name, c.v)
		} else {
			err = checkFinite(c.name, c.v)
		}
		if err != nil {
			return state, err
		}
	}
	d, rf, mu := sphere.Diameter, sphere.RhoFluid, sphere.Mu
	mass := sphere.RhoParticle + fromF64[T](0.5)*rf
	weight := (sphere.RhoParticle - rf) / mass * sphere.G
	rate := func(s [4]T) ([4]T, error) {
		wx := s[2] - sphere.FluidVelocity[0]
		wy := s[3] - sphere.FluidVelocity[1]
		speed := sqrt(wx*wx + wy*wy)
		var k T
		if speed > 0 {
			re, err := value(rf * speed * (d / mu))
			if err != nil {
				return s, err
			}
			cd, err := dragLaw(re)
			if err != nil {
				return s, err
			}
			k = fromF64[T](0.75) * cd * speed / d * (rf / mass)
		}
		return [4]T{s[2], s[3], -(k * wx), weight - k*wy}, nil
	}
	k1, err := rate(state)
	if err != nil {
		return state, err
	}
	half := fromF64[T](0.5) * dt
	k2, err := rate(addScaled(state, k1, half))
	if err != nil {
		return state, err
	}
	k3, err := rate(addScaled(state, k2, half))
	if err != nil {
		return state, err
	}
	k4, err := rate(addScaled(state, k3, dt))
	if err != nil {
		return state, err
	}
	sixth := dt / fromF64[T](6)
	inner := addScaled(addScaled(k1, k2, 2), k3, 2)
	next := addScaled(state, addScaled(inner, k4, 1), sixth)
	for _, part := range next {
		if _, err := value(part); err != nil {
			return state, err
		}
	}
	return next, nil
}
