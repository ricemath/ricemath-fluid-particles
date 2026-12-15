with AUnit.Test_Fixtures;

package Foundation_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Errors (T : in out Test);
   procedure Constants (T : in out Test);
   procedure Fixtures (T : in out Test);
   procedure Helpers (T : in out Test);
   procedure Replay (T : in out Test);
end Foundation_Tests;
