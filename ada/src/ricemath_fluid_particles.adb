--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

package body Ricemath_Fluid_Particles with SPARK_Mode => On is
   --  IEEE values and elementary functions require floating point semantics.
   package body Numerics with SPARK_Mode => Off is
      function Nan return Real is
         Z : Real := 0.0 with Volatile;
      begin
         return Z / Z;
      end Nan;
      function Infinity return Real is
         Z : Real := 0.0 with Volatile;
      begin
         return 1.0 / Z;
      end Infinity;
      function Exp_M1 (X : Real) return Real is
         Term : Real := X;
         Sum  : Real := X;
         Next : Real;
      begin
         if abs X > 0.5 then
            return Math.Exp (X) - 1.0;
         end if;
         for K in 2 .. 64 loop
            Term := Term * X / Real (K);
            Next := Sum + Term;
            exit when Next = Sum;
            Sum := Next;
         end loop;
         return Sum;
      end Exp_M1;
   end Numerics;
end Ricemath_Fluid_Particles;
