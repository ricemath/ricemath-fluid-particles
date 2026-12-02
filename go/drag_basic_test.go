package fluidparticles

import (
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
		r := replay1(t, name, f)
		t.Logf("%s: rows=%d errors=%d X=%d P=%d worst=%g", name, r.rows, r.errorRows, r.xRows, r.monoSteps, r.worst)
		if is32[T]() && i < 6 {
			wantErrors++
		}
		require(t, r.rows == []int{16, 18, 25, 35, 34, 37, 21, 15}[i] && r.errorRows == wantErrors, "counts", r)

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
	cd := must(t, SchillerNaumannDragCoefficient[float64], 1000)
	require(t, !(cd < 0.43 || cd >= 0.44), cd)
}

func require(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}
