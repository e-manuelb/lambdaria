+++
title = "Slices and maps"
npc = "Master Quiteria Slicewright"
hello = [
  "Come in. A slice is a small window onto an array, and two windows may look at the same wall.",
  "Know who shares what, never trust the order of a map, and your lists will stop surprising you.",
]
after = "Well done. Copy what you hand out, make a map before you write to it, and sort the keys when order matters."

[techniques.copy-before-handing-out-a-subslice]
name = "Copy before handing out a sub-slice"
desc = "A sub-slice shares the backing array, so a later `append` or write can change the original. Return `slices.Clone(s[a:b])`, or cap it with `s[a:b:b]` when only appends must be kept out."

[techniques.initialize-map-before-writing]
name = "Make a map before you write to it"
desc = "A nil map can be read, but a write to it panics. Create it with `make` or a literal, for example in the constructor of the struct that holds it."

[techniques.never-trust-map-order]
name = "Never trust map iteration order"
desc = "`range` over a map visits the keys in a random order. When order matters, range over `slices.Sorted(maps.Keys(m))`."
+++

# Arrays and slices

- An array has a fixed length that is part of its type.
- A slice is a window onto an array: pointer, length, capacity.
- `make` can set the capacity up front.

## ideia.md

```md
# Arrays and slices
- An array such as `[3]int` has a fixed length, and the length is part of the type. Assigning it copies every element.
- A slice, written `[]int`, is a small value with three parts: a pointer into an array, a length and a capacity.
- `len(s)` is how many elements the slice shows. `cap(s)` is how many fit from its first element to the end of the array.
- Copying a slice copies those three parts, not the elements.
- `make([]int, 0, 100)` gives length 0 and capacity 100: room to add without moving.
- `s[a:b]` is a new window onto the same array, from index `a` up to but not including `b`.
- See the Go docs, "Go Slices: usage and internals".
```

```notes
3 = "Three small fields, whatever the size of the data."
4 = "Capacity is the room left in the backing array."
6 = "Ask for the room when you know the size."
```

## length_capacity.go

```go
package main

import "fmt"

func main() {
	week := [5]int{1, 2, 3, 4, 5}
	mid := week[1:3]
	fmt.Println(mid, len(mid), cap(mid))
	box := make([]string, 0, 10)
	fmt.Println(len(box), cap(box))
}
```

```output
[2 3] 2 4
0 10
```

```notes
7 = "A window onto two elements of `week`."
8 = "Capacity runs to the end of the array."
9 = "Empty, with room for ten."
```

## copy_array_and_slice.go

```go
package main

import "fmt"

func main() {
	a := [3]int{1, 2, 3}
	b := a
	b[0] = 9
	fmt.Println(a, b)
	s := []int{1, 2, 3}
	t := s
	t[0] = 9
	fmt.Println(s, t)
}
```

```output
[1 2 3] [9 2 3]
[9 2 3] [9 2 3]
```

```notes
7 = "The whole array is copied."
11 = "Only pointer, length and capacity are copied."
13 = "Both see the write."
```

# Append and sharing

- `append` returns a slice: keep the result.
- With spare capacity it writes into the shared array.
- Without it, it moves to a new, bigger array.

## ideia.md

```md
# Append and sharing
- `s = append(s, v)` adds an element and returns a slice. Always assign the result.
- If the capacity is enough, `append` writes into the same array, and every slice that looks there sees it.
- If it is not, `append` allocates a bigger array, copies the elements, and the new slice stops sharing.
- The full slice expression `s[a:b:c]` also sets the capacity, to `c - a`. With `s[a:b:b]`, the next `append` has to move.
- `slices.Clone(s)` gives an independent copy, and `copy(dst, src)` copies as many elements as the shorter of the two holds.
- See the Go docs, "Go Slices: usage and internals".
```

```notes
3 = "A write into spare room lands in the shared array."
4 = "After a move, the two slices are separate."
5 = "Three indices: start, end, limit of the capacity."
```

## shared_append.go

```go
package main

import "fmt"

func main() {
	base := []int{1, 2, 3, 4}
	head := base[:2]
	head = append(head, 99)
	fmt.Println(base, head)
	safe := base[:2:2]
	safe = append(safe, 7)
	fmt.Println(base, safe)
}
```

```output
[1 2 99 4] [1 2 99]
[1 2 99 4] [1 2 7]
```

```notes
8 = "There is spare room, so 99 overwrites `base[2]`."
10 = "Capacity 2: no spare room."
11 = "This `append` moves to a new array."
```

## clone_copy.go

```go
package main

import (
	"fmt"
	"slices"
)

func main() {
	orders := []string{"tea", "rice", "salt"}
	mine := slices.Clone(orders)
	mine[0] = "coffee"
	fmt.Println(orders, mine)
	two := make([]string, 2)
	n := copy(two, orders)
	fmt.Println(n, two)
}
```

```output
[tea rice salt] [coffee rice salt]
2 [tea rice]
```

```notes
10 = "A new array, with the same elements."
14 = "`copy` reports how many it moved."
```

## trap_first_two.go

{{quiz:c2-trap-1}}

# Maps

- A map links keys to values.
- A nil map can be read, not written.
- The order of `range` is random.

## ideia.md

```md
# Maps
- Create a map with `make(map[string]int)` or a literal. The zero value is `nil`: reading it is fine, writing to it panics.
- `v, ok := m[k]` tells an absent key from a stored zero. A missing key alone gives the zero value.
- `delete(m, k)` removes a key, and `clear(m)` removes them all.
- Keys must be comparable with `==`: numbers, strings, pointers, arrays and structs of comparable fields. A slice, a map or a function cannot be a key.
- The order of `range` over a map is random on purpose. For a fixed order, range over `slices.Sorted(maps.Keys(m))`.
- `fmt.Println` prints a map sorted by key, which can hide the problem.
- See the Go docs, "Go maps in action".
```

```notes
2 = "A declared map with no `make` is `nil`."
6 = "Never rely on the order you saw today."
7 = "Printing is sorted, looping is not."
```

## map_basics.go

```go
package main

import (
	"fmt"
	"maps"
	"slices"
)

func main() {
	stock := map[string]int{"rope": 3, "lamp": 0, "axe": 5}
	n, ok := stock["lamp"]
	fmt.Println(n, ok)
	_, ok = stock["map"]
	fmt.Println(ok)
	delete(stock, "axe")
	for _, name := range slices.Sorted(maps.Keys(stock)) {
		fmt.Println(name, stock[name])
	}
	clear(stock)
	fmt.Println(len(stock))
}
```

```output
0 true
false
lamp 0
rope 3
0
```

```notes
11 = "Stored zero: `ok` is true."
13 = "Absent key: `ok` is false."
16 = "Sorted keys give the same order on every run."
19 = "`clear` empties the map."
```

## nil_map.go

```go
package main

import "fmt"

func main() {
	var scores map[string]int
	fmt.Println(scores["ana"], len(scores))
	scores["ana"] = 10
}
```

```output
0 0
panic: assignment to entry in nil map

goroutine N [running]:
main.main()
	nil_map.go:8 +0x0
exit status 2
```

```notes
6 = "Declared, never made."
7 = "Reading is safe."
8 = "Writing panics."
```

## incident_report.log

{{quiz:c3-incident-1}}

## incident_startup.log

{{quiz:c3-incident-2}}

# The slices and maps packages

- `slices` and `maps` replace many loops.
- `Sort`, `Index`, `Contains`, `BinarySearch`, `Compact`.
- `maps.Clone` copies a map.

## ideia.md

```md
# The slices and maps packages
- `slices.Sort(s)` sorts in place. `slices.Index(s, v)` gives the first position, or -1, and `slices.Contains(s, v)` answers yes or no.
- `slices.BinarySearch(s, v)` needs a sorted slice. It returns a position and whether `v` is there.
- `slices.Compact(s)` removes repeated neighbours only, so sort first to remove all duplicates. It returns a shorter slice: keep the result.
- `maps.Clone(m)` copies the map itself. Values that are slices or pointers are still shared.
- `maps.Keys` and `maps.Values` feed `slices.Sorted`.
- See the Go docs, "Robust generic functions on slices", and the packages `slices` and `maps`.
```

```notes
3 = "On an unsorted slice the answer is not reliable."
4 = "Neighbours only."
5 = "The copy is one level deep."
```

## sort_search.go

```go
package main

import (
	"fmt"
	"slices"
)

func main() {
	ids := []int{40, 10, 30, 10, 20}
	fmt.Println(slices.Index(ids, 30), slices.Contains(ids, 99))
	slices.Sort(ids)
	ids = slices.Compact(ids)
	fmt.Println(ids)
	pos, found := slices.BinarySearch(ids, 30)
	fmt.Println(pos, found)
}
```

```output
2 false
[10 20 30 40]
2 true
```

```notes
11 = "Sorts the slice in place."
12 = "Keep the shorter slice that comes back."
14 = "Works because the slice is sorted."
```

## clone_map.go

```go
package main

import (
	"fmt"
	"maps"
)

func main() {
	teams := map[string][]string{"red": {"ana"}}
	other := maps.Clone(teams)
	other["blue"] = []string{"bia"}
	other["red"][0] = "zed"
	fmt.Println(teams)
	fmt.Println(other)
}
```

```output
map[red:[zed]]
map[blue:[bia] red:[zed]]
```

```notes
11 = "A new key stays in the copy."
12 = "The inner slice is still shared."
```

# Extra: inside a map

- Since Go 1.24 maps use Swiss tables.
- Deleting keys does not shrink a map.
- To give memory back, build a new map.

## ideia.md

```md
# Inside a map
- Since Go 1.24 the built-in map is based on Swiss tables: slots sit in small groups, and a compact word of control data lets many be checked at once.
- A map grows as you add keys.
- It does not shrink: after `delete` or `clear`, the table keeps its size and is ready for new keys.
- To release the memory of a map that was once huge, make a new map, copy the survivors into it, and drop the old one.
- `make(map[K]V, n)` sizes a map up front, when you know `n`.
- See the Go docs, "Faster Go maps with Swiss Tables".
```

```notes
2 = "Go 1.24 changed the inside, not the way you use it."
4 = "The room is kept for later."
5 = "The old table goes to the garbage collector."
```

## map_memory.go

```go
package main

import (
	"fmt"
	"runtime"
)

func heapMB() uint64 {
	runtime.GC()
	var st runtime.MemStats
	runtime.ReadMemStats(&st)
	return st.HeapAlloc >> 20
}

func main() {
	seen := make(map[int][64]byte)
	for i := range 100000 {
		seen[i] = [64]byte{}
	}
	clear(seen)
	fmt.Println("kept after clear:", heapMB() > 4)
	runtime.KeepAlive(seen)
	seen = make(map[int][64]byte)
	fmt.Println("kept after new map:", heapMB() > 4)
	runtime.KeepAlive(seen)
}
```

```output
kept after clear: true
kept after new map: false
```

```notes
20 = "No keys left, but the table is still there."
22 = "Keeps the old map alive until here."
23 = "The old table has no more users."
```

## incident_memory.log

{{quiz:c5-incident-1}}
