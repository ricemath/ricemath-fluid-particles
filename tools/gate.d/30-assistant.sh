step "assistant: a description for each function, true examples, a word search that finds them"
export PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_PARTICLES_LIB="$PWD/target/release/libricemath_fluid_particles_capi.so"
python3 -I tools/check_assistant.py pyrmathfluidparticles --self-test
python3 -I tools/check_assistant.py pyrmathfluidparticles
