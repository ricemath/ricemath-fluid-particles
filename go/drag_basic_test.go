package fluidparticles

import (
	"fmt"
	"math"
	"testing"
)

func replayGroup[T Float](t *testing.T, names []string, functions []func(T) (T, error), counts []int) {
	for i, f := range functions {
		r := replay1(t, names[i]+"_drag_coefficient", f)
		wantErrors := 6
		if is32[T]() {
			wantErrors++
		}
		require(t, r.rows == counts[i] && r.errorRows == wantErrors, "counts", r)
	}
}

func basicReplay[T Float](t *testing.T) {
	replayGroup(t, []string{"stokes", "oseen", "schiller_naumann"}, []func(T) (T, error){StokesDragCoefficient[T], OseenDragCoefficient[T], SchillerNaumannDragCoefficient[T]}, []int{16, 18, 25})
}
func TestBasicReplay(t *testing.T) { basicReplay[float64](t); basicReplay[float32](t) }
func must[T Float](t *testing.T, f func(T) (T, error), re T) T {
	t.Helper()
	y, err := f(re)
	require(t, err == nil, err)
	return y
}

func TestStokesDragCoefficientOrderAndLimits(t *testing.T) {
	for _, re := range []float64{1e-12, 1e-9, 1e-6, 1e-4, 0.01, 0.3, 1} {
		s, o, n := must(t, StokesDragCoefficient[float64], re), must(t, OseenDragCoefficient[float64], re), must(t, SchillerNaumannDragCoefficient[float64], re)
		require(t, !(s > o || s > n || math.Abs(o-s-4.5) > 4*eps[float64]()*o), "order at %g", re)
		require(t, !(re <= 1e-6 && (math.Abs(o/s-1) > re || math.Abs(n/s-1) > 0.2*math.Pow(re, 0.687))), "limit at %g", re)
	}
	n, s := must(t, SchillerNaumannDragCoefficient[float64], 1e-12), must(t, StokesDragCoefficient[float64], 1e-12)
	require(t, closeTo(n, s, 1e-8/eps[float64]()), "Stokes limit")
	cd := must(t, SchillerNaumannDragCoefficient[float64], 1000)
	require(t, !(cd < 0.43 || cd >= 0.44), cd)
	falls(t, SchillerNaumannDragCoefficient[float64], []float64{1e-3, 0.1, 1, 10, 100, 1000})
	for _, re := range []float32{1e-6, 0.01, 0.9, 3, 77, 999} {
		agree(t, SchillerNaumannDragCoefficient[float32], SchillerNaumannDragCoefficient[float64], re, 16*eps[float32]())
	}
}

func TestReplayFloatHelpers(t *testing.T) {
	require(t, checkFinite("v", -1.0) == nil && checkFinite("v", math.Inf(1)) != nil, "finite domain")
	require(t, checkNonNegative("v", 0.0) == nil && checkNonNegative("v", -1.0) != nil, "nonnegative domain")
	for _, v := range []float64{math.NaN(), math.Inf(1), -1, 0, 1} {
		require(t, !((checkOpenUnit("v", v) == nil) != (v > 0 && v < 1)), v)
	}
	require(t, !(abs(-2.5) != 2.5 || sqrt(float32(9)) != 3 || ln(1.0) != 0 || log10(100.0) != 2 || expM1(0.0) != 0), "math wrappers")
	require(t, !(fmin(math.NaN(), 1.0) != 1 || !isNaN(fmax(1.0, math.NaN()))), "NaN selection")
}

func require(t *testing.T, ok bool, f any, a ...any) {
	t.Helper()
	if !ok {
		t.Fatal(fmt.Sprint(f), a)
	}
}
