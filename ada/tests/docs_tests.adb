with Ada.Characters.Latin_1;
with Ada.Containers.Vectors;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;      use AUnit.Assertions;
with Doc_Example;

package body Docs_Tests is
   package Line_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);
   use Line_Vectors;
   Page   : constant String := "docs/ada.md";
   Fence  : constant String := "```";
   Source : constant String := "ada/examples/doc_example.adb";
   Units  : constant array (1 .. 9) of Unbounded_String :=
     [To_Unbounded_String ("numbers"),
      To_Unbounded_String ("drag_basic"),
      To_Unbounded_String ("drag_curve"),
      To_Unbounded_String ("drag_simple"),
      To_Unbounded_String ("hindered"),
      To_Unbounded_String ("fluidization"),
      To_Unbounded_String ("terminal"),
      To_Unbounded_String ("law"),
      To_Unbounded_String ("transient")];

   function Read_Lines (Path : String) return Vector;
   function Read_Lines (Path : String) return Vector is
      File  : Ada.Text_IO.File_Type;
      Lines : Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Lines.Append (To_Unbounded_String (Ada.Text_IO.Get_Line (File)));
      end loop;
      Ada.Text_IO.Close (File);
      return Lines;
   end Read_Lines;

   function Split (Text : String) return Vector;
   function Split (Text : String) return Vector is
      Lines : Vector;
      First : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Ada.Characters.Latin_1.LF then
            Lines.Append (To_Unbounded_String (Text (First .. I - 1)));
            First := I + 1;
         end if;
      end loop;
      return Lines;
   end Split;

   --  Index of the first line inside the block after the marker line.
   function Block_Start (Doc : Vector; Marker : String) return Positive;
   function Block_Start (Doc : Vector; Marker : String) return Positive is
   begin
      for I in 1 .. Natural (Doc.Length) loop
         if To_String (Doc (I)) = Marker then
            return I + 2;
         end if;
      end loop;
      Assert (False, Page & ": marker missing: " & Marker);
      return 1;
   end Block_Start;

   --  The page block must hold exactly the lines of Expected.
   procedure Compare (Doc, Expected : Vector; Marker : String);
   procedure Compare (Doc, Expected : Vector; Marker : String) is
      Start : constant Positive := Block_Start (Doc, Marker);
   begin
      for I in 1 .. Natural (Expected.Length) loop
         declare
            Number  : constant Natural := Start + I - 1;
            Shown   : constant String := Number'Image;
            --  A named constant avoids a GNAT 14.3 compiler crash.
            Message : constant String :=
              Page
              & " line"
              & Shown
              & " differs from "
              & Marker
              & ": expected "
              & To_String (Expected (I));
         begin
            Assert
              (Number <= Natural (Doc.Length)
               and then Doc (Number) = Expected (I),
               Message);
         end;
      end loop;
      Assert
        (To_String (Doc (Start + Natural (Expected.Length))) = Fence,
         Page & ": block is longer than " & Marker);
   end Compare;

   procedure Check_Names (Doc : Vector);
   procedure Check_Names (Doc : Vector) is
   begin
      for Unit of Units loop
         for Line of Read_Lines ("ada/src/" & To_String (Unit) & ".ads") loop
            declare
               Text  : constant String :=
                 Ada.Strings.Fixed.Trim (To_String (Line), Ada.Strings.Both);
               Last  : Natural := 9;
               Found : Boolean := False;
            begin
               if Text'Length > 9 and then Text (1 .. 9) = "function " then
                  while Last < Text'Last
                    and then (Text (Last + 1)
                              in 'A' .. 'Z' | 'a' .. 'z' | '0' .. '9'
                              or else Text (Last + 1) = '_')
                  loop
                     Last := Last + 1;
                  end loop;
                  for Item of Doc loop
                     Found :=
                       Found
                       or else To_String (Item) = "### " & Text (10 .. Last);
                  end loop;
                  Assert
                    (Found, Page & " has no section for " & Text (10 .. Last));
               end if;
            end;
         end loop;
      end loop;
   end Check_Names;

   procedure Check_Index;
   procedure Check_Index is
      Lines : constant Vector := Read_Lines ("ada/alire.toml");
      Keys  : constant array (1 .. 9) of Unbounded_String :=
        [To_Unbounded_String ("description = "),
         To_Unbounded_String ("long-description = "),
         To_Unbounded_String ("website = "),
         To_Unbounded_String ("authors = "),
         To_Unbounded_String ("maintainers = "),
         To_Unbounded_String ("maintainers-logins = "),
         To_Unbounded_String ("licenses = "),
         To_Unbounded_String ("tags = "),
         To_Unbounded_String ("name = ")];
   begin
      for Key of Keys loop
         declare
            Hit : Boolean := False;
         begin
            for Line of Lines loop
               declare
                  Text : constant String := To_String (Line);
               begin
                  if Text'Length >= Length (Key)
                    and then Text (1 .. Length (Key)) = To_String (Key)
                  then
                     Hit := True;
                     if To_String (Key) = "description = " then
                        Assert
                          (Text'Length - Length (Key) - 2 <= 72,
                           "description is longer than 72 characters");
                     end if;
                  end if;
               end;
            end loop;
            Assert (Hit, "ada/alire.toml has no " & To_String (Key));
         end;
      end loop;
   end Check_Index;

   procedure Page_And_Index (T : in out Test);
   procedure Page_And_Index (T : in out Test) is
      pragma Unreferenced (T);
      Doc : constant Vector := Read_Lines (Page);
   begin
      Check_Names (Doc);
      Compare (Doc, Read_Lines (Source), "<!-- source of " & Source & " -->");
      Compare
        (Doc,
         Split (Doc_Example.Output),
         "<!-- expected output of " & Source & " -->");
      Check_Index;
   end Page_And_Index;
end Docs_Tests;
