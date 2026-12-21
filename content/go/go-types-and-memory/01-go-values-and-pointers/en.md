+++
title = "Values and pointers"
npc = "Master Tavares Aponta"
hello = [
  "Welcome. Before anything else, know this: in Go you hand over a copy, unless you hand over an address.",
  "Learn which of the two you are giving, and half of the surprises of this island never happen to you.",
]
after = "Well done. Pass a pointer when the function must change your value, look before you follow one, and keep plain values when nothing is shared."

[techniques.pass-a-pointer-to-mutate]
name = "Pass a pointer to mutate"
desc = "A function gets a copy of every argument. To let it change the caller's value, pass its address with `&x` and take `*T` as the parameter."

[techniques.check-nil-before-dereference]
name = "Check for nil before you dereference"
desc = "A nil pointer points at nothing, and reading through it panics. When a function may return `nil`, test `p != nil` before you use `p.Field` or `*p`."

[techniques.pointer-only-when-it-must-share]
name = "A pointer only when it must share"
desc = "Use a pointer for mutation, for a value that may be absent, or for a big struct that you measured. Small values travel as plain copies, and maps and slices already share."
+++

# Everything is a copy

- Go passes every argument by value.
- A struct or an array given to a function is copied.
- Changing the copy leaves the original alone.

## ideia.md

```md
# Everything is a copy
- Go passes every argument by value: the function receives its own copy of what you hand over.
- A struct is copied whole. A function that changes a field of its copy leaves the caller's struct as it was.
- An array such as `[3]int` is a value too, and it is copied element by element. Slices are another story (island 3).
- `b := a` copies in the same way, so `a` and `b` are two separate values from then on.
- A method is a function with one extra parameter written before its name, the receiver: `func (p Player) Rename()`. The receiver is copied like any other argument. The next master teaches methods.
- See the Go spec, "Calls", on how parameters are initialized, and the Go docs, "Effective Go", on pointers versus values.
```

```notes
2 = "The copy is private to the function."
3 = "A copy of the whole struct, not a link to it."
6 = "The receiver is just a parameter with a special place."
```

## copy_struct.go

```go
package main

import "fmt"

type Player struct {
	Name string
	HP   int
}

func heal(p Player) {
	p.HP += 50
	fmt.Println("inside heal:", p.HP)
}

func main() {
	hero := Player{Name: "Mira", HP: 30}
	heal(hero)
	fmt.Println("after heal:", hero.HP)
	twin := hero
	twin.HP = 1
	fmt.Println(hero.HP, twin.HP)
}
```

```output
inside heal: 80
after heal: 30
30 1
```

```notes
10 = "`p` is a copy of what the caller passed."
11 = "Only the copy changes."
17 = "The call hands `heal` a copy of `hero`."
19 = "`twin` is another copy."
```

## copy_array.go

```go
package main

import "fmt"

func zero3(a [3]int) {
	a[0] = 0
	a[1] = 0
	a[2] = 0
	fmt.Println("inside:", a)
}

func main() {
	scores := [3]int{7, 8, 9}
	zero3(scores)
	fmt.Println("outside:", scores)
}
```

```output
inside: [0 0 0]
outside: [7 8 9]
```

```notes
5 = "The parameter is a whole array, copied on the call."
15 = "The caller's array still has its numbers."
```

## incident_config.log

{{quiz:c1-incident-1}}

## trap_receiver.go

{{quiz:c1-trap-1}}

# Pointers

- `&x` is the address of `x`, and `*p` follows a pointer.
- A function that gets `*T` can change the caller's value.
- `new` makes a variable and returns its address.

## ideia.md

```md
# Pointers
- `&x` is the address of the variable `x`. A variable that holds an address has a pointer type: the address of an `int` is a `*int`.
- `*p` follows the pointer: it reads the variable `p` points to, and `*p = 20` writes to it.
- A function that takes `*Player` can change the caller's struct: the caller writes `heal(&hero)`.
- On a pointer to a struct, `p.HP` is short for `(*p).HP`: Go follows the pointer for you.
- Two pointers are equal when they point to the same variable, not when the values match.
- `new(T)` makes a variable of type `T` with its zero value and returns its address. Since Go 1.26, `new` also takes an expression: `new(7)` makes an `int` that starts at 7.
- See the Go spec, "Address operators" and "Allocation", and the Go docs, "Go 1.26 Release Notes".
```

```notes
3 = "The same `*` writes types and follows pointers."
5 = "No `->` operator in Go: the dot works on both."
6 = "Pointer equality compares places."
7 = "`new(7)` needs Go 1.26 or later."
```

## pointer_basics.go

```go
package main

import "fmt"

func main() {
	x := 10
	p := &x
	*p = 20
	fmt.Println(x, *p)
	q := &x
	fmt.Println(p == q)
	y := 20
	fmt.Println(p == &y)
}
```

```output
20 20
true
false
```

```notes
7 = "`p` holds the address of `x`."
8 = "Writing through `p` changes `x`."
11 = "Same variable, so the pointers are equal."
13 = "`y` holds the same number but lives elsewhere."
```

## change_through.go

```go
package main

import "fmt"

type Player struct {
	Name string
	HP   int
}

func heal(p *Player) {
	p.HP += 50
}

func main() {
	hero := Player{Name: "Mira", HP: 30}
	heal(&hero)
	fmt.Println(hero.HP)
	count := new(int)
	*count += 3
	fmt.Println(*count)
	level := new(7)
	fmt.Println(*level)
}
```

```output
80
3
7
```

```notes
10 = "The parameter is a pointer to a `Player`."
11 = "Follows the pointer: the caller's struct changes."
16 = "The caller passes the address."
18 = "`new(int)` starts at zero."
21 = "A Go 1.26 form: a new `int` that starts at 7."
```

# A nil pointer

- A pointer that points at nothing is `nil`.
- Reading through it panics and stops the program.
- Test `p != nil` before you follow a pointer.

## ideia.md

```md
# A nil pointer
- The zero value of a pointer is `nil`: it points at nothing.
- Following a nil pointer, with `p.HP` or `*p`, panics at run time with "invalid memory address or nil pointer dereference". The program stops with exit code 2, and `go run` adds the line `exit status 2`.
- The panic prints a stack: read the first frame after `goroutine N [running]:` to find the line that crashed.
- A function that returns a pointer often returns `nil` for "not found", and the caller has to test it.
- `if p != nil { ... }` is the guard. Write it where the pointer can be absent, not everywhere.
- A pointer that nobody ever sets stays `nil`, and the compiler does not warn about it.
- See the Go spec, "Run-time panics", and the Go docs, "Effective Go", on pointers.
```

```notes
3 = "The compiler cannot know which pointers will be nil."
4 = "Read the stack from the top."
6 = "Guard at the boundary where `nil` may arrive."
```

## nil_panic.go

```go
package main

import "fmt"

type Player struct {
	Name string
	HP   int
}

func find(players map[string]*Player, name string) *Player {
	return players[name]
}

func main() {
	players := map[string]*Player{"mira": {Name: "Mira", HP: 30}}
	fmt.Println(find(players, "mira").HP)
	fmt.Println(find(players, "zed").HP)
}
```

```output
30
panic: runtime error: invalid memory address or nil pointer dereference
[signal SIGSEGV: segmentation violation code=0x0 addr=0x0 pc=0x0]

goroutine N [running]:
main.main()
	nil_panic.go:17 +0x0
exit status 2
```

```notes
11 = "A missing name gives the zero value of the type: `nil`."
16 = "Fine: the player exists."
17 = "No player named `zed`: this line panics."
```

## nil_check.go

```go
package main

import "fmt"

type Player struct {
	Name string
	HP   int
}

func describe(p *Player) string {
	if p == nil {
		return "nobody"
	}
	return fmt.Sprint(p.Name, " has ", p.HP, " HP")
}

func main() {
	var absent *Player
	fmt.Println(describe(absent))
	fmt.Println(describe(&Player{Name: "Mira", HP: 30}))
}
```

```output
nobody
Mira has 30 HP
```

```notes
11 = "The guard comes first."
12 = "Nothing to follow, so the function answers without it."
18 = "A declared pointer with no value is `nil`."
```

## incident_nil.log

{{quiz:c3-incident-1}}

# When to use a pointer

- Use one to mutate, to mean "no value", or for a big struct.
- Small values travel better as copies.
- Maps and slices already share their contents.

## ideia.md

```md
# When to use a pointer
- Use a pointer when the function must change the caller's value. That is the first and best reason.
- Use one when "no value" must differ from the zero value: a `*int` that is `nil` means unset, while `0` is a real number.
- Use one for a big struct, when copying it again and again is a cost you measured. A struct of a few fields is cheap to copy.
- Do not use one for small values such as `int`, `bool` or a short struct: the copy is as cheap, and no one can change it from afar.
- A map already points at its data, so a function that writes into a map changes the caller's map. The elements of a slice are shared in the same way (island 3 shows the rest).
- When in doubt, start with a plain value, and move to a pointer when you need sharing.
- See the Go docs, "Effective Go", on pointers versus values.
```

```notes
3 = "Zero and absent are different facts."
4 = "Measure before you decide."
6 = "A write into the map is seen by everyone who holds it."
```

## optional_field.go

```go
package main

import "fmt"

type Settings struct {
	Name   string
	Volume *int
}

func show(s Settings) {
	if s.Volume == nil {
		fmt.Println(s.Name, "volume: not set")
		return
	}
	fmt.Println(s.Name, "volume:", *s.Volume)
}

func main() {
	muted := 0
	show(Settings{Name: "default"})
	show(Settings{Name: "muted", Volume: &muted})
	show(Settings{Name: "loud", Volume: new(11)})
}
```

```output
default volume: not set
muted volume: 0
loud volume: 11
```

```notes
7 = "A pointer field can say \"not set\"."
11 = "`nil` means the player never chose a volume."
21 = "A real `0`, which is not the same as unset."
```

## shared.go

```go
package main

import "fmt"

func restock(stock map[string]int) {
	stock["rope"] = 10
}

func bump(levels []int) {
	levels[0] = 99
}

func main() {
	stock := map[string]int{"rope": 1}
	restock(stock)
	fmt.Println(stock["rope"])
	levels := []int{1, 2, 3}
	bump(levels)
	fmt.Println(levels)
}
```

```output
10
[99 2 3]
```

```notes
6 = "A write into a map the caller also holds."
10 = "A write into a slice element: the caller sees it."
```

## incident_retries.log

{{quiz:c4-incident-1}}

# Extra: stack and heap

- A local variable normally lives in the function's frame.
- If its address outlives the call, the compiler moves it to the heap.
- So returning `&local` is safe in Go.

## ideia.md

```md
# Stack and heap
- A local variable normally lives in the function's frame, on the stack, and the frame is gone when the function returns.
- In some languages returning the address of a local variable is a bug. In Go it is safe: the compiler sees that the address outlives the call and puts the variable on the heap, where the garbage collector looks after it.
- You never choose between stack and heap: the compiler decides, by a step called escape analysis.
- Each call makes its own variable, so two calls give two different pointers.
- Island 8 shows how to see the decision and what it costs.
- See the Go docs, "Go FAQ", the question on stack or heap allocation.
```

```notes
3 = "The collector frees it when nobody points at it."
4 = "Escape analysis is the compiler's name for the decision."
```

## return_local.go

```go
package main

import "fmt"

type Counter struct{ N int }

func newCounter(start int) *Counter {
	c := Counter{N: start}
	return &c
}

func main() {
	a := newCounter(1)
	b := newCounter(100)
	a.N++
	fmt.Println(a.N, b.N, a == b)
}
```

```output
2 100 false
```

```notes
8 = "`c` is a local variable."
9 = "Its address leaves the function, and that is fine."
14 = "Two calls, two separate counters."
```
