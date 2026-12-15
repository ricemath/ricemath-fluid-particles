with Drag_Basic;
with Drag_Curve;
with Ada.Characters.Handling;
with Ada.Command_Line;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Fixture_Support;          use Fixture_Support;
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
      A      : constant Table := Read ("tests/fixtures/values.tsv");
      B      : constant Table := Read ("tests/fixtures/values_f32.tsv");
      H      : constant Character := ASCII.HT;
      Header : constant String := "a" & H & "b" & ASCII.CR;
      C      : Table;
   begin
      Add_Line (C, Header, 1);
      Add_Line (C, H & ASCII.CR, 2);
      Assert (Natural (A.Rows.Length) = 2162, "binary64 Go count");
      Assert (Natural (B.Rows.Length) = 2160, "binary32 Go count");
      Assert (C.Columns.Element (2) = "b", "CRLF");
      Assert (C.Rows.First_Element.Fields.Element (1) = "", "empty field");
      Assert (C.Rows.First_Element.Fields.Element (2) = "", "trailing field");
      Assert (Double.Is_Nan (Number ("nan", 1)), "NaN parse");
      Assert (Number ("inf", 1) > Long_Float'Last, "positive infinity");
      Assert (Number ("-inf", 1) < -Long_Float'Last, "negative infinity");
      begin
         Add_Line (C, "1", 3);
         Assert (False, "accepted bad row");
      exception
         when E : Constraint_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 3")
               > 0,
               "physical line");
      end;
   end Fixtures;
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
      File_Name : String;
   procedure Check_Replay;
   procedure Check_Replay is
      use N;
      procedure Near (Actual, Expected : Real);
      procedure Near (Actual, Expected : Real) is
      begin
         Assert
           (abs (Actual - Expected) <= 16.0 * Epsilon * abs Expected,
            "helper tolerance");
      end Near;
      procedure Math_Checks;
      procedure Math_Checks is
      begin
         --  Given Go inputs, helpers agree within tolerance.
         Near (Absolute (-2.5), 2.5);
         Near (Sqrt (9.0), 3.0);
         Near (Ln (1.0), 0.0);
         Near (Log10 (100.0), 2.0);
         Near (Exp_M1 (0.0), 0.0);
         Near (Exp (1.0), F64 (2.718281828459045));
         Near (Powf (9.0, 0.5), 3.0);
         Near (Exp_M1 (F64 (1.0e-20)), F64 (1.0e-20));
         Near (Exp_M1 (-F64 (1.0e-20)), -F64 (1.0e-20));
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
      end Math_Checks;
      package R is new Replays (Real, N);
      Data     : constant Table := Read (File_Name);
      function Stokes (Item : Row) return N.Result;
      function Stokes (Item : Row) return N.Result is
         X : constant Real :=
           Real (Number (Field (Data, Item, "a1"), Item.Line));
      begin
         if not N.Is_Finite (X) or else X <= 0.0 then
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
      function Wrong (Item : Row) return N.Result
      is ((True, 0, 0, No_Value, Real (Item.Line)));
      Good     : constant R.Report :=
        R.Run (Data, "stokes_drag_coefficient", Stokes'Access);
      Bad      : constant R.Report :=
        R.Run (Data, "stokes_drag_coefficient", Wrong'Access);
      Missing  : constant R.Report := R.Run (Data, "missing", Wrong'Access);
      Reversed : Table := Data;
   begin
      Math_Checks;
      --  Given correct and wrong callbacks, replay accepts only correct rows.
      Assert (Good.Rows > 0 and then Good.Failures = 0, "correct replay");
      Assert (Bad.Failures > 0, "wrong replay accepted");
      Assert (Missing.Failures > 0, "empty replay accepted");
      Reversed.Rows.Reverse_Elements;
      Assert
        (R.Run (Reversed, "stokes_drag_coefficient", Stokes'Access).Failures
         > 0,
         "route P rejects reversed rows");
   end Check_Replay;
   procedure Helpers (T : in out Test) is
      pragma Unreferenced (T);
      procedure Check_Single is new
        Check_Replay (Float, Single, "tests/fixtures/values_f32.tsv");
      procedure Check_Double is new
        Check_Replay (Long_Float, Double, "tests/fixtures/values.tsv");
   begin
      Check_Single;
      Check_Double;
   end Helpers;
   type Law is
     (Stokes,
      Oseen,
      Schiller_Naumann,
      Clift_Gauvin,
      Haider_Levenspiel,
      Morrison,
      Almedeij,
      Ceylan);
   function Name (L : Law) return String
   is (Ada.Characters.Handling.To_Lower (L'Image) & "_drag_coefficient");
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
   package Fits is
      package Basic is new Drag_Basic (Real, N);
      package Curve is new Drag_Curve (Real, N);
      type Callback is access function (Re : Real) return N.Result;
      Call : constant array (Law) of Callback :=
        [Basic.Stokes_Drag_Coefficient'Access,
         Basic.Oseen_Drag_Coefficient'Access,
         Basic.Schiller_Naumann_Drag_Coefficient'Access,
         Curve.Clift_Gauvin_Drag_Coefficient'Access,
         Curve.Haider_Levenspiel_Drag_Coefficient'Access,
         Curve.Morrison_Drag_Coefficient'Access,
         Curve.Almedeij_Drag_Coefficient'Access,
         Curve.Ceylan_Drag_Coefficient'Access];
   end Fits;
   package Wide is new Fits (Long_Float, Double);
   package Narrow is new Fits (Float, Single);
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
      with package D is new Fits (Real, N);
      Suffix : String;
   procedure Check_Drag;
   procedure Check_Drag is
      use N;
      package Replay is new Replays (Real, N);
      Data    : Table := Read ("tests/fixtures/values" & Suffix & ".tsv");
      Current : Law := Stokes;
      function Evaluate (Item : Row) return Result
      is (D.Call (Current)
            (F64 (Number (Field (Data, Item, "a1"), Item.Line))));
      procedure Append_More;
      procedure Append_More is
         More  : Table :=
           Read ("tests/data/drag_more_curve" & Suffix & ".tsv");
         First : constant Row :=
           (More.Columns, More.Rows.First_Element.Line - 1);
      begin
         --  The headerless table's first row is held in Columns by Read.
         More.Rows.Prepend (First);
         for Item of More.Rows loop
            declare
               F         : Strings.Vector renames Item.Fields;
               Converted : Row := Item;
               function Field_Value (Column : String) return String
               is (if Column = "function"
                   then F.Element (1)
                   elsif Column = "a1"
                   then F.Element (2)
                   elsif Column = "error"
                   then
                     F.Element (3)
                     & (if F.Element (3) in "InvalidInput" | "OutOfRange"
                        then ":re"
                        else "")
                   elsif Column in "o" | "scale"
                   then F.Element (4)
                   elsif Column = "k"
                   then F.Element (5)
                   elsif Column = "x"
                   then F.Element (6)
                   else "-");
            begin
               Converted.Fields.Clear;
               for Column of Data.Columns loop
                  Converted.Fields.Append (Field_Value (Column));
               end loop;
               Data.Rows.Append (Converted);
            end;
         end loop;
      end Append_More;
      procedure Properties is
         type Samples is array (Positive range <>) of Real;
         Small             : constant Samples :=
           [F64 (1.0e-12), F64 (1.0e-9), F64 (1.0e-6)];
         Order             : constant Samples :=
           [F64 (1.0e-9), F64 (1.0e-4), F64 (0.01), F64 (0.3), One];
         Grid              : constant Samples :=
           [F64 (1.0e-6),
            F64 (0.001),
            F64 (0.01),
            F64 (0.7),
            F64 (0.9),
            One,
            F64 (3.0),
            F64 (50.0),
            F64 (77.0),
            F64 (100.0),
            F64 (999.0),
            F64 (2.0e4)];
         Previous, Re, Now : Real;
      begin
         --  Given small Re, then each applicable fit tends to Stokes.
         for X of Small loop
            for L in Law range Stokes .. Almedeij loop
               Assert
                 (abs (D.Call (L) (X).Value / (F64 (24.0) / X) - One)
                  <= F64 (1.0e-3),
                  Name (L) & " Stokes limit");
            end loop;
            Assert
              (abs (D.Call (Oseen) (X).Value / D.Call (Stokes) (X).Value - One)
               <= X + 4.0 * Epsilon,
               "Oseen limit");
            Assert
              (abs (D.Call (Schiller_Naumann) (X).Value
                    / D.Call (Stokes) (X).Value
                    - One)
               <= F64 (0.2) * Powf (X, F64 (0.687)) + 4.0 * Epsilon,
               "Schiller limit");
         end loop;
         for X of Order loop
            Assert
              (D.Call (Stokes) (X).Value <= D.Call (Schiller_Naumann) (X).Value
               and then abs ((D.Call (Oseen) (X).Value
                              - D.Call (Stokes) (X).Value)
                             - F64 (4.5))
                        <= 4.0 * Epsilon * D.Call (Oseen) (X).Value,
               "basic order and correction");
         end loop;
         Assert
           (abs (D.Call (Schiller_Naumann) (Small (1)).Value
                 / D.Call (Stokes) (Small (1)).Value
                 - One)
            <= F64 (1.0e-8),
            "Schiller tiny limit");
         Assert
           (D.Call (Schiller_Naumann) (Schiller_Naumann_Re_Max).Value
            in F64 (0.43) .. F64 (0.44),
            "Newton limit");
         --  Given increasing Re below the minimum, then Cd falls.
         for L in Law range Schiller_Naumann .. Ceylan loop
            Previous := Max_Value;
            for Step in 0 .. 40 loop
               Re := Powf (F64 (10.0), Real (Step) / F64 (10.0) - One);
               Now := D.Call (L) (Re).Value;
               Assert (Now < Previous, Name (L) & " falls");
               Previous := Now;
            end loop;
            for X of Grid loop
               declare
                  Got : constant Result := D.Call (L) (X);
                  Ref : constant Double.Result := Wide.Call (L) (To_F64 (X));
               begin
                  if Got.Success then
                     Assert
                       (Ref.Success
                        and then abs (To_F64 (Got.Value) - Ref.Value)
                                 <= 16.0 * To_F64 (Epsilon) * Ref.Value,
                        Name (L) & " precision agreement");
                  end if;
               end;
            end loop;
         end loop;
      end Properties;
      Counts  : constant array (Law) of Natural :=
        [16, 18, 25, 35, 34, 37, 20, 16];
   begin
      Append_More;
      --  Given generated rows, when replayed, then O/X/P and named errors pass.
      for L in Law loop
         Current := L;
         declare
            R : constant Replay.Report :=
              Replay.Run (Data, Name (L), Evaluate'Access);
         begin
            Assert
              (R.Rows = Counts (L) and then R.Failures = 0,
               Name (L) & " replay" & R.Rows'Image & R.Failures'Image);
         end;
      end loop;
      Properties;
   end Check_Drag;
   procedure Drag (T : in out Test) is
      pragma Unreferenced (T);
      procedure Check_Single is new Check_Drag (Float, Single, Narrow, "_f32");
      procedure Check_Double is new Check_Drag (Long_Float, Double, Wide, "");
   begin
      Check_Single;
      Check_Double;
   end Drag;
end Foundation_Tests;
