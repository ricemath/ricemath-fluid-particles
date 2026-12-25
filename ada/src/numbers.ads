with Uncertain;
with Ricemath_Fluid_Particles;
--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Floating point arithmetic uses IEEE semantics outside SPARK.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package Numbers with SPARK_Mode => Off is
   use N;
   package U is new Uncertain (Real, N);
   --  Re = rho_fluid |velocity| diameter / mu. Result has no units.
   --  SI inputs: m/s, m, kg/m3, Pa s. Velocity may have either sign.
   --  Errors: Invalid_Input(velocity, diameter, rho_fluid, mu), No_Value.
   function Particle_Reynolds_Number
     (Velocity, Diameter, Rho_Fluid, Mu : Real) return Result;
   --  Re' = Re / (1 - voidage). Same units as particle Re; 0 < voidage < 1.
   --  Errors: Invalid_Input(velocity, diameter, rho_fluid, mu, voidage),
   --  No_Value. Checks follow the argument order.
   function Packed_Bed_Reynolds_Number
     (Velocity, Diameter, Rho_Fluid, Mu, Voidage : Real) return Result;
   --  Ar = g diameter**3 rho_fluid |rho_particle - rho_fluid| / mu**2.
   --  SI inputs: m, kg/m3, kg/m3, Pa s, m/s2. Result has no units.
   --  Errors: Invalid_Input(diameter, rho_particle, rho_fluid, mu, g),
   --  No_Value. All inputs must be finite and positive.
   function Archimedes_Number
     (Diameter, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result;
   --  d* = d (g rho_fluid |rho_particle - rho_fluid| / mu**2)**(1/3).
   --  SI inputs: m, kg/m3, kg/m3, Pa s, m/s2. Result has no units.
   --  Errors: Invalid_Input(diameter, rho_particle, rho_fluid, mu, g),
   --  No_Value.
   function Dimensionless_Diameter
     (Diameter, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result;
   --  v* = |v| (rho_fluid**2 / (g mu |rho_particle - rho_fluid|))**(1/3).
   --  SI inputs: m/s, kg/m3, kg/m3, Pa s, m/s2. Result has no units.
   --  Errors: Invalid_Input(velocity, rho_particle, rho_fluid, mu, g),
   --  No_Value (equal densities, or overflow).
   function Dimensionless_Velocity
     (Velocity, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result;
   --  w* = d*2 / (c1 + sqrt (0.75 c2 d*3)). No units; d* >= 0, c1, c2 > 0.
   --  Errors: Invalid_Input(d_star, c1, c2), No_Value.
   function Ferguson_Church_Dimensionless_Velocity
     (D_Star, C1, C2 : Real) return Result;
   --  St = rho_particle d**2 |v| / (18 mu L). No units.
   --  Units: m/s, m, kg/m3, Pa s, m. Velocity may have either sign.
   --  Errors: Invalid_Input(velocity, diameter, rho_particle, mu, length),
   --  No_Value.
   function Stokes_Number
     (Velocity, Diameter, Rho_Particle, Mu, Length : Real) return Result;
   --  Measured overloads: each input carries a standard deviation. The
   --  gradient is numeric. The plain functions do not change.
   function Particle_Reynolds_Number
     (Velocity, Diameter, Rho_Fluid, Mu : U.Measured) return U.Measured_Result;
   function Packed_Bed_Reynolds_Number
     (Velocity, Diameter, Rho_Fluid, Mu, Voidage : U.Measured)
      return U.Measured_Result;
   function Archimedes_Number
     (Diameter, Rho_Particle, Rho_Fluid, Mu, G : U.Measured)
      return U.Measured_Result;
   function Dimensionless_Diameter
     (Diameter, Rho_Particle, Rho_Fluid, Mu, G : U.Measured)
      return U.Measured_Result;
   function Dimensionless_Velocity
     (Velocity, Rho_Particle, Rho_Fluid, Mu, G : U.Measured)
      return U.Measured_Result;
   function Ferguson_Church_Dimensionless_Velocity
     (D_Star, C1, C2 : U.Measured) return U.Measured_Result;
   function Stokes_Number
     (Velocity, Diameter, Rho_Particle, Mu, Length : U.Measured)
      return U.Measured_Result;
   --  Measured overloads: each input carries a standard deviation. The
   --  gradient is numeric. The plain functions do not change.
end Numbers;
