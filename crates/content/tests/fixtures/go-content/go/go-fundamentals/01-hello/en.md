+++
title = "Hello"
npc = "Master Gofredo"
hello = ["Let's run Go."]
after = "Now you run Go."
+++

# Go programs

- Each example runs on the pinned Go.

## hello.go

```go
package main

import "fmt"

func main() {
	name := "Lambdaria"
	fmt.Printf("Hello, %s!\n", name)
	fmt.Println(len(name), "letters")
}
```

```output
Hello, Lambdaria!
9 letters
```

## panic.go

```go
package main

import "fmt"

func pick(items []string, i int) string {
	return items[i]
}

func main() {
	items := []string{"sword", "shield", "bow"}
	fmt.Println("before")
	fmt.Println(pick(items, 5))
}
```

```output
before
panic: runtime error: index out of range [5] with length 3

goroutine 1 [running]:
main.pick(...)
	/private/tmp/gofix/en-panic/panic.go:6
main.main()
	/private/tmp/gofix/en-panic/panic.go:12 +0x54
exit status 2
```

## unused.go

```go
package main

func main() {
	x := 10
}
```

```output
# command-line-arguments
./unused.go:4:2: declared and not used: x
```

## syntax.go

```go
package main

func main() {
	total :=
}
```

```output
# command-line-arguments
./syntax.go:5:1: syntax error: unexpected }, expected expression
```

## stuck.go

```go
package main

func main() {
	ch := make(chan int)
	ch <- 1
}
```

```output
fatal error: all goroutines are asleep - deadlock!

goroutine 1 [chan send]:
main.main()
	/private/tmp/gofix/en-stuck/stuck.go:5 +0x34
exit status 2
```

## config.go

```go
package main

const port = 3000
```
