package fluidparticles

import (
	"errors"
	"fmt"
	"math"
	"slices"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/fluid-particles/internal/fixture"
)

func num(s string) float64 {
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		panic(err)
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

func seedDrag[T Float](variant string) (drag func(T) (T, error), reMax T) {
	i := slices.Index(strings.Fields("stokes oseen schiller_naumann"), variant)
	return dragFunctions[T]()[i], fromF64[T]([]float64{1, 5, 1000}[i])
}

func isError(want string, err error) bool {
	var invalid *InvalidInputError
	var outside *OutOfRangeError
	return (strings.HasPrefix(want, "InvalidInput:") && errors.As(err, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")) || (strings.HasPrefix(want, "OutOfRange:") && errors.As(err, &outside) && outside.Name == strings.TrimPrefix(want, "OutOfRange:")) || (want == "NoValue" && errors.Is(err, ErrNoValue))
}

type report struct {
	rows, errorRows, xRows, monoSteps int
	worst                             float64
	failures                          []string
	last                              map[string][2]float64
}

func (s *report) check(ok bool, at string) {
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
func valueRow[T Float](s *report, table *fixture.Table, row []string, at string, y float64) {
	field := func(c string) string { return row[table.Col(c)] }
	o, unit := num(field("o")), eps[T]()*num(field("scale"))
	bound := num(field("k")) * unit
	s.worst = choose(unit > 0, fmax(math.Abs(y-o)/unit, s.worst), s.worst)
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
		step := choose(mono == "up", prev[0]-y, y-prev[0])
		s.check(within(step, 2*fmax(bound, prev[1])), at+" route P: not "+mono)
	}
	s.last[key] = [2]float64{y, bound}
}

// Load the generated table of the function and normalize the extra table's header.
func replayData[T Float](t *testing.T, function string) *fixture.Table {
	extra := strings.HasPrefix(function, "almedeij") || strings.HasPrefix(function, "ceylan")
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	var table *fixture.Table
	var err error
	if extra {
		table, err = fixture.Parse(repoFile(t, "tests/data/drag_more_curve"+suffix+".tsv"))
	} else {
		table, err = fixture.Read("testdata/fixtures/values" + suffix + ".tsv")
	}
	require(t, err == nil, err)
	if extra {
		rows := append([][]string{table.Columns}, table.Rows...)
		table = &fixture.Table{Columns: strings.Fields("function variant a1 a2 a3 a4 a5 error o scale k x mono")}
		for _, r := range rows {
			table.Rows = append(table.Rows, []string{r[0], "-", r[1], "-", "-", "-", "-", r[2], r[3], r[3], r[4], r[5], "-"})
			if x, ok := opt(r[5]); ok {
				require(t, within(math.Abs(x-num(r[3])), 1e-6*math.Abs(num(r[3]))), r)
			}
		}
	}
	return table
}

func replay[T Float](t interface{ Errorf(string, ...any) }, table *fixture.Table, function string, f func(string, []T) (T, error)) report {
	s := report{last: make(map[string][2]float64)}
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
	return s
}

// replay1 accepts every scalar argument shape used by the fixture table.
func replay1[T Float, F replayFunc[T]](t *testing.T, name string, f F) report {
	return replay(t, replayData[T](t, name), name, func(_ string, a []T) (T, error) {
		switch g := any(f).(type) {
		case func(T) (T, error):
			return g(a[0])
		case func(T, T) (T, error):
			return g(a[0], a[1])
		case func(T, T, T) (T, error):
			return g(a[0], a[1], a[2])
		case func(T, T, T, T) (T, error):
			return g(a[0], a[1], a[2], a[3])
		case func(T, T, T, T, T) (T, error):
			return g(a[0], a[1], a[2], a[3], a[4])
		default:
			panic("unsupported replay function")
		}
	})
}

type replayFunc[T Float] interface {
	func(T) (T, error) | func(T, T) (T, error) | func(T, T, T) (T, error) | func(T, T, T, T) (T, error) | func(T, T, T, T, T) (T, error)
}
type failureCapture struct{ message string }

func (c *failureCapture) Errorf(f string, a ...any) { c.message = fmt.Sprintf(f, a...) }
func TestReplayGuards(t *testing.T) {
	table := replayData[float64](t, "stokes_drag_coefficient")
	c := failureCapture{}
	replay(&c, table, "stokes_drag_coefficient", func(_ string, a []float64) (float64, error) {
		y, err := StokesDragCoefficient(a[0])
		return y * (1 + 1e-6), err
	})
	require(t, strings.HasPrefix(c.message, "failed rows"), c.message)
	replay(&c, table, "missing_function", func(_ string, _ []float64) (float64, error) { return 0, nil })
	require(t, strings.Contains(c.message, "no rows"), c.message)
	require(t, fmin(math.NaN(), 1.0) == 1 && isNaN(fmin(1.0, math.NaN())) && fmax(math.NaN(), 1.0) == 1 && isNaN(fmax(1.0, math.NaN())), "NaN order")
	f, top := seedDrag[float64]("oseen")
	must(t, f, top)
	require(t, checkFinite("v", -1.0) == nil && checkNonNegative("v", 0.0) == nil && checkOpenUnit("v", 1.0) != nil, "domains")
	require(t, abs(-2.5) == 2.5 && sqrt(float32(9)) == 3 && ln(1.0) == 0 && log10(100.0) == 2 && expM1(0.0) == 0, "wrappers")
}
