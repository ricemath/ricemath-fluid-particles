package fluidparticles

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

type dragCase struct {
	name      string
	plain     func(float64) (float64, error)
	u         func(Measured[float64]) (Uncertain[float64], error)
	propagate func(v, s []float64, c [][]float64) (Propagated[float64], error)
}

var dragCases = []dragCase{
	{"stokes_drag_coefficient", StokesDragCoefficient[float64], StokesDragCoefficientU[float64], StokesDragCoefficientPropagate[float64]},
	{"oseen_drag_coefficient", OseenDragCoefficient[float64], OseenDragCoefficientU[float64], OseenDragCoefficientPropagate[float64]},
	{"schiller_naumann_drag_coefficient", SchillerNaumannDragCoefficient[float64], SchillerNaumannDragCoefficientU[float64], SchillerNaumannDragCoefficientPropagate[float64]},
	{"clift_gauvin_drag_coefficient", CliftGauvinDragCoefficient[float64], CliftGauvinDragCoefficientU[float64], CliftGauvinDragCoefficientPropagate[float64]},
	{"haider_levenspiel_drag_coefficient", HaiderLevenspielDragCoefficient[float64], HaiderLevenspielDragCoefficientU[float64], HaiderLevenspielDragCoefficientPropagate[float64]},
	{"morrison_drag_coefficient", MorrisonDragCoefficient[float64], MorrisonDragCoefficientU[float64], MorrisonDragCoefficientPropagate[float64]},
	{"almedeij_drag_coefficient", AlmedeijDragCoefficient[float64], AlmedeijDragCoefficientU[float64], AlmedeijDragCoefficientPropagate[float64]},
	{"ceylan_drag_coefficient", CeylanDragCoefficient[float64], CeylanDragCoefficientU[float64], CeylanDragCoefficientPropagate[float64]},
	{"cheng_drag_coefficient", ChengDragCoefficient[float64], ChengDragCoefficientU[float64], ChengDragCoefficientPropagate[float64]},
	{"khan_richardson_drag_coefficient", KhanRichardsonDragCoefficient[float64], KhanRichardsonDragCoefficientU[float64], KhanRichardsonDragCoefficientPropagate[float64]},
	{"swamee_ojha_drag_coefficient", SwameeOjhaDragCoefficient[float64], SwameeOjhaDragCoefficientU[float64], SwameeOjhaDragCoefficientPropagate[float64]},
	{"rouse_drag_coefficient", RouseDragCoefficient[float64], RouseDragCoefficientU[float64], RouseDragCoefficientPropagate[float64]},
	{"engelund_hansen_drag_coefficient", EngelundHansenDragCoefficient[float64], EngelundHansenDragCoefficientU[float64], EngelundHansenDragCoefficientPropagate[float64]},
	{"graf_drag_coefficient", GrafDragCoefficient[float64], GrafDragCoefficientU[float64], GrafDragCoefficientPropagate[float64]},
	{"mikhailov_freire_drag_coefficient", MikhailovFreireDragCoefficient[float64], MikhailovFreireDragCoefficientU[float64], MikhailovFreireDragCoefficientPropagate[float64]},
}

func referenceRows(t *testing.T) [][]string {
	t.Helper()
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var rows [][]string
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		rows = append(rows, strings.Split(line, "\t"))
	}
	return rows
}

func refNumbers(t *testing.T, cell string) []float64 {
	t.Helper()
	parts := strings.Split(cell, ",")
	out := make([]float64, 0, len(parts))
	for _, s := range parts {
		x, err := strconv.ParseFloat(s, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, x)
	}
	return out
}

func refClose(t *testing.T, what string, got, want float64) {
	t.Helper()
	if math.Abs(got-want) > 1e-9*math.Max(math.Abs(want), 1e-300) {
		t.Fatalf("%s: got %v want %v", what, got, want)
	}
}

func TestDragReferenceReplay(t *testing.T) {
	rows := referenceRows(t)
	for _, c := range dragCases {
		count := 0
		for _, r := range rows {
			base := strings.TrimSuffix(strings.TrimSuffix(r[0], "_u"), "_propagate")
			if base != c.name {
				continue
			}
			count++
			re, sd := refNumbers(t, r[1])[0], refNumbers(t, r[2])[0]
			p, err := c.propagate([]float64{re}, []float64{sd}, nil)
			if err != nil {
				t.Fatalf("%s: %v", r[0], err)
			}
			refClose(t, r[0]+" gradient", p.Gradient[0], refNumbers(t, r[4])[0])
			refClose(t, r[0]+" std_dev", p.Output.StdDev, refNumbers(t, r[5])[0])
			plain, perr := c.plain(re)
			if perr != nil {
				t.Fatalf("%s: %v", r[0], perr)
			}
			if math.Float64bits(p.Output.Value) != math.Float64bits(plain) {
				t.Fatalf("%s: nominal bits differ", r[0])
			}
			u, err := c.u(Measured[float64]{re, sd})
			if err != nil || u.Value != p.Output.Value || u.StdDev != p.Output.StdDev {
				t.Fatalf("%s: U differs from Propagate: %v %v", r[0], u, err)
			}
			ex, err := c.u(Exact(re))
			if err != nil || ex.StdDev != 0 || ex.Warning != nil {
				t.Fatalf("%s: exact input: %v %v", r[0], ex, err)
			}
			id := [][]float64{{1}}
			q, err := c.propagate([]float64{re}, []float64{sd}, id)
			if err != nil || q.Output.StdDev != p.Output.StdDev {
				t.Fatalf("%s: identity correlation differs", r[0])
			}
		}
		if count == 0 {
			t.Fatalf("no reference rows for %s", c.name)
		}
	}
}

func TestDragOutcomeParity(t *testing.T) {
	for _, c := range dragCases {
		var oor *OutOfRangeError
		if _, err := c.u(Measured[float64]{1e12, 1}); !errors.As(err, &oor) {
			t.Fatalf("%s: want OutOfRangeError, got %v", c.name, err)
		}
		var inv *InvalidInputError
		if _, err := c.propagate([]float64{-1}, []float64{0.1}, nil); !errors.As(err, &inv) {
			t.Fatalf("%s: want InvalidInputError, got %v", c.name, err)
		}
		var bad *BadStdDevError
		if _, err := c.propagate([]float64{0.5}, []float64{-1}, nil); !errors.As(err, &bad) {
			t.Fatalf("%s: want BadStdDevError, got %v", c.name, err)
		}
		var cor *BadCorrelationError
		if _, err := c.propagate([]float64{0.5}, []float64{0.1}, [][]float64{{2}}); !errors.As(err, &cor) {
			t.Fatalf("%s: want BadCorrelationError, got %v", c.name, err)
		}
	}
	u, err := StokesDragCoefficientU(Measured[float64]{0.99, 0.01})
	if err != nil || u.Warning == nil || u.Warning.Input != "re" {
		t.Fatalf("near-limit warning missing: %v %v", u, err)
	}
}
