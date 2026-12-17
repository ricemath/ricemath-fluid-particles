with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;         use AUnit.Assertions;
with Drag_Basic;
with Fixture_Support;          use Fixture_Support;
with Fluid_Particle;
with Non_Newtonian;
with Particle_Motion;
with Random_Bed;
with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;

--  Replays tests/data/x34.tsv with the tolerances of tests/x34.rs.

package body X34_Tests is
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
      Tolerance, Path_Tolerance : Long_Float;
   package Check is
      procedure Run;
   end Check;

   package body Check is
      use N;
      package Nn is new Non_Newtonian (Real, N);
      package Fp is new Fluid_Particle (Real, N);
      package Rb is new Random_Bed (Real, N);
      package Pm is new Particle_Motion (Real, N);
      package Drag is new Drag_Basic (Real, N);
      use type Pm.State;

      type Args is array (Natural range <>) of Real;

      function Scalar (Name : String; A : Args) return Result;
      function Scalar (Name : String; A : Args) return Result is
         function X (I : Natural) return Real
         is (A (A'First + I));
      begin
         if Name = "re_pl" then
            return
              Nn.Power_Law_Particle_Reynolds_Number
                (X (0), X (1), X (2), X (3), X (4));
         elsif Name = "cd_amu" then
            return Nn.Power_Law_Drag_Coefficient_Amu (X (0), X (1));
         elsif Name = "cd_kmy" then
            return Nn.Power_Law_Drag_Coefficient_Kmy (X (0), X (1));
         elsif Name = "vt_amu" then
            return
              Nn.Power_Law_Terminal_Velocity_Amu
                (X (0), X (1), X (2), X (3), X (4), X (5));
         elsif Name = "vt_kmy" then
            return
              Nn.Power_Law_Terminal_Velocity_Kmy
                (X (0), X (1), X (2), X (3), X (4), X (5));
         elsif Name = "yield" then
            return Nn.Gravity_Yield_Number (X (0), X (1), X (2), X (3), X (4));
         elsif Name = "eotvos" then
            return Fp.Eotvos_Number (X (0), X (1), X (2), X (3), X (4));
         elsif Name = "morton" then
            return Fp.Morton_Number (X (0), X (1), X (2), X (3), X (4));
         elsif Name = "mendelson" then
            return Fp.Mendelson_Bubble_Velocity (X (0), X (1), X (2), X (3));
         elsif Name = "davies_taylor" then
            return Fp.Davies_Taylor_Bubble_Velocity (X (0), X (1));
         elsif Name = "tom_clean" then
            return Fp.Bubble_Drag_Coefficient_Tomiyama_Clean (X (0), X (1));
         elsif Name = "tom_dirty" then
            return
              Fp.Bubble_Drag_Coefficient_Tomiyama_Contaminated (X (0), X (1));
         elsif Name = "ishii_zuber" then
            return Fp.Distorted_Drag_Coefficient_Ishii_Zuber (X (0));
         elsif Name = "grace" then
            return
              Fp.Grace_Terminal_Velocity
                (X (0), X (1), X (2), X (3), X (4), X (5));
         elsif Name = "jeschar" then
            return Rb.Random_Bed_Voidage_Jeschar (X (0));
         elsif Name = "dixon" then
            return Rb.Random_Bed_Voidage_Dixon (X (0));
         elsif Name = "basset" then
            declare
               W : Pm.Samples (0 .. A'Length - 5);
            begin
               for I in W'Range loop
                  W (I) := X (I + 4);
               end loop;
               return Pm.Basset_History_Force (W, X (0), X (1), X (2), X (3));
            end;
         end if;
         return Failure (No_Value, "", "unknown row " & Name);
      end Scalar;

      procedure Close (Got : Real; Want, Bound : Long_Float; Line : String);
      procedure Close (Got : Real; Want, Bound : Long_Float; Line : String) is
      begin
         Assert
           (abs (Long_Float (Got) - Want)
            <= Bound * Long_Float'Max (abs Want, 1.0E-12),
            Line & ": got" & Got'Image);
      end Close;

      --  Recursion: one call per comma of a short fixture line.
      function Parse (Text : String; Line : Positive) return Args;
      --  Recursion: one call per comma of a short fixture line.
      function Parse (Text : String; Line : Positive) return Args is
         Comma : constant Natural := Ada.Strings.Fixed.Index (Text, ",");
      begin
         if Comma = 0 then
            return [F64 (Number (Text, Line))];
         end if;
         return
           F64 (Number (Text (Text'First .. Comma - 1), Line))
           & Parse (Text (Comma + 1 .. Text'Last), Line);
      end Parse;

      procedure Path (A : Args; Wants, Line : String; Row : Positive);
      procedure Path (A : Args; Wants, Line : String; Row : Positive) is
         function X (I : Natural) return Real
         is (A (A'First + I));
         Sphere : constant Pm.Sphere_In_Fluid :=
           (X (0), X (1), X (2), X (3), X (4), [X (5), X (6)]);
         Dt     : constant Real := X (7) / F64 (2000.0);
         Now    : Pm.State := [others => Zero];
         First  : Positive := Wants'First;
      begin
         for Step in 1 .. 2000 loop
            declare
               Got : constant Pm.Step_Result :=
                 Pm.Particle_Trajectory_Step
                   (Now,
                    Sphere,
                    Dt,
                    Drag.Schiller_Naumann_Drag_Coefficient'Access);
            begin
               Assert (Got.Success, Line & ": step" & Step'Image);
               Now := Got.Next;
            end;
         end loop;
         for Part of Now loop
            declare
               Tab  : constant Natural :=
                 Ada.Strings.Fixed.Index
                   (Wants, [1 => ASCII.HT], From => First);
               Last : constant Natural :=
                 (if Tab = 0 then Wants'Last else Tab - 1);
            begin
               Close
                 (Part,
                  Number (Wants (First .. Last), Row),
                  Path_Tolerance,
                  Line);
               First := Last + 2;
            end;
         end loop;
      end Path;

      procedure Replay;
      procedure Replay is
         File        : Ada.Text_IO.File_Type;
         Rows, Count : Natural := 0;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/x34.tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line  : constant String := Ada.Text_IO.Get_Line (File);
               Tab_1 : constant Natural :=
                 Ada.Strings.Fixed.Index (Line, [1 => ASCII.HT]);
            begin
               Rows := Rows + 1;
               if Line (Line'First) /= '#' then
                  declare
                     Tab_2 : constant Natural :=
                       Ada.Strings.Fixed.Index
                         (Line, [1 => ASCII.HT], From => Tab_1 + 1);
                     Name  : constant String := Line (Line'First .. Tab_1 - 1);
                     A     : constant Args :=
                       Parse (Line (Tab_1 + 1 .. Tab_2 - 1), Rows);
                     Rest  : constant String := Line (Tab_2 + 1 .. Line'Last);
                  begin
                     if Name = "path" then
                        Path (A, Rest, Line, Rows);
                     else
                        declare
                           Got : constant Result := Scalar (Name, A);
                        begin
                           Assert (Got.Success, Line);
                           Close
                             (Got.Value, Number (Rest, Rows), Tolerance, Line);
                        end;
                     end if;
                     Count := Count + 1;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Count = 85, "row count" & Count'Image);
      end Replay;

      procedure Bad (Name : String; A : Args; Argument : String);
      procedure Bad (Name : String; A : Args; Argument : String) is
         Got : constant Result := Scalar (Name, A);
      begin
         Assert
           (not Got.Success
            and then Got.Kind in Invalid_Input | Out_Of_Range
            and then Got.Problem.Name = Argument,
            Name & " " & Argument);
      end Bad;

      procedure Run is
         function F (X : Long_Float) return Real
         is (F64 (X));
         Still : constant Pm.Sphere_In_Fluid :=
           (F (0.001),
            F (1000.0),
            F (1000.0),
            F (0.001),
            F (9.81),
            [Zero, Zero]);
         Rest  : constant Pm.Step_Result :=
           Pm.Particle_Trajectory_Step
             ([others => Zero],
              Still,
              F (0.1),
              Drag.Schiller_Naumann_Drag_Coefficient'Access);
         Bad_D : constant Pm.Step_Result :=
           Pm.Particle_Trajectory_Step
             ([others => Zero],
              Still,
              Zero,
              Drag.Stokes_Drag_Coefficient'Access);
      begin
         Replay;
         Bad ("cd_amu", [F (1.5), F (0.5)], "re");
         Bad ("cd_kmy", [F (0.5), F (1.5)], "flow_index");
         Bad ("cd_amu", [F (0.5), F (0.05)], "flow_index");
         Bad
           ("vt_amu",
            [F (0.1), F (2500.0), F (1000.0), One, One, F (9.81)],
            "diameter");
         Bad
           ("vt_kmy",
            [F (0.001), F (900.0), F (1000.0), One, Half, F (9.81)],
            "rho_particle");
         Bad ("jeschar", [F (0.6)], "diameter_ratio");
         Bad ("dixon", [Zero], "diameter_ratio");
         Bad ("tom_clean", [One, -One], "eotvos");
         Bad
           ("grace",
            [F (0.05), F (1.2), F (998.0), F (0.001), F (0.072), F (9.81)],
            "diameter");
         Bad
           ("basset",
            [F (0.01), F (0.001), F (1000.0), F (0.001), One],
            "relative_velocity");
         Bad
           ("basset",
            [F (0.01), F (0.001), F (1000.0), F (0.001), One, Nan],
            "relative_velocity");
         Assert
           (Rest.Success and then Rest.Next = [0.0, 0.0, 0.0, 0.0],
            "neutral particle stays at rest");
         Assert
           (not Bad_D.Success and then Bad_D.Kind = Invalid_Input,
            "step needs a positive dt");
      end Run;
   end Check;

   package Single_Check is new Check (Float, Single, 3.0E-5, 2.0E-3);
   package Double_Check is new Check (Long_Float, Double, 1.0E-13, 1.0E-8);

   procedure Replay_And_Errors (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Single_Check.Run;
      Double_Check.Run;
   end Replay_And_Errors;
end X34_Tests;
