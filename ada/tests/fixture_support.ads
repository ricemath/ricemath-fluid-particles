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
   --  Preserve empty TSV fields and skip only lines that start with '#'.
   function Parse (Text : String) return Table;
   function Read (Path : String) return Table;
   function Column (Data : Table; Name : String) return Positive;
   function Field (Data : Table; Item : Row; Name : String) return String;
   --  '-' is absent, not a number. Invalid numbers name their physical line.
   function Number (Text : String; Line : Positive) return Long_Float;
   generic
      type Real is digits <>;
      with package N is new Ricemath_Fluid_Particles.Numerics (Real);
   package Replays is
      type Arguments is array (Positive range <>) of Real;
      type Report is record
         Rows, Error_Rows, X_Rows, Mono_Steps, Failures : Natural := 0;
         Worst                                          : Long_Float := 0.0;
      end record;
      --  Failures count all rejected checks; no matching rows is a failure.
      --  O: |y-o| <= k*eps*scale. X adds |x-o| to the bound.
      --  P permits a reverse step <= twice the larger adjacent bound.
      function Run
        (Data     : Table;
         Name     : String;
         Evaluate :
           not null access function
             (Variant : String; Args : Arguments) return N.Result)
         return Report;
   end Replays;
end Fixture_Support;
