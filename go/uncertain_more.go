package fluidparticles

import "math"

// Cores of the remaining functions: exact forward-mode derivatives of the plain formulas,
// with the seam, near-limit and unavailable rules of the Rust core.

func mortonCore(x, sd []float64, l [][]float64, full bool) (Dual, *Warning, error) {
	if err := guardDifferenceAt(x, sd, l, mortonNumberNames, 0, 1, full); err != nil {
		return Dual{}, nil, err
	}
	v := DualVars(x)
	rp, rf, mu, s, g := v[0], v[1], v[2], v[3], v[4]
	a, b := mu.Div(s), mu.Div(rf)
	return g.Mul(rp.Sub(rf).Abs().Div(s)).Mul(a.Mul(a)).Mul(b.Mul(b)), nil, nil
}

func mendelsonCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	d, rf, s, g := v[0], v[1], v[2], v[3]
	return s.K(2).Div(rf).Div(d).Add(g.Mul(d).K(0.5)).Sqrt(), nil, nil
}

func munroeCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	return DualVars(x)[0].Powf(1.5).K(-1).Plus(1), nil, nil
}

func powerLawReCore(x, sd []float64, _ [][]float64, full bool) (Dual, *Warning, error) {
	v := DualVars(x)
	vel, d, rho, k, n := v[0], v[1], v[2], v[3], v[4]
	p := n.K(-1).Plus(2)
	if p.V <= 1 && ((sd[0] > 0 && absf(vel.V) <= 2*sd[0]) || (vel.V == 0 && full)) {
		return Dual{}, nil, unavailable("velocity: |velocity|^(2 - flow_index) has no single slope near zero")
	}
	return rho.Div(k).Mul(vel.Abs().Pw(p)).Mul(d.Pw(n)), nil, nil
}

// powerLawCorrectionDual is the creeping-flow correction factor with its derivative in n.
func powerLawCorrectionDual(n Dual, amu bool) Dual {
	power := dualConst(n.n(), 3).Pw(n.Plus(-1).K(1.5))
	tail := n.Plus(2).Mul(n.K(2).Plus(1))
	if amu {
		top := n.K(33).Plus(-63).Mul(n).Plus(-11).Mul(n).Plus(97).Mul(n).Plus(16)
		return power.Mul(top).Div(n.K(4).Mul(n.Plus(1)).Mul(tail))
	}
	return power.Mul(n.K(-22).Plus(29).Mul(n).Plus(2)).Div(n.Mul(tail))
}

func powerLawDragAMUCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	return powerLawCorrectionDual(v[1], true).K(24).Div(v[0]), nil, nil
}

func powerLawDragKMYCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	return powerLawCorrectionDual(v[1], false).K(24).Div(v[0]), nil, nil
}

func powerLawTerminalDual(x []float64, amu bool) Dual {
	v := DualVars(x)
	d, rp, rf, k, n, g := v[0], v[1], v[2], v[3], v[4], v[5]
	c := powerLawCorrectionDual(n, amu)
	base := g.Mul(rp.Sub(rf)).Div(k).Mul(d.Pw(n.Plus(1))).Div(c.K(18))
	return base.Pw(dualConst(6, 1).Div(n))
}

func powerLawTerminalAMUCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	return powerLawTerminalDual(x, true), nil, nil
}

func powerLawTerminalKMYCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	return powerLawTerminalDual(x, false), nil, nil
}

// powerLawTerminalRanges has the density limits that depend on the nominal densities.
func powerLawTerminalRanges(rho []float64) [][2]float64 {
	inf := math.Inf(1)
	return [][2]float64{{0, inf}, {rho[1], inf}, {0, rho[0]}, {0, inf}, {0.1, 1}, {0, inf}}
}

func jescharCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	return DualVars(x)[0].K(0.34).Plus(0.375), nil, nil
}

func dixonCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	r := DualVars(x)[0]
	return r.K(0.412).Plus(0.05).Mul(r).Plus(0.4), nil, nil
}

var (
	richardsonMinReCore  = fitCore(25.7, 0.0365)
	saxenaVogelMinReCore = fitCore(25.28, 0.0571)
	thonglimpMinReCore   = fitCore(31.6, 0.0425)
	wenYuMinReCore       = fitCore(33.7, 0.0408)
)

func wenYuInertialCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	p := DualVars(x)[0]
	return p.Powf(-1).K(1.75 * 0.0408).Powf(1.0 / 3.0), nil, nil
}

// wenYuViscousCore uses the implicit derivative of 150 (1 - e) = k p^2 e^3.
func wenYuViscousCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	p := x[0]
	e, err := WenYuVoidageViscous(p)
	if err != nil {
		return Dual{}, nil, err
	}
	k := 2 * 33.7 / 0.0408
	slope := -2 * k * p * e * e * e / (150 + 3*k*p*p*e*e)
	return Dual{e, []float64{slope}}, nil, nil
}

func richardsonZakiCore(x, sd []float64, l [][]float64, _ bool) (Dual, *Warning, error) {
	return Seams(x, sd, l, richardsonZakiExponentNames, 0, []float64{0.2, 1, 200, 500},
		"re: the exponent jumps at a regime seam within two standard deviations",
		func(j int, v []Dual) Dual {
			re, w := v[0], v[1]
			switch j {
			case 0:
				return w.K(19.5).Plus(4.65)
			case 1:
				return w.K(17.5).Plus(4.35).Mul(re.Powf(-0.03))
			case 2:
				return w.K(18).Plus(4.45).Mul(re.Powf(-0.1))
			case 3:
				return re.Powf(-0.1).K(4.45)
			}
			return dualConst(2, 2.39)
		})
}

func roweCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	b := DualVars(x)[0].Powf(0.75)
	return b.K(0.41).Plus(4.7).Div(b.K(0.175).Plus(1)), nil, nil
}

func stokesTerminalCore(x, sd []float64, l [][]float64, full bool) (Dual, *Warning, error) {
	names := stokesTerminalVelocityNames
	if err := guardDifference(x, sd, l, names, full); err != nil {
		return Dual{}, nil, err
	}
	v := DualVars(x)
	d, rp, rf, mu, g := v[0], v[1], v[2], v[3], v[4]
	vel := g.Mul(d).Mul(d.Div(mu)).Mul(rp.Sub(rf).Abs().K(1.0 / 18.0))
	re := rf.Mul(vel).Mul(d).Div(mu)
	spread, err := stdOf(sd, re.D, l, names)
	if err != nil {
		return Dual{}, nil, err
	}
	return vel, near(re.V, spread, 0, 1, "diameter"), nil
}

func stokesRelaxationCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	d, rp, mu := v[0], v[1], v[2]
	return rp.Mul(d).Mul(d.Div(mu)).K(1.0 / 18.0), nil, nil
}

func transientDual(x []float64, distance bool) (Dual, error) {
	time, tau, v0, vt := x[0], x[1], x[2], x[3]
	xx := time / tau
	e := math.Exp(-xx)
	p := -math.Expm1(-xx)
	velocity, err := StokesTransientVelocity(time, tau, v0, vt)
	if err != nil {
		return Dual{}, err
	}
	if !distance {
		slope := (vt - v0) * e
		return Dual{velocity, []float64{slope / tau, -slope * xx / tau, e, p}}, nil
	}
	value, err := StokesTransientDistance(time, tau, v0, vt)
	if err != nil {
		return Dual{}, err
	}
	dv0, err := StokesTransientDistance(time, tau, 1, 0)
	if err != nil {
		return Dual{}, err
	}
	dvt, err := StokesTransientDistance(time, tau, 0, 1)
	if err != nil {
		return Dual{}, err
	}
	return Dual{value, []float64{velocity, (v0 - vt) * (p - xx*e), dv0, dvt}}, nil
}

func stokesTransientVelocityCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	d, err := transientDual(x, false)
	return d, nil, err
}

func stokesTransientDistanceCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	d, err := transientDual(x, true)
	return d, nil, err
}
