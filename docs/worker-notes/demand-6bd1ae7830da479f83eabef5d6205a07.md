Continue existing fixture replay; preserve acceptance criteria and task plan.
Read repository rules and inspect replay helpers before editing.
Fix retained Perl lint findings without changing fixture values or dependencies.
Run focused Perl checks, then tools/gate.sh; record replay count and elapsed time.
Reproduced all four retained perlcritic findings; applied lint fixes in Replay.pm and matched perltidy output. Focused checks and native library build started.
