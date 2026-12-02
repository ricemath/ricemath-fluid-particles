package fluidparticles

import (
	"math"
	"testing"
)

func basicReplay[T Float](t *testing.T) {
	for i, f := range []func(T) (T, error){StokesDragCoefficient[T], OseenDragCoefficient[T], SchillerNaumannDragCoefficient[T]} {
		r := replay1(t, []string{"stokes", "oseen", "schiller_naumann"}[i]+"_drag_coefficient", f)
		wantErrors := 6
		if is32[T]() {
			wantErrors++
		}
		if r.rows != []int{16, 18, 25}[i] || r.errorRows != wantErrors {
			t.Fatalf("counts: %+v", r)
		}
	}
}
func TestBasicReplay(t *testing.T) { basicReplay[float64](t); basicReplay[float32](t) }
func must[T Float](t *testing.T, f func(T) (T, error), re T) T {
	t.Helper()
	y, err := f(re)
	if err != nil {
		t.Fatal(err)
	}
	return y
}

func TestStokesDragCoefficientOrderAndLimits(t *testing.T) {
	for _, re := range []float64{1e-12, 1e-9, 1e-6, 1e-4, 0.01, 0.3, 1} {
		s, o, n := must(t, StokesDragCoefficient[float64], re), must(t, OseenDragCoefficient[float64], re), must(t, SchillerNaumannDragCoefficient[float64], re)
		if s > o || s > n || math.Abs(o-s-4.5) > 4*eps[float64]()*o {
			t.Fatalf("order at %g", re)
		}
		if re <= 1e-6 && (math.Abs(o/s-1) > re || math.Abs(n/s-1) > 0.2*math.Pow(re, 0.687)) {
			t.Fatalf("limit at %g", re)
		}
	}
	n, s := must(t, SchillerNaumannDragCoefficient[float64], 1e-12), must(t, StokesDragCoefficient[float64], 1e-12)
	if !closeTo(n, s, 1e-8/eps[float64]()) {
		t.Fatal("Stokes limit")
	}
	cd := must(t, SchillerNaumannDragCoefficient[float64], 1000)
	if cd < 0.43 || cd >= 0.44 {
		t.Fatal(cd)
	}
	falls(t, SchillerNaumannDragCoefficient[float64], []float64{1e-3, 0.1, 1, 10, 100, 1000})
	for _, re := range []float32{1e-6, 0.01, 0.9, 3, 77, 999} {
		agree(t, SchillerNaumannDragCoefficient[float32], SchillerNaumannDragCoefficient[float64], re, 16*eps[float32]())
	}
}

func TestReplayFloatHelpers(t *testing.T) {
	for _, v := range []float64{math.NaN(), math.Inf(1), -1, 0, 1} {
		if (checkOpenUnit("v", v) == nil) != (v > 0 && v < 1) {
			t.Fatal(v)
		}
	}
	if abs(-2.5) != 2.5 || sqrt(float32(9)) != 3 || ln(1.0) != 0 || log10(100.0) != 2 || exp_m1(0.0) != 0 {
		t.Fatal("math wrappers")
	}
	if fmin(math.NaN(), 1.0) != 1 || !isNaN(fmax(1.0, math.NaN())) {
		t.Fatal("NaN selection")
	}
}
