with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Foundation_Tests;

procedure Run_Tests is
   use AUnit.Test_Suites;
   package Caller is new AUnit.Test_Caller (Foundation_Tests.Test);
   function Suite return Access_Test_Suite;
   function Suite return Access_Test_Suite is
      S : constant Access_Test_Suite := new Test_Suite;
   begin
      S.Add_Test
        (Caller.Create ("Rust error text", Foundation_Tests.Errors'Access));
      S.Add_Test
        (Caller.Create ("Both real types", Foundation_Tests.Constants'Access));
      S.Add_Test
        (Caller.Create ("Fixture reader", Foundation_Tests.Fixtures'Access));
      S.Add_Test
        (Caller.Create ("Float helpers", Foundation_Tests.Helpers'Access));
      S.Add_Test
        (Caller.Create
           ("Drag replay and properties", Foundation_Tests.Drag'Access));
      return S;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
