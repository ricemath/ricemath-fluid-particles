with Uncertain;
with Ricemath_Fluid_Particles;
--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Floating point arithmetic uses IEEE semantics outside SPARK.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package Terminal with SPARK_Mode => Off is
   use N;
   package U is new Uncertain (Real, N);
   --  Cd(Re) Re**2 = 4 Ar/3; Ar >= 0. All quantities have no units.
   --  Requires Cd >= 24/Re and increasing Cd Re**2 up to Re_Max.
   --  Errors: Invalid_Input(ar, re_max), Out_Of_Range(ar), No_Value
   --  (target overflow or bracket failure); callback errors pass unchanged.
   function Terminal_Reynolds_Number
     (Ar, Re_Max : Real;
      Drag       : not null access function (Re : Real) return Result)
      return Result;
   --  v = (Re/diameter)(mu/rho_fluid), a speed magnitude (SI: m/s).
   --  Inputs: m, kg/m3, kg/m3, Pa s, m/s2.
   --  Errors: Invalid_Input for nonpositive physical inputs or re_max,
   --  Out_Of_Range(ar), No_Value for overflow/bracket; callback errors pass.
   function Terminal_Velocity
     (Diameter, Rho_Particle, Rho_Fluid, Mu, G, Re_Max : Real;
      Drag                                             :
        not null access function (Re : Real) return Result) return Result;
   --  v = g d**2 |rho_particle-rho_fluid|/(18 mu), SI: m/s.
   --  Errors: Invalid_Input for nonpositive inputs, No_Value for overflow;
   --  Out_Of_Range(diameter) if Re > 1. Inputs use the units above.
   function Stokes_Terminal_Velocity
     (Diameter, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result;
   --  Measured overloads: each input carries a standard deviation. The
   --  gradient is numeric. The plain functions do not change.
   function Stokes_Terminal_Velocity
     (Diameter, Rho_Particle, Rho_Fluid, Mu, G : U.Measured)
      return U.Measured_Result;
end Terminal;
