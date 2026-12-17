package fluidparticles

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func x34Scalar[T Float](name string, a []T) (T, error) {
	switch name {
	case "re_pl":
		return PowerLawParticleReynoldsNumber(a[0], a[1], a[2], a[3], a[4])
	case "cd_amu":
		return PowerLawDragCoefficientAMU(a[0], a[1])
	case "cd_kmy":
		return PowerLawDragCoefficientKMY(a[0], a[1])
	case "vt_amu":
		return PowerLawTerminalVelocityAMU(a[0], a[1], a[2], a[3], a[4], a[5])
	case "vt_kmy":
		return PowerLawTerminalVelocityKMY(a[0], a[1], a[2], a[3], a[4], a[5])
	case "yield":
		return GravityYieldNumber(a[0], a[1], a[2], a[3], a[4])
	case "eotvos":
		return EotvosNumber(a[0], a[1], a[2], a[3], a[4])
	case "morton":
		return MortonNumber(a[0], a[1], a[2], a[3], a[4])
	case "mendelson":
		return MendelsonBubbleVelocity(a[0], a[1], a[2], a[3])
	case "davies_taylor":
		return DaviesTaylorBubbleVelocity(a[0], a[1])
	case "tom_clean":
		return BubbleDragCoefficientTomiyamaClean(a[0], a[1])
	case "tom_dirty":
		return BubbleDragCoefficientTomiyamaContaminated(a[0], a[1])
	case "ishii_zuber":
		return DistortedDragCoefficientIshiiZuber(a[0])
	case "grace":
		return GraceTerminalVelocity(a[0], a[1], a[2], a[3], a[4], a[5])
	case "jeschar":
		return RandomBedVoidageJeschar(a[0])
	case "dixon":
		return RandomBedVoidageDixon(a[0])
	case "basset":
		return BassetHistoryForce(a[4:], a[0], a[1], a[2], a[3])
	}
	panic("unknown row " + name)
}

func x34Close[T Float](t *testing.T, got T, want, tol float64, line string) {
	t.Helper()
	if math.Abs(float64(got)-want) > tol*math.Max(math.Abs(want), 1e-12) {
		t.Fatalf("%s: got %v", line, got)
	}
}

func x34Trajectory[T Float](t *testing.T, a []float64) [4]T {
	t.Helper()
	v := make([]T, 8)
	for i := range v {
		v[i] = T(a[i])
	}
	const steps = 2000
	dt := v[7] / T(steps)
	sphere := SphereInFluid[T]{v[0], v[1], v[2], v[3], v[4], [2]T{v[5], v[6]}}
	var state [4]T
	for i := 0; i < steps; i++ {
		var err error
		state, err = ParticleTrajectoryStep(state, sphere, dt, SchillerNaumannDragCoefficient[T])
		if err != nil {
			t.Fatal(err)
		}
	}
	return state
}

func x34Floats(t *testing.T, fields []string) []float64 {
	t.Helper()
	var out []float64
	for _, s := range fields {
		f, err := strconv.ParseFloat(s, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, f)
	}
	return out
}

func x34Replay[T Float](t *testing.T, tol, pathTol float64) {
	t.Helper()
	count := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/data/x34.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		raw := x34Floats(t, strings.Split(fields[1], ","))
		want := x34Floats(t, fields[2:])
		if fields[0] == "path" {
			got := x34Trajectory[T](t, raw)
			for i := range want {
				x34Close(t, got[i], want[i], pathTol, line)
			}
		} else {
			args := make([]T, len(raw))
			for i, v := range raw {
				args[i] = T(v)
			}
			got, err := x34Scalar(fields[0], args)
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
	name := func(_ float64, err error) string {
		var in *InvalidInputError
		var or *OutOfRangeError
		switch {
		case errors.As(err, &in):
			return in.Name
		case errors.As(err, &or):
			return or.Name
		}
		t.Fatalf("expected input error, got %v", err)
		return ""
	}
	cases := []struct {
		row, want string
		args      []float64
	}{
		{"cd_amu", "re", []float64{1.5, 0.5}},
		{"cd_kmy", "flow_index", []float64{0.5, 1.5}},
		{"vt_amu", "diameter", []float64{0.1, 2500, 1000, 1, 1, 9.81}},
		{"vt_kmy", "rho_particle", []float64{0.001, 900, 1000, 1, 0.5, 9.81}},
		{"jeschar", "diameter_ratio", []float64{0.6}},
		{"dixon", "diameter_ratio", []float64{0}},
		{"tom_clean", "eotvos", []float64{1, -1}},
		{"grace", "diameter", []float64{0.05, 1.2, 998, 0.001, 0.072, 9.81}},
		{"basset", "relative_velocity", []float64{0.01, 0.001, 1000, 0.001, 1}},
		{"basset", "relative_velocity", []float64{0.01, 0.001, 1000, 0.001, 1, math.NaN()}},
	}
	for _, c := range cases {
		if got := name(x34Scalar(c.row, c.args)); got != c.want {
			t.Errorf("%s: got %s want %s", c.row, got, c.want)
		}
	}
}

// Given equal densities and no relative motion, when stepped, then the particle stays at rest.
func TestX34NeutralParticleStaysAtRest(t *testing.T) {
	s := SphereInFluid[float64]{1e-3, 1000, 1000, 1e-3, 9.81, [2]float64{}}
	got, err := ParticleTrajectoryStep([4]float64{}, s, 0.1, SchillerNaumannDragCoefficient[float64])
	if err != nil || got != [4]float64{} {
		t.Fatalf("got %v %v", got, err)
	}
}
