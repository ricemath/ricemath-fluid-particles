package fluidparticles

import "math"

// Exact derivatives of the drag formulas, independent of the plain implementation.

func logAdd(a, b [2]float64) [2]float64 {
	m := math.Max(a[0], b[0])
	x, y := math.Exp(a[0]-m), math.Exp(b[0]-m)
	return [2]float64{m + math.Log(x+y), (x*a[1] + y*b[1]) / (x + y)}
}

func logHarmonic(a, b [2]float64) [2]float64 {
	inv := logAdd([2]float64{-a[0], -a[1]}, [2]float64{-b[0], -b[1]})
	return [2]float64{-inv[0], -inv[1]}
}

func almedeijGradient(r float64) float64 {
	lr := math.Log(r)
	a := [2]float64{10 * (math.Log(24) - lr), -10}
	b := [2]float64{10 * (math.Log(21) - 0.67*lr), -6.7}
	c := [2]float64{10 * (math.Log(4) - 0.33*lr), -3.3}
	d := [2]float64{10 * math.Log(0.4), 0}
	p1 := logAdd(logAdd(a, b), logAdd(c, d))
	p2 := logHarmonic([2]float64{10 * (math.Log(0.148) + 0.11*lr), 1.1}, [2]float64{10 * math.Log(0.5), 0})
	p3 := [2]float64{10 * (math.Log(1.57e8) - 1.625*lr), -16.25}
	p4 := logHarmonic([2]float64{10 * (math.Log(6e-17) + 2.63*lr), 26.3}, [2]float64{10 * math.Log(0.2), 0})
	total := logAdd(logHarmonic(logAdd(p1, p2), p3), p4)
	return math.Exp(total[0]/10) / r * (total[1] / 10)
}

// dragGradient returns d(Cd)/d(re) for the named correlation.
func dragGradient(name string, r float64) float64 {
	stokes := -24.0 / r / r
	pw := math.Pow
	switch name {
	case "stokes", "oseen", "engelund_hansen":
		return stokes
	case "schiller_naumann":
		return stokes + 3.6*(-0.313)*pw(r, -1.313)
	case "clift_gauvin":
		q := 5070.0 * pw(r, -0.94)
		return stokes + 24.0*0.152*(-0.323)*pw(r, -1.323) + 0.417*0.94/r*(q/(1.0+q))/(1.0+q)
	case "haider_levenspiel":
		return stokes + 24.0*0.1806*(-0.3541)*pw(r, -1.3541) + 0.4251*6880.95/(r+6880.95)/(r+6880.95)
	case "morrison":
		a := r / 5.0
		p := pw(a, 1.52)
		x := r / 263000.0
		q := pw(x, 8.0)
		return stokes + 2.6/5.0/(1.0+p)*(1.0-1.52*p/(1.0+p)) +
			0.411*pw(x, 0.06)/(1.0+q)/r*(0.06-8.0*q/(1.0+q)) + 0.8*pw(r, -0.2)/461000.0
	case "almedeij":
		return almedeijGradient(r)
	}
	return dragGradientMore(name, r)
}

// dragGradientMore holds the remaining correlations of dragGradient.
func dragGradientMore(name string, r float64) float64 {
	stokes := -24.0 / r / r
	pw := math.Pow
	switch name {
	case "ceylan":
		a := 0.952 * pw(r, -0.25)
		b := 1.30 * pw(r, -0.5)
		return 10.11*pw(r, -2.0/3.0)*math.Exp(a)/r*(-2.0/3.0-0.25*a) -
			0.03859*pw(r, -4.0/3.0)*math.Exp(b)/r*(-4.0/3.0-0.5*b) +
			0.037e-4*math.Exp(-0.125e-4*r)*(1.0-0.125e-4*r) -
			0.116e-10*r*math.Exp(-0.444e-5*r)*(2.0-0.444e-5*r)
	case "cheng":
		p := 1.0 + 0.27*r
		y := 0.04 * pw(r, 0.38)
		return 24.0/r/r*pw(p, 0.43)*(-1.0+0.43*0.27*r/p) + 0.47*math.Exp(-y)*0.38*y/r
	case "khan_richardson":
		a := 2.49 * pw(r, -0.328)
		b := 0.34 * pw(r, 0.067)
		return 3.18 * pw(a+b, 2.18) * (-0.328*a + 0.067*b) / r
	case "swamee_ojha":
		p := pw(130.0/r, 0.72) * pw(r/24.0, 1.6)
		h := pw(40000.0/r, 2.0)
		b := pw(1.0+h, -0.25)
		q := b * pw(r/24.0, 4.0) / (16.0 * pw(1.0+p, 2.5))
		lp := 0.88 * p / (1.0 + p)
		lq := 0.5*h/(1.0+h) + 4.0 - 2.5*lp
		return 24.0 / r / r * pw(1.0+p, 0.625) * pw(1.0+q, 0.25) * (-1.0 + 0.625*lp + 0.25*q/(1.0+q)*lq)
	case "rouse":
		return stokes - 1.5/r/math.Sqrt(r)
	case "graf":
		s := math.Sqrt(r)
		return stokes - 3.65/s/(1.0+s)/(1.0+s)
	case "mikhailov_freire":
		a := 1617933.0/2030.0 + r*(178861.0/1063.0+1219.0/1084.0*r)
		b := 77531.0/422.0 + r*(13529.0/976.0-r/71154.0)
		da := 178861.0/1063.0 + 2.0*1219.0/1084.0*r
		db := 13529.0/976.0 - 2.0*r/71154.0
		return 3808.0 / 681.0 * a / b / r * (da/a - db/b - 1.0/r)
	}
	return math.NaN()
}

// dragPropagate is the shared single-input path for the Reynolds-number drag functions.
func dragPropagate[T Float](plain func(T) (T, error), name string, lo, hi float64, re, sd []T, corr [][]T) (Propagated[T], error) {
	if len(re) != 1 || len(sd) != 1 {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	v, err := plain(re[0])
	if err != nil {
		return Propagated[T]{}, err
	}
	lower, err := correlationFactor(1, matF64(corr))
	if err != nil {
		return Propagated[T]{}, err
	}
	w := near(float64(re[0]), float64(sd[0]), float64(T(lo)), float64(T(hi)), "re")
	return finishUncertain(v, sd, []float64{dragGradient(name, float64(re[0]))}, lower, w, []string{"re"})
}

func dragU[T Float](plain func(T) (T, error), name string, lo, hi float64, re Measured[T]) (Uncertain[T], error) {
	p, err := dragPropagate(plain, name, lo, hi, []T{re.Value}, []T{re.StdDev}, nil)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return p.Output, nil
}
