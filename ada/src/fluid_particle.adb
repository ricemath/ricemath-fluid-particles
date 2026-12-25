with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;
with X34_Checks;

package body Fluid_Particle is
   package C is new X34_Checks (Real, N);
   use C;

   function Densities (Rho_Particle, Rho_Fluid : Real) return Result
   is (Both
         (Positive_Value ("rho_particle", Rho_Particle),
          Positive_Value ("rho_fluid", Rho_Fluid)));

   function Eotvos_Number
     (Diameter, Rho_Particle, Rho_Fluid, Surface_Tension, G : Real)
      return Result
   is
      Done : constant Result :=
        Both
          (Positive_Value ("diameter", Diameter),
           Both
             (Densities (Rho_Particle, Rho_Fluid),
              Both
                (Positive_Value ("surface_tension", Surface_Tension),
                 Positive_Value ("g", G))));
   begin
      if not Done.Success then
         return Done;
      end if;
      return
        Value
          (G
           * abs (Rho_Particle - Rho_Fluid)
           * Diameter
           * (Diameter / Surface_Tension));
   end Eotvos_Number;

   function Morton_Number
     (Rho_Particle, Rho_Fluid, Mu, Surface_Tension, G : Real) return Result
   is
      Done : constant Result :=
        Both
          (Densities (Rho_Particle, Rho_Fluid),
           Both
             (Positive_Value ("mu", Mu),
              Both
                (Positive_Value ("surface_tension", Surface_Tension),
                 Positive_Value ("g", G))));
   begin
      if not Done.Success then
         return Done;
      end if;
      --  Grouped so that no intermediate power leaves the range of Float.
      declare
         A : constant Real := Mu / Surface_Tension;
         B : constant Real := Mu / Rho_Fluid;
      begin
         return
           Value
             (G
              * (abs (Rho_Particle - Rho_Fluid) / Surface_Tension)
              * (A * A)
              * (B * B));
      end;
   end Morton_Number;

   function Mendelson_Bubble_Velocity
     (Diameter, Rho_Fluid, Surface_Tension, G : Real) return Result
   is
      Done : constant Result :=
        Both
          (Positive_Value ("diameter", Diameter),
           Both
             (Positive_Value ("rho_fluid", Rho_Fluid),
              Both
                (Positive_Value ("surface_tension", Surface_Tension),
                 Positive_Value ("g", G))));
   begin
      if not Done.Success then
         return Done;
      end if;
      return
        Value
          (Sqrt
             (Two
              * Surface_Tension
              / Rho_Fluid
              / Diameter
              + G * Diameter * Half));
   end Mendelson_Bubble_Velocity;

   function Davies_Taylor_Bubble_Velocity
     (Curvature_Radius, G : Real) return Result
   is
      Done : constant Result :=
        Both
          (Positive_Value ("curvature_radius", Curvature_Radius),
           Positive_Value ("g", G));
   begin
      if not Done.Success then
         return Done;
      end if;
      return Value (Two * Sqrt (G * Curvature_Radius) / F64 (3.0));
   end Davies_Taylor_Bubble_Velocity;

   function Tomiyama_Inputs (Re, Eotvos : Real) return Result
   is (Both (Positive_Value ("re", Re), Non_Negative ("eotvos", Eotvos)));

   function Viscous (Re, Lead : Real) return Real
   is (Lead / Re * (One + F64 (0.15) * Powf (Re, F64 (0.687))));

   function With_Shape (Friction, Eotvos : Real) return Result
   is (Value
         (Maximum
            (Friction,
             F64 (8.0) / F64 (3.0) * (Eotvos / (Eotvos + F64 (4.0))))));

   function Bubble_Drag_Coefficient_Tomiyama_Clean
     (Re, Eotvos : Real) return Result
   is
      Done : constant Result := Tomiyama_Inputs (Re, Eotvos);
   begin
      if not Done.Success then
         return Done;
      end if;
      return
        With_Shape
          (Minimum (Viscous (Re, F64 (16.0)), F64 (48.0) / Re), Eotvos);
   end Bubble_Drag_Coefficient_Tomiyama_Clean;

   function Bubble_Drag_Coefficient_Tomiyama_Contaminated
     (Re, Eotvos : Real) return Result
   is
      Done : constant Result := Tomiyama_Inputs (Re, Eotvos);
   begin
      if not Done.Success then
         return Done;
      end if;
      return With_Shape (Viscous (Re, F64 (24.0)), Eotvos);
   end Bubble_Drag_Coefficient_Tomiyama_Contaminated;

   function Distorted_Drag_Coefficient_Ishii_Zuber
     (Eotvos : Real) return Result
   is
      Done : constant Result := Positive_Value ("eotvos", Eotvos);
   begin
      if not Done.Success then
         return Done;
      end if;
      return Value (Two * Sqrt (Eotvos) / F64 (3.0));
   end Distorted_Drag_Coefficient_Ishii_Zuber;

   function Grace_Outside return Result
   is (Failure
         (Out_Of_Range, "diameter", "needs Eo < 40, H > 2 and Re > 0.1"));

   function Grace_Speed (Eo, Mo, Diameter, Rho_Fluid, Mu : Real) return Result;
   function Grace_Speed (Eo, Mo, Diameter, Rho_Fluid, Mu : Real) return Result
   is
      Group : constant Real := Powf (Mo, F64 (-0.149));
      H     : constant Real :=
        F64 (4.0)
        / F64 (3.0)
        * Eo
        * Group
        * Powf (Mu / F64 (0.0009), F64 (-0.14));
   begin
      if Eo >= F64 (40.0) or else H <= Two then
         return Grace_Outside;
      end if;
      declare
         J  : constant Real :=
           (if H <= F64 (59.3)
            then F64 (0.94) * Powf (H, F64 (0.757))
            else F64 (3.42) * Powf (H, F64 (0.441)));
         Re : constant Real := Group * (J - F64 (0.857));
      begin
         if Re <= F64 (0.1) then
            return Grace_Outside;
         end if;
         return Value (Mu / Rho_Fluid / Diameter * Re);
      end;
   end Grace_Speed;

   function Grace_Terminal_Velocity
     (Diameter, Rho_Particle, Rho_Fluid, Mu, Surface_Tension, G : Real)
      return Result
   is
      Eo : constant Result :=
        Eotvos_Number (Diameter, Rho_Particle, Rho_Fluid, Surface_Tension, G);
   begin
      if not Eo.Success then
         return Eo;
      end if;
      declare
         Mo : constant Result :=
           Morton_Number (Rho_Particle, Rho_Fluid, Mu, Surface_Tension, G);
      begin
         if not Mo.Success then
            return Mo;
         elsif Mo.Value <= Zero then
            return
              Failure
                (Invalid_Input,
                 "rho_particle",
                 "the Morton number must be greater than 0");
         elsif Mo.Value >= F64 (1.0e-3) then
            return
              Failure
                (Out_Of_Range, "mu", "the Morton number must be below 1e-3");
         end if;
         return Grace_Speed (Eo.Value, Mo.Value, Diameter, Rho_Fluid, Mu);
      end;
   end Grace_Terminal_Velocity;

   function Eotvos_Number
     (Diameter, Rho_Particle, Rho_Fluid, Surface_Tension, G : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Eotvos_Number (X (1), X (2), X (3), X (4), X (5)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Diameter.Value,
            Rho_Particle.Value,
            Rho_Fluid.Value,
            Surface_Tension.Value,
            G.Value],
           [Diameter.Std_Dev,
            Rho_Particle.Std_Dev,
            Rho_Fluid.Std_Dev,
            Surface_Tension.Std_Dev,
            G.Std_Dev],
           "diameter,rho_particle,rho_fluid,surface_tension," & "g");
   end Eotvos_Number;

   function Morton_Number
     (Rho_Particle, Rho_Fluid, Mu, Surface_Tension, G : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Morton_Number (X (1), X (2), X (3), X (4), X (5)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Rho_Particle.Value,
            Rho_Fluid.Value,
            Mu.Value,
            Surface_Tension.Value,
            G.Value],
           [Rho_Particle.Std_Dev,
            Rho_Fluid.Std_Dev,
            Mu.Std_Dev,
            Surface_Tension.Std_Dev,
            G.Std_Dev],
           "rho_particle,rho_fluid,mu,surface_tension,g");
   end Morton_Number;

   function Mendelson_Bubble_Velocity
     (Diameter, Rho_Fluid, Surface_Tension, G : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Mendelson_Bubble_Velocity (X (1), X (2), X (3), X (4)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Diameter.Value, Rho_Fluid.Value, Surface_Tension.Value, G.Value],
           [Diameter.Std_Dev,
            Rho_Fluid.Std_Dev,
            Surface_Tension.Std_Dev,
            G.Std_Dev],
           "diameter,rho_fluid,surface_tension,g");
   end Mendelson_Bubble_Velocity;

   function Davies_Taylor_Bubble_Velocity
     (Curvature_Radius, G : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Davies_Taylor_Bubble_Velocity (X (1), X (2)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Curvature_Radius.Value, G.Value],
           [Curvature_Radius.Std_Dev, G.Std_Dev],
           "curvature_radius,g");
   end Davies_Taylor_Bubble_Velocity;

   function Bubble_Drag_Coefficient_Tomiyama_Clean
     (Re, Eotvos : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Bubble_Drag_Coefficient_Tomiyama_Clean (X (1), X (2)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Re.Value, Eotvos.Value],
           [Re.Std_Dev, Eotvos.Std_Dev],
           "re,eotvos");
   end Bubble_Drag_Coefficient_Tomiyama_Clean;

   function Bubble_Drag_Coefficient_Tomiyama_Contaminated
     (Re, Eotvos : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Bubble_Drag_Coefficient_Tomiyama_Contaminated (X (1), X (2)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Re.Value, Eotvos.Value],
           [Re.Std_Dev, Eotvos.Std_Dev],
           "re,eotvos");
   end Bubble_Drag_Coefficient_Tomiyama_Contaminated;

   function Distorted_Drag_Coefficient_Ishii_Zuber
     (Eotvos : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Distorted_Drag_Coefficient_Ishii_Zuber (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return Run ([Eotvos.Value], [Eotvos.Std_Dev], "eotvos");
   end Distorted_Drag_Coefficient_Ishii_Zuber;

   function Grace_Terminal_Velocity
     (Diameter, Rho_Particle, Rho_Fluid, Mu, Surface_Tension, G : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Grace_Terminal_Velocity (X (1), X (2), X (3), X (4), X (5), X (6)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Diameter.Value,
            Rho_Particle.Value,
            Rho_Fluid.Value,
            Mu.Value,
            Surface_Tension.Value,
            G.Value],
           [Diameter.Std_Dev,
            Rho_Particle.Std_Dev,
            Rho_Fluid.Std_Dev,
            Mu.Std_Dev,
            Surface_Tension.Std_Dev,
            G.Std_Dev],
           "diameter,rho_particle,rho_fluid,mu," & "surface_tension,g");
   end Grace_Terminal_Velocity;

end Fluid_Particle;
