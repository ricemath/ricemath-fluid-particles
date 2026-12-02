package fluidparticles

import (
	"fmt"
	"math"
	"strings"
	"testing"
)

func dragFunctions[T Float]() []func(T) (T, error) {
	return []func(T) (T, error){StokesDragCoefficient[T], OseenDragCoefficient[T], SchillerNaumannDragCoefficient[T], CliftGauvinDragCoefficient[T], HaiderLevenspielDragCoefficient[T], MorrisonDragCoefficient[T], AlmedeijDragCoefficient[T], CeylanDragCoefficient[T]}
}

func dragReplay[T Float](t *testing.T) {
	for i, f := range dragFunctions[T]() {
		name := strings.Fields("stokes oseen schiller_naumann clift_gauvin haider_levenspiel morrison almedeij ceylan")[i] + "_drag_coefficient"
		wantErrors := []int{6, 6, 6, 6, 6, 6, 5, 6}[i]
		var r report
		if i < 6 {
			r = replay1(t, name, f)
			if is32[T]() {
				wantErrors++
			}
		} else {
			r = replayTable(t, moreData[T](t), name, func(_ string, a []T) (T, error) { return f(a[0]) })
		}
		require(t, r.rows == []int{16, 18, 25, 35, 34, 37, 21, 15}[i] && r.errorRows == wantErrors, "counts", r)
		top := fromF64[T]([]float64{1, 5, 1000, 3e5, 2.6e5, 1e6, 1e6, 1e6}[i])
		must(t, f, top)
		_, err := f(top * (1 + 4*epsilon[T]()))
		require(t, isError("OutOfRange:re", err), err)
		for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, err = f(T(bad))
			require(t, isError("InvalidInput:re", err), err)
		}
	}
}
func TestDragReplay(t *testing.T) { dragReplay[float64](t); dragReplay[float32](t) }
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
