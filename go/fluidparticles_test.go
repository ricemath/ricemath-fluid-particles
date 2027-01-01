package fluidparticles

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"ricemath.com/fluid-particles/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	cargo := repoFile(t, "Cargo.toml")
	if !strings.Contains(string(cargo), `version = "`+Version+`"`) {
		t.Fatal("version differs from Cargo.toml")
	}
	data, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module ricemath.com/fluid-particles\n\ngo 1.24\n" {
		t.Fatal("unexpected module configuration")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "re", Reason: "x"}
	out := &OutOfRangeError{Name: "re", Reason: "r"}
	value := &NoValueError{Reason: "r"}
	convergence := &NoConvergenceError{Reason: "r"}
	var gotInvalid *InvalidInputError
	var gotOut *OutOfRangeError
	var gotValue *NoValueError
	var gotConvergence *NoConvergenceError
	cases := []struct {
		err      error
		sentinel error
		text     string
		target   any
	}{
		{invalid, ErrInvalidInput, "invalid input re: x", &gotInvalid},
		{out, ErrOutOfRange, "out of range re: r", &gotOut},
		{value, ErrNoValue, "no value: r", &gotValue},
		{convergence, ErrNoConvergence, "no convergence: r", &gotConvergence},
	}
	for _, tc := range cases {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if tc.err.Error() != tc.text || !errors.As(wrapped, tc.target) {
			t.Fatalf("error contract: %v", tc.err)
		}
		for _, other := range cases {
			if errors.Is(wrapped, other.sentinel) != errors.Is(tc.sentinel, other.sentinel) {
				t.Fatalf("sentinel mismatch: %v", wrapped)
			}
		}
	}
	if gotInvalid != invalid || gotOut != out || gotValue != value || gotConvergence != convergence {
		t.Fatal("As lost error fields")
	}
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Split("function variant a1 a2 a3 a4 a5 error o o_dec scale k x mono", " ")
	for name, count := range map[string]int{"values.tsv": 2162, "values_f32.tsv": 2160} {
		table, err := fixture.Read("testdata/fixtures/" + name)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != count || !reflect.DeepEqual(table.Columns, columns) {
			t.Fatalf("%s: unexpected rows or columns", name)
		}
		for index, column := range columns {
			if table.Col(column) != index {
				t.Fatalf("column %s", column)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("absent column found")
		}
	}
}

func TestFixtureReadFailures(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, content := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# no header\n"} {
		if err := os.WriteFile(path, []byte(content), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("accepted malformed table")
		}
	}
	if _, err := fixture.Read(path + ".missing"); err == nil {
		t.Fatal("accepted missing file")
	}
	if err := os.WriteFile(path, []byte("# comment\na\tb\n# comment\n1\t2\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil || len(table.Rows) != 1 {
		t.Fatalf("comments: %v", err)
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"nan", "inf", "-inf", "1.25", "-"} {
		value, ok, err := fixture.Float(field)
		if err != nil || ok != (field != "-") {
			t.Fatalf("%s: %v", field, err)
		}
		if field == "nan" && !math.IsNaN(value) || field == "inf" && !math.IsInf(value, 1) || field == "-inf" && !math.IsInf(value, -1) || field == "1.25" && value != 1.25 {
			t.Fatalf("%s: %v", field, value)
		}
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("accepted bad float")
	}
	values, err := fixture.Floats("1.25;-2.5", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, -2.5}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatalf("missing list: %v", err)
	}
	for _, field := range []string{"bad", "1,-", ""} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("accepted bad list %q", field)
		}
	}
}

// Given every deferred law constructor, when invalid Reynolds inputs run, then kind, field
// and reason match its direct correlation in both precisions.
func TestEveryLawErrorDetails(t *testing.T) {
	lawErrorDetails[float64](t)
	lawErrorDetails[float32](t)
}

func lawErrorDetails[T Float](t *testing.T) {
	t.Helper()
	for _, c := range lawCases[T]() {
		for _, input := range []T{-1, 0, T(math.NaN()), c.maximum * 2} {
			_, got := DragCoefficient(c.law, input)
			_, want := c.direct(input)
			if got == nil || want == nil || got.Error() != want.Error() {
				t.Fatalf("%s input %v: %v versus %v", c.name, input, got, want)
			}
			var invalid *InvalidInputError
			var out *OutOfRangeError
			if input > c.maximum {
				if !errors.Is(got, ErrOutOfRange) || !errors.As(got, &out) || out.Name != "re" || out.Reason != "above the upper end of the stated range of the correlation" {
					t.Fatalf("%s: %v", c.name, got)
				}
			} else {
				reason := "must be at least 0"
				if input == 0 {
					reason = "must be greater than 0"
				}
				if math.IsNaN(float64(input)) {
					reason = "must be finite"
				}
				if !errors.Is(got, ErrInvalidInput) || !errors.As(got, &invalid) || invalid.Name != "re" || invalid.Reason != reason {
					t.Fatalf("%s: %v", c.name, got)
				}
			}
		}
	}
}
