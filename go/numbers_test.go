package fluidparticles

import (
	"errors"
	"math"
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
	source, err := fixture.Read("../tests/data/settling_numbers" + choose(is32[T](), "_f32", "") + ".tsv")
	require(t, err == nil, err)
	table := &fixture.Table{Columns: strings.Fields("function variant a1 a2 a3 a4 a5 error o scale k x mono")}
	for _, r := range append([][]string{source.Columns}, source.Rows...) {
		require(t, len(r) == 10, r)
		want := r[6]
		if want != "-" && want != "NoValue" {
			want = "InvalidInput:" + want
		}
		table.Rows = append(table.Rows, []string{r[0], "-", r[1], r[2], r[3], r[4], r[5], want, r[7], r[7], r[8], r[9], "-"})
		if want == "-" {
			require(t, math.Abs(num(r[9])-num(r[7])) <= 1e-6*math.Abs(num(r[7])), r)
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

// Given physical inputs, when numbers are evaluated, then scaling and force balance hold.
func numberProperties[T Float](t *testing.T) {
	t.Helper()
	c, checked := fromF64[T], numberResult[T](t)
	re := checked(ParticleReynoldsNumber(c(0.3), c(0.002), c(998.2), c(0.001002)))
	require(t, checked(ParticleReynoldsNumber(c(0.6), c(0.002), c(998.2), c(0.001002))) == 2*re, "Re velocity scaling")
	require(t, checked(ParticleReynoldsNumber(c(-0.3), c(0.002), c(998.2), c(0.001002))) == re, "Re sign")
	require(t, closeTo(checked(PackedBedReynoldsNumber(c(0.3), c(0.002), c(998.2), c(0.001002), c(0.4))), re/(1-c(0.4)), 4), "bed Re")
	require(t, math.Float64bits(float64(checked(ArchimedesNumber(c(0.001), c(1000), c(1000), c(0.001), c(9.81))))) == 0, "equal densities")
	up := checked(ArchimedesNumber(c(0.001), c(1.2), c(1000), c(0.001), c(9.81)))
	require(t, closeTo(up, checked(ArchimedesNumber(c(0.001), c(1998.8), c(1000), c(0.001), c(9.81))), 8), "density sign")
	for _, d := range []T{1e-7, 1e-5, 1e-3, 0.1} {
		ar := checked(ArchimedesNumber(d, c(2650), c(1000), c(0.001), c(9.81)))
		require(t, closeTo(checked(ArchimedesNumber(2*d, c(2650), c(1000), c(0.001), c(9.81))), 8*ar, 4), "Ar diameter scaling", d)
		ds := checked(DimensionlessDiameter(d, c(2650), c(1000), c(0.001), c(9.81)))
		require(t, closeTo(ds*ds*ds, ar, 8), ds, ar)
		v := c(9.81) * d * d * c(1650) / (18 * c(0.001))
		require(t, closeTo(ar, 18*checked(ParticleReynoldsNumber(v, d, c(1000), c(0.001))), 8), "Stokes balance", d)
	}
	for _, c2 := range []float64{0.4, 1, 1.2} {
		for _, pair := range [][2]float64{{1e-3, 1e-6 / 18}, {1e4, math.Sqrt(1e4 / (0.75 * c2))}} {
			w := checked(FergusonChurchDimensionlessVelocity(c(pair[0]), T(18), c(c2)))
			require(t, math.Abs(float64(w)/pair[1]-1) < 0.01, w, pair)
		}
	}
}

// Given multiple invalid arguments, when checked, then the first input is reported by errors.As.
func numberErrors[T Float](t *testing.T) {
	t.Helper()
	for i, f := range numberFunctions[T]() {
		names := strings.Fields([]string{"velocity diameter rho_fluid mu", "velocity diameter rho_fluid mu voidage", "diameter rho_particle rho_fluid mu g", "diameter rho_particle rho_fluid mu g", "velocity rho_particle rho_fluid mu g", "velocity diameter rho_particle mu length", "d_star c1 c2"}[i])
		checkNumberErrors(t, f, names)
	}

	_, err := DimensionlessVelocity(T(0), T(1), T(1), T(1), T(1))
	require(t, isError("NoValue", err), err)
}

func TestParticleReynoldsNumberArchimedesNumberDimensionlessDiameterDimensionlessVelocityFergusonChurchDimensionlessVelocity(t *testing.T) {
	for _, run := range []func(*testing.T){numbersReplay[float64], numbersReplay[float32], numberProperties[float64], numberProperties[float32], numberErrors[float64], numberErrors[float32]} {
		run(t)
	}
	for _, d := range []float32{1e-5, 1e-3, 0.02} {
		a, err := ArchimedesNumber(d, float32(2500), float32(1.2), float32(1.8e-5), float32(9.81))
		require(t, err == nil, err)
		b, err := ArchimedesNumber(float64(d), 2500, float64(float32(1.2)), float64(float32(1.8e-5)), float64(float32(9.81)))
		require(t, err == nil && math.Abs(float64(a)-b) <= 16*eps[float32]()*b, a, b, err)
	}
	_, err := ArchimedesNumber(float32(1e30), float32(3000), float32(1000), float32(0.001), float32(9.81))
	require(t, isError("NoValue", err), err)
}

func checkNumberErrors[T Float](t *testing.T, f numberFunction[T], names []string) {
	t.Helper()
	for j, name := range names {
		a := [5]T{1, 0.4, 1, 1, 1}
		for k := j; k < len(names); k++ {
			a[k] = T(math.NaN())
		}
		_, err := f.call(a[0], a[1], a[2], a[3], a[4])
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == name, f.name, name, err)
	}
}

func numberResult[T Float](t *testing.T) func(T, error) T {
	return func(y T, err error) T {
		t.Helper()
		require(t, err == nil, err)
		return y
	}
}
