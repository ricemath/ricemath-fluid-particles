with Ada.Command_Line;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Fixture_Support;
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
   procedure Bad_Fixtures;
   procedure Bad_Fixtures is
      use Fixture_Support;
      procedure Reject (Text : String);
      procedure Reject (Text : String) is
      begin
         declare
            Data : constant Table := Parse (Text);
         begin
            Assert (Data.Rows.Is_Empty, "invalid fixture accepted");
            Assert (False, "invalid fixture accepted");
         end;
      exception
         when E : Constraint_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line")
               > 0,
               "invalid fixture line");
      end Reject;
   begin
      Reject ("");
      Reject ("# no header" & ASCII.LF);
      Reject
        ("a"
         & ASCII.HT
         & "b"
         & ASCII.LF
         & "1"
         & ASCII.HT
         & "2"
         & ASCII.HT
         & "3");
      declare
         X : Long_Float;
      begin
         X := Number ("bad", 17);
         Assert (X = 0.0, "bad number accepted");
         Assert (False, "bad number accepted");
      exception
         when E : Constraint_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 17")
               > 0,
               "bad number line");
      end;
      declare
         Data : constant Table :=
           Parse
             ("a"
              & ASCII.HT
              & "b"
              & ASCII.CR
              & ASCII.LF
              & "1"
              & ASCII.HT
              & "2"
              & ASCII.CR
              & ASCII.LF);
      begin
         Assert (Data.Columns.Element (2) = "b", "CRLF header");
         Assert (Data.Rows.First_Element.Fields.Element (2) = "2", "CRLF row");
      end;
   end Bad_Fixtures;
   procedure Fixtures (T : in out Test) is
      pragma Unreferenced (T);
      use Fixture_Support;
      A : constant Table := Read ("tests/fixtures/values.tsv");
      B : constant Table := Read ("tests/fixtures/values_f32.tsv");
      C : constant Table :=
        Parse
          ("# comment"
           & ASCII.LF
           & "a"
           & ASCII.HT
           & "b"
           & ASCII.LF
           & ASCII.HT
           & ""
           & ASCII.LF);
   begin
      Bad_Fixtures;
      --  Given shared files, reading preserves the Go row and column counts.
      Assert (Natural (A.Rows.Length) = 2162, "binary64 Go count");
      Assert (Natural (B.Rows.Length) = 2160, "binary32 Go count");
      Assert (Natural (A.Columns.Length) = 14, "column count");
      Assert (Column (A, "mono") = 14, "named column");
      Assert (C.Rows.First_Element.Fields.Element (1) = "", "empty field");
      Assert (C.Rows.First_Element.Fields.Element (2) = "", "trailing field");
      Assert (Number ("1.25", 1) = 1.25, "decimal parse");
      Assert (Double.Is_Nan (Number ("nan", 1)), "NaN parse");
      Assert (Number ("inf", 1) > Long_Float'Last, "positive infinity");
      Assert (Number ("-inf", 1) < -Long_Float'Last, "negative infinity");
      --  Given a malformed row, parsing reports its physical line number.
      begin
         declare
            Bad : constant Table :=
              Parse
                ("# comment"
                 & ASCII.LF
                 & "a"
                 & ASCII.HT
                 & "b"
                 & ASCII.LF
                 & "1"
                 & ASCII.LF);
         begin
            Assert (Bad.Rows.Is_Empty, "accepted bad row");
            Assert (False, "accepted bad row");
         end;
      exception
         when E : Constraint_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 3")
               > 0,
               "physical line number");
      end;
   end Fixtures;
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
   procedure Check_Helpers;
   procedure Check_Helpers is
      use N;
      procedure Near (Actual, Expected : Real);
      procedure Near (Actual, Expected : Real) is
      begin
         Assert
           (abs (Actual - Expected) <= 16.0 * Epsilon * abs Expected,
            "helper tolerance");
      end Near;
   begin
      --  Given the Go wrapper test inputs, both real types agree in tolerance.
      Near (Absolute (-2.5), 2.5);
      Near (Sqrt (9.0), 3.0);
      Near (Ln (1.0), 0.0);
      Near (Log10 (100.0), 2.0);
      Near (Exp_M1 (0.0), 0.0);
      Near (Exp (1.0), F64 (2.718281828459045));
      Near (Powf (9.0, 0.5), 3.0);
      Near (Exp_M1 (F64 (1.0e-20)), F64 (1.0e-20));
      Near (Exp_M1 (-F64 (1.0e-20)), -F64 (1.0e-20));
      Near (Exp_M1 (Ln (2.0)), 1.0);
      Near (Exp_M1 (Ln (1.25)), 0.25);
      Near (Exp_M1 (Ln (0.75)), -0.25);
      Near (Minimum (3.0, 2.0), 2.0);
      Near (Maximum (1.0, 2.0), 2.0);
      Assert (Is_Nan (Nan) and then not Is_Finite (Nan), "NaN flags");
      Assert (Is_Finite (1.0) and then not Is_Finite (Infinity), "finite");
      Assert (Minimum (Nan, 1.0) = 1.0, "minimum first NaN");
      Assert (Is_Nan (Minimum (1.0, Nan)), "minimum second NaN");
      Assert (Maximum (Nan, 1.0) = 1.0, "maximum first NaN");
      Assert (Is_Nan (Maximum (1.0, Nan)), "maximum second NaN");
      Assert (Mantissa_Digits = Real'Machine_Mantissa, "mantissa");
      Assert (To_F64 (F64 (0.5)) = 0.5, "conversion");
   end Check_Helpers;
   procedure Helpers (T : in out Test) is
      pragma Unreferenced (T);
      procedure Check_Single is new Check_Helpers (Float, Single);
      procedure Check_Double is new Check_Helpers (Long_Float, Double);
   begin
      Check_Single;
      Check_Double;
   end Helpers;
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
      with package R is new Fixture_Support.Replays (Real, N);
   procedure Check_Routes
     (Data     : Fixture_Support.Table;
      Evaluate :
        not null access function
          (Variant : String; Args : R.Arguments) return N.Result);
   procedure Check_Routes
     (Data     : Fixture_Support.Table;
      Evaluate :
        not null access function
          (Variant : String; Args : R.Arguments) return N.Result)
   is
      use Fixture_Support;
      Reversed : Table;
      Changed  : Table;
      Stats    : R.Report;
      function Incorrect
        (Variant : String; Args : R.Arguments) return N.Result;
      function Incorrect (Variant : String; Args : R.Arguments) return N.Result
      is
         pragma Unreferenced (Variant, Args);
      begin
         return (True, 0, 0, No_Value, 0.0);
      end Incorrect;
   begin
      Reversed.Columns := Data.Columns;
      --  Use generated rows only. Reverse the descending Stokes group.
      for I in reverse Data.Rows.First_Index .. Data.Rows.Last_Index loop
         declare
            Item : constant Row := Data.Rows.Element (I);
         begin
            if Field (Data, Item, "function") = "stokes_drag_coefficient"
              and then Field (Data, Item, "mono") = "down"
              and then Field (Data, Item, "error") = "-"
            then
               Reversed.Rows.Append (Item);
            end if;
         end;
      end loop;
      Stats := R.Run (Reversed, "stokes_drag_coefficient", Evaluate);
      Assert
        (Stats.Mono_Steps > 0 and then Stats.Failures > 0,
         "route P rejects reversed rows");
      Changed := Reversed;
      --  One row and a wrong result must fail both O and X.
      declare
         Item : Row := Changed.Rows.First_Element;
      begin
         Item.Fields.Replace_Element
           (Column (Changed, "x"),
            Field (Changed, Changed.Rows.First_Element, "o"));
         Changed.Rows.Clear;
         Changed.Rows.Append (Item);
      end;
      Stats := R.Run (Changed, "stokes_drag_coefficient", Incorrect'Access);
      Assert
        (Stats.Failures = 2 and then Stats.X_Rows = 1,
         "routes O/X reject wrong value");
   end Check_Routes;
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
      File_Name : String;
   procedure Check_Replay;
   procedure Check_Replay is
      package R is new Fixture_Support.Replays (Real, N);
      Data    : constant Fixture_Support.Table :=
        Fixture_Support.Read (File_Name);
      function Stokes (Variant : String; Args : R.Arguments) return N.Result;
      function Stokes (Variant : String; Args : R.Arguments) return N.Result is
         pragma Unreferenced (Variant);
         X : constant Real := Args (1);
      begin
         if not N.Is_Finite (X) then
            return
              (False,
               2,
               14,
               Invalid_Input,
               (Invalid_Input, 2, 14, "must be finite", "re"));
         elsif X <= 0.0 then
            return
              (False, 2, 1, Invalid_Input, (Invalid_Input, 2, 1, "x", "re"));
         elsif X > 1.0 then
            return
              (False, 2, 1, Out_Of_Range, (Out_Of_Range, 2, 1, "x", "re"));
         end if;
         if not N.Is_Finite (24.0 / X) then
            return (False, 0, 1, No_Value, (No_Value, 0, 1, "x"));
         end if;
         return (True, 0, 0, No_Value, 24.0 / X);
      end Stokes;
      function Wrong (Variant : String; Args : R.Arguments) return N.Result;
      function Wrong (Variant : String; Args : R.Arguments) return N.Result is
         pragma Unreferenced (Variant, Args);
      begin
         return (True, 0, 0, No_Value, 0.0);
      end Wrong;
      Good    : constant R.Report :=
        R.Run (Data, "stokes_drag_coefficient", Stokes'Access);
      Bad     : constant R.Report :=
        R.Run (Data, "stokes_drag_coefficient", Wrong'Access);
      Missing : constant R.Report := R.Run (Data, "missing", Wrong'Access);
      procedure Routes is new Check_Routes (Real, N, R);
   begin
      --  Given correct and wrong callbacks, replay accepts only correct rows.
      Assert
        (Good.Rows > Good.Error_Rows and then Good.Failures = 0,
         "correct replay");
      Assert (Good.X_Rows > 0 and then Good.Mono_Steps > 0, "routes X/P");
      Assert (Bad.Failures > 0, "wrong replay accepted");
      Assert (Missing.Failures > 0, "empty replay accepted");
      Routes (Data, Stokes'Access);
   end Check_Replay;
   procedure Replay (T : in out Test) is
      pragma Unreferenced (T);
      procedure Check_Single is new
        Check_Replay (Float, Single, "tests/fixtures/values_f32.tsv");
      procedure Check_Double is new
        Check_Replay (Long_Float, Double, "tests/fixtures/values.tsv");
   begin
      Check_Single;
      Check_Double;
   end Replay;
end Foundation_Tests;
