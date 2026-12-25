with Drag_Simple;
with Fluidization;
with Numbers;
with Fixture_Support;          use Fixture_Support;
with AUnit.Assertions;         use AUnit.Assertions;
with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;

--  Replays the reference files read in place, then one invalid input each.
package body Missing_Tests is
   H             : constant Character := ASCII.HT;
   Settling_Head : constant String :=
     "function" & H & "a1" & H & "a2" & H & "a3" & H & "a4" & H & "a5"
     & H & "error" & H & "o" & H & "k" & H & "x";
   Sphere_Head   : constant String :=
     "function" & H & "a1" & H & "a2" & H & "route" & H & "error"
     & H & "o" & H & "k" & H & "x";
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
      package Bed is new Fluidization (Real, N);
      package Drag is new Drag_Simple (Real, N);
      package Replay is new Replays (Real, N);
      Settling : constant Table :=
        Read ("tests/data/settling_numbers" & Suffix & ".tsv", Settling_Head);
      Sphere   : constant Table :=
        Read ("tests/data/fluid_sphere" & Suffix & ".tsv", Sphere_Head);
      Main     : constant Table :=
        Read ("tests/fixtures/values" & Suffix & ".tsv");
      Data     : Table;
      function A (Item : Row; Name : String) return Real
      is (F64 (Number (Field (Data, Item, Name), Item.Line)));
      function Diameter (Item : Row) return Result
      is (Num.Dimensionless_Diameter
            (A (Item, "a1"), A (Item, "a2"), A (Item, "a3"), A (Item, "a4"),
             A (Item, "a5")));
      function Velocity (Item : Row) return Result
      is (Num.Dimensionless_Velocity
            (A (Item, "a1"), A (Item, "a2"), A (Item, "a3"), A (Item, "a4"),
             A (Item, "a5")));
      function Ferguson (Item : Row) return Result
      is (Num.Ferguson_Church_Dimensionless_Velocity
            (A (Item, "a1"), A (Item, "a2"), A (Item, "a3")));
      function Factor (Item : Row) return Result
      is (Drag.Hadamard_Rybczynski_Factor (A (Item, "a1")));
      function Ergun (Item : Row) return Result
      is (Bed.Ergun_Superficial_Velocity
            (A (Item, "a1"), A (Item, "a2"), A (Item, "a3"), A (Item, "a4"),
             A (Item, "a5")));
      procedure Replayed
        (Source : Table;
         Name   : String;
         Call   : not null access function (Item : Row) return Result;
         Want   : Natural);
      procedure Replayed
        (Source : Table;
         Name   : String;
         Call   : not null access function (Item : Row) return Result;
         Want   : Natural)
      is
         R : Replay.Report;
      begin
         Data := Source;
         R := Replay.Run (Data, Name, Call);
         Assert
           (R.Rows = Want and then R.Failures = 0,
            Name & R.Rows'Image & R.Failures'Image);
      end Replayed;
      procedure Bad (Got : Result; Name : String);
      procedure Bad (Got : Result; Name : String) is
      begin
         Assert
           (not Got.Success
            and then Got.Kind = Invalid_Input
            and then Got.Problem.Name = Name,
            Name);
      end Bad;
      procedure Run is
      begin
         --  Given reference rows, when replayed, then values and errors match.
         Replayed
           (Settling, "dimensionless_diameter", Diameter'Access, 39);
         Replayed
           (Settling, "dimensionless_velocity", Velocity'Access, 39);
         Replayed
           (Settling,
            "ferguson_church_dimensionless_velocity",
            Ferguson'Access,
            28);
         Replayed (Sphere, "hadamard_rybczynski_factor", Factor'Access, 6);
         Replayed
           (Main, "ergun_superficial_velocity", Ergun'Access, 169);
         --  Given one invalid input each, then the argument is named.
         Bad (Num.Dimensionless_Diameter (Zero, One, One, One, One),
              "diameter");
         Bad (Num.Dimensionless_Velocity (Nan, One, One, One, One),
              "velocity");
         Bad (Num.Ferguson_Church_Dimensionless_Velocity (-One, One, One),
              "d_star");
         Bad (Drag.Hadamard_Rybczynski_Factor (-One), "viscosity_ratio");
         Bad (Bed.Ergun_Superficial_Velocity (One, One, One, One, One),
              "voidage");
         Assert
           (Num.Dimensionless_Velocity (One, One, One, One, One).Kind
            = No_Value,
            "equal densities");
      end Run;
   end Check;
   package Single_Check is new Check (Float, Single, "_f32");
   package Double_Check is new Check (Long_Float, Double, "");
   procedure Replay_And_Errors (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Single_Check.Run;
      Double_Check.Run;
   end Replay_And_Errors;
end Missing_Tests;
