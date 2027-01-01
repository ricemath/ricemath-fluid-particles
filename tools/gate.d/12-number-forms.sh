step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --self-test
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_python_forms.py --check

step "WebAssembly number forms: generated bindings and declarations"
python3 -I tools/gen_wasm_number_forms.py --check
node --test wasm/tests/number-forms.mjs
