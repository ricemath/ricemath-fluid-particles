with Ada.Characters.Handling;
with Terminal;
with Drag_Basic;
with Fixture_Support;          use Fixture_Support;
with AUnit.Assertions;         use AUnit.Assertions;
with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;

package body Terminal_Tests is
   type Function_Id is
     (Terminal_Reynolds_Number, Terminal_Velocity, Stokes_Terminal_Velocity);
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
      Suffix : String;
   package Check is
      procedure Run;
   end Check;
   package body Check is
      use N;
      package Term is new Terminal (Real, N);
      package Drag is new Drag_Basic (Real, N);
      package Replay is new Replays (Real, N);
      Data   : Table;
      Active : Function_Id;
      type Reals is array (Positive range <>) of Real;
      function Evaluate (Item : Row) return Result;
      function Evaluate (Item : Row) return Result is
         function A (I : Positive) return Real
         is (F64
               (Number
                  (Field
                     (Data,
                      Item,
                      "a" & Character'Val (Character'Pos ('0') + I)),
                   Item.Line)));
         Variant : constant String := Field (Data, Item, "variant");
         Top     : constant Real :=
           (if Variant = "stokes"
            then One
            elsif Variant = "oseen"
            then F64 (5.0)
            else F64 (1000.0));
         function Law (Re : Real) return Result;
         function Law (Re : Real) return Result is
         begin
            if Variant = "stokes" then
               return Drag.Stokes_Drag_Coefficient (Re);
            elsif Variant = "oseen" then
               return Drag.Oseen_Drag_Coefficient (Re);
            end if;
            Assert (Variant = "schiller_naumann", "fixture variant");
            return Drag.Schiller_Naumann_Drag_Coefficient (Re);
         end Law;
      begin
         case Active is
            when Terminal_Reynolds_Number =>
               return Term.Terminal_Reynolds_Number (A (1), Top, Law'Access);

            when Terminal_Velocity        =>
               return
                 Term.Terminal_Velocity
                   (A (1), A (2), A (3), A (4), A (5), Top, Law'Access);

            when Stokes_Terminal_Velocity =>
               return
                 Term.Stokes_Terminal_Velocity
                   (A (1), A (2), A (3), A (4), A (5));
         end case;
      end Evaluate;
      procedure Rows;
      procedure Rows is
         Counts : constant array (Function_Id) of Natural := [51, 71, 37];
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
                 (R.Failures = 0 and then R.Rows = Counts (F),
                  F'Image & R.Rows'Image & R.Failures'Image);
            end;
         end loop;
      end Rows;
      procedure Run is
         Calls : Natural := 0;
         function Bad (Re : Real) return Result;
         function Bad (Re : Real) return Result is
         begin
            Calls := Calls + 1;
            return Failure (No_Convergence, "", Real'Image (Re));
         end Bad;
         Last  : Real := Zero;
      begin
         --  Given fixture rows, when replayed, then O/X/P and named errors pass.
         Rows;
         --  Given Stokes drag, when solved, then Re = Ar/18.
         for Ar of Reals'([F64 (1.0e-6), F64 (0.001), One, F64 (17.0)]) loop
            Assert
              (abs (Term.Terminal_Reynolds_Number
                      (Ar, One, Drag.Stokes_Drag_Coefficient'Access)
                      .Value
                    - Ar / F64 (18.0))
               <= F64 (64.0) * Epsilon * Ar / F64 (18.0),
               "Stokes root");
         end loop;
         --  Given Schiller-Naumann drag, when solved, then forces balance.
         for Ar of Reals'([One, F64 (100.0), F64 (1.0e4)]) loop
            declare
               Re : constant Real :=
                 Term.Terminal_Reynolds_Number
                   (Ar,
                    F64 (1000.0),
                    Drag.Schiller_Naumann_Drag_Coefficient'Access)
                   .Value;
               Cd : constant Real :=
                 Drag.Schiller_Naumann_Drag_Coefficient (Re).Value;
            begin
               Assert
                 (abs (Cd * Re * Re - F64 (4.0) * Ar / F64 (3.0))
                  <= F64 (64.0) * Epsilon * Ar,
                  "force balance");
            end;
         end loop;
         --  Given larger grains, when solved, then speed increases.
         for D of
           Reals'([F64 (1.0e-5), F64 (1.0e-4), F64 (3.0e-4), F64 (0.001)])
         loop
            declare
               V : constant Real :=
                 Term.Terminal_Velocity
                   (D,
                    F64 (2650.0),
                    F64 (1000.0),
                    F64 (0.001),
                    F64 (9.81),
                    F64 (1000.0),
                    Drag.Schiller_Naumann_Drag_Coefficient'Access)
                   .Value;
            begin
               Assert (V > Last, "diameter monotonicity");
               Last := V;
            end;
         end loop;
         --  Given creeping flow, when solved, then the closed form agrees.
         for D of Reals'([F64 (1.0e-6), F64 (1.0e-5), F64 (2.0e-5)]) loop
            declare
               V : constant Real :=
                 Term.Stokes_Terminal_Velocity
                   (D, F64 (2650.0), F64 (1000.0), F64 (0.001), F64 (9.81))
                   .Value;
               W : constant Real :=
                 Term.Terminal_Velocity
                   (D,
                    F64 (2650.0),
                    F64 (1000.0),
                    F64 (0.001),
                    F64 (9.81),
                    One,
                    Drag.Stokes_Drag_Coefficient'Access)
                   .Value;
            begin
               Assert (abs (V - W) <= F64 (64.0) * Epsilon * V, "closed form");
            end;
         end loop;
         --  Given zero Ar, when solved, then the callback is not called.
         Assert
           (Term.Terminal_Reynolds_Number (Zero, One, Bad'Access).Value = Zero
            and then Calls = 0,
            "zero Ar");
         declare
            R : constant Result :=
              Term.Terminal_Reynolds_Number (One, One, Bad'Access);
         begin
            Assert
              (not R.Success
               and then R.Kind = No_Convergence
               and then Calls = 1,
               "callback error");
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
end Terminal_Tests;
