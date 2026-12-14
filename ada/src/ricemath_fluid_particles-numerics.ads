--  Real conversions and future arithmetic use floating point semantics.

generic
   type Real is digits <>;
package Ricemath_Fluid_Particles.Numerics with SPARK_Mode => Off is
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

   Stokes_Re_Max                          : constant Real :=
     Real (Long_Float'(1.0));
   Oseen_Re_Max                           : constant Real :=
     Real (Long_Float'(5.0));
   Schiller_Naumann_Re_Max                : constant Real :=
     Real (Long_Float'(1000.0));
   Clift_Gauvin_Re_Max                    : constant Real :=
     Real (Long_Float'(3.0e5));
   Haider_Levenspiel_Re_Max               : constant Real :=
     Real (Long_Float'(2.6e5));
   Morrison_Re_Max                        : constant Real :=
     Real (Long_Float'(1.0e6));
   Almedeij_Re_Max                        : constant Real :=
     Real (Long_Float'(1.0e6));
   Ceylan_Re_Min                          : constant Real :=
     Real (Long_Float'(0.1));
   Ceylan_Re_Max                          : constant Real :=
     Real (Long_Float'(1.0e6));
   Haider_Levenspiel_Shape_Re_Max         : constant Real :=
     Real (Long_Float'(2.6e5));
   Haider_Levenspiel_Shape_Sphericity_Min : constant Real :=
     Real (Long_Float'(0.026));
   Ganser_Re_Max                          : constant Real :=
     Real (Long_Float'(1.0e5));
   Ganser_Sphericity_Min                  : constant Real :=
     Real (Long_Float'(0.1));
   Holzer_Sommerfeld_Re_Max               : constant Real :=
     Real (Long_Float'(3.0e5));
   Tran_Cong_Re_Max                       : constant Real :=
     Real (Long_Float'(1500.0));
   Cheng_Re_Max                           : constant Real :=
     Real (Long_Float'(2.0e5));
   Khan_Richardson_Re_Max                 : constant Real :=
     Real (Long_Float'(1.0e5));
   Swamee_Ojha_Re_Max                     : constant Real :=
     Real (Long_Float'(1.5e5));
   Rouse_Re_Max                           : constant Real :=
     Real (Long_Float'(2.0e5));
   Engelund_Hansen_Re_Max                 : constant Real :=
     Real (Long_Float'(2.0e5));
   Graf_Re_Max                            : constant Real :=
     Real (Long_Float'(2.0e5));
   Mikhailov_Freire_Re_Max                : constant Real :=
     Real (Long_Float'(118_300.0));
   Ferguson_Church_C1                     : constant Real :=
     Real (Long_Float'(18.0));
   Ferguson_Church_C2_Smooth              : constant Real :=
     Real (Long_Float'(0.4));
   Ferguson_Church_C2_Natural             : constant Real :=
     Real (Long_Float'(1.0));
   Ferguson_Church_C2_Angular             : constant Real :=
     Real (Long_Float'(1.2));
   Kta_Voidage_Min                        : constant Real :=
     Real (Long_Float'(0.36));
   Kta_Voidage_Max                        : constant Real :=
     Real (Long_Float'(0.42));
   Kta_Re_Min                             : constant Real :=
     Real (Long_Float'(1.0));
   Kta_Re_Max                             : constant Real :=
     Real (Long_Float'(1.0e5));
   Kozeny_Carman_Re_Max                   : constant Real :=
     Real (Long_Float'(10.0));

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
end Ricemath_Fluid_Particles.Numerics;
