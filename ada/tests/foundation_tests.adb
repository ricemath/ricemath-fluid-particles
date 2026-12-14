with Ada.Command_Line;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Fixture_Replay;
with AUnit.Assertions;         use AUnit.Assertions;
with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;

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
      type Pair is record
         Actual, Expected : Real;
      end record;
      type Pairs is array (Positive range <>) of Pair;
      Constants : constant Pairs :=
        [(Stokes_Re_Max, Real (Long_Float'Value ("1.0"))),
         (Oseen_Re_Max, Real (Long_Float'Value ("5.0"))),
         (Schiller_Naumann_Re_Max, Real (Long_Float'Value ("1000.0"))),
         (Clift_Gauvin_Re_Max, Real (Long_Float'Value ("3e5"))),
         (Haider_Levenspiel_Re_Max, Real (Long_Float'Value ("2.6e5"))),
         (Morrison_Re_Max, Real (Long_Float'Value ("1e6"))),
         (Almedeij_Re_Max, Real (Long_Float'Value ("1e6"))),
         (Ceylan_Re_Min, Real (Long_Float'Value ("0.1"))),
         (Ceylan_Re_Max, Real (Long_Float'Value ("1e6"))),
         (Haider_Levenspiel_Shape_Re_Max, Real (Long_Float'Value ("2.6e5"))),
         (Haider_Levenspiel_Shape_Sphericity_Min,
          Real (Long_Float'Value ("0.026"))),
         (Ganser_Re_Max, Real (Long_Float'Value ("1e5"))),
         (Ganser_Sphericity_Min, Real (Long_Float'Value ("0.1"))),
         (Holzer_Sommerfeld_Re_Max, Real (Long_Float'Value ("3e5"))),
         (Tran_Cong_Re_Max, Real (Long_Float'Value ("1500.0"))),
         (Cheng_Re_Max, Real (Long_Float'Value ("2e5"))),
         (Khan_Richardson_Re_Max, Real (Long_Float'Value ("1e5"))),
         (Swamee_Ojha_Re_Max, Real (Long_Float'Value ("1.5e5"))),
         (Rouse_Re_Max, Real (Long_Float'Value ("2e5"))),
         (Engelund_Hansen_Re_Max, Real (Long_Float'Value ("2e5"))),
         (Graf_Re_Max, Real (Long_Float'Value ("2e5"))),
         (Mikhailov_Freire_Re_Max, Real (Long_Float'Value ("118300.0"))),
         (Ferguson_Church_C1, Real (Long_Float'Value ("18.0"))),
         (Ferguson_Church_C2_Smooth, Real (Long_Float'Value ("0.4"))),
         (Ferguson_Church_C2_Natural, Real (Long_Float'Value ("1.0"))),
         (Ferguson_Church_C2_Angular, Real (Long_Float'Value ("1.2"))),
         (Kta_Voidage_Min, Real (Long_Float'Value ("0.36"))),
         (Kta_Voidage_Max, Real (Long_Float'Value ("0.42"))),
         (Kta_Re_Min, Real (Long_Float'Value ("1.0"))),
         (Kta_Re_Max, Real (Long_Float'Value ("1e5"))),
         (Kozeny_Carman_Re_Max, Real (Long_Float'Value ("10.0")))];
      Good      : constant Result := (True, 0, 0, Invalid_Input, 2.0);
      Bad       : constant Result :=
        (False, 2, 1, No_Value, (No_Value, 2, 1, "r"));
      Shape     : constant Drag_Law := (Holzer_Sommerfeld, 0.5, 0.4);
      Tran      : constant Drag_Law := (Tran_Cong, 1.2, 0.8);
   begin
      Assert (Good.Value = 2.0 and then not Bad.Success, "result variants");
      Assert (Display (Bad.Problem) = "no value: r", "result error");
      Assert
        (Shape.Sphericity = 0.5 and then Shape.Crosswise_Sphericity = 0.4,
         "Holzer fields");
      Assert
        (Tran.Diameter_Ratio = 1.2 and then Tran.Circularity = 0.8,
         "Tran fields");
      --  Given Rust constants, compare stored values in both real types.
      for Item of Constants loop
         Assert (Item.Actual = Item.Expected, "Rust binary64 constant");
      end loop;
   end Check_Constants;
   procedure Constants (T : in out Test) is
      pragma Unreferenced (T);
      procedure Single_Check is new Check_Constants (Float, Single);
      procedure Double_Check is new Check_Constants (Long_Float, Double);
   begin
      Assert (Version = Ada.Command_Line.Argument (1), "Cargo version");
      Single_Check;
      Double_Check;
   end Constants;
   procedure Fixtures (T : in out Test) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      procedure Check_File (Name : String; Count : Natural);
      procedure Check_File (Name : String; Count : Natural) is
         Data : constant Table := Read ("tests/fixtures/" & Name);
      begin
         --  Given a fixture, when read, then its count matches the Go reader.
         Assert (Natural (Data.Rows.Length) = Count, Name);
         Assert (Column (Data, "function") = 1, "named column");
      end Check_File;
      procedure Bad (Text : String; Line : String);
      procedure Bad (Text : String; Line : String) is
      begin
         declare
            Data : constant Table := Parse (Text);
         begin
            Assert (Data.Rows.Is_Empty, "expected bad row");
            Assert (False, "expected reader failure");
         end;
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), Line)
               > 0,
               "diagnostic names line");
      end Bad;
      Tab  : constant Character := ASCII.HT;
      Data : constant Table :=
        Parse
          ("# comment"
           & ASCII.LF
           & "a"
           & Tab
           & "b"
           & ASCII.LF
           & Tab
           & "x"
           & ASCII.CR
           & ASCII.LF);
   begin
      Check_File ("values.tsv", 2162);
      Check_File ("values_f32.tsv", 2160);
      Assert (Field (Data, Data.Rows.First_Element, "a") = "", "empty");
      Assert (Field (Data, Data.Rows.First_Element, "b") = "x", "CRLF");
      Assert (not Number ("-").Present, "absent number");
      Assert (Number ("nan").Kind = Not_A_Number, "NaN");
      Assert (Number ("inf").Kind = Positive_Infinity, "infinity");
      Assert (Number ("-inf").Kind = Negative_Infinity, "minus infinity");
      Assert (Number ("1.25").Value = 1.25, "decimal");
      Bad ("# comment" & ASCII.LF, "2");
      Bad ("a" & Tab & "b" & ASCII.LF & "x", "2");
      Bad ("a" & ASCII.LF & "x" & Tab, "2");
   end Fixtures;
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
      File_Name : String;
   procedure Check_Replay;
   procedure Check_Replay is
      package Checks is new Fixture_Replay (Real, N);
      Data    : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/" & File_Name);
      R       : Checks.Report;
      Corrupt : Boolean := False;
      function Oracle (Row : Fixture_Reader.Fields) return N.Result;
      function Oracle (Row : Fixture_Reader.Fields) return N.Result is
         use Fixture_Reader;
         Want  : constant String := Field (Data, Row, "error");
         Colon : constant Natural := Ada.Strings.Fixed.Index (Want, ":");
      begin
         if Want = "-" then
            return
              (True,
               0,
               0,
               Invalid_Input,
               (if Corrupt
                then 0.0
                else Real (Number (Field (Data, Row, "o")).Value)));
         elsif Colon > 0 then
            declare
               Name : constant String := Want (Colon + 1 .. Want'Last);
               subtype Named_Kind is
                 Error_Kind range Invalid_Input .. Out_Of_Range;
               Kind : constant Named_Kind :=
                 (if Want (Want'First .. Colon - 1) = "InvalidInput"
                  then Invalid_Input
                  else Out_Of_Range);
            begin
               return
                 (False,
                  Name'Length,
                  0,
                  Kind,
                  (Kind, Name'Length, 0, "", Name));
            end;
         else
            return (False, 0, 0, No_Value, (No_Value, 0, 0, ""));
         end if;
      end Oracle;
   begin
      --  Given oracle values, when replayed, then O, X, P and errors pass.
      R := Checks.Run (Data, "stokes_drag_coefficient", Oracle'Access);
      Assert (R.Rows > R.Error_Rows and R.X_Rows > 0, "replay counts");
      Assert (R.Mono_Steps > 0 and R.Failures = 0, "replay checks");
      --  Given wrong values, when replayed, then the report has failures.
      Corrupt := True;
      R := Checks.Run (Data, "stokes_drag_coefficient", Oracle'Access);
      Assert (R.Failures > 0, "reject wrong values");
      R := Checks.Run (Data, "absent", Oracle'Access);
      Assert (R.Failures = 1, "reject missing function");
      --  Given a bound, when crossed, then the comparison rejects the value.
      Assert (Checks.Within (1.0, 1.0), "inclusive bound");
      Assert (not Checks.Within (1.0, 0.0), "zero bound");
   end Check_Replay;
   procedure Replay (T : in out Test) is
      pragma Unreferenced (T);
      procedure Single_Check is new
        Check_Replay (Float, Single, "values_f32.tsv");
      procedure Double_Check is new
        Check_Replay (Long_Float, Double, "values.tsv");
   begin
      Single_Check;
      Double_Check;
   end Replay;
end Foundation_Tests;
