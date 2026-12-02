package fluidparticles

import (
	"math"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-particles-rust/go/internal/fixture"
)

func simpleFits[T Float]() []func(T) (T, error) {
	return []func(T) (T, error){ChengDragCoefficient[T], KhanRichardsonDragCoefficient[T], SwameeOjhaDragCoefficient[T], RouseDragCoefficient[T], EngelundHansenDragCoefficient[T], GrafDragCoefficient[T], MikhailovFreireDragCoefficient[T]}
}

// supplementalTable adapts generated headerless tables to the shared O/X/P replay.
func supplementalTable[T Float](t *testing.T, file string, bed bool) *fixture.Table {
	t.Helper()
	if is32[T]() {
		file += "_f32"
	}
	data, err := os.ReadFile(filepath.Clean("../tests/data/" + file + ".tsv"))
	require(t, err == nil, err)
	table := &fixture.Table{Columns: strings.Fields("function variant a1 a2 a3 a4 a5 error o scale k x mono")}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		row := strings.Split(line, "\t")
		r := []string{row[0], "-", row[1], "-", "-", "-", "-", "-", "-", "-", "-", "-", "-"}
		if bed {
			n := len(row) - 3
			copy(r[2:2+n], row[1:1+n])
			r[8], r[9], r[10] = row[n+1], row[n+1], row[n+2]
			if num(r[9]) < 1 {
				r[9] = "1"
			}
		} else {
			r[7], r[8], r[9], r[10], r[11] = row[2], row[3], row[3], row[4], row[5]
			if r[7] == "InvalidInput" || r[7] == "OutOfRange" {
				r[7] += ":re"
			}
			if x, ok := opt(r[11]); ok && r[7] == "-" {
				require(t, math.Abs(x-num(r[8])) <= 1e-6*math.Abs(num(r[8])), row)
			}
		}
		table.Rows = append(table.Rows, r)
	}
	return table
}

func simpleReplay[T Float](t *testing.T) {
	names := strings.Fields("cheng khan_richardson swamee_ojha rouse engelund_hansen graf mikhailov_freire")
	for i, f := range simpleFits[T]() {
		name := names[i] + "_drag_coefficient"
		table := replayData[T](t, name)
		if i >= 4 {
			table = supplementalTable[T](t, "drag_more_simple", false)
		}
		r := replay(t, table, name, func(_ string, a []T) (T, error) { return f(a[0]) })
		t.Logf("%s: %+v", name, r)
		wantErrors := int(choose(i < 4, 6.0, 5.0) + choose(is32[T](), 1.0, 0.0))
		require(t, r.rows == []int{33, 31, 32, 33, 20, 20, 20}[i] && r.errorRows == wantErrors, name, r)
	}
}

// Given generated rows, when both float types run, then O/X/P and named errors pass.
func TestChengDragCoefficientReplay(t *testing.T) { simpleReplay[float64](t); simpleReplay[float32](t) }

func TestChengDragCoefficientFloatAgreement(t *testing.T) {
	for i, narrow := range simpleFits[float32]()[:4] {
		wide := simpleFits[float64]()[i]
		for _, re := range []float32{1e-3, 0.7, 50, 2e4} {
			k := []float64{16, 256, 16, 16}[i]
			require(t, math.Abs(float64(must(t, narrow, re))/must(t, wide, float64(re))-1) <= k*eps[float32](), i, re)
		}
	}
	require(t, isFinite(must(t, SwameeOjhaDragCoefficient[float32], 1e-12)), "factored form")
}
