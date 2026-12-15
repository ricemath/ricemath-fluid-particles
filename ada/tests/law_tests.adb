with Law;
with Fixture_Support;          use Fixture_Support;
with AUnit.Assertions;         use AUnit.Assertions;
with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;

package body Law_Tests is
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
      Suffix : String;
   package Check is
      procedure Run;
   end Check;
   package body Check is
      use N;
      package L is new Law (Real, N);
      package Replay is new Replays (Real, N);
      Data : Table;
      Drag : Boolean;
      function Evaluate (Item : Row) return Result;
      function Evaluate (Item : Row) return Result is
         function A (I : Positive) return Real
         is (F64
               (Number
                  (Field (Data, Item, "a" & Character'Val (48 + I)),
                   Item.Line)));
         Law_Item : constant Drag_Law :=
           (Kind => Drag_Kind'Value (Field (Data, Item, "variant")));
      begin
         if Drag then
            return L.Drag_Coefficient (Law_Item, A (1));
         end if;
         return
           L.Settling_Velocity (Law_Item, A (1), A (2), A (3), A (4), A (5));
      end Evaluate;
      --  Keep the sphere-law rows; shape variants (with "/") wait for
      --  the Ada port of drag_shape.
      function Sphere_Rows (Source : Table; Name : String) return Table;
      function Sphere_Rows (Source : Table; Name : String) return Table is
         Part : Table := (Columns => Source.Columns, Rows => <>);
      begin
         for R of Source.Rows loop
            declare
               Variant : constant String := Field (Source, R, "variant");
            begin
               if Field (Source, R, "function") = Name
                 and then (for all C of Variant => C /= '/')
               then
                  Part.Rows.Append (R);
               end if;
            end;
         end loop;
         return Part;
      end Sphere_Rows;
      procedure Run is
         Source : constant Table :=
           Read ("tests/fixtures/values" & Suffix & ".tsv");
      begin
         for Pass in 1 .. 2 loop
            Drag := Pass = 1;
            declare
               Name : constant String :=
                 (if Drag then "drag_coefficient" else "settling_velocity");
               R    : Replay.Report;
            begin
               Data := Sphere_Rows (Source, Name);
               R := Replay.Run (Data, Name, Evaluate'Access);
               Assert
                 (R.Failures = 0 and then R.Rows > 0,
                  Name & R.Rows'Image & R.Failures'Image);
            end;
         end loop;
         Assert (L.Re_Max ((Kind => Oseen)) = F64 (5.0), "Oseen limit");
         Assert
           (L.Re_Max ((Kind => Ganser, Sphericity => Half)) = F64 (1.0e5),
            "Ganser limit");
         Assert
           (L.Drag_Coefficient ((Kind => Stokes), F64 (0.5)).Value
            = F64 (48.0),
            "Stokes 48");
         Assert
           (L.Settling_Velocity
              ((Kind => Stokes),
               F64 (1.0 / 2048.0),
               F64 (2048.0),
               F64 (1024.0),
               F64 (1.0 / 64.0),
               F64 (9.0))
              .Value
            = F64 (1.0 / 128.0),
            "doc example");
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
end Law_Tests;
