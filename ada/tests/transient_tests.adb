with Ada.Characters.Handling;
with Transient;
with Fixture_Support;          use Fixture_Support;
with AUnit.Assertions;         use AUnit.Assertions;
with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;

package body Transient_Tests is
   type Function_Id is
     (Stokes_Relaxation_Time,
      Stokes_Transient_Velocity,
      Stokes_Transient_Distance);
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
      Suffix : String;
   package Check is
      procedure Run;
   end Check;
   package body Check is
      use N;
      package T is new Transient (Real, N);
      package Replay is new Replays (Real, N);
      Data   : Table;
      Active : Function_Id;
      function Evaluate (Item : Row) return Result;
      function Evaluate (Item : Row) return Result is
         Keys : constant String := "1234";
         function A (I : Positive) return Real
         is (F64 (Number (Field (Data, Item, "a" & Keys (I)), Item.Line)));
      begin
         case Active is
            when Stokes_Relaxation_Time    =>
               return T.Stokes_Relaxation_Time (A (1), A (2), A (3));

            when Stokes_Transient_Velocity =>
               return
                 T.Stokes_Transient_Velocity (A (1), A (2), A (3), A (4));

            when Stokes_Transient_Distance =>
               return
                 T.Stokes_Transient_Distance (A (1), A (2), A (3), A (4));
         end case;
      end Evaluate;
      procedure Run is
         Counts : constant array (Function_Id) of Natural := [24, 117, 117];
      begin
         Data := Read ("tests/fixtures/values" & Suffix & ".tsv");
         for F in Function_Id loop
            Active := F;
            declare
               R : constant Replay.Report :=
                 Replay.Run
                   (Data,
                    Ada.Characters.Handling.To_Lower (F'Image),
                    Evaluate'Access);
            begin
               Assert
                 (R.Failures = 0 and then R.Rows > 0,
                  F'Image & R.Rows'Image & R.Failures'Image);
               if Suffix = "" then
                  Assert (R.Rows = Counts (F), "row count " & F'Image);
               end if;
            end;
         end loop;
         declare
            V : constant Result :=
              T.Stokes_Transient_Velocity (Zero, One, F64 (3.0), F64 (5.0));
            D : constant Result :=
              T.Stokes_Transient_Distance (Zero, One, F64 (3.0), F64 (5.0));
            R : constant Result :=
              T.Stokes_Transient_Velocity (-One, One, Zero, One);
         begin
            Assert (V.Value = F64 (3.0), "v(0) = v0");
            Assert (D.Value = Zero, "x(0) = 0");
            Assert
              (not R.Success
               and then R.Kind = Invalid_Input
               and then R.Problem.Name = "time",
               "negative time");
         end;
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
end Transient_Tests;
