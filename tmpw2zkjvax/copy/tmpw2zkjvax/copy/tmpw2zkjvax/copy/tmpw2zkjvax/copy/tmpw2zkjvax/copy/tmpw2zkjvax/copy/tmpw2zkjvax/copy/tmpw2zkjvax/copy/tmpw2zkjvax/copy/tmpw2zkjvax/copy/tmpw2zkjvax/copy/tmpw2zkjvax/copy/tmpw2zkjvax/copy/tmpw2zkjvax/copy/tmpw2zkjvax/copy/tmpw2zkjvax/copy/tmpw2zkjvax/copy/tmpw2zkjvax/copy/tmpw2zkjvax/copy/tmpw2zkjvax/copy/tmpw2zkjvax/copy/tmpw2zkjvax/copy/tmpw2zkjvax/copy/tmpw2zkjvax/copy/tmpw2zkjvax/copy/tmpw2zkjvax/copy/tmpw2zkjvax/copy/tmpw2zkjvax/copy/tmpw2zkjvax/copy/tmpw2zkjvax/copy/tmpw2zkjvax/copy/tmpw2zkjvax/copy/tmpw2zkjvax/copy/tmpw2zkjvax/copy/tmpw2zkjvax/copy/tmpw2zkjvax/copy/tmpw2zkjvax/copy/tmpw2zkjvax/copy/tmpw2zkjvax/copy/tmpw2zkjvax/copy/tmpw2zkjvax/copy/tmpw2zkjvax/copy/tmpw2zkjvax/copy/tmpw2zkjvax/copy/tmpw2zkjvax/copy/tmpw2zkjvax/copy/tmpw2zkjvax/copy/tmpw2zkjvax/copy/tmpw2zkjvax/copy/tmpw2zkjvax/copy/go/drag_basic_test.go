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
		r := replay1[T](t, name, f)
		t.Logf("%s: rows=%d errors=%d x=%d mono=%d worst=%g", name, r.rows, r.errorRows, r.xRows, r.monoSteps, r.worst)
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
		require(t, !(s > o || s > n || math.Abs(o-s-4.5) > 4*eps[float64]()*o), "order", re)
		require(t, !(re <= 1e-6 && (math.Abs(o/s-1) > re || math.Abs(n/s-1) > 0.2*math.Pow(re, 0.687))), "limit", re)
	}
}

func require(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}

// Given each stated range, its end succeeds and the next representable input fails.
func dragEnds[T Float](t *testing.T) {
	for i, f := range dragFunctions[T]() {
		top := fromF64[T]([]float64{1, 5, 1000, 3e5, 2.6e5, 1e6, 1e6, 1e6}[i])
		must(t, f, top)
		next := T(math.Nextafter(float64(top), math.Inf(1)))
		if is32[T]() {
			next = T(math.Nextafter32(float32(top), float32(math.Inf(1))))
		}
		_, err := f(next)
		require(t, isError("OutOfRange:re", err), i, err)
		for _, re := range []T{0, -1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
			_, err = f(re)
			require(t, isError("InvalidInput:re", err), i, re, err)
		}
	}
	cd := must(t, SchillerNaumannDragCoefficient[T], 1000)
	require(t, cd >= fromF64[T](0.43) && cd < fromF64[T](0.44), cd)
	must(t, CeylanDragCoefficient[T], fromF64[T](0.1))
	_, err := CeylanDragCoefficient(fromF64[T](0.1) * (1 - epsilon[T]()))
	require(t, isError("OutOfRange:re", err), err)
}

func TestStokesDragCoefficientEndsOfTheRanges(t *testing.T) {
	dragEnds[float64](t)
	dragEnds[float32](t)
}
