package body Numbers is
   use Ricemath_Fluid_Particles;
   Pass : constant Result := (True, 0, 0, Invalid_Input, 0.0);
   function First (A, B : Result) return Result
   is (if A.Success then B else A);
   function Check_Finite (Name : String; V : Real) return Result
   is (if Is_Finite (V)
       then Pass
       else Failure (Invalid_Input, Name, "must be finite"));
   function Check_Positive (Name : String; V : Real) return Result
   is (if not Is_Finite (V)
       then Check_Finite (Name, V)
       elsif V < Zero
       then Failure (Invalid_Input, Name, "must be at least 0")
       elsif V = Zero
       then Failure (Invalid_Input, Name, "must be greater than 0")
       else Pass);
   function Check_Open_Unit (Name : String; V : Real) return Result
   is (if Is_Finite (V) and then V >= One
       then Failure (Invalid_Input, Name, "must be less than 1")
       else Check_Positive (Name, V));
   function Particle_Reynolds_Number
     (Velocity, Diameter, Rho_Fluid, Mu : Real) return Result
   is
      Check : constant Result :=
        First
          (Check_Finite ("velocity", Velocity),
           First
             (Check_Positive ("diameter", Diameter),
              First
                (Check_Positive ("rho_fluid", Rho_Fluid),
                 Check_Positive ("mu", Mu))));
   begin
      if not Check.Success then
         return Check;
      end if;
      return Value ((Rho_Fluid * abs Velocity) * (Diameter / Mu));
   end Particle_Reynolds_Number;
   function Packed_Bed_Reynolds_Number
     (Velocity, Diameter, Rho_Fluid, Mu, Voidage : Real) return Result
   is
      Check : constant Result :=
        First
          (Check_Finite ("velocity", Velocity),
           First
             (Check_Positive ("diameter", Diameter),
              First
                (Check_Positive ("rho_fluid", Rho_Fluid),
                 First
                   (Check_Positive ("mu", Mu),
                    Check_Open_Unit ("voidage", Voidage)))));
   begin
      if not Check.Success then
         return Check;
      end if;
      return
        Value ((Rho_Fluid * abs Velocity) * (Diameter / Mu) / (One - Voidage));
   end Packed_Bed_Reynolds_Number;
   function Archimedes_Number
     (Diameter, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result
   is
      Check : constant Result :=
        First
          (Check_Positive ("diameter", Diameter),
           First
             (Check_Positive ("rho_particle", Rho_Particle),
              First
                (Check_Positive ("rho_fluid", Rho_Fluid),
                 First (Check_Positive ("mu", Mu), Check_Positive ("g", G)))));
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         Drho : constant Real := abs (Rho_Particle - Rho_Fluid);
         Q    : constant Real := Diameter / Mu;
      begin
         return Value (G * Diameter * Rho_Fluid * Drho * Q * Q);
      end;
   end Archimedes_Number;
end Numbers;
