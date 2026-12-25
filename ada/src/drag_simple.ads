with Uncertain;
with Ricemath_Fluid_Particles;

--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Explicit sphere drag fits. They use native elementary functions.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package Drag_Simple with SPARK_Mode => Off is
   use N;
   package U is new Uncertain (Real, N);
   --  Cd = 24/Re (1 + 0.27 Re)**0.43 - 0.47 (1 - exp (-0.04 Re**0.38)).
   --  No units. Range: 0 < Re <= 2e5.
   --  Errors: Invalid_Input(re), Out_Of_Range(re), No_Value.
   function Cheng_Drag_Coefficient (Re : Real) return Result;
   --  Cd = (2.49 Re**-0.328 + 0.34 Re**0.067)**3.18. Range: 0 < Re <= 1e5.
   --  No units. Errors: Invalid_Input(re), Out_Of_Range(re), No_Value.
   function Khan_Richardson_Drag_Coefficient (Re : Real) return Result;
   --  Swamee-Ojha form: Cd = (24/Re) (1+R)**0.625 (1+Q)**0.25.
   --  No units. Range: 0 < Re <= 1.5e5.
   --  Errors: Invalid_Input(re), Out_Of_Range(re), No_Value.
   function Swamee_Ojha_Drag_Coefficient (Re : Real) return Result;
   --  Cd = 24/Re + 3/sqrt (Re) + 0.34. Range: 0 < Re <= 2e5.
   --  No units. Errors: Invalid_Input(re), Out_Of_Range(re), No_Value.
   function Rouse_Drag_Coefficient (Re : Real) return Result;
   --  Cd = 24/Re + 1.5. Range: 0 < Re <= 2e5.
   --  No units. Errors: Invalid_Input(re), Out_Of_Range(re), No_Value.
   function Engelund_Hansen_Drag_Coefficient (Re : Real) return Result;
   --  Cd = 24/Re + 7.3/(1 + sqrt (Re)) + 0.25. Range: 0 < Re <= 2e5.
   --  No units. Errors: Invalid_Input(re), Out_Of_Range(re), No_Value.
   function Graf_Drag_Coefficient (Re : Real) return Result;
   --  Rational fit Cd = (3808/681) A / B / Re. Range: 0 < Re <= 118300.
   --  No units. Errors: Invalid_Input(re), Out_Of_Range(re), No_Value.
   function Mikhailov_Freire_Drag_Coefficient (Re : Real) return Result;
   --  f = (2/3 + k) / (1 + k) for the viscosity ratio k >= 0. No units.
   --  Errors: Invalid_Input(viscosity_ratio), No_Value.
   function Hadamard_Rybczynski_Factor (Viscosity_Ratio : Real) return Result;
   --  Cd = f * 24/Re with f the Hadamard-Rybczynski factor. No units.
   --  Range: 0 < Re <= 1, viscosity ratio >= 0.
   --  Errors: Invalid_Input(re, viscosity_ratio), Out_Of_Range(re), No_Value.
   function Hadamard_Rybczynski_Drag_Coefficient
     (Re, Viscosity_Ratio : Real) return Result;
   --  v = Stokes velocity / f, f from mu_particle / mu. Magnitude, m/s.
   --  Units: m, kg/m3, kg/m3, Pa s, Pa s, m/s2. mu_particle may be 0.
   --  Errors: Invalid_Input(diameter, rho_particle, rho_fluid, mu,
   --  mu_particle, g), Out_Of_Range(re), No_Value.
   function Hadamard_Rybczynski_Terminal_Velocity
     (Diameter, Rho_Particle, Rho_Fluid, Mu, Mu_Particle, G : Real)
      return Result;
   --  Shape laws, ported from the Rust crate. Re is checked first.
   --  Sphericity must be in (0, 1] and at least the limit of the law.
   --  Errors: Invalid_Input, Out_Of_Range, No_Value.
   function Haider_Levenspiel_Shape_Drag_Coefficient
     (Re, Sphericity : Real) return Result;
   function Ganser_Drag_Coefficient (Re, Sphericity : Real) return Result;
   function Holzer_Sommerfeld_Drag_Coefficient
     (Re, Sphericity, Crosswise_Sphericity : Real) return Result;
   function Tran_Cong_Drag_Coefficient
     (Re, Diameter_Ratio, Circularity : Real) return Result;
   --  Measured overloads: each input carries a standard deviation. The
   --  gradient is numeric. The plain functions do not change.
   function Cheng_Drag_Coefficient (Re : U.Measured) return U.Measured_Result;
   function Khan_Richardson_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result;
   function Swamee_Ojha_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result;
   function Rouse_Drag_Coefficient (Re : U.Measured) return U.Measured_Result;
   function Engelund_Hansen_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result;
   function Graf_Drag_Coefficient (Re : U.Measured) return U.Measured_Result;
   function Mikhailov_Freire_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result;
   function Hadamard_Rybczynski_Factor
     (Viscosity_Ratio : U.Measured) return U.Measured_Result;
   function Hadamard_Rybczynski_Drag_Coefficient
     (Re, Viscosity_Ratio : U.Measured) return U.Measured_Result;
   function Hadamard_Rybczynski_Terminal_Velocity
     (Diameter, Rho_Particle, Rho_Fluid, Mu, Mu_Particle, G : U.Measured)
      return U.Measured_Result;
   --  Measured overloads: each input carries a standard deviation. The
   --  gradient is numeric. The plain functions do not change.
   function Haider_Levenspiel_Shape_Drag_Coefficient
     (Re, Sphericity : U.Measured) return U.Measured_Result;
   function Ganser_Drag_Coefficient
     (Re, Sphericity : U.Measured) return U.Measured_Result;
   function Holzer_Sommerfeld_Drag_Coefficient
     (Re, Sphericity, Crosswise_Sphericity : U.Measured)
      return U.Measured_Result;
   function Tran_Cong_Drag_Coefficient
     (Re, Diameter_Ratio, Circularity : U.Measured) return U.Measured_Result;
end Drag_Simple;
