with Uncertain;
with Ricemath_Fluid_Particles;
--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Float arithmetic uses native elementary functions, outside SPARK.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package Hindered with SPARK_Mode => Off is
   use N;
   package U is new Uncertain (Real, N);
   --  n = 4.65 + 19.5 w (Re < 0.2); (4.35 + 17.5 w) Re**-0.03 (Re < 1);
   --  (4.45 + 18 w) Re**-0.1 (Re < 200); 4.45 Re**-0.1 (Re < 500); 2.39.
   --  No units. Re >= 0, 0 <= w < 1.
   --  Errors: Invalid_Input(re, wall_ratio), No_Value.
   function Richardson_Zaki_Exponent (Re, Wall_Ratio : Real) return Result;
   --  n = (5.1 + 2.7 a) / (1 + a), a = 0.1 Re**0.9. No units. Re >= 0.
   --  Errors: Invalid_Input(re), No_Value.
   function Garside_Al_Dibouni_Exponent (Re : Real) return Result;
   --  n = (4.7 + 0.41 b) / (1 + 0.175 b), b = Re**0.75. No units. Re >= 0.
   --  Errors: Invalid_Input(re), No_Value.
   function Rowe_Exponent (Re : Real) return Result;
   --  v = v_terminal * voidage**n. Units: m/s, 1, 1; m/s. Sign is kept.
   --  Errors: Invalid_Input(v_terminal, voidage, n), No_Value.
   function Hindered_Settling_Velocity
     (V_Terminal, Voidage, Exponent : Real) return Result;
   --  e = (velocity / v_terminal)**(1/n). Units: m/s, m/s, 1; 1.
   --  Errors: Invalid_Input(velocity, v_terminal, n), No_Value (carried out).
   function Expanded_Bed_Voidage
     (Velocity, V_Terminal, Exponent : Real) return Result;
   --  f = ((1 - l) / (1 - 0.475 l))**4. No units. 0 <= l < 1.
   --  Errors: Invalid_Input(wall_ratio), No_Value.
   function Francis_Wall_Factor (Wall_Ratio : Real) return Result;
   --  f = (1 - 2.105 l + 2.0865 l**3 - 1.7068 l**5 + 0.72603 l**6)
   --  / (1 - 0.75857 l**5). No units. 0 <= l < 1.
   --  Errors: Invalid_Input(wall_ratio), No_Value.
   function Haberman_Sayre_Wall_Factor (Wall_Ratio : Real) return Result;
   --  f = 1 - l**1.5. No units. 0 <= l < 1.
   --  Errors: Invalid_Input(wall_ratio), No_Value.
   function Munroe_Wall_Factor (Wall_Ratio : Real) return Result;
   --  f = ((1 - l) / (1 - 0.33 l))**a, a = (3.3 + 0.085 Re) / (1 + 0.1 Re).
   --  No units. Re >= 0, 0 <= l < 1.
   --  Errors: Invalid_Input(re, wall_ratio), No_Value.
   function Di_Felice_Wall_Factor (Re, Wall_Ratio : Real) return Result;
   --  Measured overloads: each input carries a standard deviation. The
   --  gradient is numeric. The plain functions do not change.
   function Richardson_Zaki_Exponent
     (Re, Wall_Ratio : U.Measured) return U.Measured_Result;
   function Garside_Al_Dibouni_Exponent
     (Re : U.Measured) return U.Measured_Result;
   function Rowe_Exponent (Re : U.Measured) return U.Measured_Result;
   function Hindered_Settling_Velocity
     (V_Terminal, Voidage, Exponent : U.Measured) return U.Measured_Result;
   function Expanded_Bed_Voidage
     (Velocity, V_Terminal, Exponent : U.Measured) return U.Measured_Result;
   function Francis_Wall_Factor
     (Wall_Ratio : U.Measured) return U.Measured_Result;
   function Haberman_Sayre_Wall_Factor
     (Wall_Ratio : U.Measured) return U.Measured_Result;
   function Munroe_Wall_Factor
     (Wall_Ratio : U.Measured) return U.Measured_Result;
   function Di_Felice_Wall_Factor
     (Re, Wall_Ratio : U.Measured) return U.Measured_Result;
end Hindered;
