#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn text(bytes: &[core::ffi::c_char]) -> String {
        bytes.iter().take_while(|b| **b != 0).map(|b| char::from(b.to_ne_bytes()[0])).collect()
    }
    fn parity<T: Float>() {
        for (number, name) in FUNCTION_NAMES.iter().enumerate() {
            let name = name.to_str().unwrap();
            let mut checked = false;
            for line in include_str!("../../tests/fixtures/values.tsv").lines().filter(|l| !l.starts_with('#')) {
                let fields: Vec<_> = line.split('\t').collect();
                if fields.first() != Some(&name) || fields.get(7) != Some(&"-") { continue; }
                let mut args: Vec<f64> = fields.iter().skip(2).take(5).filter(|s| **s != "-").map(|s| s.parse().unwrap()).collect();
                if number >= 32 {
                    let (law, shape) = fields.get(1).unwrap().split_once('/').unwrap_or((fields.get(1).unwrap(), "NaN"));
                    let code = ["stokes", "oseen", "schiller_naumann", "clift_gauvin", "haider_levenspiel", "morrison", "cheng", "khan_richardson", "swamee_ojha", "rouse", "haider_levenspiel_shape", "ganser"].iter().position(|s| *s == law).unwrap();
                    args.splice(0..0, [f64::from(u32::try_from(code).unwrap()), shape.parse().unwrap()]);
                    if number >= 34 { args.push([1.0, 5.0, 1000.0].get(code).copied().unwrap()); }
                }
                let number = u32::try_from(number).unwrap();
                let Ok(expected) = reference::<T>(number, &args) else { continue; };
                let mut out = vec![-17.0];
                call::<T>(number, &args, &mut out).unwrap();
                assert_eq!(out.len(), 1);
                assert_eq!(out.first().unwrap().to_bits(), expected.to_f64().to_bits(), "{name}");
                STATE.with(|state| state.borrow_mut().args = args);
                assert_eq!(run::<T>(number), 0);
                STATE.with(|state| { let s = state.borrow(); assert_eq!(s.detail, detail(0)); assert_eq!(s.out, out); });
                checked = true; break;
            }
            assert!(checked, "no valid input for {name}");
        }
    }
    #[test]
    fn all_functions_both_precisions() { parity::<f64>(); parity::<f32>(); }
    #[test]
    fn errors_clear_results_and_success_clears_detail() {
        for (number, args) in [(3, vec![2.0]), (36, vec![]), (3, vec![]), (32, vec![1.5, 1.0, 1.0]), (32, vec![12.0, 1.0, 1.0]), (32, vec![f64::NAN, 1.0, 1.0]), (34, vec![-1.0, 1.0, 1.0, 1.0])] {
            STATE.with(|state| { let mut s = state.borrow_mut(); s.args = args; s.out = vec![17.0]; });
            assert_eq!(run::<f64>(number), if number == 3 && STATE.with(|s| s.borrow().args.len()) == 1 { 258 } else { 100 });
            STATE.with(|state| {
                let s = state.borrow(); assert!(s.out.is_empty());
                if s.detail.code == 258 {
                    let mut expected = detail(0); let mut out = 0.0;
                    // SAFETY: output and detail are separate, live, aligned storage.
                    assert_eq!(unsafe { c::rm_fluidparticles_stokes_drag_coefficient(2.0, &raw mut out, &raw mut expected) }, 258);
                    assert_eq!(s.detail, expected); assert_eq!(text(&s.detail.field), "re");
                    assert_eq!(text(&s.detail.reason), "above the upper end of the stated range of the correlation");
                } else { assert_eq!(s.detail.code, 100); assert_eq!(text(&s.detail.field), ""); assert!(!text(&s.detail.reason).is_empty()); }
            });
        }
        let ptr = args_ptr(1);
        STATE.with(|s| { let mut s = s.borrow_mut(); assert_eq!(ptr, s.args.as_mut_ptr()); assert_eq!(s.args, vec![0.0]); s.args = vec![0.5]; });
        assert_eq!(run::<f64>(3), 0);
        STATE.with(|s| assert_eq!(s.borrow().detail, detail(0)));
    }
    #[test]
    fn names_status_and_version() {
        let source = include_str!("../../capi/tests/replay.rs");
        let table = source.split("dispatch! {").nth(1).unwrap().split('}').next().unwrap();
        let names: Vec<_> = table.lines().filter_map(|line| line.split(',').next()?.split_whitespace().nth(1)).collect();
        assert_eq!(FUNCTION_NAMES.iter().map(|n| n.to_str().unwrap()).collect::<Vec<_>>(), names);
        assert_eq!(rm_fluidparticles_wasm_function_count(), 36);
        assert_eq!(rm_fluidparticles_wasm_function_name(36), 0);
        // SAFETY: status_name returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(status_name(100)) }, c"bad_call");
        // SAFETY: status_name returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(status_name(258)) }, c"out_of_range");
        // SAFETY: the C version export returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(c::rm_fluidparticles_version()) }.to_bytes(), core_api::VERSION.as_bytes());
    }
}
