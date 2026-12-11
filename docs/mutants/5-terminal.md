Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| src/terminal.rs line 103 (terminal_reynolds_number) | `halvings += 1` to `halvings *= 1` | The bracket `lo` starts at most at `f64::MAX / 2` and halves each pass, so it reaches 0 after at most about 2098 halvings, below `MAX_HALVINGS` (2200); the underflow check on the line before the cap always returns first, so the cap never fires with the real code either. |
