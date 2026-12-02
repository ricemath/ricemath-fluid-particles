package fluidparticles

import (
	"math"
	"strings"
	"testing"
)

func fluidFits[T Float]() []func(T) (T, error) {
	return []func(T) (T, error){WenYuMinimumFluidizationReynolds[T], ChitesterMinimumFluidizationReynolds[T], GraceMinimumFluidizationReynolds[T], RichardsonMinimumFluidizationReynolds[T], SaxenaVogelMinimumFluidizationReynolds[T], BabuMinimumFluidizationReynolds[T], ThonglimpMinimumFluidizationReynolds[T]}
}

func fluidCall[T Float](name string, a []T) (T, error) {
	switch name {
	case "wen_yu_voidage_inertial":
		return WenYuVoidageInertial(a[0])
	case "wen_yu_voidage_viscous":
		return WenYuVoidageViscous(a[0])
	case "fluidized_bed_pressure_drop":
		return FluidizedBedPressureDrop(a[0], a[1], a[2], a[3], a[4])
	case "bed_height_at_voidage":
		return BedHeightAtVoidage(a[0], a[1], a[2])
	case "ergun_minimum_fluidization_reynolds":
		return ErgunMinimumFluidizationReynolds(a[0], a[1], a[2])
	default:
		prefixes := strings.Fields("wen_yu chitester grace richardson saxena_vogel babu thonglimp")
		for i, prefix := range prefixes {
			if name == prefix+"_minimum_fluidization_reynolds" {
				return fluidFits[T]()[i](a[0])
			}
		}
		panic("unknown function " + name)
	}
}

func fluidReplay[T Float](t *testing.T) {
	names := strings.Fields("wen_yu_voidage_inertial wen_yu_voidage_viscous fluidized_bed_pressure_drop bed_height_at_voidage ergun_minimum_fluidization_reynolds wen_yu_minimum_fluidization_reynolds chitester_minimum_fluidization_reynolds grace_minimum_fluidization_reynolds richardson_minimum_fluidization_reynolds saxena_vogel_minimum_fluidization_reynolds babu_minimum_fluidization_reynolds thonglimp_minimum_fluidization_reynolds")
	total := 0
	for i, name := range names {
		table := replayData[T](t, name)
		if i < 4 {
			table = supplementalTable[T](t, "bed_voidage", true)
		}
		if i >= 8 {
			table = supplementalTable[T](t, "fluidization_more", false)
		}
		r := replay(t, table, name, func(_ string, a []T) (T, error) { return fluidCall(name, a) })
		t.Logf("%s: %+v", name, r)
		require(t, r.rows == []int{7, 7, 6, 6, 118, 15, 15, 15, 12, 12, 12, 12}[i], name, r)
		if i >= 4 && i < 8 {
			total += r.rows
			wantErrors := 3
			if i == 4 {
				wantErrors = 10
			}
			require(t, r.errorRows == wantErrors, name, r)
		}
		if i >= 8 {
			require(t, r.errorRows == 3, name, r)
		}
	}
	require(t, total+129 == 292, "main fixture total", total)
}

// Given all fluidization fixtures, when both types replay, then O/X/P bounds hold.
func TestBabuMinimumFluidizationReynoldsReplay(t *testing.T) {
	fluidReplay[float64](t)
	fluidReplay[float32](t)
}

func fluidProperties[T Float](t *testing.T) {
	for i, f := range fluidFits[T]() {
		c1 := []float64{33.7, 28.7, 27.2, 25.7, 25.28, 25.25, 31.6}[i]
		c2 := []float64{0.0408, 0.0494, 0.0408, 0.0365, 0.0571, 0.0651, 0.0425}[i]
		previous := T(0)
		for _, ar := range []T{1e-6, 1e-3, 1, 1e2, 1e3, 1e4, 1e6, 1e8, 1e9, 1e10} {
			now := must(t, f, ar)
			require(t, now > previous, i, ar)
			previous = now
		}
		limit := c2 * float64(T(1e-6)) / (2 * c1)
		tolerance := math.Max(8*eps[T](), 1e-9)
		require(t, math.Abs(float64(must(t, f, 1e-6))-limit) <= tolerance*limit, i, "small limit")
		limit = math.Sqrt(c2*1e10) - c1
		require(t, math.Abs(float64(must(t, f, 1e10))-limit) <= 1e-3*limit, i, "large limit")
		require(t, must(t, f, 0) == 0, i, "zero")
		for _, ar := range []T{-1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
			_, err := f(ar)
			require(t, isError("InvalidInput:ar", err), i, err)
		}
		largest, smallest := math.MaxFloat64, 0x1p-1022
		if is32[T]() {
			largest, smallest = math.MaxFloat32, 0x1p-126
		}
		for _, ar := range []T{T(largest), T(smallest)} {
			require(t, isFinite(must(t, f, ar)), i, ar)
		}
	}
}

func TestGraceMinimumFluidizationReynoldsProperties(t *testing.T) {
	fluidProperties[float64](t)
	fluidProperties[float32](t)
}

// Given bed properties, when Re is substituted into Ergun's balance, then it gives Ar.
func TestErgunMinimumFluidizationReynoldsBalance(t *testing.T) {
	e := 0.45
	for _, ar := range []float64{1, 1e3, 1e6} {
		for _, p := range []float64{1, 0.8} {
			re, err := ErgunMinimumFluidizationReynolds(ar, e, p)
			require(t, err == nil, err)
			balance := 150*(1-e)/(p*p*e*e*e)*re + 1.75/(p*e*e*e)*re*re
			require(t, math.Abs(balance-ar) <= 1e-12*ar, ar, p)
		}
	}
	for _, ar := range []float64{1e-3, 10, 1e5} {
		e32, p32 := float32(0.45), float32(0.8)
		narrow, err := ErgunMinimumFluidizationReynolds(float32(ar), e32, p32)
		require(t, err == nil, err)
		wide, err := ErgunMinimumFluidizationReynolds(float64(float32(ar)), float64(e32), float64(p32))
		require(t, err == nil, err)
		require(t, math.Abs(float64(narrow)-wide) <= 16*eps[float32]()*wide, "agreement")
		for i, f := range fluidFits[float32]()[:3] {
			require(t, math.Abs(float64(must(t, f, float32(ar)))-must(t, fluidFits[float64]()[i], float64(float32(ar)))) <= 16*eps[float32]()*must(t, fluidFits[float64]()[i], float64(float32(ar))), i)
		}
	}
}

func TestBedHeightAtVoidageProperties(t *testing.T) {
	for _, p := range []float64{0.2, 0.5, 1} {
		iv := must(t, WenYuVoidageInertial[float64], p)
		vv := must(t, WenYuVoidageViscous[float64], p)
		require(t, iv < 1 && vv < 1 && iv < must(t, WenYuVoidageInertial[float64], p*0.9), p)
		h, err := BedHeightAtVoidage(1.0, vv, vv)
		require(t, err == nil && h == 1, err, h)
	}
}

// Given overlapping invalid inputs, when calls run, then the first Rust validation wins.
func TestFluidizedBedPressureDropBedHeightAtVoidageErgunMinimumFluidizationReynoldsValidation(t *testing.T) {
 for _, tc := range []struct {
  function string
  a []float64
  want string
 }{
  {"fluidized_bed_pressure_drop", []float64{0, 0, 0, 0, 0}, "InvalidInput:height"},
  {"fluidized_bed_pressure_drop", []float64{1, 0, 0, 0, 0}, "InvalidInput:voidage"},
  {"fluidized_bed_pressure_drop", []float64{1, 0.5, 0, 0, 0}, "InvalidInput:rho_particle"},
  {"fluidized_bed_pressure_drop", []float64{1, 0.5, 1, 0, 0}, "InvalidInput:rho_fluid"},
  {"fluidized_bed_pressure_drop", []float64{1, 0.5, 1, 2, 0}, "InvalidInput:g"},
  {"fluidized_bed_pressure_drop", []float64{1, 0.5, 1, 1, 9.8}, "InvalidInput:rho_particle"},
  {"fluidized_bed_pressure_drop", []float64{1, 0.5, 1, 2, 9.8}, "InvalidInput:rho_particle"},
  {"fluidized_bed_pressure_drop", []float64{math.NaN(), 0.5, 2, 1, 9.8}, "InvalidInput:height"},
  {"fluidized_bed_pressure_drop", []float64{math.MaxFloat64, 0.5, math.MaxFloat64, 1, 10}, "NoValue"},
  {"bed_height_at_voidage", []float64{0, 0, 0}, "InvalidInput:height0"},
  {"bed_height_at_voidage", []float64{1, 0, 0}, "InvalidInput:voidage0"},
  {"bed_height_at_voidage", []float64{1, 0.5, 0}, "InvalidInput:voidage"},
  {"bed_height_at_voidage", []float64{1, 1, 0.5}, "InvalidInput:voidage0"},
  {"bed_height_at_voidage", []float64{1, 0.5, 1}, "InvalidInput:voidage"},
  {"bed_height_at_voidage", []float64{1, math.NaN(), 0.5}, "InvalidInput:voidage0"},
  {"bed_height_at_voidage", []float64{math.MaxFloat64, 0.1, 0.9}, "NoValue"},
  {"ergun_minimum_fluidization_reynolds", []float64{-1, math.NaN(), 1.5}, "InvalidInput:ar"},
  {"ergun_minimum_fluidization_reynolds", []float64{0, 0, 1.5}, "InvalidInput:voidage"},
  {"ergun_minimum_fluidization_reynolds", []float64{1, 0.45, 1.5}, "InvalidInput:sphericity"},
  {"ergun_minimum_fluidization_reynolds", []float64{1, 1, 0}, "InvalidInput:voidage"},
  {"ergun_minimum_fluidization_reynolds", []float64{1, 0.45, 0}, "InvalidInput:sphericity"},
  {"ergun_minimum_fluidization_reynolds", []float64{1, 0.45, math.NaN()}, "InvalidInput:sphericity"},
 } {
  _, err := fluidCall(tc.function, tc.a)
  require(t, isError(tc.want, err), tc, err)
 }
 re, err := ErgunMinimumFluidizationReynolds(0.0, 0.45, 0.8)
 require(t, err == nil && re == 0, re, err)
 for _, name := range strings.Fields("wen_yu_voidage_inertial wen_yu_voidage_viscous") {
  for _, p := range []float64{0, -1, 1.5, math.NaN(), math.Inf(1)} {
   _, err = fluidCall(name, []float64{p})
   require(t, isError("InvalidInput:sphericity", err), name, p, err)
  }
 }
}
