+++
title = "Centavos"
npc = "Tesoureira Rita"
hello = ["Vamos contar dinheiro em centavos."]
after = "Agora nenhum centavo se perde."
+++

# Somar em centavos

- Somas inteiras não perdem centavos.

## Total.java

```java
public class Total {
    public static void main(String[] args) {
        System.out.println(150 + 275);
    }
}
```

```output
425
```

```go name=soma.go
package main

import "fmt"

func main() {
	soma := 150 + 275
	fmt.Println(soma)
}
```

```output
425
```
