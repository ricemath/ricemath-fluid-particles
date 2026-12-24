package fluidparticles

import "math"

// Cores of the shape drag functions: exact forward-mode derivatives of the plain formulas.
// A sphericity of exactly 1 has an infinite slope in the Ganser and Holzer-Sommerfeld shape
// factors; it is unavailable there for an input with a standard deviation and in Propagate.

func guardOne(x, sd float64, full bool) error {
	if x >= 1 && (full || sd > 0) {
		return unavailable("sphericity: the slope is infinite at sphericity 1")
	}
	return nil
}

// shapeFactor is 10^(a (-log10 p)^e), which is 1 at p = 1.
func shapeFactor(p Dual, atOne bool, a, e float64) Dual {
	if atOne {
		return dualConst(p.n(), 1)
	}
	return p.Ln().K(-1 / math.Ln10).Powf(e).K(a * math.Ln10).Exp()
}

func factorCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	k := DualVars(x)[0]
	return k.Plus(2.0 / 3.0).Div(k.Plus(1)), nil, nil
}

func hrDragCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	re, k := v[0], v[1]
	f := k.Plus(2.0 / 3.0).Div(k.Plus(1))
	return f.Mul(dualConst(2, 24).Div(re)), nil, nil
}

func hrVelocityCore(x, sd []float64, l [][]float64, full bool) (Dual, *Warning, error) {
	names := HadamardRybczynskiTerminalVelocityNames
	if err := guardDifference(x, sd, l, names, 1, 2, full); err != nil {
		return Dual{}, nil, err
	}
	v := DualVars(x)
	d, rp, rf, mu, mup, g := v[0], v[1], v[2], v[3], v[4], v[5]
	kappa := mup.Div(mu)
	if !isFinite(kappa.V) {
		return Dual{}, nil, unavailable("mu_particle: the viscosity ratio overflows")
	}
	factor := kappa.Plus(2.0 / 3.0).Div(kappa.Plus(1))
	stokes := g.Mul(d).Mul(d.Div(mu)).Mul(rp.Sub(rf).Abs().K(1.0 / 18.0))
	vel := stokes.Div(factor)
	re := rf.Mul(vel).Mul(d).Div(mu)
	spread, err := stdOf(sd, re.D, l, names)
	if err != nil {
		return Dual{}, nil, err
	}
	return vel, near(re.V, spread, 0, 1, "diameter"), nil
}

func hlCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	re, p := v[0], v[1]
	c := func(a float64) Dual { return dualConst(2, a) }
	a := c(2.3288).Add(p.Mul(c(-6.4581).Add(p.Mul(c(2.4486))))).Exp()
	b := c(0.0964).Add(c(0.5565).Mul(p))
	cc := c(4.905).Add(p.Mul(c(-13.8944).Add(p.Mul(c(18.4222).Add(p.Mul(c(-10.2599))))))).Exp()
	d := c(1.4681).Add(p.Mul(c(12.2584).Add(p.Mul(c(-20.7322).Add(p.Mul(c(15.8855))))))).Exp()
	first := c(24).Div(re).Mul(c(1).Add(a.Mul(re.Pw(b))))
	return first.Add(cc.Mul(re).Div(re.Add(d))), nil, nil
}

func ganserCore(x, sd []float64, _ [][]float64, full bool) (Dual, *Warning, error) {
	if err := guardOne(x[1], sd[1], full); err != nil {
		return Dual{}, nil, err
	}
	v := DualVars(x)
	re, p := v[0], v[1]
	c := func(a float64) Dual { return dualConst(2, a) }
	w := p.Sqrt()
	k1 := w.K(3).Div(w.Plus(2))
	k2 := shapeFactor(p, x[1] >= 1, 1.8148, 0.5743)
	r := re.Mul(k1).Mul(k2)
	inner := c(24).Div(r).Mul(c(1).Add(c(0.1118).Mul(r.Powf(0.6567)))).Add(c(0.4305).Mul(r).Div(r.Plus(3305)))
	return k2.Mul(inner), nil, nil
}

func holzerCore(x, sd []float64, _ [][]float64, full bool) (Dual, *Warning, error) {
	if err := guardOne(x[1], sd[1], full); err != nil {
		return Dual{}, nil, err
	}
	v := DualVars(x)
	re, p3, pc3 := v[0], v[1], v[2]
	c := func(a float64) Dual { return dualConst(3, a) }
	shape := c(1)
	if x[1] < 1 {
		shape = p3.Ln().K(-1 / math.Ln10).Powf(0.2).K(0.4 * math.Ln10).Exp()
	}
	cd := c(8).Div(re.Mul(pc3.Sqrt())).
		Add(c(16).Div(re.Mul(p3.Sqrt()))).
		Add(c(3).Div(re.Sqrt().Mul(p3.Powf(0.75)))).
		Add(c(0.42).Mul(shape).Div(pc3))
	return cd, nil, nil
}

func tranCongCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	re, r, circ := v[0], v[1], v[2]
	c := func(a float64) Dual { return dualConst(3, a) }
	xx := r.Mul(re)
	root := circ.Sqrt()
	first := c(24).Mul(r).Div(re).Mul(c(1).Add(c(0.15).Div(root).Mul(xx.Powf(0.687))))
	second := c(0.42).Mul(r).Mul(r).Div(root.Mul(c(1).Add(c(42500).Mul(xx.Powf(-1.16)))))
	return first.Add(second), nil, nil
}
