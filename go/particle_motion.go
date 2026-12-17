package fluidparticles

import "math"

// BassetHistoryForce returns the Basset history force (N) from equally spaced
// relative-velocity samples (oldest first, step dt).
func BassetHistoryForce[T Float](relativeVelocity []T, dt, diameter, rhoFluid, mu T) (T, error) {
	if len(relativeVelocity) < 2 {
		return 0, &InvalidInputError{"relative_velocity", "needs at least 2 samples"}
	}
	first := relativeVelocity[0]
	newer := relativeVelocity[len(relativeVelocity)-1]
	if err := checkPositives("dt,diameter,rho_fluid,mu", dt, diameter, rhoFluid, mu); err != nil {
		return 0, err
	}
	for _, v := range relativeVelocity {
		if err := checkFinite("relative_velocity", v); err != nil {
			return 0, err
		}
	}
	var sum, age, root T
	for i := len(relativeVelocity) - 2; i >= 0; i-- {
		older := relativeVelocity[i]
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
func ParticleTrajectoryStep[T Float](state [4]T, sphere SphereInFluid[T], dt T, dragLaw func(T) (T, error)) ([4]T, error) {
	for _, v := range append(state[:], sphere.G, sphere.FluidVelocity[0], sphere.FluidVelocity[1]) {
		if err := checkFinite("state", v); err != nil {
			return state, err
		}
	}
	if err := checkPositives("diameter,rho_particle,rho_fluid,mu,dt",
		sphere.Diameter, sphere.RhoParticle, sphere.RhoFluid, sphere.Mu, dt); err != nil {
		return state, err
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
			cd, err2 := T(0), error(nil)
			if err == nil {
				cd, err2 = dragLaw(re)
			}
			if err = firstErr(err, err2); err != nil {
				return s, err
			}
			k = fromF64[T](0.75) * cd * speed / d * (rf / mass)
		}
		return [4]T{s[2], s[3], -(k * wx), weight - k*wy}, nil
	}
	var k [4][4]T
	var err error
	half := fromF64[T](0.5) * dt
	for i, h := range [4]T{0, half, half, dt} {
		if k[i], err = rate(addScaled(state, k[max(i-1, 0)], h)); err != nil {
			return state, err
		}
	}
	next := addScaled(state, addScaled(addScaled(addScaled(k[0], k[1], 2), k[2], 2), k[3], 1), dt/fromF64[T](6))
	for _, part := range next {
		if _, err := value(part); err != nil {
			return state, err
		}
	}
	return next, nil
}
