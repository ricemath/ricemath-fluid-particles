with Ricemath_Fluid_Particles;

--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Fluidized bed relations. They use native elementary functions.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package Fluidization with SPARK_Mode => Off is
   use N;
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
end Fluidization;
