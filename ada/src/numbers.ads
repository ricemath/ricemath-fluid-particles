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
   --  d_star = d (g rho_f |rho_p-rho_f| / mu**2)**(1/3). No units.
   --  SI inputs: m, kg/m3, kg/m3, Pa s, m/s2; all finite and positive.
   --  Errors: Invalid_Input in argument order, No_Value on overflow.
   function Dimensionless_Diameter
     (Diameter, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result;
   --  v_star = |v| (rho_f**2 / (g mu |rho_p-rho_f|))**(1/3). No units.
   --  SI inputs: m/s, kg/m3, kg/m3, Pa s, m/s2; signed finite velocity.
   --  Other inputs positive. Errors: Invalid_Input in argument order;
   --  No_Value on equal densities or overflow.
   function Dimensionless_Velocity
     (Velocity, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result;
   --  St = rho_p d**2 |v| / (18 mu length). No units.
   --  SI inputs: m/s, m, kg/m3, Pa s, m; signed finite velocity.
   --  Other inputs positive. Errors: Invalid_Input in order, No_Value.
   function Stokes_Number
     (Velocity, Diameter, Rho_Particle, Mu, Length : Real) return Result;
   --  w = d_star**2 / (c1 + sqrt(0.75 c2 d_star**3)). No units.
   --  d_star >= 0; c1, c2 > 0. Inputs must be finite.
   --  Errors: Invalid_Input(d_star, c1, c2), No_Value on overflow.
   function Ferguson_Church_Dimensionless_Velocity
     (D_Star, C1, C2 : Real) return Result;
end Numbers;
