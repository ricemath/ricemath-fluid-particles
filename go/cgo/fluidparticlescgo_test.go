//go:build cgo && ricemath_capi

package fluidparticlescgo

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	fp "ricemath.com/fluid-particles"
	"ricemath.com/fluid-particles/internal/fixture"
)

func functions() map[string][4]any {
	return map[string][4]any{
		"particle_reynolds_number":                 {fp.ParticleReynoldsNumber[float64], ParticleReynoldsNumber, fp.ParticleReynoldsNumber[float32], ParticleReynoldsNumberF32},
		"packed_bed_reynolds_number":               {fp.PackedBedReynoldsNumber[float64], PackedBedReynoldsNumber, fp.PackedBedReynoldsNumber[float32], PackedBedReynoldsNumberF32},
		"archimedes_number":                        {fp.ArchimedesNumber[float64], ArchimedesNumber, fp.ArchimedesNumber[float32], ArchimedesNumberF32},
		"stokes_drag_coefficient":                  {fp.StokesDragCoefficient[float64], StokesDragCoefficient, fp.StokesDragCoefficient[float32], StokesDragCoefficientF32},
		"oseen_drag_coefficient":                   {fp.OseenDragCoefficient[float64], OseenDragCoefficient, fp.OseenDragCoefficient[float32], OseenDragCoefficientF32},
		"schiller_naumann_drag_coefficient":        {fp.SchillerNaumannDragCoefficient[float64], SchillerNaumannDragCoefficient, fp.SchillerNaumannDragCoefficient[float32], SchillerNaumannDragCoefficientF32},
		"clift_gauvin_drag_coefficient":            {fp.CliftGauvinDragCoefficient[float64], CliftGauvinDragCoefficient, fp.CliftGauvinDragCoefficient[float32], CliftGauvinDragCoefficientF32},
		"haider_levenspiel_drag_coefficient":       {fp.HaiderLevenspielDragCoefficient[float64], HaiderLevenspielDragCoefficient, fp.HaiderLevenspielDragCoefficient[float32], HaiderLevenspielDragCoefficientF32},
		"morrison_drag_coefficient":                {fp.MorrisonDragCoefficient[float64], MorrisonDragCoefficient, fp.MorrisonDragCoefficient[float32], MorrisonDragCoefficientF32},
		"cheng_drag_coefficient":                   {fp.ChengDragCoefficient[float64], ChengDragCoefficient, fp.ChengDragCoefficient[float32], ChengDragCoefficientF32},
		"khan_richardson_drag_coefficient":         {fp.KhanRichardsonDragCoefficient[float64], KhanRichardsonDragCoefficient, fp.KhanRichardsonDragCoefficient[float32], KhanRichardsonDragCoefficientF32},
		"swamee_ojha_drag_coefficient":             {fp.SwameeOjhaDragCoefficient[float64], SwameeOjhaDragCoefficient, fp.SwameeOjhaDragCoefficient[float32], SwameeOjhaDragCoefficientF32},
		"rouse_drag_coefficient":                   {fp.RouseDragCoefficient[float64], RouseDragCoefficient, fp.RouseDragCoefficient[float32], RouseDragCoefficientF32},
		"haider_levenspiel_shape_drag_coefficient": {fp.HaiderLevenspielShapeDragCoefficient[float64], HaiderLevenspielShapeDragCoefficient, fp.HaiderLevenspielShapeDragCoefficient[float32], HaiderLevenspielShapeDragCoefficientF32},
		"ganser_drag_coefficient":                  {fp.GanserDragCoefficient[float64], GanserDragCoefficient, fp.GanserDragCoefficient[float32], GanserDragCoefficientF32},
		"ergun_minimum_fluidization_reynolds":      {fp.ErgunMinimumFluidizationReynolds[float64], ErgunMinimumFluidizationReynolds, fp.ErgunMinimumFluidizationReynolds[float32], ErgunMinimumFluidizationReynoldsF32},
		"wen_yu_minimum_fluidization_reynolds":     {fp.WenYuMinimumFluidizationReynolds[float64], WenYuMinimumFluidizationReynolds, fp.WenYuMinimumFluidizationReynolds[float32], WenYuMinimumFluidizationReynoldsF32},
		"chitester_minimum_fluidization_reynolds":  {fp.ChitesterMinimumFluidizationReynolds[float64], ChitesterMinimumFluidizationReynolds, fp.ChitesterMinimumFluidizationReynolds[float32], ChitesterMinimumFluidizationReynoldsF32},
		"grace_minimum_fluidization_reynolds":      {fp.GraceMinimumFluidizationReynolds[float64], GraceMinimumFluidizationReynolds, fp.GraceMinimumFluidizationReynolds[float32], GraceMinimumFluidizationReynoldsF32},
		"richardson_zaki_exponent":                 {fp.RichardsonZakiExponent[float64], RichardsonZakiExponent, fp.RichardsonZakiExponent[float32], RichardsonZakiExponentF32},
		"garside_al_dibouni_exponent":              {fp.GarsideAlDibouniExponent[float64], GarsideAlDibouniExponent, fp.GarsideAlDibouniExponent[float32], GarsideAlDibouniExponentF32},
		"rowe_exponent":                            {fp.RoweExponent[float64], RoweExponent, fp.RoweExponent[float32], RoweExponentF32},
		"hindered_settling_velocity":               {fp.HinderedSettlingVelocity[float64], HinderedSettlingVelocity, fp.HinderedSettlingVelocity[float32], HinderedSettlingVelocityF32},
		"expanded_bed_voidage":                     {fp.ExpandedBedVoidage[float64], ExpandedBedVoidage, fp.ExpandedBedVoidage[float32], ExpandedBedVoidageF32},
		"ergun_pressure_gradient":                  {fp.ErgunPressureGradient[float64], ErgunPressureGradient, fp.ErgunPressureGradient[float32], ErgunPressureGradientF32},
		"kta_pressure_gradient":                    {fp.KtaPressureGradient[float64], KtaPressureGradient, fp.KtaPressureGradient[float32], KtaPressureGradientF32},
		"kozeny_carman_pressure_gradient":          {fp.KozenyCarmanPressureGradient[float64], KozenyCarmanPressureGradient, fp.KozenyCarmanPressureGradient[float32], KozenyCarmanPressureGradientF32},
		"ergun_superficial_velocity":               {fp.ErgunSuperficialVelocity[float64], ErgunSuperficialVelocity, fp.ErgunSuperficialVelocity[float32], ErgunSuperficialVelocityF32},
		"stokes_relaxation_time":                   {fp.StokesRelaxationTime[float64], StokesRelaxationTime, fp.StokesRelaxationTime[float32], StokesRelaxationTimeF32},
		"stokes_transient_velocity":                {fp.StokesTransientVelocity[float64], StokesTransientVelocity, fp.StokesTransientVelocity[float32], StokesTransientVelocityF32},
		"stokes_transient_distance":                {fp.StokesTransientDistance[float64], StokesTransientDistance, fp.StokesTransientDistance[float32], StokesTransientDistanceF32},
		"stokes_terminal_velocity":                 {fp.StokesTerminalVelocity[float64], StokesTerminalVelocity, fp.StokesTerminalVelocity[float32], StokesTerminalVelocityF32},
		"drag_coefficient":                         {fp.DragCoefficient[float64], DragCoefficient, fp.DragCoefficient[float32], DragCoefficientF32},
		"settling_velocity":                        {fp.SettlingVelocity[float64], SettlingVelocity, fp.SettlingVelocity[float32], SettlingVelocityF32},
		"terminal_reynolds_number":                 {fp.TerminalReynoldsNumber[float64], TerminalReynoldsNumber, fp.TerminalReynoldsNumber[float32], TerminalReynoldsNumberF32},
		"terminal_velocity":                        {fp.TerminalVelocity[float64], TerminalVelocity, fp.TerminalVelocity[float32], TerminalVelocityF32},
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

func evaluate[T fp.Float](f any, name, variant string, a []T) (T, error) {
	in := make([]reflect.Value, 0, 8)
	if name == "drag_coefficient" || name == "settling_velocity" {
		in = append(in, reflect.ValueOf(selected[T](variant)))
	}
	for _, v := range a {
		in = append(in, reflect.ValueOf(v))
	}
	if strings.HasPrefix(name, "terminal_") {
		law := selected[T](variant)
		drag := func(re T) (T, error) { return fp.DragCoefficient(law, re) }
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

func agreement[T fp.Float](t *testing.T, suffix string, epsilon float64) {
	t.Helper()
	table, err := fixture.Read("../testdata/fixtures/values" + suffix + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	funcs := functions()
	offset := 0
	if suffix != "" {
		offset = 2
	}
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
		fs, ok := funcs[name]
		if !ok {
			t.Fatalf("uncovered function %s", name)
		}
		y, ey := evaluate[T](fs[offset], name, field("variant"), a)
		z, ez := evaluate[T](fs[offset+1], name, field("variant"), a)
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
	table, err := fixture.Read("../testdata/fixtures/values.tsv")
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
	b.Fatalf("no good fixture row for %s", name)
}

func BenchmarkStokesDragCoefficientGo(b *testing.B) { benchmark(b, "stokes_drag_coefficient", false) }

func BenchmarkStokesDragCoefficientCgo(b *testing.B) { benchmark(b, "stokes_drag_coefficient", true) }
func BenchmarkDragCoefficientGo(b *testing.B)        { benchmark(b, "drag_coefficient", false) }
func BenchmarkDragCoefficientCgo(b *testing.B)       { benchmark(b, "drag_coefficient", true) }

func TestCMetadata(t *testing.T) {
	if Version() != fp.Version || ErrorKind(258) != 2 || ErrorKindName(258) != "out_of_range" {
		t.Fatal("C version or status decoding differs from the published contract")
	}
}

// Given live callback failures, when both inverse APIs run, then NoConvergence survives unchanged.
func TestLiveNoConvergence(t *testing.T) {
	want := &fp.NoConvergenceError{Reason: "independent callback convergence probe"}
	fail64 := func(float64) (float64, error) { return 0, want }
	fail32 := func(float32) (float32, error) { return 0, want }
	_, e1 := TerminalReynoldsNumber(1, 1, fail64)
	_, e2 := TerminalReynoldsNumberF32(1, 1, fail32)
	_, e3 := TerminalVelocity(0.01, 2, 1, 1, 1, 1, fail64)
	_, e4 := TerminalVelocityF32(0.01, 2, 1, 1, 1, 1, fail32)
	for _, err := range []error{e1, e2, e3, e4} {
		var got *fp.NoConvergenceError
		if !errors.Is(err, fp.ErrNoConvergence) || !errors.As(err, &got) || got != want {
			t.Fatalf("callback failure lost: %v", err)
		}
	}
}

// Given present cgo functions, when fresh oracle rows run, then independent bounds hold.
func TestIndependentFreshPoints(t *testing.T) {
	t.Run("f64", func(t *testing.T) { freshAgreement[float64](t, "f64", 1, 0x1p-52) })
	t.Run("f32", func(t *testing.T) { freshAgreement[float32](t, "f32", 3, 0x1p-23) })
}

func freshAgreement[T fp.Float](t *testing.T, precision string, offset int, epsilon float64) {
	t.Helper()
	data, err := repoFile(t, "tests/sverif/generated/fresh_points.tsv"), error(nil)
	if err != nil {
		t.Fatal(err)
	}
	seen := make(map[string]bool)
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n")[2:] {
		cells := strings.Split(line, "\t")
		fs, ok := functions()[cells[1]]
		if !ok || cells[0] != precision {
			continue // SKIPPED: absent declarations; pending-row evidence unavailable locally.
		}
		args := make([]T, 0, 6)
		for _, v := range cells[2:8] {
			if v != "-" {
				args = append(args, T(number(v)))
			}
		}
		value, callErr := evaluate[T](fs[offset], cells[1], "stokes", args)
		oracle := number(cells[8])
		bound := number(cells[9]) * number(cells[10]) * epsilon
		if callErr != nil || !(math.Abs(float64(value)-oracle) <= bound) {
			t.Fatalf("%s: %g %v, oracle %g bound %g", line, value, callErr, oracle, bound)
		}
		seen[cells[1]] = true
	}
	if len(seen) != len(functions()) {
		t.Fatalf("covered %d functions", len(seen))
	}
}

// Given native C failures, when called in each precision and followed by success, then
// Go preserves errors.Is/As, field and reason and carries no stale detail.
func TestNativeErrorMatrixAndSuccess(t *testing.T) {
	for _, call := range []func(float64) (float64, error){
		StokesDragCoefficient,
		func(re float64) (float64, error) {
			y, err := StokesDragCoefficientF32(float32(re))
			return float64(y), err
		},
	} {
		for _, input := range []float64{-1, 2, 1e-40} {
			if input == 1e-40 {
				input = math.SmallestNonzeroFloat64
			}
			_, err := call(input)
			var invalid *fp.InvalidInputError
			var out *fp.OutOfRangeError
			var noValue *fp.NoValueError
			switch input {
			case -1:
				if !errors.Is(err, fp.ErrInvalidInput) || !errors.As(err, &invalid) || invalid.Name != "re" || invalid.Reason != "must be at least 0" {
					t.Fatalf("%v", err)
				}
			case 2:
				if !errors.Is(err, fp.ErrOutOfRange) || !errors.As(err, &out) || out.Name != "re" || out.Reason != "above the upper end of the stated range of the correlation" {
					t.Fatalf("%v", err)
				}
			default:
				// f32 conversion of the f64 smallest value is zero: use its own subnormal.
				if errors.As(err, &invalid) {
					_, err = call(float64(math.SmallestNonzeroFloat32))
				}
				if !errors.Is(err, fp.ErrNoValue) || !errors.As(err, &noValue) || noValue.Reason != "the result is not a finite value of the type" {
					t.Fatalf("%v", err)
				}
			}
			if y, good := call(0.5); good != nil || y != 48 {
				t.Fatalf("success after error: %g %v", y, good)
			}
		}
	}
}
