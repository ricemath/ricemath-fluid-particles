with X34_Checks;

package body Particle_Motion is
   package C is new X34_Checks (Real, N);
   use C;

   function Too_Few return Result
   is (Failure
         (Invalid_Input, "relative_velocity", "needs at least 2 samples"));

   function Basset_Inputs
     (First, Last, Dt, Diameter, Rho_Fluid, Mu : Real) return Result
   is (Both
         (Finite ("relative_velocity", First),
          Both
            (Finite ("relative_velocity", Last),
             Both
               (Positive_Value ("dt", Dt),
                Both
                  (Positive_Value ("diameter", Diameter),
                   Both
                     (Positive_Value ("rho_fluid", Rho_Fluid),
                      Positive_Value ("mu", Mu)))))));

   function Basset_History_Force
     (Relative_Velocity : Samples; Dt, Diameter, Rho_Fluid, Mu : Real)
      return Result
   is
      Sum, Age, Root : Real := Zero;
      Newer          : Real;
   begin
      if Relative_Velocity'Length < 2 then
         return Too_Few;
      end if;
      Newer := Relative_Velocity (Relative_Velocity'Last);
      declare
         First : constant Real := Relative_Velocity (Relative_Velocity'First);
         Done  : constant Result :=
           Basset_Inputs (First, Newer, Dt, Diameter, Rho_Fluid, Mu);
      begin
         if not Done.Success then
            return Done;
         end if;
         --  Sum from the newest interval back.
         for Index in reverse
           Relative_Velocity'First .. Relative_Velocity'Last - 1
         loop
            declare
               Older : constant Real := Relative_Velocity (Index);
            begin
               if not Is_Finite (Older) then
                  return Finite ("relative_velocity", Older);
               end if;
               Age := Age + One;
               --  sqrt(age) - sqrt(age - 1), without cancellation.
               Sum := Sum + (Newer - Older) / (Sqrt (Age) + Root);
               Root := Sqrt (Age);
               Newer := Older;
            end;
         end loop;
         return
           Value
             (-(F64 (1.5)
                * Diameter
                * Diameter
                * Sqrt (F64 (3.14159_26535_89793) * Rho_Fluid * Mu)
                * (Two * Sum / Sqrt (Dt) + First / (Sqrt (Dt) * Root))));
      end;
   end Basset_History_Force;

   function Failed (Item : Result) return Step_Result
   is ((False, Item.Name_Length, Item.Reason_Length, Item.Kind, Item.Problem));

   function Done_State (Item : State) return Step_Result
   is ((True, 0, 0, Invalid_Input, Item));

   function Add_Scaled (A, B : State; H : Real) return State
   is ([for I in State'Range => A (I) + H * B (I)]);

   function Finite_State (Item : State) return Result
   is (Both
         (Finite ("state", Item (1)),
          Both
            (Finite ("state", Item (2)),
             Both (Finite ("state", Item (3)), Finite ("state", Item (4))))));

   function Step_Inputs
     (Start : State; Sphere : Sphere_In_Fluid; Dt : Real) return Result
   is (Both
         (Finite_State (Start),
          Both
            (Positive_Value ("diameter", Sphere.Diameter),
             Both
               (Positive_Value ("rho_particle", Sphere.Rho_Particle),
                Both
                  (Positive_Value ("rho_fluid", Sphere.Rho_Fluid),
                   Both
                     (Positive_Value ("mu", Sphere.Mu),
                      Both
                        (Finite ("g", Sphere.G),
                         Both
                           (Finite
                              ("fluid_velocity", Sphere.Fluid_Velocity (1)),
                            Both
                              (Finite
                                 ("fluid_velocity", Sphere.Fluid_Velocity (2)),
                               Positive_Value ("dt", Dt))))))))));

   --  The time derivative of the state, carried in Next.
   function Rate
     (S        : State;
      Sphere   : Sphere_In_Fluid;
      Drag_Law : not null access function (Re : Real) return Result)
      return Step_Result;
   function Rate
     (S        : State;
      Sphere   : Sphere_In_Fluid;
      Drag_Law : not null access function (Re : Real) return Result)
      return Step_Result
   is
      Mass   : constant Real := Sphere.Rho_Particle + Half * Sphere.Rho_Fluid;
      Weight : constant Real :=
        (Sphere.Rho_Particle - Sphere.Rho_Fluid) / Mass * Sphere.G;
      Wx     : constant Real := S (3) - Sphere.Fluid_Velocity (1);
      Wy     : constant Real := S (4) - Sphere.Fluid_Velocity (2);
      Speed  : constant Real := Sqrt (Wx * Wx + Wy * Wy);
      K      : Real := Zero;
   begin
      if Speed > Zero then
         declare
            Re : constant Result :=
              Value (Sphere.Rho_Fluid * Speed * (Sphere.Diameter / Sphere.Mu));
         begin
            if not Re.Success then
               return Failed (Re);
            end if;
            declare
               Cd : constant Result := Drag_Law (Re.Value);
            begin
               if not Cd.Success then
                  return Failed (Cd);
               end if;
               K :=
                 F64 (0.75)
                 * Cd.Value
                 * Speed
                 / Sphere.Diameter
                 * (Sphere.Rho_Fluid / Mass);
            end;
         end;
      end if;
      return Done_State ([S (3), S (4), -(K * Wx), Weight - K * Wy]);
   end Rate;

   function Particle_Trajectory_Step
     (Start    : State;
      Sphere   : Sphere_In_Fluid;
      Dt       : Real;
      Drag_Law : not null access function (Re : Real) return Result)
      return Step_Result
   is
      Done : constant Result := Step_Inputs (Start, Sphere, Dt);
   begin
      if not Done.Success then
         return Failed (Done);
      end if;
      declare
         K1 : constant Step_Result := Rate (Start, Sphere, Drag_Law);
      begin
         if not K1.Success then
            return K1;
         end if;
         declare
            K2 : constant Step_Result :=
              Rate (Add_Scaled (Start, K1.Next, Half * Dt), Sphere, Drag_Law);
         begin
            if not K2.Success then
               return K2;
            end if;
            declare
               K3 : constant Step_Result :=
                 Rate
                   (Add_Scaled (Start, K2.Next, Half * Dt), Sphere, Drag_Law);
            begin
               if not K3.Success then
                  return K3;
               end if;
               declare
                  K4 : constant Step_Result :=
                    Rate (Add_Scaled (Start, K3.Next, Dt), Sphere, Drag_Law);
               begin
                  if not K4.Success then
                     return K4;
                  end if;
                  declare
                     Inner : constant State :=
                       Add_Scaled
                         (Add_Scaled (K1.Next, K2.Next, Two), K3.Next, Two);
                     Last  : constant State :=
                       Add_Scaled
                         (Start,
                          Add_Scaled (Inner, K4.Next, One),
                          Dt / F64 (6.0));
                     Check : constant Result :=
                       Both
                         (Value (Last (1)),
                          Both
                            (Value (Last (2)),
                             Both (Value (Last (3)), Value (Last (4)))));
                  begin
                     return
                       (if Check.Success
                        then Done_State (Last)
                        else Failed (Check));
                  end;
               end;
            end;
         end;
      end;
   end Particle_Trajectory_Step;
end Particle_Motion;
