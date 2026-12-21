+++
title = "Wrapping and inspecting errors"
npc = "Mistress Odile Chainwright"
hello = [
  "A message tells a person what happened. A chain lets the program ask what happened, link by link.",
  "Keep the links your callers need, and cut the ones that strangers should never see.",
]
after = "Well done. Wrap to add context, ask with `Is` and `As`, and decide on purpose what leaves your walls."

[techniques.match-wrapped-errors-with-is]
name = "Match wrapped errors with Is"
desc = "Ask `errors.Is(err, ErrX)` instead of `err == ErrX`. It walks the whole chain, so adding context with `%w` does not break the test."

[techniques.extract-typed-errors-with-as]
name = "Extract typed errors with As"
desc = "When you need the fields of an error, use `errors.AsType` or `errors.As`, which find that type anywhere in the chain. Do not parse the message."

[techniques.hide-internal-causes-at-the-boundary]
name = "Hide internal causes at the boundary"
desc = "What leaves for a client is a message you chose. Log the internal cause, and do not send it or wrap it for outsiders."
+++

# Wrapping with %w

- `%w` keeps the cause inside the new error.
- The result is a chain of errors.
- `%v` keeps only the text.

## ideia.md

```md
# Wrapping with %w
- `fmt.Errorf("load: %w", err)` builds an error whose message includes the cause and that also holds it.
- Each wrap adds a link: the chain goes from your context down to the first failure.
- `errors.Unwrap(err)` returns the next link, or `nil` when there is none. You seldom call it yourself.
- With `%v` the text looks the same, but the chain ends there.
- Wrapping is a promise: callers may test for the cause, so changing it can break them.
- Use `%v` when the cause is a private detail, such as which database you use.
- A cause sent to a client can reveal tables, hosts and paths. Log it, and answer with your own words.
- See the Go docs, "Working with Errors in Go 1.13".
```

```notes
3 = "The context first, the cause last."
6 = "`%v` cuts the chain on purpose."
9 = "The log is private, the reply is not."
```

## wrap_chain.go

```go
package main

import (
	"errors"
	"fmt"
)

func main() {
	root := errors.New("card expired")
	charge := fmt.Errorf("charge: %w", root)
	order := fmt.Errorf("order 7: %w", charge)
	fmt.Println(order)
	for e := order; e != nil; e = errors.Unwrap(e) {
		fmt.Println("-", e)
	}
}
```

```output
order 7: charge: card expired
- order 7: charge: card expired
- charge: card expired
- card expired
```

```notes
11 = "A second link over the first."
13 = "Walks the chain to its end."
```

## wrap_or_not.go

```go
package main

import (
	"errors"
	"fmt"
)

var ErrLocked = errors.New("account locked")

func main() {
	kept := fmt.Errorf("login: %w", ErrLocked)
	cut := fmt.Errorf("login: %v", ErrLocked)
	fmt.Println(kept)
	fmt.Println(cut)
	fmt.Println(errors.Unwrap(kept))
	fmt.Println(errors.Unwrap(cut))
}
```

```output
login: account locked
login: account locked
account locked
<nil>
```

```notes
12 = "Same text as above, no link."
16 = "Nothing underneath."
```

## incident_api_reply.log

{{quiz:c1-incident-1}}

# Is, As and AsType

- `errors.Is` looks for a value.
- `errors.AsType` looks for a type.
- Both walk the whole chain.

## ideia.md

```md
# Is, As and AsType
- `errors.Is(err, ErrNotFound)` is true if any link of the chain is that value.
- `==` looks only at the outermost error, so one wrap makes it false.
- A custom error type carries data. `errors.As(err, &target)` finds a link of the target type and stores it.
- The target must be a non-nil pointer to a variable, or `As` panics.
- Since Go 1.26, `errors.AsType[T](err)` returns the value and a `bool`, with no variable to declare first.
- A type assertion such as `err.(*T)` also looks only at the outermost error.
- See the docs of `errors` and the "Go 1.26 Release Notes".
```

```notes
3 = "Value test: use it for sentinels."
5 = "Type test: use it when you need the fields."
7 = "The type goes between the brackets."
```

## match_is.go

```go
package main

import (
	"errors"
	"fmt"
	"io/fs"
	"os"
)

func readRules() error {
	_, err := os.ReadFile("rules.txt")
	if err != nil {
		return fmt.Errorf("read rules: %w", err)
	}
	return nil
}

func main() {
	err := readRules()
	fmt.Println(err == fs.ErrNotExist)
	fmt.Println(errors.Is(err, fs.ErrNotExist))
}
```

```output
false
true
```

```notes
13 = "One wrap around the system error."
21 = "Found deeper in the chain."
```

## as_type.go

```go
package main

import (
	"errors"
	"fmt"
)

type StockError struct {
	Item string
	Left int
}

func (e *StockError) Error() string {
	return "not enough " + e.Item
}

func main() {
	err := fmt.Errorf("sell: %w", &StockError{Item: "rope", Left: 2})
	if se, ok := errors.AsType[*StockError](err); ok {
		fmt.Println(se.Item, se.Left)
	}
	var target *StockError
	if errors.As(err, &target) {
		fmt.Println(target)
	}
}
```

```output
rope 2
not enough rope
```

```notes
19 = "Go 1.26: value and `ok` in one call."
23 = "The older form, through a pointer."
```

## incident_retry.log

{{quiz:c2-incident-1}}

# Custom error types

- A struct can carry the facts of a failure.
- Return plain `nil` for success.
- `go vet` catches one `%w` mistake.

## ideia.md

```md
# Custom error types
- A custom error type is any type with `Error() string`, usually a struct with fields such as a line or a status.
- With a pointer receiver, only `*T` is an `error`. With a value receiver, both `T` and `*T` are.
- Give the type an `Unwrap() error` method and it joins the chain.
- A function that returns `error` must return a literal `nil` on success: a nil `*T` inside the interface is not `nil`.
- With a value receiver, `%w` given `&e` wraps the pointer, so `errors.Is` against the value fails.
- Since Go 1.27, `go vet` reports that case.
- See the "Go 1.27 Release Notes".
```

```notes
4 = "The receiver decides which type is the error."
6 = "The typed nil from the interfaces master."
8 = "Vet catches it before it runs."
```

## line_error.go

```go
package main

import (
	"errors"
	"fmt"
	"strconv"
)

type LineError struct {
	Line  int
	Cause error
}

func (e *LineError) Error() string {
	return fmt.Sprintf("line %d: %v", e.Line, e.Cause)
}

func (e *LineError) Unwrap() error { return e.Cause }

func parse(line int, text string) error {
	if _, err := strconv.Atoi(text); err != nil {
		return &LineError{Line: line, Cause: err}
	}
	return nil
}

func main() {
	err := parse(3, "ten")
	fmt.Println(err)
	fmt.Println(errors.Is(err, strconv.ErrSyntax))
	fmt.Println(parse(4, "10") == nil)
}
```

```output
line 3: strconv.Atoi: parsing "ten": invalid syntax
true
true
```

```notes
18 = "Makes the cause reachable."
24 = "A literal `nil`, not a nil pointer."
```

## wrap_pointer.go

```go
package main

import (
	"errors"
	"fmt"
)

type Expired struct{ Days int }

func (e Expired) Error() string {
	return fmt.Sprintf("expired %d days ago", e.Days)
}

func main() {
	cause := Expired{Days: 3}
	err := fmt.Errorf("renew: %w", &cause)
	fmt.Println(errors.Is(err, cause))
}
```

```output
wrap_pointer.go:16:28: %w wants operand of error type Expired, not pointer type *Expired (defeats errors.Is)
```

```notes
10 = "A value receiver."
16 = "Vet rejects the `&` here."
```

## trap_validate.go

{{quiz:c3-trap-1}}

# Many errors at once

- `errors.Join` groups several errors.
- `%w` may appear more than once.
- `Is` searches every branch.

## ideia.md

```md
# Many errors at once
- `errors.Join(a, b)` returns one error that holds both. Its message has one line per error.
- `Join` drops `nil` arguments, and returns `nil` if all are `nil`.
- So collect failures in a slice and return `errors.Join(errs...)` at the end.
- `fmt.Errorf` also accepts two `%w` verbs, and the new error holds both causes.
- The chain becomes a tree. `errors.Is` and `errors.As` search all of it.
- `errors.Unwrap` returns `nil` for such an error, so use `Is` or `As`.
- See the docs of `errors`, function `Join`.
```

```notes
4 = "All `nil` means success."
6 = "Two causes under one context."
8 = "`Unwrap` follows one link only."
```

## join_all.go

```go
package main

import (
	"errors"
	"fmt"
)

var (
	ErrNoName = errors.New("name is empty")
	ErrNoSeat = errors.New("no seat chosen")
)

func check(name string, seat int) error {
	var errs []error
	if name == "" {
		errs = append(errs, ErrNoName)
	}
	if seat == 0 {
		errs = append(errs, ErrNoSeat)
	}
	return errors.Join(errs...)
}

func main() {
	err := check("", 0)
	fmt.Println(err)
	fmt.Println(errors.Is(err, ErrNoSeat))
	fmt.Println(check("Bia", 4))
}
```

```output
name is empty
no seat chosen
true
<nil>
```

```notes
21 = "One error, or `nil` if the slice is empty."
27 = "Looks in every branch."
```

## two_causes.go

```go
package main

import (
	"errors"
	"fmt"
)

func main() {
	primary := errors.New("primary down")
	backup := errors.New("backup down")
	err := fmt.Errorf("save: %w; %w", primary, backup)
	fmt.Println(err)
	fmt.Println(errors.Is(err, primary), errors.Is(err, backup))
	fmt.Println(errors.Unwrap(err))
}
```

```output
save: primary down; backup down
true true
<nil>
```

```notes
11 = "Both causes are kept."
14 = "Prints `<nil>` here."
```

## incident_signup.log

{{quiz:c4-incident-1}}

# Extra: errors in a library

- Exported errors are part of the API.
- Offer a value, a type or a behavior.
- Export as little as callers need.

## ideia.md

```md
# Extra: errors in a library
- A sentinel such as `ErrNotFound` answers "which case?" and carries no data.
- An exported type answers "what exactly?": callers read its fields.
- A behavior interface answers "can I retry?" without naming any concrete type.
- Declare it as `interface { error; Temporary() bool }` and look for it with `errors.AsType`.
- Whatever you export, callers will depend on it, so changing it breaks them.
- Wrap another library's error with `%w` only if you want to promise it.
- See the Go docs, "Working with Errors in Go 1.13".
```

```notes
3 = "The cheapest thing to offer."
5 = "The caller depends on a method, not on a type."
8 = "Exporting is promising."
```

## retry_behavior.go

```go
package main

import (
	"errors"
	"fmt"
)

type busy struct{}

func (busy) Error() string   { return "server busy" }
func (busy) Temporary() bool { return true }

type temporary interface {
	error
	Temporary() bool
}

func worthRetrying(err error) bool {
	t, ok := errors.AsType[temporary](err)
	return ok && t.Temporary()
}

func main() {
	fmt.Println(worthRetrying(fmt.Errorf("send: %w", busy{})))
	fmt.Println(worthRetrying(errors.New("bad password")))
}
```

```output
true
false
```

```notes
13 = "The behavior the caller asks about."
19 = "An interface works as the target type."
```

## public_face.go

```go
package main

import (
	"errors"
	"fmt"
)

var ErrUnavailable = errors.New("catalog unavailable")

func find() error {
	cause := errors.New("dial db.internal:5432: refused")
	fmt.Println("log:", cause)
	return ErrUnavailable
}

func main() {
	err := find()
	fmt.Println("reply:", err)
}
```

```output
log: dial db.internal:5432: refused
reply: catalog unavailable
```

```notes
12 = "Details stay on your side."
13 = "Callers get a stable, safe value."
```
