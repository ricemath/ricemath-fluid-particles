with AUnit.Test_Fixtures;

package Missing_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay_And_Errors (T : in out Test);
end Missing_Tests;
