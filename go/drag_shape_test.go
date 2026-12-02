package fluidparticles

import (
	"bufio"
	"math"
	"os"
	"strings"
	"testing"
)

func shapeReplay[T Float](t *testing.T) {
	for i, f := range []func(T, T) (T, error){HaiderLevenspielShapeDragCoefficient[T], GanserDragCoefficient[T]} {
		name := []string{"haider_levenspiel_shape_drag_coefficient", "ganser_drag_coefficient"}[i]
		r := replay1[T](t, name, f)
		want := [][2]int{{79, 9}, {72, 18}}[i]
		require(t, r.rows == want[0] && r.errorRows == want[1], r)
		t.Logf("%s f32=%v: %+v", name, is32[T](), r)
	}
	for _, name := range []string{"drag_more_shape", "fluid_sphere"} {
		shapeExtraReplay[T](t, name)
	}
}

func shapeExtraReplay[T Float](t *testing.T, name string) {
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	path := "../tests/data/" + name + suffix + ".tsv"
	file, err := os.Open(path)
	require(t, err == nil, err)
	defer file.Close()
	scanner := bufio.NewScanner(file)
	count := 0
	for scanner.Scan() {
		line := scanner.Text()
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if name == "fluid_sphere" {
			fluidSphereRow[T](t, fields)
		} else {
			moreShapeRow[T](t, fields)
		}
		count++
	}
	require(t, scanner.Err() == nil, scanner.Err())
	want := 129
	if name == "fluid_sphere" {
		want = 74
	}
	require(t, count == want, path, count)
	t.Logf("%s: %d rows", path, count)
}

func moreShapeRow[T Float](t *testing.T, f []string) {
	a, b, c := T(num(f[1])), T(num(f[2])), T(num(f[3]))
	drag := HolzerSommerfeldDragCoefficient[T]
	if f[0] == "tran_cong_drag_coefficient" {
		drag = TranCongDragCoefficient[T]
	}
	y, err := drag(a, b, c)
	if f[4] != "-" {
		require(t, isError(f[4], err), f, err)
		return
	}
	o := num(f[5])
	require(t, err == nil && math.Abs(float64(y)-o) <= num(f[6])*eps[T]()*math.Abs(o), f, y, err)
	require(t, math.Abs(num(f[7])-o) <= 1e-5*math.Abs(o), f)
}

func fluidSphereRow[T Float](t *testing.T, f []string) {
	if f[0] == "hadamard_rybczynski_terminal_velocity" {
		d, rp, rf, mu, mup, g := T(num(f[1])), T(num(f[2])), T(num(f[3])), T(num(f[4])), T(num(f[5])), T(num(f[6]))
		got, err := HadamardRybczynskiTerminalVelocity(d, rp, rf, mu, mup, g)
		o := num(f[7])
		scale := math.Abs(o) * (1 + (math.Abs(float64(rp))+math.Abs(float64(rf)))/math.Abs(float64(rp)-float64(rf)))
		require(t, err == nil && math.Abs(float64(got)-o) <= num(f[8])*eps[T]()*scale, f, got, err)
		return
	}
	re := T(num(f[1]))
	var got T
	var err error
	if f[0] == "hadamard_rybczynski_factor" {
		got, err = HadamardRybczynskiFactor(re)
	} else {
		k := T(num(f[2]))
		got, err = HadamardRybczynskiDragCoefficient(re, k)
		if f[3] == "X" {
			rho, mu, d := T(1000), fromF64[T](1e-3), fromF64[T](0.01)
			u := re * mu / (rho * d)
			force := T(2) * fromF64[T](math.Pi) * mu * u * (d / 2) * T(2+T(3*k)) / (1 + k)
			external := 8 * force / (rho * u * u * fromF64[T](math.Pi) * d * d)
			require(t, closeTo(external, T(num(f[5])), num(f[6])), f, external)
		}
	}
	if f[4] != "-" {
		require(t, isError(f[4], err), f, err)
		return
	}
	o := num(f[5])
	require(t, err == nil && math.Abs(float64(got)-o) <= num(f[6])*eps[T]()*math.Abs(o), f, got, err)
	if f[0] != "hadamard_rybczynski_factor" {
		require(t, math.Abs(num(f[7])-o) <= 1e-5*math.Abs(o), f)
	}
}

// Given generated rows, when replayed in both precisions, then all values and errors meet their bounds.
func TestGanserDragCoefficientHadamardRybczynskiFactorHolzerSommerfeldDragCoefficientReplay(t *testing.T) {
	shapeReplay[float64](t)
	shapeReplay[float32](t)
}

func shapeInputRules[T Float](t *testing.T) {
	for i, f := range []func(T, T) (T, error){HaiderLevenspielShapeDragCoefficient[T], GanserDragCoefficient[T]} {
		top, low := T([]float64{2.6e5, 1e5}[i]), T([]float64{0.026, 0.1}[i])
		for _, p := range []float64{1.5, 0, -0.1, math.NaN(), math.Inf(1)} {
			_, err := f(1, T(p))
			require(t, isError("InvalidInput:sphericity", err), p, err)
		}
		_, err := f(1, low/2)
		require(t, isError("OutOfRange:sphericity", err), err)
		_, err = f(1, low)
		require(t, err == nil, err)
		_, err = f(top, 1)
		require(t, err == nil, err)
		_, err = f(top*(1+epsilon[T]()), 1)
		require(t, isError("OutOfRange:re", err), err)
		_, err = f(-1, 7)
		require(t, isError("InvalidInput:re", err), err)
		_, err = f(top*2, T(math.NaN()))
		require(t, isError("OutOfRange:re", err), err)
	}
}

func TestGanserDragCoefficientHaiderLevenspielShapeDragCoefficientProperties(t *testing.T) {
	for _, re := range []float64{0.01, 1, 100, 1e4} {
		want := (24/re)*(1+0.1118*math.Pow(re, 0.6567)) + 0.4305*re/(re+3305)
		got, err := GanserDragCoefficient(re, 1)
		require(t, err == nil && closeTo(got, want, 8), re, err)
	}
	lastH, lastG := 0.0, 0.0
	for _, p := range []float64{1, 0.8, 0.6, 0.4, 0.2} {
		h, e1 := HaiderLevenspielShapeDragCoefficient(0.1, p)
		g, e2 := GanserDragCoefficient(0.1, p)
		require(t, e1 == nil && e2 == nil && h > lastH && g > lastG, p)
		lastH, lastG = h, g
	}
	shapeInputRules[float64](t)
	shapeInputRules[float32](t)
	for _, re := range []float32{1e-3, 0.7, 50, 2e4} {
		for i, f := range []func(float32, float32) (float32, error){HaiderLevenspielShapeDragCoefficient[float32], GanserDragCoefficient[float32]} {
			wide := []func(float64, float64) (float64, error){HaiderLevenspielShapeDragCoefficient[float64], GanserDragCoefficient[float64]}[i]
			a, e1 := f(re, 0.7)
			b, e2 := wide(float64(re), float64(float32(0.7)))
			require(t, e1 == nil && e2 == nil && math.Abs(float64(a)-b) <= 32*eps[float32]()*b, re)
		}
	}
}

func TestHolzerSommerfeldDragCoefficientTranCongDragCoefficientProperties(t *testing.T) {
	for i, f := range []func(float64, float64, float64) (float64, error){HolzerSommerfeldDragCoefficient[float64], TranCongDragCoefficient[float64]} {
		top := []float64{3e5, 1500}[i]
		_, err := f(top, 1, 0.7)
		require(t, err == nil, err)
		_, err = f(math.Nextafter(top, math.Inf(1)), 1, 0.7)
		require(t, isError("OutOfRange:re", err), err)
	}
	for _, re := range []float64{1e-3, 1, 100} {
		got, err := HolzerSommerfeldDragCoefficient(re, 1, 1)
		want := 24/re + 3/math.Sqrt(re) + 0.42
		require(t, err == nil && math.Abs(got-want) <= 1e-12*want, re, err)
	}
	for _, r := range []float64{1, 1.5, 2.2} {
		got, err := TranCongDragCoefficient(1e-6, r, 0.8)
		require(t, err == nil && math.Abs(got*1e-6/24-r) <= 1e-3*r, r, err)
	}
	prior := [2]float64{math.Inf(1), math.Inf(1)}
	for step := 0; step <= 30; step++ {
		re := math.Pow(10, float64(step)/10-3)
		h, e1 := HolzerSommerfeldDragCoefficient(re, 0.7, 0.5)
		c, e2 := TranCongDragCoefficient(re, 1.2, 0.7)
		require(t, e1 == nil && e2 == nil && h < prior[0] && c < prior[1], re)
		prior = [2]float64{h, c}
	}
}

func TestHadamardRybczynskiFactorHadamardRybczynskiDragCoefficientHadamardRybczynskiTerminalVelocityProperties(t *testing.T) {
	prior, err := HadamardRybczynskiFactor(0.0)
	require(t, err == nil && prior == 2.0/3, err)
	for _, k := range []float64{0.001, 0.1, 0.5, 1, 10, 1e6} {
		got, e := HadamardRybczynskiFactor(k)
		require(t, e == nil && got > prior && got < 1, k, e)
		prior = got
	}
	got, err := HadamardRybczynskiDragCoefficient(0.5, 0.0)
	require(t, err == nil && got == 32, got, err)
	_, err = HadamardRybczynskiFactor(math.Inf(1))
	require(t, isError("InvalidInput:viscosity_ratio", err), err)
	for _, tc := range []struct {
		d, rp float64
		want  string
	}{{1e-4, 1000, ""}, {1, 3000, "OutOfRange:diameter"}, {1e-4, 0, "InvalidInput:rho_particle"}} {
		y, e := HadamardRybczynskiTerminalVelocity(tc.d, tc.rp, 1000, 1e-3, 0, 9.81)
		if tc.want == "" {
			require(t, e == nil && y == 0, tc, e)
		} else {
			require(t, isError(tc.want, e), tc, e)
		}
	}
}
