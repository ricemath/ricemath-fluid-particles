# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Install

```sh
go get ricemath.com/fluid-particles@latest
```

To use a fixed version, write `@v0.1.1`.

```go
import "ricemath.com/fluid-particles"
```

## Check

```go
package main

import (
	"fmt"

	fluidparticles "ricemath.com/fluid-particles"
)

func main() {
	v, _ := fluidparticles.StokesDragCoefficient[float64](1e-38)
	fmt.Println(v)
}
```

The program prints `2.4e+39`.

## GOPROXY=direct

With GOPROXY=direct, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads that from 1.25.

## Offline builds

Run `go mod vendor` while you have a network. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-fluid-particles
cd ricemath-fluid-particles/go
go test ./...
```

Some tests need the repository files. They run only in a clone.

## For maintainers

The optional package `ricemath.com/fluid-particles/cgo` needs cgo, a C compiler and the Rust static library. Build it with the tag `ricemath_capi`: `go test -tags ricemath_capi ./cgo/...`.
