step "COBOL: replay the array history force and pointer errors"
mkdir -p target/cobol
cobc -x -free -fstatic-call -I cobol/copy -o target/cobol/basset cobol/tests/basset.cob -L target/release -lricemath_fluid_particles_capi
LD_LIBRARY_PATH="$PWD/target/release" target/cobol/basset
