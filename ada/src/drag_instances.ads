with Drag_Basic;
with Drag_Curve;
with Ricemath_Fluid_Particles;

--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  These instances contain floating point arithmetic.

package Drag_Instances
  with SPARK_Mode => Off
is
   package Single_Basic is new
     Drag_Basic (Float, Ricemath_Fluid_Particles.Single);
   package Double_Basic is new
     Drag_Basic (Long_Float, Ricemath_Fluid_Particles.Double);
   package Single_Curve is new
     Drag_Curve (Float, Ricemath_Fluid_Particles.Single);
   package Double_Curve is new
     Drag_Curve (Long_Float, Ricemath_Fluid_Particles.Double);
end Drag_Instances;
