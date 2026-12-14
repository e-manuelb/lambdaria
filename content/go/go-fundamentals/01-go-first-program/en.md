+++
title = "From a file to a running program"
npc = "Master Ilari Voss"
hello = [
  "Welcome. In Go, a program is a file, a package and a function called main.",
  "We will run it, print from it, and let the compiler tell us off. It is a good teacher.",
]
after = "Well done. Read the compiler's first line, send errors to stderr, and let gofmt settle the style."

[techniques.read-compiler-errors-top-down]
name = "Read compiler errors from the top"
desc = "A message is `file:line:column: text`. Fix the first one, build again, and read the new list: later errors often came from the first one, and no line of a program that does not compile ever runs."

[techniques.errors-on-stderr-exit-nonzero]
name = "Errors to stderr, and an exit code that says so"
desc = "Write a failure with `fmt.Fprintln(os.Stderr, ...)` and end with `os.Exit(1)`. Then `>` and `|` carry only the data, and whatever runs the program sees that it failed. Remember that `os.Exit` skips deferred calls."

[techniques.format-with-gofmt]
name = "Format with gofmt, always"
desc = "Run `gofmt -l .` to list files that differ and `gofmt -w` to fix them. One layout for everyone means diffs show only real changes, and nobody argues about tabs."
+++

# A first program

- A program is the package `main` with a function `main`.
- `go run hello.go` builds the file and runs it.
- When `main` returns, the program ends.

## ideia.md

```md
# A first program
- A Go file starts with `package main`. A program is the package `main`, and it needs a function called `main`.
- `import "fmt"` brings in `fmt`, the standard package that formats and prints text.
- `func main()` is where the program starts. When `main` returns, the program ends.
- `go run hello.go` builds the file and runs it.
- `fmt.Println` writes its arguments separated by one space, then a line break.
- A function that nobody calls is fine. Unused variables and imports are not (chapter 3).
- See the Go docs, "How to Write Go Code".
- See it in Lambdaria: no Go code. Compare the server's first file, `crates/server/src/main.rs`, where Rust also starts at a function called `main`.
```

```notes
2 = "The first line of every file names its package."
4 = "Execution starts here, and ends when this function returns."
7 = "A function with no callers compiles. Only variables and imports must be used."
```

## hello.go

```go
package main

import "fmt"

func main() {
	fmt.Println("lamp lit")
	fmt.Println("2 + 3 =", 2+3)
}
```

```output
lamp lit
2 + 3 = 5
```

```notes
1 = "A program is the package `main`."
3 = "Without this import, `fmt` would be an unknown name."
5 = "The program starts here."
7 = "Two arguments, joined by one space. `2+3` is worked out first."
```

## order.go

```go
package main

import "fmt"

func announce(step string) {
	fmt.Println("step:", step)
}

func neverCalled() {
	fmt.Println("nobody calls me")
}

func main() {
	announce("open")
	announce("close")
	fmt.Println("main returns now")
}
```

```output
step: open
step: close
main returns now
```

```notes
9 = "This function exists, but nothing calls it, so it never prints."
14 = "Statements run in order, one after the other."
16 = "After this line `main` returns and the program is over."
```

# Printing with fmt

- `Println` adds a line break. `Printf` takes verbs and adds nothing.
- `%v`, `%+v`, `%q`, `%T`, `%d` and `%.2f` show a value in different ways.
- `os.Stderr` is a second output, for errors.

## ideia.md

```md
# Printing with fmt
- `Println` separates its arguments with spaces and ends with a line break. `Print` adds no line break.
- `Printf` takes a format string with verbs, and adds nothing by itself: end it with `\n`.
- `%v` is the value in its default form, `%+v` a struct with its field names, `%q` text inside quotes, `%T` the type and `%s` plain text.
- `%d` is a whole number, and `%.2f` a decimal number with two digits after the point.
- A verb that does not fit the value prints a marker, such as `%!d(string=12)`. `Println` never reads verbs: a `%d` there is printed as typed.
- `fmt.Fprintln(os.Stderr, "...")` writes to stderr, the error stream. `>` leaves it out and the terminal still shows it.
- `%w` exists too, only to wrap errors: island 4 comes back to it.
- See pkg.go.dev, `fmt` and `os`.
```

```notes
2 = "`Print` leaves the line break to you."
5 = "A wrong verb does not stop the program. It leaves a marker in the output."
6 = "`os.Stderr` is a name from the `os` package."
```

## verbs.go

```go
package main

import "fmt"

type Item struct {
	Name  string
	Count int
}

func main() {
	item := Item{"map", 2}
	price := 9.5
	fmt.Printf("%v\n", item)
	fmt.Printf("%+v\n", item)
	fmt.Printf("%q\n", item.Name)
	fmt.Printf("%T %T %T\n", item, item.Count, price)
	fmt.Printf("%d items at %.2f\n", item.Count, price)
	fmt.Printf("%5d|%-5d|\n", item.Count, item.Count)
}
```

```output
{map 2}
{Name:map Count:2}
"map"
main.Item int float64
2 items at 9.50
    2|2    |
```

```notes
13 = "`%v` shows the values only."
14 = "`%+v` adds the field names."
16 = "`%T` names the type of each value."
17 = "`%.2f` rounds to two decimals, even for 9.5."
18 = "A number after `%` is a width. A minus sign aligns left."
```

## print.go

```go
package main

import (
	"fmt"
	"os"
)

func main() {
	fmt.Println("a", "b", 3)
	fmt.Print("a", "b", 3, "\n")
	fmt.Printf("%s-%s\n", "a", "b")
	fmt.Fprintln(os.Stderr, "warning: low light")
	fmt.Println("done")
}
```

```output
a b 3
ab3
a-b
done
```

```notes
9 = "Spaces between the arguments, then a line break."
10 = "Print joins text with no space, and here we added the line break ourselves."
12 = "This goes to stderr, so it is not in the output above."
```

## incident-verb.log

{{quiz:c2-incident-1}}

# The compiler as a teacher

- Go compiles everything before it runs anything.
- An unused variable or import does not compile.
- A type mismatch does not compile either.

## ideia.md

```md
# The compiler as a teacher
- Go compiles the whole program before it runs. If one line is wrong, nothing runs, not even the first `Println`.
- A variable that is declared and never read is an error: `declared and not used: count`.
- An import that nothing uses is an error too: `"os" imported and not used`.
- A value of one type does not turn into another on its own. `5 + "2"` mixes a number with text and is refused.
- Each message reads `file:line:column: text`, under a header line `# command-line-arguments`.
- `go build file.go` only compiles. `go run` stops at the same errors.
- See the Go docs, "Effective Go", and the Go spec, section "Declarations and scope".
```

```notes
2 = "Compile errors come before any output of the program."
4 = "Quick edits leave these behind. The fix is to delete the import or use it."
6 = "The numbers say where to look: the line, then the column."
```

## unused.go

```go
package main

import (
	"fmt"
	"os"
)

func main() {
	count := 3
	fmt.Println("hello")
}
```

```output
# command-line-arguments
./unused.go:5:2: "os" imported and not used
./unused.go:9:2: declared and not used: count
```

```notes
5 = "Never used below, so the compiler refuses it."
9 = "Assigned, but never read."
```

## mismatch.go

```go
package main

import "fmt"

func main() {
	var lives int = "three"
	total := 5 + "2"
	fmt.Println(lives, total)
}
```

```output
# command-line-arguments
./mismatch.go:6:18: cannot use "three" (untyped string constant) as int value in variable declaration
./mismatch.go:7:11: invalid operation: 5 + "2" (mismatched types untyped int and untyped string)
```

```notes
6 = "The variable is an `int`, and the value is text."
7 = "A number plus a text. Go does not guess which one you meant."
```

## incident-import.log

{{quiz:c3-incident-1}}

# One format, one exit code

- `gofmt` gives every Go file the same layout.
- `os.Exit(1)` reports a failure, and skips deferred calls.
- Errors go to stderr.

## ideia.md

```md
# One format, one exit code
- `gofmt` rewrites a file into the one Go layout: tabs for indentation, spaces around operators, tidy imports.
- There is no style to debate: every Go project looks the same.
- `gofmt -l .` lists files that differ, `gofmt -w file.go` rewrites one, and `go fmt ./...` formats a module.
- When `main` returns, the exit code is 0. `os.Exit(1)` ends the program at once with code 1.
- `os.Exit` skips deferred calls: a `defer` is code that waits until its function ends, and here that never happens.
- A failure goes to stderr and ends with a non-zero code. Scripts and CI read the code, not the text.
- See the Go docs, "go fmt your code", and "Effective Go", section "Formatting".
- See it in Lambdaria: no Go code. Compare `.github/workflows/ci.yml`: `cargo fmt --check` is Rust's `gofmt`.
```

```notes
2 = "Tabs are part of the layout, so there is no choice to make."
4 = "`-l` only lists. It changes nothing."
6 = "The deferred call is skipped."
```

## formatted.go

```go
package main

import "fmt"

func main() {
	total := 0
	for i := 1; i <= 3; i++ {
		total += i
		fmt.Println("after", i, "total is", total)
	}
}
```

```output
after 1 total is 1
after 2 total is 3
after 3 total is 6
```

```notes
6 = "Indentation is a tab, and `gofmt` puts it there."
```

## failure.go

```go
package main

import (
	"fmt"
	"os"
)

func main() {
	defer fmt.Println("cleanup runs")
	fmt.Println("checking config")
	problem := "config path is empty"
	if problem != "" {
		fmt.Fprintln(os.Stderr, "error:", problem)
		os.Exit(1)
	}
	fmt.Println("never printed")
}
```

```output
checking config
error: config path is empty
exit status 1
```

```notes
9 = "A deferred call waits for the end of `main`."
13 = "The error goes to stderr."
14 = "The program ends here, with code 1. The deferred line never prints."
```

## trap-exit.go

{{quiz:c4-trap-1}}

## incident-ci.log

{{quiz:c4-incident-1}}

# Extra: what go run does

- `go run` builds a temporary binary and runs it.
- `go build` keeps the binary: one file.
- `GOOS` and `GOARCH` choose the target.

## ideia.md

```md
# What go run does
- `go run hello.go` builds the file into a temporary binary, runs it and throws it away.
- `go build -o hello hello.go` keeps the binary. A pure Go program is one file with everything inside: no interpreter to install.
- `GOOS` and `GOARCH` choose the target system and processor. `GOOS=linux GOARCH=arm64 go build` makes a Linux ARM binary on any machine.
- A binary made for another system will not start. The system answers with a message about the file format.
- `runtime.Version()` returns the Go release that built the program. The lessons use Go 1.27.5.
- Commands that change a module, such as `go mod init`, are shown but not run here.
- See the Go docs, "How to Write Go Code".
```

```notes
3 = "Cross-compiling needs no extra tools, only these two variables."
5 = "Versions matter: a lesson says the one it was run with."
```

```panel
kind = "flow"
title = "From source to running"
steps = ["`.go` file", "`go build` compiles", "binary file", "the system runs it"]
```

## version.go

```go
package main

import (
	"fmt"
	"runtime"
)

func main() {
	fmt.Println(runtime.Version())
}
```

```output
go1.27.5
```

```notes
9 = "The release of the toolchain that built this program."
```

## build.sh

```bash
go run hello.go
go build -o hello hello.go
./hello
GOOS=linux GOARCH=arm64 go build -o hello-arm hello.go
```

```notes
1 = "Builds to a temporary place, runs and cleans up."
2 = "Leaves a file named `hello` in the folder."
4 = "Builds for Linux on ARM, even from another system."
```

## incident-binary.log

{{quiz:c5-incident-1}}
