package fluidparticles

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func x34Rows[T Float]() map[string]func(a []T) (T, error) {
	return map[string]func(a []T) (T, error){
		"re_pl":         func(a []T) (T, error) { return PowerLawParticleReynoldsNumber(a[0], a[1], a[2], a[3], a[4]) },
		"cd_amu":        func(a []T) (T, error) { return PowerLawDragCoefficientAMU(a[0], a[1]) },
		"cd_kmy":        func(a []T) (T, error) { return PowerLawDragCoefficientKMY(a[0], a[1]) },
		"vt_amu":        func(a []T) (T, error) { return PowerLawTerminalVelocityAMU(a[0], a[1], a[2], a[3], a[4], a[5]) },
		"vt_kmy":        func(a []T) (T, error) { return PowerLawTerminalVelocityKMY(a[0], a[1], a[2], a[3], a[4], a[5]) },
		"yield":         func(a []T) (T, error) { return GravityYieldNumber(a[0], a[1], a[2], a[3], a[4]) },
		"eotvos":        func(a []T) (T, error) { return EotvosNumber(a[0], a[1], a[2], a[3], a[4]) },
		"morton":        func(a []T) (T, error) { return MortonNumber(a[0], a[1], a[2], a[3], a[4]) },
		"mendelson":     func(a []T) (T, error) { return MendelsonBubbleVelocity(a[0], a[1], a[2], a[3]) },
		"davies_taylor": func(a []T) (T, error) { return DaviesTaylorBubbleVelocity(a[0], a[1]) },
		"tom_clean":     func(a []T) (T, error) { return BubbleDragCoefficientTomiyamaClean(a[0], a[1]) },
		"tom_dirty":     func(a []T) (T, error) { return BubbleDragCoefficientTomiyamaContaminated(a[0], a[1]) },
		"ishii_zuber":   func(a []T) (T, error) { return DistortedDragCoefficientIshiiZuber(a[0]) },
		"grace":         func(a []T) (T, error) { return GraceTerminalVelocity(a[0], a[1], a[2], a[3], a[4], a[5]) },
		"jeschar":       func(a []T) (T, error) { return RandomBedVoidageJeschar(a[0]) },
		"dixon":         func(a []T) (T, error) { return RandomBedVoidageDixon(a[0]) },
		"basset":        func(a []T) (T, error) { return BassetHistoryForce(a[4:], a[0], a[1], a[2], a[3]) },
	}
}

func x34Floats[T Float](t *testing.T, fields []string) []T {
	t.Helper()
	var out []T
	for _, s := range fields {
		f, err := strconv.ParseFloat(s, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, T(f))
	}
	return out
}

func x34Close[T Float](t *testing.T, got, want T, tol float64, line string) {
	t.Helper()
	if math.Abs(float64(got-want)) > tol*math.Max(math.Abs(float64(want)), 1e-12) {
		t.Fatalf("%s: got %v", line, got)
	}
}

func x34Trajectory[T Float](t *testing.T, v []T) [4]T {
	t.Helper()
	const steps = 2000
	sphere := SphereInFluid[T]{v[0], v[1], v[2], v[3], v[4], [2]T{v[5], v[6]}}
	var state [4]T
	for i := 0; i < steps; i++ {
		var err error
		if state, err = ParticleTrajectoryStep(state, sphere, v[7]/steps, SchillerNaumannDragCoefficient[T]); err != nil {
			t.Fatal(err)
		}
	}
	return state
}

func x34Replay[T Float](t *testing.T, tol, pathTol float64) {
	t.Helper()
	rows, count := x34Rows[T](), 0
	for _, line := range strings.Split(string(repoFile(t, "tests/data/x34.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		args, want := x34Floats[T](t, strings.Split(fields[1], ",")), x34Floats[T](t, fields[2:])
		if fields[0] == "path" {
			got := x34Trajectory(t, args)
			for i := range want {
				x34Close(t, got[i], want[i], pathTol, line)
			}
		} else {
			got, err := rows[fields[0]](args)
			if err != nil {
				t.Fatalf("%s: %v", line, err)
			}
			x34Close(t, got, want[0], tol, line)
		}
		count++
	}
	if count != 85 {
		t.Fatalf("rows %d, want 85", count)
	}
}

// Given the x34 data rows, when replayed, then Go agrees with the oracle as Rust does.
func TestX34ReplayF64(t *testing.T) { x34Replay[float64](t, 1e-13, 1e-8) }
func TestX34ReplayF32(t *testing.T) { x34Replay[float32](t, 3e-5, 2e-3) }

// Given invalid input, when called, then the error names the argument.
func TestX34ErrorsNameTheArgument(t *testing.T) {
	cases := []struct {
		row, want string
		args      []float64
	}{
		{"cd_amu", "re", []float64{1.5, 0.5}},
		{"cd_kmy", "flow_index", []float64{0.5, 1.5}},
		{"vt_amu", "diameter", []float64{0.1, 2500, 1000, 1, 1, 9.81}},
		{"jeschar", "diameter_ratio", []float64{0.6}},
		{"tom_clean", "eotvos", []float64{1, -1}},
		{"grace", "diameter", []float64{0.05, 1.2, 998, 0.001, 0.072, 9.81}},
		{"basset", "relative_velocity", []float64{0.01, 0.001, 1000, 0.001, 1}},
	}
	for _, c := range cases {
		_, err := x34Rows[float64]()[c.row](c.args)
		var in *InvalidInputError
		var or *OutOfRangeError
		got := ""
		if errors.As(err, &in) {
			got = in.Name
		} else if errors.As(err, &or) {
			got = or.Name
		}
		if got != c.want {
			t.Errorf("%s: got %q (%v) want %s", c.row, got, err, c.want)
		}
	}
}
