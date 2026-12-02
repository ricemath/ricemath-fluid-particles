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
func TestTerminalReynoldsNumberTerminalVelocityStokesTerminalVelocityReplayAndInputErrors(t *testing.T) {
	terminalReplay[float64](t)
	terminalReplay[float32](t)
	terminalInputRules[float64](t)
	terminalInputRules[float32](t)
}

func terminalInputRules[T Float](t *testing.T) {
	calls := 0
	sentinel := &NoConvergenceError{"x"}
	drag := func(_ T) (T, error) { calls++; return 0, sentinel }
	for i, name := range []string{"ar", "re_max"} {
		for _, bad := range []float64{-1, math.NaN(), math.Inf(1)} {
			a := []T{0, 1}
			a[i] = T(bad)
			_, err := TerminalReynoldsNumber(a[0], a[1], drag)
			require(t, isError("InvalidInput:"+name, err), name, bad, err)
		}
	}
	require(t, calls == 0, calls)
	zero, err := TerminalReynoldsNumber(T(0), T(1), drag)
	require(t, err == nil && zero == 0 && calls == 0, err, calls)
	_, err = TerminalReynoldsNumber(T(1), T(1), drag)
	require(t, errors.Is(err, sentinel) && calls == 1, err, calls)
	big := choose(is32[T](), math.MaxFloat32, math.MaxFloat64)
	_, err = TerminalReynoldsNumber(T(big), T(1), drag)
	require(t, isError("NoValue", err) && calls == 1, err)
}
