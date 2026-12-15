with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Ricemath_Fluid_Particles;

--  Numeric parsing and replay use IEEE floating point values.

package Fixture_Support
  with SPARK_Mode => Off
is
   package Strings is new Ada.Containers.Indefinite_Vectors (Positive, String);
   type Row is record
      Fields : Strings.Vector;
      Line   : Positive;
   end record;
   package Row_Lists is new Ada.Containers.Vectors (Positive, Row);
   type Table is record
      Columns : Strings.Vector;
      Rows    : Row_Lists.Vector;
   end record;
   procedure Add_Line (Data : in out Table; Text : String; Line : Positive);
   function Read (Path : String) return Table;
   function Column (Data : Table; Name : String) return Positive;
   function Field (Data : Table; Item : Row; Name : String) return String;
   function Number (Text : String; Line : Positive) return Long_Float;
   generic
      type Real is digits <>;
      with package N is new Ricemath_Fluid_Particles.Numerics (Real);
   package Replays is
      type Report is record
         Rows, Failures : Natural := 0;
      end record;
      --  O: |y-o| <= k*eps*scale. X adds |x-o| to the bound.
      --  P permits a reverse step <= twice the larger adjacent bound.
      function Run
        (Data     : Table;
         Name     : String;
         Evaluate : not null access function (Item : Row) return N.Result)
         return Report;
   end Replays;
end Fixture_Support;
