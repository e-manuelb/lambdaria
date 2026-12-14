+++
title = "Banco de dados"
npc = "Mestre Gofredo"
hello = ["Vamos rodar Go."]
after = "Agora você roda Go."
+++

# Programas em Go

- Cada exemplo roda no Go fixado.

## banco.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5/pgxpool"
)

func main() {
	ctx := context.Background()
	banco, err := pgxpool.New(ctx, os.Getenv("DATABASE_URL"))
	if err != nil {
		panic(err)
	}
	defer banco.Close()
	_, err = banco.Exec(ctx, "CREATE TABLE itens (nome TEXT, preco INT)")
	if err != nil {
		panic(err)
	}
	_, err = banco.Exec(ctx, "INSERT INTO itens VALUES ('espada', 120), ('escudo', 80)")
	if err != nil {
		panic(err)
	}
	linhas, err := banco.Query(ctx, "SELECT nome, preco FROM itens ORDER BY preco")
	if err != nil {
		panic(err)
	}
	defer linhas.Close()
	for linhas.Next() {
		var nome string
		var preco int
		if err := linhas.Scan(&nome, &preco); err != nil {
			panic(err)
		}
		fmt.Println(nome, preco)
	}
}
```

```output
escudo 80
espada 120
```
