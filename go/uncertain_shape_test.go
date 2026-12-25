package fluidparticles

import (
	"math"
	"strings"
	"testing"
)

// multiCase is a function with several measured inputs, called through slices.
type multiCase struct {
	name      string
	plain     func(v []float64) (float64, error)
	u         func(m []Measured[float64]) (Uncertain[float64], error)
	propagate func(v, s []float64, c [][]float64) (Propagated[float64], error)
}

var shapeCases = []multiCase{
	{
		"hadamard_rybczynski_factor",
		func(v []float64) (float64, error) { return HadamardRybczynskiFactor(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return HadamardRybczynskiFactorU(m[0]) },
		HadamardRybczynskiFactorPropagate[float64],
	},
	{
		"hadamard_rybczynski_drag_coefficient",
		func(v []float64) (float64, error) { return HadamardRybczynskiDragCoefficient(v[0], v[1]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return HadamardRybczynskiDragCoefficientU(m[0], m[1])
		},
		HadamardRybczynskiDragCoefficientPropagate[float64],
	},
	{
		"hadamard_rybczynski_terminal_velocity",
		func(v []float64) (float64, error) {
			return HadamardRybczynskiTerminalVelocity(v[0], v[1], v[2], v[3], v[4], v[5])
		},
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return HadamardRybczynskiTerminalVelocityU(m[0], m[1], m[2], m[3], m[4], m[5])
		},
		HadamardRybczynskiTerminalVelocityPropagate[float64],
	},
	{
		"haider_levenspiel_shape_drag_coefficient",
		func(v []float64) (float64, error) { return HaiderLevenspielShapeDragCoefficient(v[0], v[1]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return HaiderLevenspielShapeDragCoefficientU(m[0], m[1])
		},
		HaiderLevenspielShapeDragCoefficientPropagate[float64],
	},
	{
		"ganser_drag_coefficient",
		func(v []float64) (float64, error) { return GanserDragCoefficient(v[0], v[1]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return GanserDragCoefficientU(m[0], m[1]) },
		GanserDragCoefficientPropagate[float64],
	},
	{
		"holzer_sommerfeld_drag_coefficient",
		func(v []float64) (float64, error) { return HolzerSommerfeldDragCoefficient(v[0], v[1], v[2]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return HolzerSommerfeldDragCoefficientU(m[0], m[1], m[2])
		},
		HolzerSommerfeldDragCoefficientPropagate[float64],
	},
	{
		"tran_cong_drag_coefficient",
		func(v []float64) (float64, error) { return TranCongDragCoefficient(v[0], v[1], v[2]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return TranCongDragCoefficientU(m[0], m[1], m[2])
		},
		TranCongDragCoefficientPropagate[float64],
	},
}

// replayMulti replays every reference row of the given cases.
func replayMulti(t *testing.T, cases []multiCase) {
	t.Helper()
	rows := referenceRows(t)
	for _, c := range cases {
		count := 0
		for _, r := range rows {
			base := strings.TrimSuffix(strings.TrimSuffix(r[0], "_u"), "_propagate")
			if base != c.name {
				continue
			}
			count++
			v, s := refNumbers(t, r[1]), refNumbers(t, r[2])
			p, err := c.propagate(v, s, nil)
			if err != nil {
				t.Fatalf("%s: %v", r[0], err)
			}
			for i, g := range refNumbers(t, r[4]) {
				refClose(t, r[0]+" gradient", p.Gradient[i], g)
			}
			refClose(t, r[0]+" std_dev", p.Output.StdDev, refNumbers(t, r[5])[0])
			plain, perr := c.plain(v)
			if perr != nil {
				t.Fatal(perr)
			}
			if math.Float64bits(p.Output.Value) != math.Float64bits(plain) {
				t.Fatalf("%s: nominal bits differ", r[0])
			}
			m := make([]Measured[float64], len(v))
			ex := make([]Measured[float64], len(v))
			for i := range v {
				m[i], ex[i] = Measured[float64]{v[i], s[i]}, Exact(v[i])
			}
			u, err := c.u(m)
			if err != nil || u.Value != p.Output.Value || u.StdDev != p.Output.StdDev {
				t.Fatalf("%s: U differs from Propagate: %v %v", r[0], u, err)
			}
			e, err := c.u(ex)
			if err != nil || e.StdDev != 0 || e.Warning != nil {
				t.Fatalf("%s: exact inputs: %v %v", r[0], e, err)
			}
			ident := make([][]float64, len(v))
			for i := range ident {
				ident[i] = make([]float64, len(v))
				ident[i][i] = 1
			}
			q, err := c.propagate(v, s, ident)
			if err != nil || q.Output.StdDev != p.Output.StdDev {
				t.Fatalf("%s: identity correlation differs", r[0])
			}
		}
		if count == 0 {
			t.Fatalf("no reference rows for %s", c.name)
		}
	}
}

func TestShapeReferenceReplay(t *testing.T) { replayMulti(t, shapeCases) }
