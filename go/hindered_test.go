package fluidparticles

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-particles-rust/go/internal/fixture"
)

// Given the generated fixtures, when replayed, then O, X, P and error fields agree.
func hinderedReplay[T Float](t *testing.T) {
	t.Helper()
	tests := []struct {
		name         string
		call         func(string, []T) (T, error)
		rows, errors int
	}{
		{"richardson_zaki_exponent", func(_ string, a []T) (T, error) { return RichardsonZakiExponent(a[0], a[1]) }, 57, 6},
		{"garside_al_dibouni_exponent", func(_ string, a []T) (T, error) { return GarsideAlDibouniExponent(a[0]) }, 13, 3},
		{"rowe_exponent", func(_ string, a []T) (T, error) { return RoweExponent(a[0]) }, 13, 3},
		{"hindered_settling_velocity", func(_ string, a []T) (T, error) { return HinderedSettlingVelocity(a[0], a[1], a[2]) }, 49, 9},
		{"expanded_bed_voidage", func(_ string, a []T) (T, error) { return ExpandedBedVoidage(a[0], a[1], a[2]) }, 39, 15},
	}
	for _, tc := range tests {
		r := replay(t, replayData[T](t, tc.name), tc.name, tc.call)
		t.Logf("%s float32=%t: %+v", tc.name, is32[T](), r)
		require(t, r.rows == tc.rows && r.errorRows == tc.errors, tc.name, r)
	}
}

func TestRichardsonZakiExponentReplay(t *testing.T) {
	hinderedReplay[float64](t)
	hinderedReplay[float32](t)
}

func wallFits[T Float]() []struct {
	name string
	call func(T, T) (T, error)
} {
	return []struct {
		name string
		call func(T, T) (T, error)
	}{
		{"francis_wall_factor", func(_, w T) (T, error) { return FrancisWallFactor(w) }},
		{"haberman_sayre_wall_factor", func(_, w T) (T, error) { return HabermanSayreWallFactor(w) }},
		{"munroe_wall_factor", func(_, w T) (T, error) { return MunroeWallFactor(w) }},
		{"di_felice_wall_factor", DiFeliceWallFactor[T]},
	}
}

func wallReplay[T Float](t *testing.T) {
	t.Helper()
	path := "../tests/data/wall_factor"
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
		require(t, len(r) == 7, line)
		table.Rows = append(table.Rows, []string{r[0], "-", r[1], r[2], "-", "-", "-", r[3], r[4], r[4], r[5], r[6], "-"})
		if r[3] == "-" {
			require(t, math.Abs(num(r[6])-num(r[4])) <= 1e-9*math.Abs(num(r[4])), line)
		}
	}
	for i, f := range wallFits[T]() {
		r := replay(t, table, f.name, func(_ string, a []T) (T, error) { return f.call(a[0], a[1]) })
		t.Logf("%s float32=%t: %+v", f.name, is32[T](), r)
		require(t, r.rows == []int{17, 17, 17, 51}[i], f.name, r)
	}
}

func TestDiFeliceWallFactorOracleRows(t *testing.T) {
	wallReplay[float64](t)
	wallReplay[float32](t)
}

func exponentProperties[T Float](t *testing.T) {
	t.Helper()
	previousG, previousR := fromF64[T](5.1), fromF64[T](4.7)
	for _, re := range []T{0, 0.1, 0.5, 10, 1e3, 1e6} {
		for _, w := range []T{0, 0.05} {
			n, err := RichardsonZakiExponent(re, w)
			require(t, err == nil && n >= fromF64[T](2.39) && n <= fromF64[T](4.65)+T(fromF64[T](19.5)*w), re, w, n, err)
		}
		g, ge := GarsideAlDibouniExponent(re)
		r, reErr := RoweExponent(re)
		require(t, ge == nil && g > fromF64[T](2.7) && g <= fromF64[T](5.1) && g <= previousG, re, g, ge)
		require(t, reErr == nil && r > fromF64[T](2.34) && r <= fromF64[T](4.7) && r <= previousR, re, r, reErr)
		previousG, previousR = g, r
	}
	require(t, must(t, GarsideAlDibouniExponent[T], 0) == fromF64[T](5.1), "Garside low limit")
	require(t, must(t, RoweExponent[T], 0) == fromF64[T](4.7), "Rowe low limit")
}

func TestGarsideAlDibouniExponentBoundsAndLimits(t *testing.T) {
	exponentProperties[float64](t)
	exponentProperties[float32](t)
}

func velocityProperties[T Float](t *testing.T) {
	t.Helper()
	for _, e := range []T{0.4, 0.6, 0.9} {
		for _, n := range []T{2.39, 4.65} {
			v, err := HinderedSettlingVelocity(fromF64[T](0.01), e, n)
			require(t, err == nil, err)
			recovered, err := ExpandedBedVoidage(v, fromF64[T](0.01), n)
			require(t, err == nil && closeTo(recovered, e, 16), e, n, recovered, err)
		}
	}
	positive, err := HinderedSettlingVelocity(fromF64[T](0.02), fromF64[T](0.5), T(3))
	require(t, err == nil, err)
	negative, err := HinderedSettlingVelocity(fromF64[T](-0.02), fromF64[T](0.5), T(3))
	require(t, err == nil && math.Float64bits(float64(negative)) == math.Float64bits(-float64(positive)), negative, positive, err)
	for _, pair := range [][2]T{{0, 0}, {0.01, 1}} {
		e, pairErr := ExpandedBedVoidage(pair[0], fromF64[T](0.01), T(3))
		require(t, pairErr == nil && e == pair[1], pair, e, pairErr)
	}
	v, err := HinderedSettlingVelocity(fromF64[T](-0.02), T(1), T(0))
	require(t, err == nil && v == fromF64[T](-0.02), v, err)
	v, err = HinderedSettlingVelocity(fromF64[T](-0.02), fromF64[T](0.5), T(0))
	require(t, err == nil && v == fromF64[T](-0.02), v, err)
}

func TestExpandedBedVoidageRoundTripAndEndpoints(t *testing.T) {
	velocityProperties[float64](t)
	velocityProperties[float32](t)
}

func hinderedErrors[T Float](t *testing.T) {
	t.Helper()
	nan := T(math.NaN())
	tests := []struct {
		call func() (T, error)
		want string
	}{
		{func() (T, error) { return RichardsonZakiExponent(T(1), T(1)) }, "InvalidInput:wall_ratio"},
		{func() (T, error) { return RichardsonZakiExponent(T(-1), nan) }, "InvalidInput:re"},
		{func() (T, error) { return HinderedSettlingVelocity(T(0.01), T(0), T(3)) }, "InvalidInput:voidage"},
		{func() (T, error) { return HinderedSettlingVelocity(nan, T(0), T(-1)) }, "InvalidInput:v_terminal"},
		{func() (T, error) { return HinderedSettlingVelocity(T(1), T(2), T(-1)) }, "InvalidInput:voidage"},
		{func() (T, error) { return ExpandedBedVoidage(T(-1), T(0), T(0)) }, "InvalidInput:velocity"},
		{func() (T, error) { return ExpandedBedVoidage(T(0.02), T(0.01), T(0)) }, "InvalidInput:n"},
		{func() (T, error) { return ExpandedBedVoidage(T(0.02), T(0.01), T(3)) }, "NoValue"},
		{func() (T, error) { return ExpandedBedVoidage(T(0), T(0), T(0)) }, "InvalidInput:v_terminal"},
	}
	for _, tc := range tests {
		_, err := tc.call()
		require(t, isError(tc.want, err), tc.want, err)
	}
	for _, bad := range []T{nan, T(math.Inf(1)), T(math.Inf(-1)), -1} {
		_, err := RichardsonZakiExponent(bad, nan)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == "re", bad, err)
	}
}

func TestHinderedSettlingVelocitySignDomainAndInputOrder(t *testing.T) {
	hinderedErrors[float64](t)
	hinderedErrors[float32](t)
}

func wallProperties[T Float](t *testing.T) {
	t.Helper()
	maxValue := T(choose(is32[T](), float64(math.MaxFloat32), math.MaxFloat64))
	for _, f := range wallFits[T]() {
		for _, re := range []T{0, 0.1, 1, 1e5, maxValue} {
			v, err := f.call(re, 0)
			require(t, err == nil && v == 1, f.name, re, v, err)
			previous := T(1)
			for _, wall := range []T{1e-4, 0.01, 0.05, 0.1, 0.3, 0.5, 0.9, 1 - 0x1p-20} {
				now, err := f.call(re, wall)
				require(t, err == nil && now > 0 && now < previous, f.name, re, wall, now, err)
				previous = now
			}
		}
		for _, bad := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1)), -0.1, 1} {
			_, err := f.call(0, bad)
			require(t, isError("InvalidInput:wall_ratio", err), f.name, bad, err)
		}
	}
	w := fromF64[T](0.5)
	base := (1 - w) / (1 - T(fromF64[T](0.33)*w))
	for _, pair := range [][2]T{{0, 3.3}, {maxValue, 0.85}} {
		v, err := DiFeliceWallFactor(pair[0], w)
		require(t, err == nil && closeTo(v, powf(base, pair[1]), 16), pair, v, err)
	}
	f := must(t, FrancisWallFactor[T], fromF64[T](0.05))
	h := must(t, HabermanSayreWallFactor[T], fromF64[T](0.05))
	require(t, abs(f-h) <= fromF64[T](0.02)*h, f, h)
	_, err := DiFeliceWallFactor(T(math.NaN()), T(1))
	require(t, isError("InvalidInput:re", err), err)
}

func TestFrancisWallFactorPhysicalProperties(t *testing.T) {
	wallProperties[float64](t)
	wallProperties[float32](t)
}
