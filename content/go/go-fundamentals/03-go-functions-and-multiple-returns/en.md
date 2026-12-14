+++
title = "Functions and results"
npc = "Master Nilo Retorno"
hello = [
  "Come in. A function is a small counter: you hand over a ticket, you get something back.",
  "In Go it may be more than one thing, and the names you pick decide what the next reader understands.",
]
after = "Well done. Check the ok of a lookup, return values you can see, and assign with = when you mean the outer name."

[techniques.check-ok-on-lookup]
name = "Check ok on a lookup"
desc = "A missing map key gives the zero value, the same as a stored zero. Take `value, ok := m[key]` and test `ok`, so absence is never mistaken for a value."

[techniques.explicit-return-over-naked]
name = "Explicit return over naked return"
desc = "Name results to document them, but in anything longer than a few lines write `return a, b` with the values in view, so no reader scrolls to find what comes back."

[techniques.assign-not-redeclare-in-inner-block]
name = "Assign, do not redeclare, in an inner block"
desc = "Inside an `if` or a loop, `:=` makes a new variable that hides the outer one. Declare the outer name first with `var` and update it with `=`."
+++

# Functions and multiple results

- `func` declares a function, with typed parameters and a result type.
- A function may return several values, and the caller takes them all.
- `_` throws one away on purpose.

## ideia.md

```md
# Functions and multiple results
- `func name(params) result` declares a function: `func area(width, height int) int`. Parameters in a row of one type share it.
- A function may return several values: write the types in parentheses, `(int, int)`, and send them with `return a, b`.
- The caller takes them all: `q, r := divmod(17, 5)`.
- The blank identifier `_` receives a value you do not need: `_, rest := divmod(40, 7)`.
- A variable that is declared and never used does not compile, so `_` says "ignored on purpose".
- Arguments match parameters by position, never by name: two `string` parameters swapped at a call still compile.
- See the Go spec, "Function declarations", and the Go docs, "Effective Go", on multiple return values.
```

```notes
3 = "Two results are written in parentheses."
5 = "`_` is not a variable: nothing is stored."
7 = "The compiler checks the types and the count, nothing else."
```

## divide.go

```go
package main

import "fmt"

func divmod(a, b int) (int, int) {
	return a / b, a % b
}

func area(width, height int) int {
	return width * height
}

func main() {
	q, r := divmod(17, 5)
	fmt.Println(q, r)
	_, rest := divmod(40, 7)
	fmt.Println(rest)
	fmt.Println(area(3, 4))
}
```

```output
3 2
5
12
```

```notes
5 = "A function that gives back two `int` values."
14 = "Both results are taken at once."
16 = "Only the remainder is kept."
```

## unused_part.go

```go
package main

import "fmt"

func divmod(a, b int) (int, int) {
	return a / b, a % b
}

func main() {
	q, r := divmod(17, 5)
	fmt.Println(q)
}
```

```output
# command-line-arguments
./unused_part.go:10:5: declared and not used: r
```

```notes
10 = "`r` is taken here and never read: the compiler refuses the program."
```

## incident_swap.log

{{quiz:c1-incident-1}}

# value, ok and (T, error)

- `value, ok := m[key]` tells a missing key from a stored zero.
- A function that can fail returns `(T, error)`.
- `nil` as the error means success.

## ideia.md

```md
# value, ok and (T, error)
- A map such as `map[string]int` is a lookup table (island 3). `m[key]` reads the value stored under `key`.
- A key that is missing gives the zero value of the type, so `0` may mean "stored zero" or "not there".
- `value, ok := m[key]` adds a second result: `ok` is `true` when the key exists. Test `ok`, not the value.
- A function that can fail returns `(T, error)`. `error` is a built-in type, and `nil` means no error.
- On failure return the zero value of `T` and a real error: `return 0, errors.New("odd number")`.
- The caller tests `err != nil` before it uses the value. Island 4 goes deep.
- See the Go spec, "Index expressions", and the Go docs, "Effective Go", on errors.
```

```notes
3 = "A stored zero and a missing key give the same value: only `ok` tells them apart."
4 = "`ok` is the name by habit, and the second result is a `bool`."
7 = "Do not use the first result until the error has been checked."
```

## lookup.go

```go
package main

import "fmt"

func main() {
	prices := map[string]int{"sword": 120, "shield": 80}
	price, ok := prices["sword"]
	fmt.Println(price, ok)
	price, ok = prices["bow"]
	fmt.Println(price, ok)
	fmt.Println(prices["axe"])
}
```

```output
120 true
0 false
0
```

```notes
7 = "`ok` is `true`: the key is in the map."
10 = "Missing key: the zero value and `false`."
11 = "Without `ok`, a missing key looks like a stored `0`."
```

## half.go

```go
package main

import (
	"errors"
	"fmt"
)

func half(n int) (int, error) {
	if n%2 != 0 {
		return 0, errors.New("odd number")
	}
	return n / 2, nil
}

func main() {
	h, err := half(8)
	fmt.Println(h, err)
	h, err = half(7)
	fmt.Println(h, err)
}
```

```output
4 <nil>
0 odd number
```

```notes
8 = "Two results: the value and an `error`."
10 = "Failure: a zero value and a new error."
12 = "Success: the value and `nil`."
17 = "A `nil` error prints as `<nil>`."
```

## incident_zero_discount.log

{{quiz:c2-incident-1}}

# Named results and variadics

- Results may have names, and a bare `return` sends them back.
- Prefer an explicit `return` unless the function is tiny.
- `nums ...int` takes any number of values, and `list...` spreads a slice.

## ideia.md

```md
# Named results and variadics
- Results may have names, as in `(sum, diff int)`. They start as zero values and work like local variables.
- A bare `return` sends back their current values. This is a naked return.
- Names document the results, as in `(q int, ok bool)`. A naked return with nothing assigned sends zero values.
- In a function longer than a few lines, write `return a, b`: the reader sees what comes back without scrolling.
- A named result hidden by `:=` in an inner block makes a bare `return` fail to compile.
- The last parameter may be variadic: `nums ...int`. Inside, `nums` is a slice, and `range` walks it.
- A call may pass none or many values, as in `sum()` and `sum(1, 2, 3)`.
- To pass a slice you already have, add three dots: `sum(list...)`. Without them the slice is not an `int` and the call does not compile.
- See the Go spec, "Return statements" and "Passing arguments to ... parameters".
```

```notes
2 = "Named results are declared by the signature, already set to zero."
3 = "The naked return is fine when the function fits on one screen."
7 = "A slice is a growing list of one type, taught in island 3."
9 = "The dots go after the name at the call, and before the type in the signature."
```

## named.go

```go
package main

import "fmt"

func stats(a, b int) (sum, diff int) {
	sum = a + b
	diff = a - b
	return
}

func ratio(a, b int) (q int, ok bool) {
	if b == 0 {
		return
	}
	return a / b, true
}

func main() {
	s, d := stats(9, 4)
	fmt.Println(s, d)
	fmt.Println(ratio(20, 4))
	fmt.Println(ratio(20, 0))
}
```

```output
13 5
5 true
0 false
```

```notes
5 = "`sum` and `diff` exist from the first line, both `0`."
8 = "A naked return sends `sum` and `diff` back."
13 = "Nothing was assigned: the zero values return."
15 = "An explicit return puts the values in view."
21 = "One call with several results may feed another call."
```

## variadic.go

```go
package main

import "fmt"

func sum(nums ...int) int {
	total := 0
	for _, n := range nums {
		total += n
	}
	return total
}

func main() {
	fmt.Println(sum())
	fmt.Println(sum(1, 2, 3))
	list := []int{4, 5, 6}
	fmt.Println(sum(list...))
}
```

```output
0
6
15
```

```notes
5 = "Inside, `nums` is a slice of `int`."
14 = "No arguments at all: `nums` is empty."
17 = "The three dots spread the slice into separate arguments."
```

# Scope and shadowing

- A name lives from its declaration to the end of its block.
- `:=` in an inner block makes a new variable, even with an old name.
- To update the outer one, use `=`.

## ideia.md

```md
# Scope and shadowing
- Every pair of braces is a block, and a name lives from its declaration to the end of its block.
- `:=` always declares. In an inner block it makes a new variable, even if an outer one has that name: the new one shadows it.
- Inside the block the inner name wins. After the block the outer one is back, unchanged.
- `=` assigns to a variable that exists. To update the outer one, use `=`.
- The classic bug: `var err error` outside, then `_, err := load()` inside an `if`. The inner `err` is tested, the outer one stays `nil`.
- The compiler accepts it when every name is used, so the program runs and goes wrong without a message.
- The fix: declare the name first with `var` and assign with `=` inside the block.
- See the Go spec, "Declarations and scope" and "Short variable declarations".
```

```notes
3 = "Same name, new variable: the outer one is hidden, not changed."
5 = "The rule of thumb: `:=` means new, `=` means existing."
6 = "A lost error is the most common victim."
7 = "Legal Go, so the compiler says nothing."
```

## shadow.go

```go
package main

import "fmt"

func main() {
	level := 1
	if level > 0 {
		level := 5
		fmt.Println("inside:", level)
	}
	fmt.Println("outside:", level)
}
```

```output
inside: 5
outside: 1
```

```notes
6 = "The outer `level`."
8 = "A second `level`, only inside this `if`."
11 = "The outer `level` was never touched."
```

## err_shadow.go

```go
package main

import (
	"errors"
	"fmt"
)

func load(fail bool) (string, error) {
	if fail {
		return "", errors.New("disk offline")
	}
	return "ok", nil
}

func check(fail bool) error {
	var err error
	if fail {
		_, err := load(fail)
		if err != nil {
			fmt.Println("logging:", err)
		}
	}
	return err
}

func main() {
	fmt.Println(check(true))
}
```

```output
logging: disk offline
<nil>
```

```notes
16 = "The outer `err`: it is what `check` returns."
18 = "`:=` here makes a new `err`, since the block is new."
19 = "This test reads the inner `err`."
23 = "The outer `err` is still `nil`: the failure is lost."
```

## shadow_trap.go

{{quiz:c4-trap-1}}

## incident_shadow.log

{{quiz:c4-incident-1}}

# Extra: functions are values

- A function has a type, and a name without parentheses is a value of it.
- Functions can be passed, returned and stored in a map.
- `go vet` does not flag shadowing by default.

## ideia.md

```md
# Functions are values
- A function has a type, such as `func(int) int`: one `int` in, one `int` out.
- A function name without parentheses is a value: `f := double`, and then `f(4)` calls it.
- A function can be a parameter, as in `apply(square, 5)`, and a result, as in `adder(3)`.
- A function written inline, with no name, is a function literal. It keeps the variables around it, such as `step`: that is a closure.
- Functions can be map values, and the lookup uses `value, ok` as before. Calling a nil function value panics.
- Shadowing is legal Go, so the default `go vet` stays quiet about it. A separate `shadow` analyzer exists for those who want it, and reading every inner `:=` carefully costs nothing.
- See the Go spec, "Function types" and "Function literals".
```

```notes
2 = "The type lists the parameter types, then the result type."
3 = "No parentheses means no call: the value itself."
5 = "Closures get their full lesson later."
6 = "A nil function value has nothing to run."
```

## func_values.go

```go
package main

import "fmt"

func double(n int) int {
	return n * 2
}

func square(n int) int {
	return n * n
}

func apply(f func(int) int, n int) int {
	return f(n)
}

func adder(step int) func(int) int {
	return func(n int) int {
		return n + step
	}
}

func main() {
	f := double
	fmt.Println(f(4))
	fmt.Println(apply(square, 5))
	add3 := adder(3)
	fmt.Println(add3(10))
}
```

```output
8
25
13
```

```notes
13 = "A parameter whose type is a function."
17 = "The result is a function, too."
18 = "A function literal, which keeps `step` from the call to `adder`."
24 = "No parentheses: `f` holds the function."
```

## op_table.go

```go
package main

import "fmt"

func main() {
	ops := map[string]func(int, int) int{
		"add": func(a, b int) int { return a + b },
		"mul": func(a, b int) int { return a * b },
	}
	op, ok := ops["mul"]
	fmt.Println(ok, op(3, 4))
	_, ok = ops["pow"]
	fmt.Println(ok)
}
```

```output
true 12
false
```

```notes
6 = "A map from a name to a function of two `int` values."
10 = "`ok` tells whether the name is in the table."
12 = "A missing name gives `false`, and the function value is `nil`."
```
