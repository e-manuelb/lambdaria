+++
title = "SQL e modelo relacional"
npc = "Fichária Rosalva"
hello = [
  "Cuidado com a gaveta, ela range. Cada ficha deste fichário tem um número carimbado, e nenhum se repete.",
  "Quer o cliente de um pedido? Siga o número até o outro fichário. Só não confie no NULL.",
]
after = "Filtro do lado direito vai no ON. No WHERE, quem não tem par some sem fazer barulho."

[techniques.filter-in-on]
name = "Filtro no ON do LEFT JOIN"
desc = "Condição sobre a tabela da direita vai no ON; no WHERE, as linhas sem par somem e o left vira inner."

[techniques.not-exists]
name = "NOT EXISTS no anti-join"
desc = "Para achar quem não tem par, use NOT EXISTS: um NULL na subconsulta esvazia o NOT IN sem erro nenhum."

[techniques.count-column]
name = "count(coluna) e coalesce"
desc = "Num LEFT JOIN, count(p.id) conta só os pares (0 para quem não tem) e coalesce(sum(...), 0) troca o NULL por zero."
+++

# Join devolve pares, e o NULL não casa

- As tabelas se ligam por valor: a PK identifica a linha e a FK guarda a PK da outra tabela. No JPA, o @ManyToOne é só a coluna cliente_id.
- NULL é desconhecido: NULL = NULL não dá verdadeiro, e WHERE e ON só deixam passar o que é verdadeiro.
- Cada linha do join é um par: INNER traz só os pares, LEFT também as sobras da esquerda com NULL, FULL as sobras dos dois lados.
- Para quem não tem par, uso NOT EXISTS: basta um NULL na subconsulta para o NOT IN devolver zero linhas, sem erro.

## ideia.md

```md
# Join devolve pares, e o NULL não casa
- Em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada), as tabelas se ligam por valor, não por ponteiro.
- A **PK** (Primary Key, Chave Primária) identifica cada linha.
- A **FK** (Foreign Key, Chave Estrangeira) guarda a PK de outra tabela, e o banco garante que ela exista.
- **NULL** é desconhecido: `NULL = NULL` não é verdadeiro. WHERE e ON só deixam passar o verdadeiro.
- **INNER** traz só os pares. **LEFT** traz também as sobras da esquerda; **FULL**, as dos dois lados.
- Cada linha do resultado é **um par**, não um cliente.
```

```notes
4 = "No JPA (Jakarta Persistence API, API de Persistência Jakarta), `@ManyToOne(optional = false)` vira `cliente_id not null references clientes(id)`."
5 = "`x NOT IN (1, NULL)` é `x <> 1 AND x <> NULL`: a última é desconhecida, e a linha nunca passa. `NOT EXISTS` só pergunta se existe par."
```

```panel
kind = "table"
title = "Os dados do capítulo"
caption = "Ana tem 2 pedidos, Bruno 1, Carla nenhum. O 13 é de convidado."
header = ["clientes", "pedidos (id → cliente_id)"]
rows = [
  ["1 Ana", "10 → 1"],
  ["2 Bruno", "11 → 1"],
  ["3 Carla", "12 → 2"],
  ["", "13 → NULL"],
]
```

## JoinNaMao.java

```java
import java.util.*;

public class JoinNaMao {
    record Cliente(int id, String nome) {}
    record Pedido(int id, Integer clienteId) {}
    static final List<Cliente> CLIENTES = List.of(
        new Cliente(1, "Ana"),
        new Cliente(2, "Bruno"),
        new Cliente(3, "Carla"));
    static final List<Pedido> PEDIDOS = List.of(
        new Pedido(10, 1), new Pedido(11, 1),
        new Pedido(12, 2), new Pedido(13, null));

    static List<String> nestedLoop(String tipo) {
        var saida = new ArrayList<String>();
        var casados = new HashSet<Integer>();
        for (Cliente c : CLIENTES) {
            boolean casou = false;
            for (Pedido p : PEDIDOS) {
                if (p.clienteId() != null
                        && p.clienteId() == c.id()) {
                    saida.add(c.nome() + " | " + p.id());
                    casou = true;
                    casados.add(p.id());
                }
            }
            if (!casou && !tipo.equals("INNER"))
                saida.add(c.nome() + " | NULL");
        }
        if (tipo.equals("FULL"))
            for (Pedido p : PEDIDOS)
                if (!casados.contains(p.id()))
                    saida.add("NULL | " + p.id());
        return saida;
    }

    public static void main(String[] args) {
        for (var t : List.of("INNER", "LEFT", "FULL")) {
            var r = nestedLoop(t);
            System.out.println(t + ": " + r.size()
                + " linhas");
            r.forEach(l -> System.out.println("  " + l));
        }
    }
}
```

```output
INNER: 3 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
LEFT: 4 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
FULL: 5 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
  NULL | 13
```

```notes
20 = "NULL não é igual a nada, nem a outro NULL: o pedido 13 nunca casa."
27 = "A sobra entra uma vez, com NULL do outro lado."
```

```python name=join_na_mao.py
from typing import NamedTuple

class Cliente(NamedTuple):
    id: int
    nome: str

class Pedido(NamedTuple):
    id: int
    cliente_id: int | None

CLIENTES = [Cliente(1, "Ana"), Cliente(2, "Bruno"),
            Cliente(3, "Carla")]
PEDIDOS = [Pedido(10, 1), Pedido(11, 1),
           Pedido(12, 2), Pedido(13, None)]

def igual(a, b):
    if a is None or b is None:
        return None  # desconhecido, como no SQL
    return a == b

def nested_loop(tipo):
    saida, casados = [], set()
    for c in CLIENTES:
        achou = False
        for p in PEDIDOS:
            if igual(p.cliente_id, c.id):
                saida.append(f"{c.nome} | {p.id}")
                casados.add(p.id)
                achou = True
        if not achou and tipo != "INNER":
            saida.append(f"{c.nome} | NULL")
    if tipo == "FULL":
        saida += [f"NULL | {p.id}" for p in PEDIDOS
                  if p.id not in casados]
    return saida

for tipo in ("INNER", "LEFT", "FULL"):
    linhas = nested_loop(tipo)
    print(f"{tipo}: {len(linhas)} linhas")
    for linha in linhas:
        print(f"  {linha}")
```

```output
INNER: 3 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
LEFT: 4 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
FULL: 5 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
  NULL | 13
```

```notes
22 = "Em Python, `None == None` é `True`; no SQL, `NULL = NULL` é desconhecido. A função precisa dizer isso."
```

```go name=join_na_mao.go
package main

import "fmt"

type Cliente struct {
	ID   int
	Nome string
}

type Pedido struct {
	ID        int
	ClienteID *int // nil é o NULL
}

var clientes = []Cliente{{1, "Ana"}, {2, "Bruno"}, {3, "Carla"}}

func ref(id int) *int { return &id }

var pedidos = []Pedido{
	{10, ref(1)}, {11, ref(1)},
	{12, ref(2)}, {13, nil},
}

func nestedLoop(tipo string) []string {
	var saida []string
	casados := map[int]bool{}
	for _, c := range clientes {
		casou := false
		for _, p := range pedidos {
			if p.ClienteID != nil && *p.ClienteID == c.ID {
				saida = append(saida, fmt.Sprintf("%s | %d", c.Nome, p.ID))
				casou = true
				casados[p.ID] = true
			}
		}
		if !casou && tipo != "INNER" {
			saida = append(saida, c.Nome+" | NULL")
		}
	}
	if tipo == "FULL" {
		for _, p := range pedidos {
			if !casados[p.ID] {
				saida = append(saida, fmt.Sprintf("NULL | %d", p.ID))
			}
		}
	}
	return saida
}

func main() {
	for _, tipo := range []string{"INNER", "LEFT", "FULL"} {
		linhas := nestedLoop(tipo)
		fmt.Printf("%s: %d linhas\n", tipo, len(linhas))
		for _, linha := range linhas {
			fmt.Println("  " + linha)
		}
	}
}
```

```output
INNER: 3 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
LEFT: 4 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
FULL: 5 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
  NULL | 13
```

```notes
30 = "NULL não é igual a nada, nem a outro NULL: o pedido 13 nunca casa."
36 = "A sobra entra uma vez, com NULL do outro lado."
```

```typescript name=join-na-mao.ts
type Cliente = { id: number; nome: string };
type Pedido = { id: number; clienteId: number | null };

const CLIENTES: Cliente[] = [
  { id: 1, nome: "Ana" },
  { id: 2, nome: "Bruno" },
  { id: 3, nome: "Carla" },
];
const PEDIDOS: Pedido[] = [
  { id: 10, clienteId: 1 },
  { id: 11, clienteId: 1 },
  { id: 12, clienteId: 2 },
  { id: 13, clienteId: null },
];

function nestedLoop(tipo: string): string[] {
  const saida: string[] = [];
  const casados = new Set<number>();
  for (const c of CLIENTES) {
    let casou = false;
    for (const p of PEDIDOS) {
      if (p.clienteId === c.id) {
        saida.push(`${c.nome} | ${p.id}`);
        casou = true;
        casados.add(p.id);
      }
    }
    if (!casou && tipo !== "INNER")
      saida.push(`${c.nome} | NULL`);
  }
  if (tipo === "FULL")
    for (const p of PEDIDOS)
      if (!casados.has(p.id))
        saida.push(`NULL | ${p.id}`);
  return saida;
}

for (const t of ["INNER", "LEFT", "FULL"]) {
  const r = nestedLoop(t);
  console.log(`${t}: ${r.length} linhas`);
  for (const l of r) console.log(`  ${l}`);
}
```

```output
INNER: 3 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
LEFT: 4 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
FULL: 5 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
  NULL | 13
```

```notes
22 = "`null` não casa com id nenhum: o pedido 13 nunca faz par. Atenção: em JS `null === null` é `true`; no SQL, não."
28 = "A sobra entra uma vez, com NULL do outro lado."
```

```kotlin name=join_na_mao.kt
data class Cliente(val id: Int, val nome: String)
data class Pedido(val id: Int, val clienteId: Int?)

val clientes = listOf(
    Cliente(1, "Ana"), Cliente(2, "Bruno"),
    Cliente(3, "Carla"))
val pedidos = listOf(
    Pedido(10, 1), Pedido(11, 1),
    Pedido(12, 2), Pedido(13, null))

fun nestedLoop(tipo: String): List<String> {
    val casados = mutableSetOf<Int>()
    val saida = clientes.flatMap { c ->
        val meus = pedidos.filter { it.clienteId == c.id }
        casados += meus.map { it.id }
        when {
            meus.isNotEmpty() ->
                meus.map { "${c.nome} | ${it.id}" }
            tipo == "INNER" -> emptyList()
            else -> listOf("${c.nome} | NULL")
        }
    }
    if (tipo != "FULL") return saida
    return saida + pedidos.filter { it.id !in casados }
        .map { "NULL | ${it.id}" }
}

fun main() {
    for (tipo in listOf("INNER", "LEFT", "FULL")) {
        val saida = nestedLoop(tipo)
        println("$tipo: ${saida.size} linhas")
        saida.forEach { println("  $it") }
    }
}
```

```output
INNER: 3 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
LEFT: 4 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
FULL: 5 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
  NULL | 13
```

```notes
14 = "Em Kotlin, `null == null` é `true`; aqui `c.id` nunca é nulo, então o pedido 13 nunca casa."
20 = "A sobra entra uma vez, com NULL no outro lado."
```

```php name=join_na_mao.php
<?php

declare(strict_types=1);

final readonly class Cliente
{
    public function __construct(
        public int $id, public string $nome) {}
}

final readonly class Pedido
{
    public function __construct(
        public int $id, public ?int $clienteId) {}
}

/** @return list<string> */
function nestedLoop(string $tipo): array
{
    $clientes = [new Cliente(1, "Ana"),
        new Cliente(2, "Bruno"), new Cliente(3, "Carla")];
    $pedidos = [new Pedido(10, 1), new Pedido(11, 1),
        new Pedido(12, 2), new Pedido(13, null)];
    $saida = [];
    $casados = [];
    foreach ($clientes as $c) {
        $casou = false;
        foreach ($pedidos as $p) {
            if ($p->clienteId === $c->id) {
                $saida[] = "{$c->nome} | {$p->id}";
                $casados[$p->id] = true;
                $casou = true;
            }
        }
        if (!$casou && $tipo !== "INNER") {
            $saida[] = "{$c->nome} | NULL";
        }
    }
    if ($tipo === "FULL") {
        foreach ($pedidos as $p) {
            if (!isset($casados[$p->id])) {
                $saida[] = "NULL | {$p->id}";
            }
        }
    }
    return $saida;
}

foreach (["INNER", "LEFT", "FULL"] as $tipo) {
    $linhas = nestedLoop($tipo);
    echo $tipo, ": ", count($linhas), " linhas\n";
    foreach ($linhas as $linha) {
        echo "  ", $linha, "\n";
    }
}
```

```output
INNER: 3 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
LEFT: 4 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
FULL: 5 linhas
  Ana | 10
  Ana | 11
  Bruno | 12
  Carla | NULL
  NULL | 13
```

```notes
29 = "`===` compara tipo e valor: um cliente nulo não casa com id nenhum, já `null == 0` daria `true`. Em SQL, `o.customer_id = c.id` nunca casa com NULL."
```

```panel
kind = "table"
title = "Quem aparece"
caption = "O RIGHT é o espelho do LEFT: o banco o executa trocando os lados."
header = ["Join", "Quem aparece", "Linhas"]
rows = [
  ["INNER", "só os pares", "3"],
  ["LEFT", "pares + Carla", "4"],
  ["FULL", "pares + Carla + pedido 13", "5"],
]
```

# ON, WHERE e a ordem que o SQL segue

- Ordem lógica: FROM e ON, WHERE, GROUP BY, HAVING, SELECT, ORDER BY. O apelido do SELECT não existe no WHERE, mas existe no ORDER BY.
- O ON decide quem casa e o WHERE filtra depois: filtro na direita de um LEFT vai no ON, ou o left vira inner.
- count(*) conta a sobra do LEFT como 1; count(p.id) ignora NULL e dá 0.
- sum de nenhuma linha é NULL, não 0: uso coalesce(sum(...), 0) antes de o valor chegar num BigDecimal.

## ideia.md

```md
# A ordem que o SQL segue
- A ordem **lógica** não é a da escrita (veja ao lado).
- O apelido nasce no SELECT: não existe no WHERE, existe no ORDER BY.
- O **ON** decide quem casa. O **WHERE** filtra depois, e `NULL > 50` é desconhecido.
- Agregados ignoram NULL: `sum` sem valor dá NULL; `coalesce(x, 0)` o troca por 0. Só `count(*)` conta a linha.
```

```panel
kind = "table"
title = "Ordem lógica"
header = ["Ordem", "Cláusula", "Consequência"]
rows = [
  ["1", "FROM / JOIN ... ON", "o ON decide quem casa"],
  ["2", "WHERE", "sem apelidos nem agregações"],
  ["3", "GROUP BY", "depois, só colunas agrupadas ou agregadas"],
  ["4", "HAVING", "filtra por sum, count"],
  ["5", "SELECT", "os apelidos nascem aqui"],
  ["6", "ORDER BY / LIMIT", "usa apelidos; sem ele, ordem não garantida"],
]
```

## JoinFichas.java

```java
import java.util.*;
import java.util.function.Predicate;

public class JoinFichas {
    record Pedido(int id, Integer cli, int valor) {}
    record Linha(String nome, Pedido p) {
        public String toString() {
            return nome + " | "
                + (p == null ? "NULL" : p.id());
        }
    }
    static final Map<Integer, String> CLI = new TreeMap<>(
        Map.of(1, "Ana", 2, "Bruno", 3, "Carla"));
    static final List<Pedido> PEDS = List.of(
        new Pedido(10, 1, 120), new Pedido(11, 1, 35),
        new Pedido(12, 2, 80), new Pedido(13, null, 42));

    static List<Linha> leftJoin(Predicate<Pedido> on) {
        var r = new ArrayList<Linha>();
        CLI.forEach((id, nome) -> {
            int antes = r.size();
            for (Pedido p : PEDS) // NULL não casa
                if (id.equals(p.cli()) && on.test(p))
                    r.add(new Linha(nome, p));
            if (r.size() == antes) // sobra com NULL
                r.add(new Linha(nome, null));
        });
        return r;
    }

    public static void main(String[] args) {
        System.out.println("ON valor > 50:\n  "
            + leftJoin(p -> p.valor() > 50));
        // WHERE roda depois: NULL > 50 é desconhecido
        System.out.println("WHERE valor > 50:\n  "
            + leftJoin(p -> true).stream().filter(l ->
                l.p() != null && l.p().valor() > 50)
                .toList());
    }
}
```

```output
ON valor > 50:
  [Ana | 10, Bruno | 12, Carla | NULL]
WHERE valor > 50:
  [Ana | 10, Bruno | 12]
```

```notes
37 = "O WHERE roda depois do join: para a Carla, `NULL > 50` é desconhecido e a linha cai."
```

```python name=join_fichas.py
from typing import NamedTuple

class Pedido(NamedTuple):
    id: int
    cli: int | None
    valor: int

CLI = {1: "Ana", 2: "Bruno", 3: "Carla"}
PEDIDOS = [Pedido(10, 1, 120), Pedido(11, 1, 35),
           Pedido(12, 2, 80), Pedido(13, None, 42)]

def left_join(on):
    for cid, nome in CLI.items():
        achados = [p for p in PEDIDOS
                   if p.cli == cid and on(p)]
        for p in achados or [None]:  # sobra: None
            yield nome, p

def mostrar(linhas):
    return ", ".join(
        f"{nome} | {p.id if p else 'NULL'}"
        for nome, p in linhas)

com_on = left_join(lambda p: p.valor > 50)
print(f"ON valor > 50:\n  {mostrar(com_on)}")

# o WHERE roda depois: NULL > 50 é desconhecido
com_where = ((nome, p)
             for nome, p in left_join(lambda p: True)
             if p is not None and p.valor > 50)
print(f"WHERE valor > 50:\n  {mostrar(com_where)}")
```

```output
ON valor > 50:
  Ana | 10, Bruno | 12, Carla | NULL
WHERE valor > 50:
  Ana | 10, Bruno | 12
```

```notes
30 = "O WHERE roda depois do join. Para a Carla, `p` é `None`: em Python o filtro precisa testar isso antes de ler `p.valor`."
```

```go name=join_fichas.go
package main

import (
	"fmt"
	"slices"
	"strings"
)

type Pedido struct {
	ID, Valor int
	Cliente   *int
}

type Linha struct {
	Nome   string
	Pedido *Pedido // nil é o lado NULL
}

func (l Linha) String() string {
	if l.Pedido == nil {
		return l.Nome + " | NULL"
	}
	return fmt.Sprintf("%s | %d", l.Nome, l.Pedido.ID)
}

var nomes = []string{"Ana", "Bruno", "Carla"} // ids 1, 2, 3

func ref(id int) *int { return &id }

var pedidos = []Pedido{
	{10, 120, ref(1)}, {11, 35, ref(1)},
	{12, 80, ref(2)}, {13, 42, nil},
}

func leftJoin(on func(Pedido) bool) []Linha {
	var resultado []Linha
	for i, nome := range nomes {
		antes := len(resultado)
		for _, p := range pedidos { // NULL não casa
			if p.Cliente != nil && *p.Cliente == i+1 && on(p) {
				resultado = append(resultado, Linha{nome, &p})
			}
		}
		if len(resultado) == antes { // sobra com NULL
			resultado = append(resultado, Linha{nome, nil})
		}
	}
	return resultado
}

func mostrar(linhas []Linha) string {
	partes := make([]string, len(linhas))
	for i, l := range linhas {
		partes[i] = l.String()
	}
	return "[" + strings.Join(partes, ", ") + "]"
}

func main() {
	fmt.Println("ON valor > 50:\n  " +
		mostrar(leftJoin(func(p Pedido) bool { return p.Valor > 50 })))
	// WHERE roda depois: NULL > 50 é desconhecido
	todas := leftJoin(func(Pedido) bool { return true })
	ficam := slices.DeleteFunc(todas, func(l Linha) bool {
		return l.Pedido == nil || l.Pedido.Valor <= 50
	})
	fmt.Println("WHERE valor > 50:\n  " + mostrar(ficam))
}
```

```output
ON valor > 50:
  [Ana | 10, Bruno | 12, Carla | NULL]
WHERE valor > 50:
  [Ana | 10, Bruno | 12]
```

```notes
65 = "O WHERE roda depois do join: para a Carla, `NULL > 50` é desconhecido e a linha cai."
```

```typescript name=join-fichas.ts
type Pedido = { id: number; cli: number | null; valor: number };
type Linha = { nome: string; p: Pedido | null };

const CLI = new Map([[1, "Ana"], [2, "Bruno"], [3, "Carla"]]);
const PEDS: Pedido[] = [
  { id: 10, cli: 1, valor: 120 },
  { id: 11, cli: 1, valor: 35 },
  { id: 12, cli: 2, valor: 80 },
  { id: 13, cli: null, valor: 42 },
];

function leftJoin(on: (p: Pedido) => boolean): Linha[] {
  const r: Linha[] = [];
  for (const [id, nome] of CLI) {
    const antes = r.length;
    for (const p of PEDS) // NULL não casa
      if (p.cli === id && on(p)) r.push({ nome, p });
    if (r.length === antes) // sobra com NULL
      r.push({ nome, p: null });
  }
  return r;
}

const mostrar = (linhas: Linha[]): string =>
  "[" + linhas
    .map((l) => `${l.nome} | ${l.p?.id ?? "NULL"}`)
    .join(", ") + "]";

console.log("ON valor > 50:");
console.log(`  ${mostrar(leftJoin((p) => p.valor > 50))}`);
// WHERE roda depois: NULL > 50 é desconhecido
const depois = leftJoin(() => true).filter(
  (l) => l.p !== null && l.p.valor > 50,
);
console.log("WHERE valor > 50:");
console.log(`  ${mostrar(depois)}`);
```

```output
ON valor > 50:
  [Ana | 10, Bruno | 12, Carla | NULL]
WHERE valor > 50:
  [Ana | 10, Bruno | 12]
```

```notes
33 = "O WHERE roda depois do join: a Carla não tem pedido, `NULL > 50` é desconhecido e a linha cai."
```

```kotlin name=join_fichas.kt
data class Pedido(val id: Int, val cli: Int?, val valor: Int)

data class Linha(val nome: String, val pedido: Pedido?) {
    override fun toString() = "$nome | ${pedido?.id ?: "NULL"}"
}

val clientes = mapOf(1 to "Ana", 2 to "Bruno", 3 to "Carla")
val pedidos = listOf(
    Pedido(10, 1, 120), Pedido(11, 1, 35),
    Pedido(12, 2, 80), Pedido(13, null, 42))

fun leftJoin(on: (Pedido) -> Boolean): List<Linha> =
    clientes.flatMap { (id, nome) ->
        pedidos.filter { it.cli == id && on(it) }
            .map { Linha(nome, it) }
            .ifEmpty { listOf(Linha(nome, null)) }
    }

fun main() {
    println("ON valor > 50:\n  ${leftJoin { it.valor > 50 }}")
    // WHERE roda depois: NULL > 50 é desconhecido
    val depois = leftJoin { true }.filter { linha ->
        linha.pedido?.let { it.valor > 50 } == true
    }
    println("WHERE valor > 50:\n  $depois")
}
```

```output
ON valor > 50:
  [Ana | 10, Bruno | 12, Carla | NULL]
WHERE valor > 50:
  [Ana | 10, Bruno | 12]
```

```notes
16 = "O `ON` filtra antes daqui: sem pedido que case, ainda sai linha."
23 = "O `pedido` da Carla é nulo: `null == true` é falso."
```

```php name=join_fichas.php
<?php

declare(strict_types=1);

final readonly class Pedido
{
    public function __construct(public int $id,
        public ?int $cliente, public int $valor) {}
}

final readonly class Linha
{
    public function __construct(
        public string $nome, public ?Pedido $pedido) {}
}

/**
 * @param Closure(Pedido): bool $on
 * @return list<Linha>
 */
function leftJoin(Closure $on): array
{
    $clientes = [1 => "Ana", 2 => "Bruno", 3 => "Carla"];
    $pedidos = [new Pedido(10, 1, 120), new Pedido(11, 1, 35),
        new Pedido(12, 2, 80), new Pedido(13, null, 42)];
    $linhas = [];
    foreach ($clientes as $id => $nome) {
        $meus = array_filter($pedidos, // null nunca casa
            fn (Pedido $p) => $p->cliente === $id && $on($p));
        foreach ($meus ?: [null] as $p) { // sobra: null
            $linhas[] = new Linha($nome, $p);
        }
    }
    return $linhas;
}

/** @param array<Linha> $linhas */
function mostrar(array $linhas): string
{
    $partes = array_map(fn (Linha $l) =>
        "{$l->nome} | " . ($l->pedido->id ?? "NULL"), $linhas);
    return "[" . implode(", ", $partes) . "]";
}

$on = leftJoin(fn (Pedido $p) => $p->valor > 50);
echo "ON valor > 50:\n  ", mostrar($on), "\n";
// WHERE roda depois, sobre as linhas do join
$where = array_filter(leftJoin(fn (Pedido $p) => true),
    fn (Linha $l) => $l->pedido !== null
        && $l->pedido->valor > 50);
echo "WHERE valor > 50:\n  ", mostrar($where), "\n";
```

```output
ON valor > 50:
  [Ana | 10, Bruno | 12, Carla | NULL]
WHERE valor > 50:
  [Ana | 10, Bruno | 12]
```

```notes
49 = "O WHERE roda após o join: Carla sai. Para Carla não há pedido: teste antes de ler `->valor`."
```

## armadilha.sql

{{quiz:c2-trap-1}}

## incidente-total.log

{{quiz:c2-incident-1}}

# Normalizar: cada fato num lugar só

- Normalizar é guardar cada fato uma vez, seguindo a dependência funcional: o que determina o quê.
- 1FN: um valor por célula. 2FN: nada depende de só um pedaço da chave composta. 3FN: coluna não chave não depende de outra não chave.
- Sem isso vêm as anomalias: um update que esquece uma cópia, um delete que leva junto outro fato, um insert impossível.
- Desnormalizo de propósito, por leitura medida ou histórico. preco_pago no item não é cópia: é o fato da venda.

## ideia.md

```md
# Cada fato num lugar só
- **Dependência funcional**: A determina B. O sku determina o nome do produto, não o preço de uma venda já feita.
- **1FN** (Primeira Forma Normal): um valor por célula, nada de lista.
- **2FN**: numa chave composta, nada depende de só um pedaço dela.
- **3FN**: coluna não chave não depende de outra não chave. Coluna UNIQUE também é chave (**chave candidata**).
- Fora disso vêm as **anomalias** de update, delete e insert.
- **Desnormalizar** é copiar um fato de propósito: só com ganho de leitura medido e alguém sincronizando as cópias.
```

```panel
kind = "table"
title = "Uma violação por forma"
caption = "Na 3FN, a cidade mora em clientes e o pedido guarda só cliente_id."
header = ["Forma", "Violação", "Anomalia"]
rows = [
  ["1FN", "`itens = \"Caneca x3; Boné x1\"` no pedido", "\"quantas canecas vendemos?\" exige quebrar texto"],
  ["2FN", "`nome_produto` no item, chave `(pedido_id, sku)`", "renomear exige um update por item; produto sem venda não tem onde entrar"],
  ["3FN", "`cidade` no pedido: depende do cliente", "Ana muda de cidade e uma linha esquecida dá duas cidades; apagar o pedido do Bruno apaga a cidade dele"],
]
```

## incidente-preco.txt

{{quiz:c3-incident-1}}

# Como o banco executa: plano e algoritmos

- O SQL diz o quê; o planejador escolhe o como pelas estatísticas, e o EXPLAIN mostra o plano.
- Nested loop com índice ganha quando um lado é pequeno; hash join junta muitas linhas por igualdade; merge join junta entradas ordenadas.
- Nem o PostgreSQL nem o Hibernate indexam a FK: toda FK consultada, ou com DELETE no pai, ganha índice numa migração.
- Seq Scan com Filter na FK: o banco leu a tabela inteira para achar poucas linhas.

## ideia.md

```md
# Como o banco executa
- O SQL é **declarativo**: diz o quê, não o como.
- O **planejador** escolhe o plano mais barato pelas **estatísticas** das tabelas.
- A ordem lógica do cap. 2 define o resultado, não o trabalho.
- Três algoritmos de join: **nested loop**, **hash join** e **merge join**.
- O **EXPLAIN** mostra o plano escolhido.
```

```notes
3 = "Estatística velha, plano ruim: o ANALYZE atualiza."
```

```panel
kind = "table"
title = "Os três algoritmos"
header = ["Algoritmo", "Ganha quando", "No EXPLAIN"]
rows = [
  ["Nested loop", "um lado pequeno, índice no outro", "`Nested Loop`"],
  ["Hash join", "muitas linhas por igualdade: hash com o menor, sonda com o maior", "`Hash Join`"],
  ["Merge join", "entradas já ordenadas pela chave", "`Merge Join`"],
]
```

## CustoDoJoin.java

```java
import java.util.*;

public class CustoDoJoin {
    public static void main(String[] args) {
        int nCli = 1_000, nPed = 20_000;
        int[] cliDoPedido = new int[nPed];
        for (int i = 0; i < nPed; i++)
            cliDoPedido[i] = 1 + (i % nCli);

        // nested loop sem índice: cada cliente
        // percorre todos os pedidos
        long comparacoes = 0, pares = 0;
        for (int c = 1; c <= nCli; c++)
            for (int i = 0; i < nPed; i++) {
                comparacoes++;
                if (cliDoPedido[i] == c) pares++;
            }

        // hash join: constrói com o menor,
        // sonda com o maior
        var hash = new HashSet<Integer>();
        long ops = 0, paresHash = 0;
        for (int c = 1; c <= nCli; c++) {
            hash.add(c);
            ops++;
        }
        for (int i = 0; i < nPed; i++) {
            ops++;
            if (hash.contains(cliDoPedido[i]))
                paresHash++;
        }

        var br = Locale.of("pt", "BR");
        System.out.printf(br, "Nested loop: %,d"
            + " comparações, %,d pares%n",
            comparacoes, pares);
        System.out.printf(br, "Hash join: %,d"
            + " operações, %,d pares%n",
            ops, paresHash);
    }
}
```

```output
Nested loop: 20.000.000 comparações, 20.000 pares
Hash join: 21.000 operações, 20.000 pares
```

```notes
10 = "Com índice no lado de dentro, o nested loop não varre: desce direto. Por isso ganha para 1 cliente."
```

```python name=custo_do_join.py
N_CLI, N_PED = 1_000, 20_000
cli_do_pedido = [1 + i % N_CLI for i in range(N_PED)]

# nested loop sem índice: cada cliente
# percorre todos os pedidos
comparacoes = pares = 0
for c in range(1, N_CLI + 1):
    for cli in cli_do_pedido:
        comparacoes += 1
        if cli == c:
            pares += 1

# hash join: monta com o menor,
# sonda com o maior
tabela, ops, pares_hash = set(), 0, 0
for c in range(1, N_CLI + 1):
    tabela.add(c)
    ops += 1
for cli in cli_do_pedido:
    ops += 1
    if cli in tabela:
        pares_hash += 1

print(f"Nested loop: {comparacoes:,} comparações,"
      f" {pares:,} pares")
print(f"Hash join: {ops:,} operações,"
      f" {pares_hash:,} pares")
```

```output
Nested loop: 20,000,000 comparações, 20,000 pares
Hash join: 21,000 operações, 20,000 pares
```

```notes
8 = "Com índice no lado de dentro, o nested loop não varre: desce direto. Por isso ele vence para 1 cliente."
```

```go name=custo_do_join.go
package main

import "fmt"

// milhares escreve n com um ponto a cada 3 dígitos.
func milhares(n int) string {
	s := fmt.Sprint(n)
	for i := len(s) - 3; i > 0; i -= 3 {
		s = s[:i] + "." + s[i:]
	}
	return s
}

func main() {
	nClientes, nPedidos := 1_000, 20_000
	clienteDoPedido := make([]int, nPedidos)
	for i := range clienteDoPedido {
		clienteDoPedido[i] = 1 + i%nClientes
	}

	// nested loop sem índice: cada cliente
	// percorre todos os pedidos
	comparacoes, pares := 0, 0
	for c := 1; c <= nClientes; c++ {
		for _, dono := range clienteDoPedido {
			comparacoes++
			if dono == c {
				pares++
			}
		}
	}

	// hash join: constrói com o menor,
	// sonda com o maior
	hash := map[int]bool{}
	ops, paresHash := 0, 0
	for c := 1; c <= nClientes; c++ {
		hash[c] = true
		ops++
	}
	for _, dono := range clienteDoPedido {
		ops++
		if hash[dono] {
			paresHash++
		}
	}

	fmt.Printf("Nested loop: %s comparações, %s pares\n",
		milhares(comparacoes), milhares(pares))
	fmt.Printf("Hash join: %s operações, %s pares\n",
		milhares(ops), milhares(paresHash))
}
```

```output
Nested loop: 20.000.000 comparações, 20.000 pares
Hash join: 21.000 operações, 20.000 pares
```

```notes
21 = "Com índice no lado de dentro, o nested loop não varre: desce direto. Por isso ganha para 1 cliente."
```

```typescript name=custo-do-join.ts
const nCli = 1_000;
const nPed = 20_000;
const cliDoPedido = Array.from(
  { length: nPed },
  (_, i) => 1 + (i % nCli),
);

// nested loop sem índice: cada cliente
// percorre todos os pedidos
let comparacoes = 0;
let pares = 0;
for (let c = 1; c <= nCli; c++)
  for (const dono of cliDoPedido) {
    comparacoes++;
    if (dono === c) pares++;
  }

// hash join: constrói com o menor,
// sonda com o maior
const hash = new Set<number>();
let ops = 0;
let paresHash = 0;
for (let c = 1; c <= nCli; c++) {
  hash.add(c);
  ops++;
}
for (const dono of cliDoPedido) {
  ops++;
  if (hash.has(dono)) paresHash++;
}

const n = (v: number) => v.toLocaleString("pt-BR");
console.log(`Nested loop: ${n(comparacoes)}`
  + ` comparações, ${n(pares)} pares`);
console.log(`Hash join: ${n(ops)}`
  + ` operações, ${n(paresHash)} pares`);
```

```output
Nested loop: 20.000.000 comparações, 20.000 pares
Hash join: 21.000 operações, 20.000 pares
```

```notes
12 = "Com índice no lado interno, o nested loop não varre: desce direto. Por isso ele ganha para 1 cliente."
```

```kotlin name=custo_do_join.kt
import java.util.Locale

fun main() {
    val clientes = 1_000
    val pedidos = 20_000
    val clienteDoPedido = IntArray(pedidos) { 1 + it % clientes }

    // nested loop sem índice: cada cliente
    // percorre todos os pedidos
    var comparacoes = 0L
    var pares = 0L
    for (c in 1..clientes) {
        for (dono in clienteDoPedido) {
            comparacoes++
            if (dono == c) pares++
        }
    }

    // hash join: constrói com o menor,
    // sonda com o maior
    val hash = HashSet<Int>()
    var ops = 0L
    var paresHash = 0L
    for (c in 1..clientes) {
        hash.add(c)
        ops++
    }
    for (dono in clienteDoPedido) {
        ops++
        if (dono in hash) paresHash++
    }

    val br = Locale.forLanguageTag("pt-BR")
    println("Nested loop: %,d comparações, %,d pares"
        .format(br, comparacoes, pares))
    println("Hash join: %,d operações, %,d pares"
        .format(br, ops, paresHash))
}
```

```output
Nested loop: 20.000.000 comparações, 20.000 pares
Hash join: 21.000 operações, 20.000 pares
```

```notes
14 = "Com índice no lado de dentro, o nested loop não varre: desce direto. Por isso ganha para 1 cliente."
```

```php name=custo_do_join.php
<?php

declare(strict_types=1);

$clientes = 1_000;
$pedidos = 20_000;
$clienteDoPedido = [];
for ($i = 0; $i < $pedidos; $i++) {
    $clienteDoPedido[] = 1 + $i % $clientes;
}

// nested loop sem índice: cada cliente
// percorre todos os pedidos
$comparacoes = 0;
$pares = 0;
for ($c = 1; $c <= $clientes; $c++) {
    foreach ($clienteDoPedido as $cliente) {
        $comparacoes++;
        if ($cliente === $c) {
            $pares++;
        }
    }
}

// hash join: constrói com o menor,
// sonda com o maior
$hash = [];
$operacoes = 0;
$paresHash = 0;
for ($c = 1; $c <= $clientes; $c++) {
    $hash[$c] = true;
    $operacoes++;
}
foreach ($clienteDoPedido as $cliente) {
    $operacoes++;
    if (isset($hash[$cliente])) {
        $paresHash++;
    }
}

echo "Nested loop: ", number_format($comparacoes, 0, ",", "."),
    " comparações, ", number_format($pares, 0, ",", "."), " pares\n";
echo "Hash join: ", number_format($operacoes, 0, ",", "."),
    " operações, ", number_format($paresHash, 0, ",", "."), " pares\n";
```

```output
Nested loop: 20.000.000 comparações, 20.000 pares
Hash join: 21.000 operações, 20.000 pares
```

```notes
36 = "`isset()` numa chave de array é uma busca em hash: uma operação, não importa quantos clientes existam."
```

## incidente-fk.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Função de janela calcula por grupo sem colapsar as linhas. Top-N por grupo: row_number() numa subconsulta, filtrado por fora, porque a janela roda no SELECT, depois do WHERE.
- Com 9000, 9000, 7000: row_number dá 1,2,3, rank 1,1,3 e dense_rank 1,1,2. "N primeiras linhas" é row_number com desempate; "N maiores valores" é dense_rank. offset 1 não dá o 2º maior valor.
- CTE recursiva é âncora + UNION ALL + parte recursiva. Contra ciclo: caminho num array ou CYCLE, mais limite de profundidade; UNION não para se o level cresce.
- Desde o PostgreSQL 12, CTE usada uma vez é embutida; MATERIALIZED força a barreira. NOT IN não vira anti-join: o padrão é NOT EXISTS. UNION deduplica e cobra; UNION ALL só concatena.

## TopN.java

```java
import java.util.*;

public class TopN {
    record Emp(int id, String nome, int sal) {}

    public static void main(String[] args) {
        // já em order by sal desc, id
        var dept = List.of(
            new Emp(1, "Ana", 9000),
            new Emp(2, "Bia", 9000),
            new Emp(3, "Caio", 7000));
        int rank = 0, dense = 0, anterior = -1;
        System.out.println("nome  sal  row rank dense");
        for (int i = 0; i < dept.size(); i++) {
            var e = dept.get(i);
            int row = i + 1;
            if (e.sal() != anterior) {
                rank = row; // pula os empatados
                dense++;    // não pula
                anterior = e.sal();
            }
            System.out.printf("%-4s %5d %3d %4d %5d%n",
                e.nome(), e.sal(), row, rank, dense);
        }
    }
}
```

```output
nome  sal  row rank dense
Ana   9000   1    1     1
Bia   9000   2    1     1
Caio  7000   3    3     2
```

```notes
7 = "Sem o id de desempate no ORDER BY, qual dos 9000 leva o 1 é arbitrário e pode mudar entre execuções."
```

```python name=top_n.py
from itertools import groupby
from operator import itemgetter

# já vem na ordem de sal desc, id
dep = [(1, "Ana", 9000), (2, "Bia", 9000),
       (3, "Caio", 7000)]

print("nome  sal  row rank dense")
row = 0
empates = groupby(dep, key=itemgetter(2))
for dense, (sal, grupo) in enumerate(empates, 1):
    rank = row + 1  # o mesmo no empate inteiro
    for _, nome, _ in grupo:
        row += 1
        print(f"{nome:<4} {sal:>5} {row:>3}"
              f" {rank:>4} {dense:>5}")
```

```output
nome  sal  row rank dense
Ana   9000   1    1     1
Bia   9000   2    1     1
Caio  7000   3    3     2
```

```notes
10 = "`groupby` só agrupa vizinhos: a lista já precisa chegar ordenada por salário."
5 = "O id é o desempate: sem ele no ORDER BY, qual dos 9000 leva o 1 pode mudar entre execuções."
```

```go name=top_n.go
package main

import "fmt"

type Emp struct {
	ID      int
	Nome    string
	Salario int
}

func main() {
	// já em order by salário desc, id
	depto := []Emp{
		{1, "Ana", 9000},
		{2, "Bia", 9000},
		{3, "Caio", 7000},
	}
	rank, dense, anterior := 0, 0, -1
	fmt.Println("nome  sal  row rank dense")
	for i, e := range depto {
		row := i + 1
		if e.Salario != anterior {
			rank = row // pula os empatados
			dense++    // não pula
			anterior = e.Salario
		}
		fmt.Printf("%-4s %5d %3d %4d %5d\n",
			e.Nome, e.Salario, row, rank, dense)
	}
}
```

```output
nome  sal  row rank dense
Ana   9000   1    1     1
Bia   9000   2    1     1
Caio  7000   3    3     2
```

```notes
12 = "Sem o id de desempate no ORDER BY, qual dos 9000 leva o 1 é arbitrário e pode mudar entre execuções."
```

```typescript name=top-n.ts
type Emp = { id: number; nome: string; sal: number };

// já em order by sal desc, id
const dept: Emp[] = [
  { id: 1, nome: "Ana", sal: 9000 },
  { id: 2, nome: "Bia", sal: 9000 },
  { id: 3, nome: "Caio", sal: 7000 },
];

let rank = 0;
let dense = 0;
let anterior = -1;
console.log("nome  sal  row rank dense");
dept.forEach((e, i) => {
  const row = i + 1;
  if (e.sal !== anterior) {
    rank = row; // pula os empatados
    dense++; // não pula
    anterior = e.sal;
  }
  const col = (v: number, largura: number) =>
    String(v).padStart(largura);
  console.log(`${e.nome.padEnd(4)} ${col(e.sal, 5)}`
    + ` ${col(row, 3)} ${col(rank, 4)} ${col(dense, 5)}`);
});
```

```output
nome  sal  row rank dense
Ana   9000   1    1     1
Bia   9000   2    1     1
Caio  7000   3    3     2
```

```notes
3 = "Sem o id de desempate no ORDER BY, qual dos 9000 ganha o 1 é arbitrário e pode mudar entre execuções."
```

```kotlin name=top_n.kt
data class Emp(val id: Int, val nome: String, val salario: Int)

fun main() {
    // já em order by salário desc, id
    val dept = listOf(
        Emp(1, "Ana", 9000),
        Emp(2, "Bia", 9000),
        Emp(3, "Caio", 7000))
    var row = 0
    println("nome  sal  row rank dense")
    val empates = dept.groupBy { it.salario }.values
    for ((indice, empatados) in empates.withIndex()) {
        val rank = row + 1 // o mesmo para o empate todo
        val dense = indice + 1
        for (e in empatados) {
            row++
            println("%-4s %5d %3d %4d %5d"
                .format(e.nome, e.salario, row, rank, dense))
        }
    }
}
```

```output
nome  sal  row rank dense
Ana   9000   1    1     1
Bia   9000   2    1     1
Caio  7000   3    3     2
```

```notes
11 = "O `groupBy` mantém a ordem em que cada salário aparece pela primeira vez: a lista já precisa estar ordenada."
```

```php name=top_n.php
<?php

declare(strict_types=1);

final readonly class Funcionario
{
    public function __construct(public int $id,
        public string $nome, public int $salario) {}
}

$equipe = [
    new Funcionario(3, "Caio", 7000),
    new Funcionario(2, "Bia", 9000),
    new Funcionario(1, "Ana", 9000),
];
// salário desc, depois id: o empate tem ordem fixa
usort($equipe, fn (Funcionario $a, Funcionario $b) =>
    [$b->salario, $a->id] <=> [$a->salario, $b->id]);

$rank = 0;
$dense = 0;
$anterior = null;
echo "nome  sal  row rank dense\n";
foreach ($equipe as $i => $f) {
    $row = $i + 1;
    if ($f->salario !== $anterior) {
        $rank = $row; // pula os empatados
        $dense++;    // não pula
        $anterior = $f->salario;
    }
    printf("%-4s %5d %3d %4d %5d\n",
        $f->nome, $f->salario, $row, $rank, $dense);
}
```

```output
nome  sal  row rank dense
Ana   9000   1    1     1
Bia   9000   2    1     1
Caio  7000   3    3     2
```

```notes
17 = "O id desempata. Sem ele, os dois 9000 sairiam na ordem em que entraram."
```

```panel
kind = "text"
title = "Top 2 por departamento, em SQL"
caption = "A janela não colapsa as linhas, como faria o GROUP BY. O filtro fica por fora, numa subconsulta ou CTE (Common Table Expression, Expressão de Tabela Comum)."
lines = [
  "`select * from (`",
  "`  select dept, name, salary,`",
  "`    row_number() over (partition by dept`",
  "`      order by salary desc, id) as rn`",
  "`  from emp) t`",
  "`where rn <= 2;`",
]
```

## armadilha.sql

{{quiz:c5-trap-1}}

## incidente-hierarquia.log

{{quiz:c5-incident-1}}
