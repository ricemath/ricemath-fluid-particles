with Ricemath_Fluid_Particles;
with Uncertain;

--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Floating point formulas use native elementary functions.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package Drag_Basic with SPARK_Mode => Off is
   use N;
   package U is new Uncertain (Real, N);
   --  Cd = 24/Re. Range: 0 < Re <= 1.
   --  No units. Errors: Invalid_Input(re), Out_Of_Range(re), No_Value.
   function Stokes_Drag_Coefficient (Re : Real) return Result;
   --  Cd = 24/Re + 4.5. Range: 0 < Re <= 5.
   --  No units. Errors: Invalid_Input(re), Out_Of_Range(re), No_Value.
   function Oseen_Drag_Coefficient (Re : Real) return Result;
   --  Cd = (24/Re)(1 + 0.15 Re**0.687). Range: 0 < Re <= 1000.
   --  No units. Errors: Invalid_Input(re), Out_Of_Range(re), No_Value.
   function Schiller_Naumann_Drag_Coefficient (Re : Real) return Result;
   --  Measured overloads: Re carries a standard deviation in its own unit.
   --  The plain functions above do not change.
   function Stokes_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result;
   function Oseen_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result;
   function Schiller_Naumann_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result;
   function Stokes_Drag_Coefficient
     (Re : U.Measured; Corr : U.Correlation) return U.Measured_Result;
end Drag_Basic;
