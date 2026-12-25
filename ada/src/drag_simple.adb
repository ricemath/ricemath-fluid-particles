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
   function Hadamard_Rybczynski_Drag_Coefficient
     (Re, Viscosity_Ratio : Real) return Result
   is
      Check  : constant Result := Check_Reynolds (Re, Stokes_Re_Max);
      Factor : constant Result := Hadamard_Rybczynski_Factor (Viscosity_Ratio);
   begin
      if not Check.Success then
         return Check;
      elsif not Factor.Success then
         return Factor;
      end if;
      return Value (Factor.Value * (F64 (24.0) / Re));
   end Hadamard_Rybczynski_Drag_Coefficient;
   function Hadamard_Rybczynski_Terminal_Velocity
     (Diameter, Rho_Particle, Rho_Fluid, Mu, Mu_Particle, G : Real)
      return Result
   is
      function Bad (Name : String; V : Real; Zero_Ok : Boolean) return Result
      is (if not Is_Finite (V)
          then Failure (Invalid_Input, Name, "must be finite")
          elsif V < Zero
          then Failure (Invalid_Input, Name, "must be at least 0")
          elsif V = Zero and then not Zero_Ok
          then Failure (Invalid_Input, Name, "must be greater than 0")
          else (True, 0, 0, Invalid_Input, 0.0));
      function First (A, B : Result) return Result
      is (if A.Success then B else A);
      Check : constant Result :=
        First
          (Bad ("diameter", Diameter, False),
           First
             (Bad ("rho_particle", Rho_Particle, False),
              First
                (Bad ("rho_fluid", Rho_Fluid, False),
                 First
                   (Bad ("mu", Mu, False),
                    First
                      (Bad ("mu_particle", Mu_Particle, True),
                       Bad ("g", G, False))))));
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         Ratio  : constant Real := Mu_Particle / Mu;
         Factor : constant Result :=
           (if Is_Finite (Ratio)
            then Hadamard_Rybczynski_Factor (Ratio)
            else Value (One));
         F      : constant Real :=
           (if Factor.Success then Factor.Value else One);
         V0     : constant Real :=
           G
           * Diameter
           * (Diameter / Mu)
           * abs (Rho_Particle - Rho_Fluid)
           / F64 (18.0);
         V      : Real;
      begin
         if not Factor.Success then
            return Factor;
         end if;
         V := V0;
         if Rho_Fluid * V * Diameter / Mu > Stokes_Re_Max then
            return
              Failure
                (Out_Of_Range,
                 "diameter",
                 "the particle Reynolds number is above the range of "
                 & "Stokes' law");
         end if;
         V := V / F;
         if Rho_Fluid * V * Diameter / Mu > Stokes_Re_Max then
            return
              Failure
                (Out_Of_Range,
                 "re",
                 "the particle Reynolds number is above the range of "
                 & "Stokes' law");
         end if;
         return Value (V);
      end;
   end Hadamard_Rybczynski_Terminal_Velocity;

   function Cheng_Drag_Coefficient (Re : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Cheng_Drag_Coefficient (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Re.Value], [Re.Std_Dev], "re");
   end Cheng_Drag_Coefficient;

   function Khan_Richardson_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Khan_Richardson_Drag_Coefficient (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Re.Value], [Re.Std_Dev], "re");
   end Khan_Richardson_Drag_Coefficient;

   function Swamee_Ojha_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Swamee_Ojha_Drag_Coefficient (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Re.Value], [Re.Std_Dev], "re");
   end Swamee_Ojha_Drag_Coefficient;

   function Rouse_Drag_Coefficient (Re : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Rouse_Drag_Coefficient (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Re.Value], [Re.Std_Dev], "re");
   end Rouse_Drag_Coefficient;

   function Engelund_Hansen_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Engelund_Hansen_Drag_Coefficient (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Re.Value], [Re.Std_Dev], "re");
   end Engelund_Hansen_Drag_Coefficient;

   function Graf_Drag_Coefficient (Re : U.Measured) return U.Measured_Result is
      function Plain (X : U.Real_Array) return Result
      is (Graf_Drag_Coefficient (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Re.Value], [Re.Std_Dev], "re");
   end Graf_Drag_Coefficient;

   function Mikhailov_Freire_Drag_Coefficient
     (Re : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Mikhailov_Freire_Drag_Coefficient (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Re.Value], [Re.Std_Dev], "re");
   end Mikhailov_Freire_Drag_Coefficient;

   function Hadamard_Rybczynski_Factor
     (Viscosity_Ratio : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Hadamard_Rybczynski_Factor (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Viscosity_Ratio.Value],
           [Viscosity_Ratio.Std_Dev],
           "viscosity_ratio");
   end Hadamard_Rybczynski_Factor;

   function Hadamard_Rybczynski_Drag_Coefficient
     (Re, Viscosity_Ratio : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Hadamard_Rybczynski_Drag_Coefficient (X (1), X (2)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Re.Value, Viscosity_Ratio.Value],
           [Re.Std_Dev, Viscosity_Ratio.Std_Dev],
           "re,viscosity_ratio");
   end Hadamard_Rybczynski_Drag_Coefficient;

   function Hadamard_Rybczynski_Terminal_Velocity
     (Diameter, Rho_Particle, Rho_Fluid, Mu, Mu_Particle, G : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Hadamard_Rybczynski_Terminal_Velocity
            (X (1), X (2), X (3), X (4), X (5), X (6)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Diameter.Value,
            Rho_Particle.Value,
            Rho_Fluid.Value,
            Mu.Value,
            Mu_Particle.Value,
            G.Value],
           [Diameter.Std_Dev,
            Rho_Particle.Std_Dev,
            Rho_Fluid.Std_Dev,
            Mu.Std_Dev,
            Mu_Particle.Std_Dev,
            G.Std_Dev],
           "diameter,rho_particle,rho_fluid,mu,mu_particle,g");
   end Hadamard_Rybczynski_Terminal_Velocity;

end Drag_Simple;
