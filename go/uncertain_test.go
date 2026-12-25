package fluidparticles

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestCorrelatedPropagation(t *testing.T) {
	g := []float64{2, -3}
	sd := []float64{0.5, 0.25}
	v := []float64{1, 1}
	names := []string{"a", "b"}
	rho := 0.6
	cases := []struct {
		c    [][]float64
		corr float64
	}{{nil, 0}, {[][]float64{{1, 0}, {0, 1}}, 0}, {[][]float64{{1, rho}, {rho, 1}}, rho}}
	for _, tc := range cases {
		p, err := Propagate(1.0, v, sd, tc.c, g, names)
		if err != nil {
			t.Fatal(err)
		}
		want := math.Sqrt(g[0]*g[0]*sd[0]*sd[0] + g[1]*g[1]*sd[1]*sd[1] + 2*tc.corr*g[0]*g[1]*sd[0]*sd[1])
		if math.Abs(p.Output.StdDev-want) > 1e-14*want {
			t.Fatalf("got %v want %v", p.Output.StdDev, want)
		}
	}
	p, perr := Propagate(1.0, v, []float64{0, 0.25}, nil, g, names)
	if perr != nil {
		t.Fatal(perr)
	}
	if math.Abs(p.Output.StdDev-0.75) > 1e-15 || p.Gradient[0] != 2 {
		t.Fatalf("exact input: %v %v", p.Output.StdDev, p.Gradient)
	}
	if _, err := Propagate(1.0, v, sd, [][]float64{{1, 2}, {2, 1}}, g, names); err == nil {
		t.Fatal("non-PSD matrix accepted")
	}
}

func TestExactInputs(t *testing.T) {
	nominal := math.Float64frombits(0x400921fb54442d18)
	p, err := Propagate(nominal, []float64{1, 2}, []float64{0, 0}, nil, []float64{5, 7}, []string{"a", "b"})
	if err != nil || p.Output.StdDev != 0 || math.Float64bits(p.Output.Value) != 0x400921fb54442d18 {
		t.Fatalf("%v %v", p, err)
	}
	if Exact(2.0).StdDev != 0 {
		t.Fatal("Exact has std_dev")
	}
}

func TestInvalidStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, s)
		var b *BadStdDevError
		if !errors.As(err, &b) || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("%v: %v", s, err)
		}
		_, err = Propagate(1.0, []float64{1}, []float64{s}, nil, []float64{1}, []string{"re"})
		if !errors.As(err, &b) || b.Input != "re" || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("%v: %v", s, err)
		}
	}
}

func TestRangeBoundaries(t *testing.T) {
	w, err := CheckRange("re", Measured[float64]{9, 0.6}, 0, 10)
	if err != nil || w == nil || w.Input != "re" || w.Kind != WarningNearLimit {
		t.Fatalf("%v %v", w, err)
	}
	u := Uncertain[float64]{Value: 1, Warning: w}
	if !strings.Contains(u.String(), "near_limit: re") {
		t.Fatal(u.String())
	}
	_, err = CheckRange("re", Measured[float64]{11, 0.1}, 0, 10)
	var o *OutOfRangeError
	if !errors.As(err, &o) || !errors.Is(err, ErrOutOfRange) {
		t.Fatal(err)
	}
	if w, err = CheckRange("re", Measured[float64]{5, 0.1}, 0, 10); w != nil || err != nil {
		t.Fatal(w, err)
	}
}

// branches: f = x for j=0 and x+c for j=1 with a seam at 1.
func seamBranch(c float64) func(int, []Dual) Dual {
	return func(j int, v []Dual) Dual {
		x := v[0]
		if j == 1 {
			return Dual{x.V + c, x.D}
		}
		return x
	}
}

func TestCorrelatedCorners(t *testing.T) {
	names := []string{"x"}
	// Step 0.001, u = 1 (sd 1, gradient 1): corner.
	p, err := SeamPropagate(1.0, []float64{1}, []float64{1}, nil, names, 0, []float64{1}, "jump", seamBranch(0.001))
	if err != nil || p.Output.Warning == nil || p.Output.Warning.Kind != WarningNearLimit {
		t.Fatalf("%v %v", p, err)
	}
	if math.Abs(p.Output.StdDev-1.001) > 1e-12 || math.Abs(p.Gradient[0]-1.001) > 1e-12 {
		t.Fatalf("%v", p)
	}
	// Zero u: gradient zero on both sides, step zero: safe.
	flat := func(_ int, _ []Dual) Dual { return Dual{0, make([]float64, 1)} }
	p, err = SeamPropagate(0.0, []float64{1}, []float64{1}, nil, names, 0, []float64{1}, "jump", flat)
	if err != nil || p.Output.StdDev != 0 || math.IsNaN(p.Gradient[0]) {
		t.Fatalf("%v %v", p, err)
	}
	// Two nearby seams.
	two := func(j int, v []Dual) Dual { return Dual{v[0].V + float64(j)*0.001, v[0].D} }
	p, err = SeamPropagate(1.0, []float64{1}, []float64{1}, nil, names, 0, []float64{0.9, 1.1}, "jump", two)
	if err != nil || math.Abs(p.Output.StdDev-1.001) > 1e-12 {
		t.Fatalf("%v %v", p, err)
	}
}

func TestJumpAvailability(t *testing.T) {
	_, err := SeamPropagate(1.0, []float64{1}, []float64{1}, nil, []string{"x"}, 0, []float64{1}, "jump at x", seamBranch(0.5))
	var u *UnavailableError
	if !errors.As(err, &u) || u.Reason != "jump at x" {
		t.Fatal(err)
	}
	bad := Unavailable[float64]("jump at x")
	good := Available(Uncertain[float64]{Value: 1, StdDev: 0.1})
	if !math.IsNaN(bad.Value.Value) || !errors.As(bad.Err, &u) {
		t.Fatal(bad)
	}
	fs, err := AssembleFields(bad, good)
	if err != nil || fs[1].Err != nil {
		t.Fatal(err)
	}
	if _, err = AssembleFields(bad, bad); !errors.As(err, &u) {
		t.Fatal(err)
	}
}
