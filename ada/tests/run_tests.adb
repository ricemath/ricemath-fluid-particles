with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Foundation_Tests;
with Hindered_Tests;
with Simple_Tests;
with Numbers_Tests;
with Terminal_Tests;
with Law_Tests;
with Transient_Tests;
with Docs_Tests;
with X34_Tests;
with Uncertain_Tests;
with Missing_Tests;
with Curve_Tests;

procedure Run_Tests is
   use AUnit.Test_Suites;
   package Caller is new AUnit.Test_Caller (Foundation_Tests.Test);
   package Simple_Caller is new AUnit.Test_Caller (Simple_Tests.Test);
   package Hindered_Caller is new AUnit.Test_Caller (Hindered_Tests.Test);
   package Numbers_Caller is new AUnit.Test_Caller (Numbers_Tests.Test);
   package Terminal_Caller is new AUnit.Test_Caller (Terminal_Tests.Test);
   package Law_Caller is new AUnit.Test_Caller (Law_Tests.Test);
   package Transient_Caller is new AUnit.Test_Caller (Transient_Tests.Test);
   package Docs_Caller is new AUnit.Test_Caller (Docs_Tests.Test);
   package X34_Caller is new AUnit.Test_Caller (X34_Tests.Test);
   package Uncertain_Caller is new AUnit.Test_Caller (Uncertain_Tests.Test);
   package Missing_Caller is new AUnit.Test_Caller (Missing_Tests.Test);
   package Curve_Caller is new AUnit.Test_Caller (Curve_Tests.Test);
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
      S.Add_Test
        (Simple_Caller.Create
           ("Simple drag and fluidization",
            Simple_Tests.Replay_And_Properties'Access));
      S.Add_Test
        (Hindered_Caller.Create
           ("Hindered settling and wall factors",
            Hindered_Tests.Replay_And_Properties'Access));
      S.Add_Test
        (Numbers_Caller.Create
           ("Numbers", Numbers_Tests.Replay_And_Properties'Access));
      S.Add_Test
        (Terminal_Caller.Create
           ("Terminal", Terminal_Tests.Replay_And_Properties'Access));
      S.Add_Test
        (Law_Caller.Create
           ("Drag law dispatch", Law_Tests.Replay_And_Properties'Access));
      S.Add_Test
        (Transient_Caller.Create
           ("Transient", Transient_Tests.Replay_And_Properties'Access));
      S.Add_Test
        (Docs_Caller.Create
           ("Ada page and index", Docs_Tests.Page_And_Index'Access));
      S.Add_Test
        (X34_Caller.Create
           ("X34 replay and errors", X34_Tests.Replay_And_Errors'Access));
      S.Add_Test
        (Uncertain_Caller.Create
           ("Measured drag overloads", Uncertain_Tests.Measured_Drag'Access));
      S.Add_Test
        (Uncertain_Caller.Create
           ("Numeric gradient overloads",
            Uncertain_Tests.Numeric_Gradient'Access));
      S.Add_Test
        (Missing_Caller.Create
           ("Numbers, Ergun inverse, Hadamard factor",
            Missing_Tests.Replay_And_Errors'Access));
      S.Add_Test
        (Curve_Caller.Create
           ("Measured sphere drag curves",
            Curve_Tests.Measured_Curves'Access));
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
