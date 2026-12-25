package body Fluidization is
   use Ricemath_Fluid_Particles;
   package Wide_Math renames Ricemath_Fluid_Particles.Double.Math;
   Pass : constant Result := (True, 0, 0, Invalid_Input, 0.0);
   --  Run-time f64 operations keep the Rust rounding of folded constants.
   function Mul (A, B : Long_Float) return Long_Float
   is (A * B);
   function Div (A, B : Long_Float) return Long_Float
   is (A / B);
   function First (A, B : Result) return Result
   is (if A.Success then B else A);
   function Check_Non_Negative (Name : String; V : Real) return Result
   is (if not Is_Finite (V)
       then Failure (Invalid_Input, Name, "must be finite")
       elsif V < Zero
       then Failure (Invalid_Input, Name, "must be at least 0")
       else Pass);
   function Check_Positive (Name : String; V : Real) return Result;
   function Check_Open_Unit (Name : String; V : Real) return Result;
   function Check_Sphericity (V : Real) return Result;
   function Fit (Ar : Real; C1, C2 : Long_Float) return Result;
   function Check_Positive (Name : String; V : Real) return Result is
      Base : constant Result := Check_Non_Negative (Name, V);
   begin
      if not Base.Success then
         return Base;
      elsif V > Zero then
         return Pass;
      end if;
      return Failure (Invalid_Input, Name, "must be greater than 0");
   end Check_Positive;
   function Check_Open_Unit (Name : String; V : Real) return Result is
      Base : constant Result := Check_Positive (Name, V);
   begin
      if not Base.Success then
         return Base;
      elsif V < One then
         return Pass;
      end if;
      return Failure (Invalid_Input, Name, "must be less than 1");
   end Check_Open_Unit;
   function Check_Sphericity (V : Real) return Result is
      Base : constant Result := Check_Positive ("sphericity", V);
   begin
      if Base.Success and then V > One then
         return Failure (Invalid_Input, "sphericity", "must be at most 1");
      end if;
      return Base;
   end Check_Sphericity;
   function Wen_Yu_Voidage_Inertial (Sphericity : Real) return Result is
      Check : constant Result := Check_Sphericity (Sphericity);
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         E : constant Real :=
           F64
             (Wide_Math."**"
                (Div (Mul (1.75, 0.0408), To_F64 (Sphericity)),
                 Div (1.0, 3.0)));
      begin
         if E >= One then
            return
              Failure
                (Out_Of_Range,
                 "sphericity",
                 "the inertial fit gives a voidage of 1 or more below a "
                 & "sphericity of about 0.0714");
         end if;
         return Value (E);
      end;
   end Wen_Yu_Voidage_Inertial;
   function Wen_Yu_Voidage_Viscous (Sphericity : Real) return Result is
      Check : constant Result := Check_Sphericity (Sphericity);
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         P2  : constant Real := Sphericity * Sphericity;
         Rhs : constant Real := F64 (Div (Mul (2.0, 33.7), 0.0408)) * P2;
         Lo  : Real := Zero;
         Hi  : Real := One;
         Mid : Real;
      begin
         for Step in 1 .. 128 loop
            Mid := (Lo + Hi) * Half;
            if F64 (150.0) * (One - Mid) < Rhs * Mid * Mid * Mid then
               Hi := Mid;
            else
               Lo := Mid;
            end if;
         end loop;
         return Value ((Lo + Hi) * Half);
      end;
   end Wen_Yu_Voidage_Viscous;
   function Fluidized_Bed_Pressure_Drop
     (Height, Voidage, Rho_Particle, Rho_Fluid, G : Real) return Result
   is
      Check : constant Result :=
        First
          (Check_Positive ("height", Height),
           First
             (Check_Open_Unit ("voidage", Voidage),
              First
                (Check_Positive ("rho_particle", Rho_Particle),
                 First
                   (Check_Positive ("rho_fluid", Rho_Fluid),
                    Check_Positive ("g", G)))));
   begin
      if not Check.Success then
         return Check;
      end if;
      if Rho_Particle <= Rho_Fluid then
         return
           Failure (Invalid_Input, "rho_particle", "must exceed rho_fluid");
      end if;
      return Value (Height * (One - Voidage) * (Rho_Particle - Rho_Fluid) * G);
   end Fluidized_Bed_Pressure_Drop;
   function Bed_Height_At_Voidage
     (Height0, Voidage0, Voidage : Real) return Result
   is
      Check : constant Result :=
        First
          (Check_Positive ("height0", Height0),
           First
             (Check_Open_Unit ("voidage0", Voidage0),
              Check_Open_Unit ("voidage", Voidage)));
   begin
      if not Check.Success then
         return Check;
      end if;
      return Value (Height0 * (One - Voidage0) / (One - Voidage));
   end Bed_Height_At_Voidage;
   function Ergun_Minimum_Fluidization_Reynolds
     (Ar, Voidage, Sphericity : Real) return Result
   is
      Check : constant Result :=
        First
          (Check_Non_Negative ("ar", Ar),
           First
             (Check_Open_Unit ("voidage", Voidage),
              Check_Sphericity (Sphericity)));
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         M : constant Real := One - Voidage;
         B : constant Real :=
           F64 (150.0)
           * M
           / (Sphericity * Sphericity * Voidage * Voidage * Voidage);
         Q : constant Real :=
           (F64 (7.0) * Sphericity / (F64 (150.0) * M)) * (Ar / B);
      begin
         return Value (Two * (Ar / B) / (One + Sqrt (One + Q)));
      end;
   end Ergun_Minimum_Fluidization_Reynolds;
   function Fit (Ar : Real; C1, C2 : Long_Float) return Result is
      Check : constant Result := Check_Non_Negative ("ar", Ar);
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         A : constant Long_Float := To_F64 (Ar);
      begin
         return
           Value
             (F64
                (Mul (C2, A)
                 / (Wide_Math.Sqrt (Mul (C1, C1) + Mul (C2, A)) + C1)));
      end;
   end Fit;
   function Wen_Yu_Minimum_Fluidization_Reynolds (Ar : Real) return Result
   is (Fit (Ar, 33.7, 0.0408));
   function Chitester_Minimum_Fluidization_Reynolds (Ar : Real) return Result
   is (Fit (Ar, 28.7, 0.0494));
   function Grace_Minimum_Fluidization_Reynolds (Ar : Real) return Result
   is (Fit (Ar, 27.2, 0.0408));
   function Richardson_Minimum_Fluidization_Reynolds (Ar : Real) return Result
   is (Fit (Ar, 25.7, 0.0365));
   function Saxena_Vogel_Minimum_Fluidization_Reynolds
     (Ar : Real) return Result
   is (Fit (Ar, 25.28, 0.0571));
   function Babu_Minimum_Fluidization_Reynolds (Ar : Real) return Result
   is (Fit (Ar, 25.25, 0.0651));
   function Thonglimp_Minimum_Fluidization_Reynolds (Ar : Real) return Result
   is (Fit (Ar, 31.6, 0.0425));
   function Ergun_Superficial_Velocity
     (Diameter, Voidage, Gradient, Rho_Fluid, Mu : Real) return Result
   is
      Check : constant Result :=
        First
          (Check_Positive ("diameter", Diameter),
           First
             (Check_Open_Unit ("voidage", Voidage),
              First
                (Check_Non_Negative ("gradient", Gradient),
                 First
                   (Check_Positive ("rho_fluid", Rho_Fluid),
                    Check_Positive ("mu", Mu)))));
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         M  : constant Real := One - Voidage;
         E3 : constant Real := Voidage * Voidage * Voidage;
         B  : constant Real :=
           F64 (150.0) * Mu * M * M / (E3 * Diameter * Diameter);
         Q  : constant Real :=
           (F64 (7.0) * Rho_Fluid * Diameter / (F64 (150.0) * Mu * M))
           * (Gradient / B);
      begin
         return Value (Two * (Gradient / B) / (One + Sqrt (One + Q)));
      end;
   end Ergun_Superficial_Velocity;
   function Check_Bed
     (Diameter, Voidage, Velocity, Rho_Fluid, Mu : Real) return Result
   is (First
         (Check_Positive ("diameter", Diameter),
          First
            (Check_Open_Unit ("voidage", Voidage),
             First
               (Check_Non_Negative ("velocity", Velocity),
                First
                  (Check_Positive ("rho_fluid", Rho_Fluid),
                   Check_Positive ("mu", Mu))))));
   function Bed_Reynolds
     (Diameter, Voidage, Velocity, Rho_Fluid, Mu : Real) return Real
   is ((Rho_Fluid * abs Velocity) * (Diameter / Mu) / (One - Voidage));
   function Ergun_Pressure_Gradient
     (Diameter, Voidage, Velocity, Rho_Fluid, Mu : Real) return Result
   is
      Check : constant Result :=
        Check_Bed (Diameter, Voidage, Velocity, Rho_Fluid, Mu);
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         M       : constant Real := One - Voidage;
         E3      : constant Real := Voidage * Voidage * Voidage;
         Viscous : constant Real := F64 (150.0) * Mu * M / Diameter;
         Inert   : constant Real := F64 (1.75) * Rho_Fluid * Velocity;
      begin
         return Value ((M / E3) * (Velocity / Diameter) * (Viscous + Inert));
      end;
   end Ergun_Pressure_Gradient;
   function Kta_Pressure_Gradient
     (Diameter, Voidage, Velocity, Rho_Fluid, Mu : Real) return Result
   is
      Check : constant Result :=
        Check_Bed (Diameter, Voidage, Velocity, Rho_Fluid, Mu);
   begin
      if not Check.Success then
         return Check;
      elsif Voidage < F64 (0.36) or else Voidage > F64 (0.42) then
         return
           Failure
             (Out_Of_Range,
              "voidage",
              "outside the stated range of the KTA correlation");
      end if;
      declare
         Re  : constant Real :=
           Bed_Reynolds (Diameter, Voidage, Velocity, Rho_Fluid, Mu);
         M   : constant Real := One - Voidage;
         E3  : constant Real := Voidage * Voidage * Voidage;
         Psi : Real;
      begin
         if not Is_Finite (Re) then
            return Failure (No_Value, "", "the result is not finite");
         elsif Re < F64 (1.0) or else Re > F64 (1.0e5) then
            return
              Failure
                (Out_Of_Range,
                 "velocity",
                 "the packed-bed Reynolds number is outside the stated "
                 & "range of the KTA correlation");
         end if;
         Psi := F64 (160.0) / Re + F64 (3.0) * Powf (Re, F64 (-0.1));
         return
           Value
             (Psi * (M / E3) * (Rho_Fluid * Velocity) * (Velocity / Diameter));
      end;
   end Kta_Pressure_Gradient;
   function Kozeny_Carman_Pressure_Gradient
     (Diameter, Voidage, Velocity, Rho_Fluid, Mu : Real) return Result
   is
      Check : constant Result :=
        Check_Bed (Diameter, Voidage, Velocity, Rho_Fluid, Mu);
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         Re : constant Real :=
           Bed_Reynolds (Diameter, Voidage, Velocity, Rho_Fluid, Mu);
         M  : constant Real := One - Voidage;
         E3 : constant Real := Voidage * Voidage * Voidage;
      begin
         if not Is_Finite (Re) then
            return Failure (No_Value, "", "the result is not finite");
         elsif Re > F64 (10.0) then
            return
              Failure
                (Out_Of_Range,
                 "velocity",
                 "the packed-bed Reynolds number is above the stated "
                 & "range of the Kozeny-Carman correlation");
         end if;
         return
           Value
             ((M / E3)
              * (Velocity / Diameter)
              * (F64 (180.0) * Mu * M / Diameter));
      end;
   end Kozeny_Carman_Pressure_Gradient;

   function Wen_Yu_Voidage_Inertial
     (Sphericity : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Wen_Yu_Voidage_Inertial (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Sphericity.Value], [Sphericity.Std_Dev], "sphericity");
   end Wen_Yu_Voidage_Inertial;

   function Wen_Yu_Voidage_Viscous
     (Sphericity : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Wen_Yu_Voidage_Viscous (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Sphericity.Value], [Sphericity.Std_Dev], "sphericity");
   end Wen_Yu_Voidage_Viscous;

   function Fluidized_Bed_Pressure_Drop
     (Height, Voidage, Rho_Particle, Rho_Fluid, G : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Fluidized_Bed_Pressure_Drop (X (1), X (2), X (3), X (4), X (5)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Height.Value,
            Voidage.Value,
            Rho_Particle.Value,
            Rho_Fluid.Value,
            G.Value],
           [Height.Std_Dev,
            Voidage.Std_Dev,
            Rho_Particle.Std_Dev,
            Rho_Fluid.Std_Dev,
            G.Std_Dev],
           "height,voidage,rho_particle,rho_fluid,g");
   end Fluidized_Bed_Pressure_Drop;

   function Bed_Height_At_Voidage
     (Height0, Voidage0, Voidage : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Bed_Height_At_Voidage (X (1), X (2), X (3)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Height0.Value, Voidage0.Value, Voidage.Value],
           [Height0.Std_Dev, Voidage0.Std_Dev, Voidage.Std_Dev],
           "height0,voidage0,voidage");
   end Bed_Height_At_Voidage;

   function Ergun_Minimum_Fluidization_Reynolds
     (Ar, Voidage, Sphericity : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Ergun_Minimum_Fluidization_Reynolds (X (1), X (2), X (3)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Ar.Value, Voidage.Value, Sphericity.Value],
           [Ar.Std_Dev, Voidage.Std_Dev, Sphericity.Std_Dev],
           "ar,voidage,sphericity");
   end Ergun_Minimum_Fluidization_Reynolds;

   function Wen_Yu_Minimum_Fluidization_Reynolds
     (Ar : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Wen_Yu_Minimum_Fluidization_Reynolds (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Ar.Value], [Ar.Std_Dev], "ar");
   end Wen_Yu_Minimum_Fluidization_Reynolds;

   function Chitester_Minimum_Fluidization_Reynolds
     (Ar : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Chitester_Minimum_Fluidization_Reynolds (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Ar.Value], [Ar.Std_Dev], "ar");
   end Chitester_Minimum_Fluidization_Reynolds;

   function Grace_Minimum_Fluidization_Reynolds
     (Ar : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Grace_Minimum_Fluidization_Reynolds (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Ar.Value], [Ar.Std_Dev], "ar");
   end Grace_Minimum_Fluidization_Reynolds;

   function Richardson_Minimum_Fluidization_Reynolds
     (Ar : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Richardson_Minimum_Fluidization_Reynolds (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Ar.Value], [Ar.Std_Dev], "ar");
   end Richardson_Minimum_Fluidization_Reynolds;

   function Saxena_Vogel_Minimum_Fluidization_Reynolds
     (Ar : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Saxena_Vogel_Minimum_Fluidization_Reynolds (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Ar.Value], [Ar.Std_Dev], "ar");
   end Saxena_Vogel_Minimum_Fluidization_Reynolds;

   function Babu_Minimum_Fluidization_Reynolds
     (Ar : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Babu_Minimum_Fluidization_Reynolds (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Ar.Value], [Ar.Std_Dev], "ar");
   end Babu_Minimum_Fluidization_Reynolds;

   function Thonglimp_Minimum_Fluidization_Reynolds
     (Ar : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Thonglimp_Minimum_Fluidization_Reynolds (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Ar.Value], [Ar.Std_Dev], "ar");
   end Thonglimp_Minimum_Fluidization_Reynolds;

   function Ergun_Superficial_Velocity
     (Diameter, Voidage, Gradient, Rho_Fluid, Mu : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Ergun_Superficial_Velocity (X (1), X (2), X (3), X (4), X (5)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Diameter.Value,
            Voidage.Value,
            Gradient.Value,
            Rho_Fluid.Value,
            Mu.Value],
           [Diameter.Std_Dev,
            Voidage.Std_Dev,
            Gradient.Std_Dev,
            Rho_Fluid.Std_Dev,
            Mu.Std_Dev],
           "diameter,voidage,gradient,rho_fluid,mu");
   end Ergun_Superficial_Velocity;

   function Ergun_Pressure_Gradient
     (Diameter, Voidage, Velocity, Rho_Fluid, Mu : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Ergun_Pressure_Gradient (X (1), X (2), X (3), X (4), X (5)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Diameter.Value,
            Voidage.Value,
            Velocity.Value,
            Rho_Fluid.Value,
            Mu.Value],
           [Diameter.Std_Dev,
            Voidage.Std_Dev,
            Velocity.Std_Dev,
            Rho_Fluid.Std_Dev,
            Mu.Std_Dev],
           "diameter,voidage,velocity,rho_fluid,mu");
   end Ergun_Pressure_Gradient;

   function Kta_Pressure_Gradient
     (Diameter, Voidage, Velocity, Rho_Fluid, Mu : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Kta_Pressure_Gradient (X (1), X (2), X (3), X (4), X (5)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Diameter.Value,
            Voidage.Value,
            Velocity.Value,
            Rho_Fluid.Value,
            Mu.Value],
           [Diameter.Std_Dev,
            Voidage.Std_Dev,
            Velocity.Std_Dev,
            Rho_Fluid.Std_Dev,
            Mu.Std_Dev],
           "diameter,voidage,velocity,rho_fluid,mu");
   end Kta_Pressure_Gradient;

   function Kozeny_Carman_Pressure_Gradient
     (Diameter, Voidage, Velocity, Rho_Fluid, Mu : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Kozeny_Carman_Pressure_Gradient (X (1), X (2), X (3), X (4), X (5)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Diameter.Value,
            Voidage.Value,
            Velocity.Value,
            Rho_Fluid.Value,
            Mu.Value],
           [Diameter.Std_Dev,
            Voidage.Std_Dev,
            Velocity.Std_Dev,
            Rho_Fluid.Std_Dev,
            Mu.Std_Dev],
           "diameter,voidage,velocity,rho_fluid,mu");
   end Kozeny_Carman_Pressure_Gradient;

end Fluidization;
