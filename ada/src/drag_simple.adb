package body Drag_Simple is
   use Ricemath_Fluid_Particles;
   function Cheng_Drag_Coefficient (Re : Real) return Result is
      Check : constant Result := Check_Reynolds (Re, F64 (2.0e5));
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         Stokes : constant Real := F64 (24.0) / Re;
         Y      : constant Real := F64 (0.04) * Powf (Re, F64 (0.38));
      begin
         return
           Value
             (Stokes
              * Powf (One + F64 (0.27) * Re, F64 (0.43))
              - F64 (0.47) * Exp_M1 (-Y));
      end;
   end Cheng_Drag_Coefficient;
   function Khan_Richardson_Drag_Coefficient (Re : Real) return Result is
      Check : constant Result := Check_Reynolds (Re, F64 (1.0e5));
   begin
      if not Check.Success then
         return Check;
      end if;
      return
        Value
          (Powf
             (F64 (2.49)
              * Powf (Re, F64 (-0.328))
              + F64 (0.34) * Powf (Re, F64 (0.067)),
              F64 (3.18)));
   end Khan_Richardson_Drag_Coefficient;
   function Swamee_Ojha_Drag_Coefficient (Re : Real) return Result is
      Check : constant Result := Check_Reynolds (Re, F64 (1.5e5));
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         U : constant Real := F64 (24.0) / Re;
         R : constant Real :=
           Powf (F64 (130.0) / Re, F64 (0.72))
           * Powf (Re / F64 (24.0), F64 (1.6));
         B : constant Real :=
           Powf (Powf (F64 (40000.0) / Re, F64 (2.0)) + One, F64 (-0.25));
         Q : constant Real :=
           B
           * Powf (Re / F64 (24.0), F64 (4.0))
           / (F64 (16.0) * Powf (One + R, F64 (2.5)));
      begin
         return
           Value
             (U * Powf (One + R, F64 (0.625)) * Powf (One + Q, F64 (0.25)));
      end;
   end Swamee_Ojha_Drag_Coefficient;
   function Rouse_Drag_Coefficient (Re : Real) return Result is
      Check : constant Result := Check_Reynolds (Re, F64 (2.0e5));
   begin
      if not Check.Success then
         return Check;
      end if;
      return Value (F64 (24.0) / Re + F64 (3.0) / Sqrt (Re) + F64 (0.34));
   end Rouse_Drag_Coefficient;
   function Engelund_Hansen_Drag_Coefficient (Re : Real) return Result is
      Check : constant Result := Check_Reynolds (Re, F64 (2.0e5));
   begin
      if not Check.Success then
         return Check;
      end if;
      return Value (F64 (24.0) / Re + F64 (1.5));
   end Engelund_Hansen_Drag_Coefficient;
   function Graf_Drag_Coefficient (Re : Real) return Result is
      Check : constant Result := Check_Reynolds (Re, F64 (2.0e5));
   begin
      if not Check.Success then
         return Check;
      end if;
      return
        Value (F64 (24.0) / Re + F64 (7.3) / (One + Sqrt (Re)) + F64 (0.25));
   end Graf_Drag_Coefficient;
   function Mikhailov_Freire_Drag_Coefficient (Re : Real) return Result is
      Check : constant Result := Check_Reynolds (Re, F64 (118_300.0));
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         A : constant Real :=
           F64 (1_617_933.0 / 2030.0)
           + Re * (F64 (178_861.0 / 1063.0) + F64 (1219.0 / 1084.0) * Re);
         B : constant Real :=
           F64 (77_531.0 / 422.0)
           + Re * (F64 (13_529.0 / 976.0) - F64 (1.0 / 71_154.0) * Re);
      begin
         return Value (F64 (3808.0 / 681.0) * A / B / Re);
      end;
   end Mikhailov_Freire_Drag_Coefficient;
   function Hadamard_Rybczynski_Factor (Viscosity_Ratio : Real) return Result
   is (if not Is_Finite (Viscosity_Ratio)
       then Failure (Invalid_Input, "viscosity_ratio", "must be finite")
       elsif Viscosity_Ratio < Zero
       then Failure (Invalid_Input, "viscosity_ratio", "must be at least 0")
       else
         Value
           ((Two / F64 (3.0) + Viscosity_Ratio) / (One + Viscosity_Ratio)));
end Drag_Simple;
