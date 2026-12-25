with Ricemath_Fluid_Particles;
with Uncertain;

--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Floating point formulas use native elementary functions.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package Drag_Curve with SPARK_Mode => Off is
   use N;
   package U is new Uncertain (Real, N);
   --  Cd = (24/Re)(1+0.152 Re**0.677)+0.417/(1+5070 Re**(-0.94)).
   --  No units. Errors: Invalid_Input(re), Out_Of_Range(re), No_Value.
   function Clift_Gauvin_Drag_Coefficient (Re : Real) return Result;
   --  Cd = (24/Re)(1+0.1806 Re**0.6459)+0.4251 Re/(Re+6880.95).
   --  No units. Errors: Invalid_Input(re), Out_Of_Range(re), No_Value.
   function Haider_Levenspiel_Drag_Coefficient (Re : Real) return Result;
   --  Cd = 24/Re+2.6a/(1+a**1.52)+0.411x**0.06/(1+x**8)
   --  + Re**0.8/461000, a=Re/5, x=Re/263000.
   --  No units. Errors: Invalid_Input(re), Out_Of_Range(re), No_Value.
   function Morrison_Drag_Coefficient (Re : Real) return Result;
   --  Cd = (1/(1/(p1+p2)+1/p3)+p4)**0.1.
   --  p1=(24/Re)**10+(21 Re**(-0.67))**10
   --     +(4 Re**(-0.33))**10+0.4**10;
   --  p2=1/((0.148 Re**0.11)**(-10)+0.5**(-10));
   --  p3=(1.57e8 Re**(-1.625))**10;
   --  p4=1/((6e-17 Re**2.63)**(-10)+0.2**(-10)).
   --  No units. Errors: Invalid_Input(re), Out_Of_Range(re), No_Value.
   function Almedeij_Drag_Coefficient (Re : Real) return Result;
   --  Cd = 1-0.5 exp(0.182)+10.11 Re**(-2/3) exp(0.952 Re**(-1/4))
   --  -0.03859 Re**(-4/3) exp(1.30 Re**(-1/2))
   --  +0.037e-4 Re exp(-0.125e-4 Re)
   --  -0.116e-10 Re**2 exp(-0.444e-5 Re).
   --  No units. Errors: Invalid_Input(re), Out_Of_Range(re), No_Value.
   function Ceylan_Drag_Coefficient (Re : Real) return Result;
   --  Measured overloads: Re carries a standard deviation. The gradient is
   --  the exact derivative of the formula. The plain functions do not change.
   function Clift_Gauvin_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result;
   function Haider_Levenspiel_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result;
   function Morrison_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result;
   function Almedeij_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result;
   function Ceylan_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result;
end Drag_Curve;
