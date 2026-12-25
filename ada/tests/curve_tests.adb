with Drag_Curve;
with Fixture_Support;          use Fixture_Support;
with AUnit.Assertions;         use AUnit.Assertions;
with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;

--  Measured overloads of the sphere drag curves, replayed against
--  tests/data/uncertain_reference.tsv (relative tolerance 1e-9).

package body Curve_Tests is
   package Curve is new Drag_Curve (Long_Float, Double);
   package U renames Curve.U;

   H      : constant Character := ASCII.HT;
   Header : constant String :=
     "function"
     & H
     & "values"
     & H
     & "std_dev"
     & H
     & "value"
     & H
     & "gradient"
     & H
     & "output_std_dev";

   function Near (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0e-9 * abs B);

   function Run (Name : String; Re : U.Measured) return U.Measured_Result;
   function Plain (Name : String; Re : Long_Float) return Double.Result;

   function Run (Name : String; Re : U.Measured) return U.Measured_Result is
   begin
      if Name = "clift_gauvin_drag_coefficient_u" then
         return Curve.Clift_Gauvin_Drag_Coefficient (Re);
      elsif Name = "haider_levenspiel_drag_coefficient_u" then
         return Curve.Haider_Levenspiel_Drag_Coefficient (Re);
      elsif Name = "morrison_drag_coefficient_u" then
         return Curve.Morrison_Drag_Coefficient (Re);
      elsif Name = "almedeij_drag_coefficient_u" then
         return Curve.Almedeij_Drag_Coefficient (Re);
      elsif Name = "ceylan_drag_coefficient_u" then
         return Curve.Ceylan_Drag_Coefficient (Re);
      end if;
      raise Constraint_Error with "unknown function " & Name;
   end Run;

   function Plain (Name : String; Re : Long_Float) return Double.Result is
   begin
      if Name = "clift_gauvin_drag_coefficient_u" then
         return Curve.Clift_Gauvin_Drag_Coefficient (Re);
      elsif Name = "haider_levenspiel_drag_coefficient_u" then
         return Curve.Haider_Levenspiel_Drag_Coefficient (Re);
      elsif Name = "morrison_drag_coefficient_u" then
         return Curve.Morrison_Drag_Coefficient (Re);
      elsif Name = "almedeij_drag_coefficient_u" then
         return Curve.Almedeij_Drag_Coefficient (Re);
      end if;
      return Curve.Ceylan_Drag_Coefficient (Re);
   end Plain;

   procedure Measured_Curves (T : in out Test) is
      pragma Unreferenced (T);
      Data    : constant Table :=
        Read ("tests/data/uncertain_reference.tsv", Header);
      Checked : Natural := 0;
   begin
      --  Given a reference row, value bits, gradient and deviation agree.
      for Item of Data.Rows loop
         declare
            Name : constant String := Field (Data, Item, "function");
         begin
            if Name
               in "clift_gauvin_drag_coefficient_u"
                | "haider_levenspiel_drag_coefficient_u"
                | "morrison_drag_coefficient_u"
                | "almedeij_drag_coefficient_u"
                | "ceylan_drag_coefficient_u"
            then
               declare
                  Re : constant Long_Float :=
                    Number (Field (Data, Item, "values"), Item.Line);
                  Sd : constant Long_Float :=
                    Number (Field (Data, Item, "std_dev"), Item.Line);
                  R  : constant U.Measured_Result :=
                    Run (Name, (Value => Re, Std_Dev => Sd));
                  P  : constant Double.Result := Plain (Name, Re);
               begin
                  Assert (R.Success and then P.Success, Name & " success");
                  Assert (R.Output.Raw_Value = P.Value, Name & " bits");
                  Assert
                    (Near
                       (R.Output.Raw_Value,
                        Number (Field (Data, Item, "value"), Item.Line))
                     or else abs (R.Output.Raw_Value) > 1.0e12,
                     Name & " value");
                  Assert
                    (Near
                       (R.Output.Gradient (1),
                        Number (Field (Data, Item, "gradient"), Item.Line)),
                     Name & " gradient" & Item.Line'Image);
                  Assert
                    (Near
                       (R.Output.Raw_Dev,
                        Number
                          (Field (Data, Item, "output_std_dev"), Item.Line)),
                     Name & " std_dev" & Item.Line'Image);
                  Checked := Checked + 1;
               end;
            end if;
         end;
      end loop;
      Assert (Checked >= 15, "all curve rows replayed");
      --  Given an exact input, then the deviation is zero.
      Assert
        (Curve.Morrison_Drag_Coefficient ((Value => 10.0, Std_Dev => 0.0))
           .Output
           .Raw_Dev
         = 0.0,
         "exact input");
      --  Given a two deviation interval below the Ceylan range, then warn.
      declare
         R : constant U.Measured_Result :=
           Curve.Ceylan_Drag_Coefficient ((Value => 0.15, Std_Dev => 0.05));
      begin
         Assert (R.Success, "near limit is not an error");
         Assert (U.Note_Text (R.Output) = "near_limit: re", "near_limit");
      end;
      --  Given a plain error, then the error is kept; a bad deviation fails.
      Assert
        (not Curve.Clift_Gauvin_Drag_Coefficient
               ((Value => 4.0e5, Std_Dev => 1.0))
               .Success,
         "plain error kept");
      Assert
        (not Curve.Haider_Levenspiel_Drag_Coefficient
               ((Value => 10.0, Std_Dev => -1.0))
               .Success,
         "negative std_dev");
   end Measured_Curves;
end Curve_Tests;
