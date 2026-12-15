with Ada.Characters.Latin_1;
with Drag_Basic;
with Numbers;
with Ricemath_Fluid_Particles;
with Terminal;
with Transient;

package body Doc_Example is
   package N is new Ricemath_Fluid_Particles.Numerics (Long_Float);
   package Basic is new Drag_Basic (Long_Float, N);
   package Num is new Numbers (Long_Float, N);
   package Term is new Terminal (Long_Float, N);
   package Trans is new Transient (Long_Float, N);

   function Show (Name : String; Item : N.Result) return String
   is (Name
       & ": "
       & (if Item.Success
          then Long_Float'Image (Item.Value)
          else Ricemath_Fluid_Particles.Display (Item.Problem))
       & Ada.Characters.Latin_1.LF);

   function Output return String
   is (Show ("Stokes Cd", Basic.Stokes_Drag_Coefficient (0.5))
       & Show
           ("Reynolds number",
            Num.Particle_Reynolds_Number (0.01, 1.0E-4, 1000.0, 1.0E-3))
       & Show
           ("Terminal velocity",
            Term.Stokes_Terminal_Velocity
              (1.0E-4, 2650.0, 1000.0, 1.0E-3, 9.81))
       & Show
           ("Relaxation time",
            Trans.Stokes_Relaxation_Time (1.0E-4, 2650.0, 1.0E-3))
       & Show
           ("Error case",
            Num.Particle_Reynolds_Number (N.Nan, 1.0E-4, 1000.0, 1.0E-3)));
end Doc_Example;
