with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;
with Ricemath_Fluid_Particles.Numerics;
with Ricemath_Fluid_Particles.Single;
with Ricemath_Fluid_Particles.Double;
package body Foundation_Tests is
   procedure Errors (T : in out Test) is
      pragma Unreferenced (T);
   begin
      --  Given each Rust variant, when displayed, then its text is exact.
      Assert (Display ((Invalid_Input, 2, 1, "x", "re")) =
              "invalid input re: x", "invalid input");
      Assert (Display ((Out_Of_Range, 2, 1, "r", "re")) =
              "out of range re: r", "range");
      Assert (Display ((No_Value, 0, 1, "r")) = "no value: r", "value");
      Assert (Display ((No_Convergence, 0, 1, "r")) =
              "no convergence: r", "convergence");
      Assert (Display ((Invalid_Input, 0, 0, "", "")) =
              "invalid input : ", "empty fields");
      Assert (Display ((No_Value, 0, 4, "a" & ASCII.LF & "bc")) =
              "no value: a" & ASCII.LF & "bc", "preserve fields");
   end Errors;

   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
   procedure Check_Constants;
   procedure Check_Constants is
      use N;
      Good : constant Result := (True, 0, 0, 2.0);
      Bad : constant Result := (False, 2, 1, (No_Value, 2, 1, "r"));
      Shape : constant Drag_Law := (Holzer_Sommerfeld, 0.5, 0.4);
      Tran : constant Drag_Law := (Tran_Cong, 1.2, 0.8);
   begin
      --  Given Rust constants, when converted through binary64, then both
      --  Ada instances have the same values. These are API constants.
      Assert (Stokes_Re_Max = Real (Long_Float'(1.0)),
              "STOKES_RE_MAX");
      Assert (Oseen_Re_Max = Real (Long_Float'(5.0)),
              "OSEEN_RE_MAX");
      Assert (Schiller_Naumann_Re_Max = Real (Long_Float'(1000.0)),
              "SCHILLER_NAUMANN_RE_MAX");
      Assert (Clift_Gauvin_Re_Max = Real (Long_Float'(3.0e5)),
              "CLIFT_GAUVIN_RE_MAX");
      Assert (Haider_Levenspiel_Re_Max = Real (Long_Float'(2.6e5)),
              "HAIDER_LEVENSPIEL_RE_MAX");
      Assert (Morrison_Re_Max = Real (Long_Float'(1.0e6)),
              "MORRISON_RE_MAX");
      Assert (Almedeij_Re_Max = Real (Long_Float'(1.0e6)),
              "ALMEDEIJ_RE_MAX");
      Assert (Ceylan_Re_Min = Real (Long_Float'(0.1)),
              "CEYLAN_RE_MIN");
      Assert (Ceylan_Re_Max = Real (Long_Float'(1.0e6)),
              "CEYLAN_RE_MAX");
      Assert (Haider_Levenspiel_Shape_Re_Max = Real (Long_Float'(2.6e5)),
              "HAIDER_LEVENSPIEL_SHAPE_RE_MAX");
      Assert (Haider_Levenspiel_Shape_Sphericity_Min = Real (Long_Float'(0.026)),
              "HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN");
      Assert (Ganser_Re_Max = Real (Long_Float'(1.0e5)),
              "GANSER_RE_MAX");
      Assert (Ganser_Sphericity_Min = Real (Long_Float'(0.1)),
              "GANSER_SPHERICITY_MIN");
      Assert (Haider_Levenspiel_Shape_Re_Max = Real (Long_Float'(2.6e5)),
              "HAIDER_LEVENSPIEL_SHAPE_RE_MAX");
      Assert (Haider_Levenspiel_Shape_Sphericity_Min = Real (Long_Float'(0.026)),
              "HAIDER_LEVENSPIEL_SHAPE_SPHERICITY_MIN");
      Assert (Ganser_Re_Max = Real (Long_Float'(1.0e5)),
              "GANSER_RE_MAX");
      Assert (Ganser_Sphericity_Min = Real (Long_Float'(0.1)),
              "GANSER_SPHERICITY_MIN");
      Assert (Holzer_Sommerfeld_Re_Max = Real (Long_Float'(3.0e5)),
              "HOLZER_SOMMERFELD_RE_MAX");
      Assert (Tran_Cong_Re_Max = Real (Long_Float'(1500.0)),
              "TRAN_CONG_RE_MAX");
      Assert (Cheng_Re_Max = Real (Long_Float'(2.0e5)),
              "CHENG_RE_MAX");
      Assert (Khan_Richardson_Re_Max = Real (Long_Float'(1.0e5)),
              "KHAN_RICHARDSON_RE_MAX");
      Assert (Swamee_Ojha_Re_Max = Real (Long_Float'(1.5e5)),
              "SWAMEE_OJHA_RE_MAX");
      Assert (Rouse_Re_Max = Real (Long_Float'(2.0e5)),
              "ROUSE_RE_MAX");
      Assert (Cheng_Re_Max = Real (Long_Float'(2.0e5)),
              "CHENG_RE_MAX");
      Assert (Khan_Richardson_Re_Max = Real (Long_Float'(1.0e5)),
              "KHAN_RICHARDSON_RE_MAX");
      Assert (Swamee_Ojha_Re_Max = Real (Long_Float'(1.5e5)),
              "SWAMEE_OJHA_RE_MAX");
      Assert (Rouse_Re_Max = Real (Long_Float'(2.0e5)),
              "ROUSE_RE_MAX");
      Assert (Engelund_Hansen_Re_Max = Real (Long_Float'(2.0e5)),
              "ENGELUND_HANSEN_RE_MAX");
      Assert (Graf_Re_Max = Real (Long_Float'(2.0e5)),
              "GRAF_RE_MAX");
      Assert (Mikhailov_Freire_Re_Max = Real (Long_Float'(118_300.0)),
              "MIKHAILOV_FREIRE_RE_MAX");
      Assert (Ferguson_Church_C1 = Real (Long_Float'(18.0)),
              "FERGUSON_CHURCH_C1");
      Assert (Ferguson_Church_C2_Smooth = Real (Long_Float'(0.4)),
              "FERGUSON_CHURCH_C2_SMOOTH");
      Assert (Ferguson_Church_C2_Natural = Real (Long_Float'(1.0)),
              "FERGUSON_CHURCH_C2_NATURAL");
      Assert (Ferguson_Church_C2_Angular = Real (Long_Float'(1.2)),
              "FERGUSON_CHURCH_C2_ANGULAR");
      Assert (Kta_Voidage_Min = Real (Long_Float'(0.36)),
              "KTA_VOIDAGE_MIN");
      Assert (Kta_Voidage_Max = Real (Long_Float'(0.42)),
              "KTA_VOIDAGE_MAX");
      Assert (Kta_Re_Min = Real (Long_Float'(1.0)),
              "KTA_RE_MIN");
      Assert (Kta_Re_Max = Real (Long_Float'(1.0e5)),
              "KTA_RE_MAX");
      Assert (Kozeny_Carman_Re_Max = Real (Long_Float'(10.0)),
              "KOZENY_CARMAN_RE_MAX");
      Assert (Good.Value = 2.0 and then not Bad.Success, "result variants");
      Assert (Display (Bad.Problem) = "no value: r", "result error");
      Assert (Shape.Sphericity = 0.5 and then
              Shape.Crosswise_Sphericity = 0.4, "Holzer fields");
      Assert (Tran.Diameter_Ratio = 1.2 and then Tran.Circularity = 0.8,
              "Tran fields");
   end Check_Constants;

   procedure Constants (T : in out Test) is
      pragma Unreferenced (T);
      procedure Single_Check is new Check_Constants (Float, Single);
      procedure Double_Check is new Check_Constants (Long_Float, Double);
      File : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      --  Given Cargo.toml, when Version is read, then the versions match.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line = "version = " & '"' & Version & '"' then
               Found := True;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Version must equal Cargo.toml");
      Single_Check;
      Double_Check;
   end Constants;
end Foundation_Tests;
