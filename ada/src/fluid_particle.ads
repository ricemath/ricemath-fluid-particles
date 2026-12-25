with Uncertain;
with Ricemath_Fluid_Particles;
--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Bubbles and drops. Commonly quoted forms; no source text was read.
--  Floating point arithmetic uses IEEE semantics outside SPARK.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package Fluid_Particle with SPARK_Mode => Off is
   use N;
   package U is new Uncertain (Real, N);
   --  g |rho_particle - rho_fluid| d**2 / surface_tension. SI units.
   function Eotvos_Number
     (Diameter, Rho_Particle, Rho_Fluid, Surface_Tension, G : Real)
      return Result;
   --  g mu**4 |drho| / (rho_fluid**2 surface_tension**3).
   function Morton_Number
     (Rho_Particle, Rho_Fluid, Mu, Surface_Tension, G : Real) return Result;
   --  sqrt(2 sigma/(rho_fluid d) + g d/2), m/s.
   function Mendelson_Bubble_Velocity
     (Diameter, Rho_Fluid, Surface_Tension, G : Real) return Result;
   --  (2/3) sqrt(g R), m/s.
   function Davies_Taylor_Bubble_Velocity
     (Curvature_Radius, G : Real) return Result;
   --  Tomiyama and others, pure system. Re > 0, Eo >= 0.
   function Bubble_Drag_Coefficient_Tomiyama_Clean
     (Re, Eotvos : Real) return Result;
   --  Tomiyama and others, contaminated system. Re > 0, Eo >= 0.
   function Bubble_Drag_Coefficient_Tomiyama_Contaminated
     (Re, Eotvos : Real) return Result;
   --  (2/3) sqrt(Eo). Eo > 0.
   function Distorted_Drag_Coefficient_Ishii_Zuber
     (Eotvos : Real) return Result;
   --  Grace and others, contaminated system, m/s. Mo < 1e-3, Eo < 40,
   --  H > 2 and Re > 0.1.
   function Grace_Terminal_Velocity
     (Diameter, Rho_Particle, Rho_Fluid, Mu, Surface_Tension, G : Real)
      return Result;
   --  Measured overloads: each input carries a standard deviation. The
   --  gradient is numeric. The plain functions do not change.
   function Eotvos_Number
     (Diameter, Rho_Particle, Rho_Fluid, Surface_Tension, G : U.Measured)
      return U.Measured_Result;
   function Morton_Number
     (Rho_Particle, Rho_Fluid, Mu, Surface_Tension, G : U.Measured)
      return U.Measured_Result;
   function Mendelson_Bubble_Velocity
     (Diameter, Rho_Fluid, Surface_Tension, G : U.Measured)
      return U.Measured_Result;
   function Davies_Taylor_Bubble_Velocity
     (Curvature_Radius, G : U.Measured) return U.Measured_Result;
   function Bubble_Drag_Coefficient_Tomiyama_Clean
     (Re, Eotvos : U.Measured) return U.Measured_Result;
   function Bubble_Drag_Coefficient_Tomiyama_Contaminated
     (Re, Eotvos : U.Measured) return U.Measured_Result;
   function Distorted_Drag_Coefficient_Ishii_Zuber
     (Eotvos : U.Measured) return U.Measured_Result;
   function Grace_Terminal_Velocity
     (Diameter, Rho_Particle, Rho_Fluid, Mu, Surface_Tension, G : U.Measured)
      return U.Measured_Result;
end Fluid_Particle;
