package fluidparticles

// Cores of the dimensionless-number functions: exact forward-mode derivatives.

const velocitySlope = "velocity: |velocity| has no single slope near zero"

// guardAbs is unavailable when |x[k]| has no single slope: at 0, or within 2 standard deviations of 0.
func guardAbs(x, sd []float64, k int, full bool, reason string) error {
	if (sd[k] > 0 && absf(x[k]) <= 2*sd[k]) || (x[k] == 0 && full) {
		return unavailable(reason)
	}
	return nil
}

func absf(v float64) float64 {
	if v < 0 {
		return -v
	}
	return v
}

func particleReynoldsCore(x, sd []float64, _ [][]float64, full bool) (Dual, *Warning, error) {
	if err := guardAbs(x, sd, 0, full, velocitySlope); err != nil {
		return Dual{}, nil, err
	}
	v := DualVars(x)
	return v[2].Mul(v[0].Abs()).Mul(v[1].Div(v[3])), nil, nil
}

func packedBedReynoldsCore(x, sd []float64, _ [][]float64, full bool) (Dual, *Warning, error) {
	if err := guardAbs(x, sd, 0, full, velocitySlope); err != nil {
		return Dual{}, nil, err
	}
	v := DualVars(x)
	return v[2].Mul(v[0].Abs()).Mul(v[1].Div(v[3])).Div(v[4].K(-1).Plus(1)), nil, nil
}

func archimedesCore(x, sd []float64, l [][]float64, full bool) (Dual, *Warning, error) {
	if err := guardDifference(x, sd, l, ArchimedesNumberNames, 1, 2, full); err != nil {
		return Dual{}, nil, err
	}
	v := DualVars(x)
	d, rp, rf, mu, g := v[0], v[1], v[2], v[3], v[4]
	q := d.Div(mu)
	return g.Mul(d).Mul(rf).Mul(rp.Sub(rf).Abs()).Mul(q).Mul(q), nil, nil
}

func dimensionlessDiameterCore(x, sd []float64, l [][]float64, full bool) (Dual, *Warning, error) {
	if err := guardDifference(x, sd, l, DimensionlessDiameterNames, 1, 2, full); err != nil {
		return Dual{}, nil, err
	}
	v := DualVars(x)
	d, rp, rf, mu, g := v[0], v[1], v[2], v[3], v[4]
	base := g.Mul(rf).Mul(rp.Sub(rf).Abs()).Div(mu.Mul(mu))
	return d.Mul(base.Pw(dualConst(5, 1.0/3.0))), nil, nil
}

func dimensionlessVelocityCore(x, sd []float64, l [][]float64, full bool) (Dual, *Warning, error) {
	if err := guardAbs(x, sd, 0, full, velocitySlope); err != nil {
		return Dual{}, nil, err
	}
	if err := guardDifference(x, sd, l, DimensionlessVelocityNames, 1, 2, full); err != nil {
		return Dual{}, nil, err
	}
	v := DualVars(x)
	vel, rp, rf, mu, g := v[0], v[1], v[2], v[3], v[4]
	base := rf.Mul(rf).Div(g.Mul(mu).Mul(rp.Sub(rf).Abs()))
	return vel.Abs().Mul(base.Pw(dualConst(5, 1.0/3.0))), nil, nil
}

func stokesNumberCore(x, sd []float64, _ [][]float64, full bool) (Dual, *Warning, error) {
	if err := guardAbs(x, sd, 0, full, velocitySlope); err != nil {
		return Dual{}, nil, err
	}
	v := DualVars(x)
	vel, d, rp, mu, length := v[0], v[1], v[2], v[3], v[4]
	return rp.Mul(d).Mul(d).Mul(vel.Abs()).Div(mu.Mul(length).K(18)), nil, nil
}

func fergusonChurchCore(x, _ []float64, _ [][]float64, _ bool) (Dual, *Warning, error) {
	v := DualVars(x)
	d, c1, c2 := v[0], v[1], v[2]
	if d.V == 0 {
		return dualConst(3, 0), nil, nil
	}
	dd := d.Mul(d)
	return dd.Div(c1.Add(c2.K(0.75).Mul(dd).Mul(d).Sqrt())), nil, nil
}
