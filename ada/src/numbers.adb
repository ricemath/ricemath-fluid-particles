package body Numbers is
   use Ricemath_Fluid_Particles;
   Pass : constant Result := (True, 0, 0, Invalid_Input, 0.0);
   type Factors is array (Positive range <>) of Real;
   --  Check names and domains in argument order without allocating storage.
   function Checked
     (Names        : String;
      Inputs       : Factors;
      Signed_First : Boolean := False;
      Unit_Last    : Boolean := False;
      Zero_First   : Boolean := False) return Result;
   function Checked
     (Names        : String;
      Inputs       : Factors;
      Signed_First : Boolean := False;
      Unit_Last    : Boolean := False;
      Zero_First   : Boolean := False) return Result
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
            elsif V = Zero and then not (I = Inputs'First and Zero_First) then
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
   --  Binary scaling uses f64 before the final conversion, as in Rust.
   function Scaled (Top, Bottom : Factors; Degree : Positive) return Real;
   function Scaled (Top, Bottom : Factors; Degree : Positive) return Real is
      M : Long_Float := 1.0;
      E : Integer := 0;
      procedure Accumulate (Items : Factors; Sign : Integer);
      procedure Accumulate (Items : Factors; Sign : Integer) is
      begin
         for X of Items loop
            declare
               V : constant Long_Float := Long_Float (X);
               P : constant Integer := Long_Float'Exponent (V);
               F : constant Long_Float := Long_Float'Fraction (V);
            begin
               if Sign = 1 then
                  M := M * F;
               else
                  M := M / F;
               end if;
               E := E + Sign * P;
            end;
         end loop;
      end Accumulate;
   begin
      for X of Top loop
         if X = Zero then
            return Zero;
         end if;
      end loop;
      Accumulate (Top, 1);
      Accumulate (Bottom, -1);
      M := Long_Float'Scaling (M, E mod Degree);
      return
        Real
          (Long_Float'Scaling
             (Double.Powf (M, 1.0 / Long_Float (Degree)),
              (E - E mod Degree) / Degree));
   end Scaled;
   function Dimensionless_Diameter
     (Diameter, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result
   is
      Done : constant Result :=
        Checked
          ("diameter rho_particle rho_fluid mu g",
           [Diameter, Rho_Particle, Rho_Fluid, Mu, G]);
   begin
      if not Done.Success then
         return Done;
      end if;
      return
        Value
          (Scaled
             ([Diameter,
               Diameter,
               Diameter,
               G,
               Rho_Fluid,
               abs (Rho_Particle - Rho_Fluid)],
              [Mu, Mu],
              3));
   end Dimensionless_Diameter;
   function Dimensionless_Velocity
     (Velocity, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result
   is
      Done : constant Result :=
        Checked
          ("velocity rho_particle rho_fluid mu g",
           [Velocity, Rho_Particle, Rho_Fluid, Mu, G],
           Signed_First => True);
   begin
      if not Done.Success then
         return Done;
      end if;
      declare
         Drho : constant Real := abs (Rho_Particle - Rho_Fluid);
         V    : constant Real := abs Velocity;
      begin
         if Drho = Zero then
            return
              Failure
                (No_Value,
                 "",
                 "equal densities do not define dimensionless velocity");
         end if;
         return
           Value (Scaled ([V, V, V, Rho_Fluid, Rho_Fluid], [G, Mu, Drho], 3));
      end;
   end Dimensionless_Velocity;
   function Stokes_Number
     (Velocity, Diameter, Rho_Particle, Mu, Length : Real) return Result
   is
      Done : constant Result :=
        Checked
          ("velocity diameter rho_particle mu length",
           [Velocity, Diameter, Rho_Particle, Mu, Length],
           Signed_First => True);
   begin
      if not Done.Success then
         return Done;
      end if;
      return
        Value
          (Scaled
             ([Rho_Particle, Diameter, Diameter, abs Velocity],
              [F64 (18.0), Mu, Length],
              1));
   end Stokes_Number;
   function Ferguson_Church_Dimensionless_Velocity
     (D_Star, C1, C2 : Real) return Result
   is
      Done : constant Result :=
        Checked ("d_star c1 c2", [D_Star, C1, C2], Zero_First => True);
   begin
      if not Done.Success then
         return Done;
      elsif D_Star = Zero then
         return Value (Zero);
      end if;
      declare
         V     : constant Real := Scaled ([D_Star, D_Star], [C1], 1);
         I     : constant Real := Scaled ([D_Star], [F64 (0.75), C2], 2);
         Small : constant Real := Minimum (V, I);
      begin
         if not Is_Finite (V) or else not Is_Finite (I) then
            return
              Value
                (One
                 / (Scaled ([C1], [D_Star, D_Star], 1)
                    + Scaled ([F64 (0.75), C2], [D_Star], 2)));
         end if;
         return Value (Small / (One + Small / Maximum (V, I)));
      end;
   end Ferguson_Church_Dimensionless_Velocity;
end Numbers;
