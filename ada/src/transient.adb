package body Transient is
   use Ricemath_Fluid_Particles;
   Pass : constant Result := (True, 0, 0, Invalid_Input, 0.0);
   function Positive_Check (Name : String; V : Real) return Result
   is (if not Is_Finite (V)
       then Failure (Invalid_Input, Name, "must be finite")
       elsif V < Zero
       then Failure (Invalid_Input, Name, "must be at least 0")
       elsif V = Zero
       then Failure (Invalid_Input, Name, "must be greater than 0")
       else Pass);
   function Finite_Check (Name : String; V : Real) return Result
   is (if Is_Finite (V)
       then Pass
       else Failure (Invalid_Input, Name, "must be finite"));
   --  Checks in the order time, tau, v0, v_terminal.
   function Check_State (Time, Tau, V0, V_Terminal : Real) return Result;
   function Check_State (Time, Tau, V0, V_Terminal : Real) return Result is
      --  Each check has its own constant: a Result keeps its discriminants.
      R1 : constant Result := Finite_Check ("time", Time);
      R2 : constant Result := Positive_Check ("tau", Tau);
      R3 : constant Result := Finite_Check ("v0", V0);
   begin
      if not R1.Success then
         return R1;
      elsif Time < Zero then
         return Failure (Invalid_Input, "time", "must be at least 0");
      elsif not R2.Success then
         return R2;
      elsif not R3.Success then
         return R3;
      end if;
      return Finite_Check ("v_terminal", V_Terminal);
   end Check_State;
   function Stokes_Relaxation_Time
     (Diameter, Rho_Particle, Mu : Real) return Result
   is
      R1 : constant Result := Positive_Check ("diameter", Diameter);
      R2 : constant Result := Positive_Check ("rho_particle", Rho_Particle);
      R3 : constant Result := Positive_Check ("mu", Mu);
   begin
      if not R1.Success then
         return R1;
      elsif not R2.Success then
         return R2;
      elsif not R3.Success then
         return R3;
      end if;
      return Value (Rho_Particle * Diameter * (Diameter / Mu) / F64 (18.0));
   end Stokes_Relaxation_Time;
   function Stokes_Transient_Velocity
     (Time, Tau, V0, V_Terminal : Real) return Result
   is
      R : constant Result := Check_State (Time, Tau, V0, V_Terminal);
   begin
      if not R.Success then
         return R;
      end if;
      declare
         X : constant Real := Time / Tau;
         P : constant Real := -Exp_M1 (-X);
      begin
         return Value (V0 * Exp (-X) + V_Terminal * P);
      end;
   end Stokes_Transient_Velocity;
   function Stokes_Transient_Distance
     (Time, Tau, V0, V_Terminal : Real) return Result
   is
      R : constant Result := Check_State (Time, Tau, V0, V_Terminal);
   begin
      if not R.Success then
         return R;
      end if;
      declare
         X : constant Real := Time / Tau;
         P : constant Real := -Exp_M1 (-X);
      begin
         if X < Half then
            declare
               Term : Real := X * X / Two;
               Q    : Real := Term;
            begin
               for K in 3 .. 41 loop
                  Term := -Term * X / Real (K);
                  Q := Q + Term;
                  exit when abs Term <= Epsilon * abs Q;
               end loop;
               return Value (Tau * (V0 * P + V_Terminal * Q));
            end;
         end if;
         return Value (Tau * V0 * P + V_Terminal * (Time - Tau * P));
      end;
   end Stokes_Transient_Distance;

   function Stokes_Relaxation_Time
     (Diameter, Rho_Particle, Mu : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Stokes_Relaxation_Time (X (1), X (2), X (3)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Diameter.Value, Rho_Particle.Value, Mu.Value],
           [Diameter.Std_Dev, Rho_Particle.Std_Dev, Mu.Std_Dev],
           "diameter,rho_particle,mu");
   end Stokes_Relaxation_Time;

   function Stokes_Transient_Velocity
     (Time, Tau, V0, V_Terminal : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Stokes_Transient_Velocity (X (1), X (2), X (3), X (4)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Time.Value, Tau.Value, V0.Value, V_Terminal.Value],
           [Time.Std_Dev, Tau.Std_Dev, V0.Std_Dev, V_Terminal.Std_Dev],
           "time,tau,v0,v_terminal");
   end Stokes_Transient_Velocity;

   function Stokes_Transient_Distance
     (Time, Tau, V0, V_Terminal : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Stokes_Transient_Distance (X (1), X (2), X (3), X (4)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Time.Value, Tau.Value, V0.Value, V_Terminal.Value],
           [Time.Std_Dev, Tau.Std_Dev, V0.Std_Dev, V_Terminal.Std_Dev],
           "time,tau,v0,v_terminal");
   end Stokes_Transient_Distance;

end Transient;
