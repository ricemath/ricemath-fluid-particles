with Ada.Characters.Handling;
with Drag_Simple;
with Fluidization;
with Fixture_Support;          use Fixture_Support;
with AUnit.Assertions;         use AUnit.Assertions;
with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;

package body Simple_Tests is
   type Drag_Fit is
     (Cheng,
      Khan_Richardson,
      Swamee_Ojha,
      Rouse,
      Engelund_Hansen,
      Graf,
      Mikhailov_Freire);
   type Bed_Fit is
     (Wen_Yu, Chitester, Grace, Richardson, Saxena_Vogel, Babu, Thonglimp);
   Drag_Rows  : constant array (Drag_Fit) of Natural :=
     [33, 31, 32, 33, 20, 20, 20];
   Bed_Rows   : constant array (Bed_Fit) of Natural :=
     [15, 15, 15, 12, 12, 12, 12];
   Ergun_Rows : constant := 118;
   H          : constant Character := ASCII.HT;
   Header     : constant String :=
     "function" & H & "a1" & H & "error" & H & "o" & H & "k" & H & "x";
   generic
      type Real is digits <>;
      with package N is new Numerics (Real);
      Suffix : String;
   package Check is
      procedure Run;
   end Check;
   package body Check is
      use N;
      package Drag is new Drag_Simple (Real, N);
      package Bed is new Fluidization (Real, N);
      package Replay is new Replays (Real, N);
      type Callback is access function (X : Real) return Result;
      Drag_Call : constant array (Drag_Fit) of Callback :=
        [Drag.Cheng_Drag_Coefficient'Access,
         Drag.Khan_Richardson_Drag_Coefficient'Access,
         Drag.Swamee_Ojha_Drag_Coefficient'Access,
         Drag.Rouse_Drag_Coefficient'Access,
         Drag.Engelund_Hansen_Drag_Coefficient'Access,
         Drag.Graf_Drag_Coefficient'Access,
         Drag.Mikhailov_Freire_Drag_Coefficient'Access];
      Bed_Call  : constant array (Bed_Fit) of Callback :=
        [Bed.Wen_Yu_Minimum_Fluidization_Reynolds'Access,
         Bed.Chitester_Minimum_Fluidization_Reynolds'Access,
         Bed.Grace_Minimum_Fluidization_Reynolds'Access,
         Bed.Richardson_Minimum_Fluidization_Reynolds'Access,
         Bed.Saxena_Vogel_Minimum_Fluidization_Reynolds'Access,
         Bed.Babu_Minimum_Fluidization_Reynolds'Access,
         Bed.Thonglimp_Minimum_Fluidization_Reynolds'Access];
      Main      : constant Table :=
        Read ("tests/fixtures/values" & Suffix & ".tsv");
      More_Drag : constant Table :=
        Read ("tests/data/drag_more_simple" & Suffix & ".tsv", Header);
      More_Bed  : constant Table :=
        Read ("tests/data/fluidization_more" & Suffix & ".tsv", Header);
      Data      : Table;
      Active    : Callback;
      function Arg (Item : Row; Name : String) return Real
      is (F64 (Number (Field (Data, Item, Name), Item.Line)));
      function One_Arg (Item : Row) return Result
      is (Active (Arg (Item, "a1")));
      function Ergun (Item : Row) return Result
      is (Bed.Ergun_Minimum_Fluidization_Reynolds
            (Arg (Item, "a1"), Arg (Item, "a2"), Arg (Item, "a3")));
      function Lower (S : String) return String
      is (Ada.Characters.Handling.To_Lower (S));
      procedure Expect (Got : Result; Kind : Error_Kind; Name, Msg : String);
      procedure Expect (Got : Result; Kind : Error_Kind; Name, Msg : String) is
      begin
         Assert (not Got.Success and then Got.Kind = Kind, Msg & " kind");
         if Kind in Invalid_Input | Out_Of_Range then
            Assert (Got.Problem.Name = Name, Msg & " name");
         end if;
      end Expect;
      procedure Rows
        (Name : String; Source : Table; Want : Natural; Call : Callback);
      procedure Rows
        (Name : String; Source : Table; Want : Natural; Call : Callback)
      is
         R : Replay.Report;
      begin
         Data := Source;
         Active := Call;
         R := Replay.Run (Data, Name, One_Arg'Access);
         Assert
           (R.Rows = Want and then R.Failures = 0,
            Name & " replay" & R.Rows'Image & R.Failures'Image);
      end Rows;
      procedure Replays_And_Errors;
      procedure Replays_And_Errors is
         R : Replay.Report;
      begin
         --  Given generated rows, when replayed, then values and errors match.
         for F in Drag_Fit'Range loop
            Rows
              (Lower (F'Image) & "_drag_coefficient",
               (if F in Cheng .. Rouse then Main else More_Drag),
               Drag_Rows (F),
               Drag_Call (F));
         end loop;
         for F in Bed_Fit loop
            Rows
              (Lower (F'Image) & "_minimum_fluidization_reynolds",
               (if F in Wen_Yu .. Grace then Main else More_Bed),
               Bed_Rows (F),
               Bed_Call (F));
         end loop;
         Data := Main;
         R :=
           Replay.Run
             (Data, "ergun_minimum_fluidization_reynolds", Ergun'Access);
         Assert
           (R.Rows = Ergun_Rows and then R.Failures = 0,
            "ergun replay" & R.Rows'Image & R.Failures'Image);
         --  Given Re not positive, above range or NaN, the error is named.
         for F in Drag_Fit'Range loop
            Expect (Drag_Call (F) (Zero), Invalid_Input, "re", F'Image);
            Expect (Drag_Call (F) (-One), Invalid_Input, "re", F'Image);
            Expect (Drag_Call (F) (F64 (1.0e7)), Out_Of_Range, "re", F'Image);
            Expect (Drag_Call (F) (Nan), Invalid_Input, "re", F'Image);
         end loop;
      end Replays_And_Errors;
      procedure Run is
         P : Real;
      begin
         Replays_And_Errors;
         --  Given small Re, Cheng, Swamee-Ojha and Rouse tend to 24/Re.
         P := F64 (1.0e-6);
         for F in Drag_Fit range Cheng .. Rouse loop
            if F /= Khan_Richardson then
               Assert
                 (abs (Drag_Call (F) (P).Value / (F64 (24.0) / P) - One)
                  <= F64 (0.05),
                  F'Image & " Stokes limit");
            end if;
         end loop;
         --  Given invalid Ar or shape, then validation precedes arithmetic.
         Expect
           (Bed.Wen_Yu_Minimum_Fluidization_Reynolds (-One),
            Invalid_Input,
            "ar",
            "wen yu");
         Expect
           (Bed.Ergun_Minimum_Fluidization_Reynolds
              (One, F64 (0.45), F64 (1.5)),
            Invalid_Input,
            "sphericity",
            "ergun sphericity");
         Expect
           (Bed.Ergun_Minimum_Fluidization_Reynolds (Zero, Zero, F64 (1.5)),
            Invalid_Input,
            "voidage",
            "ergun order");
         Expect
           (Bed.Ergun_Minimum_Fluidization_Reynolds (-One, Nan, F64 (1.5)),
            Invalid_Input,
            "ar",
            "ergun ar first");
         Assert
           (Bed.Wen_Yu_Minimum_Fluidization_Reynolds (Zero).Value = Zero,
            "zero Ar");
         Expect
           (Bed.Wen_Yu_Voidage_Inertial (F64 (0.05)),
            Out_Of_Range,
            "sphericity",
            "inertial range");
         Expect
           (Bed.Wen_Yu_Voidage_Viscous (F64 (1.5)),
            Invalid_Input,
            "sphericity",
            "viscous");
         Expect
           (Bed.Fluidized_Bed_Pressure_Drop
              (One, F64 (0.5), F64 (1000.0), F64 (1000.0), F64 (9.8)),
            Invalid_Input,
            "rho_particle",
            "density order");
         Expect
           (Bed.Bed_Height_At_Voidage (One, F64 (0.4), One),
            Invalid_Input,
            "voidage",
            "bed height");
         Assert
           (abs (Bed.Bed_Height_At_Voidage (One, F64 (0.4), F64 (0.6)).Value
                 - F64 (1.5))
            <= F64 (8.0) * Epsilon,
            "bed height value");
         Assert
           (abs (Bed.Fluidized_Bed_Pressure_Drop
                   (Two, F64 (0.5), F64 (2000.0), F64 (1000.0), F64 (10.0))
                   .Value
                 - F64 (10000.0))
            <= F64 (1.0e-3),
            "pressure drop value");
         P := Bed.Wen_Yu_Voidage_Inertial (F64 (0.9)).Value;
         Assert (P > Zero and then P < One, "inertial voidage");
         P := Bed.Wen_Yu_Voidage_Viscous (F64 (0.9)).Value;
         Assert (P > Zero and then P < One, "viscous voidage");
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
end Simple_Tests;
