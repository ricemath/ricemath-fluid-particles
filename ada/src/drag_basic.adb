with Ada.Numerics.Generic_Elementary_Functions;

package body Drag_Basic is
   package Wide_Math is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   function Stokes_Drag_Coefficient (Re : Real) return Result is
      Check : constant Result := Check_Reynolds (Re, Stokes_Re_Max);
   begin
      if not Check.Success then
         return Check;
      end if;
      return Checked_Value (F64 (24.0) / Re);
   end Stokes_Drag_Coefficient;
   function Oseen_Drag_Coefficient (Re : Real) return Result is
      Check : constant Result := Check_Reynolds (Re, Oseen_Re_Max);
   begin
      if not Check.Success then
         return Check;
      end if;
      return Checked_Value (F64 (24.0) / Re + F64 (4.5));
   end Oseen_Drag_Coefficient;
   function Schiller_Naumann_Drag_Coefficient (Re : Real) return Result is
      Check : constant Result := Check_Reynolds (Re, Schiller_Naumann_Re_Max);
      R     : Long_Float;
   begin
      if not Check.Success then
         return Check;
      end if;
      --  Rust evaluates this empirical fit in f64 before one conversion.
      R := To_F64 (Re);
      return
        Checked_Value
          (F64 (24.0 / R * (1.0 + 0.15 * Wide_Math."**" (R, 0.687))));
   end Schiller_Naumann_Drag_Coefficient;
end Drag_Basic;
