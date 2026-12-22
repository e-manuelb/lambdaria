+++
title = "Errors as values"
npc = "Master Tobias Returnwell"
hello = [
  "Sit down. Here a failure does not jump over your head: it comes back in your hand, next to the result.",
  "Look at it before you look at anything else, say where it happened, and tell it only once.",
]
after = "Well done. Check first, add context, and let exactly one place write the log."

[techniques.never-discard-an-error]
name = "Never discard an error"
desc = "Every returned error is checked, including the one from a write or a conversion. Do not throw it away with `_`, and do not leave it assigned and unread."

[techniques.add-context-to-a-returned-error]
name = "Add context to a returned error"
desc = "When you pass an error up, say what you were doing and with which value, as in `read config app.toml: ...`."

[techniques.log-or-return-never-both]
name = "Log it or return it, never both"
desc = "An error is handled once. The layers in the middle return it, and the one that decides what to do writes the log."
+++

# The error interface

- `error` is an interface with one method.
- A function returns the result and the error.
- Check `err != nil` right after the call.

## ideia.md

```md
# The error interface
- `error` is a built-in interface with a single method, `Error() string`.
- `errors.New("...")` builds a simple error value from a message.
- A function that can fail returns `(T, error)`: the result first, the error last.
- On failure it usually returns the zero value of `T`. On success the error is `nil`.
- Write `if err != nil` right after the call, and use the result only past that point.
- There are no exceptions to catch: a failure is an ordinary value.
- See the Go docs, "Error handling and Go".
```

```notes
3 = "One method: any type that has it is an error."
5 = "The zero value is a convention, not a promise to use it."
6 = "Error path first, normal path after."
```

## split_bill.go

```go
package main

import (
	"errors"
	"fmt"
)

func split(total, people int) (int, error) {
	if people == 0 {
		return 0, errors.New("nobody at the table")
	}
	return total / people, nil
}

func main() {
	for _, people := range []int{4, 0} {
		share, err := split(120, people)
		if err != nil {
			fmt.Println("error:", err)
			continue
		}
		fmt.Println("share:", share)
	}
}
```

```output
share: 30
error: nobody at the table
```

```notes
10 = "Zero value plus the error."
18 = "Checked before `share` is used."
```

## own_error.go

```go
package main

import "fmt"

type Closed struct{ Shop string }

func (c Closed) Error() string {
	return c.Shop + " is closed"
}

func buy(shop string) error {
	return Closed{Shop: shop}
}

func main() {
	err := buy("bakery")
	fmt.Println(err)
	fmt.Println(err.Error())
}
```

```output
bakery is closed
bakery is closed
```

```notes
7 = "This method makes the type an `error`."
18 = "Printing calls the same method."
```

# Context in the message

- `fmt.Errorf` builds an error with details.
- Lowercase, no final punctuation.
- Say what you were doing.

## ideia.md

```md
# Context in the message
- `fmt.Errorf` works like `Sprintf` and returns an `error`.
- A bare `invalid syntax` does not say which file, field or value failed.
- Add the operation and the value: `read port "80a": ...`. Put the cause last, with `%v`.
- Messages are joined with `: `, so start in lowercase and end without a period.
- Do not write "failed to" at every layer: the chain already reads as a failure.
- Never put a password or a token in a message: errors end up in logs.
- The next master shows `%w`, which also keeps the cause itself.
```

```notes
4 = "`%v` copies the text of the cause."
5 = "A message is often a fragment of a longer one."
7 = "Treat every message as public to your operators."
```

## read_port.go

```go
package main

import (
	"fmt"
	"strconv"
)

func readPort(text string) (int, error) {
	port, err := strconv.Atoi(text)
	if err != nil {
		return 0, fmt.Errorf("read port %q: %v", text, err)
	}
	return port, nil
}

func start(text string) error {
	if _, err := readPort(text); err != nil {
		return fmt.Errorf("start server: %v", err)
	}
	return nil
}

func main() {
	fmt.Println(start("80a"))
}
```

```output
start server: read port "80a": strconv.Atoi: parsing "80a": invalid syntax
```

```notes
11 = "The operation, the value, then the cause."
18 = "Each layer adds only what it knows."
```

## message_style.go

```go
package main

import (
	"errors"
	"fmt"
)

func main() {
	loud := errors.New("Disk is full.")
	quiet := errors.New("disk is full")
	fmt.Println(fmt.Errorf("save photo: %v", loud))
	fmt.Println(fmt.Errorf("save photo: %v", quiet))
}
```

```output
save photo: Disk is full.
save photo: disk is full
```

```notes
9 = "Reads badly in the middle of a sentence."
```

## incident_nightly.log

{{quiz:c2-incident-1}}

# Sentinel errors

- A sentinel is a named error value.
- `io.EOF` marks the end of input.
- Callers compare with the name.

## ideia.md

```md
# Sentinel errors
- A sentinel is an error stored in a package variable, such as `var ErrNotFound = errors.New("not found")`.
- By habit the name starts with `Err`. An upper-case `E` lets other packages use it.
- Each call to `errors.New` makes a distinct value, even with the same text.
- `io.EOF` is the sentinel a reader returns when there is nothing left: an expected end, not a fault.
- Never compare the message text: it may change and nobody warns you.
- `==` works while the value arrives untouched. `errors.Is`, in the next master, also works after wrapping.
- See the docs of the `io` and `errors` packages.
```

```notes
4 = "Declare the sentinel once and reuse it."
6 = "Ask for the end by name."
7 = "Text is for people, values are for code."
```

## find_item.go

```go
package main

import (
	"errors"
	"fmt"
)

var ErrNotFound = errors.New("item not found")

func price(name string) (int, error) {
	prices := map[string]int{"rope": 7}
	p, ok := prices[name]
	if !ok {
		return 0, ErrNotFound
	}
	return p, nil
}

func main() {
	_, err := price("lamp")
	fmt.Println(err == ErrNotFound)
	fmt.Println(err == errors.New("item not found"))
}
```

```output
true
false
```

```notes
8 = "One value, shared by everyone."
22 = "Same text, another value."
```

## read_until_end.go

```go
package main

import (
	"fmt"
	"io"
	"strings"
)

func main() {
	r := strings.NewReader("lantern")
	buf := make([]byte, 3)
	for {
		n, err := r.Read(buf)
		if err == io.EOF {
			break
		}
		if err != nil {
			fmt.Println("read:", err)
			return
		}
		fmt.Printf("%q\n", buf[:n])
	}
}
```

```output
"lan"
"ter"
"n"
```

```notes
14 = "The end is expected: leave the loop."
17 = "Anything else is a real failure."
```

# Handle it once

- Log it or return it, not both.
- `_` hides a failure.
- The compiler will not stop you.

## ideia.md

```md
# Handle it once
- Handling an error means deciding: retry, use a default, give up, or pass it up.
- A layer that passes it up adds context and returns. It does not also log it.
- The top layer logs it once, with the whole story in one line.
- `v, _ := f()` throws the error away, and `v` is used as if all went well.
- A call whose result you ignore entirely, such as `file.Close()`, drops the error too.
- An unused variable does not compile, but a second `err` left unread can slip by.
- `go vet` does not hunt for ignored errors. Linters such as `errcheck` do.
```

```notes
3 = "Return with context, or log: pick one."
5 = "The blank identifier is a silent decision."
8 = "Do not count on `vet` for this."
```

## handle_once.go

```go
package main

import (
	"errors"
	"fmt"
)

func dial() error {
	return errors.New("connection refused")
}

func loadUsers() error {
	if err := dial(); err != nil {
		return fmt.Errorf("load users: %v", err)
	}
	return nil
}

func main() {
	if err := loadUsers(); err != nil {
		fmt.Println("ERROR", err)
	}
}
```

```output
ERROR load users: connection refused
```

```notes
14 = "The middle layer only returns."
21 = "One line in the log, at the top."
```

## dropped_error.go

```go
package main

import (
	"fmt"
	"strconv"
)

func main() {
	limit, _ := strconv.Atoi("5O")
	fmt.Println("limit:", limit)
	checked, err := strconv.Atoi("5O")
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println("limit:", checked)
}
```

```output
limit: 0
strconv.Atoi: parsing "5O": invalid syntax
```

```notes
9 = "The letter O, and the failure is thrown away."
12 = "Here the problem is reported."
```

## trap_sum.go

{{quiz:c4-trap-1}}

## incident_repeated.log

{{quiz:c4-incident-1}}

## incident_export.log

{{quiz:c4-incident-2}}

# Extra: errors are values

- Because errors are values, code can store them.
- Check once after many writes.
- `bufio.Scanner` works this way.

## ideia.md

```md
# Extra: errors are values
- Ten writes in a row would mean ten identical `if err != nil` blocks.
- A small type can keep the first error and skip all later work.
- The caller then checks that field once, at the end.
- `bufio.Scanner` does it: `Scan` returns `false` at the end or on failure, and `Err` tells which.
- `bufio.Writer` also remembers the first write error and reports it from `Flush`.
- Use it when the steps are alike. The check must still happen.
- See the Go docs, "Errors are values".
```

```notes
3 = "The first failure wins."
5 = "A `false` alone does not say why."
7 = "Fewer checks, not zero checks."
```

## sticky_writer.go

```go
package main

import (
	"errors"
	"fmt"
)

type report struct {
	room int
	err  error
}

func (r *report) line(text string) {
	if r.err != nil {
		return
	}
	if r.room == 0 {
		r.err = errors.New("page is full at " + text)
		return
	}
	r.room--
	fmt.Println(text)
}

func main() {
	r := &report{room: 2}
	r.line("title")
	r.line("body")
	r.line("total")
	r.line("signature")
	fmt.Println(r.err)
}
```

```output
title
body
page is full at total
```

```notes
14 = "After a failure, do nothing."
31 = "One check covers every line."
```

## scanner_err.go

```go
package main

import (
	"bufio"
	"fmt"
	"strings"
)

func main() {
	input := "ok\n" + strings.Repeat("x", 70000) + "\nlast"
	sc := bufio.NewScanner(strings.NewReader(input))
	for sc.Scan() {
		fmt.Println(sc.Text())
	}
	if err := sc.Err(); err != nil {
		fmt.Println("scan:", err)
	}
}
```

```output
ok
scan: bufio.Scanner: token too long
```

```notes
12 = "The loop ends quietly on failure too."
15 = "Without this, the lost lines pass unnoticed."
```
