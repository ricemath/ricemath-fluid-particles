step "basics: files, versions, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "C package: parts list and pkg-config file"
BASICS_DIR=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-fluid-particles-capi "$BASICS_DIR/capi.cdx.json"
test -s "$BASICS_DIR/capi.cdx.json"
mkdir -p "$BASICS_DIR/pkg/include" "$BASICS_DIR/pkg/lib"
cp capi/include/*.h "$BASICS_DIR/pkg/include/"
cp target/release/libricemath_fluid_particles_capi.so "$BASICS_DIR/pkg/lib/"
python3 -I tools/c_pkg_config.py "$BASICS_DIR/pkg" ricemath_fluid_particles_capi
PKG_CONFIG_PATH="$BASICS_DIR/pkg/lib/pkgconfig" pkg-config --exists ricemath_fluid_particles_capi
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c \
    $(PKG_CONFIG_PATH="$BASICS_DIR/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_fluid_particles_capi) \
    -lm -o "$BASICS_DIR/example"
LD_LIBRARY_PATH="$BASICS_DIR/pkg/lib" "$BASICS_DIR/example" > /dev/null
