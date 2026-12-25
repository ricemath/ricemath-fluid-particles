with Ricemath_Fluid_Particles; use Ricemath_Fluid_Particles;
with X34_Checks;

package body Random_Bed is
   package C is new X34_Checks (Real, N);
   use C;

   function Ratio_Check (Ratio : Real) return Result
   is (if not Positive_Value ("diameter_ratio", Ratio).Success
       then Positive_Value ("diameter_ratio", Ratio)
       elsif Ratio > Half
       then Failure (Out_Of_Range, "diameter_ratio", "must be at most 0.5")
       else Pass);

   function Random_Bed_Voidage_Jeschar (Diameter_Ratio : Real) return Result is
      Done : constant Result := Ratio_Check (Diameter_Ratio);
   begin
      if not Done.Success then
         return Done;
      end if;
      return Value (F64 (0.375) + F64 (0.34) * Diameter_Ratio);
   end Random_Bed_Voidage_Jeschar;

   function Random_Bed_Voidage_Dixon (Diameter_Ratio : Real) return Result is
      Done : constant Result := Ratio_Check (Diameter_Ratio);
   begin
      if not Done.Success then
         return Done;
      end if;
      return
        Value
          (F64 (0.4)
           + (F64 (0.05) + F64 (0.412) * Diameter_Ratio) * Diameter_Ratio);
   end Random_Bed_Voidage_Dixon;

   function Random_Bed_Voidage_Jeschar
     (Diameter_Ratio : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Random_Bed_Voidage_Jeschar (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Diameter_Ratio.Value], [Diameter_Ratio.Std_Dev], "diameter_ratio");
   end Random_Bed_Voidage_Jeschar;

   function Random_Bed_Voidage_Dixon
     (Diameter_Ratio : U.Measured) return U.Measured_Result
   is
      function Plain (X : U.Real_Array) return Result
      is (Random_Bed_Voidage_Dixon (X (1)));
      function Run is new U.Propagate_Numeric (Plain);
   begin
      return
        Run
          ([Diameter_Ratio.Value], [Diameter_Ratio.Std_Dev], "diameter_ratio");
   end Random_Bed_Voidage_Dixon;

end Random_Bed;
