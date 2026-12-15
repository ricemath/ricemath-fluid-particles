with Ada.Characters.Handling;
with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Hash;
with Ada.Text_IO;

package body Fixture_Support is
   use Ricemath_Fluid_Particles;
   function Split (Text : String) return Strings.Vector;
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
      Last   : constant Integer :=
        Text'Last
        - Boolean'Pos (Text'Length > 0 and then Text (Text'Last) = ASCII.CR);
      Fields : constant Strings.Vector := Split (Text (Text'First .. Last));
   begin
      if Text'Length > 0 and then Text (Text'First) = '#' then
         return;
      elsif Data.Columns.Is_Empty then
         Data.Columns := Fields;
      elsif Fields.Length /= Data.Columns.Length then
         raise Constraint_Error with "line" & Line'Image & ": wrong columns";
      else
         Data.Rows.Append (Row'(Fields, Line));
      end if;
   end Add_Line;
   function Read (Path : String; Header : String := "") return Table is
      File : Ada.Text_IO.File_Type;
      Data : Table;
      Line : Positive := 1;
   begin
      if Header /= "" then
         Add_Line (Data, Header, 1);
      end if;
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Add_Line (Data, Ada.Text_IO.Get_Line (File), Line);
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
   function Field (Data : Table; Item : Row; Name : String) return String
   is (if not Data.Columns.Contains (Name)
         and then Name in "variant" | "a2" | "a3" | "a4" | "a5" | "mono"
       then "-"
       else
         Item.Fields.Element
           (Positive
              (Data.Columns.Find_Index
                 (if Name = "scale" and then not Data.Columns.Contains (Name)
                  then "o"
                  else Name))));
   function Number (Text : String; Line : Positive) return Long_Float is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
      package N renames Ricemath_Fluid_Particles.Double;
   begin
      return
        (if Lower = "nan"
         then N.Nan
         elsif Lower = "inf" or else Lower = "+inf"
         then N.Infinity
         elsif Lower = "-inf"
         then -N.Infinity
         else Long_Float'Value (Text));
   exception
      when Constraint_Error =>
         raise Constraint_Error with "line" & Line'Image & ": " & Text;
   end Number;
   package body Replays is
      type Previous is array (Positive range 1 .. 2) of Long_Float;
      package Groups is new
        Ada.Containers.Indefinite_Hashed_Maps
          (String,
           Previous,
           Ada.Strings.Hash,
           "=");
      function Matches (Want : String; Got : N.Result) return Boolean
      is (not Got.Success
          and then (case Got.Kind is
                      when Invalid_Input  =>
                        Want = "InvalidInput:" & Got.Problem.Name,
                      when Out_Of_Range   =>
                        Want = "OutOfRange:" & Got.Problem.Name,
                      when No_Value       => Want = "NoValue",
                      when No_Convergence => False));
      procedure Check (Stats : in out Report; OK : Boolean);
      procedure Check (Stats : in out Report; OK : Boolean) is
      begin
         Stats.Failures := Stats.Failures + Boolean'Pos (not OK);
      end Check;
      procedure Value_Row
        (Data  : Table;
         Item  : Row;
         Y     : Long_Float;
         Stats : in out Report;
         Last  : in out Groups.Map);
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
         Head  : constant String := F ("variant") & "|" & F ("a2");
         Tail  : constant String := F ("a3") & " " & F ("a4") & " " & F ("a5");
         Key   : constant String := Head & " " & Tail;
      begin
         Check (Stats, abs (Y - O) <= Bound);
         if F ("x") /= "-" then
            Check (Stats, abs (Y - Num ("x")) <= Bound + abs (Num ("x") - O));
         end if;
         if Mono /= "up" and then Mono /= "down" then
            return;
         end if;
         if Last.Contains (Key) then
            declare
               P    : constant Previous := Last.Element (Key);
               Step : constant Long_Float :=
                 (if Mono = "up" then P (1) - Y else Y - P (1));
            begin
               Check (Stats, Step <= 2.0 * Long_Float'Max (Bound, P (2)));
            end;
         end if;
         Last.Include (Key, [Y, Bound]);
      end Value_Row;
      function Run
        (Data     : Table;
         Name     : String;
         Evaluate : not null access function (Item : Row) return N.Result)
         return Report
      is
         Stats : Report;
         Last  : Groups.Map;
      begin
         for Item of Data.Rows loop
            if Field (Data, Item, "function") = Name then
               Stats.Rows := Stats.Rows + 1;
               declare
                  Want : constant String := Field (Data, Item, "error");
                  Got  : constant N.Result := Evaluate (Item);
               begin
                  if Want /= "-" then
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
