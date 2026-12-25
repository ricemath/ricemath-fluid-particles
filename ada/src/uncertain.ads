with Ricemath_Fluid_Particles;

--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Optional uncertainty types and the shared propagation core.

generic
   type Real is digits <>;
   with package N is new Ricemath_Fluid_Particles.Numerics (Real);
package Uncertain with SPARK_Mode => Off is
   use N;
   Max_Inputs        : constant := 8;
   --  A number with its standard deviation, in the unit of the input.
   --  A zero Std_Dev marks an exact input.
   type Measured is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;
   type Note_Kind is (No_Note, Near_Limit, Unavailable_Note);
   type Real_Array is array (Positive range <>) of Real;
   type Correlation is array (Positive range <>, Positive range <>) of Real;
   type Limit_Pair is record
      Low  : Real;
      High : Real;
   end record;
   type Limit_Array is array (Positive range <>) of Limit_Pair;
   Unavailable_Value : exception;
   --  The result of a measured call: value, deviation, gradient and Note.
   type Measured_Out is record
      Available  : Boolean := True;
      Raw_Value  : Real := 0.0;
      Raw_Dev    : Real := 0.0;
      Count      : Natural := 0;
      Gradient   : Real_Array (1 .. Max_Inputs) := [others => 0.0];
      Note       : Note_Kind := No_Note;
      Note_Input : Natural := 0;
      Note_Name  : String (1 .. 8) := [others => ' '];
      Note_Len   : Natural := 0;
   end record;
   --  Reading an unavailable value raises Unavailable_Value.
   function Value (Item : Measured_Out) return Real;
   function Std_Dev (Item : Measured_Out) return Real;
   function Note_Text (Item : Measured_Out) return String;
   --  Value +/- deviation, then the note text when there is one.
   function Image (Item : Measured_Out) return String;
   type Measured_Result
     (Success       : Boolean;
      Name_Length   : Natural;
      Reason_Length : Natural;
      Kind          : Ricemath_Fluid_Particles.Error_Kind)
   is record
      case Success is
         when True =>
            Output : Measured_Out;

         when False =>
            Problem :
              Ricemath_Fluid_Particles.Error
                (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   --  Variance sum g_i g_j r_ij s_i s_j; identity correlation when absent.
   --  Names lists the input names, separated by commas.
   --  Limits are the plain ranges: a two deviation interval that leaves one
   --  gives near_limit. Plain is the plain result; its errors are kept.
   function Propagate
     (Plain    : Result;
      Values   : Real_Array;
      Devs     : Real_Array;
      Gradient : Real_Array;
      Limits   : Limit_Array;
      Names    : String;
      Corr     : Correlation) return Measured_Result;
   function Propagate
     (Plain    : Result;
      Values   : Real_Array;
      Devs     : Real_Array;
      Gradient : Real_Array;
      Limits   : Limit_Array;
      Names    : String) return Measured_Result;
   --  Numeric gradient: Plain maps the input values to the plain result. The
   --  gradient is a central difference with a one-sided step at a domain edge.
   --  No input limits are known here, so no near_limit note is set.
   generic
      with function Plain (X : Real_Array) return Result;
   function Propagate_Numeric
     (Values : Real_Array; Devs : Real_Array; Names : String)
      return Measured_Result;
   --  Seam rule. U is the largest propagated deviation over the nearby sides,
   --  S the output step. S <= 0.01 U gives near_limit, deviation U + S and the
   --  gradient scaled to match; a larger step makes the output unavailable.
   procedure Apply_Seam
     (Item  : in out Measured_Out;
      U, S  : Real;
      Input : Positive;
      Name  : String);
end Uncertain;
