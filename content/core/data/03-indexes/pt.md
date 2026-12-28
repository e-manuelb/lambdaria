+++
title = "Índices"
npc = "Guardiã Clotilde das Lombadas"
hello = [
  "Sei de cor a ordem das lombadas: corredor, estante, prateleira. Em três passos chego a qualquer volume.",
  "Mas a minha ordem só serve se você pergunta pelo começo dela, nunca pelo meio.",
]
after = "Antes de criar um índice, traga a consulta. A ordem das colunas sai dela."

[techniques.leading-column]
name = "Coluna do filtro na frente"
desc = "No índice composto, a primeira coluna é a que a consulta filtra; sem ela, o banco varre o índice inteiro."

[techniques.expression-index]
name = "Índice na expressão"
desc = "WHERE lower(email) só usa um índice criado em lower(email); a outra saída é gravar o valor já normalizado."

[techniques.covering-index]
name = "INCLUDE para cobrir"
desc = "Ponha nas folhas (INCLUDE) as colunas que a consulta devolve, e o banco responde num Index Only Scan, sem ir à tabela."
+++

# Ler pouco: a B-tree e o preço dela

- Sem índice, achar uma linha é ler todas as páginas de 8 KB da tabela: Seq Scan.
- A B-tree tem centenas de chaves ordenadas por página: 1 milhão cabe em 3 níveis, e a busca lê 4 páginas em vez de 12.346.
- O preço é na escrita: todo INSERT grava em todas as árvores; o UPDATE também, salvo o HOT.

## ideia.md

```md
# O índice remissivo do banco
Para achar a moqueca no livro de receitas, você abre o índice do fim no M.
- No PostgreSQL, a tabela é um **heap**: páginas de 8 KB, sem ordem nenhuma.
- Sem índice, a consulta em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada) lê todas as páginas e descarta o resto: **Seq Scan**.
- A **B-tree** é uma árvore de páginas: raiz, nós internos e folhas.
- Cada folha guarda a **chave + o endereço da linha** na tabela.
- Cada nível multiplica o alcance por centenas: **1 milhão de chaves em 3 níveis**.
- O preço: cada **INSERT** grava em todos os índices, e eles ocupam disco.
```

```panel
kind = "bars"
title = "Páginas lidas para achar 1 pedido"
caption = "PostgreSQL 16, 1.000.000 de pedidos. `EXPLAIN` de `WHERE id = 500001`: `Buffers: shared hit=4`."
items = [
  { label = "Seq Scan", value = 12346.0, color = "erro", text = "12.346" },
  { label = "Index Scan", value = 4.0, color = "ok", text = "3 do índice + 1 da tabela" },
]
```

## BuscaComIndice.java

```java
import java.util.*;

public class BuscaComIndice {
    static final int LINHAS = 81;  // por página
    static final int CHAVES = 366; // por página

    record Pagina(long[] chaves, Pagina[] filhos) {
        boolean folha() { return filhos == null; }
    }

    // de baixo para cima: folhas, depois internos
    static Pagina construir(long[] ord) {
        var nivel = new ArrayList<Pagina>();
        for (int i = 0; i < ord.length; i += CHAVES)
            nivel.add(new Pagina(Arrays.copyOfRange(
                ord, i, Math.min(i + CHAVES,
                ord.length)), null));
        while (nivel.size() > 1) {
            var acima = new ArrayList<Pagina>();
            for (int i = 0; i < nivel.size();
                    i += CHAVES) {
                var g = nivel.subList(i, Math.min(
                    i + CHAVES, nivel.size()));
                long[] sep = g.stream()
                    .mapToLong(p -> p.chaves()[0])
                    .toArray();
                acima.add(new Pagina(sep,
                    g.toArray(Pagina[]::new)));
            }
            nivel = acima;
        }
        return nivel.get(0);
    }

    static int paginasParaAchar(Pagina p, long k) {
        int lidas = 0;
        while (true) {
            lidas++;
            int pos = Arrays.binarySearch(
                p.chaves(), k);
            if (p.folha()) return pos >= 0 ? lidas : -1;
            int f = pos >= 0 ? pos : -pos - 2;
            p = p.filhos()[Math.max(f, 0)];
        }
    }

    public static void main(String[] args) {
        Locale.setDefault(Locale.of("pt", "BR"));
        int n = 1_000_000;
        long[] ids = new long[n];
        for (int i = 0; i < n; i++) ids[i] = i + 1;
        int pags = (n + LINHAS - 1) / LINHAS;
        System.out.printf("Tabela: %,d linhas"
            + " em %,d páginas%n", n, pags);
        int h = paginasParaAchar(
            construir(ids), 500_000);
        System.out.printf("B-tree: %d níveis%n", h);
        System.out.printf("Index Scan: %d + 1"
            + " = %d páginas%n", h, h + 1);
    }
}
```

```output
Tabela: 1.000.000 linhas em 12.346 páginas
B-tree: 3 níveis
Index Scan: 3 + 1 = 4 páginas
```

```notes
5 = "Medido no `pedido_pkey`: 1 milhão de chaves em ~2.745 páginas."
39 = "Em cada página, a busca binária escolhe o filho certo: uma página lida por nível."
```

```python name=indice_busca.py
from bisect import bisect_left, bisect_right
from typing import NamedTuple

LINHAS = 81   # linhas por página
CHAVES = 366  # chaves por página

class Pagina(NamedTuple):
    chaves: list
    filhos: list | None = None  # None: folha

def montar(ids):
    # de baixo para cima: folhas, depois nós internos
    nivel = [Pagina(ids[i:i + CHAVES])
             for i in range(0, len(ids), CHAVES)]
    while len(nivel) > 1:
        grupos = [nivel[i:i + CHAVES]
                  for i in range(0, len(nivel), CHAVES)]
        nivel = [Pagina([p.chaves[0] for p in g], g)
                 for g in grupos]
    return nivel[0]

def paginas_ate(pagina, chave):
    lidas = 1
    while pagina.filhos is not None:
        filho = bisect_right(pagina.chaves, chave) - 1
        pagina = pagina.filhos[max(filho, 0)]
        lidas += 1
    pos = bisect_left(pagina.chaves, chave)
    achou = (pos < len(pagina.chaves)
             and pagina.chaves[pos] == chave)
    return lidas if achou else None

n = 1_000_000
ids = list(range(1, n + 1))
paginas = (n + LINHAS - 1) // LINHAS
print(f"Tabela: {n:,} linhas em {paginas:,} páginas")
h = paginas_ate(montar(ids), 500_000)
print(f"B-tree: {h} níveis")
print(f"Index Scan: {h} + 1 = {h + 1} páginas")
```

```output
Tabela: 1,000,000 linhas em 12,346 páginas
B-tree: 3 níveis
Index Scan: 3 + 1 = 4 páginas
```

```notes
5 = "Medido em `pedidos_pkey`: 1 milhão de chaves em ~2.745 páginas."
25 = "Em cada página, a busca binária (`bisect`) escolhe o filho certo: uma leitura de página por nível."
```

```go name=busca_com_indice.go
package main

import (
	"fmt"
	"slices"
)

const (
	linhasPorPagina = 81
	chavesPorPagina = 366
)

type Pagina struct {
	chaves []int
	filhos []*Pagina // nil numa folha
}

// de baixo para cima: folhas, depois internos
func construir(ordenados []int) *Pagina {
	var nivel []*Pagina
	for pedaco := range slices.Chunk(ordenados, chavesPorPagina) {
		nivel = append(nivel, &Pagina{chaves: pedaco})
	}
	for len(nivel) > 1 {
		var acima []*Pagina
		for grupo := range slices.Chunk(nivel, chavesPorPagina) {
			sep := make([]int, len(grupo))
			for i, p := range grupo {
				sep[i] = p.chaves[0]
			}
			acima = append(acima, &Pagina{sep, grupo})
		}
		nivel = acima
	}
	return nivel[0]
}

func paginasParaAchar(p *Pagina, k int) int {
	lidas := 0
	for {
		lidas++
		pos, achou := slices.BinarySearch(p.chaves, k)
		if p.filhos == nil {
			if achou {
				return lidas
			}
			return -1
		}
		if !achou {
			pos--
		}
		p = p.filhos[max(pos, 0)]
	}
}

// milhares escreve n com um ponto a cada 3 dígitos.
func milhares(n int) string {
	s := fmt.Sprint(n)
	for i := len(s) - 3; i > 0; i -= 3 {
		s = s[:i] + "." + s[i:]
	}
	return s
}

func main() {
	n := 1_000_000
	ids := make([]int, n)
	for i := range ids {
		ids[i] = i + 1
	}
	paginas := (n + linhasPorPagina - 1) / linhasPorPagina
	fmt.Printf("Tabela: %s linhas em %s páginas\n",
		milhares(n), milhares(paginas))
	h := paginasParaAchar(construir(ids), 500_000)
	fmt.Printf("B-tree: %d níveis\n", h)
	fmt.Printf("Index Scan: %d + 1 = %d páginas\n", h, h+1)
}
```

```output
Tabela: 1.000.000 linhas em 12.346 páginas
B-tree: 3 níveis
Index Scan: 3 + 1 = 4 páginas
```

```notes
10 = "Medido no `pedido_pkey`: 1 milhão de chaves em ~2.745 páginas."
42 = "Em cada página, a busca binária escolhe o filho certo: uma página lida por nível."
```

```typescript name=busca-com-indice.ts
const LINHAS = 81; // por página
const CHAVES = 366; // por página

type Pagina = { chaves: number[]; filhos: Pagina[] | null };

// de baixo para cima: folhas, depois internos
function construir(ord: number[]): Pagina {
  let nivel: Pagina[] = [];
  for (let i = 0; i < ord.length; i += CHAVES)
    nivel.push(
      { chaves: ord.slice(i, i + CHAVES), filhos: null });
  while (nivel.length > 1) {
    const acima: Pagina[] = [];
    for (let i = 0; i < nivel.length; i += CHAVES) {
      const g = nivel.slice(i, i + CHAVES);
      acima.push(
        { chaves: g.map((p) => p.chaves[0]), filhos: g });
    }
    nivel = acima;
  }
  return nivel[0];
}

// posição da maior chave <= k
function posicao(chaves: number[], k: number): number {
  let ini = 0;
  let fim = chaves.length;
  while (ini < fim) {
    const meio = (ini + fim) >> 1;
    if (chaves[meio] <= k) ini = meio + 1;
    else fim = meio;
  }
  return ini - 1;
}

function paginasParaAchar(p: Pagina, k: number): number {
  let lidas = 0;
  while (true) {
    lidas++;
    const pos = posicao(p.chaves, k);
    if (p.filhos === null)
      return p.chaves[pos] === k ? lidas : -1;
    p = p.filhos[Math.max(pos, 0)];
  }
}

const n = 1_000_000;
const ids = Array.from({ length: n }, (_, i) => i + 1);
const pags = Math.ceil(n / LINHAS);
const f = (v: number) => v.toLocaleString("pt-BR");
console.log(`Tabela: ${f(n)} linhas em ${f(pags)} páginas`);
const h = paginasParaAchar(construir(ids), 500_000);
console.log(`B-tree: ${h} níveis`);
console.log(`Index Scan: ${h} + 1 = ${h + 1} páginas`);
```

```output
Tabela: 1.000.000 linhas em 12.346 páginas
B-tree: 3 níveis
Index Scan: 3 + 1 = 4 páginas
```

```notes
2 = "Medido no `pedido_pkey`: 1 milhão de chaves em ~2.745 páginas."
40 = "Em cada página, a busca binária escolhe o filho certo: uma página lida por nível."
```

```kotlin name=busca_com_indice.kt
import java.util.Locale

const val LINHAS = 81 // por página
const val CHAVES = 366 // por página

class Pagina(val chaves: IntArray, val filhos: List<Pagina>?)

// de baixo para cima: folhas, depois internos
fun construir(ord: IntArray): Pagina {
    var nivel = ord.asList().chunked(CHAVES)
        .map { Pagina(it.toIntArray(), null) }
    while (nivel.size > 1) {
        nivel = nivel.chunked(CHAVES).map { grupo ->
            val primeiras =
                IntArray(grupo.size) { grupo[it].chaves[0] }
            Pagina(primeiras, grupo)
        }
    }
    return nivel.single()
}

fun paginasParaAchar(raiz: Pagina, k: Int): Int {
    var pagina = raiz
    var lidas = 0
    while (true) {
        lidas++
        // não achou: binarySearch devolve -(inserção) - 1
        val i = pagina.chaves.binarySearch(k)
        val filhos = pagina.filhos
            ?: return if (i >= 0) lidas else -1
        pagina = filhos[maxOf(if (i >= 0) i else -i - 2, 0)]
    }
}

fun f(v: Int) =
    "%,d".format(Locale.forLanguageTag("pt-BR"), v)

fun main() {
    val n = 1_000_000
    val ids = IntArray(n) { it + 1 }
    val pags = (n + LINHAS - 1) / LINHAS
    println("Tabela: ${f(n)} linhas em ${f(pags)} páginas")
    val h = paginasParaAchar(construir(ids), 500_000)
    println("B-tree: $h níveis")
    println("Index Scan: $h + 1 = ${h + 1} páginas")
}
```

```output
Tabela: 1.000.000 linhas em 12.346 páginas
B-tree: 3 níveis
Index Scan: 3 + 1 = 4 páginas
```

```notes
4 = "Medido no `pedido_pkey`: 1 milhão de chaves em ~2.745 páginas."
31 = "Em cada página, a busca binária escolhe o filho certo: uma página lida por nível."
```

```php name=busca_com_indice.php
<?php

declare(strict_types=1);

const LINHAS = 81;  // por página
const CHAVES = 366; // por página

final readonly class Pagina
{
    /**
     * @param list<int> $chaves
     * @param list<Pagina> $filhas
     */
    public function __construct(
        public array $chaves, public array $filhas = []) {}
}

// de baixo para cima: folhas, depois internos
/** @param list<int> $ordenadas */
function montar(array $ordenadas): Pagina
{
    $nivel = array_map(fn (array $chaves) => new Pagina($chaves),
        array_chunk($ordenadas, CHAVES));
    while (count($nivel) > 1) {
        $nivel = array_map(fn (array $grupo) => new Pagina(
            array_map(fn (Pagina $p) => $p->chaves[0], $grupo),
            $grupo), array_chunk($nivel, CHAVES));
    }
    return $nivel[0];
}

// posição da última chave <= $chave (ou -1)
/** @param list<int> $chaves */
function buscar(array $chaves, int $chave): int
{
    $inicio = 0;
    $fim = count($chaves) - 1;
    while ($inicio <= $fim) {
        $meio = intdiv($inicio + $fim, 2);
        if ($chaves[$meio] <= $chave) {
            $inicio = $meio + 1;
        } else {
            $fim = $meio - 1;
        }
    }
    return $fim;
}

function paginasParaAchar(Pagina $pagina, int $chave): int
{
    $lidas = 1;
    while ($pagina->filhas !== []) {
        $pagina = $pagina->filhas[max(buscar($pagina->chaves, $chave), 0)];
        $lidas++;
    }
    $posicao = buscar($pagina->chaves, $chave);
    return $posicao >= 0 && $pagina->chaves[$posicao] === $chave
        ? $lidas : -1;
}

$n = 1_000_000;
$paginas = intdiv($n + LINHAS - 1, LINHAS);
echo "Tabela: ", number_format($n, 0, ",", "."), " linhas em ",
    number_format($paginas, 0, ",", "."), " páginas\n";
$altura = paginasParaAchar(montar(range(1, $n)), 500_000);
echo "B-tree: ", $altura, " níveis\n";
echo "Index Scan: ", $altura, " + 1 = ",
    $altura + 1, " páginas\n";
```

```output
Tabela: 1.000.000 linhas em 12.346 páginas
B-tree: 3 níveis
Index Scan: 3 + 1 = 4 páginas
```

```notes
6 = "Medido no `pedidos_pkey`: 1 milhão de chaves em ~2.745 páginas."
53 = "Em cada página, a busca binária escolhe o filho certo: uma página lida por nível, como em `where email = 'ana@x.com'`."
```

```panel
kind = "table"
title = "A altura cresce em log de base ~366"
caption = "Páginas lidas. Multiplicar a tabela por 366 soma um nível."
header = ["Linhas", "Índice", "Seq Scan"]
rows = [
  ["1 mil", "3", "13"],
  ["1 milhão", "4", "12.346"],
  ["100 milhões", "5", "1,2 milhão"],
  ["10 bilhões", "5", "123 milhões"],
]
```

## incidente-carga.log

{{quiz:c1-incident-1}}

# A ordem das colunas manda

- Índice (a, b) é ordenado por a e, dentro de cada a, por b: só desce direto quando a consulta fixa a 1ª coluna.
- Colunas de igualdade primeiro, depois a de faixa ou ordenação: assim o índice entrega em ordem, sem Sort.
- "Index Scan" no plano não basta: olho os Buffers. Varrer o índice inteiro também aparece como Index Scan.
- No Spring, @Table(indexes) só vale quando o Hibernate gera o esquema; em produção o índice nasce numa migration.

## ideia.md

```md
# A lista telefônica
Achar "Silva, Ana" é fácil; achar "todas as Anas" é ler a lista inteira.
- Índice **composto** `(a, b)`: ordenado por `a` e, dentro de cada `a`, por `b`.
- Só desce direto quem fixa a **1ª coluna** (prefixo à esquerda).
- Regra: **igualdade primeiro, faixa ou ordenação depois**.
```

```notes
4 = "O PostgreSQL 18 tem skip scan quando a 1ª coluna tem poucos valores distintos. Não substitui a ordem certa."
```

```panel
kind = "table"
title = "O índice (cliente_id, criado_em) serve?"
header = ["Consulta", "Serve?"]
rows = [
  ["`cliente_id = ?`", "sim, desce"],
  ["`cliente_id = ? AND criado_em >= ?`", "sim, lê um trecho"],
  ["`cliente_id = ? ORDER BY criado_em DESC LIMIT 5`", "sim, sem Sort: 8 páginas, 0,010 ms"],
  ["só `criado_em` entre 10:00 e 10:05", "não: 3.840 páginas, 16,8 ms"],
]
```

## IndiceComposto.java

```java
import java.util.*;

public class IndiceComposto {
    static final long M = 1_000_000; // espaço p/ o id

    public static void main(String[] args) {
        int n = 100_000;
        var cliHora = new TreeSet<Long>(); // B-tree
        var horaCli = new TreeSet<Long>();
        for (long id = 0; id < n; id++) {
            long cli = id % 1000, hora = id % 24;
            cliHora.add((cli * 100 + hora) * M + id);
            horaCli.add((hora * 10_000 + cli) * M + id);
        }
        System.out.println("Seq Scan: " + (n + 80) / 81
            + " páginas, " + n + " linhas lidas");
        // (cliente_id, hora) WHERE cliente_id = 42
        var a = cliHora.subSet(4200 * M, 4300 * M);
        System.out.println("(cliente, hora) cliente=42: "
            + a.size() + " entradas lidas");
        // (cliente_id, hora) WHERE hora = 10:
        // as horas 10 estão espalhadas, lê tudo
        int lidas = 0, achou = 0;
        for (long k : cliHora) {
            lidas++;
            if (k / M % 100 == 10) achou++;
        }
        System.out.println("(cliente, hora) hora=10: "
            + lidas + " lidas, " + achou + " achadas");
        // (hora, cliente_id) WHERE hora = 10
        var c = horaCli.subSet(100_000 * M, 110_000 * M);
        System.out.println("(hora, cliente) hora=10: "
            + c.size() + " lidas");
    }
}
```

```output
Seq Scan: 1235 páginas, 100000 linhas lidas
(cliente, hora) cliente=42: 100 entradas lidas
(cliente, hora) hora=10: 100000 lidas, 4167 achadas
(hora, cliente) hora=10: 4167 lidas
```

```notes
18 = "Descer e ler um trecho contíguo: é o que um Index Scan faz."
24 = "Sem a 1ª coluna, não há trecho: lê tudo."
```

```python name=indice_composto.py
from bisect import bisect_left

n = 100_000
# uma lista ordenada de tuplas faz a B-tree
cli_hora = sorted((i % 1000, i % 24, i)
                  for i in range(n))
hora_cli = sorted((i % 24, i % 1000, i)
                  for i in range(n))

def trecho(indice, primeira):
    # as entradas que começam com `primeira`
    ini = bisect_left(indice, (primeira,))
    fim = bisect_left(indice, (primeira + 1,))
    return indice[ini:fim]

print(f"Seq Scan: {(n + 80) // 81} páginas, "
      f"{n} linhas lidas")
# (cliente_id, hora) WHERE cliente_id = 42
print("(cliente, hora) cliente=42: "
      f"{len(trecho(cli_hora, 42))} entradas lidas")
# (cliente_id, hora) WHERE hora = 10:
# as 10h estão espalhadas, lê tudo
achadas = sum(hora == 10 for _, hora, _ in cli_hora)
print(f"(cliente, hora) hora=10: "
      f"{len(cli_hora)} lidas, {achadas} achadas")
# (hora, cliente_id) WHERE hora = 10
print("(hora, cliente) hora=10: "
      f"{len(trecho(hora_cli, 10))} lidas")
```

```output
Seq Scan: 1235 páginas, 100000 linhas lidas
(cliente, hora) cliente=42: 100 entradas lidas
(cliente, hora) hora=10: 100000 lidas, 4167 achadas
(hora, cliente) hora=10: 4167 lidas
```

```notes
13 = "Tuplas comparam coluna a coluna: as entradas de um mesmo primeiro valor ficam juntas."
23 = "Sem a 1ª coluna, não há trecho: lê tudo."
```

```go name=indice_composto.go
package main

import (
	"fmt"
	"slices"
)

const m = 1_000_000 // espaço p/ o id

// trecho devolve as chaves em [de, ate) de um índice ordenado.
func trecho(indice []int, de, ate int) []int {
	ini, _ := slices.BinarySearch(indice, de)
	fim, _ := slices.BinarySearch(indice, ate)
	return indice[ini:fim]
}

func main() {
	n := 100_000
	var cliHora, horaCli []int // ordenados, como as folhas da B-tree
	for id := range n {
		cli, hora := id%1000, id%24
		cliHora = append(cliHora, (cli*100+hora)*m+id)
		horaCli = append(horaCli, (hora*10_000+cli)*m+id)
	}
	slices.Sort(cliHora)
	slices.Sort(horaCli)
	fmt.Println("Seq Scan:", (n+80)/81, "páginas,", n, "linhas lidas")
	// (cliente_id, hora) WHERE cliente_id = 42
	a := trecho(cliHora, 4200*m, 4300*m)
	fmt.Println("(cliente, hora) cliente=42:", len(a), "entradas lidas")
	// (cliente_id, hora) WHERE hora = 10:
	// as horas 10 estão espalhadas, lê tudo
	lidas, achou := 0, 0
	for _, k := range cliHora {
		lidas++
		if k/m%100 == 10 {
			achou++
		}
	}
	fmt.Println("(cliente, hora) hora=10:", lidas, "lidas,", achou, "achadas")
	// (hora, cliente_id) WHERE hora = 10
	c := trecho(horaCli, 100_000*m, 110_000*m)
	fmt.Println("(hora, cliente) hora=10:", len(c), "lidas")
}
```

```output
Seq Scan: 1235 páginas, 100000 linhas lidas
(cliente, hora) cliente=42: 100 entradas lidas
(cliente, hora) hora=10: 100000 lidas, 4167 achadas
(hora, cliente) hora=10: 4167 lidas
```

```notes
29 = "Descer e ler um trecho contíguo: é o que um Index Scan faz."
34 = "Sem a 1ª coluna, não há trecho: lê tudo."
```

```typescript name=indice-composto.ts
const M = 1_000_000; // espaço p/ o id
const n = 100_000;

const cliHora: number[] = []; // B-tree
const horaCli: number[] = [];
for (let id = 0; id < n; id++) {
  const cli = id % 1000;
  const hora = id % 24;
  cliHora.push((cli * 100 + hora) * M + id);
  horaCli.push((hora * 10_000 + cli) * M + id);
}
cliHora.sort((x, y) => x - y);
horaCli.sort((x, y) => x - y);

// primeira posição com chave >= k, sem varrer
function primeira(chaves: number[], k: number): number {
  let ini = 0;
  let fim = chaves.length;
  while (ini < fim) {
    const meio = (ini + fim) >> 1;
    if (chaves[meio] < k) ini = meio + 1;
    else fim = meio;
  }
  return ini;
}
const trecho = (chaves: number[], de: number, ate: number) =>
  chaves.slice(primeira(chaves, de), primeira(chaves, ate));

console.log(`Seq Scan: ${Math.ceil(n / 81)} páginas, `
  + `${n} linhas lidas`);
// (cliente_id, hora) WHERE cliente_id = 42
const a = trecho(cliHora, 4200 * M, 4300 * M);
console.log(`(cliente, hora) cliente=42: `
  + `${a.length} entradas lidas`);
// (cliente_id, hora) WHERE hora = 10:
// as horas 10 estão espalhadas, lê tudo
let lidas = 0;
let achou = 0;
for (const k of cliHora) {
  lidas++;
  if (Math.floor(k / M) % 100 === 10) achou++;
}
console.log(`(cliente, hora) hora=10: `
  + `${lidas} lidas, ${achou} achadas`);
// (hora, cliente_id) WHERE hora = 10
const c = trecho(horaCli, 100_000 * M, 110_000 * M);
console.log(`(hora, cliente) hora=10: ${c.length} lidas`);
```

```output
Seq Scan: 1235 páginas, 100000 linhas lidas
(cliente, hora) cliente=42: 100 entradas lidas
(cliente, hora) hora=10: 100000 lidas, 4167 achadas
(hora, cliente) hora=10: 4167 lidas
```

```notes
32 = "Descer e ler um trecho contíguo: é o que um Index Scan faz."
39 = "Sem a 1ª coluna, não há trecho: lê tudo."
```

```kotlin name=indice_composto.kt
const val M = 1_000_000L // espaço p/ o id

// primeira posição com chave >= k, sem varrer
// (chaves únicas: binarySearch é exato)
fun LongArray.primeira(k: Long): Int {
    val i = binarySearch(k)
    return if (i >= 0) i else -i - 1
}

fun LongArray.trecho(de: Long, ate: Long): LongArray =
    copyOfRange(primeira(de), primeira(ate))

fun main() {
    val n = 100_000
    // B-tree: as chaves mantidas em ordem
    val cliHora = LongArray(n) {
        ((it % 1000) * 100L + it % 24) * M + it
    }.apply { sort() }
    val horaCli = LongArray(n) {
        ((it % 24) * 10_000L + it % 1000) * M + it
    }.apply { sort() }

    println("Seq Scan: ${(n + 80) / 81} páginas, "
        + "$n linhas lidas")
    // (cliente_id, hora) WHERE cliente_id = 42
    val a = cliHora.trecho(4200 * M, 4300 * M)
    println("(cliente, hora) cliente=42: "
        + "${a.size} entradas lidas")
    // (cliente_id, hora) WHERE hora = 10:
    // as horas 10 estão espalhadas, lê tudo
    var lidas = 0
    val achou = cliHora.count {
        lidas++
        it / M % 100 == 10L
    }
    println("(cliente, hora) hora=10: "
        + "$lidas lidas, $achou achadas")
    // (hora, cliente_id) WHERE hora = 10
    val c = horaCli.trecho(100_000 * M, 110_000 * M)
    println("(hora, cliente) hora=10: ${c.size} lidas")
}
```

```output
Seq Scan: 1235 páginas, 100000 linhas lidas
(cliente, hora) cliente=42: 100 entradas lidas
(cliente, hora) hora=10: 100000 lidas, 4167 achadas
(hora, cliente) hora=10: 4167 lidas
```

```notes
26 = "Descer e ler um trecho contíguo: é o que um Index Scan faz."
32 = "Sem a 1ª coluna, não há trecho: lê tudo."
```

```php name=indice_composto.php
<?php

declare(strict_types=1);

const ESPACO_DO_ID = 1_000_000; // espaço para o id

// primeira posição com chave >= $chave
/** @param list<int> $indice */
function descer(array $indice, int $chave): int
{
    $inicio = 0;
    $fim = count($indice);
    while ($inicio < $fim) {
        $meio = intdiv($inicio + $fim, 2);
        if ($indice[$meio] < $chave) {
            $inicio = $meio + 1;
        } else {
            $fim = $meio;
        }
    }
    return $inicio;
}

$n = 100_000;
$clienteHora = [];
$horaCliente = [];
for ($id = 0; $id < $n; $id++) {
    $cliente = $id % 1000;
    $hora = $id % 24;
    $clienteHora[] = ($cliente * 100 + $hora) * ESPACO_DO_ID + $id;
    $horaCliente[] = ($hora * 10_000 + $cliente) * ESPACO_DO_ID + $id;
}
sort($clienteHora); // a ordem de um B-tree
sort($horaCliente);

echo "Seq Scan: ", intdiv($n + 80, 81), " páginas, ",
    $n, " linhas lidas\n";
// (cliente_id, hora) WHERE cliente_id = 42
$entradas = descer($clienteHora, 4300 * ESPACO_DO_ID)
    - descer($clienteHora, 4200 * ESPACO_DO_ID);
echo "(cliente, hora) cliente=42: ",
    $entradas, " entradas lidas\n";
// (cliente_id, hora) WHERE hora = 10:
// as horas 10 estão espalhadas, lê tudo
$lidas = 0;
$achadas = 0;
foreach ($clienteHora as $chave) {
    $lidas++;
    if (intdiv($chave, ESPACO_DO_ID) % 100 === 10) {
        $achadas++;
    }
}
echo "(cliente, hora) hora=10: ",
    $lidas, " lidas, ", $achadas, " achadas\n";
// (hora, cliente_id) WHERE hora = 10
$trecho = descer($horaCliente, 110_000 * ESPACO_DO_ID)
    - descer($horaCliente, 100_000 * ESPACO_DO_ID);
echo "(hora, cliente) hora=10: ", $trecho, " lidas\n";
```

```output
Seq Scan: 1235 páginas, 100000 linhas lidas
(cliente, hora) cliente=42: 100 entradas lidas
(cliente, hora) hora=10: 100000 lidas, 4167 achadas
(hora, cliente) hora=10: 4167 lidas
```

```notes
33 = "Uma lista ordenada tem a ordem de um B-tree: duas descidas delimitam um trecho contíguo."
47 = "Sem a 1ª coluna, não há trecho: lê tudo."
```

## incidente-relatorio.log

{{quiz:c2-incident-1}}

# O planner decide: seletividade e EXPLAIN

- O planner estima quantas linhas o filtro deixa passar e escolhe o plano mais barato.
- Pelo índice, cada linha é um salto aleatório (custo 4 contra 1): com muitas linhas, o Seq Scan ganha.
- No EXPLAIN (ANALYZE, BUFFERS) comparo estimado com real, Index Cond com Filter e os Buffers.
- Consulta lenta: acho pelo tempo total no pg_stat_statements, leio o plano, mudo uma coisa e confiro de novo.

## ideia.md

```md
# A avenida ou as ruas
O app de mapas pega ruas para a padaria e a avenida para cruzar a cidade.
- **Seletividade**: quantas linhas o filtro deixa passar, estimada pelas estatísticas (`ANALYZE`, autovacuum).
- Página em sequência custa **1**; aleatória custa **4** (`random_page_cost`).
- **Bitmap Scan**: o índice marca as páginas e a tabela é lida em ordem física, cada página uma vez.
```

```panel
kind = "table"
title = "Custo estimado por fração das linhas"
caption = "Menor custo vence. Com 1% das linhas, o Bitmap já tocou 6.938 das 12.346 páginas."
header = ["Linhas", "Bitmap", "Index", "Seq"]
rows = [
  ["0,09%", "**3.507**", "4.513", "24.846"],
  ["1%", "**13.048**", "31.893", "24.846"],
  ["35%", "24.848", "60.920", "**24.846**"],
]
```

## incidente-status.log

{{quiz:c3-incident-1}}

## plano-anotado.log

```log
# where cliente_id = 4242, índice em cliente_id
Bitmap Heap Scan on pedido
  (cost=4.51..47.66 rows=11) (actual rows=9)
  Heap Blocks: exact=9
  Buffers: shared hit=9 read=3
  ->  Bitmap Index Scan on idx_pedido_cliente
        (cost=0.00..4.51 rows=11)
        Index Cond: (cliente_id = 4242)
        Buffers: shared read=3
Execution Time: 0.056 ms
```

```notes
1 = "Saída de `EXPLAIN (ANALYZE, BUFFERS)`. Ache quem investigar no `pg_stat_statements`, por tempo total: 5 ms × 1 milhão de chamadas supera 2 s uma vez."
3 = "`cost` = início..total. `rows=11` estimado contra 9 reais: estimativa boa."
5 = "`hit` = cache do PostgreSQL; `read` = pedido ao sistema operacional."
6 = "O nó mais recuado roda primeiro."
8 = "Index Cond filtra dentro do índice; Filter, depois de ler a linha."
9 = "Raiz, interno, folha: a altura."
```

# Quando o índice não serve, e os que resolvem

- O índice guarda a coluna crua, em ordem: função na coluna, cast, LIKE começando por % ou pular a 1ª coluna escondem essa ordem.
- Saída: escrever a consulta como o índice está, ou criar o índice como a consulta pergunta, como lower(email).
- Índice parcial guarda só as linhas de um WHERE fixo; INCLUDE põe nas folhas o que a consulta devolve, num Index Only Scan.

## ideia.md

```md
# Escreva o índice como a consulta pergunta
- Escondem a ordem: **função** na coluna, **cast** de tipo, `LIKE` com **% no início**, **pular a 1ª coluna**.
- **Expressão**: `(lower(email))`. Serve a quem escreve `lower(email)`.
- **Parcial**: `(criado_em) WHERE status = 'PENDENTE'` guarda só 9% da tabela.
- **INCLUDE**: `(cliente_id, criado_em) INCLUDE (valor)` cobre a consulta (**covering index**): **Index Only Scan**.
- No PostgreSQL todo índice aponta para a linha no heap.
```

```notes
5 = "Heap Fetches alto no plano: visibility map desatualizado. O VACUUM mantém."
6 = "No InnoDB do MySQL a tabela mora na chave primária (clustered), e os secundários apontam para ela."
```

```panel
kind = "table"
title = "Medido na página"
header = ["Caso", "Antes", "Depois"]
rows = [
  ["`lower(email) = ?`", "Seq Scan, 182 ms", "índice em `lower(email)`: 0,02 ms"],
  ["`select criado_em, valor`", "Bitmap: 3 + 9 páginas", "Index Only Scan: 4 páginas, `Heap Fetches: 0`"],
]
```

## incidente-login.log

{{quiz:c4-incident-1}}

## armadilha.sql

{{quiz:c4-trap-1}}

# Mais fundo: paginação, contagem e o que o entrevistador cava

- OFFSET produz e joga fora as linhas puladas: a página 5000 é lenta mesmo com índice.
- Keyset: WHERE (criado_em, id) < (:c, :id) com índice (criado_em, id). O id desempata; perde o salto para a página N, ganha estabilidade.
- count(*) exato é varredura por causa do MVCC: mostre estimativa ou só "tem próxima".
- E-mail único só entre ativos é índice único parcial WHERE deleted_at IS NULL.

## incidente-paginacao.log

{{quiz:c5-incident-1}}

## keyset.md

```md
# Keyset: comece de onde parou
`SELECT * FROM pedido`
`WHERE (criado_em, id) < (:ultimoCriadoEm, :ultimoId)`
`ORDER BY criado_em DESC, id DESC LIMIT 50;`
No Spring Data 3: `Window<Pedido> findFirst50ByOrderByCriadoEmDescIdDesc(ScrollPosition pos)`, com `ScrollPosition.keyset()`.
```

```notes
3 = "Plano: `Index Scan Backward`, `Index Cond: (ROW(criado_em, id) < ROW(...))`. O id desempata: criado_em não é único, e sem ele linhas são puladas ou repetidas."
4 = "Com OFFSET, uma inserção durante a rolagem empurra tudo: duplicatas ou buracos. Com keyset, não."
```

```panel
kind = "list"
title = "O que mais cai"
items = [
  "**HOT**: `fillfactor = 90` deixa espaço na página, mas só vale para páginas novas. Compare `n_tup_hot_upd` com `n_tup_upd`.",
  "**Colunas correlacionadas** (cidade e país): `CREATE STATISTICS` e `ANALYZE`.",
  "**Índice único parcial**: a unicidade só vale entre as linhas que entram no índice. E em UNIQUE, NULL não é igual a outro NULL: (1, NULL) entra duas vezes.",
  "**Sair do B-tree**: GIN (Generalized Inverted Index, Índice Invertido Generalizado) para jsonb e arrays, BRIN (Block Range Index, Índice por Faixa de Blocos) para log por data, GiST (Generalized Search Tree, Árvore de Busca Generalizada) para faixas sem sobreposição.",
]
```
