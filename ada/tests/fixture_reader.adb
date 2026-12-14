--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
with Ada.Characters.Handling;
with Ada.Strings.Unbounded;
with Ada.Text_IO;

package body Fixture_Reader
  with SPARK_Mode => On
is
   function Split (Text : String) return Fields;
   function Split (Text : String) return Fields is
      Result : Fields;
      First  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = ASCII.HT then
            Result.Append ("" & Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append ("" & Text (First .. Text'Last));
      return Result;
   end Split;

   procedure Add_Line (Data : in out Table; Text : String; Line : Positive);
   procedure Add_Line (Data : in out Table; Text : String; Line : Positive) is
      use type Ada.Containers.Count_Type;
   begin
      if Text'Length > 0 and then Text (Text'First) = '#' then
         return;
      end if;
      declare
         Row : constant Fields := Split (Text);
      begin
         if Data.Columns.Is_Empty then
            Data.Columns := Row;
         elsif Row.Length /= Data.Columns.Length then
            raise Fixture_Error
              with "fixture line" & Line'Image & ": wrong field count";
         else
            Data.Rows.Append (Row);
         end if;
      end;
   end Add_Line;

   function Parse (Text : String) return Table is
      Data  : Table;
      First : Positive := Text'First;
      Line  : Positive := 1;
      procedure Consume (Last : Integer);
      procedure Consume (Last : Integer) is
         Stop : Integer := Last;
      begin
         if Stop >= First and then Text (Stop) = ASCII.CR then
            Stop := Stop - 1;
         end if;
         Add_Line (Data, Text (First .. Stop), Line);
      end Consume;
   begin
      for I in Text'Range loop
         if Text (I) = ASCII.LF then
            Consume (I - 1);
            First := I + 1;
            Line := Line + 1;
         end if;
      end loop;
      if First <= Text'Last then
         Consume (Text'Last);
      end if;
      if Data.Columns.Is_Empty then
         raise Fixture_Error with "fixture line" & Line'Image & ": no header";
      end if;
      return Data;
   end Parse;

   function Read (Path : String) return Table is
      use Ada.Strings.Unbounded;
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File));
         Append (Text, ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (To_String (Text));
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
         if Data.Columns (I) = Name then
            return I;
         end if;
      end loop;
      raise Fixture_Error with "fixture: no column " & Name;
   end Column;

   function Field (Data : Table; Row : Fields; Name : String) return String is
   begin
      return Row (Column (Data, Name));
   end Field;

   --  Decimal conversion is test arithmetic outside the SPARK proof subset.
   function Number (Text : String) return Optional_Number
   with SPARK_Mode => Off
   is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      if Text = "-" then
         return (False, Finite, 0.0);
      elsif Lower = "nan" then
         return (True, Not_A_Number, 0.0);
      elsif Lower = "inf" or Lower = "+inf" then
         return (True, Positive_Infinity, 0.0);
      elsif Lower = "-inf" then
         return (True, Negative_Infinity, 0.0);
      else
         return (True, Finite, Long_Float'Value (Text));
      end if;
   exception
      when Constraint_Error =>
         raise Fixture_Error with "fixture: bad number " & Text;
   end Number;
end Fixture_Reader;
