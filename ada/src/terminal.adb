with Numbers;

package body Terminal is
   use Ricemath_Fluid_Particles;
   package Num is new Numbers (Real, N);
   function Checked
     (Name : String; X : Real; Positive : Boolean := True) return Result
   is (if not Is_Finite (X)
       then Failure (Invalid_Input, Name, "must be finite")
       elsif X < Zero
       then Failure (Invalid_Input, Name, "must be at least 0")
       elsif Positive and then X = Zero
       then Failure (Invalid_Input, Name, "must be greater than 0")
       else Value (Zero));
   generic
      with function Drag (Re : Real) return Result;
      Re_Max : Real;
   package Solver is
      function Run (Ar : Real) return Result;
   end Solver;
   package body Solver is
      function H (Re : Real) return Result;
      function H (Re : Real) return Result is
         Cd : constant Result := Drag (Re);
      begin
         if not Cd.Success then
            return Cd;
         end if;
         return (True, 0, 0, Invalid_Input, Cd.Value * Re * Re);
      end H;
      function Bisect (Lower, Upper, Target : Real) return Result;
      function Bisect (Lower, Upper, Target : Real) return Result is
         Lo : Real := Lower;
         Hi : Real := Upper;
      begin
         for I in 1 .. 200 loop
            declare
               Mid : constant Real := Lo + (Hi - Lo) / Two;
            begin
               exit when Mid <= Lo or else Mid >= Hi;
               declare
                  At_Mid : constant Result := H (Mid);
               begin
                  if not At_Mid.Success then
                     return At_Mid;
                  elsif At_Mid.Value < Target then
                     Lo := Mid;
                  else
                     Hi := Mid;
                  end if;
               end;
            end;
         end loop;
         declare
            At_Lo : constant Result := H (Lo);
         begin
            if not At_Lo.Success then
               return At_Lo;
            end if;
            declare
               At_Hi : constant Result := H (Hi);
            begin
               if not At_Hi.Success then
                  return At_Hi;
               end if;
               return
                 Value
                   (if abs (At_Lo.Value - Target) < abs (At_Hi.Value - Target)
                    then Lo
                    else Hi);
            end;
         end;
      end Bisect;
      Underflow : constant String :=
        "the lower end of the bracket underflowed to 0";
      Missing   : constant String :=
        "the lower end of the bracket was not found";
      function Bracket (T : Real) return Result;
      function Bracket (T : Real) return Result is
         Hi           : Real := Minimum (T / F64 (24.0), Re_Max);
         Lo           : Real;
         Range_Reason : constant String :=
           "the terminal Reynolds number is above the range of the drag law";
      begin
         for I in 1 .. 2 loop
            declare
               R : constant Result := H (Hi);
            begin
               if not R.Success then
                  return R;
               end if;
               exit when not (R.Value < T);
               if I = 2 then
                  return Failure (Out_Of_Range, "ar", Range_Reason);
               end if;
               Hi := Re_Max;
            end;
         end loop;
         Lo := Hi / Two;
         for I in 0 .. 2200 loop
            if Lo <= Zero then
               return Failure (No_Value, "", Underflow);
            elsif I = 2200 then
               return Failure (No_Value, "", Missing);
            end if;
            declare
               R : constant Result := H (Lo);
            begin
               if not R.Success then
                  return R;
               end if;
               exit when not (R.Value >= T);
            end;
            Hi := Lo;
            Lo := Lo / Two;
         end loop;
         return Bisect (Lo, Hi, T);
      end Bracket;
      function Run (Ar : Real) return Result is
         C1 : constant Result := Checked ("ar", Ar, False);
      begin
         if not C1.Success then
            return C1;
         end if;
         declare
            C2 : constant Result := Checked ("re_max", Re_Max);
         begin
            if not C2.Success then
               return C2;
            elsif Ar <= Zero then
               return Value (Zero);
            end if;
         end;
         declare
            Target : constant Result := Value ((Ar * F64 (4.0)) / F64 (3.0));
         begin
            return (if Target.Success then Bracket (Target.Value) else Target);
         end;
      end Run;
   end Solver;
   function Terminal_Reynolds_Number
     (Ar, Re_Max : Real;
      Drag       : not null access function (Re : Real) return Result)
      return Result
   is
      package Root is new Solver (Drag.all, Re_Max);
   begin
      return Root.Run (Ar);
   end Terminal_Reynolds_Number;
   function Terminal_Velocity
     (Diameter, Rho_Particle, Rho_Fluid, Mu, G, Re_Max : Real;
      Drag                                             :
        not null access function (Re : Real) return Result) return Result
   is
      Ar : constant Result :=
        Num.Archimedes_Number (Diameter, Rho_Particle, Rho_Fluid, Mu, G);
   begin
      if not Ar.Success then
         return Ar;
      end if;
      declare
         Re : constant Result :=
           Terminal_Reynolds_Number (Ar.Value, Re_Max, Drag);
      begin
         if not Re.Success then
            return Re;
         end if;
         return Value ((Re.Value / Diameter) * (Mu / Rho_Fluid));
      end;
   end Terminal_Velocity;
   function Stokes_Terminal_Velocity
     (Diameter, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result
   is
      Range_Reason : constant String :=
        "the particle Reynolds number is above the range of Stokes' law";
      type Input is (D, Rp, Rf, Viscosity, Gravity);
      Inputs       : constant array (Input) of Real :=
        [Diameter, Rho_Particle, Rho_Fluid, Mu, G];
      function Name (I : Input) return String
      is (case I is
            when D         => "diameter",
            when Rp        => "rho_particle",
            when Rf        => "rho_fluid",
            when Viscosity => "mu",
            when Gravity   => "g");
   begin
      for I in Input loop
         declare
            C : constant Result := Checked (Name (I), Inputs (I));
         begin
            if not C.Success then
               return C;
            end if;
         end;
      end loop;
      declare
         V  : constant Real :=
           G
           * Diameter
           * (Diameter / Mu)
           * abs (Rho_Particle - Rho_Fluid)
           / F64 (18.0);
         Re : constant Real := Rho_Fluid * V * Diameter / Mu;
      begin
         if Re > Stokes_Re_Max then
            return Failure (Out_Of_Range, "diameter", Range_Reason);
         end if;
         return Value (V);
      end;
   end Stokes_Terminal_Velocity;

   function Stokes_Terminal_Velocity
     (Diameter, Rho_Particle, Rho_Fluid, Mu, G : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Stokes_Terminal_Velocity (X (1), X (2), X (3), X (4), X (5)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Diameter.Value,
            Rho_Particle.Value,
            Rho_Fluid.Value,
            Mu.Value,
            G.Value],
           [Diameter.Std_Dev,
            Rho_Particle.Std_Dev,
            Rho_Fluid.Std_Dev,
            Mu.Std_Dev,
            G.Std_Dev],
           "diameter,rho_particle,rho_fluid,mu,g");
   end Stokes_Terminal_Velocity;

end Terminal;
