with Ada.Characters.Handling;
with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Hash;
with Ada.Text_IO;

package body Fixture_Support is
   function Split (Text : String) return Strings.Vector;
   procedure Add_Line (Data : in out Table; Text : String; Line : Positive);
   function Split (Text : String) return Strings.Vector is
      Result : Strings.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = ASCII.HT then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Split;
   procedure Add_Line (Data : in out Table; Text : String; Line : Positive) is
      use type Ada.Containers.Count_Type;
   begin
      if Text'Length > 0 and then Text (Text'First) = '#' then
         return;
      end if;
      declare
         Fields : constant Strings.Vector := Split (Text);
      begin
         if Data.Columns.Is_Empty then
            Data.Columns := Fields;
         elsif Fields.Length /= Data.Columns.Length then
            raise Constraint_Error
              with
                "fixture line" & Positive'Image (Line) & ": wrong field count";
         else
            Data.Rows.Append (Row'(Fields, Line));
         end if;
      end;
   end Add_Line;
   function Parse (Text : String) return Table is
      Data  : Table;
      Start : Positive := Text'First;
      Line  : Positive := 1;
      Last  : Integer;
   begin
      for I in Text'Range loop
         if Text (I) = ASCII.LF then
            Last := I - 1;
            if Last >= Start and then Text (Last) = ASCII.CR then
               Last := Last - 1;
            end if;
            Add_Line (Data, Text (Start .. Last), Line);
            Start := I + 1;
            Line := Line + 1;
         end if;
      end loop;
      if Start <= Text'Last then
         Last := Text'Last;
         if Text (Last) = ASCII.CR then
            Last := Last - 1;
         end if;
         Add_Line (Data, Text (Start .. Last), Line);
      end if;
      if Data.Columns.Is_Empty then
         raise Constraint_Error with "fixture line 1: no header";
      end if;
      return Data;
   end Parse;
   function Read (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Data : Table;
      Line : Positive := 1;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Text : constant String := Ada.Text_IO.Get_Line (File);
            Last : Integer := Text'Last;
         begin
            if Last > 0 and then Text (Last) = ASCII.CR then
               Last := Last - 1;
            end if;
            Add_Line (Data, Text (Text'First .. Last), Line);
         end;
         Line := Line + 1;
      end loop;
      Ada.Text_IO.Close (File);
      if Data.Columns.Is_Empty then
         raise Constraint_Error with "fixture line 1: no header";
      end if;
      return Data;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;
   function Column (Data : Table; Name : String) return Positive is
   begin
      for I in Data.Columns.First_Index .. Data.Columns.Last_Index loop
         if Data.Columns.Element (I) = Name then
            return I;
         end if;
      end loop;
      raise Constraint_Error with "no fixture column " & Name;
   end Column;
   function Field (Data : Table; Item : Row; Name : String) return String is
   begin
      return Item.Fields.Element (Column (Data, Name));
   end Field;
   function Number (Text : String; Line : Positive) return Long_Float is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
      package N renames Ricemath_Fluid_Particles.Double;
   begin
      if Lower = "nan" then
         return N.Nan;
      elsif Lower = "inf" or else Lower = "+inf" then
         return N.Infinity;
      elsif Lower = "-inf" then
         return -N.Infinity;
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Constraint_Error
           with
             "fixture line" & Positive'Image (Line) & ": bad number " & Text;
   end Number;
   package body Replays is
      type Previous is record
         Value, Bound : Long_Float;
      end record;
      package Groups is new
        Ada.Containers.Indefinite_Hashed_Maps
          (String,
           Previous,
           Ada.Strings.Hash,
           "=");
      function Matches (Want : String; Got : N.Result) return Boolean;
      procedure Check (Stats : in out Report; OK : Boolean);
      procedure Value_Row
        (Data  : Table;
         Item  : Row;
         Y     : Long_Float;
         Stats : in out Report;
         Last  : in out Groups.Map);
      function Get_Args (Data : Table; Item : Row) return Arguments;
      function Matches (Want : String; Got : N.Result) return Boolean is
         use Ricemath_Fluid_Particles;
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
      end Matches;
      procedure Check (Stats : in out Report; OK : Boolean) is
      begin
         if not OK then
            Stats.Failures := Stats.Failures + 1;
         end if;
      end Check;
      procedure Value_Row
        (Data  : Table;
         Item  : Row;
         Y     : Long_Float;
         Stats : in out Report;
         Last  : in out Groups.Map)
      is
         function F (Name : String) return String
         is (Field (Data, Item, Name));
         function Num (Name : String) return Long_Float
         is (Number (F (Name), Item.Line));
         O     : constant Long_Float := Num ("o");
         Unit  : constant Long_Float := Long_Float (N.Epsilon) * Num ("scale");
         Bound : constant Long_Float := Num ("k") * Unit;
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
            Stats.Worst := Long_Float'Max (Stats.Worst, abs (Y - O) / Unit);
         end if;
         Check (Stats, abs (Y - O) <= Bound);
         if F ("x") /= "-" then
            Stats.X_Rows := Stats.X_Rows + 1;
            Check (Stats, abs (Y - Num ("x")) <= Bound + abs (Num ("x") - O));
         end if;
         if Mono /= "up" and then Mono /= "down" then
            return;
         end if;
         if Last.Contains (Key) then
            declare
               P    : constant Previous := Last.Element (Key);
               Step : constant Long_Float :=
                 (if Mono = "up" then P.Value - Y else Y - P.Value);
            begin
               Stats.Mono_Steps := Stats.Mono_Steps + 1;
               Check (Stats, Step <= 2.0 * Long_Float'Max (Bound, P.Bound));
            end;
         end if;
         Last.Include (Key, (Y, Bound));
      end Value_Row;
      function Get_Args (Data : Table; Item : Row) return Arguments is
         Values : Arguments (1 .. 5);
         Count  : Natural := 0;
      begin
         for I in 1 .. 5 loop
            declare
               Name : constant String :=
                 "a" & Character'Val (Character'Pos ('0') + I);
               Text : constant String := Field (Data, Item, Name);
            begin
               if Text /= "-" then
                  Count := Count + 1;
                  Values (Count) := Real (Number (Text, Item.Line));
               end if;
            end;
         end loop;
         return Values (1 .. Count);
      end Get_Args;
      function Run
        (Data     : Table;
         Name     : String;
         Evaluate :
           not null access function
             (Variant : String; Args : Arguments) return N.Result)
         return Report
      is
         Stats : Report;
         Last  : Groups.Map;
      begin
         for Item of Data.Rows loop
            if Field (Data, Item, "function") = Name then
               Stats.Rows := Stats.Rows + 1;
               declare
                  Got  : constant N.Result :=
                    Evaluate
                      (Field (Data, Item, "variant"), Get_Args (Data, Item));
                  Want : constant String := Field (Data, Item, "error");
               begin
                  if Want /= "-" then
                     Stats.Error_Rows := Stats.Error_Rows + 1;
                     Check (Stats, Matches (Want, Got));
                  elsif Got.Success then
                     Value_Row
                       (Data, Item, Long_Float (Got.Value), Stats, Last);
                  else
                     Check (Stats, False);
                  end if;
               end;
            end if;
         end loop;
         Check (Stats, Stats.Rows > 0);
         return Stats;
      end Run;
   end Replays;
end Fixture_Support;
