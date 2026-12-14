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
   begin
      --  Given Rust constants, compare stored values in both real types.
      for Item of Constants loop
         Assert (Item.Actual = Item.Expected, "Rust binary64 constant");
      end loop;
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
   begin
      Assert (Version = "0.1.1", "Cargo version");
      Single_Check;
      Double_Check;
      Single_Records;
      Double_Records;
   end Constants;
end Foundation_Tests;
