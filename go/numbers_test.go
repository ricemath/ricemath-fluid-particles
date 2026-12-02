package fluidparticles

import (
 "errors"
 "math"
 "os"
 "strings"
 "testing"

 "github.com/ricemath/ricemath-fluid-particles-rust/go/internal/fixture"
)

func numberFunctions[T Float]() []struct {
 name string
 call func(T,T,T,T,T) (T,error)
} {
 return []struct{name string; call func(T,T,T,T,T)(T,error)}{
 {"particle_reynolds_number", func(a,b,c,d,_ T)(T,error){return ParticleReynoldsNumber(a,b,c,d)}},
 {"packed_bed_reynolds_number", PackedBedReynoldsNumber[T]},
 {"archimedes_number", ArchimedesNumber[T]},
 {"dimensionless_diameter", DimensionlessDiameter[T]},
 {"dimensionless_velocity", DimensionlessVelocity[T]},
 {"stokes_number", StokesNumber[T]},
 {"ferguson_church_dimensionless_velocity", func(a,b,c,_,_ T)(T,error){return FergusonChurchDimensionlessVelocity(a,b,c)}},
 }
}

// Given generated rows, when both float types run, then O/X/P and named errors agree.
func numbersReplay[T Float](t *testing.T) {
 t.Helper()
 for i,f := range numberFunctions[T]()[:3] {
  r:=replay1(t,f.name,f.call)
  t.Logf("%s float32=%t: %+v",f.name,is32[T](),r)
  wantErrors:=[]int{15,19,20}[i]
  if is32[T]() && i<2 {wantErrors++}
  require(t,r.rows==[]int{52,56,39}[i] && r.errorRows==wantErrors,f.name,r)
 }
 path:="../tests/data/settling_numbers"
 if is32[T](){path+="_f32"}
 data,err:=os.ReadFile(path+".tsv")
 require(t,err==nil,err)
 table:= &fixture.Table{Columns:strings.Fields("function variant a1 a2 a3 a4 a5 error o scale k x mono")}
 for _,line:=range strings.Split(strings.TrimSpace(string(data)),"\n") {
  if strings.HasPrefix(line,"#"){continue}
  r:=strings.Split(line,"\t")
  require(t,len(r)==10,line)
  want:=r[6]
  if want!="-" && want!="NoValue" {want="InvalidInput:"+want}
  table.Rows=append(table.Rows,[]string{r[0],"-",r[1],r[2],r[3],r[4],r[5],want,r[7],r[7],r[8],r[9],"-"})
  if want=="-" {require(t,math.Abs(num(r[9])-num(r[7]))<=1e-6*math.Abs(num(r[7])),line)}
 }
 require(t,len(table.Rows)==142,len(table.Rows))
 total:=0
 for _,f:=range numberFunctions[T]()[3:] {
  r:=replay(t,table,f.name,func(_ string,a []T)(T,error){return f.call(a[0],a[1],a[2],a[3],a[4])})
  t.Logf("%s float32=%t: %+v",f.name,is32[T](),r)
  total+=r.rows
 }
 require(t,total==142,total)
}

func TestArchimedesNumberDimensionlessDiameterDimensionlessVelocityFergusonChurchDimensionlessVelocityReplay(t *testing.T) {
 numbersReplay[float64](t)
 numbersReplay[float32](t)
}
