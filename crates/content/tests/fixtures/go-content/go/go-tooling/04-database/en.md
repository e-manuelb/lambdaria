+++
title = "Database"
npc = "Master Gofredo"
hello = ["Let's run Go."]
after = "Now you run Go."
+++

# Go programs

- Each example runs on the pinned Go.

## bank.go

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
	db, err := pgxpool.New(ctx, os.Getenv("DATABASE_URL"))
	if err != nil {
		panic(err)
	}
	defer db.Close()
	_, err = db.Exec(ctx, "CREATE TABLE items (name TEXT, price INT)")
	if err != nil {
		panic(err)
	}
	_, err = db.Exec(ctx, "INSERT INTO items VALUES ('sword', 120), ('shield', 80)")
	if err != nil {
		panic(err)
	}
	rows, err := db.Query(ctx, "SELECT name, price FROM items ORDER BY price")
	if err != nil {
		panic(err)
	}
	defer rows.Close()
	for rows.Next() {
		var name string
		var price int
		if err := rows.Scan(&name, &price); err != nil {
			panic(err)
		}
		fmt.Println(name, price)
	}
}
```

```output
shield 80
sword 120
```
