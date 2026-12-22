+++
title = "Generics"
npc = "Master Tobias Mold"
hello = [
  "Come in. In this workshop one mold serves many metals, as long as you say which metals it can take.",
  "You will learn to write the mold, to choose what it accepts and to tell when you need no mold at all.",
]
after = "Good work. Let the compiler infer the types, ask in the constraint only for what the body uses, and prefer an interface when only behavior varies."

[techniques.constrain-with-tilde-for-named-types]
name = "Use ~ for named types"
desc = "Write `~int64` in the constraint when types such as `type ID int64` must pass too. Without `~`, only the exact type gets in."

[techniques.require-comparable-for-keys]
name = "Require comparable for keys"
desc = "Constrain the key with `comparable` and a concrete type, so the compiler rejects slices before the program runs, instead of using `any`."

[techniques.interface-over-generic-for-behavior]
name = "An interface when only behavior varies"
desc = "If the body only calls methods, take an interface. Keep a type parameter for when the type must show up in the result or in the data."
+++

# Type parameters

- `[T any]` declares a type parameter before the ordinary parameters.
- The compiler usually infers the type from the arguments.

## ideia.md

```md
# Type parameters
- A generic function declares types in square brackets: `func Map[T, U any](s []T, f func(T) U) []U`.
- `any` is the constraint that accepts every type.
- At the call, the type comes from the arguments: this is type inference.
- With no argument to reveal it, write the type: `Zero[bool]()`.
- `var z T` is the zero value of the type, whatever it is.
- See the Go blog, "An Introduction To Generics".
```

```notes
3 = "`any` is an alias of `interface{}`."
5 = "Here the compiler has nothing to infer from."
```

## mapping.go

```go
package main

import (
	"fmt"
	"strings"
)

func Map[T, U any](s []T, f func(T) U) []U {
	out := make([]U, 0, len(s))
	for _, v := range s {
		out = append(out, f(v))
	}
	return out
}

func main() {
	words := []string{"go", "rust"}
	fmt.Println(Map(words, strings.ToUpper))
	fmt.Println(Map(words, func(w string) int { return len(w) }))
}
```

```output
[GO RUST]
[2 4]
```

```notes
8 = "Input `T`, output `U`."
18 = "`T` and `U` are both inferred as `string`."
19 = "Now `U` is `int`."
```

## inference.go

```go
package main

import "fmt"

func Zero[T any]() T {
	var z T
	return z
}

func First[T any](s []T) T {
	if len(s) == 0 {
		return Zero[T]()
	}
	return s[0]
}

func main() {
	fmt.Println(First([]int{7, 8}))
	fmt.Printf("%q\n", First([]string{}))
	fmt.Println(Zero[float64](), Zero[bool]())
}
```

```output
7
""
0 false
```

```notes
5 = "No ordinary parameter, only the result."
12 = "The type is passed along."
```

# Constraints

- A constraint is an interface: it says which types get in.
- `comparable` allows `==`; `cmp.Ordered` allows `<`.
- `~int` accepts the types whose underlying type is `int`.

## ideia.md

```md
# Constraints
- The body may only do what every type in the constraint allows.
- `int | float64` is a union: either of the two.
- `~float64` includes `type Celsius float64`; plain `float64` does not.
- `comparable` is for map keys and `==`.
- `cmp.Ordered` gathers integers, floats and strings.
- See the Go blog, "All your comparable types".
```

```notes
4 = "The tilde speaks of the underlying type."
5 = "It also covers `!=`."
```

## constraints.go

```go
package main

import (
	"cmp"
	"fmt"
)

type Number interface {
	~int | ~float64
}

type Celsius float64

func Total[T Number](s []T) (sum T) {
	for _, v := range s {
		sum += v
	}
	return sum
}

func Largest[T cmp.Ordered](a, b T) T {
	if a > b {
		return a
	}
	return b
}

func Same[T comparable](a, b T) bool { return a == b }

func main() {
	fmt.Println(Total([]Celsius{1.5, 2}))
	fmt.Println(Largest("ant", "bee"), Same(3, 4))
}
```

```output
3.5
bee false
```

```notes
8 = "A constraint can be declared with a name."
9 = "With the tilde, named types get in."
14 = "The named result starts at zero."
28 = "Only `==` and `!=` here."
```

## missing_tilde.go

```go
package main

import "fmt"

type Celsius float64

func Half[T float64](v T) T {
	return v / 2
}

func main() {
	var c Celsius = 30
	fmt.Println(Half(c))
}
```

```output
# command-line-arguments
./missing_tilde.go:13:18: Celsius does not satisfy float64 (possibly missing ~ for float64 in float64)
```

```notes
7 = "The union has no tilde."
13 = "The error shows up at the call."
```

## trap_cents.go

{{quiz:c2-trap-1}}

## incident_key.log

{{quiz:c2-incident-1}}

# Generic types and methods

- A type can have parameters too: `Stack[T]`.
- Since Go 1.27, a method can declare its own.

## ideia.md

```md
# Generic types and methods
- `type Stack[T any] struct` works for any element; `Stack[string]` is a concrete type.
- A method repeats the parameter name in the receiver: `func (s *Stack[T]) Push(v T)`.
- Go 1.27 added generic methods: `func (b Box[T]) Apply[U any](...)`.
- An interface cannot declare a method with type parameters, and a generic method does not satisfy an interface method.
- See the Go 1.27 release notes.
```

```notes
3 = "The receiver uses `T` without repeating the constraint."
4 = "Before 1.27 this needed a plain function."
```

## stack.go

```go
package main

import "fmt"

type Stack[T any] struct {
	items []T
}

func (s *Stack[T]) Push(v T) {
	s.items = append(s.items, v)
}

func (s *Stack[T]) Pop() (T, bool) {
	var zero T
	if len(s.items) == 0 {
		return zero, false
	}
	v := s.items[len(s.items)-1]
	s.items = s.items[:len(s.items)-1]
	return v, true
}

func main() {
	var s Stack[string]
	s.Push("a")
	s.Push("b")
	v, ok := s.Pop()
	fmt.Println(v, ok)
	fmt.Printf("%T\n", s)
}
```

```output
b true
main.Stack[string]
```

```notes
5 = "The user picks the element."
13 = "Also reports whether there was anything."
24 = "A generic type must be instantiated."
29 = "The name includes the type argument."
```

## generic_method.go

```go
package main

import (
	"fmt"
	"strconv"
)

type Box[T any] struct {
	value T
}

func (b Box[T]) Apply[U any](f func(T) U) Box[U] {
	return Box[U]{f(b.value)}
}

func main() {
	n := Box[int]{21}
	text := n.Apply(strconv.Itoa)
	double := n.Apply(func(v int) int { return v * 2 })
	fmt.Printf("%q %d\n", text.value, double.value)
}
```

```output
"21" 42
```

```notes
12 = "`U` belongs to the method only."
18 = "`U` is inferred as `string`."
19 = "Another call, another `U`."
```

## incident_interface.log

{{quiz:c3-incident-1}}

# Self-reference and limits

- Since Go 1.26, a constraint can name the type itself.
- If only behavior varies, an interface is enough.

## ideia.md

```md
# Self-reference and limits
- `type Ordered[T Ordered[T]] interface { Less(T) bool }` asks for types that compare with themselves.
- A function constrained to `Ordered[T]` returns the same type it received, not an interface.
- If the body only calls methods, take the interface: values of different types fit in one slice.
- If each type needs different code, two plain functions are clearer.
- See the Go blog, "When To Use Generics".
```

```notes
2 = "New since Go 1.26."
4 = "Each value brings its own method."
```

## self_reference.go

```go
package main

import "fmt"

type Ordered[T Ordered[T]] interface {
	Less(T) bool
}

type Version struct{ major, minor int }

func (v Version) Less(o Version) bool {
	if v.major != o.major {
		return v.major < o.major
	}
	return v.minor < o.minor
}

func Oldest[T Ordered[T]](first T, rest ...T) T {
	for _, v := range rest {
		if v.Less(first) {
			first = v
		}
	}
	return first
}

func main() {
	fmt.Println(Oldest(Version{1, 4}, Version{1, 2}, Version{2, 0}))
}
```

```output
{1 2}
```

```notes
5 = "The interface refers to itself."
11 = "The argument has the receiver's type."
28 = "A version comes out, not an interface."
```

## behavior_only.go

```go
package main

import "fmt"

type Shape interface {
	Area() int
}

type Square struct{ side int }
type Rect struct{ w, h int }

func (s Square) Area() int { return s.side * s.side }
func (r Rect) Area() int   { return r.w * r.h }

func Sum(shapes []Shape) (total int) {
	for _, s := range shapes {
		total += s.Area()
	}
	return total
}

func main() {
	fmt.Println(Sum([]Shape{Square{2}, Rect{2, 3}}))
}
```

```output
10
```

```notes
15 = "One slice can mix shapes."
23 = "No type parameter was needed."
```

## incident_helper.log

{{quiz:c4-incident-1}}

# Extra: inside and aliases

- The compiler shares code among types of the same shape.
- A type alias can be generic too.

## ideia.md

```md
# Extra: inside and aliases
- Go compiles generics by GC shape: types alike in memory can share code, with a dictionary that says which type it is.
- It is an implementation detail: measure before assuming generic code is faster or slower.
- `type Set[T comparable] = map[T]struct{}` is a generic alias (Go 1.24).
- An alias creates no new type: it is the same type under another name.
```

```notes
4 = "With `=`, it is an alias."
5 = "So you cannot declare methods on it."
```

## alias.go

```go
package main

import "fmt"

type Set[T comparable] = map[T]struct{}

func Add[T comparable](s Set[T], v T) {
	s[v] = struct{}{}
}

func main() {
	seen := Set[string]{}
	Add(seen, "go")
	Add(seen, "go")
	fmt.Println(len(seen))
	fmt.Printf("%T\n", seen)
}
```

```output
1
map[string]struct {}
```

```notes
5 = "An alias with a type parameter."
16 = "`%T` shows the type behind the alias."
```
