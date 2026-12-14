+++
title = "Olá"
npc = "Mestre Gofredo"
hello = ["Vamos rodar Go."]
after = "Agora você roda Go."
+++

# Programas em Go

- Cada exemplo roda no Go fixado.

## ola.go

```go
package main

import "fmt"

func main() {
	nome := "Lambdaria"
	fmt.Printf("Olá, %s!\n", nome)
	fmt.Println(len(nome), "letras")
}
```

```output
Olá, Lambdaria!
9 letras
```

## panico.go

```go
package main

import "fmt"

func pegar(itens []string, i int) string {
	return itens[i]
}

func main() {
	itens := []string{"espada", "escudo", "arco"}
	fmt.Println("antes")
	fmt.Println(pegar(itens, 5))
}
```

```output
antes
panic: runtime error: index out of range [5] with length 3

goroutine 1 [running]:
main.pegar(...)
	/private/tmp/gofix/pt-panico/panico.go:6
main.main()
	/private/tmp/gofix/pt-panico/panico.go:12 +0x54
exit status 2
```

## erro.go

```go
package main

func main() {
	x := 10
}
```

```output
# command-line-arguments
./erro.go:4:2: declared and not used: x
```

## sintaxe.go

```go
package main

func main() {
	total :=
}
```

```output
# command-line-arguments
./sintaxe.go:5:1: syntax error: unexpected }, expected expression
```

## travado.go

```go
package main

func main() {
	canal := make(chan int)
	canal <- 1
}
```

```output
fatal error: all goroutines are asleep - deadlock!

goroutine 1 [chan send]:
main.main()
	/private/tmp/gofix/pt-travado/travado.go:5 +0x34
exit status 2
```

## config.go

```go
package main

const porta = 3000
```
