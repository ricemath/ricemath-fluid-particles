package fluidparticles

import (
	"errors"
	"fmt"
	"math"
	"os"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-particles-rust/go/internal/fixture"
)

func num(s string) float64 {
	v, ok, err := fixture.Float(s)
	if err != nil || !ok {
		panic("bad number: " + s)
	}
	return v
}

func opt(s string) (float64, bool) {
	if s == "-" {
		return 0, false
	}
	return num(s), true
}
func within(err, bound float64) bool { return err <= bound }
func eps[T Float]() float64          { return float64(epsilon[T]()) }
func closeTo[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Abs(float64(b)))
}

func args[T Float](table *fixture.Table, row []string) []T {
	a := make([]T, 0, 5)
	for _, c := range []string{"a1", "a2", "a3", "a4", "a5"} {
		if v, ok := opt(row[table.Col(c)]); ok {
			a = append(a, T(v))
		}
	}
	return a
}

func seedDrag[T Float](variant string) (func(T) (T, error), T) {
	switch variant {
	case "stokes":
		return StokesDragCoefficient[T], fromF64[T](1)
	case "oseen":
		return OseenDragCoefficient[T], fromF64[T](5)
	case "schiller_naumann":
		return SchillerNaumannDragCoefficient[T], fromF64[T](1000)
	default:
		panic("not a seed drag law: " + variant)
	}
}

func isError(want string, err error) bool {
	var invalid *InvalidInputError
	var outside *OutOfRangeError
	return (strings.HasPrefix(want, "InvalidInput:") && errors.As(err, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")) || (strings.HasPrefix(want, "OutOfRange:") && errors.As(err, &outside) && outside.Name == strings.TrimPrefix(want, "OutOfRange:")) || (want == "NoValue" && errors.Is(err, ErrNoValue))
}

type (
	report struct {
		rows, errorRows, xRows, monoSteps int
		worst                             float64
	}
	replayState struct {
		report
		failures []string
		last     map[string][2]float64
	}
)

func (s *replayState) check(ok bool, at string) {
	if !ok {
		s.failures = append(s.failures, at)
	}
}

func finish(t interface{ Errorf(string, ...any) }, failures []string) {
	if len(failures) > 0 {
		t.Errorf("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
}

// Route O: |y-o| <= k eps scale. Route X adds |x-o| to that bound.
// Route P permits at most 2 times the larger adjacent bound against the direction.
func valueRow[T Float](s *replayState, table *fixture.Table, row []string, at string, y float64) {
	field := func(c string) string { return row[table.Col(c)] }
	o, unit := num(field("o")), eps[T]()*num(field("scale"))
	bound := num(field("k")) * unit
	if unit > 0 {
		s.worst = fmax(s.worst, math.Abs(y-o)/unit)
	}
	s.check(within(math.Abs(y-o), bound), fmt.Sprintf("%s route O: got %g oracle %g bound %g", at, y, o, bound))
	if x, ok := opt(field("x")); ok {
		s.xRows++
		s.check(within(math.Abs(y-x), bound+math.Abs(x-o)), at+" route X")
	}
	mono := field("mono")
	if mono != "up" && mono != "down" {
		return
	}
	key := field("variant") + "|" + strings.Join(row[3:7], " ")
	if prev, ok := s.last[key]; ok {
		s.monoSteps++
		step := y - prev[0]
		if mono == "up" {
			step = prev[0] - y
		}
		s.check(within(step, 2*fmax(bound, prev[1])), at+" route P: not "+mono)
	}
	s.last[key] = [2]float64{y, bound}
}

// replay accepts variant and a1..a5, supporting every later function shape.
func replay[T Float](t *testing.T, function string, f func(string, []T) (T, error)) report {
	name := "values.tsv"
	if is32[T]() {
		name = "values_f32.tsv"
	}
	table, err := fixture.Read("../tests/fixtures/" + name)
	require(t, err == nil, err)
	return replayTable(t, table, function, f)
}

type replayTesting interface {
	Errorf(string, ...any)
	Logf(string, ...any)
}

func replayTable[T Float](t replayTesting, table *fixture.Table, function string, f func(string, []T) (T, error)) report {
	s := replayState{last: make(map[string][2]float64)}
	for _, row := range table.Rows {
		if row[table.Col("function")] != function {
			continue
		}
		s.rows++
		a, variant := args[T](table, row), row[table.Col("variant")]
		at := fmt.Sprintf("%s variant=%s args=%v", function, variant, a)
		y, got := f(variant, a)
		if want := row[table.Col("error")]; want != "-" {
			s.errorRows++
			s.check(isError(want, got), fmt.Sprintf("%s expected %s got %v", at, want, got))
			continue
		}
		if got != nil {
			s.check(false, fmt.Sprintf("%s expected value got %v", at, got))
			continue
		}
		valueRow[T](&s, table, row, at, float64(y))
	}
	s.check(s.rows > 0, "no rows of "+function)
	finish(t, s.failures)
	t.Logf("%s: %+v", function, s.report)
	return s.report
}

func replay1[T Float](t *testing.T, name string, f func(T) (T, error)) report {
	return replay(t, name, func(_ string, a []T) (T, error) { return f(a[0]) })
}

// Extra tables lack a header; normalize their rows for the same O/X replay.
func replayMore[T Float](t *testing.T) {
	name := "drag_more_curve.tsv"
	if is32[T]() {
		name = "drag_more_curve_f32.tsv"
	}
	data, err := os.ReadFile("../tests/data/" + name)
	require(t, err == nil, err)
	table := &fixture.Table{Columns: strings.Fields("function variant a1 a2 a3 a4 a5 error o scale k x mono")}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		r := strings.Split(line, "\t")
		table.Rows = append(table.Rows, []string{r[0], "-", r[1], "-", "-", "-", "-", r[2], r[3], r[3], r[4], r[5], "-"})
		if x, ok := opt(r[5]); ok {
			require(t, within(math.Abs(x-num(r[3])), 1e-6*math.Abs(num(r[3]))), line)
		}
	}
	for i, f := range []func(T) (T, error){AlmedeijDragCoefficient[T], CeylanDragCoefficient[T]} {
		name := []string{"almedeij", "ceylan"}[i] + "_drag_coefficient"
		r := replayTable(t, table, name, func(_ string, a []T) (T, error) { return f(a[0]) })
		require(t, r.rows == []int{21, 15}[i] && r.errorRows == []int{5, 6}[i], "extra counts", r)
	}
}

type failureCapture struct{ message string }

func (c *failureCapture) Errorf(f string, a ...any) { c.message = fmt.Sprintf(f, a...) }
func (*failureCapture) Logf(string, ...any)         {}
func TestReplayGuards(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/values.tsv")
	require(t, err == nil, err)
	c := failureCapture{}
	replayTable(&c, table, "stokes_drag_coefficient", func(_ string, a []float64) (float64, error) {
		y, err := StokesDragCoefficient(a[0])
		return y * (1 + 1e-6), err
	})
	require(t, strings.HasPrefix(c.message, "failed rows"), c.message)
	c.message = ""
	replayTable(&c, table, "missing", func(_ string, a []float64) (float64, error) { return a[0], nil })
	require(t, strings.HasPrefix(c.message, "failed rows"), "missing rows accepted")
	f, top := seedDrag[float64]("oseen")
	must(t, f, top)
	require(t, !within(math.NaN(), 0) && closeTo(1.0, 1+eps[float64](), 1), "helper bounds")
}
