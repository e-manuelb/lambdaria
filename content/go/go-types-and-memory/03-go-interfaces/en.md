+++
title = "Interfaces"
npc = "Master Iris Contrato"
hello = [
  "Sit. An interface is a job description: it lists what you must be able to do, and says nothing about who you are.",
  "Ask for the smallest job description that does the work, and learn to see what is really inside the box you were handed.",
]
after = "Well done. Accept interfaces, return concrete types, check every type assertion, and never hand back a typed nil as an error."

[techniques.accept-interface-return-struct]
name = "Accept interfaces, return structs"
desc = "Let a function take the small interface it needs and return a concrete type. Callers can pass a fake in tests, and nobody is locked into your interface."

[techniques.comma-ok-type-assertion]
name = "The comma-ok type assertion"
desc = "Write `v, ok := x.(T)` instead of `x.(T)`. The short form panics when the dynamic type is wrong, and the two-value form hands you `ok` to test."

[techniques.return-plain-nil-not-typed-nil]
name = "Return plain nil, not a typed nil"
desc = "An interface holding a nil pointer is not `nil`. Return the literal `nil` on the success path, so `err != nil` means what it says."
+++

# Implicit interfaces

- An interface is a list of methods.
- A type satisfies it just by having those methods, with no declaration.
- `fmt.Stringer` and `io.Writer` are the small ones you meet first.

## ideia.md

```md
# Implicit interfaces
- `type Stringer interface { String() string }` lists one method. Any type that has `String() string` satisfies it, and nothing says so in its declaration.
- `fmt` looks for `String` when it prints a value, so adding that method changes how `Println` and `%v` show your type.
- `io.Writer` asks for `Write([]byte) (int, error)`. Anything with that method can receive `fmt.Fprintf` and `io.Copy`.
- Because satisfaction is implicit, a package can define an interface for a type it has never seen.
- An interface value holds two things: a dynamic type and a value of that type.
- See the Go spec, "Interface types", and the docs of `fmt` and `io`.
```

```notes
2 = "No `implements` keyword anywhere."
4 = "The method is picked up by name and signature."
6 = "Two parts, which matters again in chapter 4."
```

## stringer.go

```go
package main

import "fmt"

type Coin int

func (c Coin) String() string {
	return fmt.Sprintf("%d gold", int(c))
}

func main() {
	var c Coin = 3
	fmt.Println(c)
	fmt.Printf("%v and %s\n", c, c)
}
```

```output
3 gold
3 gold and 3 gold
```

```notes
7 = "This method makes `Coin` a `fmt.Stringer`."
13 = "`Println` finds `String` by itself."
```

## writer.go

```go
package main

import (
	"fmt"
	"io"
	"strings"
)

type Counter struct {
	Bytes int
}

func (c *Counter) Write(p []byte) (int, error) {
	c.Bytes += len(p)
	return len(p), nil
}

func main() {
	var c Counter
	var w io.Writer = &c
	fmt.Fprintf(w, "hello %d", 42)
	n, _ := io.Copy(w, strings.NewReader("abc"))
	fmt.Println(c.Bytes, n)
}
```

```output
11 3
```

```notes
13 = "The one method of `io.Writer`."
20 = "The pointer satisfies the interface, as the method has a pointer receiver."
21 = "`Fprintf` writes into any `io.Writer`."
22 = "`io.Copy` reads from a `Reader` and writes to a `Writer`."
```

# Small interfaces

- Define an interface where it is used, not where it is implemented.
- Keep it to the methods the code really calls.
- Take an interface, return a concrete type.

## ideia.md

```md
# Small interfaces
- The consumer owns the interface: a function that only needs `Send` declares an interface with `Send`, whatever else the real type can do.
- A small interface is easy to satisfy, so a test can pass a tiny fake instead of the real thing.
- Accept interfaces, return structs: parameters are interfaces, results are concrete types. A caller then sees every field and method, and is not tied to a list you chose.
- `var _ Notifier = (*Mailer)(nil)` asks the compiler to check, at build time, that `*Mailer` has the methods.
- When a method is missing, the error names it.
- Prefer one or two methods per interface, as `io.Reader` has one.
- See the Go proverbs and the docs of `io`, which are full of one-method interfaces.
```

```notes
2 = "The interface lives next to the code that calls it."
4 = "Return the concrete type from the constructor."
5 = "A blank variable that exists only for the check."
```

## consumer.go

```go
package main

import "fmt"

type Notifier interface {
	Send(msg string) error
}

type Mailer struct {
	Sent int
}

var _ Notifier = (*Mailer)(nil)

func (m *Mailer) Send(msg string) error {
	m.Sent++
	fmt.Println("mail:", msg)
	return nil
}

type Fake struct {
	Last string
}

func (f *Fake) Send(msg string) error {
	f.Last = msg
	return nil
}

func Alert(n Notifier, level int) error {
	return n.Send(fmt.Sprint("level ", level))
}

func NewMailer() *Mailer {
	return &Mailer{}
}

func main() {
	m := NewMailer()
	Alert(m, 2)
	f := &Fake{}
	Alert(f, 3)
	fmt.Println(m.Sent, f.Last)
}
```

```output
mail: level 2
1 level 3
```

```notes
5 = "One method is all `Alert` needs."
13 = "A compile-time check that `*Mailer` is a `Notifier`."
21 = "A test fake with one method."
30 = "The parameter is the small interface."
34 = "The constructor returns the concrete type."
```

## missing_method.go

```go
package main

import "fmt"

type Notifier interface {
	Send(msg string) error
	Close() error
}

type Mailer struct{}

func (m *Mailer) Send(msg string) error {
	return nil
}

func main() {
	var n Notifier = &Mailer{}
	fmt.Println(n)
}
```

```output
# command-line-arguments
./missing_method.go:17:19: cannot use &Mailer{} (value of type *Mailer) as Notifier value in variable declaration: *Mailer does not implement Notifier (missing method Close)
```

```notes
7 = "A second method nobody implemented."
17 = "The error names the missing method."
```

## incident_big_interface.log

{{quiz:c2-incident-1}}

# Assertions and type switches

- A type assertion reads the dynamic type out of an interface.
- The two-value form tells you whether it worked.
- A type switch tries several types in turn.

## ideia.md

```md
# Assertions and type switches
- `any` is the interface with no methods, so every value fits in it.
- `x.(T)` asserts that the dynamic type of `x` is `T`. If it is not, the program panics.
- `v, ok := x.(T)` never panics: `ok` is false and `v` is the zero value of `T` when the type is wrong.
- `x.(Interface)` asks whether the dynamic type has some methods, which is a way to probe for an optional ability.
- A `switch t := v.(type)` tries several cases in order, and `t` has the case's type inside each branch. A `case nil` catches an interface that holds nothing.
- Add a `default` so an unexpected type does not slip by.
- See the Go spec, "Type assertions" and "Type switches".
```

```notes
4 = "Use this form when the type is not certain."
6 = "The first case that matches wins."
7 = "Silent drops start with a missing default."
```

## assert.go

```go
package main

import "fmt"

func main() {
	var x any = "gopher"
	s, ok := x.(string)
	n, ok2 := x.(int)
	fmt.Println(s, ok)
	fmt.Println(n, ok2)
	if r, ok := x.(fmt.Stringer); ok {
		fmt.Println("stringer", r)
	} else {
		fmt.Println("not a stringer")
	}
}
```

```output
gopher true
0 false
not a stringer
```

```notes
6 = "A string stored in an `any`."
7 = "The right type: `ok` is true."
8 = "The wrong type: zero value and false."
11 = "Probing for a method instead of a type."
```

## switch.go

```go
package main

import (
	"fmt"
	"time"
)

func describe(v any) string {
	switch t := v.(type) {
	case nil:
		return "nothing"
	case int:
		return fmt.Sprint("int ", t+1)
	case string, []byte:
		return fmt.Sprintf("text %v", t)
	case time.Duration:
		return "wait " + t.String()
	case error:
		return "error " + t.Error()
	default:
		return fmt.Sprintf("other %T", t)
	}
}

func main() {
	for _, v := range []any{nil, 41, "go", 1500 * time.Millisecond, fmt.Errorf("boom"), 2.5} {
		fmt.Println(describe(v))
	}
}
```

```output
nothing
int 42
text go
wait 1.5s
error boom
other float64
```

```notes
9 = "Here `t` is the dynamic type in each case."
10 = "A `nil` case catches an empty interface."
14 = "Two types in one case keep `t` as `any`."
20 = "The default names whatever else arrived."
```

## trap_assertion.go

{{quiz:c3-trap-1}}

## incident_switch.log

{{quiz:c3-incident-1}}

# The typed nil trap

- An interface is nil only when both its type and its value are nil.
- A nil pointer inside an interface makes a non-nil interface.
- Return the literal `nil` when there is no error.

## ideia.md

```md
# The typed nil trap
- An interface value is `nil` only when it has no dynamic type and no value.
- Assigning a nil `*ParseError` to an `error` gives an interface with type `*ParseError` and value nil. Comparing it to `nil` says false.
- The usual cause: a function declares `var perr *ParseError`, fills it only on failure, and ends with `return perr`.
- The fix is to return the literal `nil` on the success path, and the pointer only when there is a real failure.
- `%T` prints the dynamic type, which makes the trap visible.
- Declare the result as `error` and never keep a concrete pointer in a variable that you later return as one.
- See the Go FAQ entry "Why is my nil error value not equal to nil?".
```

```notes
2 = "One half is not enough: both must be empty."
5 = "The success path should say `return nil`."
6 = "`%T` shows the hidden type."
```

## typed_nil.go

```go
package main

import "fmt"

type ParseError struct {
	Line int
}

func (e *ParseError) Error() string {
	return fmt.Sprint("parse error at line ", e.Line)
}

func parse(text string) error {
	var perr *ParseError
	if text == "bad" {
		perr = &ParseError{Line: 3}
	}
	return perr
}

func main() {
	err := parse("fine")
	fmt.Println(err == nil)
	fmt.Printf("%T\n", err)
	if err != nil {
		fmt.Println("treated as a failure")
	}
}
```

```output
false
*main.ParseError
treated as a failure
```

```notes
14 = "A typed pointer variable, nil unless something fails."
18 = "Returns the typed nil on success too."
23 = "Looks like it should be true."
24 = "The type is there even though the pointer is nil."
```

## plain_nil.go

```go
package main

import "fmt"

type ParseError struct {
	Line int
}

func (e *ParseError) Error() string {
	return fmt.Sprint("parse error at line ", e.Line)
}

func parse(text string) error {
	if text == "bad" {
		return &ParseError{Line: 3}
	}
	return nil
}

func main() {
	for _, t := range []string{"fine", "bad"} {
		err := parse(t)
		fmt.Println(err == nil)
		if err != nil {
			fmt.Println(err)
		}
	}
}
```

```output
true
false
parse error at line 3
```

```notes
15 = "A real failure returns the pointer."
17 = "Success returns the literal `nil`."
```

## incident_typed_nil.log

{{quiz:c4-incident-1}}

# Extra: embedding and any

- An interface may list other interfaces, which joins their methods.
- `any` values can be compared, and the dynamic types count.
- Use `any` sparingly: the compiler cannot help once a type is hidden.

## ideia.md

```md
# Embedding and any
- An interface can embed others: `type Store interface { Saver; Loader }` asks for every method of both. `io.ReadWriter` is built this way.
- A value of a bigger interface can be used where a smaller one is asked, since it has all the smaller one's methods.
- Two interface values are equal when their dynamic types are equal and their values are equal. `1` and `1.0` are different types, so they differ.
- Comparing two interface values whose dynamic type cannot be compared, such as a slice, panics at run time.
- `any` removes the compiler's checks: use it for containers and formatting, not for ordinary parameters.
- Larger interfaces are harder to fake: prefer to combine small ones when a caller needs several abilities.
```

```notes
2 = "The combined interface needs all the methods."
4 = "The type is part of what is compared."
6 = "A rule of thumb, not a law."
```

## embed_iface.go

```go
package main

import (
	"bytes"
	"fmt"
	"io"
)

type Saver interface {
	Save(s string)
}

type Loader interface {
	Load() string
}

type Store interface {
	Saver
	Loader
}

type Memory struct {
	data string
}

func (m *Memory) Save(s string) { m.data = s }
func (m *Memory) Load() string  { return m.data }

func main() {
	var s Store = &Memory{}
	s.Save("kept")
	var l Loader = s
	fmt.Println(s.Load(), l.Load())
	var rw io.ReadWriter = &bytes.Buffer{}
	fmt.Fprint(rw, "hi")
	data, _ := io.ReadAll(rw)
	fmt.Println(string(data))
}
```

```output
kept kept
hi
```

```notes
17 = "`Store` is the union of two small interfaces."
32 = "A `Store` fits where a `Loader` is asked."
34 = "`io.ReadWriter` is built the same way."
```

## any_values.go

```go
package main

import "fmt"

func main() {
	var a any = 1
	var b any = 1.0
	var c any = 1
	fmt.Println(a == b, a == c)
	fmt.Printf("%T %T\n", a, b)
}
```

```output
false true
int float64
```

```notes
7 = "An `int` and a `float64` in two `any` values."
9 = "Different types are never equal."
10 = "`%T` shows what is inside."
```
