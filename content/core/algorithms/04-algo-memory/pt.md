+++
title = "Arrays e listas encadeadas"
npc = "Mestre Gaveteiro"
hello = [
  "Cada gaveta deste andar tem um número. Eu sei onde está cada uma.",
  "Uns guardam tudo lado a lado. Outros espalham e deixam setas. Os dois têm preço.",
]
after = "Ler é com o array. Inserir sem empurrar ninguém é com as setas. Escolha bem."

[techniques.adjacent-slots]
name = "Gavetas vizinhas"
desc = "Array lê qualquer posição em O(1), mas inserir no começo empurra todos os itens: O(n)."

[techniques.follow-pointers]
name = "Percorrer pela seta"
desc = "Na lista encadeada, ir à posição i custa i saltos; percorra seguindo a seta, sem ler por índice."

[techniques.tortoise-and-hare]
name = "Tartaruga e lebre"
desc = "Um ponteiro anda 1 nó, o outro anda 2: acha o meio e detecta ciclo sem memória extra."
+++

# Lado a lado ou com setas

- No array, o item i fica em base + i × tamanho do item: uma conta só, por isso ler qualquer posição é O(1).
- Na lista encadeada cada nó só conhece o próximo: chegar à posição i custa i saltos, O(n).
- Pôr no começo: o array empurra todos, O(n); a lista muda uma seta, O(1). Mas só com o nó na mão.
- A pesquisa binária precisa pular direto para o meio, então só funciona bem em array.

## ideia.md

```md
# Lado a lado ou com setas
- **Array**: itens em gavetas vizinhas, todos do mesmo tamanho.
- O item i fica em `endereço = base + i × tamanho`: uma conta, **O(1)** para ler qualquer posição.
- **Lista encadeada**: cada **nó** guarda o item e uma seta, o endereço do próximo.
- Para chegar à posição i, sigo i setas: **O(n)**.
- Pôr no começo: o array empurra todos, O(n). A lista muda uma seta, O(1).
```

```notes
3 = "Todos os itens têm o mesmo tamanho; por isso o array tem um tipo só."
5 = "Em Java, a lista encadeada é a `LinkedList`: cada `get(i)` sai de uma ponta e segue as setas até i."
6 = "O(1) para inserir só vale com o nó na mão; achar o lugar ainda custa os saltos."
```

```panel
kind = "table"
title = "Quanto custa cada tarefa"
caption = "No meio, a lista também é O(n): paga para chegar."
header = ["Tarefa", "Array", "Lista"]
rows = [
  ["ler a posição i", "O(1)", "O(n)"],
  ["inserir no começo", "O(n)", "O(1)"],
  ["inserir no meio", "O(n)", "O(n)"],
  ["inserir no fim", "O(1) se há lugar", "O(1) com ponteiro de fim"],
  ["pesquisa binária", "O(log n)", "não serve"],
]
```

## Gavetas.java

```java
public class Gavetas {
    static class No {
        String item; No proximo;
        No(String item, No proximo) {
            this.item = item; this.proximo = proximo;
        }
    }

    public static void main(String[] args) {
        // array: inserir no início empurra todos
        String[] arr = {"café", "pão", "ovos", null};
        int empurroes = 0;
        for (int i = 2; i >= 0; i--) {
            arr[i + 1] = arr[i];
            empurroes++;
        }
        arr[0] = "leite";
        System.out.println("array: " + empurroes
            + " empurrões, arr[2] = " + arr[2]);

        // lista: inserir no início muda 1 seta
        No inicio = new No("café",
            new No("pão", new No("ovos", null)));
        inicio = new No("leite", inicio);

        // ler a posição 2: seguir as setas
        No atual = inicio;
        int saltos = 0;
        for (int i = 0; i < 2; i++) {
            atual = atual.proximo;
            saltos++;
        }
        System.out.println("lista: 1 seta, "
            + saltos + " saltos até " + atual.item);
    }
}
```

```output
array: 3 empurrões, arr[2] = pão
lista: 1 seta, 2 saltos até pão
```

```notes
13 = "De trás para frente, senão um item apaga o vizinho."
24 = "O novo aponta para o antigo primeiro: ninguém sai do lugar."
```

```rust name=gavetas.rs
struct No {
    item: &'static str,
    proximo: Option<Box<No>>,
}

fn no(item: &'static str, proximo: Option<Box<No>>) -> Option<Box<No>> {
    Some(Box::new(No { item, proximo }))
}

fn main() {
    // array: inserir no inicio empurra todos
    let mut arr = ["cafe", "pao", "ovos", ""];
    let mut empurroes = 0;
    for i in (0..3).rev() {
        arr[i + 1] = arr[i];
        empurroes += 1;
    }
    arr[0] = "leite";
    println!("array: {empurroes} empurroes, arr[2] = {}", arr[2]);

    // lista: inserir no inicio muda 1 seta
    let antigo = no("cafe", no("pao", no("ovos", None)));
    let inicio = no("leite", antigo);

    // ler a posicao 2: seguir as setas
    let mut atual = inicio.as_ref().unwrap();
    let mut saltos = 0;
    for _ in 0..2 {
        atual = atual.proximo.as_ref().unwrap();
        saltos += 1;
    }
    println!("lista: 1 seta, {saltos} saltos ate {}", atual.item);
}
```

```output
array: 3 empurroes, arr[2] = pao
lista: 1 seta, 2 saltos ate pao
```

```notes
14 = "De trás para frente, senão um item apaga o vizinho."
23 = "O novo aponta para o antigo primeiro: ninguém sai do lugar."
```

```python name=gavetas.py
from dataclasses import dataclass


@dataclass(slots=True)
class No:
    item: str
    proximo: "No | None" = None


# array: inserir no início empurra todos
arr = ["café", "pão", "ovos", None]
empurroes = 0
for i in (2, 1, 0):
    arr[i + 1] = arr[i]
    empurroes += 1
arr[0] = "leite"
print(f"array: {empurroes} empurrões, arr[2] = {arr[2]}")

# lista: inserir no início muda 1 seta
inicio = No("café", No("pão", No("ovos")))
inicio = No("leite", inicio)

# ler a posição 2: seguir as setas
atual = inicio
saltos = 0
for _ in range(2):
    atual = atual.proximo
    saltos += 1
print(f"lista: 1 seta, {saltos} saltos até {atual.item}")
```

```output
array: 3 empurrões, arr[2] = pão
lista: 1 seta, 2 saltos até pão
```

```notes
13 = "De trás para a frente, senão um item escreve por cima do vizinho."
21 = "O nó novo aponta para o antigo primeiro: ninguém se mexe."
```

```go name=gavetas.go
package main

import "fmt"

type no struct {
	item    string
	proximo *no
}

func main() {
	// array: inserir no início empurra todos
	arr := [4]string{"café", "pão", "ovos"}
	empurroes := 0
	for i := 2; i >= 0; i-- {
		arr[i+1] = arr[i]
		empurroes++
	}
	arr[0] = "leite"
	fmt.Printf("array: %d empurrões, arr[2] = %s\n", empurroes, arr[2])

	// lista: inserir no início muda 1 seta
	inicio := &no{"café", &no{"pão", &no{"ovos", nil}}}
	inicio = &no{"leite", inicio}

	// ler a posição 2: seguir as setas
	atual := inicio
	saltos := 0
	for range 2 {
		atual = atual.proximo
		saltos++
	}
	fmt.Printf("lista: 1 seta, %d saltos até %s\n", saltos, atual.item)
}
```

```output
array: 3 empurrões, arr[2] = pão
lista: 1 seta, 2 saltos até pão
```

```notes
15 = "Cada item anda uma posição para abrir espaço no início."
23 = "O nó novo aponta para o antigo primeiro: ninguém se move."
```

```typescript name=gavetas.ts
type No = { item: string; proximo: No | null };

// array: inserir no inicio empurra todos
const arr = ["cafe", "pao", "ovos", ""];
let empurroes = 0;
for (let i = 2; i >= 0; i--) {
  arr[i + 1] = arr[i]!;
  empurroes++;
}
arr[0] = "leite";
console.log(`array: ${empurroes} empurroes, arr[2] = ${arr[2]}`);

// lista: inserir no inicio muda 1 seta
let inicio: No = {
  item: "cafe",
  proximo: { item: "pao", proximo: { item: "ovos", proximo: null } },
};
inicio = { item: "leite", proximo: inicio };

// ler a posicao 2: seguir as setas
let atual = inicio;
let saltos = 0;
for (let i = 0; i < 2; i++) {
  atual = atual.proximo!;
  saltos++;
}
console.log(`lista: 1 seta, ${saltos} saltos ate ${atual.item}`);
```

```output
array: 3 empurroes, arr[2] = pao
lista: 1 seta, 2 saltos ate pao
```

```notes
7 = "De trás para frente, senão um item apaga o vizinho."
18 = "O nó novo aponta para o antigo primeiro: ninguém anda."
```

```kotlin name=gavetas.kt
class No(val item: String, var prox: No?)

fun main() {
    // array: inserir no início empurra todos
    val array = arrayOf<String?>("café", "pão", "ovos", null)
    var empurroes = 0
    for (i in 2 downTo 0) {
        array[i + 1] = array[i]
        empurroes++
    }
    array[0] = "leite"
    println("array: $empurroes empurrões, " +
        "array[2] = ${array[2]}")

    // lista: inserir no início muda 1 seta
    var cabeca = No("café",
        No("pão", No("ovos", null)))
    cabeca = No("leite", cabeca)

    // ler a posição 2: seguir as setas
    var atual = cabeca
    var saltos = 0
    repeat(2) {
        atual = atual.prox!!
        saltos++
    }
    println("lista: 1 seta, $saltos saltos até ${atual.item}")
}
```

```output
array: 3 empurrões, array[2] = pão
lista: 1 seta, 2 saltos até pão
```

```notes
7 = "De trás para frente, senão um item apaga o vizinho."
18 = "O novo aponta para o antigo primeiro: ninguém sai do lugar."
```

```cpp name=gavetas.cpp
#include <array>
#include <print>
#include <string>

struct Node {
    std::string item;
    Node* next;
};

int main() {
    // array: inserir no inicio empurra todos
    std::array<std::string, 4> arr{"cafe", "pao", "ovos", ""};
    int empurroes = 0;
    for (int i = 2; i >= 0; --i) {
        arr[i + 1] = arr[i];
        ++empurroes;
    }
    arr[0] = "leite";
    std::println("array: {} empurroes, arr[2] = {}", empurroes, arr[2]);

    // lista: inserir no inicio muda 1 seta
    Node n_ovos{"ovos", nullptr};
    Node n_pao{"pao", &n_ovos};
    Node n_cafe{"cafe", &n_pao};
    Node cabeca{"leite", &n_cafe};

    // ler a posicao 2: seguir as setas
    const Node* atual = &cabeca;
    int saltos = 0;
    for (int i = 0; i < 2; ++i) {
        atual = atual->next;
        ++saltos;
    }
    std::println("lista: 1 seta, {} saltos ate {}", saltos, atual->item);
}
```

```output
array: 3 empurroes, arr[2] = pao
lista: 1 seta, 2 saltos ate pao
```

```notes
14 = "De trás para frente, ou um item apaga o vizinho."
25 = "O nó novo aponta para o antigo primeiro: ninguém se move."
```

```php name=gavetas.php
<?php
declare(strict_types=1);

class No
{
    public function __construct(
        public string $item,
        public ?No $proximo = null,
    ) {}
}

// array: inserir no início empurra todos
$arr = ['café', 'pão', 'ovos', null];
$empurroes = 0;
for ($i = 2; $i >= 0; $i--) {
    $arr[$i + 1] = $arr[$i];
    $empurroes++;
}
$arr[0] = 'leite';
echo "array: $empurroes empurrões, arr[2] = $arr[2]\n";

// lista: inserir no início muda 1 seta
$inicio = new No('café',
    new No('pão', new No('ovos')));
$inicio = new No('leite', $inicio);

// ler a posição 2: seguir as setas
$atual = $inicio;
$saltos = 0;
for ($i = 0; $i < 2; $i++) {
    $atual = $atual?->proximo;
    $saltos++;
}
echo "lista: 1 seta, $saltos saltos até {$atual?->item}\n";
```

```output
array: 3 empurrões, arr[2] = pão
lista: 1 seta, 2 saltos até pão
```

```notes
15 = "De trás para frente, senão um item apaga o vizinho. `array_unshift` também precisa mover todos: O(n)."
25 = "O nó novo aponta para o antigo primeiro: ninguém se move. O PHP traz uma lista ligada pronta, a `SplDoublyLinkedList`."
```

## armadilha.java

{{quiz:c1-trap-1}}

# O ArrayList por dentro

- ArrayList cheio cresce ~1,5 vez e copia tudo; por ser geométrico, o add no fim é O(1) amortizado.
- Crescer de 10 em 10 daria O(n) por add; sabendo o tamanho, new ArrayList<>(n) evita as cópias.
- remove(0) num ArrayList empurra todos: fila nele vira O(n²). Fila e pilha em Java é ArrayDeque, O(1) nas duas pontas.
- No dia a dia, ArrayList ou ArrayDeque: com Big O empatado, o array ganha no cache.

## ideia.md

```md
# O ArrayList por dentro
- Um **array** e dois números: tamanho (itens) e capacidade (gavetas).
- Cheio? Array **~1,5×** maior e cópia de tudo: O(n), cada vez mais raro.
- Diluído entre os adds: **O(1) amortizado**.
- Sabe quantos itens vêm? `new ArrayList<>(n)` e nenhuma cópia.
- `add(0, x)` e `remove(0)` empurram todos: fila em ArrayList vira O(n²).
- **ArrayDeque**: mesa redonda. Cabeça e cauda andam, ninguém levanta. O(1) nas duas pontas.
```

```notes
7 = "A CPU (Central Processing Unit, Unidade Central de Processamento) traz 64 bytes de cada vez: o array aproveita o bloco inteiro, a lista salta de endereço a cada nó."
```

```panel
kind = "flow"
title = "ArrayDeque: o array que dá a volta"
caption = "Ninguém é empurrado: só os dois índices andam."
steps = [
  "`addLast(x)`",
  "`pollFirst()`",
  "passou da ponta do array",
  "cheio",
]
```

## Crescimento.java

```java
import java.util.Locale;

public class Crescimento {
    static final int N = 1_000_000;

    // quantas cópias até caber N itens
    static long copias(int cap, boolean geometrico) {
        long copias = 0;
        while (cap < N) {
            copias += cap; // cheio: copia tudo
            cap = geometrico
                ? cap + (cap >> 1)
                : cap + 10;
        }
        return copias;
    }

    public static void main(String[] args) {
        var br = Locale.of("pt", "BR");
        long g = copias(10, true);
        System.out.println(String.format(br,
            "geométrico: %,d cópias (%.1f por add)",
            g, (double) g / N));
        long d = copias(10, false);
        System.out.println(String.format(br,
            "de 10 em 10: %,d cópias (%,d por add)",
            d, d / N));
        System.out.println("pré-dimensionado: "
            + copias(N, true) + " cópias");
    }
}
```

```output
geométrico: 2.430.972 cópias (2,4 por add)
de 10 em 10: 49.999.500.000 cópias (49.999 por add)
pré-dimensionado: 0 cópias
```

```notes
12 = "A regra do JDK (Java Development Kit, Kit de Desenvolvimento Java): soma metade da capacidade. Cresce 50%."
13 = "Cada cópia é maior que a anterior: a soma vira n²/20."
```

```panel
kind = "table"
title = "1.000.000 de adds no fim"
caption = "Geométrico: poucas vezes n. Aritmético: n²/20."
header = ["Crescimento", "Cópias", "Por add"]
rows = [
  ["1,5× (o do JDK)", "~2,4 milhões", "2,4"],
  ["de 10 em 10", "~50 bilhões", "~50 mil"],
  ["`new ArrayList<>(1_000_000)`", "0", "0"],
]
```

## incidente-fila.log

{{quiz:c2-incident-1}}

# O Vec por dentro {track=rust}

- Vec cheio troca de bloco maior (hoje, o dobro); por ser geométrico, o push no fim é O(1) amortizado.
- Crescer de 10 em 10 daria O(n) por push; sabendo o tamanho, `Vec::with_capacity(n)` evita as trocas.
- `remove(0)` num Vec empurra todos: fila nele vira O(n²). Fila e pilha em Rust é `VecDeque`, O(1) nas duas pontas.
- No dia a dia, Vec ou VecDeque: com Big O empatado, o bloco contínuo ganha no cache.

## ideia.md

```md
# O Vec por dentro
- Um **Vec** são três números: onde está o bloco, tamanho (`len`) e capacidade (`capacity`).
- Cheio? Bloco **~2×** maior e todos os itens vão para lá: O(n), cada vez mais raro.
- Diluído entre os pushes: **O(1) amortizado**.
- Sabe quantos itens vêm? `Vec::with_capacity(n)` e nenhuma troca.
- `insert(0, x)` e `remove(0)` empurram todos: fila em Vec vira O(n²).
- **VecDeque**: mesa redonda. Cabeça e cauda andam, ninguém levanta. O(1) nas duas pontas.
```

```notes
2 = "A CPU (Central Processing Unit, Unidade Central de Processamento) traz 64 bytes de cada vez: o bloco contínuo aproveita tudo."
3 = "A std só promete o custo amortizado, não o fator: hoje o Vec dobra."
```

```panel
kind = "flow"
title = "VecDeque: o buffer que dá a volta"
caption = "Ninguém é empurrado: só os dois índices andam."
steps = [
  "`push_back(x)`",
  "`pop_front()`",
  "passou da ponta do buffer",
  "cheio",
]
```

## crescimento.rs

```rust
const N: usize = 1_000_000;

// itens copiados enquanto o Vec cresce ate N: cheio, copia tudo
fn copias_do_vec(mut v: Vec<u32>) -> (u32, usize) {
    let (mut trocas, mut copias) = (0, 0);
    let mut cap = v.capacity();
    for i in 0..N as u32 {
        if v.len() == v.capacity() {
            copias += v.len();
        }
        v.push(i);
        if v.capacity() != cap {
            trocas += 1;
            cap = v.capacity();
        }
    }
    (trocas, copias)
}

// o mesmo laco, mas somando 10 gavetas a cada vez
fn copias_de_10_em_10() -> usize {
    let (mut cap, mut copias) = (10, 0);
    while cap < N {
        copias += cap;
        cap += 10;
    }
    copias
}

fn main() {
    let (trocas, c) = copias_do_vec(Vec::new());
    let por_push = format!("{:.1}", c as f64 / N as f64).replace('.', ",");
    println!("Vec::new: {trocas} trocas, {c} copias ({por_push} por push)");
    let d = copias_de_10_em_10();
    println!("de 10 em 10: {d} copias ({} por push)", d / N);
    let (trocas, c) = copias_do_vec(Vec::with_capacity(N));
    println!("with_capacity: {trocas} trocas, {c} copias");
}
```

```output
Vec::new: 19 trocas, 1048572 copias (1,0 por push)
de 10 em 10: 49999500000 copias (49999 por push)
with_capacity: 0 trocas, 0 copias
```

```notes
9 = "Cheio: tudo vai para o bloco novo. Pior caso: às vezes o alocador estende o bloco no lugar."
24 = "Cada troca é maior que a anterior: a soma vira n²/20."
```

```panel
kind = "table"
title = "1.000.000 de pushes no fim"
caption = "Geométrico: poucas vezes n. Aritmético: n²/20."
header = ["Crescimento", "Cópias", "Por push"]
rows = [
  ["2× (o Vec hoje)", "~1 milhão", "1,0"],
  ["de 10 em 10", "~50 bilhões", "~50 mil"],
  ["`Vec::with_capacity(1_000_000)`", "0", "0"],
]
```

## incidente-fila.log

{{quiz:c2-incident-2}}

# A list por dentro {track=python}

- Uma list cheia muda para um bloco maior: append é O(1) amortizado.
- pop(0) empurra todos; fila é um deque.

## ideia.md

```md
# A list por dentro
- Uma **list** é um array de referências, mais o tamanho e uma folga de capacidade.
- Encheu? Um bloco maior, e as referências mudam para ele: O(n), cada vez mais raro.
- O CPython cresce cerca de **1/8** por vez: muitos appends por mudança, **O(1) amortizado**.
- Sabe quantos são? `[None] * n` cria todas as vagas de uma vez.
- `insert(0, x)` e `pop(0)` empurram todos: fila numa list vira O(n²).
- **deque**: blocos ligados entre si. `popleft` e `appendleft` são O(1).
```

```notes
2 = "A list guarda referências de 8 bytes, não os objetos: eles ficam em outro lugar."
4 = "O fator é detalhe de implementação: conte só com o custo amortizado."
```

```panel
kind = "flow"
title = "Uma fila num deque"
steps = [
  "`append(x)` à direita",
  "`popleft()` à esquerda",
  "o bloco da ponta encheu",
  "um bloco novo é ligado",
]
```

## crescimento.py

```python
import sys

N = 1_000_000


# quantas vezes a lista mudou para um bloco maior até chegar a N
def trocas(itens):
    total, tamanho = 0, sys.getsizeof(itens)
    for i in range(N):
        itens.append(i)
        if sys.getsizeof(itens) != tamanho:
            total, tamanho = total + 1, sys.getsizeof(itens)
    return total


print(f"append em []: {trocas([])} trocas")

vagas = [None] * N
tamanho = sys.getsizeof(vagas)
for i in range(N):
    vagas[i] = i
print(f"[None] * N: o tamanho mudou: {sys.getsizeof(vagas) != tamanho}")
```

```output
append em []: 86 trocas
[None] * N: o tamanho mudou: False
```

```notes
11 = "O tamanho em bytes só muda quando a list realoca."
18 = "Todas as vagas existem desde o começo: preencher não muda nada de lugar."
```

```panel
kind = "table"
title = "1.000.000 de appends no fim"
header = ["Crescimento", "Realocações", "Itens copiados"]
rows = [
  ["~1/8 por vez (CPython)", "86", "algumas vezes n"],
  ["de 10 em 10", "~100 mil", "~50 bilhões"],
  ["`[None] * n`", "0", "0"],
]
```

## incidente-fila.log

{{quiz:c2-incident-3}}

# Por dentro do slice {track=go}

- Slice cheio muda para um array maior, em proporção: append é O(1) amortizado.
- De 10 em 10, cada append custaria O(n). Sabe o tamanho? make([]T, 0, n).
- slices.Delete(q, 0, 1) desloca todos: uma fila esvaziada assim é O(n²). q = q[1:] só move o começo.

## ideia.md

```md
# Por dentro do slice
- Um **slice** são três números: onde está o array, o tamanho (`len`) e a capacidade (`cap`).
- Cheio? O `append` cria um array maior e copia tudo: cerca de 2× enquanto é pequeno, depois rumo a 1,25×.
- Sabe a quantidade? `make([]T, 0, n)`: tamanho 0, espaço para n.
- `q = q[1:]` é O(1), mas o array continua: se o item for ponteiro, ponha `nil` em `q[0]` antes.
```

```notes
3 = "Fatores desta versão do Go, sem promessa."
```

```panel
kind = "flow"
title = "append num slice cheio"
steps = [
  "`len == cap`",
  "array novo, maior",
  "copiar os itens",
  "gravar o novo",
]
```

## crescimento.go

```go
package main

import "fmt"

const n = 1_000_000

// itens copiados enquanto o slice cresce até n
func copias(s []int) (mudancas, copiados int) {
	for i := range n {
		if len(s) == cap(s) && cap(s) > 0 {
			mudancas++
			copiados += len(s)
		}
		s = append(s, i)
	}
	return mudancas, copiados
}

// a mesma conta, mas crescendo de 10 em 10 posições
func copiasDe10() (copiados int) {
	for c := 10; c < n; c += 10 {
		copiados += c
	}
	return copiados
}

func main() {
	mudancas, c := copias(nil)
	fmt.Printf("append em nil: %d mudanças, %d cópias\n", mudancas, c)
	fmt.Printf("por append: %.1f\n", float64(c)/n)
	d := copiasDe10()
	fmt.Printf("de 10 em 10: %d cópias (%d por append)\n", d, d/n)
	mudancas, c = copias(make([]int, 0, n))
	fmt.Printf("make com cap: %d mudanças, %d cópias\n", mudancas, c)
}
```

```output
append em nil: 35 mudanças, 4154012 cópias
por append: 4.2
de 10 em 10: 49999500000 cópias (49999 por append)
make com cap: 0 mudanças, 0 cópias
```

```notes
10 = "Cheio: o próximo append tem de mudar para um array novo."
21 = "Um passo fixo faz as cópias somarem cerca de n²/20."
```

```panel
kind = "table"
title = "1.000.000 de appends"
caption = "Proporcional: algumas vezes n. Passo fixo: n²/20."
header = ["Crescimento", "Cópias", "Por append"]
rows = [
  ["proporcional (`append`)", "~4,2 milhões", "4,2"],
  ["de 10 em 10", "~50 bilhões", "~50 mil"],
  ["`make([]int, 0, n)`", "0", "0"],
]
```

## incidente-fila.log

{{quiz:c2-incident-4}}

# Por dentro do array {track=js-ts}

- Um array cheio muda para um bloco maior; o crescimento é proporcional, e push é O(1) amortizado.
- shift e unshift renumeram todos os itens: esvaziar uma fila longa com shift pode virar O(n²). Use um índice de cabeça.
- new Array(n) cria buracos, não valores.
- Itens lado a lado fazem bem ao cache.

## ideia.md

```md
# Por dentro do array
- Um array tem um `length` e, no V8, um bloco de gavetas que pode ser maior.
- Cheio? O V8 pega um bloco cerca de **1,5×** maior e copia: **O(1) amortizado**.
- A linguagem não promete o fator nem deixa ler a capacidade.
- `new Array(n)` tem `n` **buracos**: `0 in a` é falso, e `map` pula eles.
- `unshift` e `shift` renumeram todos os itens; `push` e `pop` só mexem no fim.
- Uma fila: leia com um **índice de cabeça** e descarte a parte usada de vez em quando.
```

```notes
3 = "Fator desta versão do V8, não uma promessa."
```

```panel
kind = "flow"
title = "Uma fila com índice de cabeça"
steps = [
  "`fila.push(x)`",
  "`fila[cabeca++]`",
  "metade já lida",
  "`fila = fila.slice(cabeca); cabeca = 0`",
]
```

## crescimento.ts

```typescript
const N = 1_000_000;

// itens copiados ate caber N, para uma regra de crescimento
function copias(crescer: (cap: number) => number): number {
  let total = 0;
  for (let cap = 10; cap < N; cap = crescer(cap)) total += cap;
  return total;
}

const mostrar = (valor: number) => valor.toLocaleString("pt-BR");
console.log(`x1,5: ${mostrar(copias((cap) => cap + (cap >> 1)))} copias`);
console.log(`+10: ${mostrar(copias((cap) => cap + 10))} copias`);

const criado = new Array<string>(3);
console.log("new Array(3):", criado.length, "0 existe:", 0 in criado);
criado[0] = "a";
console.log(criado);
```

```output
x1,5: 2.430.972 copias
+10: 49.999.500.000 copias
new Array(3): 3 0 existe: false
[ 'a', <2 empty items> ]
```

```notes
6 = "`cap` é o número de gavetas: cada vez que enche, copia tudo."
14 = "Três buracos: um tamanho, e nenhum item."
17 = "Só o índice 0 existe; o resto aparece como itens vazios."
```

```panel
kind = "table"
title = "1.000.000 de itens, contando cópias"
caption = "Proporcional: poucas vezes n. Passo fixo: n²/20."
header = ["Crescimento", "Cópias", "Por push"]
rows = [
  ["passo ×1,5", "~2,4 milhões", "2,4"],
  ["passo +10", "~50 bilhões", "~50 mil"],
]
```

## incidente-fila.log

{{quiz:c2-incident-5}}

# Por dentro da lista {track=kotlin}

- Na JVM, o mutableListOf é um java.util.ArrayList: cheio, cresce ~1,5 vez e copia tudo; o add no fim é O(1) amortizado.
- Crescer de 10 em 10 daria O(n) por add; sabendo o tamanho, ArrayList<T>(n) evita as cópias.
- removeAt(0) empurra todos: fila em cima de lista vira O(n²). Fila e pilha em Kotlin é ArrayDeque, O(1) nas duas pontas.
- No dia a dia, mutableListOf ou ArrayDeque: com Big O empatado, o array ganha no cache.

## ideia.md

```md
# Por dentro da lista
- Um **array** e dois números: tamanho (itens) e capacidade (gavetas).
- Cheio? Array **~1,5×** maior e cópia de tudo: O(n), cada vez mais raro.
- Diluído entre os adds: **O(1) amortizado**.
- Sabe quantos itens vêm? `ArrayList<T>(n)` e nenhuma cópia.
- `add(0, x)` e `removeAt(0)` empurram todos: fila em lista vira O(n²).
- **ArrayDeque**, da stdlib do Kotlin: mesa redonda. Cabeça e cauda andam, ninguém levanta: `addLast`, `removeFirst`.
- `removeAt`, `remove` e `removeAll` apagam; `take`, `slice` e `subList` devolvem um pedaço.
```

## crescimento.kt

```kotlin
import java.util.Locale

const val N = 1_000_000

// quantas cópias até caberem N itens
fun copias(inicial: Int, geometrico: Boolean): Long {
    var cap = inicial
    var total = 0L
    while (cap < N) {
        total += cap // cheio: copia tudo
        cap = if (geometrico) cap + (cap shr 1) else cap + 10
    }
    return total
}

fun main() {
    val br = Locale.of("pt", "BR")
    val g = copias(10, geometrico = true)
    println(String.format(br,
        "geométrico: %,d cópias (%.1f por add)",
        g, g.toDouble() / N))
    val d = copias(10, geometrico = false)
    println(String.format(br,
        "de 10 em 10: %,d cópias (%,d por add)",
        d, d / N))
    println("pré-dimensionado: ${copias(N, true)} cópias")
}
```

```output
geométrico: 2.430.972 cópias (2,4 por add)
de 10 em 10: 49.999.500.000 cópias (49.999 por add)
pré-dimensionado: 0 cópias
```

```notes
10 = "Cada cópia é maior que a anterior: a soma vira n²/20."
11 = "Soma metade da capacidade: cresce 50%, como o java.util.ArrayList na JVM."
```

## incidente-fila.log

{{quiz:c2-incident-6}}

# Por dentro do vector {track=c-cpp}

- O `vector` é um bloco contíguo com tamanho e capacidade; cheio, troca de bloco, e o `push_back` é O(1) amortizado.
- Crescer um número fixo de vagas daria O(n) por `push_back`; sabendo o tamanho, `reserve(n)`.
- `erase(begin())` empurra todos: fila em cima de `vector` vira O(n²). Para fila, `std::deque`.
- No dia a dia, `vector` ou `deque`: com Big O empatado, o bloco contíguo ganha no cache.

## ideia.md

```md
# Por dentro do vector
- Um bloco contíguo e dois números: `size()` (itens) e `capacity()` (vagas).
- Cheio? Bloco maior, e os itens se mudam para lá: O(n), cada vez mais raro.
- Diluído entre os `push_back`: **O(1) amortizado**.
- O fator de crescimento é da biblioteca: a libc++ dobra.
- Sabe quantos itens vêm? `reserve(n)` e nenhuma troca de bloco até lá.
- `insert` e `erase` no começo empurram todos.
- `std::deque`: vários blocos e um índice deles; entra e sai nas duas pontas em O(1).
```

```panel
kind = "table"
title = "Onde cada operação custa"
header = ["Operação", "`vector`", "`deque`"]
rows = [
  ["no fim", "O(1) amortizado", "O(1)"],
  ["no começo", "O(n)", "O(1)"],
  ["ler o item i", "O(1)", "O(1)"],
]
```

## crescimento.cpp

```cpp
#include <cstddef>
#include <cstdint>
#include <print>
#include <vector>

constexpr int N = 1'000'000;

// itens levados de bloco em bloco ate o vector chegar a N
void contar_trocas(std::vector<int> v, const char* nome) {
    int trocas = 0;
    std::size_t copias = 0;
    for (int i = 0; i < N; ++i) {
        if (v.size() == v.capacity()) {
            ++trocas;
            copias += v.size();
        }
        v.push_back(i);
    }
    std::println("{}: {} trocas, {} copias", nome, trocas, copias);
}

// o mesmo crescimento, mas de 10 em 10 vagas
std::uint64_t copias_de_10_em_10() {
    std::uint64_t cap = 10;
    std::uint64_t copias = 0;
    while (cap < N) {
        copias += cap;
        cap += 10;
    }
    return copias;
}

int main() {
    contar_trocas({}, "vector vazio");
    std::println("de 10 em 10: {} copias", copias_de_10_em_10());
    std::vector<int> reservado;
    reservado.reserve(N);
    contar_trocas(std::move(reservado), "reserve");
}
```

```output
vector vazio: 21 trocas, 1048575 copias
de 10 em 10: 49999500000 copias
reserve: 0 trocas, 0 copias
```

```notes
15 = "Cheio: todos os itens vão para o bloco novo."
28 = "Passo fixo: as trocas não ficam mais raras."
```

## incidente-sessoes.log

{{quiz:c2-incident-7}}

# O array por dentro {track=php}

- Um array do PHP é um hash map ordenado; com chaves 0, 1, 2… em ordem ele é compacto: os valores ficam lado a lado.
- Encheu? A capacidade dobra e tudo é copiado: raramente, então acrescentar com [] é O(1) amortizado.
- array_shift e array_unshift movem os itens e renumeram as chaves inteiras: uma fila com eles vira O(n²). Use SplQueue.
- unset não renumera: deixa um buraco nas chaves.
- No dia a dia, um array comum; para fila, SplQueue.

## ideia.md

```md
# O array por dentro
- Um **array** e dois números: quantos itens e quantas vagas ele tem.
- Encheu? Um bloco com o **dobro** do tamanho e uma cópia de tudo: O(n), cada vez mais raro.
- Diluído entre os appends: **O(1) amortizado**.
- Sabe o tamanho de antemão? `new SplFixedArray($n)` já tem todas as vagas.
- `array_shift` e `array_unshift` renumeram as chaves inteiras: O(n) cada.
- `unset($a[0])` é O(1), mas as outras chaves ficam como estão.
- **SplQueue**: nós ligados, `enqueue` e `dequeue` em O(1).
```

```notes
3 = "A menor capacidade do PHP é de 8 vagas."
```

```panel
kind = "flow"
title = "Mais um item com []"
steps = [
  "`$a[] = $x`",
  "tem vaga livre?",
  "não: dobra a capacidade",
  "copia tudo",
  "grava o item",
]
```

## crescimento.php

```php
<?php
declare(strict_types=1);

const N = 1_000_000;

// quantas cópias até caber N itens
function copias(int $cap, bool $dobra): int
{
    $copias = 0;
    while ($cap < N) {
        $copias += $cap; // cheio: copia tudo
        $cap = $dobra ? $cap * 2 : $cap + 10;
    }
    return $copias;
}

$g = copias(8, true);
printf("dobrando: %s cópias (%s por add)\n",
    number_format($g, 0, ',', '.'),
    number_format($g / N, 1, ',', '.'));
$d = copias(8, false);
printf("de 10 em 10: %s cópias (%s por add)\n",
    number_format($d, 0, ',', '.'),
    number_format(intdiv($d, N), 0, ',', '.'));

// tirar do início de um array renumera as chaves
$fila = [10 => 'ana', 11 => 'bia', 12 => 'caio'];
array_shift($fila);
echo "chaves após array_shift: ",
    implode(' ', array_keys($fila)), "\n";

// SplQueue: a frente sai, ninguém mais se mexe
$vez = new SplQueue();
$vez->enqueue('ana');
$vez->enqueue('bia');
echo "SplQueue atende: ", $vez->dequeue(), "\n";
```

```output
dobrando: 1.048.568 cópias (1,0 por add)
de 10 em 10: 50.000.300.000 cópias (50.000 por add)
chaves após array_shift: 0 1
SplQueue atende: ana
```

```notes
11 = "Cada cópia é maior que a anterior; crescer de 10 em 10 faz o total crescer como n²."
12 = "A regra do PHP: dobrar a capacidade a cada vez que enche."
28 = "A frente sai e todas as outras chaves são renumeradas."
```

```panel
kind = "table"
title = "1.000.000 de appends no fim"
caption = "Dobrando: cerca de n. Aritmético: n²/20."
header = ["Crescimento", "Cópias", "Por add"]
rows = [
  ["dobrando (o do PHP)", "~1 milhão", "1,0"],
  ["de 10 em 10", "~50 bilhões", "~50 mil"],
]
```

## incidente-fila.log

{{quiz:c2-incident-8}}

# Mexer nas setas

- Inverter uma lista é uma passada com três referências: guardo o seguinte, viro a seta para o anterior e avanço os dois. O(n) de tempo, O(1) de memória.
- Dois ponteiros, um anda 1 nó e o outro 2: quando o rápido chega ao fim, o lento está no meio.
- Com ciclo, o rápido alcança o lento (Floyd); sem ciclo, chega a null. O(1) de memória, contra O(n) de um HashSet de visitados.
- A lista encadeada vence quando já tenho o nó na mão, como no LinkedHashMap.

## ideia.md

```md
# Mexer nas setas
- **Inverter**: cada seta passa a apontar para trás. Nenhum nó novo.
- Três papéis: `anterior`, `atual` e `seguinte`. Guardo o seguinte, viro a seta, ando os dois.
- **Lento e rápido**: um anda 1 nó, o outro 2. Rápido no fim, lento no meio.
- Com **ciclo**, o rápido alcança o lento: Floyd, tartaruga e lebre. Sem ciclo, acha null.
- A ingênua: um HashSet de visitados, O(n) de memória.
- A lista encadeada vence quando o nó já está na mão: o **LinkedHashMap**.
```

```notes
3 = "Sem o seguinte, ao virar a seta você perde o caminho para o resto."
7 = "O LinkedHashMap liga as entradas numa lista dupla: um cache LRU (Least Recently Used, Menos Recentemente Usado) move a lida para o fim em O(1)."
```

```panel
kind = "flow"
title = "Inverter café → pão → ovos"
steps = [
  "café → pão → ovos → ∅",
  "∅ ← café   pão → ovos",
  "∅ ← café ← pão   ovos",
  "∅ ← café ← pão ← ovos",
]
```

## Setas.java

```java
public class Setas {
    static class No {
        String item; No proximo;
        No(String item, No proximo) {
            this.item = item; this.proximo = proximo;
        }
    }

    static No inverter(No inicio) {
        No anterior = null, atual = inicio;
        while (atual != null) {
            No seguinte = atual.proximo;
            atual.proximo = anterior;
            anterior = atual;
            atual = seguinte;
        }
        return anterior;
    }

    static No meio(No inicio) {
        No lenta = inicio, rapida = inicio;
        while (rapida != null
                && rapida.proximo != null) {
            lenta = lenta.proximo;
            rapida = rapida.proximo.proximo;
        }
        return lenta;
    }

    static boolean temCiclo(No inicio) {
        No lenta = inicio, rapida = inicio;
        while (rapida != null
                && rapida.proximo != null) {
            lenta = lenta.proximo;
            rapida = rapida.proximo.proximo;
            if (lenta == rapida) return true;
        }
        return false;
    }

    static String mostrar(No n) {
        String s = "";
        while (n != null) {
            s += n.item + " → ";
            n = n.proximo;
        }
        return s + "∅";
    }

    public static void main(String[] args) {
        No ini = new No("café", new No("pão",
            new No("ovos", new No("leite",
                new No("suco", null)))));
        ini = inverter(ini);
        System.out.println(mostrar(ini));
        System.out.println("meio: " + meio(ini).item);
        System.out.println("ciclo? " + temCiclo(ini));

        No ultimo = ini;
        while (ultimo.proximo != null)
            ultimo = ultimo.proximo;
        ultimo.proximo = ini.proximo; // café → leite
        System.out.println("ciclo? " + temCiclo(ini));
    }
}
```

```output
suco → leite → ovos → pão → café → ∅
meio: ovos
ciclo? false
ciclo? true
```

```notes
17 = "O antigo último é o novo início."
25 = "Anda dois: ganha um nó por passo."
32 = "Sem ciclo, o rápido acha null primeiro."
```

```rust name=setas.rs
// em Rust, a seta e um indice no Vec: Box nao aceita ciclo
struct No {
    item: &'static str,
    proximo: Option<usize>,
}

fn inverter(nos: &mut [No], inicio: Option<usize>) -> Option<usize> {
    let (mut anterior, mut atual) = (None, inicio);
    while let Some(i) = atual {
        let seguinte = nos[i].proximo;
        nos[i].proximo = anterior;
        anterior = atual;
        atual = seguinte;
    }
    anterior
}

fn meio(nos: &[No], inicio: usize) -> usize {
    let (mut lenta, mut rapida) = (inicio, Some(inicio));
    while let Some(r) = rapida
        && let Some(r1) = nos[r].proximo
    {
        lenta = nos[lenta].proximo.unwrap();
        rapida = nos[r1].proximo;
    }
    lenta
}

fn tem_ciclo(nos: &[No], inicio: usize) -> bool {
    let (mut lenta, mut rapida) = (inicio, Some(inicio));
    while let Some(r) = rapida
        && let Some(r1) = nos[r].proximo
    {
        lenta = nos[lenta].proximo.unwrap();
        rapida = nos[r1].proximo;
        if rapida == Some(lenta) {
            return true;
        }
    }
    false
}

fn mostrar(nos: &[No], inicio: Option<usize>) -> String {
    let mut s = String::new();
    let mut n = inicio;
    while let Some(i) = n {
        s += &format!("{} -> ", nos[i].item);
        n = nos[i].proximo;
    }
    s + "fim"
}

fn main() {
    let itens = ["cafe", "pao", "ovos", "leite", "suco"];
    let mut nos: Vec<No> = itens
        .iter()
        .enumerate()
        .map(|(i, &item)| No { item, proximo: (i + 1 < itens.len()).then_some(i + 1) })
        .collect();
    let ini = inverter(&mut nos, Some(0)).unwrap();
    println!("{}", mostrar(&nos, Some(ini)));
    println!("meio: {}", nos[meio(&nos, ini)].item);
    println!("ciclo? {}", tem_ciclo(&nos, ini));

    let mut ultimo = ini;
    while let Some(p) = nos[ultimo].proximo {
        ultimo = p;
    }
    nos[ultimo].proximo = nos[ini].proximo; // cafe -> leite
    println!("ciclo? {}", tem_ciclo(&nos, ini));
}
```

```output
suco -> leite -> ovos -> pao -> cafe -> fim
meio: ovos
ciclo? false
ciclo? true
```

```notes
1 = "Em Rust, a seta vira um índice no Vec: o Box só tem um dono e não fecha ciclo."
15 = "O antigo último é o novo início."
24 = "Anda dois: ganha um nó por passo."
31 = "Sem ciclo, o rápido acha o fim primeiro."
```

```python name=setas.py
from dataclasses import dataclass


@dataclass(slots=True, eq=False)
class No:
    item: str
    proximo: "No | None" = None


def inverter(inicio):
    anterior, atual = None, inicio
    while atual is not None:
        seguinte = atual.proximo
        atual.proximo = anterior
        anterior, atual = atual, seguinte
    return anterior


def meio(inicio):
    lenta = rapida = inicio
    while rapida is not None and rapida.proximo is not None:
        lenta, rapida = lenta.proximo, rapida.proximo.proximo
    return lenta


def tem_ciclo(inicio):
    lenta = rapida = inicio
    while rapida is not None and rapida.proximo is not None:
        lenta, rapida = lenta.proximo, rapida.proximo.proximo
        if lenta is rapida:
            return True
    return False


def mostrar(no):
    texto = ""
    while no is not None:
        texto += f"{no.item} → "
        no = no.proximo
    return texto + "∅"


inicio = None
for item in ("suco", "leite", "ovos", "pão", "café"):
    inicio = No(item, inicio)
inicio = inverter(inicio)
print(mostrar(inicio))
print(f"meio: {meio(inicio).item}")
print(f"ciclo? {tem_ciclo(inicio)}")

ultimo = inicio
while ultimo.proximo is not None:
    ultimo = ultimo.proximo
ultimo.proximo = inicio.proximo  # café → leite
print(f"ciclo? {tem_ciclo(inicio)}")
```

```output
suco → leite → ovos → pão → café → ∅
meio: ovos
ciclo? False
ciclo? True
```

```notes
4 = "eq=False: um nó só é igual a ele mesmo, guarde o que guardar."
16 = "O antigo último é o novo início."
22 = "Anda dois: ganha um nó por passo."
28 = "Sem ciclo, a rápida acha o None antes."
```

```go name=setas.go
package main

import "fmt"

type no struct {
	item    string
	proximo *no
}

func inverter(inicio *no) *no {
	var anterior *no
	atual := inicio
	for atual != nil {
		seguinte := atual.proximo
		atual.proximo = anterior
		anterior, atual = atual, seguinte
	}
	return anterior
}

func meio(inicio *no) *no {
	lenta, rapida := inicio, inicio
	for rapida != nil && rapida.proximo != nil {
		lenta, rapida = lenta.proximo, rapida.proximo.proximo
	}
	return lenta
}

func temCiclo(inicio *no) bool {
	lenta, rapida := inicio, inicio
	for rapida != nil && rapida.proximo != nil {
		lenta, rapida = lenta.proximo, rapida.proximo.proximo
		if lenta == rapida {
			return true
		}
	}
	return false
}

func mostrar(n *no) string {
	texto := ""
	for ; n != nil; n = n.proximo {
		texto += n.item + " → "
	}
	return texto + "∅"
}

func main() {
	var inicio *no
	for _, item := range []string{"suco", "leite", "ovos", "pão", "café"} {
		inicio = &no{item, inicio}
	}
	inicio = inverter(inicio)
	fmt.Println(mostrar(inicio))
	fmt.Println("meio:", meio(inicio).item)
	fmt.Println("ciclo?", temCiclo(inicio))

	ultimo := inicio
	for ultimo.proximo != nil {
		ultimo = ultimo.proximo
	}
	ultimo.proximo = inicio.proximo // café → leite
	fmt.Println("ciclo?", temCiclo(inicio))
}
```

```output
suco → leite → ovos → pão → café → ∅
meio: ovos
ciclo? false
ciclo? true
```

```notes
14 = "Guarde o próximo nó antes de virar a seta."
24 = "A rápida dá dois passos a cada passo da lenta."
33 = "Comparar ponteiros pergunta se é o mesmo nó."
```

```typescript name=setas.ts
type No = { item: string; proximo: No | null };

function inverter(inicio: No | null): No | null {
  let anterior: No | null = null;
  let atual = inicio;
  while (atual !== null) {
    const seguinte: No | null = atual.proximo;
    atual.proximo = anterior;
    anterior = atual;
    atual = seguinte;
  }
  return anterior;
}

function andar(inicio: No) {
  let lento = inicio;
  let rapido: No | null = inicio;
  let ciclo = false;
  while (rapido !== null && rapido.proximo !== null && !ciclo) {
    lento = lento.proximo!;
    rapido = rapido.proximo.proximo;
    ciclo = lento === rapido;
  }
  return { lento, ciclo };
}

let lista: No | null = null;
for (const item of ["suco", "leite", "ovos", "pao", "cafe"]) {
  lista = { item, proximo: lista };
}
const inicio = inverter(lista)!;
const itens: string[] = [];
for (let n: No | null = inicio; n !== null; n = n.proximo) itens.push(n.item);
console.log([...itens, "∅"].join(" → "));
console.log(`meio: ${andar(inicio).lento.item}`);
console.log(`ciclo? ${andar(inicio).ciclo}`);

let ultimo = inicio;
while (ultimo.proximo !== null) ultimo = ultimo.proximo;
ultimo.proximo = inicio.proximo; // cafe → leite
console.log(`ciclo? ${andar(inicio).ciclo}`);
```

```output
suco → leite → ovos → pao → cafe → ∅
meio: ovos
ciclo? false
ciclo? true
```

```notes
7 = "Guarde o próximo nó antes de virar a seta."
21 = "O rápido dá dois passos a cada passo do lento."
22 = "`===` pergunta se é o mesmo nó, não conteúdo igual."
```

```kotlin name=setas.kt
class No(val item: String, var prox: No? = null)

fun inverter(cabeca: No?): No? {
    var anterior: No? = null
    var atual = cabeca
    while (atual != null) {
        val prox = atual.prox
        atual.prox = anterior
        anterior = atual
        atual = prox
    }
    return anterior
}

fun meio(cabeca: No): No {
    var lento = cabeca
    var rapido: No? = cabeca
    while (rapido?.prox != null) {
        lento = lento.prox!!
        rapido = rapido.prox?.prox
    }
    return lento
}

fun temCiclo(cabeca: No): Boolean {
    var lento = cabeca
    var rapido: No? = cabeca
    while (rapido?.prox != null) {
        lento = lento.prox!!
        rapido = rapido.prox?.prox
        if (lento === rapido) return true
    }
    return false
}

fun mostrar(primeiro: No?) =
    generateSequence(primeiro) { it.prox }
        .joinToString("") { "${it.item} → " } + "∅"

fun main() {
    val ordem = listOf("café", "pão", "ovos", "leite", "suco")
    val inicio = ordem.foldRight(null as No?, ::No)
    val cabeca = inverter(inicio)!!
    println(mostrar(cabeca))
    println("meio: ${meio(cabeca).item}")
    println("ciclo? ${temCiclo(cabeca)}")

    var ultimo = cabeca
    while (ultimo.prox != null) ultimo = ultimo.prox!!
    ultimo.prox = cabeca.prox // café → leite
    println("ciclo? ${temCiclo(cabeca)}")
}
```

```output
suco → leite → ovos → pão → café → ∅
meio: ovos
ciclo? false
ciclo? true
```

```notes
12 = "O antigo último é o novo início."
20 = "Anda dois: ganha um nó por passo."
28 = "Sem ciclo, o rápido acha null primeiro."
```

```cpp name=setas.cpp
#include <cstddef>
#include <print>
#include <string>
#include <vector>

struct Node {
    std::string item;
    Node* next = nullptr;
};

Node* inverter(Node* head) {
    Node* prev = nullptr;
    Node* current = head;
    while (current != nullptr) {
        Node* next = current->next;
        current->next = prev;
        prev = current;
        current = next;
    }
    return prev;
}

Node* meio(Node* head) {
    Node* slow = head;
    Node* fast = head;
    while (fast != nullptr && fast->next != nullptr) {
        slow = slow->next;
        fast = fast->next->next;
    }
    return slow;
}

bool tem_ciclo(Node* head) {
    Node* slow = head;
    Node* fast = head;
    while (fast != nullptr && fast->next != nullptr) {
        slow = slow->next;
        fast = fast->next->next;
        if (slow == fast) {
            return true;
        }
    }
    return false;
}

void mostrar(const Node* n) {
    for (; n != nullptr; n = n->next) {
        std::print("{} -> ", n->item);
    }
    std::println("nullptr");
}

int main() {
    // o vector e dono dos nos; as setas sao ponteiros
    std::vector<Node> nodes{{"cafe"}, {"pao"}, {"ovos"}, {"leite"}, {"suco"}};
    for (std::size_t i = 0; i + 1 < nodes.size(); ++i) {
        nodes[i].next = &nodes[i + 1];
    }
    Node* head = inverter(&nodes[0]);
    mostrar(head);
    std::println("meio: {}", meio(head)->item);
    std::println("ciclo? {}", tem_ciclo(head));

    Node* last = head;
    while (last->next != nullptr) {
        last = last->next;
    }
    last->next = head->next; // cafe -> leite
    std::println("ciclo? {}", tem_ciclo(head));
}
```

```output
suco -> leite -> ovos -> pao -> cafe -> nullptr
meio: ovos
ciclo? false
ciclo? true
```

```notes
20 = "O antigo último nó é o novo começo."
39 = "Os ponteiros se encontram: há um ciclo."
68 = "O último passa a apontar para o segundo nó: ciclo."
```

```php name=setas.php
<?php
declare(strict_types=1);

class No
{
    public function __construct(
        public string $item,
        public ?No $proximo = null,
    ) {}
}

function inverter(?No $inicio): ?No
{
    $anterior = null;
    $atual = $inicio;
    while ($atual !== null) {
        $seguinte = $atual->proximo;
        $atual->proximo = $anterior;
        $anterior = $atual;
        $atual = $seguinte;
    }
    return $anterior;
}

function meio(No $inicio): No
{
    $lenta = $rapida = $inicio;
    while ($rapida !== null && $rapida->proximo !== null) {
        $lenta = $lenta->proximo ?? $lenta;
        $rapida = $rapida->proximo->proximo;
    }
    return $lenta;
}

function temCiclo(No $inicio): bool
{
    $lenta = $rapida = $inicio;
    while ($rapida !== null && $rapida->proximo !== null) {
        $lenta = $lenta->proximo ?? $lenta;
        $rapida = $rapida->proximo->proximo;
        if ($lenta === $rapida) {
            return true;
        }
    }
    return false;
}

function mostrar(?No $no): string
{
    $texto = '';
    while ($no !== null) {
        $texto .= $no->item . ' → ';
        $no = $no->proximo;
    }
    return $texto . '∅';
}

$ini = new No('café', new No('pão',
    new No('ovos', new No('leite',
        new No('suco')))));
$ini = inverter($ini);
assert($ini !== null);
echo mostrar($ini), "\n";
echo "meio: ", meio($ini)->item, "\n";
echo "ciclo? ", var_export(temCiclo($ini), true), "\n";

$ultimo = $ini;
while ($ultimo->proximo !== null) {
    $ultimo = $ultimo->proximo;
}
$ultimo->proximo = $ini->proximo; // café → leite
echo "ciclo? ", var_export(temCiclo($ini), true), "\n";
```

```output
suco → leite → ovos → pão → café → ∅
meio: ovos
ciclo? false
ciclo? true
```

```notes
22 = "O antigo último nó é o novo início."
30 = "Anda dois: ganha um nó por passo."
41 = "`===` pergunta se os dois são o mesmo nó; `==` compararia o que há dentro deles."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Mais fundo: o preço de cada passo e onde o ciclo começa

- Inserir no meio é O(n) nas duas: o ArrayList copia em bloco com System.arraycopy; a LinkedList anda nó a nó, com um cache miss por salto.
- Por item, o ArrayList guarda uma referência de ~4 bytes; a LinkedList, um nó de ~24 bytes, um objeto a mais para o GC.
- Depois do encontro de Floyd, volto um ponteiro ao início e ando os dois de 1 em 1: eles se encontram no começo do ciclo.

## ideia.md

```md
# O preço de cada passo
- Big O conta passos, não o preço de cada passo.
- Inserir no meio é O(n) nas duas listas.
- O ArrayList empurra com `System.arraycopy`: cópia em bloco, que a CPU faz muito rápido.
- A LinkedList anda nó a nó, e cada salto pode ser um **cache miss**: ir buscar na memória principal.
- Na JVM (Java Virtual Machine, Máquina Virtual Java), o ArrayList guarda uma referência por item; a LinkedList, um objeto nó inteiro.
- Mais objetos, mais trabalho para o GC (Garbage Collector, Coletor de Lixo).
```

```notes
6 = "Referência de 4 bytes vale com compressed oops, o padrão em heaps até ~32 GB."
```

```panel
kind = "table"
title = "Por item guardado"
caption = "O item em si (um Long, uma String) custa o mesmo nas duas."
header = ["", "ArrayList", "LinkedList"]
rows = [
  ["memória", "~4 B (referência)", "~24 B (nó: cabeçalho, item, próximo, anterior)"],
  ["a mais", "folga de capacidade", "1 objeto por item para o GC"],
  ["inserir no meio", "O(n), cópia em bloco", "O(n), um salto por nó"],
]
```

## incidente-heap.log

{{quiz:c4-incident-1}}

## ciclo.md

```md
# Onde o ciclo começa
- `a`: do início ao começo do ciclo. `b`: do começo ao encontro. `c`: do encontro de volta ao começo.
- No encontro, o lento andou `a + b`; o rápido, o dobro: `2(a + b)`.
- A diferença, `a + b`, são voltas inteiras: `a + b = k(b + c)`, logo `a = c + (k − 1)` voltas.
- Volto um ponteiro ao início e ando os dois de 1 em 1: após `a` passos, os dois estão no começo do ciclo.
```

```notes
5 = "Quem ficou no encontro anda c e mais voltas inteiras: chega ao mesmo nó que quem saiu do início."
```

```panel
kind = "flow"
title = "Os três trechos"
steps = [
  "início",
  "a passos",
  "b passos",
  "c passos",
]
```

# Mais fundo: o preço de cada passo e onde o ciclo começa {track=rust}

- Inserir no meio é O(n) nas duas: o Vec move o resto com uma cópia em bloco (`memmove`); a `LinkedList` anda nó a nó, com um cache miss por salto.
- Por item, o Vec guarda só o item, ao lado dos outros; a `LinkedList`, um nó alocado de ~24 bytes (item e dois ponteiros).
- Depois do encontro de Floyd, volto um ponteiro ao início e ando os dois de 1 em 1: eles se encontram no começo do ciclo.

## ideia.md

```md
# O preço de cada passo
- Big O conta passos, não o preço de cada passo.
- Inserir no meio é O(n) nas duas listas.
- O Vec empurra com `memmove`: cópia em bloco, que a CPU faz muito rápido.
- A `LinkedList` anda nó a nó, e cada salto pode ser um **cache miss**: ir buscar na memória principal.
- Em Rust, o Vec guarda os itens lado a lado; a `LinkedList`, uma alocação por nó, com dois ponteiros.
- Mais alocações, mais trabalho para o alocador e para o `drop`.
- Na prática, quase sempre Vec ou `VecDeque`, que também lê por índice em O(1).
```

```notes
5 = "Num sistema de 64 bits, o nó leva o item mais dois ponteiros de 8 bytes (`next` e `prev`)."
```

```panel
kind = "table"
title = "Por item guardado (um u64)"
caption = "O item em si (8 bytes) custa o mesmo nas duas."
header = ["", "Vec", "LinkedList"]
rows = [
  ["memória", "~8 B (o próprio item)", "~24 B (nó: item, próximo, anterior)"],
  ["a mais", "folga de capacidade", "1 alocação por item"],
  ["ler a posição i", "O(1)", "O(n)"],
  ["inserir no meio", "O(n), cópia em bloco", "O(n), um salto por nó"],
]
```

## incidente-heap.log

{{quiz:c4-incident-2}}

## ciclo.md

```md
# Onde o ciclo começa
- `a`: do início ao começo do ciclo. `b`: do começo ao encontro. `c`: do encontro de volta ao começo.
- No encontro, o lento andou `a + b`; o rápido, o dobro: `2(a + b)`.
- A diferença, `a + b`, são voltas inteiras: `a + b = k(b + c)`, logo `a = c + (k − 1)` voltas.
- Volto um ponteiro ao início e ando os dois de 1 em 1: após `a` passos, os dois estão no começo do ciclo.
```

```notes
5 = "Quem ficou no encontro anda c e mais voltas inteiras: chega ao mesmo nó que quem saiu do início."
```

```panel
kind = "flow"
title = "Os três trechos"
steps = [
  "início",
  "a passos",
  "b passos",
  "c passos",
]
```

# Mais fundo: o preço de cada passo e onde o ciclo começa {track=python}

- Inserir no meio é O(n) nas duas: a list move as referências seguintes numa cópia em bloco; uma estrutura ligada anda nó a nó, com um cache miss por salto.
- Por item, a list guarda uma referência de 8 bytes; um nó ligado é mais um objeto, 48 bytes mesmo com __slots__.
- Depois do encontro de Floyd, volto um ponteiro ao início e ando os dois de 1 em 1: eles se encontram no começo do ciclo.

## ideia.md

```md
# O preço de cada passo
- O Big O conta passos, não o preço de cada passo.
- Inserir no meio é O(n) nas duas.
- `list.insert` empurra as referências com `memmove`: cópia em bloco, que a CPU faz muito rápido.
- Uma estrutura ligada anda nó a nó, e cada salto pode ser um **cache miss**: uma ida à memória principal.
- Numa lista ligada escrita em Python, cada item precisa de um **objeto nó** além do valor.
- `__slots__` (`@dataclass(slots=True)`) tira o `dict` de cada objeto e encolhe o nó.
- Mais objetos são mais memória e mais controle para o interpretador.
```

```notes
6 = "`sys.getsizeof` no CPython 3.15 de 64 bits: 48 bytes para um nó com dois slots; uma referência de list ocupa 8."
```

```panel
kind = "table"
title = "Por item guardado"
caption = "O valor em si custa o mesmo nas duas."
header = ["", "list", "nós ligados"]
rows = [
  ["memória", "~8 B (referência)", "~48 B (nó com dois slots)"],
  ["sobra", "folga de capacidade", "1 objeto por item"],
  ["ler a posição i", "O(1)", "O(n)"],
  ["inserir no meio", "O(n), cópia em bloco", "O(n), um salto por nó"],
]
```

## incidente-heap.log

{{quiz:c4-incident-3}}

## ciclo.md

```md
# Onde o ciclo começa
- `a`: do início ao começo do ciclo. `b`: do começo ao encontro. `c`: do encontro de volta ao começo.
- No encontro, o lento andou `a + b`; o rápido, o dobro: `2(a + b)`.
- A diferença, `a + b`, são voltas inteiras: `a + b = k(b + c)`, logo `a = c + (k − 1)` voltas.
- Volto um ponteiro ao início e ando os dois de 1 em 1: após `a` passos, os dois estão no começo do ciclo.
```

```notes
5 = "Quem ficou no encontro anda c e mais voltas inteiras: chega ao mesmo nó que quem saiu do início."
```

```panel
kind = "flow"
title = "Os três trechos"
steps = [
  "início",
  "a passos",
  "b passos",
  "c passos",
]
```

# Mais fundo: o preço de cada passo e onde o ciclo começa {track=go}

- Inserir no meio é O(n) nos dois: o slice move o resto numa cópia em bloco; a lista encadeada anda nó a nó, provavelmente errando o cache a cada salto.
- Um nó de container/list ocupa 48 bytes numa máquina de 64 bits, mais o valor encaixotado; o slice guarda só o item.
- Depois do encontro do Floyd, volto um ponteiro ao começo e ando os dois de 1 em 1: eles se encontram no início do ciclo.

## ideia.md

```md
# O preço de cada passo
- Big O conta passos, não o preço de cada passo.
- `[]Ponto` guarda as structs lado a lado; `[]*Ponto` guarda setas para objetos espalhados.
- Struct tem preenchimento: um `bool` antes de um `int64` deixa 7 bytes vazios. Campos grandes primeiro poupam espaço.
- `container/list` guarda valores `any`: cada nó é um `Element` mais o objeto do próprio valor.
- Com o `*list.Element` em mãos, `Remove` só religa dois vizinhos.
```

```notes
4 = "Uma struct `bool`, `int64`, `bool` ocupa 24 bytes; com o `int64` primeiro, 16."
```

```panel
kind = "table"
title = "Por int64 guardado"
caption = "Medido com 1 milhão de valores a partir de 1000."
header = ["", "[]int64", "container/list"]
rows = [
  ["memória", "8 B", "~56 B (nó 48 + valor 8)"],
  ["objetos", "um bloco só", "dois por item"],
  ["ler a posição i", "O(1)", "O(n)"],
  ["inserir no meio", "O(n), cópia em bloco", "O(n) para chegar"],
]
```

## incidente-heap.log

{{quiz:c4-incident-4}}

## ciclo.md

```md
# Onde o ciclo começa
- `a`: do começo até o início do ciclo. `b`: do início até o encontro. `c`: do encontro de volta ao início.
- No encontro, a lenta andou `a + b`; a rápida, o dobro: `2(a + b)`.
- A diferença, `a + b`, são voltas inteiras: `a + b = k(b + c)`, então `a = c + (k − 1)` voltas.
- Volto um ponteiro ao começo e ando os dois de 1 em 1: depois de `a` passos, os dois estão no início do ciclo.
```

```notes
5 = "Quem ficou no encontro anda c mais voltas inteiras: chega ao mesmo nó de quem saiu do começo."
```

```panel
kind = "flow"
title = "Os três trechos"
steps = [
  "começo",
  "a passos",
  "b passos",
  "c passos",
]
```

# Mais fundo: o preço de cada passo e onde o ciclo começa {track=js-ts}

- Inserir no meio é O(n) nos dois: splice move as gavetas depois do ponto; a lista encadeada anda nó a nó, com provável falta de cache a cada salto.
- No Node 26 de 64 bits, um nó com dois campos ocupa 40 bytes; uma gaveta de array, 8.
- Depois do encontro de Floyd, volto um ponteiro para o início e ando os dois de 1 em 1: eles se encontram no começo do ciclo.

## ideia.md

```md
# O preço de cada passo
- Big O conta passos, não o preço de cada passo.
- Inserir no meio é O(n) nos dois.
- `splice` desloca gavetas que ficam lado a lado, trabalho que a CPU faz rápido.
- A lista encadeada anda nó a nó, e cada salto pode ser um **cache miss**: uma ida à memória principal.
- JavaScript não traz lista encadeada: cada nó é um objeto seu, com um cabeçalho antes dos campos.
- Mais objetos, mais trabalho para o **coletor de lixo**.
```

```panel
kind = "table"
title = "Por item guardado"
caption = "O valor em si não entra na conta. Node 26, 64 bits."
header = ["", "array", "nós encadeados"]
rows = [
  ["memória", "8 B (gaveta)", "40 B (nó com dois campos)"],
  ["extra", "gavetas sobrando", "1 objeto por item"],
  ["ler a posição i", "O(1)", "O(n)"],
  ["inserir no meio", "O(n), em bloco", "O(n), um salto por nó"],
]
```

## incidente-heap.log

{{quiz:c4-incident-5}}

## ciclo.md

```md
# Onde o ciclo começa
- `a`: do início ao começo do ciclo. `b`: do começo ao encontro. `c`: do encontro de volta ao começo.
- No encontro, o lento andou `a + b`; o rápido, o dobro: `2(a + b)`.
- A diferença, `a + b`, são voltas inteiras: `a + b = k(b + c)`, logo `a = c + (k − 1)` voltas.
- Volto um ponteiro ao início e ando os dois de 1 em 1: após `a` passos, os dois estão no começo do ciclo.
```

```notes
5 = "Quem ficou no encontro anda c e mais voltas inteiras: chega ao mesmo nó que quem saiu do início."
```

```panel
kind = "flow"
title = "Os três trechos"
steps = [
  "início",
  "a passos",
  "b passos",
  "c passos",
]
```

# Mais fundo: o preço de cada passo e onde o ciclo começa {track=kotlin}

- Inserir no meio é O(n) nas duas: o ArrayList copia em bloco com System.arraycopy; a java.util.LinkedList anda nó a nó, com um cache miss por salto.
- Por item, o ArrayList guarda uma referência de ~4 bytes; a LinkedList, um nó de ~24 bytes, um objeto a mais para o GC.
- Depois do encontro de Floyd, volto um ponteiro ao início e ando os dois de 1 em 1: eles se encontram no começo do ciclo.

## ideia.md

```md
# O preço de cada passo
- Big O conta passos, não o preço de cada passo.
- Inserir no meio pelo índice é O(n) nas duas listas.
- O ArrayList empurra com `System.arraycopy`: cópia em bloco, que a CPU faz muito rápido.
- A LinkedList anda nó a nó, e cada salto pode ser um **cache miss**: ir buscar na memória principal.
- O Kotlin roda na JVM (Java Virtual Machine, Máquina Virtual Java): o `mutableListOf` guarda uma referência por item; a `java.util.LinkedList`, um objeto nó inteiro.
- Mais objetos, mais trabalho para o GC (Garbage Collector, Coletor de Lixo).
```

```notes
6 = "Referência de 4 bytes vale com compressed oops, o padrão em heaps até ~32 GB."
```

```panel
kind = "table"
title = "Por item guardado"
caption = "O item em si (um Long, uma String) custa o mesmo nas duas."
header = ["", "ArrayList", "LinkedList"]
rows = [
  ["memória", "~4 B (referência)", "~24 B (nó: cabeçalho, item, próximo, anterior)"],
  ["a mais", "folga de capacidade", "1 objeto por item para o GC"],
  ["inserir no meio", "O(n), cópia em bloco", "O(n), um salto por nó"],
]
```

## incidente-heap.log

{{quiz:c4-incident-6}}

## ciclo.md

```md
# Onde o ciclo começa
- `a`: do início ao começo do ciclo. `b`: do começo ao encontro. `c`: do encontro de volta ao começo.
- No encontro, o lento andou `a + b`; o rápido, o dobro: `2(a + b)`.
- A diferença, `a + b`, são voltas inteiras: `a + b = k(b + c)`, logo `a = c + (k − 1)` voltas.
- Volto um ponteiro ao início e ando os dois de 1 em 1: após `a` passos, os dois estão no começo do ciclo.
```

```notes
5 = "Quem ficou no encontro anda c e mais voltas inteiras: chega ao mesmo nó que quem saiu do início."
```

```panel
kind = "flow"
title = "Os três trechos"
steps = [
  "início",
  "a passos",
  "b passos",
  "c passos",
]
```

# Mais fundo: o preço de cada passo e onde o ciclo começa {track=c-cpp}

- Inserir no meio é O(n) nas duas: o `vector` move os itens em bloco; a `std::list` anda nó a nó, e cada salto pode ser uma falta de cache.
- Por item, o `vector` guarda só o valor; a `std::list`, um nó com o valor e dois ponteiros, alocado à parte.
- Depois do encontro de Floyd, levo um ponteiro de volta à cabeça e ando os dois de 1 em 1: eles se encontram no início do ciclo.

## ideia.md

```md
# O preço de cada passo
- O Big O conta passos, não o preço de cada um.
- Inserir no meio é O(n) nas duas: o `vector` empurra, a `list` precisa chegar lá.
- Itens simples (inteiros, structs planas) o `vector` move com `memmove`: uma cópia em bloco.
- A `std::list` anda nó a nó, e cada salto pode ser um **cache miss**: uma ida à memória principal.
- Cada `push_back` numa `list` é uma alocação; no `vector`, quase nunca.
```

```panel
kind = "table"
title = "Por item guardado"
caption = "O próprio valor custa o mesmo nas duas."
header = ["", "`std::vector`", "`std::list`"]
rows = [
  ["memória", "o valor", "valor + 2 ponteiros"],
  ["extra", "capacidade sobrando", "1 alocação por item"],
  ["inserir no meio", "O(n), cópia em bloco", "O(n), um salto por nó"],
]
```

## incidente-heap.log

{{quiz:c4-incident-7}}

## ciclo.md

```md
# Onde o ciclo começa
- `a`: da cabeça ao início do ciclo. `b`: do início ao ponto de encontro. `c`: do encontro de volta ao início.
- No encontro, o lento andou `a + b`; o rápido, o dobro: `2(a + b)`.
- A diferença, `a + b`, são voltas inteiras: `a + b = k(b + c)`, então `a = c + (k − 1)` voltas.
- Levo um ponteiro de volta à cabeça e ando os dois de 1 em 1: depois de `a` passos, os dois estão no início do ciclo.
```

```notes
5 = "O que ficou no encontro anda c mais voltas inteiras: chega ao mesmo nó que o que saiu da cabeça."
```

```panel
kind = "flow"
title = "Os três trechos"
steps = [
  "cabeça",
  "a passos",
  "b passos",
  "c passos",
]
```

# Mais fundo: o preço de cada passo e onde o ciclo começa {track=php}

- Inserir no meio é O(n) dos dois jeitos: array_splice monta o array de novo numa passada em bloco; SplDoublyLinkedList anda nó a nó.
- Por item, um array compacto guarda só o valor; um nó ligado guarda também duas setas, e cada nó é uma alocação.
- Uma função que só lê um array o compartilha; a cópia acontece na primeira escrita.
- Depois do encontro de Floyd, volto um ponteiro ao início e ando os dois de 1 em 1: eles se encontram no começo do ciclo.

## ideia.md

```md
# O preço de cada passo
- O Big O conta passos, não o preço de cada passo.
- Inserir no meio é O(n) com `array_splice` e com uma lista ligada.
- O array guarda os valores lado a lado: ler em ordem combina com o cache da CPU.
- Uma lista ligada anda nó a nó, e cada salto pode ser um **cache miss**: uma ida à memória principal.
- **Copy on write**: passar um array a uma função não custa nada até alguém escrever nele.
- Um anel de objetos que apontam uns aos outros não tem ponta solta: o PHP só o libera quando o **coletor de ciclos** roda.
```

```notes
7 = "`gc_collect_cycles` roda o coletor na hora; o PHP também o roda sozinho de vez em quando."
```

```panel
kind = "table"
title = "Por item guardado"
caption = "Tamanhos medidos no PHP 8.5 de 64 bits."
header = ["", "array (lista)", "SplDoublyLinkedList"]
rows = [
  ["memória", "o valor (16 bytes por vaga)", "um nó: valor e duas setas"],
  ["extra", "capacidade de sobra", "uma alocação por item"],
  ["inserir no meio", "O(n), uma passada em bloco", "O(n), um salto por nó"],
]
```

## incidente-heap.log

{{quiz:c4-incident-8}}

## ciclo.md

```md
# Onde o ciclo começa
- `a`: do início até o começo do ciclo. `b`: do começo até o encontro. `c`: do encontro de volta ao começo.
- No encontro, a lenta andou `a + b`; a rápida, o dobro: `2(a + b)`.
- A diferença, `a + b`, é um número inteiro de voltas: `a + b = k(b + c)`, então `a = c + (k − 1)` voltas.
- Volto um ponteiro ao início e ando os dois de 1 em 1: depois de `a` passos, os dois estão no começo do ciclo.
```

```notes
5 = "O que ficou no encontro anda c mais voltas inteiras: chega ao mesmo nó que o que saiu do início."
```

```panel
kind = "flow"
title = "Os três trechos"
steps = [
  "início",
  "a passos",
  "b passos",
  "c passos",
]
```
