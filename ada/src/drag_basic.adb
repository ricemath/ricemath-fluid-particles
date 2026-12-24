package body Drag_Basic is
   package Wide_Math renames Ricemath_Fluid_Particles.Double.Math;
   function Stokes_Drag_Coefficient (Re : Real) return Result
   is (declare
         Check : constant Result := Check_Reynolds (Re, Stokes_Re_Max);
       begin
         (if Check.Success then Value (F64 (24.0) / Re) else Check));
   function Oseen_Drag_Coefficient (Re : Real) return Result
   is (declare
         Check : constant Result := Check_Reynolds (Re, Oseen_Re_Max);
       begin
         (if Check.Success
          then Value (F64 (24.0) / Re + F64 (4.5))
          else Check));
   function Schiller_Naumann_Drag_Coefficient (Re : Real) return Result
   is (declare
         Check : constant Result :=
           Check_Reynolds (Re, Schiller_Naumann_Re_Max);
       begin
         (if Check.Success
          then
            --  Rust evaluates this fit in f64 before one conversion.
            (declare
               R : constant Long_Float := To_F64 (Re);
             begin
               Value
                 (F64 (24.0 / R * (1.0 + 0.15 * Wide_Math."**" (R, 0.687)))))
          else Check));

   function Single
     (Plain : Result;
      Re    : U.Measured;
      Slope : Real;
      Upper : Real) return U.Measured_Result
   is (U.Propagate
         (Plain,
          [Re.Value],
          [Re.Std_Dev],
          [Slope],
          [(Low => 0.0, High => Upper)],
          "re"));
   function Stokes_Slope (R : Real) return Real
   is (-F64 (24.0) / (R * R));
   function Stokes_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result
   is (Single
         (Stokes_Drag_Coefficient (Re.Value),
          Re,
          (if Re.Value > 0.0 then Stokes_Slope (Re.Value) else 0.0),
          Stokes_Re_Max));
   function Stokes_Drag_Coefficient
     (Re : U.Measured; Corr : U.Correlation) return U.Measured_Result
   is (U.Propagate
         (Stokes_Drag_Coefficient (Re.Value),
          [Re.Value],
          [Re.Std_Dev],
          [(if Re.Value > 0.0 then Stokes_Slope (Re.Value) else 0.0)],
          [(Low => 0.0, High => Stokes_Re_Max)],
          "re",
          Corr));
   function Oseen_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result
   is (Single
         (Oseen_Drag_Coefficient (Re.Value),
          Re,
          (if Re.Value > 0.0 then Stokes_Slope (Re.Value) else 0.0),
          Oseen_Re_Max));
   function Schiller_Naumann_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result
   is (Single
         (Schiller_Naumann_Drag_Coefficient (Re.Value),
          Re,
          (if Re.Value > 0.0
           then
             Stokes_Slope (Re.Value)
             - F64 (3.6) * F64 (0.313) * Powf (Re.Value, F64 (-1.313))
           else 0.0),
          Schiller_Naumann_Re_Max));
end Drag_Basic;
