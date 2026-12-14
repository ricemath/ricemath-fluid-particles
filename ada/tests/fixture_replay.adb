--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Hash;

package body Fixture_Replay
  with SPARK_Mode => Off
is
   use Fixture_Reader;
   use Ricemath_Fluid_Particles;
   type Previous is record
      Value, Bound : Long_Float;
   end record;
   package Groups is new
     Ada.Containers.Indefinite_Hashed_Maps
       (String,
        Previous,
        Ada.Strings.Hash,
        "=");

   function Within (Error, Bound : Long_Float) return Boolean is
   begin
      return Error <= Bound;
   end Within;

   function Is_Error (Want : String; Got : N.Result) return Boolean;
   function Is_Error (Want : String; Got : N.Result) return Boolean is
   begin
      if Got.Success then
         return False;
      end if;
      case Got.Kind is
         when Invalid_Input  =>
            return Want = "InvalidInput:" & Got.Problem.Name;

         when Out_Of_Range   =>
            return Want = "OutOfRange:" & Got.Problem.Name;

         when No_Value       =>
            return Want = "NoValue";

         when No_Convergence =>
            return False;
      end case;
   end Is_Error;

   procedure Check (State : in out Report; Good : Boolean);
   procedure Check (State : in out Report; Good : Boolean) is
   begin
      if not Good then
         State.Failures := State.Failures + 1;
      end if;
   end Check;

   procedure Value_Row
     (Data  : Table;
      Row   : Fields;
      Y     : Long_Float;
      State : in out Report;
      Last  : in out Groups.Map);

   procedure Value_Row
     (Data  : Table;
      Row   : Fields;
      Y     : Long_Float;
      State : in out Report;
      Last  : in out Groups.Map)
   is
      function F (Name : String) return String
      is (Field (Data, Row, Name));
      function Num (Name : String) return Long_Float
      is (Number (F (Name)).Value);
      O     : constant Long_Float := Num ("o");
      Unit  : constant Long_Float :=
        Long_Float (Real'Model_Epsilon) * Num ("scale");
      Bound : constant Long_Float := Num ("k") * Unit;
      X     : constant Optional_Number := Number (F ("x"));
      Mono  : constant String := F ("mono");
      Key   : constant String :=
        F ("variant")
        & "|"
        & F ("a2")
        & " "
        & F ("a3")
        & " "
        & F ("a4")
        & " "
        & F ("a5");
   begin
      if Unit > 0.0 then
         State.Worst := Long_Float'Max (State.Worst, abs (Y - O) / Unit);
      end if;
      Check (State, Within (abs (Y - O), Bound));
      if X.Present then
         State.X_Rows := State.X_Rows + 1;
         Check
           (State,
            X.Kind = Finite
            and then Within (abs (Y - X.Value), Bound + abs (X.Value - O)));
      end if;
      if Mono = "up" or Mono = "down" then
         if Last.Contains (Key) then
            declare
               P    : constant Previous := Last (Key);
               Step : constant Long_Float :=
                 (if Mono = "up" then P.Value - Y else Y - P.Value);
            begin
               State.Mono_Steps := State.Mono_Steps + 1;
               Check
                 (State, Within (Step, 2.0 * Long_Float'Max (Bound, P.Bound)));
            end;
         end if;
         Last.Include (Key, (Y, Bound));
      end if;
   end Value_Row;

   function Run
     (Data     : Table;
      Name     : String;
      Evaluate : not null access function (Row : Fields) return N.Result)
      return Report
   is
      State : Report;
      Last  : Groups.Map;
   begin
      for Row of Data.Rows loop
         if Field (Data, Row, "function") = Name then
            State.Rows := State.Rows + 1;
            declare
               Got  : constant N.Result := Evaluate (Row);
               Want : constant String := Field (Data, Row, "error");
            begin
               if Want /= "-" then
                  State.Error_Rows := State.Error_Rows + 1;
                  Check (State, Is_Error (Want, Got));
               elsif Got.Success then
                  Value_Row (Data, Row, Long_Float (Got.Value), State, Last);
               else
                  Check (State, False);
               end if;
            end;
         end if;
      end loop;
      Check (State, State.Rows > 0);
      return State;
   end Run;
end Fixture_Replay;
