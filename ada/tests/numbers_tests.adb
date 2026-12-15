with Ada.Characters.Handling;
with Numbers;
with Fixture_Support;          use Fixture_Support;
with AUnit.Assertions;         use AUnit.Assertions;
with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;

package body Numbers_Tests is
   type Function_Id is
     (Particle_Reynolds_Number, Packed_Bed_Reynolds_Number, Archimedes_Number);
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
      Suffix : String;
   package Check is
      procedure Run;
   end Check;
   package body Check is
      use N;
      package Num is new Numbers (Real, N);
      package Replay is new Replays (Real, N);
      Data   : Table;
      Active : Function_Id;
      function Evaluate (Item : Row) return Result;
      function Evaluate (Item : Row) return Result is
         function A (Index : Positive) return Real
         is (F64
               (Number
                  (Field
                     (Data,
                      Item,
                      "a" & Character'Val (Character'Pos ('0') + Index)),
                   Item.Line)));
      begin
         case Active is
            when Particle_Reynolds_Number   =>
               return
                 Num.Particle_Reynolds_Number (A (1), A (2), A (3), A (4));

            when Packed_Bed_Reynolds_Number =>
               return
                 Num.Packed_Bed_Reynolds_Number
                   (A (1), A (2), A (3), A (4), A (5));

            when Archimedes_Number          =>
               return
                 Num.Archimedes_Number (A (1), A (2), A (3), A (4), A (5));
         end case;
      end Evaluate;
      procedure Rows;
      procedure Rows is
         Counts : constant array (Function_Id) of Natural := [52, 56, 39];
      begin
         for F in Function_Id loop
            Active := F;
            Data := Read ("tests/fixtures/values" & Suffix & ".tsv");
            declare
               R : constant Replay.Report :=
                 Replay.Run
                   (Data,
                    Ada.Characters.Handling.To_Lower (F'Image),
                    Evaluate'Access);
            begin
               Assert
                 (R.Rows = Counts (F) and R.Failures = 0,
                  F'Image & R.Rows'Image & R.Failures'Image);
            end;
         end loop;
      end Rows;
      procedure Run is
         D  : constant Real := F64 (0.001);
         Rp : constant Real := F64 (2650.0);
         Rf : constant Real := F64 (1000.0);
         Mu : constant Real := F64 (0.001);
         G  : constant Real := F64 (9.81);
         Ar : constant Real := Num.Archimedes_Number (D, Rp, Rf, Mu, G).Value;
         Re : constant Real :=
           Num.Particle_Reynolds_Number (One, D, Rf, Mu).Value;
      begin
         --  Given generated rows, when both precisions run, then O/X/P and errors pass.
         Rows;
         --  Given scaled inputs, when evaluated, then the Rust identities hold.
         Assert
           (Num.Particle_Reynolds_Number (-One, D, Rf, Mu).Value = Re, "sign");
         Assert
           (Num.Particle_Reynolds_Number (Two, D, Rf, Mu).Value = Two * Re,
            "Re scaling");
         Assert
           (abs (Num.Archimedes_Number (Two * D, Rp, Rf, Mu, G).Value
                 - F64 (8.0) * Ar)
            <= F64 (4.0) * Epsilon * Ar,
            "Ar scaling");
         Assert
           (Num.Archimedes_Number (D, Rf, Rf, Mu, G).Value = Zero,
            "equal densities");
         Assert
           (Num.Packed_Bed_Reynolds_Number (One, D, Rf, Mu, Half).Value
            = Two * Re,
            "bed Re");
         Assert
           (abs (Num.Particle_Reynolds_Number
                   (G * D * D * (Rp - Rf) / (F64 (18.0) * Mu), D, Rf, Mu)
                   .Value
                 * F64 (18.0)
                 - Ar)
            <= F64 (8.0) * Epsilon * Ar,
            "Stokes balance");
      end Run;
   end Check;
   package Single is new
     Check (Float, Ricemath_Fluid_Particles.Single, "_f32");
   package Double is new
     Check (Long_Float, Ricemath_Fluid_Particles.Double, "");
   procedure Replay_And_Properties (T : in out Test) is
   begin
      Single.Run;
      Double.Run;
   end Replay_And_Properties;
end Numbers_Tests;
