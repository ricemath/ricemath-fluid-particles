package fluidparticles

// WenYuVoidageInertial returns dimensionless voidage (1.75*0.0408/sphericity)^(1/3).
// Errors: InvalidInputError for sphericity outside (0,1] or nonfinite; NoValueError for a nonfinite result.
func WenYuVoidageInertial[T Float](sphericity T) (T, error) {
	if err := checkSphericity(sphericity); err != nil {
		return 0, err
	}
	return value(powf(fromF64[T](1.75*0.0408)/sphericity, fromF64[T](1.0/3)))
}

// WenYuVoidageViscous returns dimensionless voidage e solving 150(1-e)=(2*33.7/0.0408)sphericity^2 e^3 by bisection.
// Errors: InvalidInputError for sphericity outside (0,1] or nonfinite; NoValueError for a nonfinite result.
func WenYuVoidageViscous[T Float](sphericity T) (T, error) {
	if err := checkSphericity(sphericity); err != nil {
		return 0, err
	}
	p2 := sphericity * sphericity
	rhs := fromF64[T](2*33.7/0.0408) * p2
	lo, hi := T(0), T(1)
	for i := 0; i < 128; i++ {
		mid := (lo + hi) * fromF64[T](0.5)
		if fromF64[T](150)*(1-mid) < rhs*mid*mid*mid {
			hi = mid
		} else {
			lo = mid
		}
	}
	return value((lo + hi) * fromF64[T](0.5))
}

// FluidizedBedPressureDrop returns height*(1-voidage)*(rhoParticle-rhoFluid)*g, in pressure units consistent with the inputs.
// Errors: InvalidInputError for nonpositive/nonfinite height, densities or g, voidage outside (0,1), or rhoParticle <= rhoFluid; NoValueError on overflow.
func FluidizedBedPressureDrop[T Float](height, voidage, rhoParticle, rhoFluid, g T) (T, error) {
	if err := checkPositive("height", height); err != nil {
		return 0, err
	}
	if err := checkOpenUnit("voidage", voidage); err != nil {
		return 0, err
	}
	if err := checkPositive("rho_particle", rhoParticle); err != nil {
		return 0, err
	}
	if err := checkPositive("rho_fluid", rhoFluid); err != nil {
		return 0, err
	}
	if err := checkPositive("g", g); err != nil {
		return 0, err
	}
	if rhoParticle <= rhoFluid {
		return 0, &InvalidInputError{"rho_particle", "must exceed rho_fluid"}
	}
	return value(height * (1 - voidage) * (rhoParticle - rhoFluid) * g)
}

// BedHeightAtVoidage returns height0*(1-voidage0)/(1-voidage), in the units of height0.
// Errors: InvalidInputError for nonpositive/nonfinite height0 or voidages outside (0,1); NoValueError on overflow.
func BedHeightAtVoidage[T Float](height0, voidage0, voidage T) (T, error) {
	if err := checkPositive("height0", height0); err != nil {
		return 0, err
	}
	if err := checkOpenUnit("voidage0", voidage0); err != nil {
		return 0, err
	}
	if err := checkOpenUnit("voidage", voidage); err != nil {
		return 0, err
	}
	return value(height0 * (1 - voidage0) / (1 - voidage))
}

func checkSphericity[T Float](sphericity T) error {
	if err := checkPositive("sphericity", sphericity); err != nil {
		return err
	}
	if sphericity > 1 {
		return &InvalidInputError{"sphericity", "must be at most 1"}
	}
	return nil
}

// ErgunMinimumFluidizationReynolds returns dimensionless Re solving Ar=150(1-e)Re/(p^2 e^3)+1.75Re^2/(p e^3), e=voidage, p=sphericity.
// Errors: InvalidInputError for nonfinite/negative ar, voidage outside (0,1), or sphericity outside (0,1]; NoValueError for a nonfinite result.
func ErgunMinimumFluidizationReynolds[T Float](ar, voidage, sphericity T) (T, error) {
	if err := checkNonNegative("ar", ar); err != nil {
		return 0, err
	}
	if err := checkOpenUnit("voidage", voidage); err != nil {
		return 0, err
	}
	if err := checkSphericity(sphericity); err != nil {
		return 0, err
	}
	m := 1 - voidage
	b := fromF64[T](150) * m / (sphericity * sphericity * voidage * voidage * voidage)
	q := (fromF64[T](7) * sphericity / (fromF64[T](150) * m)) * (ar / b)
	return value(2 * (ar / b) / (1 + sqrt(1+q)))
}

func fluidizationFit[T Float](ar, c1, c2 T) (T, error) {
	if err := checkNonNegative("ar", ar); err != nil {
		return 0, err
	}
	return value(c2 * ar / (sqrt(T(c1*c1)+T(c2*ar)) + c1))
}

// WenYuMinimumFluidizationReynolds returns dimensionless Re = sqrt(33.7^2+0.0408ar)-33.7, using a stable root.
// Errors: InvalidInputError for nonfinite/negative ar; NoValueError for a nonfinite result.
func WenYuMinimumFluidizationReynolds[T Float](ar T) (T, error) {
	return fluidizationFit(ar, fromF64[T](33.7), fromF64[T](0.0408))
}

// ChitesterMinimumFluidizationReynolds returns dimensionless Re = sqrt(28.7^2+0.0494ar)-28.7, using a stable root.
// Errors: InvalidInputError for nonfinite/negative ar; NoValueError for a nonfinite result.
func ChitesterMinimumFluidizationReynolds[T Float](ar T) (T, error) {
	return fluidizationFit(ar, fromF64[T](28.7), fromF64[T](0.0494))
}

// GraceMinimumFluidizationReynolds returns dimensionless Re = sqrt(27.2^2+0.0408ar)-27.2, using a stable root.
// Errors: InvalidInputError for nonfinite/negative ar; NoValueError for a nonfinite result.
func GraceMinimumFluidizationReynolds[T Float](ar T) (T, error) {
	return fluidizationFit(ar, fromF64[T](27.2), fromF64[T](0.0408))
}

// RichardsonMinimumFluidizationReynolds returns dimensionless Re = sqrt(25.7^2+0.0365ar)-25.7, using a stable root.
// Errors: InvalidInputError for nonfinite/negative ar; NoValueError for a nonfinite result.
func RichardsonMinimumFluidizationReynolds[T Float](ar T) (T, error) {
	return fluidizationFit(ar, fromF64[T](25.7), fromF64[T](0.0365))
}

// SaxenaVogelMinimumFluidizationReynolds returns dimensionless Re = sqrt(25.28^2+0.0571ar)-25.28, using a stable root.
// Errors: InvalidInputError for nonfinite/negative ar; NoValueError for a nonfinite result.
func SaxenaVogelMinimumFluidizationReynolds[T Float](ar T) (T, error) {
	return fluidizationFit(ar, fromF64[T](25.28), fromF64[T](0.0571))
}

// BabuMinimumFluidizationReynolds returns dimensionless Re = sqrt(25.25^2+0.0651ar)-25.25, using a stable root.
// Errors: InvalidInputError for nonfinite/negative ar; NoValueError for a nonfinite result.
func BabuMinimumFluidizationReynolds[T Float](ar T) (T, error) {
	return fluidizationFit(ar, fromF64[T](25.25), fromF64[T](0.0651))
}

// ThonglimpMinimumFluidizationReynolds returns dimensionless Re = sqrt(31.6^2+0.0425ar)-31.6, using a stable root.
// Errors: InvalidInputError for nonfinite/negative ar; NoValueError for a nonfinite result.
func ThonglimpMinimumFluidizationReynolds[T Float](ar T) (T, error) {
	return fluidizationFit(ar, fromF64[T](31.6), fromF64[T](0.0425))
}
