package fluidparticles

import (
	"math"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func transientReplay[T Float](t *testing.T) {
	r := replay1[T](t, "stokes_relaxation_time", StokesRelaxationTime[T])
	require(t, r.rows == 24 && r.errorRows == 12, r)
	t.Logf("stokes_relaxation_time f32=%v: %+v", is32[T](), r)
	for i, f := range []func(T, T, T, T) (T, error){StokesTransientVelocity[T], StokesTransientDistance[T]} {
		name := []string{"stokes_transient_velocity", "stokes_transient_distance"}[i]
		r = replay1[T](t, name, f)
		want := 117
		if i == 0 && is32[T]() {
			want = 115
		}
		require(t, r.rows == want && r.errorRows == 13, r)
		t.Logf("%s f32=%v: %+v", name, is32[T](), r)
	}
}

// Given the generated transient rows, when both widths replay, then all O/X/P checks pass.
func TestStokesRelaxationTimeStokesTransientVelocityStokesTransientDistanceReplay(t *testing.T) {
	transientReplay[float64](t)
	transientReplay[float32](t)
}

func TestStokesTransientVelocityConstantVelocityAndTerminalLimit(t *testing.T) {
	for _, time := range []float64{1e-9, 1e-3, 0.004, 0.006, 0.1} {
		v, e := StokesTransientVelocity(time, 0.01, 0.3, 0.3)
		require(t, e == nil && closeTo(v, 0.3, 4), v, e)
		d, e := StokesTransientDistance(time, 0.01, 0.3, 0.3)
		require(t, e == nil && closeTo(d, 0.3*time, 8), d, e)
	}
	v, e := StokesTransientVelocity(0.5, 0.01, 0.0, 0.02)
	require(t, e == nil && closeTo(v, 0.02, 4), v, e)
}

func TestStokesTransientDistanceJoinAndDerivative(t *testing.T) {
	at, e := StokesTransientDistance(0.005, 0.01, 0.5, -0.1)
	require(t, e == nil, e)
	below, e := StokesTransientDistance(0.005*(1-1e-12), 0.01, 0.5, -0.1)
	require(t, e == nil && math.Abs(below-at) <= 1e-11*math.Abs(at), below, at, e)
	for _, x := range []float64{0.3, 0.7, 3} {
		time, h := x*0.01, 1e-6
		a, e := StokesTransientDistance(time+h, 0.01, 0.5, -0.1)
		require(t, e == nil, e)
		b, e := StokesTransientDistance(time-h, 0.01, 0.5, -0.1)
		require(t, e == nil, e)
		v, e := StokesTransientVelocity(time, 0.01, 0.5, -0.1)
		require(t, e == nil && math.Abs((a-b)/(2*h)-v) <= 1e-6*math.Abs(v), a, b, v, e)
	}
}

func TestStokesRelaxationTimeScaling(t *testing.T) {
	for _, d := range []float64{1e-6, 1e-3} {
		tau, e := StokesRelaxationTime(d, 2500, 1e-3)
		require(t, e == nil && closeTo(tau*18*1e-3/(2500*d*d), 1.0, 8), tau, e)
	}
}

func TestStokesTransientVelocityDistanceInitialConditionsAndNamedErrors(t *testing.T) {
	for _, v := range []float64{-0.5, 0, 0.5} {
		got, e := StokesTransientVelocity(0.0, 0.01, v, -0.1)
		require(t, e == nil && got == v, got, e)
		got, e = StokesTransientDistance(0.0, 0.01, v, -0.1)
		require(t, e == nil && got == 0, got, e)
	}
	for _, f := range []func(float64, float64, float64, float64) (float64, error){StokesTransientVelocity[float64], StokesTransientDistance[float64]} {
		for _, c := range []struct {
			a    [4]float64
			want string
		}{
			{[4]float64{-1, 0, math.NaN(), math.NaN()}, "InvalidInput:time"},
			{[4]float64{0, 0, math.NaN(), math.NaN()}, "InvalidInput:tau"},
			{[4]float64{0, 1, math.NaN(), math.NaN()}, "InvalidInput:v0"},
			{[4]float64{0, 1, 0, math.NaN()}, "InvalidInput:v_terminal"},
		} {
			_, e := f(c.a[0], c.a[1], c.a[2], c.a[3])
			require(t, isError(c.want, e), c, e)
		}
	}
}

func TestStokesTransientVelocityDistanceFloatAgreement(t *testing.T) {
	for _, time := range []float32{1e-8, 0.003, 0.005, 0.007, 0.03, 0.5} {
		for i, f := range []func(float32, float32, float32, float32) (float32, error){StokesTransientVelocity[float32], StokesTransientDistance[float32]} {
			g := []func(float64, float64, float64, float64) (float64, error){StokesTransientVelocity[float64], StokesTransientDistance[float64]}[i]
			v, e := f(time, 0.01, 0.5, -0.1)
			require(t, e == nil, e)
			w, e := g(float64(time), float64(float32(0.01)), 0.5, float64(float32(-0.1)))
			require(t, e == nil && math.Abs(float64(v)-w) <= 16*eps[float32]()*math.Abs(w), v, w, e)
		}
	}
}

// Given the public Rust functions, when compared with Go function values, then the sets are equal.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"stokes_drag_coefficient":                    StokesDragCoefficient[float64],
		"oseen_drag_coefficient":                     OseenDragCoefficient[float64],
		"schiller_naumann_drag_coefficient":          SchillerNaumannDragCoefficient[float64],
		"clift_gauvin_drag_coefficient":              CliftGauvinDragCoefficient[float64],
		"haider_levenspiel_drag_coefficient":         HaiderLevenspielDragCoefficient[float64],
		"morrison_drag_coefficient":                  MorrisonDragCoefficient[float64],
		"almedeij_drag_coefficient":                  AlmedeijDragCoefficient[float64],
		"ceylan_drag_coefficient":                    CeylanDragCoefficient[float64],
		"hadamard_rybczynski_factor":                 HadamardRybczynskiFactor[float64],
		"hadamard_rybczynski_drag_coefficient":       HadamardRybczynskiDragCoefficient[float64],
		"hadamard_rybczynski_terminal_velocity":      HadamardRybczynskiTerminalVelocity[float64],
		"haider_levenspiel_shape_drag_coefficient":   HaiderLevenspielShapeDragCoefficient[float64],
		"ganser_drag_coefficient":                    GanserDragCoefficient[float64],
		"holzer_sommerfeld_drag_coefficient":         HolzerSommerfeldDragCoefficient[float64],
		"tran_cong_drag_coefficient":                 TranCongDragCoefficient[float64],
		"cheng_drag_coefficient":                     ChengDragCoefficient[float64],
		"khan_richardson_drag_coefficient":           KhanRichardsonDragCoefficient[float64],
		"swamee_ojha_drag_coefficient":               SwameeOjhaDragCoefficient[float64],
		"rouse_drag_coefficient":                     RouseDragCoefficient[float64],
		"engelund_hansen_drag_coefficient":           EngelundHansenDragCoefficient[float64],
		"graf_drag_coefficient":                      GrafDragCoefficient[float64],
		"mikhailov_freire_drag_coefficient":          MikhailovFreireDragCoefficient[float64],
		"wen_yu_voidage_inertial":                    WenYuVoidageInertial[float64],
		"wen_yu_voidage_viscous":                     WenYuVoidageViscous[float64],
		"fluidized_bed_pressure_drop":                FluidizedBedPressureDrop[float64],
		"bed_height_at_voidage":                      BedHeightAtVoidage[float64],
		"ergun_minimum_fluidization_reynolds":        ErgunMinimumFluidizationReynolds[float64],
		"wen_yu_minimum_fluidization_reynolds":       WenYuMinimumFluidizationReynolds[float64],
		"chitester_minimum_fluidization_reynolds":    ChitesterMinimumFluidizationReynolds[float64],
		"grace_minimum_fluidization_reynolds":        GraceMinimumFluidizationReynolds[float64],
		"richardson_minimum_fluidization_reynolds":   RichardsonMinimumFluidizationReynolds[float64],
		"saxena_vogel_minimum_fluidization_reynolds": SaxenaVogelMinimumFluidizationReynolds[float64],
		"babu_minimum_fluidization_reynolds":         BabuMinimumFluidizationReynolds[float64],
		"thonglimp_minimum_fluidization_reynolds":    ThonglimpMinimumFluidizationReynolds[float64],
		"richardson_zaki_exponent":                   RichardsonZakiExponent[float64],
		"garside_al_dibouni_exponent":                GarsideAlDibouniExponent[float64],
		"rowe_exponent":                              RoweExponent[float64],
		"hindered_settling_velocity":                 HinderedSettlingVelocity[float64],
		"expanded_bed_voidage":                       ExpandedBedVoidage[float64],
		"francis_wall_factor":                        FrancisWallFactor[float64],
		"haberman_sayre_wall_factor":                 HabermanSayreWallFactor[float64],
		"munroe_wall_factor":                         MunroeWallFactor[float64],
		"di_felice_wall_factor":                      DiFeliceWallFactor[float64],
		"drag_coefficient":                           DragCoefficient[float64],
		"settling_velocity":                          SettlingVelocity[float64],
		"particle_reynolds_number":                   ParticleReynoldsNumber[float64],
		"packed_bed_reynolds_number":                 PackedBedReynoldsNumber[float64],
		"archimedes_number":                          ArchimedesNumber[float64],
		"dimensionless_diameter":                     DimensionlessDiameter[float64],
		"dimensionless_velocity":                     DimensionlessVelocity[float64],
		"stokes_number":                              StokesNumber[float64],
		"ferguson_church_dimensionless_velocity":     FergusonChurchDimensionlessVelocity[float64],
		"ergun_pressure_gradient":                    ErgunPressureGradient[float64],
		"kta_pressure_gradient":                      KtaPressureGradient[float64],
		"kozeny_carman_pressure_gradient":            KozenyCarmanPressureGradient[float64],
		"ergun_superficial_velocity":                 ErgunSuperficialVelocity[float64],
		"terminal_reynolds_number":                   TerminalReynoldsNumber[float64],
		"terminal_velocity":                          TerminalVelocity[float64],
		"stokes_terminal_velocity":                   StokesTerminalVelocity[float64],
		"stokes_relaxation_time":                     StokesRelaxationTime[float64],
		"stokes_transient_velocity":                  StokesTransientVelocity[float64],
		"stokes_transient_distance":                  StokesTransientDistance[float64],
	}
	require(t, len(ports) == 62, len(ports))
	found := make(map[string]bool)
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range strings.Fields("drag_basic drag_curve drag_shape drag_simple fluidization hindered law numbers packed_bed terminal transient") {
		data, e := os.ReadFile(filepath.Clean("../src/" + module + ".rs"))
		require(t, e == nil, e)
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			found[name] = true
			require(t, ports[name] != nil, "missing Go port", name)
		}
	}
	for name := range ports {
		require(t, found[name], "missing Rust function", name)
	}
}
