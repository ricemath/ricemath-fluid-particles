package fluidparticles

import (
	"fmt"
	"math"
)

// Measured is an input and its standard deviation, in the same units.
type Measured[T Float] struct{ Value, StdDev T }

// NewMeasured checks a standard deviation; the receiving function checks the value.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !isFinite(stdDev) || stdDev < 0 {
		return Measured[T]{}, &BadStdDevError{}
	}
	return Measured[T]{value, stdDev}, nil
}

// Exact builds an input with a zero standard deviation.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// WarningKind classifies a warning that leaves the result available.
type WarningKind string

// WarningNearLimit means the two-standard-deviation interval reaches a limit or seam.
const WarningNearLimit WarningKind = "near_limit"

// Warning identifies the affected input.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String returns "near_limit: input".
func (w Warning) String() string { return string(w.Kind) + ": " + w.Input }

// Uncertain is a value with a first-order standard deviation and an optional warning.
type Uncertain[T Float] struct {
	Value, StdDev T
	Warning       *Warning
}

// String shows value, standard deviation and any warning.
func (u Uncertain[T]) String() string {
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Propagated is an output with the full gradient in input order.
type Propagated[T Float] struct {
	Output   Uncertain[T]
	Gradient []T
}

// BadStdDevError reports a negative, infinite or NaN standard deviation.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// BadCorrelationError reports an invalid correlation matrix.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// UnavailableError explains why an output has no finite, single-valued linear uncertainty.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Field is one independently available output of a multi-output calculation.
// An unavailable output has a NaN value and standard deviation and a typed Err.
type Field[T Float] struct {
	Value Uncertain[T]
	Err   error
}

// Available returns a Field holding a result.
func Available[T Float](u Uncertain[T]) Field[T] { return Field[T]{Value: u} }

// Unavailable returns a Field with NaN numbers and a typed error with the reason.
func Unavailable[T Float](reason string) Field[T] {
	nan := T(math.NaN())
	return Field[T]{Value: Uncertain[T]{Value: nan, StdDev: nan}, Err: &UnavailableError{reason}}
}

// AssembleFields fails when no output is available.
func AssembleFields[T Float](fields ...Field[T]) ([]Field[T], error) {
	for _, f := range fields {
		if f.Err == nil {
			return fields, nil
		}
	}
	reason := "no output available"
	if len(fields) > 0 {
		reason = fields[0].Err.Error()
	}
	return nil, &UnavailableError{reason}
}

func unavailable(reason string) error { return &UnavailableError{reason} }

// near reports a warning when the two-standard-deviation interval leaves [lower, upper].
func near(value, sd, lower, upper float64, input string) *Warning {
	if sd > 0 && (value-2*sd <= lower || value+2*sd > upper) {
		return &Warning{WarningNearLimit, input}
	}
	return nil
}

// CheckRange returns the plain range error for a nominal value outside [lower, upper],
// and a near_limit warning when only its two-standard-deviation interval leaves the range.
func CheckRange[T Float](name string, m Measured[T], lower, upper float64) (*Warning, error) {
	v := float64(m.Value)
	if math.IsNaN(v) || v < lower || v > upper {
		return nil, &OutOfRangeError{name, "must be within the stated range"}
	}
	if !isFinite(m.StdDev) || m.StdDev < 0 {
		return nil, &BadStdDevError{name}
	}
	return near(v, float64(m.StdDev), lower, upper, name), nil
}

// correlationFactor returns the lower Cholesky correlationFactor of a correlation matrix; nil means identity.
func correlationFactor(n int, c [][]float64) ([][]float64, error) {
	lower := make([][]float64, n)
	for i := range lower {
		lower[i] = make([]float64, n)
	}
	if c == nil {
		for i := range lower {
			lower[i][i] = 1
		}
		return lower, nil
	}
	bad := &BadCorrelationError{"must be finite, symmetric, unit diagonal and positive semidefinite"}
	if !validCorrelation(n, c) {
		return nil, bad
	}
	tol := 64 * 0x1p-52
	for i := 0; i < n; i++ {
		for j := 0; j <= i; j++ {
			sum := 0.0
			for k := 0; k < j; k++ {
				sum += lower[i][k] * lower[j][k]
			}
			r := c[i][j] - sum
			switch {
			case i == j:
				if r < -tol {
					return nil, bad
				}
				lower[i][j] = math.Sqrt(math.Max(r, 0))
			case lower[j][j] > 0:
				lower[i][j] = r / lower[j][j]
			case math.Abs(r) > tol:
				return nil, bad
			}
		}
	}
	return lower, nil
}

// validCorrelation reports whether c is a finite, symmetric n by n matrix with unit diagonal.
func validCorrelation(n int, c [][]float64) bool {
	if len(c) != n {
		return false
	}
	for i := range c {
		if len(c[i]) != n {
			return false
		}
	}
	for i := range c {
		for j := range c[i] {
			e := c[i][j]
			if math.IsNaN(e) || math.IsInf(e, 0) || e != c[j][i] || (i == j && e != 1) {
				return false
			}
		}
	}
	return true
}

// finishUncertain combines gradient, standard deviations and the correlationFactor into a standard deviation.
func finishUncertain[T Float](value T, sd []T, gradient []float64, lower [][]float64, w *Warning, names []string) (Propagated[T], error) {
	n := len(sd)
	weights := make([]float64, n)
	rounded := make([]T, n)
	for i, s := range sd {
		name := names[i]
		if !isFinite(s) || s < 0 {
			return Propagated[T]{}, &BadStdDevError{name}
		}
		g := gradient[i]
		rounded[i] = T(g)
		if math.IsNaN(g) || math.IsInf(g, 0) || !isFinite(rounded[i]) {
			return Propagated[T]{}, unavailable(name)
		}
		if s != 0 {
			weights[i] = g * float64(s)
		}
		if math.IsInf(weights[i], 0) {
			return Propagated[T]{}, unavailable(name)
		}
	}
	scale := 0.0
	for _, x := range weights {
		scale = math.Max(scale, math.Abs(x))
	}
	norm := 0.0
	if scale > 0 {
		for j := 0; j < n; j++ {
			v := 0.0
			for i, x := range weights {
				v += x / scale * lower[i][j]
			}
			norm = math.Hypot(norm, v)
		}
	}
	sdOut := T(scale * norm)
	if !isFinite(sdOut) {
		return Propagated[T]{}, unavailable("propagated std_dev overflows")
	}
	return Propagated[T]{Uncertain[T]{value, sdOut, w}, rounded}, nil
}

func toF64[T Float](v []T) []float64 {
	out := make([]float64, len(v))
	for i, x := range v {
		out[i] = float64(x)
	}
	return out
}

func matF64[T Float](c [][]T) [][]float64 {
	if c == nil {
		return nil
	}
	out := make([][]float64, len(c))
	for i := range c {
		out[i] = toF64(c[i])
	}
	return out
}

// Propagate combines the nominal value, a full gradient and input standard deviations.
// A nil correlation means independent inputs. The gradient includes exact inputs.
// The nominal value is returned with its original bits.
func Propagate[T Float](value T, values, sd []T, correlation [][]T, gradient []float64, names []string) (Propagated[T], error) {
	n := len(sd)
	if len(values) != n || len(gradient) != n || len(names) != n {
		return Propagated[T]{}, &InvalidInputError{"propagate", "slices must have the same length"}
	}
	for i, s := range sd {
		if !isFinite(s) || s < 0 {
			return Propagated[T]{}, &BadStdDevError{names[i]}
		}
	}
	lower, err := correlationFactor(n, matF64(correlation))
	if err != nil {
		return Propagated[T]{}, err
	}
	return finishUncertain(value, sd, gradient, lower, nil, names)
}

// stdOf is the standard deviation of a quantity with the given gradient.
func stdOf(sd, gradient []float64, lower [][]float64, names []string) (float64, error) {
	p, err := finishUncertain(0.0, sd, gradient, lower, nil, names)
	return p.Output.StdDev, err
}

// Dual is a forward-mode value and gradient pair.
type Dual struct {
	V float64
	D []float64
}

// DualVars returns one unit-gradient variable for each value.
func DualVars(values []float64) []Dual {
	out := make([]Dual, len(values))
	for i, v := range values {
		out[i] = Dual{v, make([]float64, len(values))}
		out[i].D[i] = 1
	}
	return out
}

// Seams compares the branches of a piecewise formula selected by input k and the ascending
// edges. Branches whose region meets the two-standard-deviation interval of that input are
// compared with complete gradients; the step s across each seam is computed at run time.
// With s at most 0.01 times the largest side uncertainty u, the result warns near_limit,
// has standard deviation u + s, and the winning gradient is scaled to agree. A larger step
// is unavailable.
func Seams(x, sd []float64, lower [][]float64, names []string, k int, edges []float64, reason string, branch func(j int, v []Dual) Dual) (Dual, *Warning, error) {
	half := 2 * sd[k]
	region := func(p float64) int {
		c := 0
		for _, e := range edges {
			if e <= p {
				c++
			}
		}
		return c
	}
	first, last := region(x[k]), region(x[k])
	if half > 0 {
		first, last = region(x[k]-half), region(x[k]+half)
	}
	vars := DualVars(x)
	nominal := branch(region(x[k]), vars)
	if first == last {
		return nominal, nil, nil
	}
	step := 0.0
	for e := first; e < last; e++ {
		moved := append([]Dual(nil), vars...)
		moved[k] = Dual{edges[e], make([]float64, len(x))}
		step = math.Max(step, math.Abs(branch(e, moved).V-branch(e+1, moved).V))
	}
	bestU, best := math.Inf(-1), nominal
	for j := first; j <= last; j++ {
		side := branch(j, vars)
		u, err := stdOf(sd, side.D, lower, names)
		if err != nil {
			return Dual{}, nil, err
		}
		if u > bestU {
			bestU, best = u, side
		}
	}
	if step > 0.01*bestU {
		return Dual{}, nil, unavailable(reason)
	}
	scale := 1.0
	if bestU > 0 {
		scale = (bestU + step) / bestU
	}
	d := make([]float64, len(best.D))
	for i, g := range best.D {
		d[i] = g * scale
	}
	return Dual{nominal.V, d}, &Warning{WarningNearLimit, names[k]}, nil
}

// SeamPropagate runs Seams and finishes the result with the full gradient.
func SeamPropagate[T Float](value T, values, sd []T, correlation [][]T, names []string, k int, edges []float64, reason string, branch func(j int, v []Dual) Dual) (Propagated[T], error) {
	n := len(sd)
	for i, s := range sd {
		if !isFinite(s) || s < 0 {
			return Propagated[T]{}, &BadStdDevError{names[i]}
		}
	}
	lower, err := correlationFactor(n, matF64(correlation))
	if err != nil {
		return Propagated[T]{}, err
	}
	d, w, err := Seams(toF64(values), toF64(sd), lower, names, k, edges, reason, branch)
	if err != nil {
		return Propagated[T]{}, err
	}
	return finishUncertain(value, sd, d.D, lower, w, names)
}
