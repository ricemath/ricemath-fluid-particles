Plan: add _u/_propagate for drag_shape, law, transient following the pattern of earlier parts (Dual in src/uncertain.rs).
Then reference tsv rows, tests, scope table, pages, Go pendingGo.
- start: read pattern in terminal.rs/drag_simple.rs.
- wrote src/transient/uncertain_part.rs and src/drag_shape/uncertain_part.rs, build ok; next: tests/uncertain.rs rows, oracle tsv, scope/pages/go
- ran cargo fmt; gate rerun next; fix remaining lint
