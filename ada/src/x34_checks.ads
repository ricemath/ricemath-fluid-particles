with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;
--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  The input checks of the Rust crate, in the same order.
--  Floating point arithmetic uses IEEE semantics outside SPARK.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package X34_Checks with SPARK_Mode => Off is
   use N;
   Pass : constant Result := (True, 0, 0, Invalid_Input, 0.0);
   --  The first failure of two checks.
   function Both (A, B : Result) return Result
   is (if A.Success then B else A);
   function Finite (Name : String; V : Real) return Result
   is (if Is_Finite (V)
       then Pass
       else Failure (Invalid_Input, Name, "must be finite"));
   function Non_Negative (Name : String; V : Real) return Result
   is (if Is_Finite (V) and then V < Zero
       then Failure (Invalid_Input, Name, "must be at least 0")
       else Finite (Name, V));
   function Positive_Value (Name : String; V : Real) return Result
   is (if V = Zero
       then Failure (Invalid_Input, Name, "must be greater than 0")
       else Non_Negative (Name, V));
end X34_Checks;
