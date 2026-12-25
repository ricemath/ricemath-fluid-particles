Plan: fix rustfmt diff and clippy cast_possible_wrap (u8->i8) in capi/tests/particle_motion.rs; run cargo fmt + clippy on capi only.
Fixed clippy cast_possible_wrap with i8::from_ne_bytes; fmt clean; clippy and particle_motion test pass.
