with Ricemath_Fluid_Particles;

--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Floating point arithmetic uses IEEE semantics outside SPARK.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package Law with SPARK_Mode => Off is
   use N;
   --  Inclusive upper Reynolds limit of the law, no units. It does not
   --  depend on sphericity and checks no input. Errors: none.
   function Re_Max (Item : Drag_Law) return Real;
   --  Cd(Re) of the selected law, no units, with the arithmetic and
   --  errors of that law. Errors: Invalid_Input(re), Out_Of_Range(re),
   --  No_Value. Shape laws (not yet ported: Drag_Shape) give No_Value.
   function Drag_Coefficient (Item : Drag_Law; Re : Real) return Result;
   --  v = Re mu / (rho_fluid d) from Terminal_Velocity with the Re limit
   --  of the law. Inputs: m, kg/m3, kg/m3, Pa s, m/s2. Speed in m/s.
   --  Errors: those of Terminal_Velocity; law errors pass unchanged.
   function Settling_Velocity
     (Item                                     : Drag_Law;
      Diameter, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result;
end Law;
