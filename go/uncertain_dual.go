package fluidparticles

import "math"

// Forward-mode helpers and the shared driver of the multi-input uncertain functions.

func (a Dual) n() int { return len(a.D) }

func dualConst(n int, v float64) Dual { return Dual{v, make([]float64, n)} }

func (a Dual) chain(v, slope float64) Dual {
	d := make([]float64, len(a.D))
	for i, x := range a.D {
		d[i] = x * slope
	}
	return Dual{v, d}
}

func (a Dual) zip(o Dual, v, sa, sb float64) Dual {
	d := make([]float64, len(a.D))
	for i := range d {
		d[i] = a.D[i]*sa + o.D[i]*sb
	}
	return Dual{v, d}
}

// Add returns a + o.
func (a Dual) Add(o Dual) Dual { return a.zip(o, a.V+o.V, 1, 1) }

// Sub returns a - o.
func (a Dual) Sub(o Dual) Dual { return a.zip(o, a.V-o.V, 1, -1) }

// Mul returns a * o.
func (a Dual) Mul(o Dual) Dual { return a.zip(o, a.V*o.V, o.V, a.V) }

// Div returns a / o.
func (a Dual) Div(o Dual) Dual {
	q := a.V / o.V
	return a.zip(o, q, 1/o.V, -q/o.V)
}

// Powf raises a to a constant power.
func (a Dual) Powf(p float64) Dual {
	return a.chain(math.Pow(a.V, p), p*math.Pow(a.V, p-1))
}

// Sqrt returns the square root of a.
func (a Dual) Sqrt() Dual {
	v := math.Sqrt(a.V)
	return a.chain(v, 0.5/v)
}

// Abs returns |a|; the slope at 0 is 0 (callers guard that point).
func (a Dual) Abs() Dual {
	s := 0.0
	if a.V > 0 {
		s = 1
	} else if a.V < 0 {
		s = -1
	}
	return a.chain(math.Abs(a.V), s)
}

// Exp returns e^a.
func (a Dual) Exp() Dual {
	v := math.Exp(a.V)
	return a.chain(v, v)
}

// Ln returns the natural logarithm of a.
func (a Dual) Ln() Dual { return a.chain(math.Log(a.V), 1/a.V) }

// K returns a * c for a constant c.
func (a Dual) K(c float64) Dual { return a.chain(a.V*c, c) }

// Plus returns a + c for a constant c.
func (a Dual) Plus(c float64) Dual { return a.chain(a.V+c, 1) }

// Pw raises a to a derivative-carrying power; a term with a zero factor derivative is skipped.
func (a Dual) Pw(e Dual) Dual {
	v := math.Pow(a.V, e.V)
	sa, sb := 0.0, 0.0
	if e.V != 0 {
		sa = e.V * math.Pow(a.V, e.V-1)
	}
	if a.V > 0 {
		sb = v * math.Log(a.V)
	}
	d := make([]float64, len(a.D))
	for i := range d {
		x, y := 0.0, 0.0
		if a.D[i] != 0 {
			x = a.D[i] * sa
		}
		if e.D[i] != 0 {
			y = e.D[i] * sb
		}
		d[i] = x + y
	}
	return Dual{v, d}
}

// guardDifference is unavailable when the difference of inputs 1 and 2 has no single derivative.
func guardDifference(x, sd []float64, lower [][]float64, names []string, full bool) error {
	return guardDifferenceAt(x, sd, lower, names, 1, 2, full)
}

// guardDifferenceAt is guardDifference for the difference of inputs plus and minus.
func guardDifferenceAt(x, sd []float64, lower [][]float64, names []string, plus, minus int, full bool) error {
	g := make([]float64, len(x))
	g[plus], g[minus] = 1, -1
	delta := x[plus] - x[minus]
	dsd, err := stdOf(sd, g, lower, names)
	if err != nil {
		return err
	}
	if (delta == 0 && (full || dsd > 0)) || (dsd > 0 && math.Abs(delta) <= 2*dsd) {
		return unavailable("a density difference has no single derivative near zero")
	}
	return nil
}

// dualCore evaluates one function with derivatives: inputs, standard deviations and the lower factor.
type dualCore func(x, sd []float64, lower [][]float64, full bool) (Dual, *Warning, error)

// runDual is the shared driver of the U and Propagate forms of a multi-input function.
func runDual[T Float](plain func() (T, error), values, sd []T, correlation [][]T, full bool, names []string, ranges [][2]float64, core dualCore) (Propagated[T], error) {
	n := len(names)
	if len(values) != n || len(sd) != n {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	v, err := plain()
	if err != nil {
		return Propagated[T]{}, err
	}
	for i, s := range sd {
		if !isFinite(s) || s < 0 {
			return Propagated[T]{}, &BadStdDevError{names[i]}
		}
	}
	lower, err := correlationFactor(n, matF64(correlation))
	if err != nil {
		return Propagated[T]{}, err
	}
	x, s64 := toF64(values), toF64(sd)
	dual, extra, err := core(x, s64, lower, full)
	if err != nil {
		return Propagated[T]{}, err
	}
	gradient := append([]float64(nil), dual.D...)
	if !full {
		for i, s := range sd {
			if s == 0 {
				gradient[i] = 0
			}
		}
	}
	w := extra
	for i := 0; w == nil && i < n; i++ {
		w = near(x[i], s64[i], ranges[i][0], ranges[i][1], names[i])
	}
	return finishUncertain(v, sd, gradient, lower, w, names)
}

// measuredU runs the U form: one Measured per input in argument order.
func measuredU[T Float](plain func() (T, error), m []Measured[T], names []string, ranges [][2]float64, core dualCore) (Uncertain[T], error) {
	values, sd := make([]T, len(m)), make([]T, len(m))
	for i, x := range m {
		values[i], sd[i] = x.Value, x.StdDev
	}
	p, err := runDual(plain, values, sd, nil, false, names, ranges, core)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return p.Output, nil
}
