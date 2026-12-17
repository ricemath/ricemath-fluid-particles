with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;
--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  The Basset history force and one trajectory step of a sphere. Commonly
--  quoted forms; no source text was read.
--  Floating point arithmetic uses IEEE semantics outside SPARK.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package Particle_Motion with SPARK_Mode => Off is
   use N;
   type Samples is array (Natural range <>) of Real;
   --  Particle minus fluid velocity at equal steps Dt from time 0 (at least
   --  2 samples). Result in N at the time of the last sample.
   function Basset_History_Force
     (Relative_Velocity : Samples; Dt, Diameter, Rho_Fluid, Mu : Real)
      return Result;

   --  [x, y, vx, vy]
   type State is array (1 .. 4) of Real;
   type Velocity is array (1 .. 2) of Real;
   --  SI units. G acts in the positive y direction (any sign).
   type Sphere_In_Fluid is record
      Diameter, Rho_Particle, Rho_Fluid, Mu, G : Real;
      Fluid_Velocity                           : Velocity;
   end record;

   type Step_Result
     (Success       : Boolean;
      Name_Length   : Natural;
      Reason_Length : Natural;
      Kind          : Error_Kind)
   is record
      case Success is
         when True =>
            Next : State;

         when False =>
            Problem : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   --  One classical fourth-order Runge-Kutta step. Drag_Law gives Cd for
   --  Re > 0 and is not called at Re = 0; its errors pass unchanged.
   function Particle_Trajectory_Step
     (Start    : State;
      Sphere   : Sphere_In_Fluid;
      Dt       : Real;
      Drag_Law : not null access function (Re : Real) return Result)
      return Step_Result;
end Particle_Motion;
