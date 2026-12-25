package body Uncertain is
   function Value (Item : Measured_Out) return Real is
   begin
      if not Item.Available then
         raise Unavailable_Value with "the output is unavailable";
      end if;
      return Item.Raw_Value;
   end Value;

   function Std_Dev (Item : Measured_Out) return Real is
   begin
      if not Item.Available then
         raise Unavailable_Value with "the output is unavailable";
      end if;
      return Item.Raw_Dev;
   end Std_Dev;

   function Note_Text (Item : Measured_Out) return String
   is (case Item.Note is
         when No_Note          => "",
         when Near_Limit       =>
           "near_limit: " & Item.Note_Name (1 .. Item.Note_Len),
         when Unavailable_Note =>
           "unavailable: " & Item.Note_Name (1 .. Item.Note_Len));

   function Image (Item : Measured_Out) return String is
      Text : constant String :=
        (if Item.Available
         then Real'Image (Item.Raw_Value) & " +/-" & Real'Image (Item.Raw_Dev)
         else "unavailable");
   begin
      if Item.Note = No_Note then
         return Text;
      end if;
      return Text & " (" & Note_Text (Item) & ")";
   end Image;

   function Name_At (Names : String; Index : Positive) return String;
   procedure Set_Note
     (Item  : in out Measured_Out;
      Kind  : Note_Kind;
      Input : Positive;
      Name  : String);
   function Failure (Name, Reason : String) return Measured_Result;

   function Name_At (Names : String; Index : Positive) return String is
      First : Positive := Names'First;
      Count : Positive := 1;
   begin
      for K in Names'Range loop
         if Names (K) = ',' then
            if Count = Index then
               return Names (First .. K - 1);
            end if;
            Count := Count + 1;
            First := K + 1;
         end if;
      end loop;
      return Names (First .. Names'Last);
   end Name_At;

   procedure Set_Note
     (Item  : in out Measured_Out;
      Kind  : Note_Kind;
      Input : Positive;
      Name  : String) is
   begin
      Item.Note := Kind;
      Item.Note_Input := Input;
      Item.Note_Len := Natural'Min (Name'Length, Item.Note_Name'Length);
      Item.Note_Name (1 .. Item.Note_Len) :=
        Name (Name'First .. Name'First + Item.Note_Len - 1);
   end Set_Note;

   function Failure (Name, Reason : String) return Measured_Result
   is ((False,
        Name'Length,
        Reason'Length,
        Ricemath_Fluid_Particles.Invalid_Input,
        (Ricemath_Fluid_Particles.Invalid_Input,
         Name'Length,
         Reason'Length,
         Reason,
         Name)));

   function Propagate
     (Plain    : Result;
      Values   : Real_Array;
      Devs     : Real_Array;
      Gradient : Real_Array;
      Limits   : Limit_Array;
      Names    : String;
      Corr     : Correlation) return Measured_Result
   is
      Count    : constant Natural := Values'Length;
      Variance : Real := 0.0;
      Out_Item : Measured_Out;
   begin
      if not Plain.Success then
         return
           (False,
            Plain.Name_Length,
            Plain.Reason_Length,
            Plain.Kind,
            Plain.Problem);
      end if;
      for D of Devs loop
         if Is_Nan (D) or else not Is_Finite (D) or else D < 0.0 then
            return Failure ("std_dev", "must be finite and at least 0");
         end if;
      end loop;
      for I in 1 .. Count loop
         for J in 1 .. Count loop
            declare
               Cij : constant Real :=
                 Corr (Corr'First (1) + I - 1, Corr'First (2) + J - 1);
            begin
               Variance :=
                 Variance
                 + Gradient (Gradient'First + I - 1)
                   * Gradient (Gradient'First + J - 1)
                   * Cij
                   * Devs (Devs'First + I - 1)
                   * Devs (Devs'First + J - 1);
            end;
         end loop;
      end loop;
      Out_Item.Raw_Value := Plain.Value;
      Out_Item.Raw_Dev := Sqrt (Real'Max (Variance, 0.0));
      Out_Item.Count := Count;
      for I in 1 .. Count loop
         Out_Item.Gradient (I) := Gradient (Gradient'First + I - 1);
      end loop;
      for I in 1 .. Count loop
         declare
            V  : constant Real := Values (Values'First + I - 1);
            S  : constant Real := Devs (Devs'First + I - 1);
            Lo : constant Real := Limits (Limits'First + I - 1).Low;
            Hi : constant Real := Limits (Limits'First + I - 1).High;
         begin
            if S > 0.0 and then (V - 2.0 * S < Lo or else V + 2.0 * S > Hi)
            then
               Set_Note (Out_Item, Near_Limit, I, Name_At (Names, I));
               exit;
            end if;
         end;
      end loop;
      return (True, 0, 0, Ricemath_Fluid_Particles.Invalid_Input, Out_Item);
   end Propagate;

   function Propagate
     (Plain    : Result;
      Values   : Real_Array;
      Devs     : Real_Array;
      Gradient : Real_Array;
      Limits   : Limit_Array;
      Names    : String) return Measured_Result
   is
      Identity : Correlation (1 .. Values'Length, 1 .. Values'Length) :=
        [others => [others => 0.0]];
   begin
      for I in Identity'Range (1) loop
         Identity (I, I) := 1.0;
      end loop;
      return
        Propagate (Plain, Values, Devs, Gradient, Limits, Names, Identity);
   end Propagate;

   function Propagate_Numeric
     (Values : Real_Array; Devs : Real_Array; Names : String)
      return Measured_Result
   is
      Count    : constant Natural := Values'Length;
      Base     : constant Result := Plain (Values);
      Gradient : Real_Array (1 .. Count) := [others => 0.0];
      Limits   : constant Limit_Array (1 .. Count) :=
        [others => (Low => -Real'Last, High => Real'Last)];
      Rel      : constant Real := Powf (Real'Epsilon, F64 (1.0 / 3.0));
   begin
      if not Base.Success then
         return Propagate (Base, Values, Devs, Gradient, Limits, Names);
      end if;
      for I in 1 .. Count loop
         declare
            X    : constant Real := Values (Values'First + I - 1);
            H    : constant Real := Rel * (if X /= 0.0 then abs X else 1.0);
            Up   : Real_Array := Values;
            Down : Real_Array := Values;
         begin
            Up (Up'First + I - 1) := X + H;
            Down (Down'First + I - 1) := X - H;
            declare
               Hi : constant Result := Plain (Up);
               Lo : constant Result := Plain (Down);
            begin
               if Hi.Success and then Lo.Success then
                  Gradient (I) := (Hi.Value - Lo.Value) / (2.0 * H);
               elsif Hi.Success then
                  Gradient (I) := (Hi.Value - Base.Value) / H;
               elsif Lo.Success then
                  Gradient (I) := (Base.Value - Lo.Value) / H;
               end if;
            end;
         end;
      end loop;
      return Propagate (Base, Values, Devs, Gradient, Limits, Names);
   end Propagate_Numeric;

   procedure Apply_Seam
     (Item : in out Measured_Out; U, S : Real; Input : Positive; Name : String)
   is
   begin
      if S <= 0.01 * U then
         --  Scale the gradient with the deviation; u = 0 needs no scaling.
         if Item.Raw_Dev > 0.0 then
            declare
               Scale : constant Real := (U + S) / Item.Raw_Dev;
            begin
               for I in 1 .. Item.Count loop
                  Item.Gradient (I) := Item.Gradient (I) * Scale;
               end loop;
            end;
         end if;
         Item.Raw_Dev := U + S;
         Set_Note (Item, Near_Limit, Input, Name);
      else
         Item.Available := False;
         Set_Note (Item, Unavailable_Note, Input, Name);
      end if;
   end Apply_Seam;
end Uncertain;
