package fluidparticles

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-particles-rust/go/internal/fixture"
)

type numberFunction[T Float] struct {
	name string
	call func(T, T, T, T, T) (T, error)
}

func numberFunctions[T Float]() []numberFunction[T] {
	return []numberFunction[T]{
		{"particle_reynolds_number", func(a, b, c, d, _ T) (T, error) { return ParticleReynoldsNumber(a, b, c, d) }},
		{"packed_bed_reynolds_number", PackedBedReynoldsNumber[T]},
		{"archimedes_number", ArchimedesNumber[T]},
		{"dimensionless_diameter", DimensionlessDiameter[T]},
		{"dimensionless_velocity", DimensionlessVelocity[T]},
		{"stokes_number", StokesNumber[T]},
		{"ferguson_church_dimensionless_velocity", func(a, b, c, _, _ T) (T, error) { return FergusonChurchDimensionlessVelocity(a, b, c) }},
	}
}

// Given generated rows, when both float types run, then O/X/P and named errors agree.
func numbersReplay[T Float](t *testing.T) {
	t.Helper()
	for i, f := range numberFunctions[T]()[:3] {
		r := replay(t, replayData[T](t, f.name), f.name, func(_ string, a []T) (T, error) { a = append(a, 0); return f.call(a[0], a[1], a[2], a[3], a[4]) })
		t.Logf("%s float32=%t: rows=%d errors=%d X=%d P=%d worst=%g eps", f.name, is32[T](), r.rows, r.errorRows, r.xRows, r.monoSteps, r.worst)
		wantErrors := []int{15, 19, 20}[i]
		if is32[T]() && i < 2 {
			wantErrors++
		}
		require(t, r.rows == []int{52, 56, 39}[i] && r.errorRows == wantErrors, f.name, r)
	}
	path := "../tests/data/settling_numbers"
	if is32[T]() {
		path += "_f32"
	}
	data, err := os.ReadFile(path + ".tsv")
	require(t, err == nil, err)
	table := &fixture.Table{Columns: strings.Fields("function variant a1 a2 a3 a4 a5 error o scale k x mono")}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		r := strings.Split(line, "\t")
		require(t, len(r) == 10, line)
		want := r[6]
		if want != "-" && want != "NoValue" {
			want = "InvalidInput:" + want
		}
		table.Rows = append(table.Rows, []string{r[0], "-", r[1], r[2], r[3], r[4], r[5], want, r[7], r[7], r[8], r[9], "-"})
		if want == "-" {
			require(t, math.Abs(num(r[9])-num(r[7])) <= 1e-6*math.Abs(num(r[7])), line)
		}
	}
	require(t, len(table.Rows) == 143, len(table.Rows))
	total := 0
	for _, f := range numberFunctions[T]()[3:] {
		r := replay(t, table, f.name, func(_ string, a []T) (T, error) { return f.call(a[0], a[1], a[2], a[3], a[4]) })
		t.Logf("%s float32=%t: rows=%d errors=%d X=%d P=%d worst=%g eps", f.name, is32[T](), r.rows, r.errorRows, r.xRows, r.monoSteps, r.worst)
		total += r.rows
	}
	require(t, total == 143, total)
}

func TestArchimedesNumberDimensionlessDiameterDimensionlessVelocityFergusonChurchDimensionlessVelocityReplay(t *testing.T) {
	numbersReplay[float64](t)
	numbersReplay[float32](t)
}

// Given physical inputs, when numbers are evaluated, then scaling and force balance hold.
func numberProperties[T Float](t *testing.T) {
	t.Helper()
	c := fromF64[T]
	re, err := ParticleReynoldsNumber(c(0.3), c(0.002), c(998.2), c(0.001002))
	require(t, err == nil, err)
	twice, err := ParticleReynoldsNumber(c(0.6), c(0.002), c(998.2), c(0.001002))
	require(t, err == nil && twice == 2*re, twice, re, err)
	negative, err := ParticleReynoldsNumber(c(-0.3), c(0.002), c(998.2), c(0.001002))
	require(t, err == nil && negative == re, negative, re, err)
	bed, err := PackedBedReynoldsNumber(c(0.3), c(0.002), c(998.2), c(0.001002), c(0.4))
	require(t, err == nil && closeTo(bed, re/(1-c(0.4)), 4), bed, re, err)
	zero, err := ArchimedesNumber(c(0.001), c(1000), c(1000), c(0.001), c(9.81))
	require(t, err == nil && math.Float64bits(float64(zero)) == 0, zero, err)
	up, err := ArchimedesNumber(c(0.001), c(1.2), c(1000), c(0.001), c(9.81))
	require(t, err == nil, err)
	down, err := ArchimedesNumber(c(0.001), c(1998.8), c(1000), c(0.001), c(9.81))
	require(t, err == nil && closeTo(up, down, 8), up, down, err)
	for _, d := range []T{1e-7, 1e-5, 1e-3, 0.1} {
		ar, err := ArchimedesNumber(d, c(2650), c(1000), c(0.001), c(9.81))
		require(t, err == nil, err)
		ar2, err := ArchimedesNumber(2*d, c(2650), c(1000), c(0.001), c(9.81))
		require(t, err == nil && closeTo(ar2, 8*ar, 4), ar, ar2, err)
		ds, err := DimensionlessDiameter(d, c(2650), c(1000), c(0.001), c(9.81))
		require(t, err == nil && closeTo(ds*ds*ds, ar, 8), ds, ar, err)
		v := c(9.81) * d * d * c(1650) / (18 * c(0.001))
		stokesRe, err := ParticleReynoldsNumber(v, d, c(1000), c(0.001))
		require(t, err == nil && closeTo(ar, 18*stokesRe, 8), ar, stokesRe, err)
	}
	for _, c2 := range []float64{0.4, 1, 1.2} {
		for _, pair := range [][2]float64{{1e-3, 1e-6 / 18}, {1e4, math.Sqrt(1e4 / (0.75 * c2))}} {
			w, err := FergusonChurchDimensionlessVelocity(c(pair[0]), T(18), c(c2))
			require(t, err == nil && math.Abs(float64(w)/pair[1]-1) < 0.01, w, pair, err)
		}
	}
}

func TestArchimedesNumberScalingAndSettlingProperties(t *testing.T) {
	numberProperties[float64](t)
	numberProperties[float32](t)
	for _, d := range []float32{1e-5, 1e-3, 0.02} {
		a, err := ArchimedesNumber(d, float32(2500), float32(1.2), float32(1.8e-5), float32(9.81))
		require(t, err == nil, err)
		b, err := ArchimedesNumber(float64(d), 2500, float64(float32(1.2)), float64(float32(1.8e-5)), float64(float32(9.81)))
		require(t, err == nil && math.Abs(float64(a)-b) <= 16*eps[float32]()*b, a, b, err)
	}
}

// Given multiple invalid arguments, when checked, then the first input is reported by errors.As.
func numberErrors[T Float](t *testing.T) {
	t.Helper()
	nan := T(math.NaN())
	for i, f := range numberFunctions[T]() {
		names := [][]string{{"velocity", "diameter", "rho_fluid", "mu"}, {"velocity", "diameter", "rho_fluid", "mu", "voidage"}, {"diameter", "rho_particle", "rho_fluid", "mu", "g"}, {"diameter", "rho_particle", "rho_fluid", "mu", "g"}, {"velocity", "rho_particle", "rho_fluid", "mu", "g"}, {"velocity", "diameter", "rho_particle", "mu", "length"}, {"d_star", "c1", "c2"}}[i]
		for j, name := range names {
			a := [5]T{1, 1, 1, 1, 1}
			for k := j; k < len(names); k++ {
				a[k] = nan
			}
			_, err := f.call(a[0], a[1], a[2], a[3], a[4])
			var invalid *InvalidInputError
			require(t, errors.As(err, &invalid) && invalid.Name == name, f.name, name, err)
		}
	}
	for _, bad := range []T{nan, T(math.Inf(1)), T(math.Inf(-1))} {
		_, err := ParticleReynoldsNumber(bad, T(-1), T(0), T(0))
		require(t, isError("InvalidInput:velocity", err), err)
	}
	_, err := PackedBedReynoldsNumber(T(1), T(1), T(1), T(1), T(1))
	require(t, isError("InvalidInput:voidage", err), err)
	_, err = ArchimedesNumber(T(1), T(2), T(1), T(1), T(0))
	require(t, isError("InvalidInput:g", err), err)
	_, err = DimensionlessVelocity(T(0), T(1), T(1), T(1), T(1))
	require(t, isError("NoValue", err), err)
}

func TestParticleReynoldsNumberArchimedesNumberChecksInOrder(t *testing.T) {
	numberErrors[float64](t)
	numberErrors[float32](t)
	_, err := ArchimedesNumber(float32(1e30), float32(3000), float32(1000), float32(0.001), float32(9.81))
	require(t, isError("NoValue", err), err)
}
