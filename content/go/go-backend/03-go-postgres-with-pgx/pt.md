+++
title = "PostgreSQL com pgx"
npc = "Mestre Gaspar Poço"
hello = [
  "O banco é um poço fundo: cada balde que você desce precisa voltar, senão a fila para.",
  "Aqui o valor vai separado do SQL, e toda espera tem hora para acabar.",
]
after = "Balde guardado. Você conecta com um pool, passa parâmetros, fecha linhas, usa transação e põe prazo."

[techniques.placeholders-never-formatted-sql]
name = "Parâmetros, nunca SQL montado"
desc = "Passe valores em `$1`, `$2`: o banco os trata como dado, não como comando."

[techniques.commit-a-use-case-in-one-transaction]
name = "Um caso de uso, uma transação"
desc = "Faça as escritas que andam juntas dentro de `pgx.BeginFunc`: ou todas entram, ou nenhuma."

[techniques.put-a-deadline-on-every-query]
name = "Prazo em toda consulta"
desc = "Passe um `context` com timeout: uma consulta lenta solta a conexão em vez de prender o pool."
+++

# O pool de conexões

- Um pool por programa.
- `New` não conecta.
- `Ping` confirma; `Close` libera.

## ideia.md

```md
# O pool de conexões
- `pgxpool.New(ctx, url)` cria um pool; a URL costuma vir de `DATABASE_URL`.
- Abrir uma conexão é caro, então o pool as reusa entre pedidos.
- `New` não abre conexão na hora; `Ping` testa de verdade.
- `pool.Close()` espera as conexões voltarem e as fecha.
- `*pgxpool.Pool` é seguro para várias goroutines; um `*pgx.Conn` não é.
- Veja a documentação do pacote `github.com/jackc/pgx/v5/pgxpool`.
```

```notes
4 = "Por isso o `Ping` na subida."
6 = "Guarde um pool e passe-o aos handlers."
```

## conectar.go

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
	pool, err := pgxpool.New(ctx, os.Getenv("DATABASE_URL"))
	if err != nil {
		fmt.Println(err)
		return
	}
	defer pool.Close()
	fmt.Println("ping:", pool.Ping(ctx))
	var soma int
	err = pool.QueryRow(ctx, "SELECT 2 + 3").Scan(&soma)
	fmt.Println("soma:", soma, err)
}
```

```output
ping: <nil>
soma: 5 <nil>
```

```notes
13 = "O pool é criado uma vez, na subida do programa."
19 = "Sem `Ping`, o erro só apareceria na primeira consulta."
```

## sem_servidor.go

```go
package main

import (
	"context"
	"fmt"

	"github.com/jackc/pgx/v5/pgxpool"
)

func main() {
	ctx := context.Background()
	pool, err := pgxpool.New(ctx, "postgres://app@127.0.0.1:1/loja")
	fmt.Println("new:", err)
	defer pool.Close()
	fmt.Println("ping falhou:", pool.Ping(ctx) != nil)
}
```

```output
new: <nil>
ping falhou: true
```

```notes
12 = "A porta 1 não tem banco algum."
13 = "`New` só valida a configuração."
```

# Consultas e parâmetros

- `$1` separa dado de SQL.
- `QueryRow` e `Scan` para uma linha.
- `pgx.ErrNoRows` é ausência.

## ideia.md

```md
# Consultas e parâmetros
- No PostgreSQL, os parâmetros são `$1`, `$2`, e os valores vão depois do SQL na chamada.
- SQL montado com `fmt.Sprintf` mistura dado e comando: é a injeção de SQL.
- `QueryRow(...).Scan(&a, &b)` lê uma linha; sem linha, o erro é `pgx.ErrNoRows`.
- Compare com `errors.Is` e responda 404, não 500.
- `Exec` roda o que não devolve linhas e informa quantas foram afetadas.
- Veja "PREPARE" na documentação do PostgreSQL para o papel dos parâmetros.
```

```notes
3 = "Um apóstrofo no nome basta para quebrar o comando."
```

## buscar.go

```go
package main

import (
	"context"
	"errors"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

func main() {
	ctx := context.Background()
	pool, _ := pgxpool.New(ctx, os.Getenv("DATABASE_URL"))
	defer pool.Close()
	pool.Exec(ctx, "CREATE TABLE livro (id int PRIMARY KEY, titulo text)")
	pool.Exec(ctx, "INSERT INTO livro VALUES ($1, $2)", 1, "Go")

	for _, id := range []int{1, 9} {
		var titulo string
		err := pool.QueryRow(ctx, "SELECT titulo FROM livro WHERE id = $1", id).Scan(&titulo)
		switch {
		case errors.Is(err, pgx.ErrNoRows):
			fmt.Println(id, "não achado")
		case err != nil:
			fmt.Println(id, "erro:", err)
		default:
			fmt.Println(id, titulo)
		}
	}
}
```

```output
1 Go
9 não achado
```

```notes
22 = "O `id` vai como argumento, fora do texto do SQL."
24 = "Ausência não é falha do sistema."
```

## dado.go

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
	pool, _ := pgxpool.New(ctx, os.Getenv("DATABASE_URL"))
	defer pool.Close()
	pool.Exec(ctx, "CREATE TABLE socio (nome text)")
	pool.Exec(ctx, "INSERT INTO socio VALUES ('Lia'), ('Davi')")

	entrada := "x' OR '1'='1"
	var n int
	err := pool.QueryRow(ctx, "SELECT count(*) FROM socio WHERE nome = $1", entrada).Scan(&n)
	fmt.Println(n, err)

	tag, err := pool.Exec(ctx, "DELETE FROM socio WHERE nome = $1", "Lia")
	fmt.Println(tag.RowsAffected(), err)
}
```

```output
0 <nil>
1 <nil>
```

```notes
20 = "O banco procura um nome com aquele texto inteiro, e não há nenhum."
```

## armadilha_sql.go

{{quiz:c2-trap-1}}

## incidente_ausente.log

{{quiz:c2-incident-1}}

# Linhas e transações

- Linhas abertas prendem a conexão.
- `CollectRows` lê e fecha.
- `BeginFunc` confirma ou desfaz.

## ideia.md

```md
# Linhas e transações
- `Query` devolve `Rows`; enquanto abertas, a conexão fica fora do pool.
- `pgx.CollectRows` percorre, converte e fecha; `RowToStructByName` casa coluna e campo pelo nome.
- `pgx.CollectOneRow` lê uma só linha, e `pgx.ForEachRow` chama uma função por linha.
- Lendo à mão, use `defer rows.Close()` e cheque `rows.Err()`.
- `pgx.BeginFunc` abre a transação, confirma se a função devolve nil e desfaz se devolve erro.
- Dentro dela, use `tx`, não o pool: o pool usaria outra conexão.
```

```notes
2 = "Cada conexão presa é um pedido a menos atendido."
7 = "Uma escrita pelo pool fica de fora do rollback."
```

## listar.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

type Fruta struct {
	ID   int
	Nome string
}

func main() {
	ctx := context.Background()
	pool, _ := pgxpool.New(ctx, os.Getenv("DATABASE_URL"))
	defer pool.Close()
	pool.Exec(ctx, "CREATE TABLE fruta (id int, nome text)")
	pool.Exec(ctx, "INSERT INTO fruta VALUES (1, 'caju'), (2, 'figo')")

	rows, _ := pool.Query(ctx, "SELECT id, nome FROM fruta ORDER BY id")
	fmt.Println("em uso:", pool.Stat().AcquiredConns())
	frutas, err := pgx.CollectRows(rows, pgx.RowToStructByName[Fruta])
	fmt.Println("em uso:", pool.Stat().AcquiredConns())
	fmt.Printf("%+v %v\n", frutas, err)
}
```

```output
em uso: 1
em uso: 0
[{ID:1 Nome:caju} {ID:2 Nome:figo}] <nil>
```

```notes
24 = "As linhas seguem abertas: uma conexão está ocupada."
26 = "`CollectRows` fechou as linhas e devolveu a conexão."
```

## transferir.go

```go
package main

import (
	"context"
	"errors"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

func mover(ctx context.Context, pool *pgxpool.Pool, valor int) error {
	return pgx.BeginFunc(ctx, pool, func(tx pgx.Tx) error {
		if _, err := tx.Exec(ctx, "UPDATE cofre SET saldo = saldo - $1 WHERE id = 1", valor); err != nil {
			return err
		}
		if valor > 50 {
			return errors.New("limite excedido")
		}
		_, err := tx.Exec(ctx, "UPDATE cofre SET saldo = saldo + $1 WHERE id = 2", valor)
		return err
	})
}

func main() {
	ctx := context.Background()
	pool, _ := pgxpool.New(ctx, os.Getenv("DATABASE_URL"))
	defer pool.Close()
	pool.Exec(ctx, "CREATE TABLE cofre (id int, saldo int)")
	pool.Exec(ctx, "INSERT INTO cofre VALUES (1, 100), (2, 0)")

	for _, v := range []int{30, 60} {
		err := mover(ctx, pool, v)
		var a, b int
		pool.QueryRow(ctx, "SELECT saldo FROM cofre WHERE id = 1").Scan(&a)
		pool.QueryRow(ctx, "SELECT saldo FROM cofre WHERE id = 2").Scan(&b)
		fmt.Println(v, err, "->", a, b)
	}
}
```

```output
30 <nil> -> 70 30
60 limite excedido -> 70 30
```

```notes
19 = "O erro desfaz o débito que já tinha rodado."
```

## incidente_pool.log

{{quiz:c3-incident-1}}

# Prazos e viagens

- Consulta sem prazo espera para sempre.
- Uma consulta por item multiplica viagens.
- `= ANY($1)` busca tudo de uma vez.

## ideia.md

```md
# Prazos e viagens
- Toda chamada do pgx recebe um `context`; quando ele vence, a consulta é cancelada e devolve erro.
- Em um handler, derive de `r.Context()` com `context.WithTimeout`.
- O prazo cobre também a espera por uma conexão livre do pool.
- Uma lista e mais uma consulta por item é o N+1.
- Com um slice, `WHERE id = ANY($1)` resolve em uma consulta.
```

```notes
4 = "Pool cheio não é desculpa para esperar sem fim."
```

## prazo.go

```go
package main

import (
	"context"
	"errors"
	"fmt"
	"os"
	"time"

	"github.com/jackc/pgx/v5/pgxpool"
)

func main() {
	ctx := context.Background()
	pool, _ := pgxpool.New(ctx, os.Getenv("DATABASE_URL"))
	defer pool.Close()

	curto, cancel := context.WithTimeout(ctx, 100*time.Millisecond)
	defer cancel()
	_, err := pool.Exec(curto, "SELECT pg_sleep(5)")
	fmt.Println(errors.Is(err, context.DeadlineExceeded))

	var n int
	err = pool.QueryRow(ctx, "SELECT 1").Scan(&n)
	fmt.Println("depois:", n, err)
}
```

```output
true
depois: 1 <nil>
```

```notes
20 = "A consulta dormiria cinco segundos; o prazo corta em cem milissegundos."
24 = "O pool segue atendendo."
```

## contar.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

type contador struct{ n int }

func (c *contador) TraceQueryStart(ctx context.Context, _ *pgx.Conn, _ pgx.TraceQueryStartData) context.Context {
	c.n++
	return ctx
}

func (c *contador) TraceQueryEnd(context.Context, *pgx.Conn, pgx.TraceQueryEndData) {}

func main() {
	ctx := context.Background()
	cfg, _ := pgxpool.ParseConfig(os.Getenv("DATABASE_URL"))
	c := &contador{}
	cfg.ConnConfig.Tracer = c
	pool, _ := pgxpool.NewWithConfig(ctx, cfg)
	defer pool.Close()
	pool.Exec(ctx, "CREATE TABLE time (id int, nome text)")
	pool.Exec(ctx, "INSERT INTO time SELECT g, 't' || g FROM generate_series(1, 20) g")

	ids := []int32{2, 5, 7, 11, 13}
	c.n = 0
	for _, id := range ids {
		var nome string
		pool.QueryRow(ctx, "SELECT nome FROM time WHERE id = $1", id).Scan(&nome)
	}
	fmt.Println("um a um:", c.n)

	c.n = 0
	rows, _ := pool.Query(ctx, "SELECT nome FROM time WHERE id = ANY($1) ORDER BY id", ids)
	nomes, _ := pgx.CollectRows(rows, pgx.RowTo[string])
	fmt.Println("de uma vez:", c.n, nomes)
}
```

```output
um a um: 5
de uma vez: 1 [t2 t5 t7 t11 t13]
```

```notes
25 = "O tracer é chamado a cada comando enviado."
40 = "O slice vira um array do PostgreSQL."
```

## incidente_consultas.log

{{quiz:c4-incident-1}}

# database/sql, migrações e tamanho do pool

- `database/sql` é a interface padrão.
- Migrações versionam o esquema.
- O pool tem teto.

## ideia.md

```md
# database/sql, migrações e tamanho do pool
- `database/sql` serve a qualquer banco; o driver entra por um import em branco.
- Com pgx o driver é `github.com/jackc/pgx/v5/stdlib`, registrado como "pgx".
- Lá, "sem linha" é `sql.ErrNoRows`.
- Migração é um SQL numerado, aplicado uma só vez e anotado numa tabela.
- `MaxConns` somado entre as instâncias deve ficar abaixo do `max_connections` do servidor.
- Veja o tutorial "Accessing a relational database" na documentação do Go.
```

```notes
6 = "O Lambdaria guarda as suas em `crates/server/migrations/`."
```

## padrao.go

```go
package main

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
	"os"

	_ "github.com/jackc/pgx/v5/stdlib"
)

func main() {
	ctx := context.Background()
	db, err := sql.Open("pgx", os.Getenv("DATABASE_URL"))
	if err != nil {
		fmt.Println(err)
		return
	}
	defer db.Close()
	db.SetMaxOpenConns(5)

	var n int
	err = db.QueryRowContext(ctx, "SELECT $1::int * 2", 21).Scan(&n)
	fmt.Println(n, err)
	err = db.QueryRowContext(ctx, "SELECT 1 WHERE false").Scan(&n)
	fmt.Println(errors.Is(err, sql.ErrNoRows))
	fmt.Println(db.Stats().MaxOpenConnections)
}
```

```output
42 <nil>
true
5
```

```notes
15 = "`Open` também não conecta; use `PingContext`."
```

## migrar.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

var passos = []string{
	"CREATE TABLE aluno (id int)",
	"ALTER TABLE aluno ADD nome text",
}

func migrar(ctx context.Context, pool *pgxpool.Pool) (int, error) {
	feitos := 0
	pool.Exec(ctx, "CREATE TABLE IF NOT EXISTS versao (n int PRIMARY KEY)")
	for i, passo := range passos {
		err := pgx.BeginFunc(ctx, pool, func(tx pgx.Tx) error {
			tag, err := tx.Exec(ctx, "INSERT INTO versao VALUES ($1) ON CONFLICT DO NOTHING", i+1)
			if err != nil || tag.RowsAffected() == 0 {
				return err
			}
			if _, err = tx.Exec(ctx, passo); err == nil {
				feitos++
			}
			return err
		})
		if err != nil {
			return feitos, err
		}
	}
	return feitos, nil
}

func main() {
	ctx := context.Background()
	pool, _ := pgxpool.New(ctx, os.Getenv("DATABASE_URL"))
	defer pool.Close()
	for range 2 {
		n, err := migrar(ctx, pool)
		fmt.Println("aplicados:", n, err)
	}
}
```

```output
aplicados: 2 <nil>
aplicados: 0 <nil>
```

```notes
22 = "A versão é gravada na mesma transação do passo."
```
