with Ricemath_Fluid_Particles;
--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Floating point arithmetic uses IEEE semantics outside SPARK.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package Numbers with SPARK_Mode => Off is
   use N;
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
end Numbers;
