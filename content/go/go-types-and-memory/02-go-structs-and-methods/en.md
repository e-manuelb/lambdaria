+++
title = "Structs and methods"
npc = "Master Estela Campo"
hello = [
  "Come in. A struct is a box with labelled compartments, and a method is a verb that box knows.",
  "Name the compartments when you fill them, and decide early whether a verb works on a copy or on the box itself.",
]
after = "Well done. Name your fields in a literal, give mutating methods a pointer receiver, and never copy a struct that holds a lock."

[techniques.keyed-literal-over-positional]
name = "Keyed literals over positional ones"
desc = "Write `Rate{Limit: 100, Burst: 5}` instead of `Rate{100, 5}`. A keyed literal survives a reordered struct, and a missing field is a visible zero."

[techniques.pointer-receiver-when-mutating]
name = "A pointer receiver when a method mutates"
desc = "A value receiver works on a copy, so its changes vanish. Give a method `*T` as receiver when it changes the struct, and keep all methods of one type on the same kind."

[techniques.never-copy-a-struct-with-a-lock]
name = "Never copy a struct that holds a lock"
desc = "A copied `sync.Mutex` is a second lock that protects nothing. Pass such a struct by pointer, give its methods pointer receivers, and let `go vet` catch the rest."
+++

# Structs

- A struct groups named fields of any types.
- A keyed literal names the fields, and the rest start at zero.
- `==` compares structs when all their fields can be compared.

## ideia.md

```md
# Structs
- `type Point struct { X, Y int }` groups named fields. A struct is a value: copying it copies every field.
- A literal can name the fields, `Point{X: 1, Y: 2}`, or list them by position, `Point{1, 2}`. The positional form must give every field, in order.
- A keyed literal may leave fields out, and they start at their zero value. If someone reorders the struct, a keyed literal still means the same thing.
- A nested struct is a field like any other: `Rect{Max: Point{X: 4, Y: 5}}`.
- `==` on structs compares field by field, and it works when every field type can be compared. A struct with a slice field cannot be compared, and the compiler says so.
- `%+v` prints a struct with its field names, which helps when you debug.
- See the Go spec, "Struct types" and "Composite literals".
```

```notes
3 = "Positional literals break silently when fields move."
4 = "Omitted fields are zero, never garbage."
6 = "Slices, maps and functions cannot be compared with `==`."
7 = "The plus flag adds the names."
```

## literals.go

```go
package main

import "fmt"

type Point struct {
	X, Y int
}

type Rect struct {
	Min, Max Point
	Name     string
}

func main() {
	a := Point{X: 1, Y: 2}
	b := Point{1, 2}
	r := Rect{Max: Point{X: 4, Y: 5}, Name: "box"}
	fmt.Println(a == b, a == Point{Y: 2})
	fmt.Printf("%+v\n", r)
}
```

```output
true false
{Min:{X:0 Y:0} Max:{X:4 Y:5} Name:box}
```

```notes
15 = "A keyed literal."
16 = "A positional literal: both fields, in order."
17 = "`Min` is left out, so it is the zero `Point`."
18 = "Same values, so equal. The second has `X` at zero."
```

## not_comparable.go

```go
package main

import "fmt"

type Tags struct {
	Names []string
}

func main() {
	a := Tags{Names: []string{"x"}}
	b := Tags{Names: []string{"x"}}
	fmt.Println(a == b)
}
```

```output
# command-line-arguments
./not_comparable.go:12:14: invalid operation: a == b (struct containing []string cannot be compared)
```

```notes
12 = "A slice inside the struct makes `==` illegal."
```

## incident_positional.log

{{quiz:c1-incident-1}}

# Methods and receivers

- A method is a function with a receiver before its name.
- A value receiver works on a copy.
- A pointer receiver can change the struct.

## ideia.md

```md
# Methods and receivers
- `func (w Wallet) Show() string` declares a method on `Wallet`. The part in front of the name is the receiver.
- A value receiver gets a copy of the struct, like any other argument, so a change inside is lost.
- A pointer receiver, `func (w *Wallet) Add(n int)`, gets the address, so the method can change the caller's struct.
- On a variable you may call either kind: `w.Add(10)` means `(&w).Add(10)` when `w` can be addressed.
- The method set of `Wallet` holds the value-receiver methods only. The method set of `*Wallet` holds both. This matters for interfaces: a `Wallet` value does not satisfy an interface that asks for a pointer-receiver method.
- Keep one kind per type: if any method needs a pointer receiver, give them all one.
- See the Go spec, "Method declarations" and "Method sets".
```

```notes
3 = "The change happens on a copy."
5 = "Go takes the address for you when it can."
6 = "An interface is a list of methods (next master)."
7 = "Mixing kinds makes the type hard to reason about."
```

## receivers.go

```go
package main

import "fmt"

type Wallet struct {
	Coins int
}

func (w Wallet) Show() string {
	return fmt.Sprint(w.Coins, " coins")
}

func (w *Wallet) Add(n int) {
	w.Coins += n
}

func main() {
	w := Wallet{Coins: 5}
	w.Add(10)
	fmt.Println(w.Show())
	p := &w
	p.Add(1)
	fmt.Println(p.Show())
}
```

```output
15 coins
16 coins
```

```notes
9 = "A value receiver: reads a copy."
13 = "A pointer receiver: changes the real struct."
19 = "`w` is addressable, so this is `(&w).Add(10)`."
22 = "A pointer may call a value method too."
```

## method_set_error.go

```go
package main

import "fmt"

type Adder interface {
	Add(n int)
}

type Wallet struct {
	Coins int
}

func (w *Wallet) Add(n int) {
	w.Coins += n
}

func main() {
	var a Adder = Wallet{}
	a.Add(1)
	fmt.Println("done")
}
```

```output
# command-line-arguments
./method_set_error.go:18:16: cannot use Wallet{} (value of struct type Wallet) as Adder value in variable declaration: Wallet does not implement Adder (method Add has pointer receiver)
```

```notes
5 = "The interface asks for an `Add` method."
13 = "`Add` belongs to `*Wallet`, not to `Wallet`."
18 = "A `Wallet` value is not enough: use `&Wallet{}`."
```

## trap_receivers.go

{{quiz:c2-trap-1}}

# Embedding

- A struct may hold another struct without a field name.
- Its fields and methods are promoted to the outer type.
- This is composition, not inheritance.

## ideia.md

```md
# Embedding
- A field with only a type, as in `type Dog struct { Animal; Breed string }`, embeds `Animal`. The field is named `Animal`.
- The fields and methods of `Animal` are promoted: `d.Name` means `d.Animal.Name`, and `d.Describe()` calls the method of `Animal`.
- Since Go 1.27 a literal may use a promoted field as a key: `Dog{Name: "Rex"}`. Before, the literal had to write `Dog{Animal: Animal{Name: "Rex"}}`.
- This is composition: `Dog` has an `Animal`, it is not a kind of `Animal`, and a `Dog` is not accepted where an `Animal` is asked.
- If the outer type declares a method with the same name, the outer one wins. The inner one is still reachable by its full path, `d.Animal.Describe()`.
- Two embedded types with the same field name make `d.Name` ambiguous, and the compiler refuses it.
- See the Go spec, "Struct types" and "Selectors", and the Go docs, "Effective Go", on embedding.
```

```notes
4 = "Promoted keys need Go 1.27."
5 = "No inheritance: no substitution."
6 = "A silent change if the outer name is new."
```

## embed.go

```go
package main

import "fmt"

type Animal struct {
	Name string
	Legs int
}

func (a Animal) Describe() string {
	return fmt.Sprint(a.Name, " has ", a.Legs, " legs")
}

type Dog struct {
	Animal
	Breed string
}

func main() {
	d := Dog{Name: "Rex", Legs: 4, Breed: "collie"}
	fmt.Println(d.Name, d.Animal.Name)
	fmt.Println(d.Describe())
}
```

```output
Rex Rex
Rex has 4 legs
```

```notes
15 = "No field name: `Dog` embeds `Animal`."
20 = "Promoted keys in a literal: Go 1.27."
21 = "Both paths reach the same field."
22 = "The method of `Animal`, called on the dog."
```

## clash.go

```go
package main

import "fmt"

type Animal struct {
	Name string
}

func (a Animal) Describe() string {
	return "animal " + a.Name
}

type Dog struct {
	Animal
	Breed string
}

func (d Dog) Describe() string {
	return "dog " + d.Breed
}

func main() {
	d := Dog{Animal: Animal{Name: "Rex"}, Breed: "collie"}
	fmt.Println(d.Describe())
	fmt.Println(d.Animal.Describe())
}
```

```output
dog collie
animal Rex
```

```notes
18 = "`Dog` declares its own `Describe`."
24 = "The outer method wins."
25 = "The full path reaches the inner one."
```

## incident_shadowed_method.log

{{quiz:c3-incident-1}}

# Constructors and the zero value

- A constructor is a plain function, by habit `NewX`.
- A good zero value is ready to use without one.
- A struct with a lock must travel by pointer.

## ideia.md

```md
# Constructors and the zero value
- Go has no constructors. By habit a function called `NewCounter` builds the value, checks it and returns it, often as a pointer.
- Aim for a useful zero value: `var buf bytes.Buffer` and `var mu sync.Mutex` work at once, with no setup.
- A struct that holds a `sync.Mutex` must not be copied: the copy is a second lock that protects nothing. Pass it by pointer and give its methods pointer receivers.
- `go vet` has a check, `copylocks`, that reports a lock passed or received by value.
- A constructor is needed when the zero value is not valid, such as a field that must not be empty or a map that must exist.
- See the Go docs, "Effective Go", on constructors, and the output of `go vet help copylocks`.
```

```notes
3 = "The zero value is part of the design."
4 = "The usual cause: a value receiver on such a struct."
5 = "The check is on by default in `go vet`."
```

## ready_zero.go

```go
package main

import (
	"bytes"
	"fmt"
	"sync"
)

type Counter struct {
	mu sync.Mutex
	n  int
}

func (c *Counter) Inc() {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.n++
}

func NewCounter(start int) *Counter {
	return &Counter{n: start}
}

func main() {
	var log bytes.Buffer
	log.WriteString("start;")
	c := NewCounter(10)
	c.Inc()
	var z Counter
	z.Inc()
	fmt.Fprintf(&log, "c=%d z=%d", c.n, z.n)
	fmt.Println(log.String())
}
```

```output
start;c=11 z=1
```

```notes
14 = "Pointer receiver: the lock stays in one place."
20 = "The constructor, by habit."
25 = "A zero `Buffer` is ready to write."
29 = "A zero `Counter`, with an unlocked lock, also works."
```

## copied_lock.go

```go
package main

import (
	"fmt"
	"sync"
)

type Counter struct {
	mu sync.Mutex
	n  int
}

func (c Counter) Value() int {
	return c.n
}

func main() {
	c := &Counter{n: 3}
	fmt.Println(c.Value())
}
```

```output
copied_lock.go:13:9: Value passes lock by value: command-line-arguments.Counter contains sync.Mutex
```

```notes
13 = "A value receiver copies the struct, and the lock with it."
```

## incident_copied_lock.log

{{quiz:c4-incident-1}}

# Extra: tags and layout

- A tag is a string after a field, read by packages such as `encoding/json`.
- Field order changes the size of a struct.
- Both are details to know, not to tune early.

## ideia.md

```md
# Tags and layout
- A struct tag is a raw string after a field type, written between back quotes, as in `json:"name"`. The compiler ignores it, and packages such as `encoding/json` read it.
- `json:"note,omitempty"` leaves the field out of the output when it holds the zero value.
- The CPU wants each field at an address that fits its size, so the compiler inserts padding. A `bool` before an `int64` leaves seven unused bytes.
- Putting the large fields first often shrinks a struct. On a 64-bit system, `unsafe.Sizeof` shows the size in bytes.
- Do this only for a type with very many values; for the rest, order fields to be read well.
- See the Go docs, "Effective Go", on struct tags, and pkg.go.dev `encoding/json` and `unsafe`.
```

```notes
2 = "Back quotes make a raw string."
4 = "Padding is wasted room between fields."
5 = "Clarity first, bytes second."
```

## tags.go

```go
package main

import (
	"encoding/json"
	"fmt"
)

type Player struct {
	Name string `json:"name"`
	HP   int    `json:"hp"`
	Note string `json:"note,omitempty"`
}

func main() {
	data, err := json.Marshal(Player{Name: "Mira", HP: 30})
	fmt.Println(string(data), err)
}
```

```output
{"name":"Mira","hp":30} <nil>
```

```notes
9 = "The key in the JSON is taken from the tag."
11 = "An empty `Note` is dropped."
```

## padding.go

```go
package main

import (
	"fmt"
	"unsafe"
)

type Loose struct {
	A bool
	B int64
	C bool
}

type Tight struct {
	B int64
	A bool
	C bool
}

func main() {
	fmt.Println(unsafe.Sizeof(Loose{}), unsafe.Sizeof(Tight{}))
}
```

```output
24 16
```

```notes
9 = "A small field, then a big one: padding after `A`."
15 = "The big field first, the small ones together."
21 = "Bytes on a 64-bit system."
```
