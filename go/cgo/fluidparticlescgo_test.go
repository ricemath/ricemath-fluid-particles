//go:build cgo

package fluidparticlescgo

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	fp "github.com/ricemath/ricemath-fluid-particles-rust/go"
	"github.com/ricemath/ricemath-fluid-particles-rust/go/internal/fixture"
)

func functions(f32 bool) map[string][2]any {
	if f32 {
		return map[string][2]any{
			"particle_reynolds_number":                 {fp.ParticleReynoldsNumber[float32], ParticleReynoldsNumberF32},
			"packed_bed_reynolds_number":               {fp.PackedBedReynoldsNumber[float32], PackedBedReynoldsNumberF32},
			"archimedes_number":                        {fp.ArchimedesNumber[float32], ArchimedesNumberF32},
			"stokes_drag_coefficient":                  {fp.StokesDragCoefficient[float32], StokesDragCoefficientF32},
			"oseen_drag_coefficient":                   {fp.OseenDragCoefficient[float32], OseenDragCoefficientF32},
			"schiller_naumann_drag_coefficient":        {fp.SchillerNaumannDragCoefficient[float32], SchillerNaumannDragCoefficientF32},
			"clift_gauvin_drag_coefficient":            {fp.CliftGauvinDragCoefficient[float32], CliftGauvinDragCoefficientF32},
			"haider_levenspiel_drag_coefficient":       {fp.HaiderLevenspielDragCoefficient[float32], HaiderLevenspielDragCoefficientF32},
			"morrison_drag_coefficient":                {fp.MorrisonDragCoefficient[float32], MorrisonDragCoefficientF32},
			"cheng_drag_coefficient":                   {fp.ChengDragCoefficient[float32], ChengDragCoefficientF32},
			"khan_richardson_drag_coefficient":         {fp.KhanRichardsonDragCoefficient[float32], KhanRichardsonDragCoefficientF32},
			"swamee_ojha_drag_coefficient":             {fp.SwameeOjhaDragCoefficient[float32], SwameeOjhaDragCoefficientF32},
			"rouse_drag_coefficient":                   {fp.RouseDragCoefficient[float32], RouseDragCoefficientF32},
			"haider_levenspiel_shape_drag_coefficient": {fp.HaiderLevenspielShapeDragCoefficient[float32], HaiderLevenspielShapeDragCoefficientF32},
			"ganser_drag_coefficient":                  {fp.GanserDragCoefficient[float32], GanserDragCoefficientF32},
			"ergun_minimum_fluidization_reynolds":      {fp.ErgunMinimumFluidizationReynolds[float32], ErgunMinimumFluidizationReynoldsF32},
			"wen_yu_minimum_fluidization_reynolds":     {fp.WenYuMinimumFluidizationReynolds[float32], WenYuMinimumFluidizationReynoldsF32},
			"chitester_minimum_fluidization_reynolds":  {fp.ChitesterMinimumFluidizationReynolds[float32], ChitesterMinimumFluidizationReynoldsF32},
			"grace_minimum_fluidization_reynolds":      {fp.GraceMinimumFluidizationReynolds[float32], GraceMinimumFluidizationReynoldsF32},
			"richardson_zaki_exponent":                 {fp.RichardsonZakiExponent[float32], RichardsonZakiExponentF32},
			"garside_al_dibouni_exponent":              {fp.GarsideAlDibouniExponent[float32], GarsideAlDibouniExponentF32},
			"rowe_exponent":                            {fp.RoweExponent[float32], RoweExponentF32},
			"hindered_settling_velocity":               {fp.HinderedSettlingVelocity[float32], HinderedSettlingVelocityF32},
			"expanded_bed_voidage":                     {fp.ExpandedBedVoidage[float32], ExpandedBedVoidageF32},
			"ergun_pressure_gradient":                  {fp.ErgunPressureGradient[float32], ErgunPressureGradientF32},
			"kta_pressure_gradient":                    {fp.KtaPressureGradient[float32], KtaPressureGradientF32},
			"kozeny_carman_pressure_gradient":          {fp.KozenyCarmanPressureGradient[float32], KozenyCarmanPressureGradientF32},
			"ergun_superficial_velocity":               {fp.ErgunSuperficialVelocity[float32], ErgunSuperficialVelocityF32},
			"stokes_relaxation_time":                   {fp.StokesRelaxationTime[float32], StokesRelaxationTimeF32},
			"stokes_transient_velocity":                {fp.StokesTransientVelocity[float32], StokesTransientVelocityF32},
			"stokes_transient_distance":                {fp.StokesTransientDistance[float32], StokesTransientDistanceF32},
			"stokes_terminal_velocity":                 {fp.StokesTerminalVelocity[float32], StokesTerminalVelocityF32},
		}
	}
	return map[string][2]any{
		"particle_reynolds_number":                 {fp.ParticleReynoldsNumber[float64], ParticleReynoldsNumber},
		"packed_bed_reynolds_number":               {fp.PackedBedReynoldsNumber[float64], PackedBedReynoldsNumber},
		"archimedes_number":                        {fp.ArchimedesNumber[float64], ArchimedesNumber},
		"stokes_drag_coefficient":                  {fp.StokesDragCoefficient[float64], StokesDragCoefficient},
		"oseen_drag_coefficient":                   {fp.OseenDragCoefficient[float64], OseenDragCoefficient},
		"schiller_naumann_drag_coefficient":        {fp.SchillerNaumannDragCoefficient[float64], SchillerNaumannDragCoefficient},
		"clift_gauvin_drag_coefficient":            {fp.CliftGauvinDragCoefficient[float64], CliftGauvinDragCoefficient},
		"haider_levenspiel_drag_coefficient":       {fp.HaiderLevenspielDragCoefficient[float64], HaiderLevenspielDragCoefficient},
		"morrison_drag_coefficient":                {fp.MorrisonDragCoefficient[float64], MorrisonDragCoefficient},
		"cheng_drag_coefficient":                   {fp.ChengDragCoefficient[float64], ChengDragCoefficient},
		"khan_richardson_drag_coefficient":         {fp.KhanRichardsonDragCoefficient[float64], KhanRichardsonDragCoefficient},
		"swamee_ojha_drag_coefficient":             {fp.SwameeOjhaDragCoefficient[float64], SwameeOjhaDragCoefficient},
		"rouse_drag_coefficient":                   {fp.RouseDragCoefficient[float64], RouseDragCoefficient},
		"haider_levenspiel_shape_drag_coefficient": {fp.HaiderLevenspielShapeDragCoefficient[float64], HaiderLevenspielShapeDragCoefficient},
		"ganser_drag_coefficient":                  {fp.GanserDragCoefficient[float64], GanserDragCoefficient},
		"ergun_minimum_fluidization_reynolds":      {fp.ErgunMinimumFluidizationReynolds[float64], ErgunMinimumFluidizationReynolds},
		"wen_yu_minimum_fluidization_reynolds":     {fp.WenYuMinimumFluidizationReynolds[float64], WenYuMinimumFluidizationReynolds},
		"chitester_minimum_fluidization_reynolds":  {fp.ChitesterMinimumFluidizationReynolds[float64], ChitesterMinimumFluidizationReynolds},
		"grace_minimum_fluidization_reynolds":      {fp.GraceMinimumFluidizationReynolds[float64], GraceMinimumFluidizationReynolds},
		"richardson_zaki_exponent":                 {fp.RichardsonZakiExponent[float64], RichardsonZakiExponent},
		"garside_al_dibouni_exponent":              {fp.GarsideAlDibouniExponent[float64], GarsideAlDibouniExponent},
		"rowe_exponent":                            {fp.RoweExponent[float64], RoweExponent},
		"hindered_settling_velocity":               {fp.HinderedSettlingVelocity[float64], HinderedSettlingVelocity},
		"expanded_bed_voidage":                     {fp.ExpandedBedVoidage[float64], ExpandedBedVoidage},
		"ergun_pressure_gradient":                  {fp.ErgunPressureGradient[float64], ErgunPressureGradient},
		"kta_pressure_gradient":                    {fp.KtaPressureGradient[float64], KtaPressureGradient},
		"kozeny_carman_pressure_gradient":          {fp.KozenyCarmanPressureGradient[float64], KozenyCarmanPressureGradient},
		"ergun_superficial_velocity":               {fp.ErgunSuperficialVelocity[float64], ErgunSuperficialVelocity},
		"stokes_relaxation_time":                   {fp.StokesRelaxationTime[float64], StokesRelaxationTime},
		"stokes_transient_velocity":                {fp.StokesTransientVelocity[float64], StokesTransientVelocity},
		"stokes_transient_distance":                {fp.StokesTransientDistance[float64], StokesTransientDistance},
		"stokes_terminal_velocity":                 {fp.StokesTerminalVelocity[float64], StokesTerminalVelocity},
	}
}

func number(s string) float64 {
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		panic(err)
	}
	return v
}

func errorKind(err error) string {
	if err == nil {
		return "-"
	}
	var invalid *fp.InvalidInputError
	var outside *fp.OutOfRangeError
	switch {
	case errors.As(err, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.As(err, &outside):
		return "OutOfRange:" + outside.Name
	case errors.Is(err, fp.ErrNoValue):
		return "NoValue"
	case errors.Is(err, fp.ErrNoConvergence):
		return "NoConvergence"
	default:
		return err.Error()
	}
}

func invoke[T fp.Float](f any, a []T) (T, error) {
	in := make([]reflect.Value, len(a))
	for i, v := range a {
		in[i] = reflect.ValueOf(v)
	}
	out := reflect.ValueOf(f).Call(in)
	v := out[0].Interface().(T)
	if out[1].IsNil() {
		return v, nil
	}
	return v, out[1].Interface().(error)
}

func selected[T fp.Float](variant string) fp.DragLaw[T] {
	name, shape, _ := strings.Cut(variant, "/")
	names := strings.Fields("stokes oseen schiller_naumann clift_gauvin haider_levenspiel morrison cheng khan_richardson swamee_ojha rouse")
	for i, n := range names {
		if n == name {
			return fp.DragLaw[T]{Kind: fp.DragLawKind(i)}
		}
	}
	kind := fp.DragLawGanser
	if name == "haider_levenspiel_shape" {
		kind = fp.DragLawHaiderLevenspielShape
	}
	return fp.DragLaw[T]{Kind: kind, Sphericity: T(number(shape))}
}

func special[T fp.Float](name, variant string, a []T, native bool) (T, error) {
	law := selected[T](variant)
	drag := func(re T) (T, error) { return fp.DragCoefficient(law, re) }
	if !native {
		switch name {
		case "drag_coefficient":
			return fp.DragCoefficient(law, a[0])
		case "settling_velocity":
			return fp.SettlingVelocity(law, a[0], a[1], a[2], a[3], a[4])
		case "terminal_reynolds_number":
			return fp.TerminalReynoldsNumber(a[0], law.ReMax(), drag)
		default:
			return fp.TerminalVelocity(a[0], a[1], a[2], a[3], a[4], law.ReMax(), drag)
		}
	}
	var f any
	switch name {
	case "drag_coefficient":
		f = DragCoefficient
		if reflect.TypeFor[T]().Kind() == reflect.Float32 {
			f = DragCoefficientF32
		}
	case "settling_velocity":
		f = SettlingVelocity
		if reflect.TypeFor[T]().Kind() == reflect.Float32 {
			f = SettlingVelocityF32
		}
	case "terminal_reynolds_number":
		f = TerminalReynoldsNumber
		if reflect.TypeFor[T]().Kind() == reflect.Float32 {
			f = TerminalReynoldsNumberF32
		}
	default:
		f = TerminalVelocity
		if reflect.TypeFor[T]().Kind() == reflect.Float32 {
			f = TerminalVelocityF32
		}
	}
	in := make([]reflect.Value, 0, 7)
	if name == "drag_coefficient" || name == "settling_velocity" {
		in = append(in, reflect.ValueOf(law))
	}
	for _, v := range a {
		in = append(in, reflect.ValueOf(v))
	}
	if strings.HasPrefix(name, "terminal_") {
		in = append(in, reflect.ValueOf(law.ReMax()), reflect.ValueOf(drag))
	}
	out := reflect.ValueOf(f).Call(in)
	if out[1].IsNil() {
		return out[0].Interface().(T), nil
	}
	return out[0].Interface().(T), out[1].Interface().(error)
}

func agreement[T fp.Float](t *testing.T, suffix string, epsilon float64) {
	t.Helper()
	table, err := fixture.Read("../../tests/fixtures/values" + suffix + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	funcs := functions(suffix != "")
	counts := make(map[string]int)
	equal, values := 0, 0
	for _, row := range table.Rows {
		field := func(s string) string { return row[table.Col(s)] }
		name := field("function")
		a := make([]T, 0, 5)
		for _, c := range []string{"a1", "a2", "a3", "a4", "a5"} {
			if field(c) != "-" {
				a = append(a, T(number(field(c))))
			}
		}
		var y, z T
		var ey, ez error
		if fs, ok := funcs[name]; ok {
			y, ey = invoke[T](fs[0], a)
			z, ez = invoke[T](fs[1], a)
		} else {
			y, ey = special(name, field("variant"), a, false)
			z, ez = special(name, field("variant"), a, true)
		}
		counts[name]++
		want := field("error")
		if errorKind(ey) != want || errorKind(ez) != want {
			t.Errorf("%s %v: expected %s, Go %v, cgo %v", name, a, want, ey, ez)
			continue
		}
		if want != "-" {
			continue
		}
		oracle, bound := number(field("o")), number(field("k"))*epsilon*number(field("scale"))
		if !(math.Abs(float64(y)-oracle) <= bound && math.Abs(float64(z)-oracle) <= bound && math.Abs(float64(y)-float64(z)) <= 2*bound) {
			t.Errorf("%s %v: Go %g cgo %g oracle %g bound %g", name, a, y, z, oracle, bound)
		}
		values++
		if math.Float64bits(float64(y)) == math.Float64bits(float64(z)) {
			equal++
		}
	}
	if len(counts) != 36 {
		t.Errorf("covered %d functions, want 36", len(counts))
	}
	t.Logf("%s: %d/%d value rows have equal bits", suffix, equal, values)
}

func TestFixtureAgreement(t *testing.T) {
	t.Run("float64", func(t *testing.T) { agreement[float64](t, "", 0x1p-52) })
	t.Run("float32", func(t *testing.T) { agreement[float32](t, "_f32", 0x1p-23) })
}

func TestConcurrentDetails(t *testing.T) {
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 50 {
				re := float64(i+1) / 10
				if i%2 == 0 {
					re = -re
				}
				y, ey := fp.StokesDragCoefficient(re)
				z, ez := StokesDragCoefficient(re)
				if y != z || errorKind(ey) != errorKind(ez) {
					t.Errorf("re %g: %g %v / %g %v", re, y, ey, z, ez)
				}
			}
		}()
	}
	wg.Wait()
}

func TestCallbackRecovery(t *testing.T) {
	token := &struct{}{}
	for _, f := range []func(){
		func() { _, _ = TerminalReynoldsNumber(1, 1, func(float64) (float64, error) { panic(token) }) },
		func() { _, _ = TerminalReynoldsNumberF32(1, 1, func(float32) (float32, error) { panic(token) }) },
	} {
		func() {
			defer func() {
				if recover() != token {
					t.Error("callback panic was not preserved")
				}
			}()
			f()
		}()
	}
	callbackErr := errors.New("callback error")
	_, err := TerminalReynoldsNumber(1, 1, func(float64) (float64, error) { return 0, callbackErr })
	if !errors.Is(err, callbackErr) {
		t.Fatalf("lost callback error: %v", err)
	}
}

func benchmark(b *testing.B, name string, native bool) {
	b.Helper()
	table, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, row := range table.Rows {
		if row[table.Col("function")] != name || row[table.Col("error")] != "-" {
			continue
		}
		re := number(row[table.Col("a1")])
		f := fp.StokesDragCoefficient[float64]
		if native {
			f = StokesDragCoefficient
		}
		if name == "drag_coefficient" {
			law := selected[float64](row[table.Col("variant")])
			f = func(re float64) (float64, error) { return fp.DragCoefficient(law, re) }
			if native {
				f = func(re float64) (float64, error) { return DragCoefficient(law, re) }
			}
		}
		b.ResetTimer()
		for range b.N {
			if _, err := f(re); err != nil {
				b.Fatal(err)
			}
		}
		return
	}
	b.Fatal(fmt.Sprintf("no good fixture row for %s", name))
}

func BenchmarkStokesDragCoefficientGo(b *testing.B) { benchmark(b, "stokes_drag_coefficient", false) }

func BenchmarkStokesDragCoefficientCgo(b *testing.B) { benchmark(b, "stokes_drag_coefficient", true) }
func BenchmarkDragCoefficientGo(b *testing.B)        { benchmark(b, "drag_coefficient", false) }
func BenchmarkDragCoefficientCgo(b *testing.B)       { benchmark(b, "drag_coefficient", true) }
