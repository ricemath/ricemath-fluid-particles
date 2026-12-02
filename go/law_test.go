package fluidparticles

import (
	"fmt"
	"math"
	"strings"
	"testing"
)

type lawCase[T Float] struct {
	name    string
	law     DragLaw[T]
	direct  func(T) (T, error)
	maximum T
}

func lawCases[T Float]() []lawCase[T] {
	s := fromF64[T](0.7)
	return []lawCase[T]{
		{"stokes", NewStokesDragLaw[T](), StokesDragCoefficient[T], 1},
		{"oseen", NewOseenDragLaw[T](), OseenDragCoefficient[T], 5},
		{"schiller_naumann", NewSchillerNaumannDragLaw[T](), SchillerNaumannDragCoefficient[T], 1000},
		{"clift_gauvin", NewCliftGauvinDragLaw[T](), CliftGauvinDragCoefficient[T], 3e5},
		{"haider_levenspiel", NewHaiderLevenspielDragLaw[T](), HaiderLevenspielDragCoefficient[T], 2.6e5},
		{"morrison", NewMorrisonDragLaw[T](), MorrisonDragCoefficient[T], 1e6},
		{"cheng", NewChengDragLaw[T](), ChengDragCoefficient[T], 2e5},
		{"khan_richardson", NewKhanRichardsonDragLaw[T](), KhanRichardsonDragCoefficient[T], 1e5},
		{"swamee_ojha", NewSwameeOjhaDragLaw[T](), SwameeOjhaDragCoefficient[T], 1.5e5},
		{"rouse", NewRouseDragLaw[T](), RouseDragCoefficient[T], 2e5},
		{"engelund_hansen", NewEngelundHansenDragLaw[T](), EngelundHansenDragCoefficient[T], 2e5},
		{"graf", NewGrafDragLaw[T](), GrafDragCoefficient[T], 2e5},
		{"mikhailov_freire", NewMikhailovFreireDragLaw[T](), MikhailovFreireDragCoefficient[T], 118300},
		{"almedeij", NewAlmedeijDragLaw[T](), AlmedeijDragCoefficient[T], 1e6},
		{"holzer_sommerfeld", NewHolzerSommerfeldDragLaw(s, s), func(re T) (T, error) { return HolzerSommerfeldDragCoefficient(re, s, s) }, 3e5},
		{"tran_cong", NewTranCongDragLaw(T(1), s), func(re T) (T, error) { return TranCongDragCoefficient(re, T(1), s) }, 1500},
		{"haider_levenspiel_shape", NewHaiderLevenspielShapeDragLaw(s), func(re T) (T, error) { return HaiderLevenspielShapeDragCoefficient(re, s) }, 2.6e5},
		{"ganser", NewGanserDragLaw(s), func(re T) (T, error) { return GanserDragCoefficient(re, s) }, 1e5},
	}
}

func fixtureLaw[T Float](t *testing.T, variant string) DragLaw[T] {
	t.Helper()
	name, shape, hasShape := strings.Cut(variant, "/")
	for _, c := range lawCases[T]() {
		if c.name == name {
			if hasShape {
				c.law.Sphericity = T(num(shape))
			}
			return c.law
		}
	}
	t.Fatalf("unknown law %s", variant)
	return DragLaw[T]{}
}

// Given generated fixtures, when both widths replay, then O/X/P, variants and named errors pass.
func lawTransientReplay[T Float](t *testing.T) {
	for i, name := range strings.Fields("drag_coefficient settling_velocity stokes_relaxation_time stokes_transient_velocity stokes_transient_distance") {
		r := replay(t, replayData[T](t, name), name, func(v string, a []T) (T, error) {
			switch i {
			case 0:
				return DragCoefficient(fixtureLaw[T](t, v), a[0])
			case 1:
				return SettlingVelocity(fixtureLaw[T](t, v), a[0], a[1], a[2], a[3], a[4])
			case 2:
				return StokesRelaxationTime(a[0], a[1], a[2])
			case 3:
				return StokesTransientVelocity(a[0], a[1], a[2], a[3])
			default:
				return StokesTransientDistance(a[0], a[1], a[2], a[3])
			}
		})
		want := [][2]int{{76, 14}, {68, 26}, {24, 12}, {117, 13}, {117, 13}}[i]
		if i == 3 && is32[T]() {
			want[0] = 115
		}
		require(t, r.rows == want[0] && r.errorRows == want[1], name, r)
		t.Logf("%s f32=%v: %+v", name, is32[T](), r)
	}
}

func TestDragLawEveryFixtureVariantStokesRelaxationTimeStokesTransientVelocityStokesTransientDistanceReplay(t *testing.T) {
	lawTransientReplay[float64](t)
	lawTransientReplay[float32](t)
}

func sameLawResult[T Float](t *testing.T, a T, ae error, b T, be error) {
	t.Helper()
	require(t, math.Float64bits(float64(a)) == math.Float64bits(float64(b)) && fmt.Sprint(ae) == fmt.Sprint(be), a, ae, b, be)
}

func dispatchEquivalent[T Float](t *testing.T) {
	for _, c := range lawCases[T]() {
		require(t, c.law.ReMax() == c.maximum, c.name, c.law.ReMax(), c.maximum)
		for _, re := range []T{0.01, 1, 100, -1, c.maximum * 2, T(math.NaN()), T(math.Inf(1))} {
			a, ae := DragCoefficient(c.law, re)
			b, be := c.direct(re)
			sameLawResult(t, a, ae, b, be)
		}
		for _, d := range []T{1e-5, 1e-4} {
			a, ae := SettlingVelocity(c.law, d, 2650, 1000, 1e-3, 9.81)
			b, be := TerminalVelocity(d, 2650, 1000, 1e-3, 9.81, c.maximum, c.direct)
			sameLawResult(t, a, ae, b, be)
		}
	}
}

// Given all 18 laws, when dispatched, then results and errors equal direct calls bit for bit.
func TestDragCoefficientSettlingVelocityDispatchIsBitwiseEquivalent(t *testing.T) {
	dispatchEquivalent[float64](t)
	dispatchEquivalent[float32](t)
}

// Given invalid shape and Reynolds inputs, when evaluated, then the Rust validation order is kept.
func TestDragCoefficientNamedErrors(t *testing.T) {
	for _, c := range []struct {
		law  DragLaw[float64]
		re   float64
		want string
	}{
		{NewGanserDragLaw(0.0), -1, "InvalidInput:re"},
		{NewGanserDragLaw(0.0), 1, "InvalidInput:sphericity"},
		{NewGanserDragLaw(0.01), 1, "OutOfRange:sphericity"},
		{NewStokesDragLaw[float64](), 2, "OutOfRange:re"},
		{NewStokesDragLaw[float64](), math.NaN(), "InvalidInput:re"},
		{NewGanserDragLaw(math.NaN()), 1, "InvalidInput:sphericity"},
	} {
		_, err := DragCoefficient(c.law, c.re)
		require(t, isError(c.want, err), c, err)
	}
	_, err := SettlingVelocity(NewGanserDragLaw(0.0), 1.0, 1000, 1000, 1, 1)
	require(t, err == nil, err)
}
