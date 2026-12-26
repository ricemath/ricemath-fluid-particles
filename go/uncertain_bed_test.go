package fluidparticles

import (
	"errors"
	"math"
	"testing"
)

var bedCases = []multiCase{
	{
		"babu_minimum_fluidization_reynolds",
		func(v []float64) (float64, error) { return BabuMinimumFluidizationReynolds(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return BabuMinimumFluidizationReynoldsU(m[0]) },
		BabuMinimumFluidizationReynoldsPropagate[float64],
	},
	{
		"bed_height_at_voidage",
		func(v []float64) (float64, error) { return BedHeightAtVoidage(v[0], v[1], v[2]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return BedHeightAtVoidageU(m[0], m[1], m[2]) },
		BedHeightAtVoidagePropagate[float64],
	},
	{
		"bubble_drag_coefficient_tomiyama_clean",
		func(v []float64) (float64, error) { return BubbleDragCoefficientTomiyamaClean(v[0], v[1]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return BubbleDragCoefficientTomiyamaCleanU(m[0], m[1])
		},
		BubbleDragCoefficientTomiyamaCleanPropagate[float64],
	},
	{
		"bubble_drag_coefficient_tomiyama_contaminated",
		func(v []float64) (float64, error) { return BubbleDragCoefficientTomiyamaContaminated(v[0], v[1]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return BubbleDragCoefficientTomiyamaContaminatedU(m[0], m[1])
		},
		BubbleDragCoefficientTomiyamaContaminatedPropagate[float64],
	},
	{
		"chitester_minimum_fluidization_reynolds",
		func(v []float64) (float64, error) { return ChitesterMinimumFluidizationReynolds(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return ChitesterMinimumFluidizationReynoldsU(m[0])
		},
		ChitesterMinimumFluidizationReynoldsPropagate[float64],
	},
	{
		"davies_taylor_bubble_velocity",
		func(v []float64) (float64, error) { return DaviesTaylorBubbleVelocity(v[0], v[1]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return DaviesTaylorBubbleVelocityU(m[0], m[1])
		},
		DaviesTaylorBubbleVelocityPropagate[float64],
	},
	{
		"di_felice_wall_factor",
		func(v []float64) (float64, error) { return DiFeliceWallFactor(v[0], v[1]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return DiFeliceWallFactorU(m[0], m[1]) },
		DiFeliceWallFactorPropagate[float64],
	},
	{
		"distorted_drag_coefficient_ishii_zuber",
		func(v []float64) (float64, error) { return DistortedDragCoefficientIshiiZuber(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return DistortedDragCoefficientIshiiZuberU(m[0])
		},
		DistortedDragCoefficientIshiiZuberPropagate[float64],
	},
	{
		"eotvos_number",
		func(v []float64) (float64, error) { return EotvosNumber(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return EotvosNumberU(m[0], m[1], m[2], m[3], m[4])
		},
		EotvosNumberPropagate[float64],
	},
	{
		"ergun_minimum_fluidization_reynolds",
		func(v []float64) (float64, error) { return ErgunMinimumFluidizationReynolds(v[0], v[1], v[2]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return ErgunMinimumFluidizationReynoldsU(m[0], m[1], m[2])
		},
		ErgunMinimumFluidizationReynoldsPropagate[float64],
	},
	{
		"ergun_pressure_gradient",
		func(v []float64) (float64, error) { return ErgunPressureGradient(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return ErgunPressureGradientU(m[0], m[1], m[2], m[3], m[4])
		},
		ErgunPressureGradientPropagate[float64],
	},
	{
		"ergun_superficial_velocity",
		func(v []float64) (float64, error) { return ErgunSuperficialVelocity(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return ErgunSuperficialVelocityU(m[0], m[1], m[2], m[3], m[4])
		},
		ErgunSuperficialVelocityPropagate[float64],
	},
	{
		"expanded_bed_voidage",
		func(v []float64) (float64, error) { return ExpandedBedVoidage(v[0], v[1], v[2]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return ExpandedBedVoidageU(m[0], m[1], m[2]) },
		ExpandedBedVoidagePropagate[float64],
	},
	{
		"fluidized_bed_pressure_drop",
		func(v []float64) (float64, error) { return FluidizedBedPressureDrop(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return FluidizedBedPressureDropU(m[0], m[1], m[2], m[3], m[4])
		},
		FluidizedBedPressureDropPropagate[float64],
	},
	{
		"francis_wall_factor",
		func(v []float64) (float64, error) { return FrancisWallFactor(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return FrancisWallFactorU(m[0]) },
		FrancisWallFactorPropagate[float64],
	},
	{
		"garside_al_dibouni_exponent",
		func(v []float64) (float64, error) { return GarsideAlDibouniExponent(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return GarsideAlDibouniExponentU(m[0]) },
		GarsideAlDibouniExponentPropagate[float64],
	},
	{
		"grace_minimum_fluidization_reynolds",
		func(v []float64) (float64, error) { return GraceMinimumFluidizationReynolds(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return GraceMinimumFluidizationReynoldsU(m[0])
		},
		GraceMinimumFluidizationReynoldsPropagate[float64],
	},
	{
		"grace_terminal_velocity",
		func(v []float64) (float64, error) { return GraceTerminalVelocity(v[0], v[1], v[2], v[3], v[4], v[5]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return GraceTerminalVelocityU(m[0], m[1], m[2], m[3], m[4], m[5])
		},
		GraceTerminalVelocityPropagate[float64],
	},
	{
		"gravity_yield_number",
		func(v []float64) (float64, error) { return GravityYieldNumber(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return GravityYieldNumberU(m[0], m[1], m[2], m[3], m[4])
		},
		GravityYieldNumberPropagate[float64],
	},
	{
		"haberman_sayre_wall_factor",
		func(v []float64) (float64, error) { return HabermanSayreWallFactor(v[0]) },
		func(m []Measured[float64]) (Uncertain[float64], error) { return HabermanSayreWallFactorU(m[0]) },
		HabermanSayreWallFactorPropagate[float64],
	},
	{
		"hindered_settling_velocity",
		func(v []float64) (float64, error) { return HinderedSettlingVelocity(v[0], v[1], v[2]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return HinderedSettlingVelocityU(m[0], m[1], m[2])
		},
		HinderedSettlingVelocityPropagate[float64],
	},
	{
		"kozeny_carman_pressure_gradient",
		func(v []float64) (float64, error) { return KozenyCarmanPressureGradient(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return KozenyCarmanPressureGradientU(m[0], m[1], m[2], m[3], m[4])
		},
		KozenyCarmanPressureGradientPropagate[float64],
	},
	{
		"kta_pressure_gradient",
		func(v []float64) (float64, error) { return KtaPressureGradient(v[0], v[1], v[2], v[3], v[4]) },
		func(m []Measured[float64]) (Uncertain[float64], error) {
			return KtaPressureGradientU(m[0], m[1], m[2], m[3], m[4])
		},
		KtaPressureGradientPropagate[float64],
	},
}

func TestBedReferenceReplay(t *testing.T) { replayMulti(t, bedCases) }

func TestBedCorrelatedMatrix(t *testing.T) {
	v := []float64{0.002, 0.4, 0.05, 1000, 0.001}
	s := []float64{0.0001, 0.01, 0.002, 5, 0.00005}
	c := [][]float64{
		{1, 0.5, 0, 0, 0}, {0.5, 1, 0, 0, 0}, {0, 0, 1, 0, 0}, {0, 0, 0, 1, -0.3}, {0, 0, 0, -0.3, 1},
	}
	p, err := ErgunPressureGradientPropagate(v, s, c)
	if err != nil {
		t.Fatal(err)
	}
	q := 0.0
	for i := range v {
		for j := range v {
			q += p.Gradient[i] * s[i] * c[i][j] * s[j] * p.Gradient[j]
		}
	}
	refClose(t, "correlated std_dev", p.Output.StdDev, math.Sqrt(q))
	for i := range v {
		h := 1e-6 * v[i]
		a, b := append([]float64(nil), v...), append([]float64(nil), v...)
		a[i], b[i] = v[i]+h, v[i]-h
		fa, errA := ErgunPressureGradient(a[0], a[1], a[2], a[3], a[4])
		fb, errB := ErgunPressureGradient(b[0], b[1], b[2], b[3], b[4])
		if errA != nil || errB != nil {
			t.Fatalf("fd gradient: %v %v", errA, errB)
		}
		refClose(t, "fd gradient", p.Gradient[i], (fa-fb)/(2*h))
	}
	id, idErr := ErgunPressureGradientPropagate(v, s, nil)
	if idErr != nil {
		t.Fatal(idErr)
	}
	if id.Output.StdDev == p.Output.StdDev {
		t.Fatal("correlation had no effect")
	}
}

func TestBedNearLimitAndUnavailable(t *testing.T) {
	// Kozeny-Carman: bed Reynolds number near its upper limit of 10 warns near_limit.
	d, e, rf, mu := 0.001, 0.4, 1000.0, 0.001
	vel := 10 * mu * (1 - e) / (d * rf) * 0.99
	u, err := KozenyCarmanPressureGradientU(Exact(d), Exact(e), Measured[float64]{vel, 0.05 * vel}, Exact(rf), Exact(mu))
	if err != nil || u.Warning == nil || u.Warning.Input != "velocity" {
		t.Fatalf("%v %v", u, err)
	}
	// Voidage near 1 warns on voidage.
	w, err := BedHeightAtVoidageU(Exact(1.0), Exact(0.5), Measured[float64]{0.99, 0.01})
	if err != nil || w.Warning == nil || w.Warning.Input != "voidage" {
		t.Fatalf("%v %v", w, err)
	}
	// Equal densities have no single derivative.
	_, err = EotvosNumberU(Exact(0.01), Measured[float64]{1000, 1}, Measured[float64]{1000, 1}, Exact(0.07), Exact(9.81))
	var un *UnavailableError
	if !errors.As(err, &un) {
		t.Fatal(err)
	}
	_, err = GravityYieldNumberU(Exact(1.0), Exact(0.01), Measured[float64]{1000, 1}, Measured[float64]{1001, 1}, Exact(9.81))
	if !errors.As(err, &un) {
		t.Fatal(err)
	}
}

func TestBedSeams(t *testing.T) {
	// Tomiyama clean: the cap 48/Re meets 16(1+0.15Re^0.687)/Re near Re 43; a kink is a corner.
	u, err := BubbleDragCoefficientTomiyamaCleanU(Measured[float64]{43, 5}, Exact(0.5))
	if err != nil || u.Warning == nil || u.Warning.Kind != WarningNearLimit {
		t.Fatalf("%v %v", u, err)
	}
	// Away from the seam there is no warning.
	if u, err = BubbleDragCoefficientTomiyamaCleanU(Measured[float64]{0.5, 0.001}, Exact(0.5)); err != nil || u.Warning != nil {
		t.Fatalf("%v %v", u, err)
	}
	// Grace terminal velocity near the fit switch at H = 59.3 warns or is unavailable, never silent.
	for _, dia := range []float64{0.0065, 0.0072, 0.0085} {
		g, err := GraceTerminalVelocityU(Measured[float64]{dia, 0.0001}, Exact(1000.0), Exact(1.2), Exact(0.0009), Exact(0.07), Exact(9.81))
		if err != nil {
			var un *UnavailableError
			if !errors.As(err, &un) {
				t.Fatal(err)
			}
			continue
		}
		if g.StdDev <= 0 {
			t.Fatal(g)
		}
	}
}
