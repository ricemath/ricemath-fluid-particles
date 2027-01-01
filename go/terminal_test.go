package fluidparticles

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"testing"
)

func terminalReplay[T Float](t *testing.T) {
	for i, name := range []string{"terminal_reynolds_number", "terminal_velocity", "stokes_terminal_velocity"} {
		r := replay(t, replayData[T](t, name), name, func(v string, a []T) (T, error) {
			if i == 2 {
				return StokesTerminalVelocity(a[0], a[1], a[2], a[3], a[4])
			}
			drag, top := seedDrag[T](v)
			if i == 0 {
				return TerminalReynoldsNumber(a[0], top, drag)
			}
			return TerminalVelocity(a[0], a[1], a[2], a[3], a[4], top, drag)
		})
		want := [][2]int{{51, 16}, {71, 34}, {37, 27}}[i]
		require(t, r.rows == want[0] && r.errorRows == want[1], name, r)
		t.Logf("%s f32=%v: %+v", name, is32[T](), r)
	}
}

// Given generated rows, when both precisions replay, then O, X, P and named errors pass.
func TestTerminalReynoldsNumberTerminalVelocityStokesTerminalVelocityReplayAndInputErrors(t *testing.T) {
	terminalReplay[float64](t)
	terminalReplay[float32](t)
	terminalInputRules[float64](t)
	terminalInputRules[float32](t)
}

func terminalInputRules[T Float](t *testing.T) {
	calls := 0
	sentinel := &NoConvergenceError{"x"}
	drag := func(_ T) (T, error) { calls++; return 0, sentinel }
	for i, name := range []string{"ar", "re_max"} {
		for _, bad := range []float64{-1, math.NaN(), math.Inf(1)} {
			a := []T{0, 1}
			a[i] = T(bad)
			_, err := TerminalReynoldsNumber(a[0], a[1], drag)
			require(t, isError("InvalidInput:"+name, err), name, bad, err)
		}
	}
	require(t, calls == 0, calls)
	zero, err := TerminalReynoldsNumber(T(0), T(1), drag)
	require(t, err == nil && zero == 0 && calls == 0, err, calls)
	_, err = TerminalReynoldsNumber(T(1), T(1), drag)
	require(t, errors.Is(err, sentinel) && calls == 1, err, calls)
}

// exhaust gives Cd Re^2 = 2 > 4 Ar / 3 for Ar = 1 at every Re, so no lower bracket exists and the
// halving loop runs until the bracket leaves the type: genuine exhaustion, not a callback error.
func exhaust[T Float]() func(T) (T, error) {
	return func(re T) (T, error) { return 2 / (re * re), nil }
}

func exhaustion[T Float](t *testing.T) {
	_, e1 := TerminalReynoldsNumber(T(1), T(1), exhaust[T]())
	_, e2 := TerminalVelocity(T(0.01), T(2), T(1), T(1), T(1), T(1), exhaust[T]())
	for _, err := range []error{e1, e2} {
		require(t, errors.Is(err, ErrNoValue) && !errors.Is(err, ErrNoConvergence), err)
	}
	re, err := TerminalReynoldsNumber(T(9), T(1), StokesDragCoefficient[T])
	require(t, err == nil && re == T(0.5), re, err)
	_, err = TerminalReynoldsNumber(T(math.MaxFloat32), T(1), StokesDragCoefficient[T])
	require(t, err != nil, err)
}

// Given a drag law with no lower bracket, when both inverse APIs exhaust their iteration, then
// the error is NoValue (the core kind) and the next good call returns a value with no error.
func TestInverseIterationExhaustion(t *testing.T) {
	exhaustion[float64](t)
	exhaustion[float32](t)
}

func pureFunctions() map[string][2]any {
	return map[string][2]any{
		"almedeij_drag_coefficient":                  {AlmedeijDragCoefficient[float64], AlmedeijDragCoefficient[float32]},
		"babu_minimum_fluidization_reynolds":         {BabuMinimumFluidizationReynolds[float64], BabuMinimumFluidizationReynolds[float32]},
		"bed_height_at_voidage":                      {BedHeightAtVoidage[float64], BedHeightAtVoidage[float32]},
		"ceylan_drag_coefficient":                    {CeylanDragCoefficient[float64], CeylanDragCoefficient[float32]},
		"di_felice_wall_factor":                      {DiFeliceWallFactor[float64], DiFeliceWallFactor[float32]},
		"dimensionless_diameter":                     {DimensionlessDiameter[float64], DimensionlessDiameter[float32]},
		"dimensionless_velocity":                     {DimensionlessVelocity[float64], DimensionlessVelocity[float32]},
		"engelund_hansen_drag_coefficient":           {EngelundHansenDragCoefficient[float64], EngelundHansenDragCoefficient[float32]},
		"ferguson_church_dimensionless_velocity":     {FergusonChurchDimensionlessVelocity[float64], FergusonChurchDimensionlessVelocity[float32]},
		"fluidized_bed_pressure_drop":                {FluidizedBedPressureDrop[float64], FluidizedBedPressureDrop[float32]},
		"francis_wall_factor":                        {FrancisWallFactor[float64], FrancisWallFactor[float32]},
		"graf_drag_coefficient":                      {GrafDragCoefficient[float64], GrafDragCoefficient[float32]},
		"haberman_sayre_wall_factor":                 {HabermanSayreWallFactor[float64], HabermanSayreWallFactor[float32]},
		"hadamard_rybczynski_drag_coefficient":       {HadamardRybczynskiDragCoefficient[float64], HadamardRybczynskiDragCoefficient[float32]},
		"hadamard_rybczynski_factor":                 {HadamardRybczynskiFactor[float64], HadamardRybczynskiFactor[float32]},
		"hadamard_rybczynski_terminal_velocity":      {HadamardRybczynskiTerminalVelocity[float64], HadamardRybczynskiTerminalVelocity[float32]},
		"holzer_sommerfeld_drag_coefficient":         {HolzerSommerfeldDragCoefficient[float64], HolzerSommerfeldDragCoefficient[float32]},
		"mikhailov_freire_drag_coefficient":          {MikhailovFreireDragCoefficient[float64], MikhailovFreireDragCoefficient[float32]},
		"munroe_wall_factor":                         {MunroeWallFactor[float64], MunroeWallFactor[float32]},
		"richardson_minimum_fluidization_reynolds":   {RichardsonMinimumFluidizationReynolds[float64], RichardsonMinimumFluidizationReynolds[float32]},
		"saxena_vogel_minimum_fluidization_reynolds": {SaxenaVogelMinimumFluidizationReynolds[float64], SaxenaVogelMinimumFluidizationReynolds[float32]},
		"stokes_number":                              {StokesNumber[float64], StokesNumber[float32]},
		"thonglimp_minimum_fluidization_reynolds":    {ThonglimpMinimumFluidizationReynolds[float64], ThonglimpMinimumFluidizationReynolds[float32]},
		"tran_cong_drag_coefficient":                 {TranCongDragCoefficient[float64], TranCongDragCoefficient[float32]},
		"wen_yu_voidage_inertial":                    {WenYuVoidageInertial[float64], WenYuVoidageInertial[float32]},
		"wen_yu_voidage_viscous":                     {WenYuVoidageViscous[float64], WenYuVoidageViscous[float32]},
		"particle_reynolds_number":                   {ParticleReynoldsNumber[float64], ParticleReynoldsNumber[float32]},
		"packed_bed_reynolds_number":                 {PackedBedReynoldsNumber[float64], PackedBedReynoldsNumber[float32]},
		"archimedes_number":                          {ArchimedesNumber[float64], ArchimedesNumber[float32]},
		"stokes_drag_coefficient":                    {StokesDragCoefficient[float64], StokesDragCoefficient[float32]},
		"oseen_drag_coefficient":                     {OseenDragCoefficient[float64], OseenDragCoefficient[float32]},
		"schiller_naumann_drag_coefficient":          {SchillerNaumannDragCoefficient[float64], SchillerNaumannDragCoefficient[float32]},
		"clift_gauvin_drag_coefficient":              {CliftGauvinDragCoefficient[float64], CliftGauvinDragCoefficient[float32]},
		"haider_levenspiel_drag_coefficient":         {HaiderLevenspielDragCoefficient[float64], HaiderLevenspielDragCoefficient[float32]},
		"morrison_drag_coefficient":                  {MorrisonDragCoefficient[float64], MorrisonDragCoefficient[float32]},
		"cheng_drag_coefficient":                     {ChengDragCoefficient[float64], ChengDragCoefficient[float32]},
		"khan_richardson_drag_coefficient":           {KhanRichardsonDragCoefficient[float64], KhanRichardsonDragCoefficient[float32]},
		"swamee_ojha_drag_coefficient":               {SwameeOjhaDragCoefficient[float64], SwameeOjhaDragCoefficient[float32]},
		"rouse_drag_coefficient":                     {RouseDragCoefficient[float64], RouseDragCoefficient[float32]},
		"haider_levenspiel_shape_drag_coefficient":   {HaiderLevenspielShapeDragCoefficient[float64], HaiderLevenspielShapeDragCoefficient[float32]},
		"ganser_drag_coefficient":                    {GanserDragCoefficient[float64], GanserDragCoefficient[float32]},
		"ergun_minimum_fluidization_reynolds":        {ErgunMinimumFluidizationReynolds[float64], ErgunMinimumFluidizationReynolds[float32]},
		"wen_yu_minimum_fluidization_reynolds":       {WenYuMinimumFluidizationReynolds[float64], WenYuMinimumFluidizationReynolds[float32]},
		"chitester_minimum_fluidization_reynolds":    {ChitesterMinimumFluidizationReynolds[float64], ChitesterMinimumFluidizationReynolds[float32]},
		"grace_minimum_fluidization_reynolds":        {GraceMinimumFluidizationReynolds[float64], GraceMinimumFluidizationReynolds[float32]},
		"richardson_zaki_exponent":                   {RichardsonZakiExponent[float64], RichardsonZakiExponent[float32]},
		"garside_al_dibouni_exponent":                {GarsideAlDibouniExponent[float64], GarsideAlDibouniExponent[float32]},
		"rowe_exponent":                              {RoweExponent[float64], RoweExponent[float32]},
		"hindered_settling_velocity":                 {HinderedSettlingVelocity[float64], HinderedSettlingVelocity[float32]},
		"expanded_bed_voidage":                       {ExpandedBedVoidage[float64], ExpandedBedVoidage[float32]},
		"ergun_pressure_gradient":                    {ErgunPressureGradient[float64], ErgunPressureGradient[float32]},
		"kta_pressure_gradient":                      {KtaPressureGradient[float64], KtaPressureGradient[float32]},
		"kozeny_carman_pressure_gradient":            {KozenyCarmanPressureGradient[float64], KozenyCarmanPressureGradient[float32]},
		"ergun_superficial_velocity":                 {ErgunSuperficialVelocity[float64], ErgunSuperficialVelocity[float32]},
		"stokes_relaxation_time":                     {StokesRelaxationTime[float64], StokesRelaxationTime[float32]},
		"stokes_transient_velocity":                  {StokesTransientVelocity[float64], StokesTransientVelocity[float32]},
		"stokes_transient_distance":                  {StokesTransientDistance[float64], StokesTransientDistance[float32]},
		"stokes_terminal_velocity":                   {StokesTerminalVelocity[float64], StokesTerminalVelocity[float32]},
		"drag_coefficient":                           {DragCoefficient[float64], DragCoefficient[float32]},
		"settling_velocity":                          {SettlingVelocity[float64], SettlingVelocity[float32]},
		"terminal_reynolds_number":                   {TerminalReynoldsNumber[float64], TerminalReynoldsNumber[float32]},
		"terminal_velocity":                          {TerminalVelocity[float64], TerminalVelocity[float32]},
	}
}

func pureEvaluate[T Float](f any, name string, a []T) (T, error) {
	in := make([]reflect.Value, 0, 8)
	law := DragLaw[T]{Kind: DragLawKind(0)} // the "stokes" variant of the fresh rows
	if name == "drag_coefficient" || name == "settling_velocity" {
		in = append(in, reflect.ValueOf(law))
	}
	for _, v := range a {
		in = append(in, reflect.ValueOf(v))
	}
	if strings.HasPrefix(name, "terminal_") {
		drag := func(re T) (T, error) { return DragCoefficient(law, re) }
		in = append(in, reflect.ValueOf(law.ReMax()), reflect.ValueOf(drag))
	}
	out := reflect.ValueOf(f).Call(in)
	value, ok := out[0].Interface().(T)
	if !ok {
		panic("result 0 is not of the float type")
	}
	if out[1].IsNil() {
		return value, nil
	}
	failure, ok := out[1].Interface().(error)
	if !ok {
		panic("result 1 is not an error")
	}
	return value, failure
}

func pureFresh[T Float](t *testing.T, precision string, index int, epsilon float64) {
	data, err := repoFile(t, "tests/sverif/generated/fresh_points.tsv"), error(nil)
	require(t, err == nil, err)
	seen := map[string]bool{}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n")[2:] {
		cells := strings.Split(line, "\t")
		fs, ok := pureFunctions()[cells[1]]
		if !ok || cells[0] != precision {
			continue // a function absent from pure Go is reported by the inventory count below
		}
		args := make([]T, 0, 6)
		for _, v := range cells[2:8] {
			if v != "-" {
				f, parseErr := strconv.ParseFloat(v, 64)
				require(t, parseErr == nil, line, parseErr)
				args = append(args, T(f))
			}
		}
		got, callErr := pureEvaluate[T](fs[index], cells[1], args)
		var nums [4]float64
		for j := range nums {
			var parseErr error
			if cells[8+j] == "-" {
				continue // an absent value reads as zero
			}
			nums[j], parseErr = strconv.ParseFloat(cells[8+j], 64)
			require(t, parseErr == nil, line, parseErr)
		}
		o, scale, k, x := nums[0], nums[1], nums[2], nums[3]
		bound := scale * k * epsilon
		g := float64(got)
		require(t, callErr == nil && math.Abs(g-o) <= bound && math.Abs(g-x) <= bound+math.Abs(o-x), line, g, callErr)
		seen[cells[1]] = true
	}
	require(t, len(pureFunctions()) == 62 && len(seen) == len(pureFunctions()), "covered", len(seen), "of", len(pureFunctions()))
}

// Given the fresh O/X points, when every present pure Go function and type replays, then each
// value is within the row bound of O and of X.
func TestPureGoFreshPointsOX(t *testing.T) {
	pureFresh[float64](t, "f64", 0, 0x1p-52)
	pureFresh[float32](t, "f32", 1, 0x1p-23)
}
