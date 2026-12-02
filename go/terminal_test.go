package fluidparticles

import (
	"errors"
	"math"
	"testing"
)

func terminalReplay[T Float](t *testing.T) {
	for i, name := range []string{"terminal_reynolds_number", "terminal_velocity", "stokes_terminal_velocity"} {
		r := replay(t, replayData[T](t, name), name, func(v string, a []T) (T, error) {
			if i == 2 {
				return StokesTerminalVelocity(a[0], a[1], a[2], a[3], a[4])
			}
			drag, top := seedDrag[T](v)
			if i == 0 {
				return TerminalReynoldsNumber(a[0], top, drag)
			}
			return TerminalVelocity(a[0], a[1], a[2], a[3], a[4], top, drag)
		})
		want := [][2]int{{51, 16}, {71, 34}, {37, 27}}[i]
		require(t, r.rows == want[0] && r.errorRows == want[1], name, r)
		t.Logf("%s f32=%v: %+v", name, is32[T](), r)
	}
}

// Given generated rows, when both precisions replay, then O, X, P and named errors pass.
func TestTerminalReynoldsNumberTerminalVelocityStokesTerminalVelocityReplay(t *testing.T) {
	terminalReplay[float64](t)
	terminalReplay[float32](t)
}

func TestTerminalReynoldsNumberForceBalance(t *testing.T) {
	for _, ar := range []float64{1e-6, 1e-3, 1, 17} {
		re, err := TerminalReynoldsNumber(ar, 1, StokesDragCoefficient[float64])
		require(t, err == nil && closeTo(re, ar/18, 64), ar, re, err)
	}
	_, err := TerminalReynoldsNumber(100, 1, StokesDragCoefficient[float64])
	require(t, isError("OutOfRange:ar", err), err)
	for _, ar := range []float64{1, 100, 1e4} {
		re, err := TerminalReynoldsNumber(ar, 1000, SchillerNaumannDragCoefficient[float64])
		cd := must(t, SchillerNaumannDragCoefficient[float64], re)
		require(t, err == nil && math.Abs(cd*re*re-4*ar/3) <= 1e-12*(4*ar/3), ar, err)
	}
}

func TestTerminalVelocityProperties(t *testing.T) {
	last := 0.0
	for _, d := range []float64{1e-5, 1e-4, 3e-4, 1e-3} {
		speed, err := TerminalVelocity(d, 2650, 1000, 1e-3, 9.81, 1000, SchillerNaumannDragCoefficient[float64])
		require(t, err == nil && speed > last, d, speed, err)
		last = speed
	}
	up, err := TerminalVelocity(1e-4, 500, 1000, 1e-3, 9.81, 1000, SchillerNaumannDragCoefficient[float64])
	require(t, err == nil, err)
	down, err := TerminalVelocity(1e-4, 1500, 1000, 1e-3, 9.81, 1000, SchillerNaumannDragCoefficient[float64])
	require(t, err == nil && math.Float64bits(up) == math.Float64bits(down), up, down, err)
	for _, d := range []float64{1e-6, 1e-5, 2e-5} {
		closed, e1 := StokesTerminalVelocity(d, 2650, 1000, 1e-3, 9.81)
		solved, e2 := TerminalVelocity(d, 2650, 1000, 1e-3, 9.81, 1, StokesDragCoefficient[float64])
		require(t, e1 == nil && e2 == nil && closeTo(closed, solved, 64), d, e1, e2)
	}
}

func terminalInputRules[T Float](t *testing.T) {
	calls := 0
	sentinel := &NoConvergenceError{"x"}
	drag := func(_ T) (T, error) { calls++; return 0, sentinel }
	for _, tc := range []struct {
		ar, top float64
		want    string
	}{
		{-1, 0, "InvalidInput:ar"},
		{math.NaN(), 0, "InvalidInput:ar"},
		{math.Inf(1), 1, "InvalidInput:ar"},
		{0, 0, "InvalidInput:re_max"},
		{0, -1, "InvalidInput:re_max"},
		{0, math.NaN(), "InvalidInput:re_max"},
		{0, math.Inf(1), "InvalidInput:re_max"},
	} {
		_, err := TerminalReynoldsNumber(T(tc.ar), T(tc.top), drag)
		require(t, isError(tc.want, err), tc, err)
	}
	require(t, calls == 0, calls)
	zero, err := TerminalReynoldsNumber(T(0), T(1), drag)
	require(t, err == nil && zero == 0 && calls == 0, err, calls)
	_, err = TerminalReynoldsNumber(T(1), T(1), drag)
	require(t, errors.Is(err, sentinel) && calls == 1, err, calls)
	big := choose(is32[T](), math.MaxFloat32, math.MaxFloat64)
	_, err = TerminalReynoldsNumber(T(big), T(1), drag)
	require(t, isError("NoValue", err) && calls == 1, err)
	tiny := choose(is32[T](), float64(math.SmallestNonzeroFloat32), math.SmallestNonzeroFloat64)
	_, err = TerminalReynoldsNumber(T(tiny), T(1), func(re T) (T, error) { return 24 / re, nil })
	require(t, isError("NoValue", err), err)
}

// Given rejected inputs, when solved, then errors.As identifies Rust error kinds and input names.
func TestTerminalReynoldsNumberInputErrorsAndDragPropagation(t *testing.T) {
	terminalInputRules[float64](t)
	terminalInputRules[float32](t)
}

func TestTerminalReynoldsNumberBracketAndCallbackFailures(t *testing.T) {
	re, err := TerminalReynoldsNumber(9.0, 1, func(re float64) (float64, error) { return 48 / re, nil })
	require(t, err == nil && closeTo(re, 0.25, 64), re, err)
	// A custom law exercises the fallback to re_max before bisection.
	re, err = TerminalReynoldsNumber(9.0, 1, func(re float64) (float64, error) { return 12 / re, nil })
	require(t, err == nil && closeTo(re, 1.0, 64), re, err)
	for _, failAt := range []int{1, 2, 3, 10} {
		calls := 0
		sentinel := &NoConvergenceError{"callback"}
		_, err = TerminalReynoldsNumber(9.0, 1, func(re float64) (float64, error) {
			calls++
			if calls == failAt {
				return 0, sentinel
			}
			return 24 / re, nil
		})
		require(t, errors.Is(err, sentinel) && calls == failAt, failAt, calls, err)
	}
}
