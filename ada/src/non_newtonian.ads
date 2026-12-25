with Uncertain;
with Ricemath_Fluid_Particles;
--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  A sphere in a power-law fluid in creeping flow, and the gravity yield
--  number. Commonly quoted forms; no source text was read.
--  Floating point arithmetic uses IEEE semantics outside SPARK.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package Non_Newtonian with SPARK_Mode => Off is
   use N;
   package U is new Uncertain (Real, N);
   --  rho_fluid |v|**(2 - n) d**n / consistency. SI units.
   function Power_Law_Particle_Reynolds_Number
     (Velocity, Diameter, Rho_Fluid, Consistency, Flow_Index : Real)
      return Result;
   --  Cd = 24 X(n)/Re, factor of Acharya and others. 0 < Re <= 1,
   --  0.1 <= n <= 1.
   function Power_Law_Drag_Coefficient_Amu
     (Re, Flow_Index : Real) return Result;
   --  The same with the factor of Kawase and Moo-Young.
   function Power_Law_Drag_Coefficient_Kmy
     (Re, Flow_Index : Real) return Result;
   --  Creeping terminal velocity, m/s. Rho_Particle >= Rho_Fluid and the
   --  resulting Re at most 1.
   function Power_Law_Terminal_Velocity_Amu
     (Diameter, Rho_Particle, Rho_Fluid, Consistency, Flow_Index, G : Real)
      return Result;
   function Power_Law_Terminal_Velocity_Kmy
     (Diameter, Rho_Particle, Rho_Fluid, Consistency, Flow_Index, G : Real)
      return Result;
   --  yield_stress / (g d |rho_particle - rho_fluid|).
   function Gravity_Yield_Number
     (Yield_Stress, Diameter, Rho_Particle, Rho_Fluid, G : Real) return Result;
   --  Measured overloads: each input carries a standard deviation. The
   --  gradient is numeric. The plain functions do not change.
   function Power_Law_Particle_Reynolds_Number
     (Velocity, Diameter, Rho_Fluid, Consistency, Flow_Index : U.Measured)
      return U.Measured_Result;
   function Power_Law_Drag_Coefficient_Amu
     (Re, Flow_Index : U.Measured) return U.Measured_Result;
   function Power_Law_Drag_Coefficient_Kmy
     (Re, Flow_Index : U.Measured) return U.Measured_Result;
   function Power_Law_Terminal_Velocity_Amu
     (Diameter, Rho_Particle, Rho_Fluid, Consistency, Flow_Index, G :
        U.Measured) return U.Measured_Result;
   function Power_Law_Terminal_Velocity_Kmy
     (Diameter, Rho_Particle, Rho_Fluid, Consistency, Flow_Index, G :
        U.Measured) return U.Measured_Result;
   function Gravity_Yield_Number
     (Yield_Stress, Diameter, Rho_Particle, Rho_Fluid, G : U.Measured)
      return U.Measured_Result;
end Non_Newtonian;
