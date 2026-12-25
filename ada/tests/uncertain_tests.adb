with Drag_Basic;
with Numbers;
with AUnit.Assertions;         use AUnit.Assertions;
with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;

package body Uncertain_Tests is
   package Drag is new Drag_Basic (Long_Float, Double);
   package U renames Drag.U;
   package Num is new Numbers (Long_Float, Double);
   package NU renames Num.U;
   use type U.Note_Kind;

   procedure Measured_Drag (T : in out Test) is
      pragma Unreferenced (T);
      Plain : constant Double.Result := Drag.Stokes_Drag_Coefficient (0.5);
      R     : constant U.Measured_Result :=
        Drag.Stokes_Drag_Coefficient ((Value => 0.5, Std_Dev => 0.01));
      Exact : constant U.Measured_Result :=
        Drag.Stokes_Drag_Coefficient ((Value => 0.5, Std_Dev => 0.0));
      Bad   : constant U.Measured_Result :=
        Drag.Stokes_Drag_Coefficient ((Value => 0.5, Std_Dev => -1.0));
      Edge  : constant U.Measured_Result :=
        Drag.Stokes_Drag_Coefficient ((Value => 0.995, Std_Dev => 0.01));
      Item  : U.Measured_Out;
   begin
      Assert (R.Success and then Plain.Success, "success");
      Assert (R.Output.Raw_Value = Plain.Value, "nominal bits");
      Assert
        (abs (R.Output.Raw_Dev - 96.0 * 0.01) < 1.0e-12, "std_dev = |g| s");
      Assert (abs (R.Output.Gradient (1) + 96.0) < 1.0e-12, "gradient");
      Assert (U.Note_Text (R.Output) = "", "no note");
      Assert (Exact.Success and then Exact.Output.Raw_Dev = 0.0, "exact");
      Assert (not Bad.Success, "negative std_dev");
      Assert (Bad.Problem.Name = "std_dev", "names std_dev");
      Assert
        (not Drag.Stokes_Drag_Coefficient ((Value => 2.0, Std_Dev => 0.1))
               .Success,
         "plain error kept");
      Assert (Edge.Success, "limit warning is not an error");
      Assert (U.Note_Text (Edge.Output) = "near_limit: re", "near_limit");
      Assert
        (U.Image (Edge.Output)'Length > 0
         and then U.Image (Edge.Output) (U.Image (Edge.Output)'Last) = ')',
         "image");
      Item := R.Output;
      U.Apply_Seam (Item, 2.0, 0.01, 1, "re");
      Assert (Item.Raw_Dev = 2.01 and then Item.Note = U.Near_Limit, "u + s");
      Assert
        (abs (abs Item.Gradient (1) * 0.01 - 2.01) < 1.0e-9, "gradient scale");
      Item := R.Output;
      U.Apply_Seam (Item, 0.0, 0.0, 1, "re");
      Assert (Item.Raw_Dev = 0.0 and then Item.Available, "u = s = 0");
      Item := R.Output;
      U.Apply_Seam (Item, 1.0, 0.02, 1, "re");
      Assert (not Item.Available, "unavailable");
      begin
         Item.Raw_Value := U.Value (Item);
         Assert (False, "read must raise");
      exception
         when U.Unavailable_Value =>
            null;
      end;
   end Measured_Drag;
   procedure Numeric_Gradient (T : in out Test) is
      pragma Unreferenced (T);
      D   : constant Long_Float := 0.001;
      Ar  : constant Double.Result :=
        Num.Archimedes_Number (D, 2500.0, 1000.0, 0.001, 9.81);
      R   : constant NU.Measured_Result :=
        Num.Archimedes_Number
          ((D, 1.0e-5),
           (2500.0, 0.0),
           (1000.0, 0.0),
           (0.001, 0.0),
           (9.81, 0.0));
      Bad : constant NU.Measured_Result :=
        Num.Archimedes_Number
          ((-D, 1.0e-5),
           (2500.0, 0.0),
           (1000.0, 0.0),
           (0.001, 0.0),
           (9.81, 0.0));
   begin
      Assert (R.Success and then Ar.Success, "success");
      Assert (R.Output.Raw_Value = Ar.Value, "nominal bits");
      --  Ar is proportional to d**3, so dAr/dd = 3 Ar / d.
      Assert
        (abs (R.Output.Gradient (1) - 3.0 * Ar.Value / D)
         < 1.0e-6 * abs (3.0 * Ar.Value / D),
         "numeric gradient");
      Assert
        (abs (R.Output.Raw_Dev - 3.0 * Ar.Value / D * 1.0e-5)
         < 1.0e-6 * R.Output.Raw_Dev,
         "std_dev");
      Assert (not Bad.Success, "plain error kept");
   end Numeric_Gradient;

end Uncertain_Tests;
