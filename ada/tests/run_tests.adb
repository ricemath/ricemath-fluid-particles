with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Ada.Text_IO;
with AUnit.Assertions;         use AUnit.Assertions;
with AUnit.Test_Fixtures;
with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;

package body Run_Tests is
   package Foundation_Tests is
      type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Errors (T : in out Test);
      procedure Constants (T : in out Test);
   end Foundation_Tests;

   package body Foundation_Tests is
      procedure Errors (T : in out Test) is
         pragma Unreferenced (T);
      begin
         --  Given each Rust variant, when displayed, then its text is exact.
         Assert
           (Display ((Invalid_Input, 2, 1, "x", "re")) = "invalid input re: x",
            "invalid input");
         Assert
           (Display ((Out_Of_Range, 2, 1, "r", "re")) = "out of range re: r",
            "range");
         Assert (Display ((No_Value, 0, 1, "r")) = "no value: r", "value");
         Assert
           (Display ((No_Convergence, 0, 1, "r")) = "no convergence: r",
            "convergence");
         Assert
           (Display ((Invalid_Input, 0, 0, "", "")) = "invalid input : ",
            "empty fields");
         Assert
           (Display ((No_Value, 0, 4, "a" & ASCII.LF & "bc"))
            = "no value: a" & ASCII.LF & "bc",
            "preserve fields");
      end Errors;

      generic
         type Real is digits <>;
         with package N is new Numerics (Real);
      procedure Check_Constants;
      procedure Check_Constants is
         use N;
         type Values is array (Positive range <>) of Real;
         Actual   : constant Values :=
           [Stokes_Re_Max,
            Oseen_Re_Max,
            Schiller_Naumann_Re_Max,
            Clift_Gauvin_Re_Max,
            Haider_Levenspiel_Re_Max,
            Morrison_Re_Max,
            Almedeij_Re_Max,
            Ceylan_Re_Min,
            Ceylan_Re_Max,
            Haider_Levenspiel_Shape_Re_Max,
            Haider_Levenspiel_Shape_Sphericity_Min,
            Ganser_Re_Max,
            Ganser_Sphericity_Min,
            Holzer_Sommerfeld_Re_Max,
            Tran_Cong_Re_Max,
            Cheng_Re_Max,
            Khan_Richardson_Re_Max,
            Swamee_Ojha_Re_Max,
            Rouse_Re_Max,
            Engelund_Hansen_Re_Max,
            Graf_Re_Max,
            Mikhailov_Freire_Re_Max,
            Ferguson_Church_C1,
            Ferguson_Church_C2_Smooth,
            Ferguson_Church_C2_Natural,
            Ferguson_Church_C2_Angular,
            Kta_Voidage_Min,
            Kta_Voidage_Max,
            Kta_Re_Min,
            Kta_Re_Max,
            Kozeny_Carman_Re_Max];
         Expected : constant Values :=
           [Real (Long_Float'Value ("1.0")),
            Real (Long_Float'Value ("5.0")),
            Real (Long_Float'Value ("1000.0")),
            Real (Long_Float'Value ("3e5")),
            Real (Long_Float'Value ("2.6e5")),
            Real (Long_Float'Value ("1e6")),
            Real (Long_Float'Value ("1e6")),
            Real (Long_Float'Value ("0.1")),
            Real (Long_Float'Value ("1e6")),
            Real (Long_Float'Value ("2.6e5")),
            Real (Long_Float'Value ("0.026")),
            Real (Long_Float'Value ("1e5")),
            Real (Long_Float'Value ("0.1")),
            Real (Long_Float'Value ("3e5")),
            Real (Long_Float'Value ("1500.0")),
            Real (Long_Float'Value ("2e5")),
            Real (Long_Float'Value ("1e5")),
            Real (Long_Float'Value ("1.5e5")),
            Real (Long_Float'Value ("2e5")),
            Real (Long_Float'Value ("2e5")),
            Real (Long_Float'Value ("2e5")),
            Real (Long_Float'Value ("118300.0")),
            Real (Long_Float'Value ("18.0")),
            Real (Long_Float'Value ("0.4")),
            Real (Long_Float'Value ("1.0")),
            Real (Long_Float'Value ("1.2")),
            Real (Long_Float'Value ("0.36")),
            Real (Long_Float'Value ("0.42")),
            Real (Long_Float'Value ("1.0")),
            Real (Long_Float'Value ("1e5")),
            Real (Long_Float'Value ("10.0"))];
      begin
         --  Given Rust constants, compare stored values in both real types.
         Assert
           (Actual = Expected, "Rust constants after binary64 conversion");
      end Check_Constants;

      generic
         type Real is digits <>;
         with package N is new Numerics (Real);
      procedure Check_Records;
      procedure Check_Records is
         use N;
         Good  : constant Result := (True, 0, 0, Invalid_Input, 2.0);
         Bad   : constant Result :=
           (False, 2, 1, No_Value, (No_Value, 2, 1, "r"));
         Shape : constant Drag_Law := (Holzer_Sommerfeld, 0.5, 0.4);
         Tran  : constant Drag_Law := (Tran_Cong, 1.2, 0.8);
      begin
         Assert (Good.Value = 2.0 and then not Bad.Success, "result variants");
         Assert (Display (Bad.Problem) = "no value: r", "result error");
         Assert
           (Shape.Sphericity = 0.5 and then Shape.Crosswise_Sphericity = 0.4,
            "Holzer fields");
         Assert
           (Tran.Diameter_Ratio = 1.2 and then Tran.Circularity = 0.8,
            "Tran fields");
      end Check_Records;

      procedure Constants (T : in out Test) is
         pragma Unreferenced (T);
         procedure Single_Check is new Check_Constants (Float, Single);
         procedure Double_Check is new Check_Constants (Long_Float, Double);
         procedure Single_Records is new Check_Records (Float, Single);
         procedure Double_Records is new Check_Records (Long_Float, Double);
         File  : Ada.Text_IO.File_Type;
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
         Single_Records;
         Double_Records;
      end Constants;
   end Foundation_Tests;

   use AUnit.Test_Suites;
   package Caller is new AUnit.Test_Caller (Foundation_Tests.Test);
   function Suite return Access_Test_Suite;
   function Suite return Access_Test_Suite is
      S : constant Access_Test_Suite := new Test_Suite;
   begin
      S.Add_Test
        (Caller.Create ("Rust error text", Foundation_Tests.Errors'Access));
      S.Add_Test
        (Caller.Create ("Both real types", Foundation_Tests.Constants'Access));
      return S;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
