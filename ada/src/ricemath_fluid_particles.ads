with Ada.Numerics.Generic_Elementary_Functions;

--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

package Ricemath_Fluid_Particles
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";
   type Error_Kind is (Invalid_Input, Out_Of_Range, No_Value, No_Convergence);
   --  Length discriminants preserve the full text without heap allocation.
   type Error
     (Kind          : Error_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Invalid_Input | Out_Of_Range =>
            Name : String (1 .. Name_Length);

         when No_Value | No_Convergence =>
            null;
      end case;
   end record;
   --  Reserve room for the prefix, separator, and both detail fields.
   function Display (Item : Error) return String
   is (case Item.Kind is
         when Invalid_Input  =>
           "invalid input " & Item.Name & ": " & Item.Reason,
         when Out_Of_Range   =>
           "out of range " & Item.Name & ": " & Item.Reason,
         when No_Value       => "no value: " & Item.Reason,
         when No_Convergence => "no convergence: " & Item.Reason)
   with
     Pre =>
       Item.Reason_Length <= Natural'Last - 32
       and then Item.Name_Length <= Natural'Last - 32 - Item.Reason_Length;
   --  Real conversions and future arithmetic use floating point semantics.
   generic
      type Real is digits <>;
   package Numerics with SPARK_Mode => Off is
      type Result
        (Success       : Boolean;
         Name_Length   : Natural;
         Reason_Length : Natural;
         Kind          : Error_Kind)
      is record
         case Success is
            when True =>
               Value : Real;

            when False =>
               Problem : Error (Kind, Name_Length, Reason_Length);
         end case;
      end record;
      --  The parameter rounds each Rust f64 constant before conversion.
      function F64 (C64 : Long_Float) return Real
      is (Real (C64));
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      Zero                                   : constant Real := 0.0;
      One                                    : constant Real := 1.0;
      Two                                    : constant Real := 2.0;
      Half                                   : constant Real := 0.5;
      Epsilon                                : constant Real :=
        Real'Model_Epsilon;
      Max_Value                              : constant Real := Real'Last;
      Min_Positive                           : constant Real :=
        Real'Model_Small;
      Mantissa_Digits                        : constant Positive :=
        Real'Machine_Mantissa;
      function To_F64 (X : Real) return Long_Float
      is (Long_Float (X));
      function Absolute (X : Real) return Real
      is (abs X);
      function Minimum (X, Y : Real) return Real
      is (if X < Y then X else Y);
      function Maximum (X, Y : Real) return Real
      is (if X > Y then X else Y);
      function Is_Nan (X : Real) return Boolean
      is (X /= X);
      function Is_Finite (X : Real) return Boolean
      is (X >= -Real'Last and then X <= Real'Last);
      function Exp (X : Real) return Real renames Math.Exp;
      --  Correct exp(x)-1 by x/log(exp(x)) near zero to avoid cancellation.
      function Exp_M1 (X : Real) return Real
      is (if X = 0.0
          then X
          elsif abs X <= 0.5
          then
            (if Math.Exp (X) = 1.0
             then X
             else (Math.Exp (X) - 1.0) * (X / Math.Log (Math.Exp (X))))
          else Math.Exp (X) - 1.0);
      --  A function call keeps IEEE division out of static expressions.
      function Divide (X, Y : Real) return Real
      is (X / Y);
      function Nan return Real
      is (Divide (0.0, 0.0));
      function Infinity return Real
      is (Divide (1.0, 0.0));
      --  The next four follow IEEE results where Ada raises an exception.
      function Sqrt (X : Real) return Real
      is (if X < 0.0 or else Is_Nan (X) then Nan else Math.Sqrt (X));
      function Ln (X : Real) return Real
      is (if Is_Nan (X) or else X < 0.0
          then Nan
          elsif X = 0.0
          then -Infinity
          else Math.Log (X));
      function Log10 (X : Real) return Real
      is (if Is_Nan (X) or else X < 0.0
          then Nan
          elsif X = 0.0
          then -Infinity
          else Math.Log (X, 10.0));
      function Powf (X, Power : Real) return Real
      is (if Power = 0.0
          then 1.0
          elsif Is_Nan (X) or else Is_Nan (Power)
          then Nan
          elsif X = 0.0
          then (if Power < 0.0 then Infinity else 0.0)
          elsif X < 0.0
          then
            (if Real'Floor (Power) /= Power
             then Nan
             elsif Real'Remainder (Power, 2.0) = 0.0
             then Math."**" (-X, Power)
             else -Math."**" (-X, Power))
          else Math."**" (X, Power));
      --  Shared Rust checks. A successful check carries no computed value.
      function Failure (Kind : Error_Kind; Name, Reason : String) return Result
      is ((False,
           (if Kind in Invalid_Input | Out_Of_Range then Name'Length else 0),
           Reason'Length,
           Kind,
           (case Kind is
              when Invalid_Input  =>
                (Invalid_Input, Name'Length, Reason'Length, Reason, Name),
              when Out_Of_Range   =>
                (Out_Of_Range, Name'Length, Reason'Length, Reason, Name),
              when No_Value       => (No_Value, 0, Reason'Length, Reason),
              when No_Convergence =>
                (No_Convergence, 0, Reason'Length, Reason))));
      function Check_Reynolds (Re, Upper : Real) return Result
      is (if not Is_Finite (Re)
          then Failure (Invalid_Input, "re", "must be finite")
          elsif Re < 0.0
          then Failure (Invalid_Input, "re", "must be at least 0")
          elsif Re = 0.0
          then Failure (Invalid_Input, "re", "must be greater than 0")
          elsif Re > Upper
          then
            Failure
              (Out_Of_Range,
               "re",
               "above the upper end of the stated range of the correlation")
          else (True, 0, 0, Invalid_Input, 0.0));
      function Value (X : Real) return Result
      is (if Is_Finite (X)
          then (True, 0, 0, Invalid_Input, X)
          else
            Failure
              (No_Value, "", "the result is not a finite value of the type"));
      Stokes_Re_Max                          : constant Real := F64 (1.0);
      Oseen_Re_Max                           : constant Real := F64 (5.0);
      Schiller_Naumann_Re_Max                : constant Real := F64 (1000.0);
      Clift_Gauvin_Re_Max                    : constant Real := F64 (3.0e5);
      Haider_Levenspiel_Re_Max               : constant Real := F64 (2.6e5);
      Morrison_Re_Max                        : constant Real := F64 (1.0e6);
      Almedeij_Re_Max                        : constant Real := F64 (1.0e6);
      Ceylan_Re_Min                          : constant Real := F64 (0.1);
      Ceylan_Re_Max                          : constant Real := F64 (1.0e6);
      Haider_Levenspiel_Shape_Re_Max         : constant Real := F64 (2.6e5);
      Haider_Levenspiel_Shape_Sphericity_Min : constant Real := F64 (0.026);
      Ganser_Re_Max                          : constant Real := F64 (1.0e5);
      Ganser_Sphericity_Min                  : constant Real := F64 (0.1);
      Holzer_Sommerfeld_Re_Max               : constant Real := F64 (3.0e5);
      Tran_Cong_Re_Max                       : constant Real := F64 (1500.0);
      Cheng_Re_Max                           : constant Real := F64 (2.0e5);
      Khan_Richardson_Re_Max                 : constant Real := F64 (1.0e5);
      Swamee_Ojha_Re_Max                     : constant Real := F64 (1.5e5);
      Rouse_Re_Max                           : constant Real := F64 (2.0e5);
      Engelund_Hansen_Re_Max                 : constant Real := F64 (2.0e5);
      Graf_Re_Max                            : constant Real := F64 (2.0e5);
      Mikhailov_Freire_Re_Max                : constant Real :=
        F64 (118_300.0);
      Ferguson_Church_C1                     : constant Real := F64 (18.0);
      Ferguson_Church_C2_Smooth              : constant Real := F64 (0.4);
      Ferguson_Church_C2_Natural             : constant Real := F64 (1.0);
      Ferguson_Church_C2_Angular             : constant Real := F64 (1.2);
      Kta_Voidage_Min                        : constant Real := F64 (0.36);
      Kta_Voidage_Max                        : constant Real := F64 (0.42);
      Kta_Re_Min                             : constant Real := F64 (1.0);
      Kta_Re_Max                             : constant Real := F64 (1.0e5);
      Kozeny_Carman_Re_Max                   : constant Real := F64 (10.0);
      type Drag_Kind is
        (Stokes,
         Oseen,
         Schiller_Naumann,
         Clift_Gauvin,
         Haider_Levenspiel,
         Morrison,
         Cheng,
         Khan_Richardson,
         Swamee_Ojha,
         Rouse,
         Engelund_Hansen,
         Graf,
         Mikhailov_Freire,
         Almedeij,
         Holzer_Sommerfeld,
         Tran_Cong,
         Haider_Levenspiel_Shape,
         Ganser);
      --  Construction does not validate shape inputs, as in Rust.
      type Drag_Law (Kind : Drag_Kind := Stokes) is record
         case Kind is
            when Holzer_Sommerfeld | Haider_Levenspiel_Shape | Ganser =>
               Sphericity : Real;
               case Kind is
                  when Holzer_Sommerfeld =>
                     Crosswise_Sphericity : Real;

                  when others =>
                     null;
               end case;

            when Tran_Cong =>
               Diameter_Ratio : Real;
               Circularity    : Real;

            when others =>
               null;
         end case;
      end record;
   end Numerics;
   --  The instances contain floating point arithmetic.
   package Instances
     with SPARK_Mode => Off
   is
      package Single is new Numerics (Float);
      package Double is new Numerics (Long_Float);
   end Instances;
   package Single renames Instances.Single;
   package Double renames Instances.Double;
end Ricemath_Fluid_Particles;
