Plan: add csharp/pack.sh (NativeDir layout, replays through csharp/package-test), csproj NativeDir item and Authors, gate step.
Kept the publish job of nuget.yml: capi/tests/c_release_workflow.rs requires it (fact b: keep it green, no weaker check). This conflicts with the DoD line "no publish step"; reported.
chmod was denied, so pack.sh is not executable; the gate calls it with bash.
Ran: tests below. Last line: done writing.
