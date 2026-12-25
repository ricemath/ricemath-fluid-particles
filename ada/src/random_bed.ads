with Uncertain;
with Ricemath_Fluid_Particles;
--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Mean voidage of a random bed of spheres in a cylinder. Commonly quoted
--  forms; no source text was read. 0 < d/D <= 0.5 is a limit of the library.
--  Floating point arithmetic uses IEEE semantics outside SPARK.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package Random_Bed with SPARK_Mode => Off is
   use N;
   package U is new Uncertain (Real, N);
   --  Jeschar: 0.375 + 0.34 d/D.
   function Random_Bed_Voidage_Jeschar (Diameter_Ratio : Real) return Result;
   --  Dixon: 0.4 + 0.05 d/D + 0.412 (d/D)**2.
   function Random_Bed_Voidage_Dixon (Diameter_Ratio : Real) return Result;
   --  Measured overloads: each input carries a standard deviation. The
   --  gradient is numeric. The plain functions do not change.
   function Random_Bed_Voidage_Jeschar
     (Diameter_Ratio : U.Measured) return U.Measured_Result;
   function Random_Bed_Voidage_Dixon
     (Diameter_Ratio : U.Measured) return U.Measured_Result;
end Random_Bed;
