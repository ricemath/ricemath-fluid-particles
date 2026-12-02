package fluidparticles

import "testing"

func bedFunctions[T Float]() []struct {
 name string
 call func(T,T,T,T,T)(T,error)
} {
 return []struct{name string;call func(T,T,T,T,T)(T,error)}{
 {"ergun_pressure_gradient",ErgunPressureGradient[T]},
 {"kta_pressure_gradient",KtaPressureGradient[T]},
 {"kozeny_carman_pressure_gradient",KozenyCarmanPressureGradient[T]},
 {"ergun_superficial_velocity",ErgunSuperficialVelocity[T]},
 }
}

// Given bed fixtures, when both types replay, then all O/X/P and error rows pass.
func bedReplay[T Float](t *testing.T) {
 t.Helper()
 total:=0
 for i,f:=range bedFunctions[T]() {
  r:=replay1(t,f.name,f.call)
  t.Logf("%s float32=%t: %+v",f.name,is32[T](),r)
  require(t,r.rows==[]int{169,169,168,169}[i] && r.errorRows==[]int{19,124,79,19}[i],f.name,r)
  total+=r.rows
 }
 require(t,total+52+56+39==822,total)
}

func TestErgunPressureGradientKtaPressureGradientKozenyCarmanPressureGradientErgunSuperficialVelocityReplay(t *testing.T) {
 bedReplay[float64](t)
 bedReplay[float32](t)
}
