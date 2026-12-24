+++
title = "ORM, JPA e o problema N+1"
npc = "Estafeta Lépido"
hello = [
  "Já fui o estafeta mais cansado das catacumbas: um volume por viagem, cinquenta viagens por lista.",
  "Hoje eu conto as viagens antes de subir a escada. Vem que eu te mostro o contador.",
]
after = "Uma viagem só, com JOIN FETCH, e as minhas pernas agradecem."

[techniques.join-fetch]
name = "JOIN FETCH no caso de uso"
desc = "Quando a tela vai usar a associação, busque junto (JOIN FETCH ou @EntityGraph): 1 consulta em vez de 1 + N."

[techniques.paginate-ids-first]
name = "Paginar os ids primeiro"
desc = "JOIN FETCH de coleção com Pageable pagina em memória e conta errado; pagine só os ids e depois busque esses pedidos com os itens."

[techniques.open-in-view-off]
name = "Desligar o open-in-view"
desc = "Com spring.jpa.open-in-view=false, o lazy loading não escapa para o JSON nem prende a conexão; cada caso vira fetch explícito ou DTO."

[track_titles]
go = "N+1 com consultas diretas"
+++

# Uma ida ao banco por pedido

- Spring Data gera JPQL, o Hibernate gera SQL e no fim tudo é JDBC: o SQL que roda depende do mapeamento e dos métodos que eu chamo.
- Coleção LAZY é um proxy: a consulta sai no primeiro uso, como size() ou iteração, não no getItens().
- Tocar a coleção lazy de cada pai num laço faz 1 + N consultas; num @ManyToOne lazy, N é o número de pais distintos.
- O custo é consultas × RTT: eu olho o SQL em desenvolvimento e conto as consultas num teste.

## ideia.md

```md
# Uma ida ao banco por pedido
- **Spring Data** gera a consulta pelo nome do método, em **JPQL** (Jakarta Persistence Query Language, Linguagem de Consulta da Persistência Jakarta).
- **JPA** (Jakarta Persistence API, API de Persistência Jakarta) é o padrão de **ORM** (Object-Relational Mapping, Mapeamento Objeto-Relacional). O **Hibernate** o implementa e traduz JPQL em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada).
- No fim, tudo é **JDBC** (Java Database Connectivity, Conectividade Java com Banco de Dados): conexão do pool, PreparedStatement, ResultSet.
- Coleção (`@OneToMany`) é **LAZY** por padrão, um proxy: o SELECT sai quando a coleção é usada pela primeira vez (size, iteração).
- `getItens()` num laço: 1 consulta da lista + **N**, uma por pedido.
- `@ManyToOne` lazy: N é o número de **clientes distintos**. O contexto não busca o mesmo id duas vezes.
```

```notes
4 = "Em dev, `spring.jpa.show-sql=true`. Em teste, conte as consultas (estatísticas do Hibernate)."
6 = "É ir ao mercado 30 vezes por 30 itens, em vez de levar o carrinho."
```

```panel
kind = "bars"
title = "Consultas com lazy"
caption = "Com RTT (Round-Trip Time, Tempo de Ida e Volta) de 1 ms, 1001 consultas são 1 s só de rede."
unit = "consultas"
items = [
  { label = "N = 10", value = 11.0, color = "ok" },
  { label = "N = 100", value = 101.0, color = "num" },
  { label = "N = 1000", value = 1001.0, color = "erro" },
]
```

## ContaConsultas.java

```java
import java.util.*;

public class ContaConsultas {
    static int sql = 0; // contador de consultas
    static final List<String> ITENS =
        List.of("Livro", "Caneca", "Camiseta");

    static List<Integer> pedidos() { // 50 pedidos
        sql++;
        var ids = new ArrayList<Integer>();
        for (int i = 1; i <= 50; i++) ids.add(i);
        return ids;
    }
    static List<String> itens(int pedido) {
        sql++;
        return ITENS;
    }
    static String cliente(int id) {
        sql++;
        return "cliente " + id;
    }
    // select p ... join fetch p.itens: 150 linhas
    static int joinFetch() { sql++; return 50 * 3; }

    public static void main(String[] args) {
        int total = 0;
        for (int p : pedidos()) // p.getItens() no laço
            total += itens(p).size();
        System.out.println("lazy, itens: " + total
            + " itens em " + sql + " consultas");

        sql = 0; // p.getCliente(): 5 clientes
        var contexto = new HashMap<Integer, String>();
        for (int p : pedidos())
            contexto.computeIfAbsent(p % 5,
                ContaConsultas::cliente);
        System.out.println("lazy, cliente: " + sql
            + " consultas (1 + 5 distintos)");

        sql = 0;
        total = joinFetch();
        System.out.println("join fetch: " + total
            + " itens em " + sql + " consulta");
    }
}
```

```output
lazy, itens: 150 itens em 51 consultas
lazy, cliente: 6 consultas (1 + 5 distintos)
join fetch: 150 itens em 1 consulta
```

```notes
23 = "150 linhas numa consulta: menos viagens, mais linhas."
35 = "É o contexto de persistência: um mapa por id, por isso 5 e não 50."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Cada consulta no loop é uma viagem {track=go}

- O pgx roda exatamente o SQL que escrevo: não há ORM nem coleção lazy.
- Uma consulta dentro de um loop sobre uma lista faz 1 + N consultas.
- Um mapa do que já foi lido baixa o N para os valores distintos; um JOIN baixa para uma.
- O custo é consultas × RTT (Round-Trip Time): conto as consultas num teste.

## ideia.md

```md
# Cada consulta no loop é uma viagem
- Aqui não há **ORM** (Object-Relational Mapping): o **pgx** envia o **SQL** (Structured Query Language) que escrevo, quando chamo.
- `Query` ou `QueryRow` num loop: 1 consulta para a lista + **N**, uma por elemento.
- Um `map` dos clientes já lidos faz o N ser o número de **distintos**.
- Cada consulta custa um **RTT** (Round-Trip Time), mesmo quando o banco responde na hora.
- Um `pgx.QueryTracer` vê cada consulta: num teste, ele as conta.
```

```notes
3 = "`QueryRow` parece barato no código, mas cada chamada atravessa a rede."
```

## conta_consultas.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
)

// viagens conta cada comando enviado
type viagens struct{ n int }

func (v *viagens) TraceQueryStart(ctx context.Context, _ *pgx.Conn,
	_ pgx.TraceQueryStartData) context.Context {
	v.n++
	return ctx
}
func (v *viagens) TraceQueryEnd(context.Context, *pgx.Conn,
	pgx.TraceQueryEndData) {
}

const esquema = `
CREATE TABLE cliente (id int PRIMARY KEY, nome text);
INSERT INTO cliente SELECT g, 'c' || g FROM generate_series(1, 5) g;
CREATE TABLE pedido (id int PRIMARY KEY, cliente_id int);
INSERT INTO pedido SELECT g, g % 5 + 1 FROM generate_series(1, 50) g;
CREATE TABLE item (pedido_id int, nome text);
INSERT INTO item SELECT g, n FROM generate_series(1, 50) g,
  unnest(ARRAY['Livro', 'Caneca', 'Camiseta']) n`

func main() {
	ctx := context.Background()
	cfg, _ := pgx.ParseConfig(os.Getenv("DATABASE_URL"))
	conta := &viagens{}
	cfg.Tracer = conta
	banco, err := pgx.ConnectConfig(ctx, cfg)
	checar(err)
	defer banco.Close(ctx)
	_, err = banco.Exec(ctx, esquema)
	checar(err)

	conta.n = 0
	total := 0
	for _, id := range inteiros(ctx, banco, "SELECT id FROM pedido") {
		total += len(inteiros(ctx, banco,
			"SELECT pedido_id FROM item WHERE pedido_id = $1", id))
	}
	fmt.Println("no loop:", total, "itens em", conta.n, "consultas")

	conta.n = 0
	nomes := map[int]string{} // clientes já lidos
	for _, c := range inteiros(ctx, banco, "SELECT cliente_id FROM pedido") {
		if _, ok := nomes[c]; !ok {
			var nome string
			checar(banco.QueryRow(ctx,
				"SELECT nome FROM cliente WHERE id = $1", c).Scan(&nome))
			nomes[c] = nome
		}
	}
	fmt.Println("com um mapa:", conta.n, "consultas (1 + 5 distintos)")

	conta.n = 0
	total = len(inteiros(ctx, banco, `SELECT p.id FROM pedido p
		JOIN item i ON i.pedido_id = p.id`))
	fmt.Println("JOIN:", total, "itens em", conta.n, "consulta")
}

func inteiros(ctx context.Context, banco *pgx.Conn, sql string, args ...any) []int {
	linhas, err := banco.Query(ctx, sql, args...)
	checar(err)
	lista, err := pgx.CollectRows(linhas, pgx.RowTo[int])
	checar(err)
	return lista
}

func checar(err error) {
	if err != nil {
		panic(err)
	}
}
```

```output
no loop: 150 itens em 51 consultas
com um mapa: 6 consultas (1 + 5 distintos)
JOIN: 150 itens em 1 consulta
```

```notes
14 = "O pgx chama isto uma vez para cada consulta enviada."
52 = "O mapa vive só nesta requisição: 5 leituras no lugar de 50."
```

## armadilha.go

{{quiz:c1-trap-2}}

# Buscar junto, sem pagar outra conta

- Tudo LAZY no mapeamento, e cada caso de uso diz o que buscar: EAGER não se desliga por consulta.
- JOIN FETCH e @EntityGraph trazem tudo numa consulta e multiplicam linhas; batch faz 1 + N/lote; DTO traz só as colunas da tela.
- JOIN FETCH de coleção com Pageable pagina em memória: eu pagino os ids e depois busco esses pais com os filhos.
- Relatório, SQL analítico e bulk ficam melhor em JdbcClient com DTO; JPA brilha em escrita transacional de agregados.

## ideia.md

```md
# Três jeitos de buscar junto
- **JOIN FETCH**: pai e filhos numa consulta, mas cada item vira uma linha.
- **@EntityGraph**`(attributePaths = "itens")`: o mesmo, como LEFT JOIN, até em método derivado.
- **Batch fetching**: o lazy continua, mas cada toque carrega um lote (`hibernate.default_batch_fetch_size=50`).
- **DTO** (Data Transfer Object, Objeto de Transferência de Dados): só as colunas da tela, com `select new ...ResumoPedido(p.id, c.nome, size(p.itens))`.
- Regra do time do Hibernate: **tudo LAZY**, e cada caso de uso diz o que buscar.
- SQL que não vira entidade (window functions, UPDATE em massa): `JdbcClient` ou jOOQ.
```

```notes
2 = "O Hibernate 6 devolve cada pedido uma vez. Duas List no mesmo fetch dão MultipleBagFetchException."
6 = "EAGER não se desliga numa consulta; buscar junto, sim."
```

```panel
kind = "table"
title = "1000 pedidos, 3 itens cada"
header = ["Estratégia", "Consultas", "Linhas", "Quando usar"]
rows = [
  ["lazy", "1001", "4000", "ninguém olha os itens"],
  ["JOIN FETCH", "1", "3000", "a tela usa os itens"],
  ["batch de 50", "21", "4000", "paginação, várias coleções"],
  ["DTO", "1", "1000", "leitura para tela ou relatório"],
]
```

## Lotes.java

```java
public class Lotes {
    static int sql;

    // p.getItens().size() em cada pedido da página
    static int consultas(int n, int lote) {
        sql = 1; // select dos pedidos
        var carregada = new boolean[n];
        for (int i = 0; i < n; i++) {
            if (carregada[i]) continue;
            sql++; // itens do lote, de uma vez
            int fim = Math.min(i + lote, n);
            for (int j = i; j < fim; j++)
                carregada[j] = true;
        }
        return sql;
    }

    // join fetch: pedidos e itens no mesmo select
    static final int JOIN_FETCH = 1;

    public static void main(String[] a) {
        for (int n : new int[] {10, 100, 1000})
            System.out.printf(
                "N = %4d  lazy: %4d | join fetch: %d"
                + " | batch de 50: %d%n",
                n, consultas(n, 1), JOIN_FETCH,
                consultas(n, 50));
    }
}
```

```output
N =   10  lazy:   11 | join fetch: 1 | batch de 50: 2
N =  100  lazy:  101 | join fetch: 1 | batch de 50: 3
N = 1000  lazy: 1001 | join fetch: 1 | batch de 50: 21
```

```notes
10 = "No PostgreSQL, o Hibernate gera `where pedido_id = any (?)`."
13 = "Ao tocar uma lista, carrega também as dos próximos pedidos."
```

## incidente-pagina.log

{{quiz:c2-incident-1}}

# Buscar junto em SQL puro {track=go}

- Um JOIN traz pais e filhos numa consulta, uma linha por filho.
- Duas consultas mantêm os pais inteiros: a página, depois os filhos com = ANY($1), agrupados num mapa.
- LIMIT sobre um JOIN conta linhas, não pais: pagino os ids primeiro.
- Uma segunda lista no mesmo JOIN multiplica linhas: cada lista tem a sua consulta.

## ideia.md

```md
# Buscar junto em SQL puro
- **JOIN**: pai e filho numa consulta; o pai se repete em cada linha.
- **Duas consultas**: os pais, depois `WHERE pedido_id = ANY($1)` com os ids deles.
- O pgx envia a slice como um único parâmetro de array: um comando para 10 ou 1000 ids.
- Agrupo os filhos num `map[int][]string` pelo id do pai, para juntar tudo no Go.
- Para uma tela, seleciono só as colunas que ela mostra.
```

```notes
4 = "Sem montar uma string de `$1, $2, $3`."
```

## duas_consultas.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
)

const esquema = `
CREATE TABLE pedido (id int PRIMARY KEY);
INSERT INTO pedido SELECT generate_series(1, 1000);
CREATE TABLE item (pedido_id int, nome text);
INSERT INTO item SELECT g, n FROM generate_series(1, 1000) g,
  unnest(ARRAY['Livro', 'Caneca', 'Camiseta']) n`

type item struct {
	PedidoID int
	Nome     string
}

func main() {
	ctx := context.Background()
	banco, err := pgx.Connect(ctx, os.Getenv("DATABASE_URL"))
	checar(err)
	defer banco.Close(ctx)
	_, err = banco.Exec(ctx, esquema)
	checar(err)

	for _, n := range []int{10, 100, 1000} {
		linhas, err := banco.Query(ctx,
			"SELECT id FROM pedido ORDER BY id LIMIT $1", n)
		checar(err)
		pagina, err := pgx.CollectRows(linhas, pgx.RowTo[int])
		checar(err)
		linhas, err = banco.Query(ctx, `SELECT pedido_id, nome FROM item
			WHERE pedido_id = ANY($1)`, pagina)
		checar(err)
		itens, err := pgx.CollectRows(linhas, pgx.RowToStructByPos[item])
		checar(err)

		porPedido := map[int][]string{}
		for _, it := range itens {
			porPedido[it.PedidoID] = append(porPedido[it.PedidoID], it.Nome)
		}
		fmt.Printf("N = %4d  loop: %4d consultas | ANY: 2 consultas,"+
			" %4d linhas de item, %4d grupos\n",
			n, 1+n, len(itens), len(porPedido))
	}
}

func checar(err error) {
	if err != nil {
		panic(err)
	}
}
```

```output
N =   10  loop:   11 consultas | ANY: 2 consultas,   30 linhas de item,   10 grupos
N =  100  loop:  101 consultas | ANY: 2 consultas,  300 linhas de item,  100 grupos
N = 1000  loop: 1001 consultas | ANY: 2 consultas, 3000 linhas de item, 1000 grupos
```

```notes
38 = "A página inteira vai num parâmetro."
45 = "Uma passada nas linhas monta os grupos."
```

## incidente-pagina.log

{{quiz:c2-incident-2}}

# O contexto lembra de tudo

- Na transação, o contexto de persistência é um mapa id → entidade: o mesmo id devolve o mesmo objeto, sem segundo SELECT.
- O Hibernate guarda uma foto ao carregar; no flush, antes do commit, compara e faz UPDATE só do que mudou. save() numa entidade gerenciada é redundante.
- Fora da transação a entidade fica detached: mudar não gera SQL, e save() dela vira merge, com SELECT e depois UPDATE.
- Qualquer set numa entidade managed vira UPDATE no commit, mesmo que eu só quisesse formatar a resposta.

## ideia.md

```md
# O contexto lembra de tudo
- **Mapa de identidade**: dentro da transação, um id, uma instância.
- **Foto**: ao carregar, o Hibernate guarda o estado de cada entidade.
- **Flush**: antes do COMMIT, e antes de consulta que dependa do que mudou.
- **Dirty checking**: no flush, compara com a foto e faz UPDATE só das alteradas.
- Estados: **transient** (new), **managed** (no contexto), **detached** (contexto fechado). Há também removed.
```

```notes
3 = "Mudar para o mesmo valor não gera UPDATE (conferido no Hibernate 6.6)."
5 = "Por padrão o UPDATE grava todas as colunas; @DynamicUpdate grava só as alteradas."
```

```panel
kind = "flow"
title = "A vida de uma entidade"
steps = [
  "new",
  "persist ou findById",
  "flush + COMMIT",
  "contexto fecha",
  "save()",
]
```

## ContextoDePersistencia.java

```java
import java.util.*;

public class ContextoDePersistencia {
    static class Cliente {
        final long id;
        String nome;
        Cliente(long id, String nome) {
            this.id = id;
            this.nome = nome;
        }
    }
    static Map<Long, String> tabela =
        new TreeMap<>(Map.of(1L, "Ana", 2L, "Bia"));
    static void sql(String s) {
        System.out.println("  SQL: " + s);
    }

    static class EntityManager {
        Map<Long, Cliente> gerenciadas = new HashMap<>();
        Map<Long, String> fotos = new HashMap<>();

        Cliente find(long id) {
            var c = gerenciadas.get(id);
            if (c != null) return c;
            sql("select ... where id = " + id);
            c = new Cliente(id, tabela.get(id));
            gerenciadas.put(id, c);
            fotos.put(id, c.nome);
            return c;
        }
        Cliente merge(Cliente detached) {
            var c = find(detached.id);
            c.nome = detached.nome;
            return c;
        }
        void flush() {
            for (var c : gerenciadas.values())
                if (!c.nome.equals(fotos.get(c.id))) {
                    sql("update ... set nome = '"
                        + c.nome + "'");
                    tabela.put(c.id, c.nome);
                    fotos.put(c.id, c.nome);
                }
        }
        void close() {
            gerenciadas.clear();
            fotos.clear();
        }
    }

    public static void main(String[] args) {
        System.out.println("1) find(1) duas vezes:");
        var em = new EntityManager();
        var a = em.find(1);
        System.out.println("  mesma instância? "
            + (a == em.find(1)));
        System.out.println("2) setNome, sem save():");
        a.nome = "Ana Souza";
        em.flush();
        System.out.println("3) commit sem mudança:");
        em.flush();
        System.out.println("  (nenhum UPDATE)");
        System.out.println("4) depois do commit:");
        em.close(); // a fica detached
        a.nome = "Ana S.";
        System.out.println("  banco: " + tabela.get(1L));
        System.out.println("5) save() da detached:");
        var em2 = new EntityManager();
        var b = em2.merge(a);
        System.out.println("  outra instância? "
            + (b != a));
        em2.flush();
    }
}
```

```output
1) find(1) duas vezes:
  SQL: select ... where id = 1
  mesma instância? true
2) setNome, sem save():
  SQL: update ... set nome = 'Ana Souza'
3) commit sem mudança:
  (nenhum UPDATE)
4) depois do commit:
  banco: Ana Souza
5) save() da detached:
  SQL: select ... where id = 1
  outra instância? true
  SQL: update ... set nome = 'Ana S.'
```

```notes
24 = "Mapa de identidade: já está no contexto, nada de SQL."
38 = "Dirty checking: compara com a foto do carregamento."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Linhas viram cópias {track=go}

- O pgx não guarda contexto nem snapshot: cada leitura cria valores novos.
- Mudar um campo muda só a minha struct; o banco muda quando envio o UPDATE.
- Atribuir uma struct a copia, e o range me entrega uma cópia de cada elemento.
- RowsAffected diz quantas linhas uma escrita alterou.

## ideia.md

```md
# Linhas viram cópias
- Ler o mesmo id duas vezes envia duas consultas e cria **duas structs**.
- Não há dirty checking: mudar um campo não envia SQL.
- A escrita é explícita: `Exec` com `UPDATE`, conferindo `RowsAffected`.
- Em `for _, p := range lista`, `p` é uma **cópia**: para mudar o elemento, uso `lista[i]`.
- Ter uma instância por id é trabalho meu: um `map[int]*Cliente` no escopo da requisição.
```

```notes
3 = "Dirty checking é o que um ORM faz no commit. O pgx não tem."
```

## copias.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
)

type cliente struct {
	ID   int
	Nome string
}

func buscar(ctx context.Context, banco *pgx.Conn, id int) *cliente {
	linhas, _ := banco.Query(ctx,
		"SELECT id, nome FROM cliente WHERE id = $1", id)
	c, err := pgx.CollectExactlyOneRow(linhas,
		pgx.RowToAddrOfStructByPos[cliente])
	checar(err)
	return c
}

func main() {
	ctx := context.Background()
	banco, err := pgx.Connect(ctx, os.Getenv("DATABASE_URL"))
	checar(err)
	defer banco.Close(ctx)
	_, err = banco.Exec(ctx, `CREATE TABLE cliente (id int, nome text);
		INSERT INTO cliente VALUES (1, 'Ana')`)
	checar(err)

	a, b := buscar(ctx, banco, 1), buscar(ctx, banco, 1)
	fmt.Println("mesmo ponteiro?", a == b)

	a.Nome = "Ana Souza"
	fmt.Println("depois de mudar o campo:", buscar(ctx, banco, 1).Nome)

	tag, err := banco.Exec(ctx,
		"UPDATE cliente SET nome = $1 WHERE id = $2", a.Nome, a.ID)
	checar(err)
	fmt.Println("depois do UPDATE:", buscar(ctx, banco, 1).Nome,
		"| linhas:", tag.RowsAffected())
	fmt.Println("a outra cópia:", b.Nome)
}

func checar(err error) {
	if err != nil {
		panic(err)
	}
}
```

```output
mesmo ponteiro? false
depois de mudar o campo: Ana
depois do UPDATE: Ana Souza | linhas: 1
a outra cópia: Ana
```

```notes
34 = "Duas leituras, duas structs."
40 = "Só esta linha muda o banco."
```

## armadilha.go

{{quiz:c3-trap-2}}

# Quando o contexto fecha

- LazyInitializationException é lazy tocado com o contexto fechado, em geral no controller ou no JSON.
- A correção é carregar na transação o que o caso de uso usa: fetch join, @EntityGraph ou DTO. EAGER e open-in-view só escondem.
- O open-in-view, ligado por padrão no Spring Boot, segura a conexão até o fim da requisição. Eu desligo.
- Padrões do JPA: para-muitos LAZY, para-um EAGER. Eu marco @ManyToOne e @OneToOne como LAZY.

## ideia.md

```md
# Quando o contexto fecha
- **LazyInitializationException**: proxy tocado sem contexto ("no Session").
- O Spring Boot liga o **open-in-view**: o contexto fica aberto até a resposta sair.
- O preço: SELECT escondido ao gerar o **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript) e conexão presa a requisição inteira.
- Eu desligo: `spring.jpa.open-in-view=false`. O lazy escondido vira exceção nos testes.
- Correção: carregar **na transação** o que o caso de uso usa: fetch join, `@EntityGraph` ou DTO.
```

```notes
3 = "Na subida vem o WARN \"spring.jpa.open-in-view is enabled by default\"."
```

```panel
kind = "table"
title = "Padrões de fetch do JPA"
caption = "Em JPQL, um @ManyToOne EAGER ainda pode virar uma consulta extra por linha."
header = ["Anotação", "Padrão", "O que eu faço"]
rows = [
  ["`@OneToMany`, `@ManyToMany`", "LAZY", "deixo LAZY"],
  ["`@ManyToOne`, `@OneToOne`", "EAGER", "marco LAZY"],
]
```

## incidente-lazy.log

{{quiz:c4-incident-1}}

## incidente-pool.log

{{quiz:c4-incident-2}}

# Linhas abertas seguram a conexão {track=go}

- Um Query no pool fica com uma conexão até as Rows fecharem.
- Um return antecipado não as fecha.
- Uma consulta dentro do loop pega uma segunda conexão.
- rows.Err() diz se a lista está completa.

## ideia.md

```md
# Linhas abertas seguram a conexão
- `pool.Query` pega uma conexão e só a devolve quando as **Rows** fecham.
- `defer rows.Close()` logo depois de conferir o erro cobre todo `return`.
- `pgx.CollectRows` lê tudo e fecha: aí posso consultar de novo.
- `rows.Next()` retorna false no fim **e** na falha: `rows.Err()` diz qual foi.
```

```notes
2 = "`QueryRow` a devolve dentro do `Scan`."
```

## incidente-aninhado.log

{{quiz:c4-incident-3}}

## incidente-pool.log

{{quiz:c4-incident-4}}

# Mais fundo: o contexto é um cache

- Bulk update em JPQL passa por fora do contexto: @Modifying(clearAutomatically = true), e flushAutomatically se houver mudança pendente.
- readOnly = true com Hibernate põe o flush em MANUAL e não guarda fotos: sem dirty checking, menos memória e CPU.
- Exportar milhões de entidades enche o contexto: Stream com fetch size e clear() em lotes, StatelessSession, ou DTO com JdbcClient.
- Em entidade: equals por id com checagem de null, hashCode que não depende do id, instanceof e getter, porque o proxy é subclasse.

## incidente-bulk.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# O contexto cresce e não vê o que passa por fora
- `@Transactional(readOnly = true)` com Hibernate: flush **MANUAL**, sessão read-only, sem fotos, sem dirty checking.
- Economiza memória e CPU (Central Processing Unit, Unidade Central de Processamento), e chama `Connection.setReadOnly(true)`, uma dica ao driver.
- Toda entidade carregada fica no contexto até o fim da transação: exportar milhões termina em OOM (Out Of Memory, Sem Memória), o `OutOfMemoryError`.
- Saídas: Stream com fetch size e `entityManager.clear()` a cada poucos milhares; `StatelessSession`, que não tem contexto; ou DTO com JdbcClient, o que eu prefiro para exportar.
```

```notes
5 = "No PostgreSQL, o fetch size só vale com autocommit desligado, isto é, dentro de transação."
```

## IdNoHash.java

```java
import java.util.*;

public class IdNoHash {
    static class PorId {
        Long id;
        @Override public boolean equals(Object o) {
            return o instanceof PorId p
                && Objects.equals(id, p.id);
        }
        @Override public int hashCode() {
            return Objects.hash(id);
        }
    }

    static class Seguro {
        Long id;
        Long getId() { return id; }
        @Override public boolean equals(Object o) {
            if (this == o) return true;
            return o instanceof Seguro s
                && id != null && id.equals(s.getId());
        }
        @Override public int hashCode() {
            return getClass().hashCode();
        }
    }

    public static void main(String[] a) {
        var p = new PorId();
        var set = new HashSet<PorId>();
        set.add(p);  // id ainda null
        p.id = 42L;  // o persist gerou o id
        System.out.println("hash do id: contains = "
            + set.contains(p));

        var s = new Seguro();
        var set2 = new HashSet<Seguro>();
        set2.add(s);
        s.id = 42L;
        System.out.println("hash da classe: contains = "
            + set2.contains(s));
    }
}
```

```output
hash do id: contains = false
hash da classe: contains = true
```

```notes
10 = "O @Data do Lombok gera equals e hashCode assim, mas com todos os campos, inclusive as associações lazy."
11 = "O hash muda quando o id sai de null: o objeto fica no balde antigo."
20 = "instanceof, não getClass(): o proxy do Hibernate (lazy ou getReference) é uma subclasse gerada da entidade."
21 = "Pelo getter: no proxy, o campo id fica null até ele inicializar."
24 = "Parece estranho, mas não muda no persist. Custa só em Sets enormes da mesma entidade."
```

# Grandes volumes e structs velhas {track=go}

- Um UPDATE em massa muda linhas, não as structs que já li.
- Gravar uma struct velha inteira devolve valores antigos: atualizo só o que mudei.
- CollectRows guarda todas as linhas; ForEachRow ou Next tratam uma por vez.
- Um pgx.Batch envia muitos comandos numa ida e volta.

## ideia.md

```md
# Grandes volumes e structs velhas
- Uma slice de structs é uma foto do momento da consulta: escritas posteriores não chegam nela.
- `UPDATE ... WHERE` trata um milhão de linhas sem trazer nenhuma.
- **CollectRows** monta a slice inteira: milhões de linhas podem terminar em **OOM** (Out Of Memory).
- `pgx.ForEachRow` lê cada linha nas mesmas variáveis e chama a minha função.
- Um **pgx.Batch** enfileira comandos e os envia juntos: uma ida e volta.
```

```notes
3 = "A contagem volta no command tag."
```

## fluxo.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
)

const consulta = "SELECT g::int FROM generate_series(1, 100000) g"

func main() {
	ctx := context.Background()
	banco, err := pgx.Connect(ctx, os.Getenv("DATABASE_URL"))
	checar(err)
	defer banco.Close(ctx)

	linhas, err := banco.Query(ctx, consulta)
	checar(err)
	todas, err := pgx.CollectRows(linhas, pgx.RowTo[int])
	checar(err)
	fmt.Println("CollectRows: valores na memória de uma vez:", len(todas))

	linhas, err = banco.Query(ctx, consulta)
	checar(err)
	var v, soma int
	tag, err := pgx.ForEachRow(linhas, []any{&v}, func() error {
		soma += v // uma linha por vez
		return nil
	})
	checar(err)
	fmt.Println("ForEachRow: linhas vistas:", tag.RowsAffected(),
		"| soma:", soma)
}

func checar(err error) {
	if err != nil {
		panic(err)
	}
}
```

```output
CollectRows: valores na memória de uma vez: 100000
ForEachRow: linhas vistas: 100000 | soma: 5000050000
```

```notes
21 = "Os 100000 valores ficam na slice."
29 = "`v` é sobrescrito a cada linha."
```

## incidente-bulk.log

{{quiz:c5-incident-2}}
