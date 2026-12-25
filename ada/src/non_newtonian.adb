with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;
with X34_Checks;

package body Non_Newtonian is
   package C is new X34_Checks (Real, N);
   use C;
   type Factor is (Amu, Kmy);

   function Flow_Index_Check (Index : Real) return Result
   is (if not Positive_Value ("flow_index", Index).Success
       then Positive_Value ("flow_index", Index)
       elsif Index < F64 (0.1) or else Index > One
       then Failure (Out_Of_Range, "flow_index", "must be from 0.1 to 1")
       else Pass);

   function Correction (Index : Real; Method : Factor) return Real;
   function Correction (Index : Real; Method : Factor) return Real is
      Power : constant Real := Powf (F64 (3.0), F64 (1.5) * (Index - One));
      Tail  : constant Real := (Index + Two) * (Two * Index + One);
      Top   : constant Real :=
        (((F64 (33.0) * Index - F64 (63.0)) * Index - F64 (11.0))
         * Index
         + F64 (97.0))
        * Index
        + F64 (16.0);
   begin
      case Method is
         when Amu =>
            return Power * Top / (F64 (4.0) * Index * (Index + One) * Tail);

         when Kmy =>
            return
              Power
              * ((F64 (29.0) - F64 (22.0) * Index) * Index + Two)
              / (Index * Tail);
      end case;
   end Correction;

   function Drag (Re, Index : Real; Method : Factor) return Result;
   function Drag (Re, Index : Real; Method : Factor) return Result is
      Done : constant Result :=
        Both (Check_Reynolds (Re, One), Flow_Index_Check (Index));
   begin
      if not Done.Success then
         return Done;
      end if;
      return Value (F64 (24.0) * Correction (Index, Method) / Re);
   end Drag;

   function Terminal_Speed
     (Diameter, Rho_Particle, Rho_Fluid, Consistency, Index, G : Real;
      Method                                                   : Factor)
      return Result;
   function Terminal_Speed
     (Diameter, Rho_Particle, Rho_Fluid, Consistency, Index, G : Real;
      Method                                                   : Factor)
      return Result
   is
      Done : constant Result :=
        Both
          (Positive_Value ("diameter", Diameter),
           Both
             (Positive_Value ("rho_particle", Rho_Particle),
              Both
                (Positive_Value ("rho_fluid", Rho_Fluid),
                 Both
                   (Positive_Value ("consistency", Consistency),
                    Both
                      (Flow_Index_Check (Index), Positive_Value ("g", G))))));
   begin
      if not Done.Success then
         return Done;
      elsif Rho_Particle < Rho_Fluid then
         return
           Failure
             (Invalid_Input,
              "rho_particle",
              "must be at least the fluid density");
      end if;
      declare
         Base  : constant Real :=
           G
           * (Rho_Particle - Rho_Fluid)
           / Consistency
           * Powf (Diameter, Index + One)
           / (F64 (18.0) * Correction (Index, Method));
         Speed : constant Result := Value (Powf (Base, One / Index));
      begin
         if not Speed.Success then
            return Speed;
         elsif Rho_Fluid
           * Powf (Speed.Value, Two - Index)
           * Powf (Diameter, Index)
           / Consistency
           > One
         then
            return
              Failure
                (Out_Of_Range,
                 "diameter",
                 "the Reynolds number is above 1 (not creeping flow)");
         end if;
         return Speed;
      end;
   end Terminal_Speed;

   function Power_Law_Particle_Reynolds_Number
     (Velocity, Diameter, Rho_Fluid, Consistency, Flow_Index : Real)
      return Result
   is
      Done : constant Result :=
        Both
          (Non_Negative ("velocity", abs Velocity),
           Both
             (Positive_Value ("diameter", Diameter),
              Both
                (Positive_Value ("rho_fluid", Rho_Fluid),
                 Both
                   (Positive_Value ("consistency", Consistency),
                    Positive_Value ("flow_index", Flow_Index)))));
   begin
      if not Done.Success then
         return Done;
      end if;
      return
        Value
          (Rho_Fluid
           / Consistency
           * Powf (abs Velocity, Two - Flow_Index)
           * Powf (Diameter, Flow_Index));
   end Power_Law_Particle_Reynolds_Number;

   function Power_Law_Drag_Coefficient_Amu
     (Re, Flow_Index : Real) return Result
   is (Drag (Re, Flow_Index, Amu));

   function Power_Law_Drag_Coefficient_Kmy
     (Re, Flow_Index : Real) return Result
   is (Drag (Re, Flow_Index, Kmy));

   function Power_Law_Terminal_Velocity_Amu
     (Diameter, Rho_Particle, Rho_Fluid, Consistency, Flow_Index, G : Real)
      return Result
   is (Terminal_Speed
         (Diameter, Rho_Particle, Rho_Fluid, Consistency, Flow_Index, G, Amu));

   function Power_Law_Terminal_Velocity_Kmy
     (Diameter, Rho_Particle, Rho_Fluid, Consistency, Flow_Index, G : Real)
      return Result
   is (Terminal_Speed
         (Diameter, Rho_Particle, Rho_Fluid, Consistency, Flow_Index, G, Kmy));

   function Gravity_Yield_Number
     (Yield_Stress, Diameter, Rho_Particle, Rho_Fluid, G : Real) return Result
   is
      Done : constant Result :=
        Both
          (Non_Negative ("yield_stress", Yield_Stress),
           Both
             (Positive_Value ("diameter", Diameter),
              Both
                (Positive_Value ("rho_particle", Rho_Particle),
                 Both
                   (Positive_Value ("rho_fluid", Rho_Fluid),
                    Positive_Value ("g", G)))));
   begin
      if not Done.Success then
         return Done;
      elsif abs (Rho_Particle - Rho_Fluid) <= Zero then
         return
           Failure
             (Invalid_Input,
              "rho_particle",
              "must differ from the fluid density");
      end if;
      return
        Value (Yield_Stress / (G * Diameter * abs (Rho_Particle - Rho_Fluid)));
   end Gravity_Yield_Number;

   function Power_Law_Particle_Reynolds_Number
     (Velocity, Diameter, Rho_Fluid, Consistency, Flow_Index : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Power_Law_Particle_Reynolds_Number
            (X (1), X (2), X (3), X (4), X (5)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Velocity.Value,
            Diameter.Value,
            Rho_Fluid.Value,
            Consistency.Value,
            Flow_Index.Value],
           [Velocity.Std_Dev,
            Diameter.Std_Dev,
            Rho_Fluid.Std_Dev,
            Consistency.Std_Dev,
            Flow_Index.Std_Dev],
           "velocity,diameter,rho_fluid,consistency," & "flow_index");
   end Power_Law_Particle_Reynolds_Number;

   function Power_Law_Drag_Coefficient_Amu
     (Re, Flow_Index : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Power_Law_Drag_Coefficient_Amu (X (1), X (2)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Re.Value, Flow_Index.Value],
           [Re.Std_Dev, Flow_Index.Std_Dev],
           "re,flow_index");
   end Power_Law_Drag_Coefficient_Amu;

   function Power_Law_Drag_Coefficient_Kmy
     (Re, Flow_Index : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Power_Law_Drag_Coefficient_Kmy (X (1), X (2)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Re.Value, Flow_Index.Value],
           [Re.Std_Dev, Flow_Index.Std_Dev],
           "re,flow_index");
   end Power_Law_Drag_Coefficient_Kmy;

   function Power_Law_Terminal_Velocity_Amu
     (Diameter, Rho_Particle, Rho_Fluid, Consistency, Flow_Index, G :
        U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Power_Law_Terminal_Velocity_Amu
            (X (1), X (2), X (3), X (4), X (5), X (6)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Diameter.Value,
            Rho_Particle.Value,
            Rho_Fluid.Value,
            Consistency.Value,
            Flow_Index.Value,
            G.Value],
           [Diameter.Std_Dev,
            Rho_Particle.Std_Dev,
            Rho_Fluid.Std_Dev,
            Consistency.Std_Dev,
            Flow_Index.Std_Dev,
            G.Std_Dev],
           "diameter,rho_particle,rho_fluid,consistency," & "flow_index,g");
   end Power_Law_Terminal_Velocity_Amu;

   function Power_Law_Terminal_Velocity_Kmy
     (Diameter, Rho_Particle, Rho_Fluid, Consistency, Flow_Index, G :
        U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Power_Law_Terminal_Velocity_Kmy
            (X (1), X (2), X (3), X (4), X (5), X (6)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Diameter.Value,
            Rho_Particle.Value,
            Rho_Fluid.Value,
            Consistency.Value,
            Flow_Index.Value,
            G.Value],
           [Diameter.Std_Dev,
            Rho_Particle.Std_Dev,
            Rho_Fluid.Std_Dev,
            Consistency.Std_Dev,
            Flow_Index.Std_Dev,
            G.Std_Dev],
           "diameter,rho_particle,rho_fluid,consistency," & "flow_index,g");
   end Power_Law_Terminal_Velocity_Kmy;

   function Gravity_Yield_Number
     (Yield_Stress, Diameter, Rho_Particle, Rho_Fluid, G : U.Measured)
      return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Gravity_Yield_Number (X (1), X (2), X (3), X (4), X (5)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Yield_Stress.Value,
            Diameter.Value,
            Rho_Particle.Value,
            Rho_Fluid.Value,
            G.Value],
           [Yield_Stress.Std_Dev,
            Diameter.Std_Dev,
            Rho_Particle.Std_Dev,
            Rho_Fluid.Std_Dev,
            G.Std_Dev],
           "yield_stress,diameter,rho_particle,rho_fluid,g");
   end Gravity_Yield_Number;

end Non_Newtonian;
