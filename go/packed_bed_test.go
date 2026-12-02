package fluidparticles

import (
	"math"
	"testing"
)

func bedFunctions[T Float]() []struct {
	name string
	call func(T, T, T, T, T) (T, error)
} {
	return []struct {
		name string
		call func(T, T, T, T, T) (T, error)
	}{
		{"ergun_pressure_gradient", ErgunPressureGradient[T]},
		{"kta_pressure_gradient", KtaPressureGradient[T]},
		{"kozeny_carman_pressure_gradient", KozenyCarmanPressureGradient[T]},
		{"ergun_superficial_velocity", ErgunSuperficialVelocity[T]},
	}
}

// Given bed fixtures, when both types replay, then all O/X/P and error rows pass.
func bedReplay[T Float](t *testing.T) {
	t.Helper()
	total := 0
	for i, f := range bedFunctions[T]() {
		r := replay1[T](t, f.name, f.call)
		t.Logf("%s float32=%t: rows=%d errors=%d X=%d P=%d worst=%g eps", f.name, is32[T](), r.rows, r.errorRows, r.xRows, r.monoSteps, r.worst)
		require(t, r.rows == []int{169, 169, 168, 169}[i] && r.errorRows == []int{19, 124, 79, 19}[i], f.name, r)
		total += r.rows
	}
	require(t, total+52+56+39 == 822, total)
}

func TestErgunPressureGradientKtaPressureGradientKozenyCarmanPressureGradientErgunSuperficialVelocityReplay(t *testing.T) {
	bedReplay[float64](t)
	bedReplay[float32](t)
}

// Given valid bed inputs, when evaluated, then inverse, viscous and monotonic properties hold.
func bedProperties[T Float](t *testing.T) {
	t.Helper()
	c := fromF64[T]
	for _, e := range []T{0.35, 0.4, 0.5} {
		for _, v := range []T{1e-6, 1e-5, 1e-4} {
			kc, err := KozenyCarmanPressureGradient(c(0.001), e, v, c(1000), c(0.001))
			require(t, err == nil, err)
			viscous, err := ErgunPressureGradient(c(0.001), e, v, c(1e-30), c(0.001))
			require(t, err == nil && closeTo(kc, c(1.2)*viscous, 8), kc, viscous, err)
		}
	}
	for _, fluid := range [][2]T{{1000, 1e-3}, {1.2, 1.8e-5}} {
		for _, v := range []T{0, 1e-6, 1e-3, 0.1, 3} {
			g, err := ErgunPressureGradient(c(0.002), c(0.4), v, fluid[0], fluid[1])
			require(t, err == nil, err)
			back, err := ErgunSuperficialVelocity(c(0.002), c(0.4), g, fluid[0], fluid[1])
			require(t, err == nil && closeTo(back, v, 16), v, back, err)
		}
	}
	for i, f := range bedFunctions[T]()[:3] {
		previous := T(0)
		for _, v := range []T{1e-6, 1e-5, 1e-4} {
			d, e, rho, mu := c(0.001), c(0.4), c(1000), c(0.001)
			if i == 1 {
				d, e, rho, mu = c(0.06), c(0.39), c(4), c(3.5e-5)
				v *= 1000
			}
			g, err := f.call(d, e, v, rho, mu)
			require(t, err == nil && g > previous, f.name, v, g, previous, err)
			previous = g
		}
	}
}

func TestErgunPressureGradientKozenyCarmanPressureGradientProperties(t *testing.T) {
	bedProperties[float64](t)
	bedProperties[float32](t)
}

// Given invalid or out-of-range inputs, when evaluated, then argument checks precede ranges.
func bedErrors[T Float](t *testing.T) {
	t.Helper()
	c := fromF64[T]
	for i, f := range bedFunctions[T]() {
		flowName := "velocity"
		if i == 3 {
			flowName = "gradient"
		}
		for j, name := range []string{"diameter", "voidage", flowName, "rho_fluid", "mu"} {
			a := [5]T{1, 0.4, 1, 1, 1}
			for k := j; k < len(a); k++ {
				a[k] = T(math.NaN())
			}
			_, err := f.call(a[0], a[1], a[2], a[3], a[4])
			require(t, isError("InvalidInput:"+name, err), f.name, name, err)
		}
		_, err := f.call(c(0.001), T(1), c(0.1), c(1000), c(0.001))
		require(t, isError("InvalidInput:voidage", err), f.name, err)
	}
	for _, tc := range []struct {
		call func(T, T, T, T, T) (T, error)
		e, v T
		want string
	}{
		{KtaPressureGradient[T], 0.5, 0.01, "OutOfRange:voidage"},
		{KtaPressureGradient[T], 0.4, 1e-6, "OutOfRange:velocity"},
		{KtaPressureGradient[T], 0.4, 0, "OutOfRange:velocity"},
		{KtaPressureGradient[T], 0.4, 100, "OutOfRange:velocity"},
		{KozenyCarmanPressureGradient[T], 0.4, 0.1, "OutOfRange:velocity"},
	} {
		_, err := tc.call(c(0.001), tc.e, tc.v, c(1000), c(0.001))
		require(t, isError(tc.want, err), tc.want, err)
	}
	for _, e := range []T{0.36, 0.42} {
		_, err := KtaPressureGradient(c(0.001), e, c(0.001), c(1000), c(0.001))
		require(t, err == nil, e, err)
	}
}

func TestKtaPressureGradientErgunSuperficialVelocityStatedRangesAndChecks(t *testing.T) {
	bedErrors[float64](t)
	bedErrors[float32](t)
}
