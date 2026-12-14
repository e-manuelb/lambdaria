+++
title = "Packages and modules"
npc = "Master Quirino Fenn"
hello = [
  "Welcome to the stacks. Every shelf here is a package, and the whole archive is a module.",
  "Today you learn what the doors mean: who may enter a shelf, what runs before the first page, and why the shelves must never lean on each other in a circle.",
]
after = "Well filed. A capital letter opens a door, a small init keeps the archive quiet, and the arrows between shelves all point one way."

[techniques.export-with-a-capital]
name = "Export with a capital, and check what reads by name"
desc = "A name that starts with a capital letter is the only part of a package other packages can use. Tools that read fields by name, such as `encoding/json`, skip lowercase fields without a word, so a field meant for them needs a capital."

[techniques.keep-init-small]
name = "Keep `init` small"
desc = "`init` runs before `main` in every program and test that imports the package, and it cannot return an error. Set up tables and constants there. Open connections and read files in a function that `main` calls and that returns an `error`."

[techniques.depend-one-way]
name = "Make dependencies point one way"
desc = "Packages cannot import each other in a circle. Move what both need into a third package that imports neither, and put what must stay private under `internal`, so the compiler enforces the border."
+++

# One folder, one package

- A folder is a package. Its files share one `package` line.
- `package main` is a program. Any other name is a library.
- A capital letter exports a name. Lowercase keeps it inside.

## ideia.md

```md
# One folder, one package
- A folder is a package. Every `.go` file in it starts with the same `package` line, and two different names in one folder stop the build.
- `package main` with a `func main` is a program, the only kind `go run` starts. Any other name is a library.
- An import path says where a package lives, like `strings` or `math/rand/v2`. In code you write the package name: the last word of the path, or the one before a suffix such as `v2`.
- A name that starts with a capital letter is exported: other packages can use it. A lowercase name stays inside. There is no `public` keyword.
- A library that reads fields by name, such as `encoding/json`, is another package too, so it sees only exported fields. A lowercase field is skipped without an error.
- See the Go docs, "How to Write Go Code".
```

```notes
2 = "The `package` line is the first line of code in each file."
3 = "A library is imported, never started on its own."
4 = "The path and the name are two things that usually match."
5 = "The first letter is the whole rule."
6 = "`encoding/json` cannot reach a lowercase field, so it leaves it out."
```

## imports.go

```go
package main

import (
	"fmt"
	"math/rand/v2"
)

func main() {
	gen := rand.New(rand.NewPCG(1, 2))
	fmt.Println(gen.IntN(10) < 10)
}
```

```output
true
```

```notes
5 = "The path ends in `v2`, but the package is called `rand`."
10 = "`IntN` is exported too. The fixed seed keeps the run the same every time."
```

## exported.go

```go
package main

import (
	"encoding/json"
	"fmt"
)

type Player struct {
	Name  string
	Lives int
	score int
}

func main() {
	p := Player{Name: "Ada", Lives: 3, score: 40}
	data, err := json.Marshal(p)
	fmt.Println(string(data), err)
	fmt.Println(p.score)
}
```

```output
{"Name":"Ada","Lives":3} <nil>
40
```

```notes
11 = "A lowercase field: only code in this package can read it."
17 = "`json` writes the two exported fields. The third one is left out, and the error is `nil`."
18 = "Inside the package, `score` is still readable."
```

## private.go

```go
package main

import (
	"fmt"
	"strings"
)

func main() {
	fmt.Println(strings.toUpper("map"))
}
```

```output
# command-line-arguments
./private.go:9:22: undefined: strings.toUpper (but have ToUpper)
```

```notes
9 = "From outside `strings`, the lowercase name does not exist. The compiler suggests the exported one."
```

## trap-json.go

{{quiz:c1-trap-1}}

# go.mod and the module

- A module is a tree of packages with one `go.mod` at its root.
- The `module` line gives the path that starts every import.
- The standard library needs no `require`.

## ideia.md

```md
# go.mod and the module
- A module is a tree of packages with one `go.mod` file at its root. Its `module` line holds the module path, such as `example.com/shop`, and every import of the module's own packages starts with it.
- `go mod init example.com/shop` writes the file, with the `go` line: the language version the module needs. The examples are shown, not run.
- The standard library comes with the toolchain. Importing `fmt` or `strings` needs no `require` line.
- Modules from others are listed in `require` lines, each at a version, and `go get` adds one. A later island covers them.
- A `go` line newer than your toolchain makes Go fetch the newer toolchain. With `GOTOOLCHAIN=local` the build stops instead, and the message names both versions.
- See the Go docs, "Go Modules Reference".
```

```notes
2 = "The path is a name first. It need not be a real website, but a domain you own avoids clashes."
3 = "The command makes the file. Nothing else changes."
4 = "No download, no line: the standard library is always there."
6 = "Go fetches the newer toolchain by itself. Only with `GOTOOLCHAIN=local` does the build refuse to start."
```

## init_module.sh

```bash
mkdir shop
cd shop
go mod init example.com/shop
```

```notes
3 = "This writes `go.mod` in the current folder, using the path you gave."
```

## go.mod

```text
module example.com/shop

go 1.27.5
```

```notes
1 = "A package `pay` in this module is imported as `example.com/shop/pay`."
3 = "The version of the toolchain that created the file."
```

## incident-toolchain.log

{{quiz:c2-incident-1}}

# Package initialization and init

- Imported packages start first, each once.
- Top-level variables start in dependency order.
- `init` takes nothing and returns nothing.

## ideia.md

```md
# Package initialization and init
- Before `main` runs, Go initializes every package, the imported ones first, each one once, however many packages import it. A test run starts this way too.
- Inside a package, top-level variables start in dependency order: a variable that needs another waits for it, even when it is declared earlier in the file.
- Then the `init` functions run, one after another. A package may have several, and the files go in name order. `init` takes nothing, returns nothing, and cannot be called by name.
- Since `init` cannot return an error, a failure there can only panic or exit. Keep it small: fill tables there. Open connections in a function that `main` calls and that returns an `error`.
- See the Go spec, "Package initialization".
```

```notes
2 = "A package that ten others import still starts once."
3 = "The compiler orders variables by what each one uses, not by the line."
4 = "The runtime runs them. You never call them."
5 = "A failing `init` cannot hand back an error, so the program dies."
```

## init_order.go

```go
package main

import "fmt"

var total = base() + 1

var bonus = 10

func base() int {
	fmt.Println("base runs, bonus =", bonus)
	return bonus * 2
}

func init() {
	fmt.Println("init one, total =", total)
}

func init() {
	fmt.Println("init two")
}

func main() {
	fmt.Println("main", total)
}
```

```output
base runs, bonus = 10
init one, total = 21
init two
main 21
```

```notes
5 = "`total` needs `base`, and `base` reads `bonus`. So `bonus` starts first, though it comes later."
14 = "Both `init` functions run after the variables."
```

## trap-init.go

{{quiz:c3-trap-1}}

## incident-init-db.log

{{quiz:c3-incident-1}}

# Layout: internal, cmd and cycles

- `cmd/<name>` holds the programs.
- `internal` hides packages from the outside.
- Imports cannot form a circle.

## ideia.md

```md
# Layout: internal, cmd and cycles
- A module can hold many programs. Each lives in `cmd/<name>/main.go` as `package main`, and the importable code lives in folders beside `cmd`.
- A folder named `internal` hides what is inside it. Only code rooted at the folder that holds `internal` can import it, and the compiler enforces the rule. Another module cannot import it either.
- Packages cannot import each other in a circle, even through a third one. The build stops with `import cycle not allowed` and lists the chain.
- To break a cycle, move what both need into a third package that imports neither.
- See the Go docs, "Organizing a Go module".
```

```notes
2 = "`go run ./cmd/ledger` starts the program in that folder."
3 = "It is about who may import, not who may read."
4 = "The message names each package in the loop."
5 = "The shared piece depends on neither side, so the circle is gone."
```

## layout.txt

```text
ledger/
├── go.mod
├── ledger.go              package ledger
├── cmd/
│   └── ledger/
│       └── main.go        package main
└── internal/
    └── rules/
        └── rules.go       package rules
```

```notes
1 = "The module root. Its folder is the package `ledger`."
4 = "A program in `cmd`, apart from the library."
7 = "Only code rooted at `ledger/` can import `rules`."
```

## cycle.txt

```text
$ go build ./entries
package example.com/ledger/entries
	imports example.com/ledger/reports from e.go
	imports example.com/ledger/entries from r.go: import cycle not allowed

$ go build .
package example.org/other
	m.go:2:8: use of internal package example.com/ledger/internal/rules not allowed
```

```notes
3 = "`entries` imports `reports`..."
4 = "...and `reports` imports `entries` back. The line says what is wrong."
8 = "A package of another module tried to import `internal`."
```

## incident-cycle.log

{{quiz:c4-incident-1}}

# Extra: names and doc comments

- Package names are short and lowercase.
- Avoid `util` and `common`.
- A comment above a name documents it.

## ideia.md

```md
# Names and doc comments
- A package name is short, lowercase, one word. Callers write it before every name, so do not repeat it: `strings.Builder`, not `strings.StringBuilder`.
- Do not name a package `util` or `common`. The name says nothing, and the package grows without limit. Name it for what it offers, such as `retry` or `slug`.
- A comment right above an exported name, with no blank line, is its documentation. By convention it starts with the name: `// Add returns the sum`. A comment above the `package` line documents the package.
- `go doc` reads those comments and prints them. The second example shows its output and is not run.
- See the Go docs, "Package names" and "Godoc: documenting Go code".
```

```notes
2 = "`order.Item` reads better than `order.OrderItem`."
3 = "A name built from the job beats a name built from the shape."
4 = "The first word is the name, so a search and a reader both find it."
```

## documented.go

```go
// Command tally adds two numbers and says so.
package main

import "fmt"

// Add returns the sum of a and b.
func Add(a, b int) int {
	return a + b
}

func main() {
	fmt.Println(Add(2, 3))
}
```

```output
5
```

```notes
1 = "This comment, above `package`, documents the whole package."
6 = "No blank line between the comment and `Add`. It starts with the name."
```

## godoc.txt

```text
$ go doc .
package ledger // import "example.com/ledger"

Package ledger keeps a running balance.

func Add(balance, amount int) int

$ go doc . Add
package ledger // import "example.com/ledger"

func Add(balance, amount int) int
    Add returns the balance after a deposit.
```

```notes
1 = "The dot means the package in this folder."
4 = "The package comment from the line above `package ledger`."
6 = "Only exported names are listed."
12 = "The doc comment of `Add`, indented under its signature."
```
