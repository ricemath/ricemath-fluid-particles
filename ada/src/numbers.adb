package body Numbers is
   use Ricemath_Fluid_Particles;
   package Wide_Math renames Ricemath_Fluid_Particles.Double.Math;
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
   type Wide is array (Positive range <>) of Long_Float;
   --  Binary exponents keep products and roots representable (as in Rust).
   function Scaled (Num, Den : Wide; Degree : Positive) return Real;
   function Scaled (Num, Den : Wide; Degree : Positive) return Real is
      Mantissa : Long_Float := 1.0;
      Exponent : Integer := 0;
      Whole    : Integer;
   begin
      for F of Num loop
         if F = 0.0 then
            return Zero;
         end if;
         Mantissa := Mantissa * Long_Float'Fraction (F);
         Exponent := Exponent + Long_Float'Exponent (F);
      end loop;
      for F of Den loop
         if F = 0.0 then
            return Zero;
         end if;
         Mantissa := Mantissa / Long_Float'Fraction (F);
         Exponent := Exponent - Long_Float'Exponent (F);
      end loop;
      Mantissa := Long_Float'Scaling (Mantissa, Exponent mod Degree);
      Whole := (Exponent - Exponent mod Degree) / Degree;
      return
        F64
          (Long_Float'Scaling
             (Wide_Math."**" (Mantissa, 1.0 / Long_Float (Degree)), Whole));
   end Scaled;
   function Dimensionless_Diameter
     (Diameter, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result
   is
      Check : constant Result :=
        Checked
          ("diameter rho_particle rho_fluid mu g",
           [Diameter, Rho_Particle, Rho_Fluid, Mu, G]);
      D     : constant Long_Float := To_F64 (Diameter);
   begin
      if not Check.Success then
         return Check;
      end if;
      return
        Value
          (Scaled
             ([D,
               D,
               D,
               To_F64 (G),
               To_F64 (Rho_Fluid),
               To_F64 (abs (Rho_Particle - Rho_Fluid))],
              [To_F64 (Mu), To_F64 (Mu)],
              3));
   end Dimensionless_Diameter;
   function Dimensionless_Velocity
     (Velocity, Rho_Particle, Rho_Fluid, Mu, G : Real) return Result
   is
      Check : constant Result :=
        Checked
          ("velocity rho_particle rho_fluid mu g",
           [Velocity, Rho_Particle, Rho_Fluid, Mu, G],
           Signed_First => True);
      Drho  : constant Real := abs (Rho_Particle - Rho_Fluid);
      V     : constant Long_Float := abs To_F64 (Velocity);
      Rf    : constant Long_Float := To_F64 (Rho_Fluid);
   begin
      if not Check.Success then
         return Check;
      elsif Drho = Zero then
         return
           Failure
             (No_Value,
              "",
              "equal densities do not define dimensionless velocity");
      end if;
      return
        Value
          (Scaled
             ([V, V, V, Rf, Rf], [To_F64 (G), To_F64 (Mu), To_F64 (Drho)], 3));
   end Dimensionless_Velocity;
   function Ferguson_Church_Dimensionless_Velocity
     (D_Star, C1, C2 : Real) return Result
   is
      Check : constant Result := Checked ("c1 c2", [C1, C2]);
   begin
      if not Is_Finite (D_Star) then
         return Failure (Invalid_Input, "d_star", "must be finite");
      elsif D_Star < Zero then
         return Failure (Invalid_Input, "d_star", "must be at least 0");
      elsif not Check.Success then
         return Check;
      elsif D_Star = Zero then
         return Value (Zero);
      end if;
      declare
         D       : constant Long_Float := To_F64 (D_Star);
         A       : constant Long_Float := To_F64 (C1);
         Quarter : constant Long_Float := 0.75;
         Visc    : constant Real := Scaled ([D, D], [A], 1);
         Inert   : constant Real := Scaled ([D], [Quarter, To_F64 (C2)], 2);
      begin
         if not Is_Finite (Visc) or else not Is_Finite (Inert) then
            return
              Value
                (One
                 / (Scaled ([A], [D, D], 1)
                    + Scaled ([Quarter, To_F64 (C2)], [D], 2)));
         end if;
         declare
            Small : constant Real := (if Visc < Inert then Visc else Inert);
            Large : constant Real := (if Visc < Inert then Inert else Visc);
         begin
            return Value (Small / (One + Small / Large));
         end;
      end;
   end Ferguson_Church_Dimensionless_Velocity;
   function Stokes_Number
     (Velocity, Diameter, Rho_Particle, Mu, Length : Real) return Result
   is
      Check : constant Result :=
        Checked
          ("velocity diameter rho_particle mu length",
           [Velocity, Diameter, Rho_Particle, Mu, Length],
           Signed_First => True);
      D     : constant Long_Float := To_F64 (Diameter);
   begin
      if not Check.Success then
         return Check;
      end if;
      return
        Value
          (Scaled
             ([To_F64 (Rho_Particle), D, D, abs To_F64 (Velocity)],
              [18.0, To_F64 (Mu), To_F64 (Length)],
              1));
   end Stokes_Number;

   function Particle_Reynolds_Number
     (Velocity, Diameter, Rho_Fluid, Mu : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Particle_Reynolds_Number (X (1), X (2), X (3), X (4)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Velocity.Value, Diameter.Value, Rho_Fluid.Value, Mu.Value],
           [Velocity.Std_Dev, Diameter.Std_Dev, Rho_Fluid.Std_Dev, Mu.Std_Dev],
           "velocity,diameter,rho_fluid,mu");
   end Particle_Reynolds_Number;

   function Packed_Bed_Reynolds_Number
     (Velocity, Diameter, Rho_Fluid, Mu, Voidage : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Packed_Bed_Reynolds_Number (X (1), X (2), X (3), X (4), X (5)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Velocity.Value,
            Diameter.Value,
            Rho_Fluid.Value,
            Mu.Value,
            Voidage.Value],
           [Velocity.Std_Dev,
            Diameter.Std_Dev,
            Rho_Fluid.Std_Dev,
            Mu.Std_Dev,
            Voidage.Std_Dev],
           "velocity,diameter,rho_fluid,mu,voidage");
   end Packed_Bed_Reynolds_Number;

   function Archimedes_Number
     (Diameter, Rho_Particle, Rho_Fluid, Mu, G : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Archimedes_Number (X (1), X (2), X (3), X (4), X (5)));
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
   end Archimedes_Number;

   function Dimensionless_Diameter
     (Diameter, Rho_Particle, Rho_Fluid, Mu, G : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Dimensionless_Diameter (X (1), X (2), X (3), X (4), X (5)));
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
   end Dimensionless_Diameter;

   function Dimensionless_Velocity
     (Velocity, Rho_Particle, Rho_Fluid, Mu, G : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Dimensionless_Velocity (X (1), X (2), X (3), X (4), X (5)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Velocity.Value,
            Rho_Particle.Value,
            Rho_Fluid.Value,
            Mu.Value,
            G.Value],
           [Velocity.Std_Dev,
            Rho_Particle.Std_Dev,
            Rho_Fluid.Std_Dev,
            Mu.Std_Dev,
            G.Std_Dev],
           "velocity,rho_particle,rho_fluid,mu,g");
   end Dimensionless_Velocity;

   function Ferguson_Church_Dimensionless_Velocity
     (D_Star, C1, C2 : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Ferguson_Church_Dimensionless_Velocity (X (1), X (2), X (3)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([D_Star.Value, C1.Value, C2.Value],
           [D_Star.Std_Dev, C1.Std_Dev, C2.Std_Dev],
           "d_star,c1,c2");
   end Ferguson_Church_Dimensionless_Velocity;

   function Stokes_Number
     (Velocity, Diameter, Rho_Particle, Mu, Length : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Stokes_Number (X (1), X (2), X (3), X (4), X (5)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Velocity.Value,
            Diameter.Value,
            Rho_Particle.Value,
            Mu.Value,
            Length.Value],
           [Velocity.Std_Dev,
            Diameter.Std_Dev,
            Rho_Particle.Std_Dev,
            Mu.Std_Dev,
            Length.Std_Dev],
           "velocity,diameter,rho_particle,mu,length");
   end Stokes_Number;

end Numbers;
