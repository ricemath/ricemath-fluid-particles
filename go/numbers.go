package fluidparticles

import "math"

// ParticleReynoldsNumber returns rho_f |v| d / mu; dimensionless. Velocity is signed; other inputs are positive.
// All inputs must be finite. Use consistent units (SI: m, m/s, kg/m^3, Pa s, m/s^2).
// Errors: InvalidInputError names the first invalid argument; NoValueError
// reports an unrepresentable result.
func ParticleReynoldsNumber[T Float](velocity, diameter, rhoFluid, mu T) (T, error) {
	if err := checkFinite("velocity", velocity); err != nil {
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
	return value(rhoFluid * abs(velocity) * (diameter / mu))
}

// PackedBedReynoldsNumber returns rho_f |v| d / (mu (1-voidage)); dimensionless. Voidage is in (0,1).
// All inputs must be finite. Use consistent units (SI: m, m/s, kg/m^3, Pa s, m/s^2).
// Errors: InvalidInputError names the first invalid argument; NoValueError
// reports an unrepresentable result.
func PackedBedReynoldsNumber[T Float](velocity, diameter, rhoFluid, mu, voidage T) (T, error) {
	if err := checkFinite("velocity", velocity); err != nil {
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
	if err := checkOpenUnit("voidage", voidage); err != nil {
		return 0, err
	}
	return value(rhoFluid * abs(velocity) * (diameter / mu) / (1 - voidage))
}

// ArchimedesNumber returns g d^3 rho_f |rho_p-rho_f| / mu^2; dimensionless. All inputs are positive.
// All inputs must be finite. Use consistent units (SI: m, m/s, kg/m^3, Pa s, m/s^2).
// Errors: InvalidInputError names the first invalid argument; NoValueError
// reports an unrepresentable result.
func ArchimedesNumber[T Float](diameter, rhoParticle, rhoFluid, mu, g T) (T, error) {
	if err := checkPositive("diameter", diameter); err != nil {
		return 0, err
	}
	if err := checkPositive("rho_particle", rhoParticle); err != nil {
		return 0, err
	}
	if err := checkPositive("rho_fluid", rhoFluid); err != nil {
		return 0, err
	}
	if err := checkPositive("mu", mu); err != nil {
		return 0, err
	}
	if err := checkPositive("g", g); err != nil {
		return 0, err
	}
	drho := abs(rhoParticle - rhoFluid)
	q := diameter / mu
	return value(g * diameter * rhoFluid * drho * q * q)
}

// DimensionlessDiameter returns d (g rho_f |rho_p-rho_f| / mu^2)^(1/3); dimensionless. All inputs are positive.
// All inputs must be finite. Use consistent units (SI: m, m/s, kg/m^3, Pa s, m/s^2).
// Errors: InvalidInputError names the first invalid argument; NoValueError
// reports an unrepresentable result.
func DimensionlessDiameter[T Float](diameter, rhoParticle, rhoFluid, mu, g T) (T, error) {
	if err := checkPositive("diameter", diameter); err != nil {
		return 0, err
	}
	if err := checkPositive("rho_particle", rhoParticle); err != nil {
		return 0, err
	}
	if err := checkPositive("rho_fluid", rhoFluid); err != nil {
		return 0, err
	}
	if err := checkPositive("mu", mu); err != nil {
		return 0, err
	}
	if err := checkPositive("g", g); err != nil {
		return 0, err
	}
	drho := abs(rhoParticle - rhoFluid)
	return value(scaledNumber([]T{diameter, diameter, diameter, g, rhoFluid, drho}, []T{mu, mu}, 3))
}

// DimensionlessVelocity returns |v| (rho_f^2 / (g mu |rho_p-rho_f|))^(1/3); dimensionless. Velocity is signed.
// All inputs must be finite. Use consistent units (SI: m, m/s, kg/m^3, Pa s, m/s^2).
// Errors: InvalidInputError names the first invalid argument; NoValueError
// reports an unrepresentable result or equal densities.
func DimensionlessVelocity[T Float](velocity, rhoParticle, rhoFluid, mu, g T) (T, error) {
	if err := checkFinite("velocity", velocity); err != nil {
		return 0, err
	}
	if err := checkPositive("rho_particle", rhoParticle); err != nil {
		return 0, err
	}
	if err := checkPositive("rho_fluid", rhoFluid); err != nil {
		return 0, err
	}
	if err := checkPositive("mu", mu); err != nil {
		return 0, err
	}
	if err := checkPositive("g", g); err != nil {
		return 0, err
	}
	drho := abs(rhoParticle - rhoFluid)
	if drho == 0 {
		return 0, &NoValueError{"equal densities do not define dimensionless velocity"}
	}
	v := abs(velocity)
	return value(scaledNumber([]T{v, v, v, rhoFluid, rhoFluid}, []T{g, mu, drho}, 3))
}

// StokesNumber returns rho_p d^2 |v| / (18 mu length); dimensionless. Velocity is signed; other inputs are positive.
// All inputs must be finite. Use consistent units (SI: m, m/s, kg/m^3, Pa s, m/s^2).
// Errors: InvalidInputError names the first invalid argument; NoValueError
// reports an unrepresentable result.
func StokesNumber[T Float](velocity, diameter, rhoParticle, mu, length T) (T, error) {
	if err := checkFinite("velocity", velocity); err != nil {
		return 0, err
	}
	if err := checkPositive("diameter", diameter); err != nil {
		return 0, err
	}
	if err := checkPositive("rho_particle", rhoParticle); err != nil {
		return 0, err
	}
	if err := checkPositive("mu", mu); err != nil {
		return 0, err
	}
	if err := checkPositive("length", length); err != nil {
		return 0, err
	}
	return value(scaledNumber([]T{rhoParticle, diameter, diameter, abs(velocity)}, []T{18, mu, length}, 1))
}

// FergusonChurchDimensionlessVelocity returns d_star^2 / (c1 + sqrt(0.75 c2 d_star^3)); dimensionless. Diameter is nonnegative; coefficients are positive.
// All inputs must be finite. Use consistent units (SI: m, m/s, kg/m^3, Pa s, m/s^2).
// Errors: InvalidInputError names the first invalid argument; NoValueError
// reports an unrepresentable result.
func FergusonChurchDimensionlessVelocity[T Float](dStar, c1, c2 T) (T, error) {
	if err := checkNonNegative("d_star", dStar); err != nil {
		return 0, err
	}
	if err := checkPositive("c1", c1); err != nil {
		return 0, err
	}
	if err := checkPositive("c2", c2); err != nil {
		return 0, err
	}
	if dStar == 0 {
		return value(T(0))
	}
	viscous := scaledNumber([]T{dStar, dStar}, []T{c1}, 1)
	inertial := scaledNumber([]T{dStar}, []T{fromF64[T](0.75), c2}, 2)
	if !isFinite(viscous) || !isFinite(inertial) {
		resistance := scaledNumber([]T{c1}, []T{dStar, dStar}, 1) + scaledNumber([]T{fromF64[T](0.75), c2}, []T{dStar}, 2)
		return value(1 / resistance)
	}
	small := fmin(viscous, inertial)
	return value(small / (1 + small/fmax(viscous, inertial)))
}

// Binary exponents keep products and roots representable, including f32 subnormals.
func scaledNumber[T Float](numerator, denominator []T, degree int) T {
	mantissa, exponent := 1.0, 0
	for i, factors := range [][]T{numerator, denominator} {
		for _, factor := range factors {
			if factor == 0 {
				return 0
			}
			part, power := math.Frexp(float64(factor))
			if i == 0 {
				mantissa *= part
				exponent += power
			} else {
				mantissa /= part
				exponent -= power
			}
		}
	}
	remainder := exponent % degree
	if remainder < 0 {
		remainder += degree
	}
	mantissa = math.Ldexp(mantissa, remainder)
	root := math.Pow(mantissa, 1/float64(degree))
	return T(math.Ldexp(root, (exponent-remainder)/degree))
}
