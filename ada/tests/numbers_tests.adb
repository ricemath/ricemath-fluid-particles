with Ada.Characters.Handling;
with Numbers;
with Fixture_Support;          use Fixture_Support;
with AUnit.Assertions;         use AUnit.Assertions;
with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;

package body Numbers_Tests is
   type Function_Id is
     (Particle_Reynolds_Number,
      Packed_Bed_Reynolds_Number,
      Archimedes_Number,
      Dimensionless_Diameter,
      Dimensionless_Velocity,
      Stokes_Number,
      Ferguson_Church_Dimensionless_Velocity);
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
      Suffix : String;
   package Check is
      procedure Run;
   end Check;
   package body Check is
      use N;
      type Real_Array is array (Positive range <>) of Real;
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
            when Particle_Reynolds_Number               =>
               return
                 Num.Particle_Reynolds_Number (A (1), A (2), A (3), A (4));

            when Packed_Bed_Reynolds_Number             =>
               return
                 Num.Packed_Bed_Reynolds_Number
                   (A (1), A (2), A (3), A (4), A (5));

            when Archimedes_Number                      =>
               return
                 Num.Archimedes_Number (A (1), A (2), A (3), A (4), A (5));

            when Dimensionless_Diameter                 =>
               return
                 Num.Dimensionless_Diameter
                   (A (1), A (2), A (3), A (4), A (5));

            when Dimensionless_Velocity                 =>
               return
                 Num.Dimensionless_Velocity
                   (A (1), A (2), A (3), A (4), A (5));

            when Stokes_Number                          =>
               return Num.Stokes_Number (A (1), A (2), A (3), A (4), A (5));

            when Ferguson_Church_Dimensionless_Velocity =>
               return
                 Num.Ferguson_Church_Dimensionless_Velocity
                   (A (1), A (2), A (3));
         end case;
      end Evaluate;
      procedure Load_Settling;
      procedure Load_Settling is
         function Cell (Item : Row; Name : String) return String
         is (Field (Data, Item, Name));
      begin
         Data :=
           Read
             ("tests/data/settling_numbers" & Suffix & ".tsv",
              "function"
              & ASCII.HT
              & "a1"
              & ASCII.HT
              & "a2"
              & ASCII.HT
              & "a3"
              & ASCII.HT
              & "a4"
              & ASCII.HT
              & "a5"
              & ASCII.HT
              & "error"
              & ASCII.HT
              & "o"
              & ASCII.HT
              & "k"
              & ASCII.HT
              & "x");
         for Index in Data.Rows.First_Index .. Data.Rows.Last_Index loop
            declare
               Item : constant Row := Data.Rows.Element (Index);
            begin
               if Cell (Item, "error") /= "-"
                 and Cell (Item, "error") /= "NoValue"
               then
                  declare
                     Updated : Row := Item;
                  begin
                     Updated.Fields.Replace_Element
                       (7, "InvalidInput:" & Cell (Item, "error"));
                     Data.Rows.Replace_Element (Index, Updated);
                  end;
               elsif Cell (Item, "error") = "-" then
                  Assert
                    (abs (Number (Cell (Item, "x"), Item.Line)
                          - Number (Cell (Item, "o"), Item.Line))
                     <= 1.0e-6 * abs Number (Cell (Item, "o"), Item.Line),
                     "X reference");
               end if;
            end;
         end loop;
      end Load_Settling;
      procedure Rows;
      procedure Rows is
         Counts :
           constant array (Function_Id
                             range Particle_Reynolds_Number
                                   .. Archimedes_Number)
           of Natural := [52, 56, 39];
         Total  : Natural := 0;
      begin
         for F in Function_Id loop
            Active := F;
            if F <= Archimedes_Number then
               Data := Read ("tests/fixtures/values" & Suffix & ".tsv");
            elsif F = Dimensionless_Diameter then
               Load_Settling;
            end if;
            declare
               R : constant Replay.Report :=
                 Replay.Run
                   (Data,
                    Ada.Characters.Handling.To_Lower (F'Image),
                    Evaluate'Access);
            begin
               Assert
                 (R.Failures = 0
                  and then (if F <= Archimedes_Number
                            then R.Rows = Counts (F)
                            else R.Rows > 0),
                  F'Image & R.Rows'Image & R.Failures'Image);
               if F > Archimedes_Number then
                  Total := Total + R.Rows;
               end if;
            end;
         end loop;
         Assert (Total = 143, "all settling-number rows");
      end Rows;
      procedure Errors;
      procedure Errors is
         procedure Bad (Got : Result; Name, Reason : String);
         procedure Bad (Got : Result; Name, Reason : String) is
         begin
            Assert
              (not Got.Success
               and then Got.Kind = Invalid_Input
               and then Got.Problem.Name = Name
               and then Got.Problem.Reason = Reason,
               Name & ": " & Reason);
         end Bad;
         Bad_Values : constant array (1 .. 5) of Real :=
           [Nan, Infinity, -Infinity, -One, Zero];
      begin
         --  Given bad inputs, when checked, then names and reasons match Rust.
         for V of Bad_Values loop
            declare
               Reason : constant String :=
                 (if not Is_Finite (V)
                  then "must be finite"
                  elsif V < Zero
                  then "must be at least 0"
                  else "must be greater than 0");
            begin
               if not Is_Finite (V) then
                  Bad
                    (Num.Particle_Reynolds_Number (V, -One, Zero, Zero),
                     "velocity",
                     Reason);
               end if;
               Bad
                 (Num.Particle_Reynolds_Number (One, V, Zero, Zero),
                  "diameter",
                  Reason);
               Bad
                 (Num.Particle_Reynolds_Number (One, One, V, Zero),
                  "rho_fluid",
                  Reason);
               Bad
                 (Num.Particle_Reynolds_Number (One, One, One, V),
                  "mu",
                  Reason);
               Bad
                 (Num.Packed_Bed_Reynolds_Number (One, One, One, One, V),
                  "voidage",
                  Reason);
               Bad
                 (Num.Archimedes_Number (V, Nan, Zero, Zero, Zero),
                  "diameter",
                  Reason);
               Bad
                 (Num.Archimedes_Number (One, V, Zero, Zero, Zero),
                  "rho_particle",
                  Reason);
               Bad
                 (Num.Archimedes_Number (One, One, One, One, V), "g", Reason);
            end;
         end loop;
         Bad
           (Num.Packed_Bed_Reynolds_Number (One, One, One, One, One),
            "voidage",
            "must be less than 1");
         declare
            Got : constant Result :=
              Num.Archimedes_Number (Max_Value, Two, One, One, One);
         begin
            Assert
              (not Got.Success
               and then Got.Kind = No_Value
               and then Got.Problem.Reason
                        = "the result is not a finite value of the type",
               "overflow is a value error");
         end;
      end Errors;
      procedure New_Errors;
      procedure New_Errors is
         procedure Bad (Got : Result; Name : String);
         procedure Bad (Got : Result; Name : String) is
         begin
            Assert
              (not Got.Success
               and then Got.Kind = Invalid_Input
               and then Got.Problem.Name = Name,
               "first error: " & Name);
         end Bad;
         Equal : constant Result :=
           Num.Dimensionless_Velocity (Zero, One, One, One, One);
      begin
         --  Given invalid inputs, when checked, then the first name wins.
         Bad
           (Num.Dimensionless_Diameter (-One, Nan, Nan, Nan, Nan), "diameter");
         Bad
           (Num.Dimensionless_Diameter (One, Nan, Nan, Nan, Nan),
            "rho_particle");
         Bad
           (Num.Dimensionless_Velocity (Nan, Nan, Nan, Nan, Nan), "velocity");
         Bad
           (Num.Dimensionless_Velocity (One, One, Nan, Nan, Nan), "rho_fluid");
         Bad (Num.Dimensionless_Velocity (One, One, Two, Nan, Nan), "mu");
         Bad (Num.Dimensionless_Velocity (One, One, Two, One, Nan), "g");
         Bad (Num.Stokes_Number (Nan, Nan, Nan, Nan, Nan), "velocity");
         Bad (Num.Stokes_Number (One, Nan, Nan, Nan, Nan), "diameter");
         Bad (Num.Stokes_Number (One, One, Nan, Nan, Nan), "rho_particle");
         Bad (Num.Stokes_Number (One, One, One, Nan, Nan), "mu");
         Bad (Num.Stokes_Number (One, One, One, One, Nan), "length");
         Bad
           (Num.Ferguson_Church_Dimensionless_Velocity (-One, Nan, Nan),
            "d_star");
         Bad
           (Num.Ferguson_Church_Dimensionless_Velocity (Zero, Nan, Nan), "c1");
         Bad
           (Num.Ferguson_Church_Dimensionless_Velocity (Zero, One, Nan), "c2");
         Assert
           (not Equal.Success
            and then Equal.Kind = No_Value
            and then Equal.Problem.Reason
                     = "equal densities do not define dimensionless velocity",
            "equal densities");
      end New_Errors;
      procedure New_Properties;
      procedure New_Properties is
         D  : constant Real := F64 (0.001);
         Rp : constant Real := F64 (2650.0);
         Rf : constant Real := F64 (1000.0);
         Mu : constant Real := F64 (0.001);
         G  : constant Real := F64 (9.81);
      begin
         --  Given physical inputs, when scaled, then Ar = d_star**3.
         for Diameter of
           Real_Array'([F64 (1.0e-7), F64 (1.0e-5), D, F64 (0.1)])
         loop
            declare
               Ds : constant Real :=
                 Num.Dimensionless_Diameter (Diameter, Rp, Rf, Mu, G).Value;
               A  : constant Real :=
                 Num.Archimedes_Number (Diameter, Rp, Rf, Mu, G).Value;
            begin
               Assert
                 (abs (Ds * Ds * Ds - A) <= F64 (8.0) * Epsilon * A,
                  "Ar identity");
            end;
         end loop;
         --  Given settling limits, when evaluated, then error is below 1%.
         for C2 of Real_Array'([F64 (0.4), One, F64 (1.2)]) loop
            Assert
              (abs (Num.Ferguson_Church_Dimensionless_Velocity
                      (F64 (0.001), F64 (18.0), C2)
                      .Value
                    / (F64 (1.0e-6) / F64 (18.0))
                    - One)
               < F64 (0.01),
               "viscous limit");
            Assert
              (abs (Num.Ferguson_Church_Dimensionless_Velocity
                      (F64 (1.0e4), F64 (18.0), C2)
                      .Value
                    / Sqrt (F64 (1.0e4) / (F64 (0.75) * C2))
                    - One)
               < F64 (0.01),
               "inertial limit");
         end loop;
      end New_Properties;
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
         --  Given generated rows, when replayed, then O/X/P and errors pass.
         Rows;
         Errors;
         New_Properties;
         New_Errors;
         --  Given scaled inputs, when evaluated, then Rust identities hold.
         Assert
           (Num.Particle_Reynolds_Number (-One, D, Rf, Mu).Value = Re, "sign");
         Assert
           (Num.Particle_Reynolds_Number (One, Two * D, Rf, Mu).Value
            = Two * Re,
            "diameter scaling");
         Assert
           (Num.Particle_Reynolds_Number (Zero, D, Rf, Mu).Value = Zero,
            "zero speed");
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
           (Num.Archimedes_Number (D, F64 (500.0), Rf, Mu, G).Value
            = Num.Archimedes_Number (D, F64 (1500.0), Rf, Mu, G).Value,
            "rising and settling");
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
      --  Given f32 inputs, when widened, then Ar agrees within 16 eps.
      declare
         package S is new Numbers (Float, Ricemath_Fluid_Particles.Single);
         package D is new
           Numbers (Long_Float, Ricemath_Fluid_Particles.Double);
         Diameters : constant array (1 .. 3) of Float :=
           [1.0e-5, 1.0e-3, 0.02];
         Rf        : constant Float := 1.2;
         Mu        : constant Float := 1.8e-5;
         G         : constant Float := 9.81;
      begin
         for Diameter of Diameters loop
            declare
               A : constant Long_Float :=
                 Long_Float
                   (S.Archimedes_Number (Diameter, 2500.0, Rf, Mu, G).Value);
               B : constant Long_Float :=
                 D.Archimedes_Number
                   (Long_Float (Diameter),
                    2500.0,
                    Long_Float (Rf),
                    Long_Float (Mu),
                    Long_Float (G))
                   .Value;
            begin
               Assert
                 (abs (A - B) <= 16.0 * Long_Float (Float'Model_Epsilon) * B,
                  "f32 agrees with f64");
            end;
         end loop;
      end;
   end Replay_And_Properties;
end Numbers_Tests;
