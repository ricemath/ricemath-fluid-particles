with Hindered;
with Fixture_Support;          use Fixture_Support;
with AUnit.Assertions;         use AUnit.Assertions;
with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;

package body Hindered_Tests is
   H      : constant Character := ASCII.HT;
   Header : constant String :=
     "function"
     & H
     & "re"
     & H
     & "wall_ratio"
     & H
     & "error"
     & H
     & "o"
     & H
     & "k"
     & H
     & "x";
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
      Suffix : String;
   package Check is
      procedure Run;
   end Check;
   package body Check is
      use N;
      package Hind is new Hindered (Real, N);
      package Replay is new Replays (Real, N);
      Main : constant Table :=
        Read ("tests/fixtures/values" & Suffix & ".tsv");
      Wall : constant Table :=
        Read ("tests/data/wall_factor" & Suffix & ".tsv", Header);
      Data : Table;
      function Arg (Item : Row; Name : String) return Real
      is (F64 (Number (Field (Data, Item, Name), Item.Line)));
      function Rz (Item : Row) return Result
      is (Hind.Richardson_Zaki_Exponent (Arg (Item, "a1"), Arg (Item, "a2")));
      function Gad (Item : Row) return Result
      is (Hind.Garside_Al_Dibouni_Exponent (Arg (Item, "a1")));
      function Rowe (Item : Row) return Result
      is (Hind.Rowe_Exponent (Arg (Item, "a1")));
      function Vel (Item : Row) return Result
      is (Hind.Hindered_Settling_Velocity
            (Arg (Item, "a1"), Arg (Item, "a2"), Arg (Item, "a3")));
      function Bed (Item : Row) return Result
      is (Hind.Expanded_Bed_Voidage
            (Arg (Item, "a1"), Arg (Item, "a2"), Arg (Item, "a3")));
      function Francis (Item : Row) return Result
      is (Hind.Francis_Wall_Factor (Arg (Item, "wall_ratio")));
      function Haberman (Item : Row) return Result
      is (Hind.Haberman_Sayre_Wall_Factor (Arg (Item, "wall_ratio")));
      function Munroe (Item : Row) return Result
      is (Hind.Munroe_Wall_Factor (Arg (Item, "wall_ratio")));
      function Felice (Item : Row) return Result
      is (Hind.Di_Felice_Wall_Factor
            (Arg (Item, "re"), Arg (Item, "wall_ratio")));
      procedure Rows
        (Name   : String;
         Source : Table;
         Want   : Natural;
         Call   : not null access function (Item : Row) return Result);
      procedure Rows
        (Name   : String;
         Source : Table;
         Want   : Natural;
         Call   : not null access function (Item : Row) return Result)
      is
         R : Replay.Report;
      begin
         Data := Source;
         R := Replay.Run (Data, Name, Call);
         Assert
           (R.Rows = Want and then R.Failures = 0,
            Name & " replay" & R.Rows'Image & R.Failures'Image);
      end Rows;
      procedure Expect (Got : Result; Kind : Error_Kind; Name, Msg : String);
      procedure Expect (Got : Result; Kind : Error_Kind; Name, Msg : String) is
      begin
         Assert (not Got.Success and then Got.Kind = Kind, Msg & " kind");
         if Kind = Invalid_Input then
            Assert (Got.Problem.Name = Name, Msg & " name");
         end if;
      end Expect;
      procedure Run is
         Previous_G : Real := F64 (5.1);
         Previous_R : Real := F64 (4.7);
         G, Rw, V   : Real;
         Res        : constant array (1 .. 6) of Real :=
           [Zero, F64 (0.1), F64 (0.5), F64 (10.0), F64 (1.0e3), F64 (1.0e6)];
         Walls      : constant array (1 .. 2) of Real := [Zero, F64 (0.05)];
         Voids      : constant array (1 .. 3) of Real :=
           [F64 (0.4), F64 (0.6), F64 (0.9)];
         Powers     : constant array (1 .. 2) of Real :=
           [F64 (2.39), F64 (4.65)];
      begin
         --  Given the fixture rows, when replayed, then every row passes.
         Rows ("richardson_zaki_exponent", Main, 57, Rz'Access);
         Rows ("garside_al_dibouni_exponent", Main, 13, Gad'Access);
         Rows ("rowe_exponent", Main, 13, Rowe'Access);
         Rows ("hindered_settling_velocity", Main, 49, Vel'Access);
         Rows ("expanded_bed_voidage", Main, 39, Bed'Access);
         Rows ("francis_wall_factor", Wall, 17, Francis'Access);
         Rows ("haberman_sayre_wall_factor", Wall, 17, Haberman'Access);
         Rows ("munroe_wall_factor", Wall, 17, Munroe'Access);
         Rows ("di_felice_wall_factor", Wall, 51, Felice'Access);
         --  Given growing Re, then the exponents stay in bounds and fall.
         for Re of Res loop
            for W of Walls loop
               V := Hind.Richardson_Zaki_Exponent (Re, W).Value;
               Assert
                 (V >= F64 (2.39) and then V <= F64 (4.65) + F64 (19.5) * W,
                  "rz bounds");
            end loop;
            G := Hind.Garside_Al_Dibouni_Exponent (Re).Value;
            Rw := Hind.Rowe_Exponent (Re).Value;
            Assert (G > F64 (2.7) and then G <= Previous_G, "garside bounds");
            Assert (Rw > F64 (2.34) and then Rw <= Previous_R, "rowe bounds");
            Previous_G := G;
            Previous_R := Rw;
         end loop;
         Assert
           (Hind.Garside_Al_Dibouni_Exponent (Zero).Value = F64 (5.1),
            "garside zero");
         Assert (Hind.Rowe_Exponent (Zero).Value = F64 (4.7), "rowe zero");
         --  Given a velocity from a voidage, then the voidage is recovered.
         for E of Voids loop
            for Ex of Powers loop
               V := Hind.Hindered_Settling_Velocity (F64 (0.01), E, Ex).Value;
               G := Hind.Expanded_Bed_Voidage (V, F64 (0.01), Ex).Value;
               Assert (abs (G - E) <= F64 (1.0e3) * Epsilon * E, "round trip");
            end loop;
         end loop;
         --  Given a negative terminal velocity, then the sign is kept.
         Assert
           (Hind.Hindered_Settling_Velocity (-F64 (0.02), F64 (0.5), F64 (3.0))
              .Value
            = -Hind.Hindered_Settling_Velocity
                 (F64 (0.02), F64 (0.5), F64 (3.0))
                 .Value,
            "sign");
         Expect
           (Hind.Expanded_Bed_Voidage (F64 (0.02), F64 (0.01), F64 (3.0)),
            No_Value,
            "",
            "carried out");
         Expect
           (Hind.Richardson_Zaki_Exponent (One, One),
            Invalid_Input,
            "wall_ratio",
            "wall ratio one");
         Expect
           (Hind.Hindered_Settling_Velocity (F64 (0.01), Zero, F64 (3.0)),
            Invalid_Input,
            "voidage",
            "voidage zero");
         --  Given endpoints, then values are exact.
         Assert
           (Hind.Hindered_Settling_Velocity (-F64 (0.02), One, Zero).Value
            = -F64 (0.02),
            "voidage 1");
         Assert
           (Hind.Expanded_Bed_Voidage (Zero, F64 (0.01), F64 (3.0)).Value
            = Zero,
            "zero flow");
         Assert
           (Hind.Expanded_Bed_Voidage (F64 (0.01), F64 (0.01), F64 (3.0)).Value
            = One,
            "terminal flow");
         --  Given several bad inputs, then the first argument is named.
         Expect
           (Hind.Richardson_Zaki_Exponent (-One, Nan),
            Invalid_Input,
            "re",
            "re first");
         Expect
           (Hind.Hindered_Settling_Velocity (Nan, Zero, -One),
            Invalid_Input,
            "v_terminal",
            "v_terminal first");
         Expect
           (Hind.Expanded_Bed_Voidage (-One, Zero, Zero),
            Invalid_Input,
            "velocity",
            "velocity first");
         Expect
           (Hind.Expanded_Bed_Voidage (One, Zero, Zero),
            Invalid_Input,
            "v_terminal",
            "v_terminal second");
         Expect
           (Hind.Expanded_Bed_Voidage (One, One, Zero),
            Invalid_Input,
            "n",
            "n third");
         Expect
           (Hind.Francis_Wall_Factor (One),
            Invalid_Input,
            "wall_ratio",
            "francis one");
         Expect
           (Hind.Di_Felice_Wall_Factor (-One, Nan),
            Invalid_Input,
            "re",
            "di felice re first");
         Assert (Hind.Francis_Wall_Factor (Zero).Value = One, "francis 0");
         Assert (Hind.Munroe_Wall_Factor (Zero).Value = One, "munroe 0");
      end Run;
   end Check;
   package Single_Check is new Check (Float, Single, "_f32");
   package Double_Check is new Check (Long_Float, Double, "");
   procedure Replay_And_Properties (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Single_Check.Run;
      Double_Check.Run;
   end Replay_And_Properties;
end Hindered_Tests;
