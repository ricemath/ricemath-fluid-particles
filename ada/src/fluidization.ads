with Uncertain;
with Ricemath_Fluid_Particles;

--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Fluidized bed relations. They use native elementary functions.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package Fluidization with SPARK_Mode => Off is
   use N;
   package U is new Uncertain (Real, N);
   --  e = (1.75 * 0.0408 / psi)**(1/3). No units. Range: 0 < psi <= 1.
   --  Errors: Invalid_Input(sphericity), Out_Of_Range(sphericity), No_Value.
   function Wen_Yu_Voidage_Inertial (Sphericity : Real) return Result;
   --  Root e of 150 (1 - e) = (2 * 33.7 / 0.0408) psi**2 e**3, by bisection.
   --  No units. Errors: Invalid_Input(sphericity), No_Value.
   function Wen_Yu_Voidage_Viscous (Sphericity : Real) return Result;
   --  dP = H (1 - e) (rho_p - rho_f) g. Units: m, 1, kg/m3, kg/m3, m/s2; Pa.
   --  Errors: Invalid_Input(height, voidage, rho_particle, rho_fluid, g),
   --  No_Value.
   function Fluidized_Bed_Pressure_Drop
     (Height, Voidage, Rho_Particle, Rho_Fluid, G : Real) return Result;
   --  H = H0 (1 - e0) / (1 - e). Units: m, 1, 1; m.
   --  Errors: Invalid_Input(height0, voidage0, voidage), No_Value.
   function Bed_Height_At_Voidage
     (Height0, Voidage0, Voidage : Real) return Result;
   --  Ergun root of the quadratic Ar = A Re + B Re**2. No units.
   --  Errors: Invalid_Input(ar, voidage, sphericity), No_Value.
   function Ergun_Minimum_Fluidization_Reynolds
     (Ar, Voidage, Sphericity : Real) return Result;
   --  Re = c2 Ar / (sqrt (c1**2 + c2 Ar) + c1). No units, Ar >= 0.
   --  Errors: Invalid_Input(ar), No_Value. The next seven use this fit.
   function Wen_Yu_Minimum_Fluidization_Reynolds (Ar : Real) return Result;
   function Chitester_Minimum_Fluidization_Reynolds (Ar : Real) return Result;
   function Grace_Minimum_Fluidization_Reynolds (Ar : Real) return Result;
   function Richardson_Minimum_Fluidization_Reynolds (Ar : Real) return Result;
   function Saxena_Vogel_Minimum_Fluidization_Reynolds
     (Ar : Real) return Result;
   function Babu_Minimum_Fluidization_Reynolds (Ar : Real) return Result;
   function Thonglimp_Minimum_Fluidization_Reynolds (Ar : Real) return Result;
   --  Ergun inverse: superficial velocity for a pressure gradient G (Pa/m).
   --  Units: m, 1, Pa/m, kg/m3, Pa s; result m/s. Zero at G = 0.
   --  Errors: Invalid_Input(diameter, voidage, gradient, rho_fluid, mu),
   --  No_Value.
   function Ergun_Superficial_Velocity
     (Diameter, Voidage, Gradient, Rho_Fluid, Mu : Real) return Result;
   --  Ergun gradient (m/(e3)) (v/d) (150 mu m/d + 1.75 rho v), m = 1 - e.
   --  Units: m, 1, m/s, kg/m3, Pa s; result Pa/m. Velocity >= 0.
   --  Errors: Invalid_Input(diameter, voidage, velocity, rho_fluid, mu),
   --  No_Value.
   function Ergun_Pressure_Gradient
     (Diameter, Voidage, Velocity, Rho_Fluid, Mu : Real) return Result;
   --  KTA gradient (160/Re' + 3 Re'**-0.1) (m/e3) rho v (v/d).
   --  Same units. Range: 0.36 <= voidage <= 0.42, 1 <= Re' <= 1e5.
   --  Errors: Invalid_Input(as Ergun), Out_Of_Range(voidage, velocity),
   --  No_Value.
   function Kta_Pressure_Gradient
     (Diameter, Voidage, Velocity, Rho_Fluid, Mu : Real) return Result;
   --  Kozeny-Carman gradient (m/e3) (v/d) (180 mu m/d). Same units.
   --  Range: Re' <= 10. Errors: Invalid_Input(as Ergun),
   --  Out_Of_Range(velocity), No_Value.
   function Kozeny_Carman_Pressure_Gradient
     (Diameter, Voidage, Velocity, Rho_Fluid, Mu : Real) return Result;
   --  Measured overloads: each input carries a standard deviation. The
   --  gradient is numeric. The plain functions do not change.
   function Wen_Yu_Voidage_Inertial
     (Sphericity : U.Measured) return U.Measured_Result;
   function Wen_Yu_Voidage_Viscous
     (Sphericity : U.Measured) return U.Measured_Result;
   function Fluidized_Bed_Pressure_Drop
     (Height, Voidage, Rho_Particle, Rho_Fluid, G : U.Measured)
      return U.Measured_Result;
   function Bed_Height_At_Voidage
     (Height0, Voidage0, Voidage : U.Measured) return U.Measured_Result;
   function Ergun_Minimum_Fluidization_Reynolds
     (Ar, Voidage, Sphericity : U.Measured) return U.Measured_Result;
   function Wen_Yu_Minimum_Fluidization_Reynolds
     (Ar : U.Measured) return U.Measured_Result;
   function Chitester_Minimum_Fluidization_Reynolds
     (Ar : U.Measured) return U.Measured_Result;
   function Grace_Minimum_Fluidization_Reynolds
     (Ar : U.Measured) return U.Measured_Result;
   function Richardson_Minimum_Fluidization_Reynolds
     (Ar : U.Measured) return U.Measured_Result;
   function Saxena_Vogel_Minimum_Fluidization_Reynolds
     (Ar : U.Measured) return U.Measured_Result;
   function Babu_Minimum_Fluidization_Reynolds
     (Ar : U.Measured) return U.Measured_Result;
   function Thonglimp_Minimum_Fluidization_Reynolds
     (Ar : U.Measured) return U.Measured_Result;
   function Ergun_Superficial_Velocity
     (Diameter, Voidage, Gradient, Rho_Fluid, Mu : U.Measured)
      return U.Measured_Result;
   function Ergun_Pressure_Gradient
     (Diameter, Voidage, Velocity, Rho_Fluid, Mu : U.Measured)
      return U.Measured_Result;
   function Kta_Pressure_Gradient
     (Diameter, Voidage, Velocity, Rho_Fluid, Mu : U.Measured)
      return U.Measured_Result;
   function Kozeny_Carman_Pressure_Gradient
     (Diameter, Voidage, Velocity, Rho_Fluid, Mu : U.Measured)
      return U.Measured_Result;
end Fluidization;
