--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
with Fixture_Reader;
with Ricemath_Fluid_Particles;

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
   --  Replay uses binary floating point bounds, outside the SPARK proof subset.
package Fixture_Replay with SPARK_Mode => Off is
   type Report is record
      Rows, Error_Rows, X_Rows, Mono_Steps, Failures : Natural := 0;
      Worst                                          : Long_Float := 0.0;
   end record;
   function Within (Error, Bound : Long_Float) return Boolean;
   function Run
     (Data     : Fixture_Reader.Table;
      Name     : String;
      Evaluate :
        not null access function (Row : Fixture_Reader.Fields) return N.Result)
      return Report;
end Fixture_Replay;
