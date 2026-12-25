with Ada.Strings.Fixed;
with Ada.Text_IO;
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
     "function"
     & H
     & "a1"
     & H
     & "a2"
     & H
     & "a3"
     & H
     & "a4"
     & H
     & "a5"
     & H
     & "error"
     & H
     & "o"
     & H
     & "k"
     & H
     & "x";
   Sphere_Head   : constant String :=
     "function"
     & H
     & "a1"
     & H
     & "a2"
     & H
     & "route"
     & H
     & "error"
     & H
     & "o"
     & H
     & "k"
     & H
     & "x";
   Velocity_Head : constant String :=
     "function"
     & H
     & "a1"
     & H
     & "a2"
     & H
     & "a3"
     & H
     & "a4"
     & H
     & "a5"
     & H
     & "a6"
     & H
     & "error"
     & H
     & "o"
     & H
     & "k"
     & H
     & "x";
   --  The file mixes row widths: keep the rows of one function only.
   --  The velocity rows have no error column: add "-" after six arguments.
   function Only
     (Path, Name, Head : String; Add_Error : Boolean := False) return Table;
   function Only
     (Path, Name, Head : String; Add_Error : Boolean := False) return Table
   is
      File : Ada.Text_IO.File_Type;
      Data : Table;
      Line : Positive := 1;
   begin
      Add_Line (Data, Head, 1);
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Text : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Text'Length > Name'Length
              and then Text (Text'First .. Text'First + Name'Length) = Name & H
              and then Ada.Strings.Fixed.Index (Text, H & "X" & H) = 0
            then
               if Add_Error then
                  declare
                     Count : Natural := 0;
                     Cut   : Natural := 0;
                  begin
                     for I in Text'Range loop
                        if Text (I) = H then
                           Count := Count + 1;
                           if Count = 7 then
                              Cut := I;
                           end if;
                        end if;
                     end loop;
                     Add_Line
                       (Data,
                        Text (Text'First .. Cut)
                        & "-"
                        & H
                        & Text (Cut + 1 .. Text'Last),
                        Line);
                  end;
               else
                  Add_Line (Data, Text, Line);
               end if;
            end if;
         end;
         Line := Line + 1;
      end loop;
      Ada.Text_IO.Close (File);
      return Data;
   end Only;
   --  The settling file names the bad argument only; the replay wants a kind.
   function Settling_Rows (Path : String) return Table;
   function Settling_Rows (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Data : Table;
      Line : Positive := 1;
   begin
      Add_Line (Data, Settling_Head, 1);
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Text  : constant String := Ada.Text_IO.Get_Line (File);
            Count : Natural := 0;
            Cut   : Natural := 0;
         begin
            for I in Text'Range loop
               if Text (I) = H then
                  Count := Count + 1;
                  if Count = 6 then
                     Cut := I;
                  end if;
               end if;
            end loop;
            if Cut = 0 or else Text (Text'First) = '#' then
               Add_Line (Data, Text, Line);
            elsif Text (Cut + 1) = '-' or else Text (Cut + 1) = 'N' then
               Add_Line (Data, Text, Line);
            else
               Add_Line
                 (Data,
                  Text (Text'First .. Cut)
                  & "InvalidInput:"
                  & Text (Cut + 1 .. Text'Last),
                  Line);
            end if;
         end;
         Line := Line + 1;
      end loop;
      Ada.Text_IO.Close (File);
      return Data;
   end Settling_Rows;
   function K_Scale (Want, Rp, Rf : Long_Float) return Long_Float
   is (abs Want * (abs Rp + abs Rf) / abs (Rp - Rf));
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
        Settling_Rows ("tests/data/settling_numbers" & Suffix & ".tsv");
      Sphere   : constant Table :=
        Only
          ("tests/data/fluid_sphere" & Suffix & ".tsv",
           "hadamard_rybczynski_factor",
           Sphere_Head);
      Coeff    : constant Table :=
        Only
          ("tests/data/fluid_sphere" & Suffix & ".tsv",
           "hadamard_rybczynski_drag_coefficient",
           Sphere_Head);
      Speed    : constant Table :=
        Only
          ("tests/data/fluid_sphere" & Suffix & ".tsv",
           "hadamard_rybczynski_terminal_velocity",
           Velocity_Head,
           Add_Error => True);
      Main     : constant Table :=
        Read ("tests/fixtures/values" & Suffix & ".tsv");
      Data     : Table;
      function A (Item : Row; Name : String) return Real
      is (F64 (Number (Field (Data, Item, Name), Item.Line)));
      function Diameter (Item : Row) return Result
      is (Num.Dimensionless_Diameter
            (A (Item, "a1"),
             A (Item, "a2"),
             A (Item, "a3"),
             A (Item, "a4"),
             A (Item, "a5")));
      function Velocity (Item : Row) return Result
      is (Num.Dimensionless_Velocity
            (A (Item, "a1"),
             A (Item, "a2"),
             A (Item, "a3"),
             A (Item, "a4"),
             A (Item, "a5")));
      function Ferguson (Item : Row) return Result
      is (Num.Ferguson_Church_Dimensionless_Velocity
            (A (Item, "a1"), A (Item, "a2"), A (Item, "a3")));
      function Factor (Item : Row) return Result
      is (Drag.Hadamard_Rybczynski_Factor (A (Item, "a1")));
      function Ergun (Item : Row) return Result
      is (Bed.Ergun_Superficial_Velocity
            (A (Item, "a1"),
             A (Item, "a2"),
             A (Item, "a3"),
             A (Item, "a4"),
             A (Item, "a5")));
      function Stokes (Item : Row) return Result
      is (Num.Stokes_Number
            (A (Item, "a1"),
             A (Item, "a2"),
             A (Item, "a3"),
             A (Item, "a4"),
             A (Item, "a5")));
      function Gradient_Ergun (Item : Row) return Result
      is (Bed.Ergun_Pressure_Gradient
            (A (Item, "a1"),
             A (Item, "a2"),
             A (Item, "a3"),
             A (Item, "a4"),
             A (Item, "a5")));
      function Gradient_Kta (Item : Row) return Result
      is (Bed.Kta_Pressure_Gradient
            (A (Item, "a1"),
             A (Item, "a2"),
             A (Item, "a3"),
             A (Item, "a4"),
             A (Item, "a5")));
      function Gradient_Kozeny (Item : Row) return Result
      is (Bed.Kozeny_Carman_Pressure_Gradient
            (A (Item, "a1"),
             A (Item, "a2"),
             A (Item, "a3"),
             A (Item, "a4"),
             A (Item, "a5")));
      function Sphere_Drag (Item : Row) return Result
      is (Drag.Hadamard_Rybczynski_Drag_Coefficient
            (A (Item, "a1"), A (Item, "a2")));
      function Sphere_Speed (Item : Row) return Result
      is (Drag.Hadamard_Rybczynski_Terminal_Velocity
            (A (Item, "a1"),
             A (Item, "a2"),
             A (Item, "a3"),
             A (Item, "a4"),
             A (Item, "a5"),
             A (Item, "a6")));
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
      --  The terminal rows use the density-rounding scale of the Rust test.
      procedure Terminal_Rows;
      procedure Terminal_Rows is
      begin
         Data := Speed;
         for Item of Data.Rows loop
            declare
               Got   : constant Result := Sphere_Speed (Item);
               Want  : constant Long_Float :=
                 Number (Field (Data, Item, "o"), Item.Line);
               Rp    : constant Long_Float :=
                 Number (Field (Data, Item, "a2"), Item.Line);
               Rf    : constant Long_Float :=
                 Number (Field (Data, Item, "a3"), Item.Line);
               Ratio : constant Long_Float := K_Scale (Want, Rp, Rf);
               Bound : constant Long_Float :=
                 Number (Field (Data, Item, "k"), Item.Line)
                 * Long_Float (Real'Epsilon)
                 * (abs Want + Ratio);
            begin
               Assert
                 (Got.Success
                  and then abs (Long_Float (Got.Value) - Want) <= Bound,
                  "hadamard_rybczynski_terminal_velocity row"
                  & Item.Line'Image);
            end;
         end loop;
      end Terminal_Rows;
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
         Replayed (Settling, "dimensionless_diameter", Diameter'Access, 39);
         Replayed (Settling, "dimensionless_velocity", Velocity'Access, 39);
         Replayed
           (Settling,
            "ferguson_church_dimensionless_velocity",
            Ferguson'Access,
            28);
         Replayed (Sphere, "hadamard_rybczynski_factor", Factor'Access, 6);
         Replayed (Main, "ergun_superficial_velocity", Ergun'Access, 169);
         Replayed (Settling, "stokes_number", Stokes'Access, 37);
         Replayed
           (Main, "ergun_pressure_gradient", Gradient_Ergun'Access, 169);
         Replayed (Main, "kta_pressure_gradient", Gradient_Kta'Access, 169);
         Replayed
           (Main,
            "kozeny_carman_pressure_gradient",
            Gradient_Kozeny'Access,
            168);
         Replayed
           (Coeff,
            "hadamard_rybczynski_drag_coefficient",
            Sphere_Drag'Access,
            26);
         Terminal_Rows;
         --  Given one invalid input each, then the argument is named.
         Bad
           (Num.Dimensionless_Diameter (Zero, One, One, One, One), "diameter");
         Bad
           (Num.Dimensionless_Velocity (Nan, One, One, One, One), "velocity");
         Bad
           (Num.Ferguson_Church_Dimensionless_Velocity (-One, One, One),
            "d_star");
         Bad (Drag.Hadamard_Rybczynski_Factor (-One), "viscosity_ratio");
         Bad
           (Bed.Ergun_Superficial_Velocity (One, One, One, One, One),
            "voidage");
         Bad (Num.Stokes_Number (One, Zero, One, One, One), "diameter");
         Bad
           (Bed.Ergun_Pressure_Gradient (One, One, One, One, One), "voidage");
         Bad
           (Bed.Kta_Pressure_Gradient (One, Half, -One, One, One), "velocity");
         Bad
           (Bed.Kozeny_Carman_Pressure_Gradient (Zero, Half, One, One, One),
            "diameter");
         Bad
           (Drag.Hadamard_Rybczynski_Drag_Coefficient (Half, -One),
            "viscosity_ratio");
         Bad
           (Drag.Hadamard_Rybczynski_Terminal_Velocity
              (One, One, One, One, -One, One),
            "mu_particle");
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
