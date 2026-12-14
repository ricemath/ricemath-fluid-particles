--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
with Ada.Containers.Indefinite_Vectors;

package Fixture_Reader with SPARK_Mode => On is
   package Strings is new Ada.Containers.Indefinite_Vectors (Positive, String);
   subtype Fields is Strings.Vector;
   package Row_Vectors is new Ada.Containers.Indefinite_Vectors
     (Positive, Fields, Strings."=");
   type Table is record
      Columns : Fields;
      Rows    : Row_Vectors.Vector;
   end record;
   Fixture_Error : exception;
   function Parse (Text : String) return Table;
   function Read (Path : String) return Table;
   function Column (Data : Table; Name : String) return Positive;
   function Field (Data : Table; Row : Fields; Name : String) return String;
   type Number_Kind is
     (Finite, Not_A_Number, Positive_Infinity, Negative_Infinity);
   type Optional_Number is record
      Present : Boolean := False;
      Kind    : Number_Kind := Finite;
      Value   : Long_Float := 0.0;
   end record;
   --  Special values use a tag so validity checks do not trap on NaN.
   function Number (Text : String) return Optional_Number
     with SPARK_Mode => Off;
end Fixture_Reader;
