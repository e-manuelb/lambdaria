+++
title = "Types and control flow"
npc = "Master Tavares Lindoso"
hello = [
  "Sit down. Go lets a number wrap around at the edge of its type and says nothing, and it counts a loop from zero.",
  "Let's see the basic types, the constants, the integers that wrap, and the few ways a Go program can turn.",
]
after = "Good. In Go, pick the type that fits the largest value, and say with a conversion what you mean."

[techniques.int-wide-enough-or-big]
name = "Wide enough, or `math/big`"
desc = "An integer past its range wraps with no error, and an unsigned `a - b` wraps at 0. Pick a type that fits the largest value, check before you add, or use `math/big`."

[techniques.multiply-before-integer-division]
name = "Multiply first, or convert, before dividing"
desc = "`/` on two integers drops the fraction, so `3 / 8` is 0. Multiply before you divide, or convert to `float64` first."

[techniques.append-only-iota-enums]
name = "`iota` enums: unknown at 0, new names at the end"
desc = "`iota` numbers the names in order. Keep 0 for \"unknown\", and add a new name only at the end, so a stored number keeps its meaning."
+++

# Basic types and zero values

- Go has `int`, `float64`, `string` and `bool`, and a variable never starts empty.
- `/` between two integers drops the fraction.

## ideia.md

```md
# Basic types and zero values
- The basic types you use every day are `int`, `float64`, `string` and `bool`. `int` is the default for whole numbers and `float64` for fractions.
- A declared variable is never uninitialized. It starts at its zero value: `0`, `0.0`, `""` or `false`.
- `var count int` declares with a type. `var count = 3` takes the type from the value. `count := 3` does the same, and works only inside a function.
- `:=` needs at least one new name on its left. `a, b := 7, 2` declares two.
- `/` between two integers is an integer division: it drops the fraction toward zero, so `-7 / 2` is `-3`. `%` gives the remainder.
- Go never converts between number types for you. Write `float64(done)` to divide with a fraction.
- See the Go spec, "Variables" and "Arithmetic operators".
```

```notes
3 = "No garbage values: an unset variable has a known value."
6 = "Two integers give an integer, always."
7 = "A conversion is written out, in the open."
```

## zero_values.go

```go
package main

import "fmt"

func main() {
	var count int
	var price float64
	var name string
	var ready bool
	fmt.Println(count, price, ready)
	fmt.Printf("%q %T\n", name, name)
}
```

```output
0 0 false
"" string
```

```notes
6 = "`count` is never set, so it is 0."
10 = "The zero values of a number and a bool."
11 = "`%q` shows the empty string between quotes. `%T` shows the type."
```

## declare.go

```go
package main

import "fmt"

func main() {
	var done int = 3
	total := 8
	percent := done * 100 / total
	wrong := done / total * 100
	ratio := float64(done) / float64(total)
	fmt.Println(percent, wrong)
	fmt.Printf("%.3f %T\n", ratio, ratio)
	a, b := 7, 2
	fmt.Println(a/b, a%b, -a/b)
}
```

```output
37 0
0.375 float64
3 1 -3
```

```notes
6 = "`var` with the type written out."
8 = "Multiply first: 300 / 8 is 37."
9 = "Divide first: 3 / 8 is 0, and 0 times 100 is 0."
10 = "Convert before dividing to keep the fraction."
14 = "`7 / 2` is 3 with remainder 1. `-7 / 2` is -3."
```

## incidente-percentual.log

{{quiz:c1-incident-1}}

# Constants and iota

- A constant is fixed at compile time, and the compiler checks its size.
- `iota` numbers the names of an enumeration.

## ideia.md

```md
# Constants and `iota`
- `const` names a value fixed at compile time. A constant is never changed, and it cannot hold a value that is known only at run time.
- An untyped constant such as `const Limit = 1 << 40` has no type yet. It takes the type of the place that uses it, as long as the value fits.
- A typed constant such as `const Step int32 = 7` keeps its type, so it does not mix with an `int64`.
- Constant arithmetic is exact and checked by the compiler. A constant that does not fit its target type does not compile.
- `iota` counts the lines of a `const ( ... )` block from 0. A line with no expression repeats the one above.
- `_ = iota` throws a value away. `1 << (10 * iota)` builds powers of 1024.
- Put an "unknown" name at 0, so an unset value means "nothing chosen". Add new names at the end: a name inserted in the middle shifts every value after it.
- See the Go blog, "Constants".
```

```notes
3 = "No type yet: it can become an `int64` or a `float64`."
4 = "The type is part of a typed constant."
6 = "A bare name repeats `iota` with its new count."
8 = "A stored 2 must keep meaning the same thing."
```

## constants.go

```go
package main

import "fmt"

type Level int

const (
	LevelUnknown Level = iota
	LevelInfo
	LevelWarn
	LevelError
)

const (
	_  = iota
	KB = 1 << (10 * iota)
	MB
)

const Limit = 1 << 40

func main() {
	var ratio float64 = Limit
	var size int64 = Limit
	fmt.Println(LevelUnknown, LevelWarn, LevelError)
	fmt.Println(KB, MB)
	fmt.Println(ratio, size)
	const typed int32 = 7
	fmt.Printf("%T %T\n", typed, Limit)
}
```

```output
0 2 3
1024 1048576
1.099511627776e+12 1099511627776
int32 int
```

```notes
8 = "`iota` is 0 on the first line: unknown comes first."
15 = "`_` throws the 0 away."
16 = "`1 << 10` is 1024."
20 = "No type: it fits an `int`, an `int64` or a `float64`."
23 = "Used as a `float64`."
24 = "Used as an `int64`. The same constant, two types."
29 = "The typed constant keeps `int32`. The untyped one becomes `int`."
```

## overflow.go

```go
package main

import "fmt"

const Limit = 1 << 40

func main() {
	var small int32 = Limit
	fmt.Println(small)
}
```

```output
# command-line-arguments
./overflow.go:8:20: cannot use Limit (untyped int constant 1099511627776) as int32 value in variable declaration (overflows)
```

```notes
5 = "An untyped constant, too big for 32 bits."
8 = "The compiler refuses this line: the value overflows."
```

## incidente-status.log

{{quiz:c2-incident-1}}

# Fixed-size integers and conversions

- Integers wrap around at the edge of their type, with no error.
- Number types never convert by themselves.

## ideia.md

```md
# Fixed-size integers and conversions
- Go has `int8`, `int16`, `int32`, `int64`, their unsigned twins `uint8` to `uint64`, and `int` and `uint`, as wide as the machine word: 64 bits on a 64-bit machine.
- An integer that goes past its range wraps around, silently: `int8` 127 plus 1 is -128. There is no panic and no warning. Only a constant is checked, at compile time.
- An unsigned value wraps at 0: `uint8` 0 minus 1 is 255. So `a - b` on unsigned numbers is a danger when `b` can be larger.
- There is no implicit widening. `int32 + int64` does not compile: write `int64(items) + extra`.
- A conversion to a smaller integer keeps the low bits. From a float to an integer it drops the fraction toward zero: `int(f)` is -3 for `f = -3.9`.
- `math.MaxInt64` and `math.MinInt64` name the limits. Dividing an integer variable by zero panics. A float divided by zero gives `+Inf`.
- A `float64` is a binary float: `0.1 + 0.2` is `0.30000000000000004`. The constant `0.1 + 0.2` is exact, so it is `0.3`. Keep money in whole cents.
- See the Go spec, "Numeric types" and "Conversions".
```

```notes
3 = "The size of the type is the only guard."
5 = "Convert on purpose, at the place that needs it."
8 = "Two variables drift. Two constants do not."
```

## wrap.go

```go
package main

import (
	"fmt"
	"math"
)

func main() {
	var small int8 = 127
	small++
	var stock uint8 = 0
	stock--
	big := int64(math.MaxInt64)
	big++
	fmt.Println(small, stock, big)
	a, b := 0.1, 0.2
	fmt.Println(a+b, 0.1+0.2)
	f := 3.9
	n := 300
	fmt.Println(int(f), int(-f), int8(n), uint8(n))
}
```

```output
-128 255 -9223372036854775808
0.30000000000000004 0.3
3 -3 44 44
```

```notes
10 = "127 plus 1 wraps to the lowest value."
12 = "0 minus 1 wraps to the highest value."
14 = "The same at 64 bits, with no panic."
17 = "The sum of two variables drifts. The constant sum is exact."
20 = "The fraction is dropped toward zero. 300 does not fit 8 bits, so its low bits stay."
```

## mismatch.go

```go
package main

import "fmt"

func main() {
	var items int32 = 5
	var extra int64 = 2
	fmt.Println(items + extra)
}
```

```output
# command-line-arguments
./mismatch.go:8:14: invalid operation: items + extra (mismatched types int32 and int64)
```

```notes
8 = "Two different integer types do not add."
```

## incidente-saldo.log

{{quiz:c3-incident-1}}

## armadilha-contador.go

{{quiz:c3-trap-1}}

# Control flow

- `for` is the only loop keyword, and `switch` stops at the first match.
- `break` leaves the nearest `switch` or loop, or a labeled one.

## ideia.md

```md
# Control flow
- `if` takes no parentheses, and its braces are required. A short statement may come first: `if left := budget - spent; left < 0 {`. Then `left` lives only in the `if` and its `else`.
- `for` is the only loop keyword. It has three forms: `for i := 0; i < n; i++`, `for cond {`, and `for {`, which runs until a `break` or a `return`.
- Since Go 1.22, `for i := range n` counts from 0 to n-1. `for range n` just repeats n times.
- `switch` runs the first matching case and stops. No `break` is needed, and no case runs into the next unless it ends with `fallthrough`. A case may list values: `case 6, 7:`.
- `switch {` with no tag is the same as `switch true {`: each case is a condition.
- `break` inside a `switch` leaves only the switch. To leave an outer loop, put a label before it and write `break outer`.
- See the Go spec, "For statements" and "Switch statements", and the Go 1.22 release notes.
```

```notes
2 = "The scope of `left` is the `if` and its `else`."
4 = "The count stops one short of n."
5 = "The reverse of C: stopping is the default."
7 = "The label names the loop to leave."
```

## loops.go

```go
package main

import "fmt"

func main() {
	sum := 0
	for i := 0; i < 4; i++ {
		sum += i
	}
	n := 1
	for n < 50 {
		n *= 3
	}
	count := 0
	for range 5 {
		count++
	}
	for i := range 3 {
		sum += i * 10
	}
	for {
		n--
		if n%10 == 0 {
			break
		}
	}
	fmt.Println(sum, n, count)
	if left := n - 5; left > 0 {
		fmt.Println("left", left)
	} else {
		fmt.Println("none", left)
	}
}
```

```output
36 80 5
left 75
```

```notes
7 = "The classic form: start, condition, step."
11 = "Only a condition: the `while` of other languages."
15 = "Go 1.22: `range 5` repeats five times."
18 = "`i` takes 0, 1 and 2."
21 = "No condition: runs until the `break`."
28 = "`left` exists only in the `if` and its `else`."
```

## switches.go

```go
package main

import "fmt"

func main() {
	for temp := 5; temp <= 35; temp += 15 {
		switch {
		case temp < 10:
			fmt.Println(temp, "cold")
		case temp < 30:
			fmt.Println(temp, "mild")
		default:
			fmt.Println(temp, "hot")
		}
	}
	for step := range 3 {
		switch step {
		case 0:
			fmt.Println("step 0")
		case 1:
			fmt.Println("step 1")
			fallthrough
		case 2:
			fmt.Println("step 2 body")
		}
	}
outer:
	for row := 1; row <= 3; row++ {
		for col := 1; col <= 3; col++ {
			if row*col == 4 {
				fmt.Println("found", row, col)
				break outer
			}
		}
	}
}
```

```output
5 cold
20 mild
35 hot
step 0
step 1
step 2 body
step 2 body
found 2 2
```

```notes
7 = "No tag: each case is a condition."
10 = "Only the first true case runs."
22 = "`fallthrough` is written out. Without it, case 1 stops here."
32 = "Leaves the outer loop, not only the inner one."
```

## armadilha-semana.go

{{quiz:c4-trap-1}}

# Extra: one loop, and math/big

- Go has no `while`, only `for`.
- When a number must not wrap, check first or use `math/big`.

## ideia.md

```md
# Extra: one loop, and `math/big`
- Go has no `while` and no `do...while`. `for` does all the looping, so there is one keyword to read and one way to write each loop.
- When an integer must never wrap, you have two tools: check before the operation, or use `math/big`.
- The check: `balance > math.MaxInt64-deposit` is true when the sum would not fit. The subtraction cannot wrap while `deposit` is not negative.
- `math/big` has `big.Int`, a whole number of any size. It has no operators: `total.Mul(total, x)` multiplies and stores the product in `total`. It is slower than `int64`, so use it where exactness matters.
- `fmt.Println` prints a `*big.Int` as its digits.
- See pkg.go.dev, `math/big`.
```

```notes
4 = "The subtraction is the safe side of the test."
5 = "Methods instead of operators."
```

## checked.go

```go
package main

import (
	"fmt"
	"math"
)

func main() {
	balance := int64(math.MaxInt64 - 5)
	deposit := int64(10)
	if balance > math.MaxInt64-deposit {
		fmt.Println("would overflow")
	} else {
		balance += deposit
	}
	fmt.Println(balance)
}
```

```output
would overflow
9223372036854775802
```

```notes
9 = "Five below the largest `int64`."
11 = "True when the sum would not fit."
12 = "The deposit is refused and the balance stays."
```

## big_numbers.go

```go
package main

import (
	"fmt"
	"math/big"
)

func main() {
	total := big.NewInt(1)
	var wrapped int64 = 1
	for i := int64(1); i <= 25; i++ {
		total.Mul(total, big.NewInt(i))
		wrapped *= i
	}
	fmt.Println(total)
	fmt.Println(wrapped)
}
```

```output
15511210043330985984000000
7034535277573963776
```

```notes
9 = "A `big.Int` that starts at 1."
12 = "`Mul` stores the product in `total`."
13 = "The same product in an `int64` wraps."
16 = "A wrong number, and no error."
```
