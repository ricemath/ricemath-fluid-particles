package fluidparticles

import (
	"math"
	"testing"
)

func curveReplay[T Float](t *testing.T) {
	for i, f := range []func(T) (T, error){CliftGauvinDragCoefficient[T], HaiderLevenspielDragCoefficient[T], MorrisonDragCoefficient[T]} {
		r := replay1(t, []string{"clift_gauvin", "haider_levenspiel", "morrison"}[i]+"_drag_coefficient", f)
		wantErrors := 6
		if is32[T]() {
			wantErrors++
		}
		if r.rows != []int{35, 34, 37}[i] || r.errorRows != wantErrors {
			t.Fatalf("counts: %+v", r)
		}
	}
	replayMore[T](t)
}
func TestCurveReplay(t *testing.T) { curveReplay[float64](t); curveReplay[float32](t) }
func falls(t *testing.T, f func(float64) (float64, error), grid []float64) {
	t.Helper()
	last := math.Inf(1)
	for _, re := range grid {
		y := must(t, f, re)
		if y >= last {
			t.Fatalf("not falling at %g", re)
		}
		last = y
	}
}

func agree(t *testing.T, narrow func(float32) (float32, error), wide func(float64) (float64, error), re float32, k float64) {
	t.Helper()
	a, b := must(t, narrow, re), must(t, wide, float64(re))
	if math.Abs(float64(a)-b) > k*b {
		t.Fatalf("precision at %g: %g %g", re, a, b)
	}
}

func TestCliftGauvinDragCoefficientProperties(t *testing.T) {
	for i, f := range []func(float64) (float64, error){CliftGauvinDragCoefficient[float64], HaiderLevenspielDragCoefficient[float64], MorrisonDragCoefficient[float64]} {
		narrow := []func(float32) (float32, error){CliftGauvinDragCoefficient[float32], HaiderLevenspielDragCoefficient[float32], MorrisonDragCoefficient[float32]}[i]
		for _, re := range []float64{1e-9, 1e-6} {
			if math.Abs(must(t, f, re)-24/re) > 1e-3*24/re {
				t.Fatal("Stokes limit")
			}
		}
		falls(t, f, []float64{0.01, 0.1, 1, 10, 100, 1000})
		for _, re := range []float32{1e-3, 0.7, 50, 2e4} {
			agree(t, narrow, f, re, 16*eps[float32]())
		}
		if !isFinite(must(t, narrow, 1e-6)) {
			t.Fatal("small f32")
		}
	}
}

func ends[T Float](t *testing.T) {
	for i, f := range []func(T) (T, error){StokesDragCoefficient[T], OseenDragCoefficient[T], SchillerNaumannDragCoefficient[T], CliftGauvinDragCoefficient[T], HaiderLevenspielDragCoefficient[T], MorrisonDragCoefficient[T], AlmedeijDragCoefficient[T], CeylanDragCoefficient[T]} {
		top := fromF64[T]([]float64{1, 5, 1000, 3e5, 2.6e5, 1e6, 1e6, 1e6}[i])
		must(t, f, top)
		_, err := f(top * (1 + 4*epsilon[T]()))
		if !isError("OutOfRange:re", err) {
			t.Fatal(err)
		}
		for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, err = f(T(bad))
			if !isError("InvalidInput:re", err) {
				t.Fatal(err)
			}
		}
	}
}

func TestMorrisonDragCoefficientEndsOfTheRanges(t *testing.T) {
	ends[float32](t)
	ends[float64](t)
	_, err := StokesDragCoefficient(float32(1e-40))
	if !isError("NoValue", err) {
		t.Fatal(err)
	}
	must(t, CeylanDragCoefficient[float32], 0.1)
	must(t, CeylanDragCoefficient[float64], 0.1)
	_, err = CeylanDragCoefficient(math.Nextafter(0.1, 0))
	if !isError("OutOfRange:re", err) {
		t.Fatal(err)
	}
}

func TestAlmedeijDragCoefficientCeylanDragCoefficientProperties(t *testing.T) {
	if math.Abs(must(t, AlmedeijDragCoefficient[float64], 1e-6)*1e-6/24-1) > 1e-3 {
		t.Fatal("Stokes limit")
	}
	for _, re := range []float32{1, 100} {
		agree(t, AlmedeijDragCoefficient[float32], AlmedeijDragCoefficient[float64], re, 1e-5)
	}
	grid := make([]float64, 41)
	for step := range grid {
		grid[step] = math.Max(math.Pow(10, float64(step)/10-1), 0.1)
	}
	falls(t, AlmedeijDragCoefficient[float64], grid)
	falls(t, CeylanDragCoefficient[float64], grid)
}
