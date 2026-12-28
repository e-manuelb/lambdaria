+++
title = "Árvores, índices e segredos"
npc = "Astrônomo Ramagem"
hello = [
  "Daqui já se vê boa parte da torre, aprendiz.",
  "Árvores, índices, senhas e segredos: cada porta leva a um assunto maior.",
]
after = "Senha com sal e lentidão, árvore sempre equilibrada. Agora você vê longe."

[techniques.balanced-bst]
name = "Árvore que se balanceia"
desc = "Chaves inseridas em ordem entortam a árvore simples em O(n); AVL ou rubro-negra gira nós e mantém a altura em O(log n)."

[techniques.inverted-index]
name = "Índice invertido"
desc = "Palavra para conjunto de páginas numa tabela hash; buscar várias palavras é a interseção."

[techniques.slow-password-hash]
name = "Hash lento com sal"
desc = "Senha se guarda com bcrypt ou Argon2, lentos de propósito e com sal; SHA-256 é para integridade."
+++

# A altura é o custo

- Numa BST, buscar e inserir custam a altura: O(log n) se está equilibrada, O(n) se as chaves chegam em ordem.
- TreeMap e TreeSet são rubro-negras: giram nós a cada inserção e garantem O(log n). Também dão o próximo, o anterior e intervalos, o que o HashMap não faz.
- Banco usa B-tree porque o custo é ler página: centenas de chaves por nó, 3 ou 4 níveis para bilhões de linhas, e os níveis de cima ficam no cache.

## ideia.md

```md
# A altura é o custo
- **BST** (Binary Search Tree, Árvore Binária de Busca): menores à esquerda, maiores à direita.
- Buscar e inserir descem um nível por pergunta: custam **O(altura)**.
- Equilibrada, a altura é ~log₂ n. Chaves em ordem vão sempre para o mesmo lado: a árvore vira lista, **O(n)**.
- **AVL** (de Adelson-Velsky e Landis, os autores) e **rubro-negra** giram nós a cada inserção e mantêm O(log n).
- `TreeMap` e `TreeSet` são rubro-negras prontas.
- **B-tree**: nó largo, do tamanho de uma página de disco, com centenas de chaves.
```

```notes
4 = "Quando a quantidade dobra, a árvore equilibrada ganha só 1 nível."
6 = "Use TreeMap quando precisar do próximo a partir de x ou de um intervalo. O resto fica no HashMap."
```

```panel
kind = "table"
title = "Altura com 1 bilhão de chaves"
caption = "No disco, cada nível pode custar uma leitura de página."
header = ["Árvore", "Níveis"]
rows = [
  ["BST torta (chaves em ordem)", "10⁹"],
  ["BST perfeita", "~30"],
  ["rubro-negra", "até ~60"],
  ["B-tree, 500 chaves por nó", "4"],
]
```

## Arvore.java

```java
import java.util.List;
import java.util.TreeSet;

public class Arvore {
    static class No {
        int chave;
        No esq, dir; // menores, maiores
        No(int c) { chave = c; }
    }

    // "maior ou menor?" até achar um galho vazio
    static No inserir(No no, int c) {
        if (no == null) return new No(c);
        if (c < no.chave) no.esq = inserir(no.esq, c);
        else if (c > no.chave)
            no.dir = inserir(no.dir, c);
        return no;
    }

    // altura = máximo de perguntas numa busca
    static int altura(No no) {
        if (no == null) return 0;
        return 1 + Math.max(altura(no.esq),
                            altura(no.dir));
    }

    public static void main(String[] args) {
        var ordens = List.of(
            List.of(1, 2, 3, 4, 5, 6, 7),
            List.of(4, 2, 6, 1, 3, 5, 7));
        for (List<Integer> ordem : ordens) {
            No raiz = null;
            for (int c : ordem)
                raiz = inserir(raiz, c);
            System.out.println(ordem + " -> altura "
                + altura(raiz));
        }
        // TreeSet: rubro-negra, se balanceia sozinha
        var set = new TreeSet<>(ordens.get(0));
        System.out.println("TreeSet, primeiro > 5: "
            + set.higher(5));
    }
}
```

```output
[1, 2, 3, 4, 5, 6, 7] -> altura 7
[4, 2, 6, 1, 3, 5, 7] -> altura 3
TreeSet, primeiro > 5: 6
```

```notes
30 = "Mesmos 7 números, só muda a ordem."
39 = "Rubro-negra: recebeu 1..7 em ordem e continua rasa."
```

```rust name=arvore.rs
use std::collections::BTreeSet;

struct No {
    chave: i32,
    esq: Option<Box<No>>,
    dir: Option<Box<No>>,
}

// "maior ou menor?" ate achar um galho vazio
fn inserir(no: Option<Box<No>>, c: i32) -> Option<Box<No>> {
    let Some(mut no) = no else {
        return Some(Box::new(No { chave: c, esq: None, dir: None }));
    };
    if c < no.chave {
        no.esq = inserir(no.esq.take(), c);
    } else if c > no.chave {
        no.dir = inserir(no.dir.take(), c);
    }
    Some(no)
}

// altura = maximo de perguntas numa busca
fn altura(no: &Option<Box<No>>) -> usize {
    match no {
        None => 0,
        Some(n) => 1 + altura(&n.esq).max(altura(&n.dir)),
    }
}

fn main() {
    let ordens = [[1, 2, 3, 4, 5, 6, 7], [4, 2, 6, 1, 3, 5, 7]];
    for ordem in ordens {
        let mut raiz = None;
        for c in ordem {
            raiz = inserir(raiz, c);
        }
        println!("{:?} -> altura {}", ordem, altura(&raiz));
    }
    // BTreeSet: B-tree, se balanceia sozinha
    let set: BTreeSet<i32> = ordens[0].into_iter().collect();
    println!("BTreeSet, primeiro > 5: {:?}", set.range(6..).next());
}
```

```output
[1, 2, 3, 4, 5, 6, 7] -> altura 7
[4, 2, 6, 1, 3, 5, 7] -> altura 3
BTreeSet, primeiro > 5: Some(6)
```

```notes
31 = "Mesmos 7 números, só muda a ordem."
40 = "B-tree do std: se balanceia sozinha, e range(6..) acha o próximo maior sem varrer."
```

```python name=arvore.py
from bisect import bisect_right
from dataclasses import dataclass


@dataclass
class No:
    chave: int
    esquerda: "No | None" = None  # menores
    direita: "No | None" = None  # maiores


# "maior ou menor?" até achar um galho vazio
def inserir(no, chave):
    if no is None:
        return No(chave)
    if chave < no.chave:
        no.esquerda = inserir(no.esquerda, chave)
    elif chave > no.chave:
        no.direita = inserir(no.direita, chave)
    return no


# altura = máximo de perguntas numa busca
def altura(no):
    if no is None:
        return 0
    return 1 + max(altura(no.esquerda), altura(no.direita))


ordens = [[1, 2, 3, 4, 5, 6, 7], [4, 2, 6, 1, 3, 5, 7]]
for ordem in ordens:
    raiz = None
    for chave in ordem:
        raiz = inserir(raiz, chave)
    print(f"{ordem} -> altura {altura(raiz)}")

# a stdlib não tem árvore balanceada: lista ordenada + bisect
chaves = sorted(ordens[0])
print("lista ordenada, primeiro > 5:", chaves[bisect_right(chaves, 5)])
```

```output
[1, 2, 3, 4, 5, 6, 7] -> altura 7
[4, 2, 6, 1, 3, 5, 7] -> altura 3
lista ordenada, primeiro > 5: 6
```

```notes
31 = "Os mesmos 7 números, só muda a ordem."
38 = "`bisect` busca rápido; inserir é O(n)."
```

```go name=arvore.go
package main

import (
	"fmt"
	"slices"
)

type no struct {
	chave    int
	esq, dir *no // menores, maiores
}

// "maior ou menor?" até achar um galho vazio
func inserir(n *no, k int) *no {
	if n == nil {
		return &no{chave: k}
	}
	if k < n.chave {
		n.esq = inserir(n.esq, k)
	} else if k > n.chave {
		n.dir = inserir(n.dir, k)
	}
	return n
}

// altura = máximo de perguntas numa busca
func altura(n *no) int {
	if n == nil {
		return 0
	}
	return 1 + max(altura(n.esq), altura(n.dir))
}

func main() {
	ordens := [][]int{
		{1, 2, 3, 4, 5, 6, 7},
		{4, 2, 6, 1, 3, 5, 7},
	}
	for _, ordem := range ordens {
		var raiz *no
		for _, k := range ordem {
			raiz = inserir(raiz, k)
		}
		fmt.Println(ordem, "-> altura", altura(raiz))
	}
	// a stdlib não tem árvore balanceada: slice ordenado + busca
	chaves := slices.Sorted(slices.Values(ordens[0]))
	i, _ := slices.BinarySearch(chaves, 6)
	fmt.Println("slice ordenado, primeiro > 5:", chaves[i])
}
```

```output
[1 2 3 4 5 6 7] -> altura 7
[4 2 6 1 3 5 7] -> altura 3
slice ordenado, primeiro > 5: 6
```

```notes
35 = "Os mesmos 7 números, outra ordem."
48 = "Busca rápida; inserir é O(n)."
```

```typescript name=arvore.ts
type Galho = { chave: number; esq?: Galho; dir?: Galho };

// "maior ou menor?" até achar um galho vazio
function inserir(no: Galho | undefined, chave: number): Galho {
  if (!no) return { chave }; // esq: menores, dir: maiores
  if (chave < no.chave) no.esq = inserir(no.esq, chave);
  else if (chave > no.chave) no.dir = inserir(no.dir, chave);
  return no;
}

// altura = máximo de perguntas numa busca
function altura(no?: Galho): number {
  if (!no) return 0;
  return 1 + Math.max(altura(no.esq), altura(no.dir));
}

const ordens = [
  [1, 2, 3, 4, 5, 6, 7],
  [4, 2, 6, 1, 3, 5, 7],
];
for (const ordem of ordens) {
  let raiz: Galho | undefined;
  for (const chave of ordem) raiz = inserir(raiz, chave);
  console.log(`${ordem.join(" ")} -> altura ${altura(raiz)}`);
}

// JS não traz árvore balanceada: array ordenado + metades
const chaves = ordens[1]!.toSorted((a, b) => a - b);
let ini = 0;
let fim = chaves.length;
while (ini < fim) {
  const meio = (ini + fim) >>> 1;
  if (chaves[meio]! <= 5) ini = meio + 1;
  else fim = meio;
}
console.log(`array ordenado, primeiro > 5: ${chaves[ini]}`);
```

```output
1 2 3 4 5 6 7 -> altura 7
4 2 6 1 3 5 7 -> altura 3
array ordenado, primeiro > 5: 6
```

```notes
21 = "Mesmos 7 números, só muda a ordem."
28 = "Array ordenado permite busca por metades, mas inserir no meio é O(n)."
```

```kotlin name=arvore.kt
import java.util.TreeSet

class No(val chave: Int) {
    var esq: No? = null // menores
    var dir: No? = null // maiores
}

// "maior ou menor?" até achar um galho vazio
fun inserir(no: No?, chave: Int): No {
    if (no == null) return No(chave)
    if (chave < no.chave) no.esq = inserir(no.esq, chave)
    else if (chave > no.chave) no.dir = inserir(no.dir, chave)
    return no
}

// altura = máximo de perguntas numa busca
fun altura(no: No?): Int =
    if (no == null) 0
    else 1 + maxOf(altura(no.esq), altura(no.dir))

fun main() {
    val ordens = listOf(
        listOf(1, 2, 3, 4, 5, 6, 7),
        listOf(4, 2, 6, 1, 3, 5, 7),
    )
    for (ordem in ordens) {
        val raiz = ordem.fold(null, ::inserir)
        println("$ordem -> altura ${altura(raiz)}")
    }
    // TreeSet: rubro-negra, se balanceia sozinha
    val set = TreeSet(ordens[0])
    println("TreeSet, primeiro > 5: ${set.higher(5)}")
}
```

```output
[1, 2, 3, 4, 5, 6, 7] -> altura 7
[4, 2, 6, 1, 3, 5, 7] -> altura 3
TreeSet, primeiro > 5: 6
```

```notes
24 = "Os mesmos 7 números, só muda a ordem."
31 = "sortedSetOf() e sortedMapOf() usam essas árvores."
```

```ruby name=arvore.rb
No = Struct.new(:chave, :menor, :maior)

def inserir(raiz, chave)
  return No.new(chave) if raiz.nil?

  if chave < raiz.chave
    raiz.menor = inserir(raiz.menor, chave)
  elsif chave > raiz.chave
    raiz.maior = inserir(raiz.maior, chave)
  end
  raiz # chave repetida: fica como está
end

def altura(galho)
  return 0 if galho.nil?

  1 + [altura(galho.menor), altura(galho.maior)].max
end

[[1, 2, 3, 4, 5, 6, 7], [4, 2, 6, 1, 3, 5, 7]].each do |ordem|
  raiz = ordem.reduce(nil) { |r, chave| inserir(r, chave) }
  puts "inseri #{ordem} -> altura #{altura(raiz)}"
end

# o Ruby não traz árvore balanceada: array ordenado e busca binária
ordenado = [4, 2, 6, 1, 3, 5, 7].sort
puts "primeiro maior que 5: #{ordenado.bsearch { it > 5 }}"
```

```output
inseri [1, 2, 3, 4, 5, 6, 7] -> altura 7
inseri [4, 2, 6, 1, 3, 5, 7] -> altura 3
primeiro maior que 5: 6
```

```notes
22 = "Os mesmos 7 números, só muda a ordem."
```

```cpp name=arvore.cpp
#include <algorithm>
#include <memory>
#include <print>
#include <set>
#include <vector>

struct No {
    int chave;
    std::unique_ptr<No> esq, dir; // menor, maior
};

// "maior ou menor?" até achar um galho vazio
void inserir(std::unique_ptr<No>& no, int c) {
    if (!no) {
        no = std::make_unique<No>(c);
    } else if (c < no->chave) {
        inserir(no->esq, c);
    } else if (c > no->chave) {
        inserir(no->dir, c);
    }
}

// altura = o máximo de perguntas numa busca
int altura(const No* no) {
    if (!no)
        return 0;
    return 1 + std::max(altura(no->esq.get()), altura(no->dir.get()));
}

int main() {
    const std::vector<std::vector<int>> ordens = {
        {1, 2, 3, 4, 5, 6, 7},
        {4, 2, 6, 1, 3, 5, 7},
    };
    for (const auto& ordem : ordens) {
        std::unique_ptr<No> raiz;
        for (int c : ordem)
            inserir(raiz, c);
        std::println("{} -> altura {}", ordem, altura(raiz.get()));
    }
    // std::set: árvore balanceada, pronta para usar
    const std::set<int> conjunto(ordens[0].begin(), ordens[0].end());
    std::println("std::set, primeiro > 5: {}", *conjunto.upper_bound(5));
}
```

```output
[1, 2, 3, 4, 5, 6, 7] -> altura 7
[4, 2, 6, 1, 3, 5, 7] -> altura 3
std::set, primeiro > 5: 6
```

```notes
33 = "Mesmos 7 números, só muda a ordem."
42 = "A libc++ faz o std::set com árvore rubro-negra: recebeu 1..7 em ordem e continua rasa."
```

## incidente-pilha.log

{{quiz:c1-incident-1}}

# Índice invertido: do LIKE ao buscador

- Índice invertido é palavra → documentos numa tabela hash. Busca E é a interseção dos conjuntos (retainAll); busca OU é a união.
- A B-tree só ajuda no começo do texto: LIKE '%x%' varre a tabela. Texto livre pede índice invertido: GIN no PostgreSQL, Lucene, Elasticsearch.
- MapReduce tem map, agrupar e reduce. O agrupamento usa o hash da chave, então a mesma palavra vai sempre ao mesmo redutor, como a partição do Kafka.

## ideia.md

```md
# Palavra → páginas
- A **B-tree** ordena o texto pelo começo, como um dicionário: desce até "fura…", mas não acha "…fura…" no meio.
- É o índice remissivo do livro. Em Java, um `Map<String, Set<String>>`.
- Montar custa O(total de palavras). Cada palavra custa uma consulta O(1).
- Busca **E**: interseção dos conjuntos. Busca **OU**: união.
- É o que existe por dentro do Lucene, do Elasticsearch e do GIN.
- Para montar com muitas máquinas: **MapReduce**, em três fases.
```

```notes
6 = "GIN (Generalized Inverted Index, Índice Invertido Generalizado) é o do PostgreSQL. Com a extensão pg_trgm, ele indexa pedaços de 3 letras e acelera LIKE com %."
```

```panel
kind = "table"
title = "O índice de três páginas"
caption = "A: \"oi, tudo bem por lá\". B: \"oi, aqui é o adit\". C: \"lá vamos nós\"."
header = ["Palavra", "Páginas"]
rows = [
  ["oi", "A, B"],
  ["lá", "A, C"],
  ["adit", "B"],
]
```

```panel
kind = "flow"
title = "MapReduce em 3 fases"
caption = "Mesma chave, mesmo destino: é como o Kafka escolhe a partição e garante a ordem por chave."
steps = [
  "Map",
  "Agrupar",
  "Reduce",
]
```

## incidente-like.log

{{quiz:c2-incident-1}}

## Indice.java

```java
import java.util.*;

public class Indice {
    // palavra → páginas onde ela aparece
    static Map<String, Set<String>> indice =
        new HashMap<>();

    static void indexar(String pag, String txt) {
        for (String p : txt.split(" "))
            indice.computeIfAbsent(p,
                k -> new TreeSet<>()).add(pag);
    }

    // busca E: só páginas com todas as palavras
    static Set<String> buscar(String consulta) {
        Set<String> res = null;
        for (String p : consulta.split(" ")) {
            var pags = indice.getOrDefault(
                p, Set.of());
            if (res == null) res = new TreeSet<>(pags);
            else res.retainAll(pags);
        }
        return res;
    }

    public static void main(String[] args) {
        indexar("A", "oi tudo bem por lá");
        indexar("B", "oi aqui é o adit");
        indexar("C", "lá vamos nós");
        var buscas = List.of("oi", "oi adit", "oi nós");
        for (String c : buscas) {
            var r = buscar(c);
            System.out.println(c + ": "
                + (r.isEmpty() ? "nenhuma" : r));
        }
    }
}
```

```output
oi: [A, B]
oi adit: [B]
oi nós: nenhuma
```

```notes
11 = "Só para a saída sair em ordem. O HashSet também serve."
21 = "Fica só com o que está nos dois conjuntos: é o E da busca."
```

```rust name=indice.rs
use std::collections::{BTreeSet, HashMap};

// palavra -> paginas onde ela aparece
type Indice = HashMap<String, BTreeSet<String>>;

fn indexar(indice: &mut Indice, pag: &str, txt: &str) {
    for p in txt.split(' ') {
        indice.entry(p.to_string()).or_default().insert(pag.to_string());
    }
}

// busca E: so paginas com todas as palavras
fn buscar(indice: &Indice, consulta: &str) -> BTreeSet<String> {
    let mut res: Option<BTreeSet<String>> = None;
    let vazio = BTreeSet::new();
    for p in consulta.split(' ') {
        let pags = indice.get(p).unwrap_or(&vazio);
        res = Some(match res {
            None => pags.clone(),
            Some(r) => r.intersection(pags).cloned().collect(),
        });
    }
    res.unwrap_or_default()
}

fn main() {
    let mut indice = Indice::new();
    indexar(&mut indice, "A", "oi tudo bem por la");
    indexar(&mut indice, "B", "oi aqui e o adit");
    indexar(&mut indice, "C", "la vamos nos");
    for c in ["oi", "oi adit", "oi nos"] {
        let r = buscar(&indice, c);
        if r.is_empty() {
            println!("{c}: nenhuma");
        } else {
            println!("{c}: {r:?}");
        }
    }
}
```

```output
oi: {"A", "B"}
oi adit: {"B"}
oi nos: nenhuma
```

```notes
4 = "Só para a saída sair em ordem. HashSet também serve."
20 = "Fica só com o que está nos dois conjuntos: é o E da busca."
```

```python name=indice.py
from collections import defaultdict

# palavra → páginas onde aparece
indice = defaultdict(set)


def adicionar(pagina, texto):
    for palavra in texto.split():
        indice[palavra].add(pagina)


# busca "E": só páginas com todas as palavras
def buscar(consulta):
    primeira, *resto = (indice.get(p, set()) for p in consulta.split())
    return primeira.intersection(*resto)


adicionar("A", "oi tudo bem por lá")
adicionar("B", "oi aqui é o adit")
adicionar("C", "lá vamos nós")
for consulta in ("oi", "oi adit", "oi nós"):
    paginas = buscar(consulta)
    # sorted só para a saída vir em ordem
    print(f"{consulta}: {sorted(paginas) if paginas else 'nenhuma'}")
```

```output
oi: ['A', 'B']
oi adit: ['B']
oi nós: nenhuma
```

```notes
15 = "Fica só o que está em todos os conjuntos: é o E da busca."
24 = "Conjunto não tem ordem: o `sorted` é só para a saída repetir."
```

```go name=indice.go
package main

import (
	"fmt"
	"maps"
	"slices"
	"strings"
)

// palavra -> conjunto de páginas onde ela aparece
var indice = map[string]map[string]bool{}

func indexar(pag, txt string) {
	for _, w := range strings.Fields(txt) {
		if indice[w] == nil {
			indice[w] = map[string]bool{}
		}
		indice[w][pag] = true
	}
}

// busca E: só páginas com todas as palavras
func buscar(consulta string) map[string]bool {
	palavras := strings.Fields(consulta)
	res := maps.Clone(indice[palavras[0]])
	for _, w := range palavras[1:] {
		maps.DeleteFunc(res, func(pag string, _ bool) bool {
			return !indice[w][pag]
		})
	}
	return res
}

func main() {
	indexar("A", "oi tudo bem por lá")
	indexar("B", "oi aqui é o adit")
	indexar("C", "lá vamos nós")
	for _, q := range []string{"oi", "oi adit", "oi nós"} {
		res := buscar(q)
		if len(res) == 0 {
			fmt.Println(q + ": nenhuma")
			continue
		}
		fmt.Println(q+":", slices.Sorted(maps.Keys(res)))
	}
}
```

```output
oi: [A B]
oi adit: [B]
oi nós: nenhuma
```

```notes
27 = "Fica só com o que está nos dois conjuntos: é o E da busca."
44 = "Ordenado só para a saída sair em ordem: percorrer um map tem ordem sorteada."
```

```typescript name=indice.ts
// palavra → páginas onde ela aparece
const indice = new Map<string, Set<string>>();

function indexar(pagina: string, texto: string): void {
  for (const palavra of texto.split(" ")) {
    const paginas = indice.get(palavra) ?? new Set<string>();
    indice.set(palavra, paginas.add(pagina));
  }
}

// busca E: só páginas com todas as palavras
function buscar(consulta: string): Set<string> {
  return consulta
    .split(" ")
    .map((palavra) => indice.get(palavra) ?? new Set<string>())
    .reduce((achadas, paginas) => achadas.intersection(paginas));
}

indexar("A", "oi tudo bem por lá");
indexar("B", "oi aqui é o adit");
indexar("C", "lá vamos nós");
for (const consulta of ["oi", "oi adit", "oi nós"]) {
  const paginas = buscar(consulta);
  const achadas = [...paginas].join(", ");
  console.log(`${consulta}: ${achadas || "nenhuma"}`);
}
```

```output
oi: A, B
oi adit: B
oi nós: nenhuma
```

```notes
7 = "O Set guarda a ordem de inserção: as páginas saem como foram indexadas."
16 = "Fica só com o que está nos dois conjuntos: é o E da busca."
```

```kotlin name=indice.kt
// palavra -> páginas onde ela aparece
val indice = mutableMapOf<String, MutableSet<String>>()

fun indexar(pagina: String, texto: String) {
    for (palavra in texto.split(" "))
        indice.getOrPut(palavra) { sortedSetOf() }.add(pagina)
}

// busca E: só páginas com todas as palavras
fun buscar(consulta: String): Set<String> {
    val conjuntos = consulta.split(" ").map { indice[it].orEmpty() }
    val resultado = conjuntos.first().toSortedSet()
    for (paginas in conjuntos.drop(1)) resultado.retainAll(paginas)
    return resultado
}

fun main() {
    indexar("A", "oi tudo bem por lá")
    indexar("B", "oi aqui é o adit")
    indexar("C", "lá vamos nós")
    for (consulta in listOf("oi", "oi adit", "oi nós")) {
        val achadas = buscar(consulta)
        println("$consulta: ${if (achadas.isEmpty()) "nenhuma" else achadas}")
    }
}
```

```output
oi: [A, B]
oi adit: [B]
oi nós: nenhuma
```

```notes
6 = "Cada palavra é achada pelo hashCode(). sortedSetOf() deixa a saída em ordem."
13 = "Fica só o que está nos dois conjuntos: é o E da busca."
```

```ruby name=indice.rb
# palavra -> conjunto de páginas onde ela aparece
def indexar(paginas)
  indice = Hash.new { |h, palavra| h[palavra] = Set.new }
  paginas.each do |pagina, texto|
    texto.split.each { |palavra| indice[palavra] << pagina }
  end
  indice
end

def buscar(indice, consulta)
  conjuntos = consulta.split.map { indice.fetch(it, Set.new) }
  conjuntos.reduce(:&).to_a
end

paginas = {
  "A" => "oi tudo bem por lá",
  "B" => "oi aqui é o adit",
  "C" => "lá vamos nós"
}
indice = indexar(paginas)
["oi", "oi adit", "oi lá vamos"].each do |consulta|
  achadas = buscar(indice, consulta)
  lista = achadas.empty? ? "nenhuma" : "[#{achadas.join(", ")}]"
  puts "#{consulta}: #{lista}"
end
```

```output
oi: [A, B]
oi adit: [B]
oi lá vamos: nenhuma
```

```notes
3 = "Cada palavra é achada por hash. O bloco cria um `Set` novo para cada palavra inédita."
12 = "Fica só o que está nos dois conjuntos: é o E da busca."
```

```cpp name=indice.cpp
#include <algorithm>
#include <iterator>
#include <print>
#include <ranges>
#include <set>
#include <string>
#include <unordered_map>
#include <vector>

using Paginas = std::set<std::string>;

// palavra -> páginas em que aparece
std::unordered_map<std::string, Paginas> indice;

auto palavras(const std::string& txt) {
    return txt | std::views::split(' ') | std::ranges::to<std::vector<std::string>>();
}

void indexar(const std::string& pag, const std::string& txt) {
    for (const std::string& w : palavras(txt))
        indice[w].insert(pag);
}

// busca AND: só páginas com todas as palavras
Paginas buscar(const std::string& consulta) {
    Paginas achadas;
    bool primeira = true;
    for (const std::string& w : palavras(consulta)) {
        const auto it = indice.find(w);
        const Paginas paginas = it == indice.end() ? Paginas{} : it->second;
        if (primeira) {
            achadas = paginas;
        } else {
            Paginas juntas;
            std::ranges::set_intersection(achadas, paginas, std::inserter(juntas, juntas.end()));
            achadas = juntas;
        }
        primeira = false;
    }
    return achadas;
}

int main() {
    indexar("A", "oi tudo bem por lá");
    indexar("B", "oi aqui é o adit");
    indexar("C", "lá vamos nós");
    for (const std::string q : {"oi", "oi adit", "oi nós"}) {
        const Paginas r = buscar(q);
        if (r.empty()) {
            std::println("{}: nenhuma", q);
        } else {
            std::println("{}: {::s}", q, r);
        }
    }
}
```

```output
oi: {A, B}
oi adit: {B}
oi nós: nenhuma
```

```notes
10 = "O std::set mantém as páginas ordenadas, o que o set_intersection exige."
35 = "Fica só com o que está nos dois conjuntos: é o E da busca."
```

# Certeza ou memória: filtro de Bloom

- O Bloom acende k bits com k funções hash. Um apagado: com certeza não. Todos acesos: provavelmente sim. Falso negativo nunca acontece.
- Uso para pular uma busca cara por item quase sempre ausente, como o Cassandra antes de abrir cada arquivo. O falso positivo custa só a busca que eu já faria.
- A memória é fixa, ~10 bits por item para 1% de erro. Remover não dá: zerar bits compartilhados cria falso negativo.
- Antes de uma estrutura aproximada, pergunto "precisa ser exato?". HyperLogLog serve para painel; para cobrança, conto os distintos de verdade.

## ideia.md

```md
# Já vi isto antes?
- Um painel de m lâmpadas apagadas: em Java, um `BitSet`.
- Guardar: k funções hash apontam k lâmpadas, e você as acende. O item em si não fica guardado.
- Perguntar: alguma das k apagada, **com certeza não**. Todas acesas, **provavelmente sim**.
- Uso: pular a busca cara por item quase sempre ausente. Cassandra e RocksDB consultam o filtro antes de abrir cada arquivo.
- Memória fixa: ~10 bits por item para 1% de erro, contra o item inteiro no `HashSet`.
- Primo dele, o **HyperLogLog** responde "quantos distintos?" com poucos KB e um erro pequeno.
```

```notes
4 = "O alarme que toca sem ladrão é o falso positivo. O ladrão que entra sem alarme nunca acontece."
```

```panel
kind = "bars"
title = "Guardar 1 bilhão de endereços"
caption = "Endereços de ~60 letras. O Bloom gasta 9,6 bits por endereço, tenha ele 10 ou 100 letras."
unit = "GB"
items = [
  { label = "HashSet", value = 92.0, color = "erro", text = "~92 GB" },
  { label = "Bloom a 1%", value = 1.2, color = "ok", text = "~1,2 GB" },
]
```

## Bloom.java

```java
import java.util.*;

public class Bloom {
    static final int M = 128; // lâmpadas (bits)
    static final int K = 3;   // funções hash
    static BitSet lampadas = new BitSet(M);

    static int hash(String s, int h) { // FNV-1a
        for (char c : s.toCharArray()) {
            h ^= c;
            h *= 0x01000193;
        }
        h ^= h >>> 16; h *= 0x85ebca6b; // mistura
        h ^= h >>> 13; h *= 0xc2b2ae35;
        return h ^ (h >>> 16);
    }

    static int[] posicoes(String s) {
        int h1 = hash(s, 0x811c9dc5);
        int h2 = hash(s, 0x9747b28c) | 1;
        int[] p = new int[K];
        for (int i = 0; i < K; i++)
            p[i] = Integer.remainderUnsigned(
                h1 + i * h2, M);
        return p;
    }

    static void guardar(String s) {
        for (int p : posicoes(s)) lampadas.set(p);
    }

    static boolean talvezContenha(String s) {
        for (int p : posicoes(s))
            if (!lampadas.get(p)) return false;
        return true; // provavelmente sim
    }

    public static void main(String[] a) {
        var w = "wikipedia.org";
        System.out.println("lâmpadas "
            + Arrays.toString(posicoes(w)));
        guardar(w);
        boolean n = talvezContenha("netflix.com");
        System.out.println("netflix.com: " + (n
            ? "provavelmente sim" : "com certeza não"));
        for (int i = 1; i <= 49; i++)
            guardar("site" + i + ".com.br");
        int falsos = 0;
        for (int i = 0; i < 1000; i++)
            if (talvezContenha("teste" + i + ".org"))
                falsos++;
        double conta = Math.pow(
            1 - Math.exp(-K * 50.0 / M), K);
        var br = Locale.of("pt", "BR");
        System.out.printf(br,
            "alarme falso medido: %.1f%%%n",
            falsos / 10.0);
        System.out.printf(br,
            "alarme falso pela conta: %.1f%%%n",
            conta * 100);
        System.out.println("memória: " + M / 8
            + " bytes, para 1 ou 1 milhão");
    }
}
```

```output
lâmpadas [78, 51, 24]
netflix.com: com certeza não
alarme falso medido: 31,1%
alarme falso pela conta: 32,9%
memória: 16 bytes, para 1 ou 1 milhão
```

```notes
24 = "Dois hashes geram os k: h1 + i·h2."
34 = "Basta uma apagada para ter certeza."
53 = "Com 50 itens, 86 das 128 lâmpadas estão acesas: as k de um item novo já foram acesas por outros. É o alarme falso."
```

```rust name=bloom.rs
const M: u32 = 128; // lampadas (bits)
const K: u32 = 3; // funcoes hash

fn hash(s: &str, mut h: u32) -> u32 {
    // FNV-1a
    for c in s.bytes() {
        h ^= c as u32;
        h = h.wrapping_mul(0x01000193);
    }
    h ^= h >> 16;
    h = h.wrapping_mul(0x85ebca6b); // mistura
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2ae35);
    h ^ (h >> 16)
}

fn posicoes(s: &str) -> [u32; K as usize] {
    let h1 = hash(s, 0x811c9dc5);
    let h2 = hash(s, 0x9747b28c) | 1;
    let mut p = [0; K as usize];
    for i in 0..K {
        p[i as usize] = h1.wrapping_add(i.wrapping_mul(h2)) % M;
    }
    p
}

fn guardar(lampadas: &mut u128, s: &str) {
    for p in posicoes(s) {
        *lampadas |= 1 << p;
    }
}

fn talvez_contenha(lampadas: u128, s: &str) -> bool {
    for p in posicoes(s) {
        if lampadas >> p & 1 == 0 {
            return false;
        }
    }
    true // provavelmente sim
}

fn main() {
    let mut lampadas: u128 = 0; // 128 bits, um por lampada
    let w = "wikipedia.org";
    println!("lampadas {:?}", posicoes(w));
    guardar(&mut lampadas, w);
    let n = talvez_contenha(lampadas, "netflix.com");
    println!(
        "netflix.com: {}",
        if n { "provavelmente sim" } else { "com certeza nao" }
    );
    for i in 1..=49 {
        guardar(&mut lampadas, &format!("site{i}.com.br"));
    }
    let mut falsos = 0;
    for i in 0..1000 {
        if talvez_contenha(lampadas, &format!("teste{i}.org")) {
            falsos += 1;
        }
    }
    let conta = (1.0 - (-(K as f64) * 50.0 / M as f64).exp()).powi(K as i32);
    println!("alarme falso medido: {:.1}%", falsos as f64 / 10.0);
    println!("alarme falso pela conta: {:.1}%", conta * 100.0);
    println!(
        "memoria: {} bytes, para 1 ou 1 milhao",
        std::mem::size_of::<u128>()
    );
}
```

```output
lampadas [78, 51, 24]
netflix.com: com certeza nao
alarme falso medido: 31.1%
alarme falso pela conta: 32.9%
memoria: 16 bytes, para 1 ou 1 milhao
```

```notes
22 = "Dois hashes geram os k: h1 + i·h2."
35 = "Basta uma apagada para ter certeza."
43 = "Um u128 faz o papel do BitSet: 128 bits, um por lâmpada."
58 = "Com 50 itens, 86 das 128 lâmpadas estão acesas: as k de um item novo já foram acesas por outros. É o alarme falso."
```

```python name=bloom.py
from hashlib import blake2b
from math import exp

M = 128  # lâmpadas (bits)
K = 3  # funções hash


def posicoes(texto):
    resumo = blake2b(texto.encode(), digest_size=16).digest()
    h1 = int.from_bytes(resumo[:8])
    h2 = int.from_bytes(resumo[8:]) | 1
    return [(h1 + i * h2) % M for i in range(K)]


def guardar(lampadas, texto):
    for p in posicoes(texto):
        lampadas |= 1 << p
    return lampadas


def talvez_contenha(lampadas, texto):
    # basta uma apagada; todas acesas: provavelmente sim
    return all(lampadas >> p & 1 for p in posicoes(texto))


palavra = "wikipedia.org"
print("lâmpadas", posicoes(palavra))
lampadas = guardar(0, palavra)  # um inteiro de 128 bits é o painel
achou = talvez_contenha(lampadas, "netflix.com")
print("netflix.com:", "provavelmente sim" if achou else "com certeza não")
for i in range(1, 50):
    lampadas = guardar(lampadas, f"site{i}.com.br")
falsos = sum(talvez_contenha(lampadas, f"teste{i}.org")
             for i in range(1000))
conta = (1 - exp(-K * 50 / M)) ** K
print(f"lâmpadas acesas: {lampadas.bit_count()} de {M}")
print(f"alarme falso medido: {falsos / 1000:.1%}".replace(".", ","))
print(f"alarme falso pela conta: {conta:.1%}".replace(".", ","))
print(f"memória: {M // 8} bytes, para 1 ou 1 milhão")
```

```output
lâmpadas [73, 12, 79]
netflix.com: com certeza não
lâmpadas acesas: 85 de 128
alarme falso medido: 27,3%
alarme falso pela conta: 32,9%
memória: 16 bytes, para 1 ou 1 milhão
```

```notes
12 = "Dois hashes geram os k: h1 + i·h2."
23 = "Basta uma apagada para ter certeza."
37 = "Com 50 itens, 85 das 128 lâmpadas estão acesas: as k de um item novo já foram acesas por outros. É o alarme falso."
```

```go name=bloom.go
package main

import (
	"fmt"
	"math"
)

const (
	m = 128 // lâmpadas (bits)
	k = 3   // funções hash
)

var lampadas [m / 64]uint64

func hash(s string, h uint32) uint32 { // FNV-1a
	for i := range len(s) {
		h ^= uint32(s[i])
		h *= 0x01000193
	}
	h ^= h >> 16
	h *= 0x85ebca6b // mistura
	h ^= h >> 13
	h *= 0xc2b2ae35
	return h ^ (h >> 16)
}

func posicoes(s string) [k]uint32 {
	h1 := hash(s, 0x811c9dc5)
	h2 := hash(s, 0x9747b28c) | 1
	var p [k]uint32
	for i := range p {
		p[i] = (h1 + uint32(i)*h2) % m
	}
	return p
}

func guardar(s string) {
	for _, p := range posicoes(s) {
		lampadas[p/64] |= 1 << (p % 64)
	}
}

func talvezContenha(s string) bool {
	for _, p := range posicoes(s) {
		if lampadas[p/64]&(1<<(p%64)) == 0 {
			return false
		}
	}
	return true // provavelmente sim
}

func main() {
	guardar("wikipedia.org")
	fmt.Println("lâmpadas", posicoes("wikipedia.org"))
	resposta := "com certeza não"
	if talvezContenha("netflix.com") {
		resposta = "provavelmente sim"
	}
	fmt.Println("netflix.com:", resposta)
	for i := range 49 {
		guardar(fmt.Sprintf("site%d.com.br", i+1))
	}
	falsos := 0
	for i := range 1000 {
		if talvezContenha(fmt.Sprintf("teste%d.org", i)) {
			falsos++
		}
	}
	conta := math.Pow(1-math.Exp(-k*50.0/m), k)
	t := int(math.Round(conta * 1000))
	fmt.Printf("alarme falso medido: %d,%d%%\n", falsos/10, falsos%10)
	fmt.Printf("alarme falso pela conta: %d,%d%%\n", t/10, t%10)
	fmt.Println("memória:", len(lampadas)*8, "bytes, para 1 ou 1 milhão")
}
```

```output
lâmpadas [78 51 24]
netflix.com: com certeza não
alarme falso medido: 31,1%
alarme falso pela conta: 32,9%
memória: 16 bytes, para 1 ou 1 milhão
```

```notes
13 = "Duas palavras uint64 fazem o papel do BitSet: 128 bits, um por lâmpada."
32 = "Dois hashes geram os k: h1 + i·h2."
46 = "Basta uma apagada para ter certeza."
61 = "Com 50 itens, 86 das 128 lâmpadas estão acesas: as k de um item novo já foram acesas por outros. É o alarme falso."
```

```typescript name=bloom.ts
const M = 128; // lâmpadas (bits)
const K = 3; // funções hash
const lampadas = new Uint32Array(M / 32); // 32 por posição

function hash(s: string, h: number): number { // FNV-1a
  for (let i = 0; i < s.length; i++)
    h = Math.imul(h ^ s.charCodeAt(i), 0x01000193);
  h = Math.imul(h ^ (h >>> 16), 0x85ebca6b); // mistura
  h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35);
  return (h ^ (h >>> 16)) >>> 0;
}

function posicoes(s: string): number[] {
  const h1 = hash(s, 0x811c9dc5);
  const h2 = (hash(s, 0x9747b28c) | 1) >>> 0;
  return Array.from(
    { length: K },
    (_, i) => ((h1 + Math.imul(i, h2)) >>> 0) % M,
  );
}

function guardar(s: string): void {
  for (const p of posicoes(s)) lampadas[p >>> 5]! |= 1 << (p & 31);
}

function talvezContenha(s: string): boolean {
  // uma apagada interrompe o every(): com certeza não
  return posicoes(s).every((p) => lampadas[p >>> 5]! & (1 << (p & 31)));
}

const palavra = "wikipedia.org";
console.log(`lâmpadas [${posicoes(palavra).join(", ")}]`);
guardar(palavra);
const achou = talvezContenha("netflix.com");
console.log(`netflix.com: ${achou ? "provavelmente sim" : "com certeza não"}`);
for (let i = 1; i <= 49; i++) guardar(`site${i}.com.br`);
let falsos = 0;
for (let i = 0; i < 1000; i++)
  if (talvezContenha(`teste${i}.org`)) falsos++;
const conta = (1 - Math.exp((-K * 50) / M)) ** K;
console.log(`alarme falso medido: ${(falsos / 10).toFixed(1).replace(".", ",")}%`);
console.log(`alarme falso pela conta: ${(conta * 100).toFixed(1).replace(".", ",")}%`);
console.log(`memória: ${lampadas.byteLength} bytes, para 1 ou 1 milhão`);
```

```output
lâmpadas [78, 51, 24]
netflix.com: com certeza não
alarme falso medido: 31,1%
alarme falso pela conta: 32,9%
memória: 16 bytes, para 1 ou 1 milhão
```

```notes
15 = "Dois hashes geram os k: h1 + i·h2."
28 = "Basta uma apagada para ter certeza."
40 = "Com 50 itens, 86 das 128 lâmpadas estão acesas: as k de um item novo já foram acesas por outros. É o alarme falso."
```

```kotlin name=bloom.kt
import java.util.BitSet
import java.util.Locale
import kotlin.math.exp
import kotlin.math.pow

const val M = 128 // lâmpadas (bits)
const val K = 3 // funções hash
val lampadas = BitSet(M)

fun hash(s: String, seed: Int): Int { // FNV-1a
    var h = seed
    for (c in s) {
        h = h xor c.code
        h *= 0x01000193
    }
    h = h xor (h ushr 16)
    h *= 0x85ebca6b.toInt() // mistura
    h = h xor (h ushr 13)
    h *= 0xc2b2ae35.toInt()
    return h xor (h ushr 16)
}

fun posicoes(s: String): List<Int> {
    val h1 = hash(s, 0x811c9dc5.toInt())
    val h2 = hash(s, 0x9747b28c.toInt()) or 1
    return List(K) { Integer.remainderUnsigned(h1 + it * h2, M) }
}

fun guardar(s: String) = posicoes(s).forEach { lampadas.set(it) }

// true = provavelmente sim
fun talvezContenha(s: String) = posicoes(s).all { lampadas[it] }

fun main() {
    val site = "wikipedia.org"
    println("lâmpadas ${posicoes(site)}")
    guardar(site)
    val visto = talvezContenha("netflix.com")
    println("netflix.com: ${if (visto) "provavelmente sim" else "com certeza não"}")
    for (i in 1..49) guardar("site$i.com.br")
    val falsos = (0..<1000).count { talvezContenha("teste$it.org") }
    val conta = (1 - exp(-K * 50.0 / M)).pow(K)
    println("alarme falso medido: %.1f%%".format(Locale.of("pt", "BR"), falsos / 10.0))
    println("alarme falso pela conta: %.1f%%".format(Locale.of("pt", "BR"), conta * 100))
    println("memória: ${M / 8} bytes, para 1 ou 1 milhão")
}
```

```output
lâmpadas [78, 51, 24]
netflix.com: com certeza não
alarme falso medido: 31,1%
alarme falso pela conta: 32,9%
memória: 16 bytes, para 1 ou 1 milhão
```

```notes
26 = "Dois hashes geram os k: h1 + i·h2."
32 = "Basta uma apagada para ter certeza."
41 = "Com 50 itens, 86 das 128 lâmpadas estão acesas: as k de um item novo já tinham sido acesas por outros. Esse é o alarme falso."
```

```ruby name=bloom.rb
require "openssl"

class Bloom
  def initialize(tamanho, funcoes)
    @m = tamanho
    @k = funcoes
    @bits = Array.new(tamanho, false)
  end

  # duas funções base a partir de um SHA-256; a i-ésima é a + i*b
  def posicoes(chave)
    a, b = OpenSSL::Digest::SHA256.digest(chave).unpack("L>L>")
    Array.new(@k) { (a + (it * b)) % @m }
  end

  def adicionar(chave) = posicoes(chave).each { @bits[it] = true }

  def talvez_contem?(chave) = posicoes(chave).all? { @bits[it] }

  def bytes = (@m + 7) / 8
end

filtro = Bloom.new(128, 3)
filtro.adicionar("phish.example")
puts "phish.example: #{filtro.talvez_contem?("phish.example")}"
puts "bank.example: #{filtro.talvez_contem?("bank.example")}"
(1..49).each { filtro.adicionar("site-#{it}.example") }
falsos = (1..1000).count { filtro.talvez_contem?("test-#{it}.test") }
formula = (1 - Math.exp(-3.0 * 50 / 128))**3
medido = format("%.1f", falsos / 10.0).tr(".", ",")
calculado = format("%.1f", formula * 100).tr(".", ",")
puts "falsos positivos: #{medido}%"
puts "fórmula (1-e^(-kn/m))^k: #{calculado}%"
puts "memória do filtro: #{filtro.bytes} bytes"
```

```output
phish.example: true
bank.example: false
falsos positivos: 37,0%
fórmula (1-e^(-kn/m))^k: 32,9%
memória do filtro: 16 bytes
```

```notes
12 = "Dois hashes geram os k: a + i·b."
18 = "Basta uma apagada para ter certeza."
28 = "Com 50 itens, boa parte das 128 lâmpadas já está acesa: as k de um item novo podem ter sido acesas por outros. É o alarme falso."
```

```cpp name=bloom.cpp
#include <array>
#include <bitset>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <format>
#include <print>
#include <string>
#include <string_view>

constexpr char marca = ',';      // marca decimal
constexpr std::uint32_t M = 128; // lâmpadas (bits)
constexpr std::uint32_t K = 3;   // funções hash
std::bitset<M> lampadas;

std::uint32_t hash(std::string_view s, std::uint32_t h) { // FNV-1a
    for (unsigned char c : s) {
        h ^= c;
        h *= 0x01000193u; // sem sinal: dá a volta
    }
    h ^= h >> 16;
    h *= 0x85ebca6bu; // mistura
    h ^= h >> 13;
    h *= 0xc2b2ae35u;
    return h ^ (h >> 16);
}

std::array<std::size_t, K> posicoes(std::string_view s) {
    const std::uint32_t h1 = hash(s, 0x811c9dc5u);
    const std::uint32_t h2 = hash(s, 0x9747b28cu) | 1u;
    std::array<std::size_t, K> p{};
    for (std::uint32_t i = 0; i < K; ++i)
        p[i] = (h1 + i * h2) % M;
    return p;
}

void guardar(std::string_view s) {
    for (std::size_t p : posicoes(s))
        lampadas.set(p);
}

bool talvez_contenha(std::string_view s) {
    for (std::size_t p : posicoes(s)) {
        if (!lampadas.test(p))
            return false;
    }
    return true; // provavelmente sim
}

std::string com_virgula(double x) {
    std::string s = std::format("{:.1f}", x);
    s[s.find('.')] = marca;
    return s;
}

int main() {
    const std::string w = "wikipedia.org";
    std::println("lâmpadas {}", posicoes(w));
    guardar(w);
    const bool n = talvez_contenha("netflix.com");
    std::println("netflix.com: {}", n ? "provavelmente sim" : "com certeza não");
    for (int i = 1; i <= 49; ++i)
        guardar("site" + std::to_string(i) + ".com.br");
    int falsos = 0;
    for (int i = 0; i < 1000; ++i) {
        if (talvez_contenha("teste" + std::to_string(i) + ".org"))
            ++falsos;
    }
    const double conta = std::pow(1 - std::exp(-static_cast<double>(K) * 50.0 / M), K);
    std::println("alarme falso medido: {}%", com_virgula(falsos / 10.0));
    std::println("alarme falso pela conta: {}%", com_virgula(conta * 100));
    std::println("memória: {} bytes, para 1 ou 1 milhão", M / 8);
}
```

```output
lâmpadas [78, 51, 24]
netflix.com: com certeza não
alarme falso medido: 31,1%
alarme falso pela conta: 32,9%
memória: 16 bytes, para 1 ou 1 milhão
```

```notes
33 = "Dois hashes geram os k: h1 + i·h2."
44 = "Basta uma apagada para ter certeza."
69 = "Com 50 itens, 86 das 128 lâmpadas estão acesas: as k de um item novo já foram acesas por outros. É o alarme falso."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Hash rápido, hash lento

- SHA-256 é uma impressão digital: mesmo texto, mesmo hash; uma letra muda tudo; não dá para voltar.
- Rápido é bom para integridade (checksum, ETag, deduplicar) e ruim para senha: uma GPU testa bilhões de palpites por segundo.
- Senha vai com bcrypt ou Argon2, lentos de propósito e com sal por usuário, então senhas iguais viram hashes diferentes. No Spring, é um PasswordEncoder como @Bean.

## ideia.md

```md
# Hash rápido, hash lento
- **SHA-256** (Secure Hash Algorithm, Algoritmo de Hash Seguro) é uma impressão digital de tamanho fixo.
- Mesmo texto, mesmo hash. Uma letra muda tudo. Não dá para fazer o caminho de volta.
- Por ser rápido, serve para **integridade**: checksum de arquivo, ETag, deduplicar.
- Para senha, rápido é o problema: com o banco vazado, uma **GPU** (Graphics Processing Unit, Unidade de Processamento Gráfico) testa bilhões de palpites por segundo.
- O **sal** é aleatório e diferente por usuário: senhas iguais viram hashes diferentes.
- O Diffie-Hellman combina a chave da conexão em público: é o que o TLS (Transport Layer Security, Segurança da Camada de Transporte) faz. Fundo na Cidadela.
```

```notes
6 = "O sal entra na senha antes do hash. Assim cada usuário vira um ataque à parte, e uma tabela pronta de hash → senha comum deixa de servir."
```

```panel
kind = "table"
title = "Qual hash para quê"
header = ["Para", "Use"]
rows = [
  ["checksum, ETag", "SHA-256"],
  ["HashMap, Bloom", "hash não criptográfico (`hashCode`, Murmur): espalha, não protege"],
  ["senha", "bcrypt ou Argon2, com sal"],
  ["comparar token", "`MessageDigest.isEqual`, sem atalho de tempo"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## Senhas.java

```java
import java.security.MessageDigest;
import java.util.HexFormat;
import org.springframework.security.crypto.bcrypt.*;

public class Senhas {
    static String sha256(String s) throws Exception {
        byte[] h = MessageDigest.getInstance("SHA-256")
            .digest(s.getBytes());
        return HexFormat.of().formatHex(h, 0, 8);
    }

    public static void main(String[] a)
            throws Exception {
        String senha = "laranja123"; // ana e bia
        System.out.println("SHA ana: " + sha256(senha));
        System.out.println("SHA bia: " + sha256(senha));

        // no Spring Boot: um @Bean PasswordEncoder
        var bcrypt = new BCryptPasswordEncoder(10);
        String ana = bcrypt.encode(senha);
        String bia = bcrypt.encode(senha);
        System.out.println("bcrypt: "
            + ana.substring(0, 7) + "...");
        System.out.println("ana igual a bia? "
            + ana.equals(bia));
        System.out.println("login da ana: "
            + bcrypt.matches(senha, ana));
    }
}
```

```output
SHA ana: 5391cf64932e26fe
SHA bia: 5391cf64932e26fe
bcrypt: $2a$10$...
ana igual a bia? false
login da ana: true
```

```notes
9 = "Só os 8 primeiros bytes, em hexadecimal, para caber na tela."
19 = "Custo 2^10 rodadas: subir 1 dobra o tempo de quem ataca, e o seu."
20 = "O sal sorteado vai dentro do próprio hash."
```

```rust name=senhas.rs
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

// SHA-256 feito a mao, so para a aula nao depender de crate
fn sha256(dados: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = dados.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend((dados.len() as u64 * 8).to_be_bytes());
    for bloco in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(bloco[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    let mut saida = [0u8; 32];
    for i in 0..8 {
        saida[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    saida
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// brinquedo: sal na frente e 2^custo rodadas. Em producao, a crate argon2 ou bcrypt
fn lento(senha: &str, sal: &str, custo: u32) -> String {
    let mut h = sha256(format!("{sal}{senha}").as_bytes());
    for _ in 0..1 << custo {
        h = sha256(&h);
    }
    format!("{sal}${}", hex(&h))
}

fn main() {
    let senha = "laranja123"; // ana e bia
    println!("SHA ana: {}", hex(&sha256(senha.as_bytes())[..8]));
    println!("SHA bia: {}", hex(&sha256(senha.as_bytes())[..8]));

    // sal diferente por usuario (aqui fixo, para a saida ser repetivel)
    let ana = lento(senha, "k3x9", 10);
    let bia = lento(senha, "q7m2", 10);
    println!("lento: {}...", &ana[..5]);
    println!("ana igual a bia? {}", ana == bia);
    println!("login da ana: {}", lento(senha, "k3x9", 10) == ana);
}
```

```output
SHA ana: 5391cf64932e26fe
SHA bia: 5391cf64932e26fe
lento: k3x9$...
ana igual a bia? false
login da ana: true
```

```notes
62 = "Custo 2^10 rodadas: subir 1 dobra o tempo de quem ataca, e o seu."
65 = "O sal vai dentro do resultado, antes do hash. Aqui é fixo para a saída repetir; num sistema real, sorteado."
70 = "Só os 8 primeiros bytes, em hexadecimal, para caber na tela."
```

```python name=senhas.py
import hashlib
import hmac
import secrets


def sha256(texto):
    return hashlib.sha256(texto.encode()).hexdigest()[:16]


# lento de propósito; o sal sorteado fica guardado junto do hash
def hash_lento(senha, sal=None):
    sal = sal or secrets.token_bytes(16)
    chave = hashlib.scrypt(senha.encode(), salt=sal, n=2**14, r=8, p=1)
    return f"scrypt$14${sal.hex()}${chave.hex()}"


def conferir(senha, guardado):
    sal = bytes.fromhex(guardado.split("$")[2])
    return hmac.compare_digest(hash_lento(senha, sal), guardado)


senha = "laranja123"  # ana e bia
print("SHA ana:", sha256(senha))
print("SHA bia:", sha256(senha))

ana, bia = hash_lento(senha), hash_lento(senha)
print(f"lento: {ana[:10]}...")
print("ana igual a bia?", ana == bia)
print("login da ana:", conferir(senha, ana))
```

```output
SHA ana: 5391cf64932e26fe
SHA bia: 5391cf64932e26fe
lento: scrypt$14$...
ana igual a bia? False
login da ana: True
```

```notes
7 = "Só os 16 primeiros caracteres em hexadecimal, para caber na tela."
12 = "O sal sorteado fica guardado junto do hash, para o `conferir` refazer a conta."
13 = "n=2^14 define o custo de CPU e memória: dobrar dobra o tempo de quem ataca, e o seu."
```

```go name=senhas.go
package main

import (
	"bytes"
	"crypto/pbkdf2"
	"crypto/rand"
	"crypto/sha256"
	"crypto/subtle"
	"fmt"
	"log"
)

// lento de propósito: 600.000 rodadas de HMAC-SHA-256
const rodadas = 600_000

type registro struct{ sal, chave []byte }

func impressao(s string) string {
	h := sha256.Sum256([]byte(s))
	return fmt.Sprintf("%x", h[:8])
}

func hashLento(senha string, sal []byte) []byte {
	chave, err := pbkdf2.Key(sha256.New, senha, sal, rodadas, 32)
	if err != nil {
		log.Fatal(err)
	}
	return chave
}

func cadastrar(senha string) registro {
	sal := make([]byte, 16)
	rand.Read(sal) // nunca devolve erro
	return registro{sal, hashLento(senha, sal)}
}

func conferir(senha string, r registro) bool {
	chave := hashLento(senha, r.sal)
	return subtle.ConstantTimeCompare(chave, r.chave) == 1
}

func main() {
	senha := "laranja123" // ana e bia
	fmt.Println("SHA ana:", impressao(senha))
	fmt.Println("SHA bia:", impressao(senha))

	ana, bia := cadastrar(senha), cadastrar(senha)
	fmt.Printf("lento: pbkdf2$%d$...\n", rodadas)
	fmt.Println("ana igual a bia?", bytes.Equal(ana.chave, bia.chave))
	fmt.Println("login da ana:", conferir(senha, ana))
}
```

```output
SHA ana: 5391cf64932e26fe
SHA bia: 5391cf64932e26fe
lento: pbkdf2$600000$...
ana igual a bia? false
login da ana: true
```

```notes
14 = "Cada palpite custa ao atacante as 600.000 rodadas também: dobrar esse número dobra o tempo dele, e o seu. bcrypt e Argon2 ficam fora da biblioteca padrão, em golang.org/x/crypto."
20 = "Só os 8 primeiros bytes, em hexadecimal, para caber na tela."
33 = "O sal sorteado fica guardado junto do hash, para conferir refazer a conta."
39 = "A comparação leva o mesmo tempo onde quer que esteja a primeira diferença."
```

```typescript name=senhas.ts
import {
  createHash,
  randomBytes,
  scryptSync,
  timingSafeEqual,
} from "node:crypto";

function sha256(texto: string): string {
  return createHash("sha256").update(texto).digest("hex").slice(0, 16);
}

// lento de propósito; o sal aleatório fica junto do hash
function cadastrar(senha: string) {
  const sal = randomBytes(16);
  return { sal, chave: scryptSync(senha, sal, 32, { N: 2 ** 14 }) };
}

type Conta = ReturnType<typeof cadastrar>;

function conferir(senha: string, { sal, chave }: Conta): boolean {
  const digitada = scryptSync(senha, sal, 32, { N: 2 ** 14 });
  return timingSafeEqual(digitada, chave);
}

const senha = "laranja123"; // ana e bia
console.log(`SHA ana: ${sha256(senha)}`);
console.log(`SHA bia: ${sha256(senha)}`);

const ana = cadastrar(senha);
const bia = cadastrar(senha);
console.log("lento: scrypt, N=2^14...");
console.log(`ana igual a bia? ${ana.chave.equals(bia.chave)}`);
console.log(`login da ana: ${conferir(senha, ana)}`);
```

```output
SHA ana: 5391cf64932e26fe
SHA bia: 5391cf64932e26fe
lento: scrypt, N=2^14...
ana igual a bia? false
login da ana: true
```

```notes
9 = "Só os 8 primeiros bytes, em hexadecimal, para caber na tela."
14 = "O sal sorteado é guardado junto da chave, para conferir refazer a conta."
15 = "N define o custo de CPU e memória: dobrar o N dobra o tempo de quem ataca, e o seu."
```

```kotlin name=senhas.kt
import java.security.MessageDigest
import java.security.SecureRandom
import javax.crypto.SecretKeyFactory
import javax.crypto.spec.PBEKeySpec

const val RODADAS = 600_000

fun sha256(s: String): String =
    MessageDigest.getInstance("SHA-256")
        .digest(s.toByteArray())
        .toHexString()
        .take(16)

class Guardada(val sal: ByteArray, val chave: ByteArray)

fun hashLento(senha: String, sal: ByteArray): ByteArray {
    val spec = PBEKeySpec(senha.toCharArray(), sal, RODADAS, 256)
    return SecretKeyFactory.getInstance("PBKDF2WithHmacSHA256")
        .generateSecret(spec)
        .encoded
}

fun proteger(senha: String): Guardada {
    val sal = ByteArray(16).also { SecureRandom().nextBytes(it) }
    return Guardada(sal, hashLento(senha, sal))
}

fun confere(senha: String, guardada: Guardada): Boolean =
    MessageDigest.isEqual(hashLento(senha, guardada.sal), guardada.chave)

fun main() {
    val senha = "laranja123" // ana e bia
    println("SHA ana: ${sha256(senha)}")
    println("SHA bia: ${sha256(senha)}")

    val ana = proteger(senha)
    val bia = proteger(senha)
    println("PBKDF2, $RODADAS rodadas")
    println("ana igual a bia? ${ana.chave.contentEquals(bia.chave)}")
    println("login da ana: ${confere(senha, ana)}")
}
```

```output
SHA ana: 5391cf64932e26fe
SHA bia: 5391cf64932e26fe
PBKDF2, 600000 rodadas
ana igual a bia? false
login da ana: true
```

```notes
12 = "Só os 8 primeiros bytes, em hexadecimal, para caber na tela."
17 = "O PBKDF2 vem no JDK: cada tentativa custa 600.000 rodadas, para o atacante e para você. bcrypt e Argon2 vêm de bibliotecas."
25 = "O sal aleatório é guardado junto da chave, para a conferência refazer a conta."
```

```ruby name=senhas.rb
require "openssl"
require "securerandom"

# resumo rápido, sem sal
def rapido(senha) = OpenSSL::Digest::SHA256.hexdigest(senha)

# scrypt: lento e com muita memória, com o sal de cada usuário
def lento(senha, sal)
  OpenSSL::KDF.scrypt(senha, salt: sal, N: 2**14, r: 8, p: 1, length: 32)
end

def confere?(tentativa, sal, guardado)
  OpenSSL.fixed_length_secure_compare(lento(tentativa, sal), guardado)
end

senha = "laranja123"
%w[ana bia].each do |usuario|
  puts "rápido #{usuario}: #{rapido(senha)[0, 16]}..."
end

sal_ana = SecureRandom.random_bytes(16)
sal_bia = SecureRandom.random_bytes(16)
hash_ana = lento(senha, sal_ana)
hash_bia = lento(senha, sal_bia)
puts "scrypt, ana igual a bia? #{hash_ana == hash_bia}"
puts "login de ana: #{confere?(senha, sal_ana, hash_ana)}"
```

```output
rápido ana: 5391cf64932e26fe...
rápido bia: 5391cf64932e26fe...
scrypt, ana igual a bia? false
login de ana: true
```

```notes
9 = "scrypt vem no `openssl`: cada tentativa gasta tempo e cerca de 16 MB, para o atacante e para você. bcrypt e Argon2 vêm de gems."
18 = "Só os 8 primeiros bytes, em hexadecimal, para caber na tela."
21 = "O sal aleatório é guardado junto do hash, para a conferência refazer a conta."
```

# Mais fundo: o que o entrevistador cava

- A rubro-negra garante que o caminho mais longo tenha no máximo o dobro do mais curto: altura até ~2 log n, ainda O(log n).
- Desde o Java 8, um balde do HashMap com 8 colisões, numa tabela de 64 ou mais posições, vira rubro-negra: a busca nele cai de O(n) para O(log n).
- Na B+tree os dados ficam só nas folhas, encadeadas: o range scan desce uma vez e segue de folha em folha.
- Bloom a 1% custa ~9,6 bits por item e 7 hashes; dividir o erro por 10 custa ~4,8 bits a mais. Se encheu, reconstrua maior a partir da fonte, ou use um scalable Bloom.

## arvores.md

```md
# Árvores por dentro
- A **rubro-negra** não é perfeita: o caminho mais longo tem no máximo o dobro do mais curto. Altura até ~2 log n.
- Desde o Java 8, um balde do `HashMap` com 8 colisões, numa tabela de 64 ou mais posições, vira rubro-negra: de O(n) para O(log n).
- **B-tree** com 500 chaves por nó: 500³ = 125 milhões de entradas em 3 níveis.
- **B+tree**: os dados ficam só nas folhas, e cada folha aponta para a próxima.
- `WHERE data BETWEEN ...` desce uma vez até a 1ª folha e segue de folha em folha.
```

```notes
3 = "TREEIFY_THRESHOLD = 8 e MIN_TREEIFY_CAPACITY = 64. Com 6 ou menos, o balde volta a ser lista."
4 = "Os níveis de cima são poucos e muito usados, então ficam no cache: na prática, uma ou duas leituras reais."
```

```panel
kind = "table"
title = "Rubro-negra × B+tree"
header = ["", "Rubro-negra", "B-tree / B+tree"]
rows = [
  ["Chaves por nó", "1", "centenas (cabe numa página)"],
  ["Altura com 1 bilhão", "~30 a 60", "3 ou 4"],
  ["Feita para", "memória", "disco (leituras de página)"],
]
```

## Dimensionar.java

```java
import java.util.Locale;

public class Dimensionar {
    static final Locale BR = Locale.of("pt", "BR");
    static final double LN2 = Math.log(2);
    static final String LINHA =
        "%4.1f%%: %4.1f bits/item, k=%2d, %3.0f MB%n";

    static double bits(double n, double erro) {
        return -n * Math.log(erro) / (LN2 * LN2);
    }

    public static void main(String[] a) {
        double n = 100_000_000; // itens esperados
        double[] erros = {0.1, 0.01, 0.001};
        for (double p : erros) {
            double m = bits(n, p);
            long k = Math.round(m / n * LN2);
            System.out.printf(BR, LINHA,
                p * 100, m / n, k, m / 8 / 1e6);
        }
        // planejado para 1%, mas chegou o triplo
        double m = bits(n, 0.01);
        int k = 7;
        double erro = Math.pow(
            1 - Math.exp(-k * 3 * n / m), k);
        System.out.printf(BR,
            "com o triplo de itens: %.0f%%%n",
            erro * 100);
    }
}
```

```output
10,0%:  4,8 bits/item, k= 3,  60 MB
 1,0%:  9,6 bits/item, k= 7, 120 MB
 0,1%: 14,4 bits/item, k=10, 180 MB
com o triplo de itens: 44%
```

```notes
10 = "Na prática, BloomFilter.create(funnel, esperados, 0.01) do Guava faz essa conta."
18 = "O k ideal é ~0,7 × bits por item."
26 = "A conta da página: (1 − e^(−k·n/m))^k, com o painel calculado para n, recebendo 3n."
```

```rust name=dimensionar.rs
const LN2: f64 = std::f64::consts::LN_2;

fn bits(n: f64, erro: f64) -> f64 {
    -n * erro.ln() / (LN2 * LN2)
}

fn main() {
    let n = 100_000_000.0; // itens esperados
    for p in [0.1, 0.01, 0.001] {
        let m = bits(n, p);
        let k = (m / n * LN2).round() as u32;
        println!(
            "{:4.1}%: {:4.1} bits/item, k={:2}, {:3.0} MB",
            p * 100.0,
            m / n,
            k,
            m / 8.0 / 1e6
        );
    }
    // planejado para 1%, mas chegou o triplo
    let m = bits(n, 0.01);
    let k = 7.0;
    let erro = (1.0 - (-k * 3.0 * n / m).exp()).powf(k);
    println!("com o triplo de itens: {:.0}%", erro * 100.0);
}
```

```output
10.0%:  4.8 bits/item, k= 3,  60 MB
 1.0%:  9.6 bits/item, k= 7, 120 MB
 0.1%: 14.4 bits/item, k=10, 180 MB
com o triplo de itens: 44%
```

```notes
3 = "Na prática, uma crate pronta de filtro de Bloom faz essa conta."
11 = "O k ideal é ~0,7 × bits por item."
23 = "A conta da página: (1 − e^(−k·n/m))^k, com o painel calculado para n, recebendo 3n."
```

```python name=dimensionar.py
from math import exp, log


def bits(itens, erro):
    return -itens * log(erro) / log(2) ** 2


itens = 100_000_000  # esperados
for erro in (0.1, 0.01, 0.001):
    m = bits(itens, erro)
    k = round(m / itens * log(2))
    print(f"{erro:5.1%}: {m / itens:4.1f} bits/item, k={k:2}, "
          f"{m / 8 / 1e6:3.0f} MB".replace(".", ","))

# planejado para 1%, mas chegou o triplo
m, k = bits(itens, 0.01), 7
erro = (1 - exp(-k * 3 * itens / m)) ** k
print(f"com o triplo de itens: {erro:.0%}")
```

```output
10,0%:  4,8 bits/item, k= 3,  60 MB
 1,0%:  9,6 bits/item, k= 7, 120 MB
 0,1%: 14,4 bits/item, k=10, 180 MB
com o triplo de itens: 44%
```

```notes
4 = "Na prática, uma biblioteca pronta de filtro de Bloom faz essa conta."
11 = "O k ideal é ~0,7 × bits por item."
17 = "A fórmula da página: (1 − e^(−k·n/m))^k, com o painel calculado para n, recebendo 3n."
```

```go name=dimensionar.go
package main

import (
	"fmt"
	"math"
)

func bits(n, p float64) float64 {
	return -n * math.Log(p) / (math.Ln2 * math.Ln2)
}

// uma casa decimal, com vírgula
func umaCasa(v float64) string {
	t := int(math.Round(v * 10))
	return fmt.Sprintf("%d,%d", t/10, t%10)
}

func main() {
	n := 100_000_000.0 // itens esperados
	for _, p := range []float64{0.1, 0.01, 0.001} {
		m := bits(n, p)
		k := math.Round(m / n * math.Ln2)
		fmt.Printf("%4s%%: %4s bits/item, k=%2.0f, %3.0f MB\n",
			umaCasa(p*100), umaCasa(m/n), k, m/8/1e6)
	}
	// planejado para 1%, mas chegou o triplo
	m, k := bits(n, 0.01), 7.0
	taxa := math.Pow(1-math.Exp(-k*3*n/m), k)
	fmt.Printf("com o triplo de itens: %.0f%%\n", taxa*100)
}
```

```output
10,0%:  4,8 bits/item, k= 3,  60 MB
 1,0%:  9,6 bits/item, k= 7, 120 MB
 0,1%: 14,4 bits/item, k=10, 180 MB
com o triplo de itens: 44%
```

```notes
9 = "Na prática, um módulo pronto de filtro de Bloom faz essa conta."
22 = "O k ideal é ~0,7 × bits por item."
28 = "A conta da página: (1 − e^(−k·n/m))^k, com o painel calculado para n, recebendo 3n."
```

```typescript name=dimensionar.ts
function bits(itens: number, erro: number): number {
  return (-itens * Math.log(erro)) / Math.LN2 ** 2;
}

// número alinhado à direita, com vírgula
function coluna(valor: number, largura: number, casas: number): string {
  return valor.toFixed(casas).replace(".", ",").padStart(largura);
}

const itens = 100_000_000; // esperados
for (const erro of [0.1, 0.01, 0.001]) {
  const m = bits(itens, erro);
  const k = Math.round((m / itens) * Math.LN2);
  console.log(
    `${coluna(erro * 100, 4, 1)}%: ${coluna(m / itens, 4, 1)} bits/item, ` +
      `k=${coluna(k, 2, 0)}, ${coluna(m / 8 / 1e6, 3, 0)} MB`,
  );
}

// planejado para 1%, mas chegou o triplo
const m = bits(itens, 0.01);
const k = 7;
const taxa = (1 - Math.exp((-k * 3 * itens) / m)) ** k;
console.log(`com o triplo de itens: ${(taxa * 100).toFixed(0)}%`);
```

```output
10,0%:  4,8 bits/item, k= 3,  60 MB
 1,0%:  9,6 bits/item, k= 7, 120 MB
 0,1%: 14,4 bits/item, k=10, 180 MB
com o triplo de itens: 44%
```

```notes
1 = "Na prática, um pacote pronto de filtro de Bloom faz essa conta."
13 = "O k ideal é ~0,7 × bits por item."
23 = "A conta da página: (1 − e^(−k·n/m))^k, com o painel calculado para n, recebendo 3n."
```

```kotlin name=dimensionar.kt
import java.util.Locale
import kotlin.math.exp
import kotlin.math.ln
import kotlin.math.pow
import kotlin.math.roundToInt

val LN2 = ln(2.0)

fun bits(n: Double, erro: Double) = -n * ln(erro) / (LN2 * LN2)

fun main() {
    val n = 100_000_000.0 // itens esperados
    for (p in listOf(0.1, 0.01, 0.001)) {
        val m = bits(n, p)
        val k = (m / n * LN2).roundToInt()
        println(
            "%4.1f%%: %4.1f bits/item, k=%2d, %3.0f MB"
                .format(Locale.of("pt", "BR"), p * 100, m / n, k, m / 8 / 1e6),
        )
    }
    // planejado para 1%, mas chegou o triplo
    val m = bits(n, 0.01)
    val k = 7
    val erro = (1 - exp(-k * 3 * n / m)).pow(k)
    println("com o triplo de itens: %.0f%%".format(Locale.of("pt", "BR"), erro * 100))
}
```

```output
10,0%:  4,8 bits/item, k= 3,  60 MB
 1,0%:  9,6 bits/item, k= 7, 120 MB
 0,1%: 14,4 bits/item, k=10, 180 MB
com o triplo de itens: 44%
```

```notes
13 = "Na prática, o BloomFilter.create(funnel, expected, 0.01) do Guava faz essa conta."
15 = "O k ideal é ~0,7 × bits por item."
24 = "A fórmula da página: (1 − e^(−k·n/m))^k, com o painel calculado para n, recebendo 3n."
```

```ruby name=dimensionar.rb
# bits por item e k ideais para a taxa de erro pedida
def dimensionar(erro)
  bits = -Math.log(erro) / (Math.log(2)**2)
  [bits, (bits * Math.log(2)).round]
end

itens = 100_000_000
[0.1, 0.01, 0.001].each do |erro|
  bits, k = dimensionar(erro)
  mb = (bits * itens / 8 / 1_000_000).round
  taxa = format("%4.1f", erro * 100).tr(".", ",")
  por_item = format("%4.1f", bits).tr(".", ",")
  funcoes = k.to_s.rjust(2)
  puts "#{taxa}%: #{por_item} bits/item, k=#{funcoes}, #{mb} MB"
end

# o mesmo filtro, com o triplo dos itens previstos
bits, k = dimensionar(0.01)
erro = (1 - Math.exp(-k * 3 / bits))**k
puts "com o triplo dos itens: #{(erro * 100).round}%"
```

```output
10,0%:  4,8 bits/item, k= 3, 60 MB
 1,0%:  9,6 bits/item, k= 7, 120 MB
 0,1%: 14,4 bits/item, k=10, 180 MB
com o triplo dos itens: 44%
```

```notes
3 = "Os bits por item dependem só da taxa de erro. O k ideal é ~0,7 × bits por item."
19 = "A fórmula da página: (1 − e^(−k·n/m))^k, com o filtro calculado para n, recebendo 3n."
```

```cpp name=dimensionar.cpp
#include <algorithm>
#include <cmath>
#include <format>
#include <numbers>
#include <print>
#include <string>

constexpr char marca = ','; // marca decimal
constexpr double LN2 = std::numbers::ln2;

double bits(double n, double erro) { return -n * std::log(erro) / (LN2 * LN2); }

void linha_da_tabela(double porcento, double por_item, long k, double mb) {
    std::string linha = std::format("{:4.1f}%: {:4.1f} bits/item, ", porcento, por_item);
    std::ranges::replace(linha, '.', marca);
    std::println("{}k={:2}, {:3.0f} MB", linha, k, mb);
}

int main() {
    const double n = 100'000'000; // itens esperados
    for (double p : {0.1, 0.01, 0.001}) {
        const double m = bits(n, p);
        const long k = std::lround(m / n * LN2);
        linha_da_tabela(p * 100, m / n, k, m / 8 / 1e6);
    }
    // planejado para 1%, mas chegou o triplo
    const double m = bits(n, 0.01);
    const int k = 7;
    const double erro = std::pow(1 - std::exp(-k * 3 * n / m), k);
    std::println("com o triplo de itens: {:.0f}%", erro * 100);
}
```

```output
10,0%:  4,8 bits/item, k= 3,  60 MB
 1,0%:  9,6 bits/item, k= 7, 120 MB
 0,1%: 14,4 bits/item, k=10, 180 MB
com o triplo de itens: 44%
```

```notes
11 = "Na prática, uma biblioteca pronta de Bloom filter faz essa conta."
23 = "O k ideal é ~0,7 × bits por item."
29 = "A conta da página: (1 − e^(−k·n/m))^k, com o painel calculado para n, recebendo 3n."
```

## incidente-bloom.log

{{quiz:c5-incident-1}}
