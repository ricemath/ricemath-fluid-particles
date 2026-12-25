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

   function Check_Shape_Factor
     (X : Real; Name : String; Minimum : Real) return Result
   is (if not Is_Finite (X) or else X <= 0.0 or else X > 1.0
       then
         Failure
           (Invalid_Input,
            Name,
            "must be finite, greater than 0 and at most 1")
       elsif X < Minimum
       then
         Failure
           (Out_Of_Range,
            Name,
            "below the lower end of the stated range of the correlation")
       else (True, 0, 0, Invalid_Input, 0.0));

   function Haider_Levenspiel_Shape_Drag_Coefficient
     (Re, Sphericity : Real) return Result
   is
      Check : constant Result :=
        Check_Reynolds (Re, Haider_Levenspiel_Shape_Re_Max);
      Shape : constant Result :=
        Check_Shape_Factor
          (Sphericity, "sphericity", Haider_Levenspiel_Shape_Sphericity_Min);
   begin
      if not Check.Success then
         return Check;
      elsif not Shape.Success then
         return Shape;
      end if;
      declare
         P : constant Real := Sphericity;
         A : constant Real :=
           Exp (F64 (2.3288) + P * (F64 (-6.4581) + P * F64 (2.4486)));
         B : constant Real := F64 (0.0964) + F64 (0.5565) * P;
         C : constant Real :=
           Exp
             (F64 (4.905)
              + P
                * (F64 (-13.8944) + P * (F64 (18.4222) + P * F64 (-10.2599))));
         D : constant Real :=
           Exp
             (F64 (1.4681)
              + P
                * (F64 (12.2584) + P * (F64 (-20.7322) + P * F64 (15.8855))));
      begin
         return
           Value
             ((F64 (24.0) / Re)
              * (One + A * Powf (Re, B))
              + C * Re / (Re + D));
      end;
   end Haider_Levenspiel_Shape_Drag_Coefficient;

   function Ganser_Drag_Coefficient (Re, Sphericity : Real) return Result is
      Check : constant Result := Check_Reynolds (Re, Ganser_Re_Max);
      Shape : constant Result :=
        Check_Shape_Factor (Sphericity, "sphericity", Ganser_Sphericity_Min);
   begin
      if not Check.Success then
         return Check;
      elsif not Shape.Success then
         return Shape;
      end if;
      declare
         W  : constant Real := Sqrt (Sphericity);
         K1 : constant Real := F64 (3.0) * W / (W + F64 (2.0));
         K2 : constant Real :=
           Powf
             (F64 (10.0),
              F64 (1.8148) * Powf (-Log10 (Sphericity), F64 (0.5743)));
         R  : constant Real := Re * K1 * K2;
      begin
         return
           Value
             (K2
              * ((F64 (24.0) / R)
                 * (One + F64 (0.1118) * Powf (R, F64 (0.6567)))
                 + F64 (0.4305) * R / (R + F64 (3305.0))));
      end;
   end Ganser_Drag_Coefficient;

   function Holzer_Sommerfeld_Drag_Coefficient
     (Re, Sphericity, Crosswise_Sphericity : Real) return Result
   is
      Check : constant Result := Check_Reynolds (Re, Holzer_Sommerfeld_Re_Max);
      Shape : constant Result :=
        Check_Shape_Factor (Sphericity, "sphericity", 0.0);
      Cross : constant Result :=
        Check_Shape_Factor (Crosswise_Sphericity, "crosswise_sphericity", 0.0);
   begin
      if not Check.Success then
         return Check;
      elsif not Shape.Success then
         return Shape;
      elsif not Cross.Success then
         return Cross;
      end if;
      declare
         P  : constant Real := Sphericity;
         Pc : constant Real := Crosswise_Sphericity;
         S  : constant Real :=
           Powf (F64 (10.0), F64 (0.4) * Powf (-Log10 (P), F64 (0.2)));
      begin
         return
           Value
             (F64 (8.0)
              / (Re * Sqrt (Pc))
              + F64 (16.0) / (Re * Sqrt (P))
              + F64 (3.0) / (Sqrt (Re) * Powf (P, F64 (0.75)))
              + F64 (0.42) * S / Pc);
      end;
   end Holzer_Sommerfeld_Drag_Coefficient;

   function Tran_Cong_Drag_Coefficient
     (Re, Diameter_Ratio, Circularity : Real) return Result
   is
      Check : constant Result := Check_Reynolds (Re, Tran_Cong_Re_Max);
      Circ  : constant Result :=
        Check_Shape_Factor (Circularity, "circularity", 0.0);
   begin
      if not Check.Success then
         return Check;
      elsif not Is_Finite (Diameter_Ratio) or else Diameter_Ratio <= 0.0 then
         return
           Failure
             (Invalid_Input,
              "diameter_ratio",
              "must be finite and greater than 0");
      elsif not Circ.Success then
         return Circ;
      end if;
      declare
         R    : constant Real := Diameter_Ratio;
         X    : constant Real := R * Re;
         Root : constant Real := Sqrt (Circularity);
      begin
         return
           Value
             (F64 (24.0)
              * R
              / Re
              * (One + F64 (0.15) / Root * Powf (X, F64 (0.687)))
              + F64 (0.42)
                * R
                * R
                / (Root * (One + F64 (42500.0) * Powf (X, F64 (-1.16)))));
      end;
   end Tran_Cong_Drag_Coefficient;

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

   function Haider_Levenspiel_Shape_Drag_Coefficient
     (Re, Sphericity : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Haider_Levenspiel_Shape_Drag_Coefficient (X (1), X (2)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Re.Value, Sphericity.Value],
           [Re.Std_Dev, Sphericity.Std_Dev],
           "re,sphericity");
   end Haider_Levenspiel_Shape_Drag_Coefficient;

   function Ganser_Drag_Coefficient
     (Re, Sphericity : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Ganser_Drag_Coefficient (X (1), X (2)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Re.Value, Sphericity.Value],
           [Re.Std_Dev, Sphericity.Std_Dev],
           "re,sphericity");
   end Ganser_Drag_Coefficient;

   function Holzer_Sommerfeld_Drag_Coefficient
     (Re, Sphericity, Crosswise_Sphericity : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Holzer_Sommerfeld_Drag_Coefficient (X (1), X (2), X (3)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Re.Value, Sphericity.Value, Crosswise_Sphericity.Value],
           [Re.Std_Dev, Sphericity.Std_Dev, Crosswise_Sphericity.Std_Dev],
           "re,sphericity,crosswise_sphericity");
   end Holzer_Sommerfeld_Drag_Coefficient;

   function Tran_Cong_Drag_Coefficient
     (Re, Diameter_Ratio, Circularity : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Tran_Cong_Drag_Coefficient (X (1), X (2), X (3)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Re.Value, Diameter_Ratio.Value, Circularity.Value],
           [Re.Std_Dev, Diameter_Ratio.Std_Dev, Circularity.Std_Dev],
           "re,diameter_ratio,circularity");
   end Tran_Cong_Drag_Coefficient;

end Drag_Simple;
