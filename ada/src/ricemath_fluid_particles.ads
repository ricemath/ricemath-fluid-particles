--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

package Ricemath_Fluid_Particles
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";

   type Error_Kind is (Invalid_Input, Out_Of_Range, No_Value, No_Convergence);

   --  Length discriminants preserve the full text without heap allocation.
   type Error
     (Kind          : Error_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Invalid_Input | Out_Of_Range =>
            Name : String (1 .. Name_Length);

         when No_Value | No_Convergence =>
            null;
      end case;
   end record;

   --  Reserve room for the prefix, separator, and both detail fields.
   function Display (Item : Error) return String
   with
     Pre =>
       Item.Reason_Length <= Natural'Last - 32
       and then Item.Name_Length <= Natural'Last - 32 - Item.Reason_Length;
end Ricemath_Fluid_Particles;
