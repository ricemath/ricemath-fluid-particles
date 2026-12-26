package fluidparticles

import "math"

// Cores of the bed, bubble and wall-factor functions: exact forward-mode derivatives of the
// plain formulas, with the branch rules, warnings and unavailable outputs of the Rust core.

// guardPair is unavailable when x[i] - x[j] has no single derivative near zero.
func guardPair(x, sd []float64, lower [][]float64, names []string, i, j int, full bool) error {
	g := make([]float64, len(x))
	g[i], g[j] = 1, -1
	delta := x[i] - x[j]
	dsd, err := stdOf(sd, g, lower, names)
	if err != nil {
		return err
	}
	if (delta == 0 && (full || dsd > 0)) || (dsd > 0 && math.Abs(delta) <= 2*dsd) {
		return unavailable(names[i] + " - " + names[j] + " has no single derivative near zero")
	}
	return nil
}

func fitCore(c1, c2 float64) dualCore {
	return func(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
		t := DualVars(x)[0].K(c2)
		return t.Div(t.Plus(c1 * c1).Sqrt().Plus(c1)), nil, nil
	}
}

var (
	babuCore       = fitCore(25.25, 0.0651)
	chitesterCore  = fitCore(28.7, 0.0494)
	graceMinReCore = fitCore(27.2, 0.0408)
)

func bedHeightCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	h0, e0, e := v[0], v[1], v[2]
	return h0.Mul(e0.K(-1).Plus(1)).Div(e.K(-1).Plus(1)), nil, nil
}

func ergunMinReCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	ar, e, p := v[0], v[1], v[2]
	m := e.K(-1).Plus(1)
	b := m.K(150).Div(p.Mul(p).Mul(e).Mul(e).Mul(e))
	ratio := ar.Div(b)
	q := p.K(7).Div(m.K(150)).Mul(ratio)
	return ratio.K(2).Div(q.Plus(1).Sqrt().Plus(1)), nil, nil
}

func pressureDropCore(x, sd []float64, l [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	h, e, rp, rf, g := v[0], v[1], v[2], v[3], v[4]
	delta := rp.Sub(rf)
	s, err := stdOf(sd, delta.D, l, pressureDropNames())
	if err != nil {
		return Dual{}, nil, err
	}
	w := near(delta.V, s, 0, math.Inf(1), "rho_particle")
	return h.Mul(e.K(-1).Plus(1)).Mul(delta).Mul(g), w, nil
}

func pressureDropNames() []string { return fluidizedBedPressureDropNames }

func eotvosCore(x, sd []float64, l [][]float64, full bool) (Dual, *Warning, error) {
	if err := guardPair(x, sd, l, eotvosNumberNames, 1, 2, full); err != nil {
		return Dual{}, nil, err
	}
	v := DualVars(x)
	d, rp, rf, s, g := v[0], v[1], v[2], v[3], v[4]
	return g.Mul(d).Mul(d.Div(s)).Mul(rp.Sub(rf).Abs()), nil, nil
}

func daviesTaylorCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	return v[1].Mul(v[0]).Sqrt().K(2.0 / 3.0), nil, nil
}

func ishiiZuberCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	return DualVars(x)[0].Sqrt().K(2.0 / 3.0), nil, nil
}

func tomiyamaClean(x, sd []float64, l [][]float64, _ bool) (Dual, *Warning, error) {
	return tomiyamaDual(x, sd, l, 16, 48, true)
}

func tomiyamaContaminated(x, sd []float64, l [][]float64, _ bool) (Dual, *Warning, error) {
	return tomiyamaDual(x, sd, l, 24, 0, false)
}

var (
	tomiyamaCleanCore        dualCore = tomiyamaClean
	tomiyamaContaminatedCore dualCore = tomiyamaContaminated
)

// tomiyama returns the branch with the largest standard deviation among the branches within
// two standard deviations of the nominal point; the seams are continuous kinks.
func tomiyamaDual(x, sd []float64, l [][]float64, lead, capValue float64, hasCap bool) (Dual, *Warning, error) {
	names := bubbleDragCoefficientTomiyamaCleanNames
	v := DualVars(x)
	re, eo := v[0], v[1]
	a := re.Powf(0.687).K(0.15).Plus(1).K(lead).Div(re)
	c := eo.Div(eo.Plus(4)).K(8.0 / 3.0)
	nearPair := func(p, q Dual) (bool, error) {
		d := p.Sub(q)
		s, err := stdOf(sd, d.D, l, names)
		return s > 0 && math.Abs(d.V) <= 2*s, err
	}
	set := [3]Dual{a, a, a}
	n, inner := 1, a
	if hasCap {
		b := dualConst(2, capValue).Div(re)
		inner = a
		if b.V < a.V {
			inner = b
		}
		isNear, err := nearPair(a, b)
		if err != nil {
			return Dual{}, nil, err
		}
		if isNear {
			set, n = [3]Dual{a, b, a}, 2
		} else {
			set = [3]Dual{inner, inner, inner}
		}
	}
	isNear, err := nearPair(inner, c)
	if err != nil {
		return Dual{}, nil, err
	}
	if isNear {
		if n < 3 {
			set[n] = c
		}
		n++
	} else if c.V > inner.V {
		set, n = [3]Dual{c, c, c}, 1
	}
	if n > 3 {
		n = 3
	}
	best, err := widestBranch(set[:n], c, sd, l, names)
	if err != nil {
		return Dual{}, nil, err
	}
	var w *Warning
	if n > 1 {
		w = &Warning{WarningNearLimit, "re"}
	}
	return best, w, nil
}

// widestBranch returns the candidate with the largest standard deviation (first on a tie).
func widestBranch(set []Dual, fallback Dual, sd []float64, l [][]float64, names []string) (Dual, error) {
	bestU, best := math.Inf(-1), fallback
	for _, cand := range set {
		s, err := stdOf(sd, cand.D, l, names)
		if err != nil {
			return Dual{}, err
		}
		if s > bestU {
			bestU, best = s, cand
		}
	}
	return best, nil
}

// graceBranch returns velocity, Eo, Mo, H and Re for one fit of J.
func graceBranch(x []Dual, high bool) [5]Dual {
	d, rp, rf, mu, s, g := x[0], x[1], x[2], x[3], x[4], x[5]
	delta := rp.Sub(rf).Abs()
	eo := g.Mul(delta).Mul(d).Mul(d.Div(s))
	a, b := mu.Div(s), mu.Div(rf)
	mo := g.Mul(delta.Div(s)).Mul(a.Mul(a)).Mul(b.Mul(b))
	group := mo.Powf(-0.149)
	h := eo.K(4.0 / 3.0).Mul(group).Mul(mu.K(1 / 0.0009).Powf(-0.14))
	var j Dual
	if high {
		j = h.Powf(0.441).K(3.42)
	} else {
		j = h.Powf(0.757).K(0.94)
	}
	re := group.Mul(j.Plus(-0.857))
	return [5]Dual{mu.Div(rf).Div(d).Mul(re), eo, mo, h, re}
}

func graceVelocityCore(x, sd []float64, l [][]float64, full bool) (Dual, *Warning, error) {
	names := graceTerminalVelocityNames
	if err := guardPair(x, sd, l, names, 1, 2, full); err != nil {
		return Dual{}, nil, err
	}
	vars := DualVars(x)
	high := graceBranch(vars, false)[3].V > 59.3
	br := graceBranch(vars, high)
	out, eo, mo, h, re := br[0], br[1], br[2], br[3], br[4]
	other := graceBranch(vars, !high)[0]
	sdh, err := stdOf(sd, h.D, l, names)
	if err != nil {
		return Dual{}, nil, err
	}
	if sdh > 0 && math.Abs(h.V-59.3) <= 2*sdh {
		su, err := stdOf(sd, out.D, l, names)
		if err != nil {
			return Dual{}, nil, err
		}
		so, err := stdOf(sd, other.D, l, names)
		if err != nil {
			return Dual{}, nil, err
		}
		u, side := su, out
		if so > su {
			u, side = so, other
		}
		step := math.Abs(0.94*math.Pow(59.3, 0.757)-3.42*math.Pow(59.3, 0.441)) *
			math.Pow(mo.V, -0.149) * vars[3].V / vars[2].V / x[0]
		if step > 0.01*u {
			return Dual{}, nil, unavailable("terminal velocity jumps between the two fits of J at H = 59.3 (input diameter)")
		}
		scale := 1.0
		if u > 0 {
			scale = (u + step) / u
		}
		d := make([]float64, len(side.D))
		for i, g := range side.D {
			d[i] = g * scale
		}
		return Dual{side.V, d}, &Warning{WarningNearLimit, "diameter"}, nil
	}
	checks := []struct {
		q      Dual
		lo, hi float64
		name   string
	}{
		{eo, math.Inf(-1), 40, "diameter"},
		{mo, math.Inf(-1), 1e-3, "mu"},
		{h, 2, math.Inf(1), "diameter"},
		{re, 0.1, math.Inf(1), "diameter"},
	}
	var w *Warning
	for _, c := range checks {
		s, err := stdOf(sd, c.q.D, l, names)
		if err != nil {
			return Dual{}, nil, err
		}
		if w == nil {
			w = near(c.q.V, s, c.lo, c.hi, c.name)
		}
	}
	return out, w, nil
}

func yieldNumberCore(x, sd []float64, l [][]float64, full bool) (Dual, *Warning, error) {
	if err := guardPair(x, sd, l, gravityYieldNumberNames, 2, 3, full); err != nil {
		return Dual{}, nil, err
	}
	v := DualVars(x)
	ys, d, rp, rf, g := v[0], v[1], v[2], v[3], v[4]
	return ys.Div(g.Mul(d).Mul(rp.Sub(rf).Abs())), nil, nil
}

func ergunGradientCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	d, e, vel, rf, mu := v[0], v[1], v[2], v[3], v[4]
	m := e.K(-1).Plus(1)
	e3 := e.Mul(e).Mul(e)
	return m.Div(e3).Mul(vel.Div(d)).Mul(mu.K(150).Mul(m).Div(d).Add(rf.Mul(vel).K(1.75))), nil, nil
}

// bedReynolds is the bed Reynolds number and its warning against [lo, hi].
func bedReynolds(x, sd []float64, l [][]float64, names []string, lo, hi float64) (re, m Dual, w *Warning, err error) {
	v := DualVars(x)
	d, e, vel, rf, mu := v[0], v[1], v[2], v[3], v[4]
	m = e.K(-1).Plus(1)
	re = vel.Mul(d).Mul(rf).Div(mu).Div(m)
	spread, err := stdOf(sd, re.D, l, names)
	if err != nil {
		return Dual{}, Dual{}, nil, err
	}
	return re, m, near(re.V, spread, lo, hi, "velocity"), nil
}

func ktaCore(x, sd []float64, l [][]float64, _ bool) (Dual, *Warning, error) {
	re, m, w, err := bedReynolds(x, sd, l, ktaPressureGradientNames, 1, 1e5)
	if err != nil {
		return Dual{}, nil, err
	}
	v := DualVars(x)
	d, e, vel, rf := v[0], v[1], v[2], v[3]
	e3 := e.Mul(e).Mul(e)
	psi := re.Powf(-1).K(160).Add(re.Powf(-0.1).K(3))
	return psi.Mul(m.Div(e3)).Mul(rf.Mul(vel)).Mul(vel.Div(d)), w, nil
}

func kozenyCore(x, sd []float64, l [][]float64, _ bool) (Dual, *Warning, error) {
	_, m, w, err := bedReynolds(x, sd, l, kozenyCarmanPressureGradientNames, 0, 10)
	if err != nil {
		return Dual{}, nil, err
	}
	v := DualVars(x)
	d, e, vel, mu := v[0], v[1], v[2], v[4]
	e3 := e.Mul(e).Mul(e)
	return m.Div(e3).Mul(vel.Div(d)).Mul(mu.K(180).Mul(m).Div(d)), w, nil
}

func ergunVelocityCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	d, e, g, rf, mu := v[0], v[1], v[2], v[3], v[4]
	m := e.K(-1).Plus(1)
	e3 := e.Mul(e).Mul(e)
	b := mu.K(150).Mul(m).Mul(m).Div(e3.Mul(d).Mul(d))
	gb := g.Div(b)
	q := rf.K(7).Mul(d).Div(mu.K(150).Mul(m)).Mul(gb)
	return gb.K(2).Div(dualConst(5, 1).Add(q.Plus(1).Sqrt())), nil, nil
}

func expandedBedCore(x, sd []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	w := near(x[0], sd[0], 0, x[1], "velocity")
	if w == nil {
		w = near(x[1], sd[1], x[0], math.Inf(1), "v_terminal")
	}
	return v[0].Div(v[1]).Pw(dualConst(3, 1).Div(v[2])), w, nil
}

func hinderedVelocityCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	return v[0].Mul(v[1].Pw(v[2])), nil, nil
}

func francisCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	w := DualVars(x)[0]
	base := w.K(-1).Plus(1).Div(w.K(-0.475).Plus(1))
	sq := base.Mul(base)
	return sq.Mul(sq), nil, nil
}

func habermanCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	w := DualVars(x)[0]
	ww := w.Mul(w)
	high := w.K(0.72603).Plus(-1.7068).Mul(ww)
	middle := high.Plus(2.0865).Mul(ww)
	num := middle.Plus(-2.105).Mul(w)
	w5 := ww.Mul(ww).Mul(w)
	return num.Plus(1).Div(w5.K(-0.75857).Plus(1)), nil, nil
}

func garsideCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	a := DualVars(x)[0].Powf(0.9).K(0.1)
	return a.K(2.7).Plus(5.1).Div(a.Plus(1)), nil, nil
}

func diFeliceCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	re, w := v[0], v[1]
	exponent := re.K(0.085).Plus(3.3).Div(re.K(0.1).Plus(1))
	base := w.K(-1).Plus(1).Div(w.K(-0.33).Plus(1))
	return base.Pw(exponent), nil, nil
}
