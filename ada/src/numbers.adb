package body Numbers is
   use Ricemath_Fluid_Particles;
   Pass : constant Result := (True, 0, 0, Invalid_Input, 0.0);
   type Factors is array (Positive range <>) of Real;
   --  Check names and domains in argument order without allocating storage.
   function Checked
     (Names        : String;
      Inputs       : Factors;
      Signed_First : Boolean := False;
      Unit_Last    : Boolean := False) return Result;
   function Checked
     (Names        : String;
      Inputs       : Factors;
      Signed_First : Boolean := False;
      Unit_Last    : Boolean := False) return Result
   is
      Start : Positive := Names'First;
      Stop  : Natural;
   begin
      for I in Inputs'Range loop
         Stop := Start;
         while Stop <= Names'Last and then Names (Stop) /= ' ' loop
            Stop := Stop + 1;
         end loop;
         declare
            Name : constant String := Names (Start .. Stop - 1);
            V    : constant Real := Inputs (I);
         begin
            if not Is_Finite (V) then
               return Failure (Invalid_Input, Name, "must be finite");
            elsif I = Inputs'First and then Signed_First then
               null;
            elsif V < Zero then
               return Failure (Invalid_Input, Name, "must be at least 0");
            elsif V = Zero then
               return Failure (Invalid_Input, Name, "must be greater than 0");
            elsif I = Inputs'Last and then Unit_Last and then V >= One then
               return Failure (Invalid_Input, Name, "must be less than 1");
            end if;
         end;
         Start := Stop + 1;
      end loop;
      return Pass;
   end Checked;
   function Particle_Reynolds_Number
     (Velocity, Diameter, Rho_Fluid, Mu : Real) return Result
   is
      Check : constant Result :=
        Checked
          ("velocity diameter rho_fluid mu",
           [Velocity, Diameter, Rho_Fluid, Mu],
           Signed_First => True);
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
        Checked
          ("velocity diameter rho_fluid mu voidage",
           [Velocity, Diameter, Rho_Fluid, Mu, Voidage],
           Signed_First => True,
           Unit_Last    => True);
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
        Checked
          ("diameter rho_particle rho_fluid mu g",
           [Diameter, Rho_Particle, Rho_Fluid, Mu, G]);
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
