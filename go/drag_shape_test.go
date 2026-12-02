package fluidparticles

import (
	"math"
	"os"
	"path/filepath"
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
	suffix := map[bool]string{true: "_f32"}[is32[T]()]
	data, err := os.ReadFile(filepath.Clean("../tests/data/" + name + suffix + ".tsv"))
	require(t, err == nil, err)
	count := 0
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		shapeExtraRow[T](t, f)
		count++
	}
	require(t, count == map[string]int{"fluid_sphere": 74, "drag_more_shape": 129}[name], name, count)
	t.Logf("%s f32=%v: %d rows", name, is32[T](), count)
}

func shapeExtraRow[T Float](t *testing.T, f []string) {
	a := T(num(f[1]))
	second, _ := opt(f[2])
	b := T(second)
	var got T
	var err error
	errorAt, oracleAt, kAt, xAt := 4, 5, 6, 7
	scaleFactor := 1.0
	switch f[0] {
	case "holzer_sommerfeld_drag_coefficient":
		got, err = HolzerSommerfeldDragCoefficient(a, b, T(num(f[3])))
	case "tran_cong_drag_coefficient":
		got, err = TranCongDragCoefficient(a, b, T(num(f[3])))
	case "hadamard_rybczynski_factor":
		got, err = HadamardRybczynskiFactor(a)
	case "hadamard_rybczynski_drag_coefficient":
		if f[3] == "X" {
			// Route X evaluates the fluid-sphere force independently, beyond the API range too.
			rho, mu, d := T(1000), fromF64[T](1e-3), fromF64[T](0.01)
			u := a * mu / (rho * d)
			force := T(2) * fromF64[T](math.Pi) * mu * u * (d / 2) * T(2+T(3*b)) / (1 + b)
			got = 8 * force / (rho * u * u * fromF64[T](math.Pi) * d * d)
		} else {
			got, err = HadamardRybczynskiDragCoefficient(a, b)
		}
	case "hadamard_rybczynski_terminal_velocity":
		rf := T(num(f[3]))
		got, err = HadamardRybczynskiTerminalVelocity(a, b, rf, T(num(f[4])), T(num(f[5])), T(num(f[6])))
		errorAt, oracleAt, kAt, xAt = -1, 7, 8, -1
		scaleFactor += (math.Abs(float64(b)) + math.Abs(float64(rf))) / math.Abs(float64(b)-float64(rf))
	default:
		t.Fatalf("unknown fixture function: %s", f[0])
	}
	if errorAt >= 0 && f[errorAt] != "-" {
		require(t, isError(f[errorAt], err), f, err)
		return
	}
	o := num(f[oracleAt])
	require(t, err == nil && math.Abs(float64(got)-o) <= num(f[kAt])*eps[T]()*math.Abs(o)*scaleFactor, f, got, err)
	if xAt >= 0 && f[xAt] != "-" {
		require(t, math.Abs(num(f[xAt])-o) <= 1e-5*math.Abs(o), f)
	}
}

// Given generated rows, when both precisions replay, then values and named errors meet their bounds.
func TestGanserDragCoefficientHadamardRybczynskiFactorHolzerSommerfeldDragCoefficientReplay(t *testing.T) {
	shapeReplay[float64](t)
	shapeReplay[float32](t)
}
