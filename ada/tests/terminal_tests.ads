with AUnit.Test_Fixtures;

package Terminal_Tests is
   type Test is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay_And_Properties (T : in out Test);
end Terminal_Tests;
