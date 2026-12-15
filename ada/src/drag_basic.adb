with Ada.Numerics.Generic_Elementary_Functions;

package body Drag_Basic is
   package Wide_Math is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   function Stokes_Drag_Coefficient (Re : Real) return Result
   is (declare
         Check : constant Result := Check_Reynolds (Re, Stokes_Re_Max);
       begin
         (if Check.Success then Checked_Value (F64 (24.0) / Re) else Check));
   function Oseen_Drag_Coefficient (Re : Real) return Result
   is (declare
         Check : constant Result := Check_Reynolds (Re, Oseen_Re_Max);
       begin
         (if Check.Success
          then Checked_Value (F64 (24.0) / Re + F64 (4.5))
          else Check));
   function Schiller_Naumann_Drag_Coefficient (Re : Real) return Result
   is (declare
         Check : constant Result :=
           Check_Reynolds (Re, Schiller_Naumann_Re_Max);
         R     : constant Long_Float := To_F64 (Re);
       begin
         (if Check.Success
            --  Rust evaluates this empirical fit in f64 before conversion.
          then
            Checked_Value
              (F64 (24.0 / R * (1.0 + 0.15 * Wide_Math."**" (R, 0.687))))
          else Check));
end Drag_Basic;
