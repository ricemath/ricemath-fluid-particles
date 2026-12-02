package fluidparticles

// HadamardRybczynskiFactor returns (2+3 k)/(3 (1+k)), dimensionless, for viscosity ratio k >= 0.
// InvalidInputError names a nonfinite or negative viscosity_ratio; NoValueError reports overflow.
func HadamardRybczynskiFactor[T Float](viscosityRatio T) (T, error) {
	if err := checkNonNegative("viscosity_ratio", viscosityRatio); err != nil {
		return 0, err
	}
	return value(T(2+T(3*viscosityRatio)) / (3 * (1 + viscosityRatio)))
}

// HadamardRybczynskiDragCoefficient returns dimensionless Cd = factor(k) 24/re, for 0 < re <= 1.
// InvalidInputError names invalid re or viscosity_ratio; OutOfRangeError names re above 1;
// NoValueError reports a nonfinite coefficient or factor.
func HadamardRybczynskiDragCoefficient[T Float](re, viscosityRatio T) (T, error) {
	if err := checkReynolds(re, 1); err != nil {
		return 0, err
	}
	factor, err := HadamardRybczynskiFactor(viscosityRatio)
	if err != nil {
		return 0, err
	}
	cd, err := StokesDragCoefficient(re)
	if err != nil {
		return 0, err
	}
	return value(factor * cd)
}

// HadamardRybczynskiTerminalVelocity returns Stokes speed/factor(muParticle/mu), a speed (SI: m/s).
// Inputs use consistent units and are positive, except muParticle may be zero.
// InvalidInputError names the first invalid input; OutOfRangeError names diameter if Stokes Re > 1,
// or re if the corrected Re > 1; NoValueError reports a nonfinite speed or viscosity factor.
func HadamardRybczynskiTerminalVelocity[T Float](diameter, rhoParticle, rhoFluid, mu, muParticle, g T) (T, error) {
	if err := checkOrderedInputs("diameter rho_particle rho_fluid mu mu_particle g", []int{2, 2, 2, 2, 1, 2}, diameter, rhoParticle, rhoFluid, mu, muParticle, g); err != nil {
		return 0, err
	}
	factor, err := HadamardRybczynskiFactor(muParticle / mu)
	if err != nil {
		return 0, err
	}
	stokes, err := StokesTerminalVelocity(diameter, rhoParticle, rhoFluid, mu, g)
	if err != nil {
		return 0, err
	}
	speed := stokes / factor
	re := rhoFluid * speed * diameter / mu
	if re > 1 {
		return 0, &OutOfRangeError{"re", "the particle Reynolds number is above the range of Stokes' law"}
	}
	return value(speed)
}

func checkShapeFactor[T Float](x T, name string) error {
	if !isFinite(x) || x <= 0 || x > 1 {
		return &InvalidInputError{name, "must be finite, greater than 0 and at most 1"}
	}
	return nil
}

func checkShape[T Float](re, p T, top, minimum float64) error {
	if err := checkReynolds(re, top); err != nil {
		return err
	}
	if err := checkShapeFactor(p, "sphericity"); err != nil {
		return err
	}
	if p < fromF64[T](minimum) {
		return &OutOfRangeError{"sphericity", "below the lower end of the stated range of the correlation"}
	}
	return nil
}

// HaiderLevenspielShapeDragCoefficient returns dimensionless Cd = (24/re)(1+A re^B)+C re/(re+D).
// For p=sphericity, A=exp(2.3288-6.4581p+2.4486p^2), B=0.0964+0.5565p,
// C=exp(4.905-13.8944p+18.4222p^2-10.2599p^3), D=exp(1.4681+12.2584p-20.7322p^2+15.8855p^3).
// InvalidInputError names invalid re or sphericity; OutOfRangeError names re > 2.6e5 or
// sphericity < 0.026; NoValueError reports a nonfinite result. Sphericity must be in (0,1].
func HaiderLevenspielShapeDragCoefficient[T Float](re, sphericity T) (T, error) {
	if err := checkShape(re, sphericity, 2.6e5, 0.026); err != nil {
		return 0, err
	}
	p := sphericity
	a := exp(T(fromF64[T](2.3288) + T(p*T(fromF64[T](-6.4581)+T(p*fromF64[T](2.4486))))))
	b := T(fromF64[T](0.0964) + T(fromF64[T](0.5565)*p))
	c := exp(T(fromF64[T](4.905) + T(p*T(fromF64[T](-13.8944)+T(p*T(fromF64[T](18.4222)+T(p*fromF64[T](-10.2599))))))))
	d := exp(T(fromF64[T](1.4681) + T(p*T(fromF64[T](12.2584)+T(p*T(fromF64[T](-20.7322)+T(p*fromF64[T](15.8855))))))))
	return value(T((24/re)*T(1+T(a*powf(re, b)))) + c*re/(re+d))
}

// GanserDragCoefficient returns dimensionless Cd = k2 [(24/r)(1+0.1118 r^0.6567)+0.4305 r/(r+3305)],
// r=re k1 k2, k1=3 sqrt(p)/(sqrt(p)+2), k2=10^(1.8148 (-log10(p))^0.5743).
// InvalidInputError names invalid re or sphericity p; OutOfRangeError names re > 1e5 or p < 0.1;
// NoValueError reports a nonfinite result. Sphericity must be in (0,1].
func GanserDragCoefficient[T Float](re, sphericity T) (T, error) {
	if err := checkShape(re, sphericity, 1e5, 0.1); err != nil {
		return 0, err
	}
	w := sqrt(sphericity)
	k1 := 3 * w / (w + 2)
	k2 := powf(T(10), fromF64[T](1.8148)*powf(-log10(sphericity), fromF64[T](0.5743)))
	r := re * k1 * k2
	return value(k2 * T(T((24/r)*T(1+T(fromF64[T](0.1118)*powf(r, fromF64[T](0.6567)))))+fromF64[T](0.4305)*r/(r+3305)))
}

// HolzerSommerfeldDragCoefficient returns dimensionless Cd = 8/(re sqrt(pc))+16/(re sqrt(p))
// +3/(sqrt(re) p^0.75)+0.42 10^(0.4 (-log10(p))^0.2)/pc, p=sphericity, pc=crosswiseSphericity.
// InvalidInputError names invalid re or either sphericity outside (0,1]; OutOfRangeError names
// re > 3e5; NoValueError reports a nonfinite result. Checks follow argument order.
func HolzerSommerfeldDragCoefficient[T Float](re, sphericity, crosswiseSphericity T) (T, error) {
	if err := checkReynolds(re, 3e5); err != nil {
		return 0, err
	}
	if err := checkShapeFactor(sphericity, "sphericity"); err != nil {
		return 0, err
	}
	if err := checkShapeFactor(crosswiseSphericity, "crosswise_sphericity"); err != nil {
		return 0, err
	}
	p, pc := sphericity, crosswiseSphericity
	shape := powf(T(10), fromF64[T](0.4)*powf(-log10(p), fromF64[T](0.2)))
	return value(8/(re*sqrt(pc)) + 16/(re*sqrt(p)) + 3/(sqrt(re)*powf(p, fromF64[T](0.75))) + fromF64[T](0.42)*shape/pc)
}

// TranCongDragCoefficient returns dimensionless Cd = (24 r/re)(1+0.15/sqrt(c) (r re)^0.687)
// +0.42 r^2/[sqrt(c)(1+42500 (r re)^-1.16)], r=diameterRatio, c=circularity.
// InvalidInputError names invalid re, nonpositive diameter_ratio or circularity outside (0,1];
// OutOfRangeError names re > 1500; NoValueError reports a nonfinite result.
func TranCongDragCoefficient[T Float](re, diameterRatio, circularity T) (T, error) {
	if err := checkReynolds(re, 1500); err != nil {
		return 0, err
	}
	if !isFinite(diameterRatio) || diameterRatio <= 0 {
		return 0, &InvalidInputError{"diameter_ratio", "must be finite and greater than 0"}
	}
	if err := checkShapeFactor(circularity, "circularity"); err != nil {
		return 0, err
	}
	r := diameterRatio
	x := r * re
	root := sqrt(circularity)
	return value(T((24*r/re)*T(1+T(fromF64[T](0.15)/root*powf(x, fromF64[T](0.687))))) + fromF64[T](0.42)*r*r/(root*T(1+T(42500*powf(x, fromF64[T](-1.16))))))
}
