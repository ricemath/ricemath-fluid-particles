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

      C64_Stokes_Re_Max                          : constant Long_Float := 1.0;
      Stokes_Re_Max                              : constant Real :=
        Real (C64_Stokes_Re_Max);
      C64_Oseen_Re_Max                           : constant Long_Float := 5.0;
      Oseen_Re_Max                               : constant Real :=
        Real (C64_Oseen_Re_Max);
      C64_Schiller_Naumann_Re_Max                : constant Long_Float :=
        1000.0;
      Schiller_Naumann_Re_Max                    : constant Real :=
        Real (C64_Schiller_Naumann_Re_Max);
      C64_Clift_Gauvin_Re_Max                    : constant Long_Float :=
        3.0e5;
      Clift_Gauvin_Re_Max                        : constant Real :=
        Real (C64_Clift_Gauvin_Re_Max);
      C64_Haider_Levenspiel_Re_Max               : constant Long_Float :=
        2.6e5;
      Haider_Levenspiel_Re_Max                   : constant Real :=
        Real (C64_Haider_Levenspiel_Re_Max);
      C64_Morrison_Re_Max                        : constant Long_Float :=
        1.0e6;
      Morrison_Re_Max                            : constant Real :=
        Real (C64_Morrison_Re_Max);
      C64_Almedeij_Re_Max                        : constant Long_Float :=
        1.0e6;
      Almedeij_Re_Max                            : constant Real :=
        Real (C64_Almedeij_Re_Max);
      C64_Ceylan_Re_Min                          : constant Long_Float := 0.1;
      Ceylan_Re_Min                              : constant Real :=
        Real (C64_Ceylan_Re_Min);
      C64_Ceylan_Re_Max                          : constant Long_Float :=
        1.0e6;
      Ceylan_Re_Max                              : constant Real :=
        Real (C64_Ceylan_Re_Max);
      C64_Haider_Levenspiel_Shape_Re_Max         : constant Long_Float :=
        2.6e5;
      Haider_Levenspiel_Shape_Re_Max             : constant Real :=
        Real (C64_Haider_Levenspiel_Shape_Re_Max);
      C64_Haider_Levenspiel_Shape_Sphericity_Min : constant Long_Float :=
        0.026;
      Haider_Levenspiel_Shape_Sphericity_Min     : constant Real :=
        Real (C64_Haider_Levenspiel_Shape_Sphericity_Min);
      C64_Ganser_Re_Max                          : constant Long_Float :=
        1.0e5;
      Ganser_Re_Max                              : constant Real :=
        Real (C64_Ganser_Re_Max);
      C64_Ganser_Sphericity_Min                  : constant Long_Float := 0.1;
      Ganser_Sphericity_Min                      : constant Real :=
        Real (C64_Ganser_Sphericity_Min);
      C64_Holzer_Sommerfeld_Re_Max               : constant Long_Float :=
        3.0e5;
      Holzer_Sommerfeld_Re_Max                   : constant Real :=
        Real (C64_Holzer_Sommerfeld_Re_Max);
      C64_Tran_Cong_Re_Max                       : constant Long_Float :=
        1500.0;
      Tran_Cong_Re_Max                           : constant Real :=
        Real (C64_Tran_Cong_Re_Max);
      C64_Cheng_Re_Max                           : constant Long_Float :=
        2.0e5;
      Cheng_Re_Max                               : constant Real :=
        Real (C64_Cheng_Re_Max);
      C64_Khan_Richardson_Re_Max                 : constant Long_Float :=
        1.0e5;
      Khan_Richardson_Re_Max                     : constant Real :=
        Real (C64_Khan_Richardson_Re_Max);
      C64_Swamee_Ojha_Re_Max                     : constant Long_Float :=
        1.5e5;
      Swamee_Ojha_Re_Max                         : constant Real :=
        Real (C64_Swamee_Ojha_Re_Max);
      C64_Rouse_Re_Max                           : constant Long_Float :=
        2.0e5;
      Rouse_Re_Max                               : constant Real :=
        Real (C64_Rouse_Re_Max);
      C64_Engelund_Hansen_Re_Max                 : constant Long_Float :=
        2.0e5;
      Engelund_Hansen_Re_Max                     : constant Real :=
        Real (C64_Engelund_Hansen_Re_Max);
      C64_Graf_Re_Max                            : constant Long_Float :=
        2.0e5;
      Graf_Re_Max                                : constant Real :=
        Real (C64_Graf_Re_Max);
      C64_Mikhailov_Freire_Re_Max                : constant Long_Float :=
        118_300.0;
      Mikhailov_Freire_Re_Max                    : constant Real :=
        Real (C64_Mikhailov_Freire_Re_Max);
      C64_Ferguson_Church_C1                     : constant Long_Float := 18.0;
      Ferguson_Church_C1                         : constant Real :=
        Real (C64_Ferguson_Church_C1);
      C64_Ferguson_Church_C2_Smooth              : constant Long_Float := 0.4;
      Ferguson_Church_C2_Smooth                  : constant Real :=
        Real (C64_Ferguson_Church_C2_Smooth);
      C64_Ferguson_Church_C2_Natural             : constant Long_Float := 1.0;
      Ferguson_Church_C2_Natural                 : constant Real :=
        Real (C64_Ferguson_Church_C2_Natural);
      C64_Ferguson_Church_C2_Angular             : constant Long_Float := 1.2;
      Ferguson_Church_C2_Angular                 : constant Real :=
        Real (C64_Ferguson_Church_C2_Angular);
      C64_Kta_Voidage_Min                        : constant Long_Float := 0.36;
      Kta_Voidage_Min                            : constant Real :=
        Real (C64_Kta_Voidage_Min);
      C64_Kta_Voidage_Max                        : constant Long_Float := 0.42;
      Kta_Voidage_Max                            : constant Real :=
        Real (C64_Kta_Voidage_Max);
      C64_Kta_Re_Min                             : constant Long_Float := 1.0;
      Kta_Re_Min                                 : constant Real :=
        Real (C64_Kta_Re_Min);
      C64_Kta_Re_Max                             : constant Long_Float :=
        1.0e5;
      Kta_Re_Max                                 : constant Real :=
        Real (C64_Kta_Re_Max);
      C64_Kozeny_Carman_Re_Max                   : constant Long_Float := 10.0;
      Kozeny_Carman_Re_Max                       : constant Real :=
        Real (C64_Kozeny_Carman_Re_Max);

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

   package Single is new Numerics (Float);
   package Double is new Numerics (Long_Float);
end Ricemath_Fluid_Particles;
