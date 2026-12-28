+++
title = "Tabelas hash"
npc = "Alquimista Fiola"
hello = [
  "Mil frascos, e eu acho qualquer um sem procurar.",
  "Minha máquina diz a gaveta pelo nome. Sempre a mesma gaveta.",
]
after = "Armário cheio demais vira caderno bagunçado. Dobre antes."

[techniques.spreading-hash]
name = "Hash que espalha"
desc = "A função hash precisa ser consistente e espalhar bem; se tudo cai na mesma gaveta, a busca vira O(n)."

[techniques.load-factor]
name = "Dobrar e recalcular"
desc = "Passou do fator de carga, dobre as gavetas e recalcule a gaveta de cada item, porque o resto da divisão muda."

[techniques.lru-cache]
name = "Cache LRU"
desc = "Tabela hash mais lista duplamente encadeada: get e put em O(1), e sai quem foi usado há mais tempo."
+++

# A gaveta pela conta

- Tabela hash é um array de gavetas com uma função hash na frente: gaveta = hash(chave) % gavetas.
- Achar não depende de quantos itens existem: O(1) em média, contra O(n) da pesquisa simples e O(log n) da binária.
- A função precisa ser consistente e espalhar bem. Colisão vira uma listinha, conferida com equals.
- Hash não guarda ordem: "o próximo depois de X" pede TreeMap.

## ideia.md

```md
# A máquina que diz a gaveta
- **Função hash**: chave → número → resto da divisão pelo número de gavetas = gaveta.
- **Consistente**: depende só da chave. Nunca de relógio, sorteio ou estado da tabela.
- **Espalha bem**: chaves diferentes caem, de preferência, em gavetas diferentes.
- **Colisão**: duas chaves na mesma gaveta, como duas mochilas no mesmo armário da academia.
- A gaveta guarda uma listinha (**encadeamento**), e a busca confere item a item com `equals`.
- Lista curta, rápido. Tudo numa gaveta, lento como ler o caderno inteiro.
- A gaveta sai de uma conta, então o hash não guarda ordem. Para "a 1ª chave depois de X" ou listar em ordem: `TreeMap`, O(log n), com `ceilingEntry(x)`.
```

```notes
2 = "\"maçã\" na soma das letras dá 18; 18 % 10 = gaveta 8. Toda vez."
```

```panel
kind = "table"
title = "Quanto custa produto 487? (530 itens)"
caption = "Saída do PrecosMercado.java da página. A conta da gaveta não olha os outros itens."
header = ["Busca", "Passos"]
rows = [
  ["pesquisa simples, O(n)", "517"],
  ["pesquisa binária, O(log n)", "9"],
  ["`HashMap`, O(1)", "1 consulta"],
]
```

## Hash.java

```java
public class Hash {
    static int primeiraLetra(String s, int n) {
        return s.charAt(0) % n;
    }

    static int djb2(String s, int n) {
        long h = 5381;
        for (char c : s.toCharArray())
            h = (h * 33 + c) & 0xFFFFFFFFL;
        return (int) (h % n);
    }

    static void encher(String nome, boolean bom) {
        String[] itens = {"abacate", "abacaxi",
            "alface", "alho", "amora", "arroz",
            "azeite", "aveia"};
        int[] gavetas = new int[16];
        for (String s : itens)
            gavetas[bom ? djb2(s, 16)
                        : primeiraLetra(s, 16)]++;
        int maior = 0;
        for (int g : gavetas)
            maior = Math.max(maior, g);
        System.out.println(nome
            + ": maior listinha = " + maior);
    }

    public static void main(String[] args) {
        System.out.println("8 itens em 16 gavetas: "
            + "fator " + 8 / 16.0);
        encher("1ª letra", false);
        encher("djb2    ", true);
    }
}
```

```output
8 itens em 16 gavetas: fator 0.5
1ª letra: maior listinha = 8
djb2    : maior listinha = 1
```

```notes
3 = "Todos começam com \"a\": 97 % 16 = 1. Tudo na gaveta 1."
9 = "Corta em 32 bits, sempre do mesmo jeito: a máquina continua consistente."
```

```rust name=tabela_hash.rs
fn primeira_letra(s: &str, n: usize) -> usize {
    s.as_bytes()[0] as usize % n
}

fn djb2(s: &str, n: usize) -> usize {
    let mut h: u64 = 5381;
    for c in s.bytes() {
        h = (h * 33 + c as u64) & 0xFFFF_FFFF;
    }
    h as usize % n
}

fn encher(nome: &str, bom: bool) {
    let itens = ["abacate", "abacaxi", "alface", "alho",
        "amora", "arroz", "azeite", "aveia"];
    let mut gavetas = [0; 16];
    for s in itens {
        let gaveta = if bom { djb2(s, 16) } else { primeira_letra(s, 16) };
        gavetas[gaveta] += 1;
    }
    let maior = gavetas.iter().max().unwrap();
    println!("{nome}: maior listinha = {maior}");
}

fn main() {
    println!("8 itens em 16 gavetas: fator {}", 8.0 / 16.0);
    encher("1a letra", false);
    encher("djb2    ", true);
}
```

```output
8 itens em 16 gavetas: fator 0.5
1a letra: maior listinha = 8
djb2    : maior listinha = 1
```

```notes
2 = "Todos começam com \"a\": 97 % 16 = 1. Tudo na gaveta 1."
8 = "Corta em 32 bits, sempre do mesmo jeito: a máquina continua consistente."
```

```python name=tabela_hash.py
def primeira_letra(s, n):
    return ord(s[0]) % n


def djb2(s, n):
    h = 5381
    for c in s:
        h = (h * 33 + ord(c)) & 0xFFFFFFFF
    return h % n


def encher(nome, bom):
    itens = ["abacate", "abacaxi", "alface", "alho", "amora", "arroz", "azeite", "aveia"]
    gavetas = [0] * 16
    for s in itens:
        gavetas[djb2(s, 16) if bom else primeira_letra(s, 16)] += 1
    print(f"{nome}: maior listinha = {max(gavetas)}")


print(f"8 itens em 16 gavetas: fator {8 / 16}")
encher("1ª letra", False)
encher("djb2    ", True)
```

```output
8 itens em 16 gavetas: fator 0.5
1ª letra: maior listinha = 8
djb2    : maior listinha = 1
```

```notes
2 = "Todos começam com 'a': 97 % 16 = 1. Tudo na gaveta 1."
8 = "Corta em 32 bits, sempre do mesmo jeito: a máquina continua consistente."
```

```go name=tabela_hash.go
package main

import (
	"fmt"
	"slices"
)

func primeiraLetra(s string, n int) int {
	return int(s[0]) % n
}

func djb2(s string, n int) int {
	var h uint32 = 5381
	for i := range len(s) {
		h = h*33 + uint32(s[i])
	}
	return int(h % uint32(n))
}

func encher(nome string, gaveta func(string, int) int) {
	itens := []string{"abacate", "abacaxi", "alface", "alho",
		"amora", "arroz", "azeite", "aveia"}
	var gavetas [16]int
	for _, s := range itens {
		gavetas[gaveta(s, len(gavetas))]++
	}
	fmt.Printf("%s: maior listinha = %d\n", nome, slices.Max(gavetas[:]))
}

func main() {
	fmt.Println("8 itens em 16 gavetas: fator", 8.0/16.0)
	encher("1a letra", primeiraLetra)
	encher("djb2    ", djb2)
}
```

```output
8 itens em 16 gavetas: fator 0.5
1a letra: maior listinha = 8
djb2    : maior listinha = 1
```

```notes
9 = "Todos começam com \"a\": 97 % 16 = 1. Tudo na gaveta 1."
15 = "O uint32 dá a volta em 32 bits, sempre do mesmo jeito: a máquina continua consistente."
27 = "slots[:] vê o array como slice. A maior listinha é o máximo que uma busca percorre."
```

```typescript name=tabela-hash.ts
type Hash = (chave: string, gavetas: number) => number;

const primeiraLetra: Hash = (chave, gavetas) => chave.charCodeAt(0) % gavetas;

const djb2: Hash = (chave, gavetas) => {
  let h = 5381;
  for (const c of chave) h = (h * 33 + c.charCodeAt(0)) >>> 0;
  return h % gavetas;
};

const itens = ["abacate", "abacaxi", "alface", "alho",
  "amora", "arroz", "azeite", "aveia"];

function encher(nome: string, hash: Hash): void {
  const gavetas = new Array<number>(16).fill(0);
  for (const item of itens) gavetas[hash(item, gavetas.length)] += 1;
  console.log(`${nome}: maior listinha = ${Math.max(...gavetas)}`);
}

console.log(`8 itens em 16 gavetas: fator ${itens.length / 16}`);
encher("1a letra", primeiraLetra);
encher("djb2    ", djb2);
```

```output
8 itens em 16 gavetas: fator 0.5
1a letra: maior listinha = 8
djb2    : maior listinha = 1
```

```notes
3 = "Todos começam com \"a\": 97 % 16 = 1. Tudo na gaveta 1."
7 = "`>>> 0` corta em 32 bits, sempre do mesmo jeito: a máquina segue consistente."
```

```kotlin name=tabela_hash.kt
fun primeiraLetra(s: String, n: Int) = s[0].code % n

fun djb2(s: String, n: Int): Int {
    var h = 5381L
    for (c in s) h = (h * 33 + c.code) and 0xFFFFFFFFL
    return (h % n).toInt()
}

fun encher(nome: String, hash: (String, Int) -> Int) {
    val itens = listOf("abacate", "abacaxi", "alface",
        "alho", "amora", "arroz",
        "azeite", "aveia")
    val gavetas = IntArray(16)
    for (item in itens) gavetas[hash(item, gavetas.size)]++
    println("$nome: maior listinha = ${gavetas.max()}")
}

fun main() {
    println("8 itens em 16 gavetas: fator ${8 / 16.0}")
    encher("1ª letra", ::primeiraLetra)
    encher("djb2    ", ::djb2)
}
```

```output
8 itens em 16 gavetas: fator 0.5
1ª letra: maior listinha = 8
djb2    : maior listinha = 1
```

```notes
1 = "Todos começam com \"a\": 97 % 16 = 1. Tudo na gaveta 1."
5 = "Corta em 32 bits, sempre do mesmo jeito: a máquina continua consistente."
```

```php name=tabela_hash.php
<?php

declare(strict_types=1);

function primeiraLetra(string $s, int $n): int
{
    return ord($s[0]) % $n;
}

function djb2(string $s, int $n): int
{
    $h = 5381;
    foreach (str_split($s) as $c) {
        $h = ($h * 33 + ord($c)) & 0xFFFFFFFF;
    }
    return $h % $n;
}

function encher(string $nome, callable $hash): void
{
    $itens = ["abacate", "abacaxi", "alface", "alho", "ameixa",
        "amora", "arroz", "azeite"];
    $gavetas = array_fill(0, 16, 0);
    foreach ($itens as $item) {
        $gavetas[$hash($item, 16)]++;
    }
    echo $nome, ": maior lista = ", max($gavetas), "\n";
}

echo "8 itens em 16 gavetas: fator ", 8 / 16, "\n";
encher("1a letra  ", primeiraLetra(...));
encher("djb2      ", djb2(...));
```

```output
8 itens em 16 gavetas: fator 0.5
1a letra  : maior lista = 8
djb2      : maior lista = 1
```

```notes
7 = "Todos começam com \"a\": 97 % 16 = 1. Tudo na gaveta 1."
14 = "Corta em 32 bits, sempre do mesmo jeito. O array do PHP faz essa conta por dentro e guarda a ordem de inserção, não a das chaves."
```

```cpp name=tabela_hash.cpp
#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>
#include <print>
#include <string_view>

std::size_t primeira_letra(std::string_view s, std::size_t n) {
    return static_cast<unsigned char>(s[0]) % n;
}

std::size_t djb2(std::string_view s, std::size_t n) {
    std::uint32_t h = 5381;
    for (unsigned char c : s) {
        h = h * 33 + c;
    }
    return h % n;
}

void encher(std::string_view nome, bool bom) {
    constexpr std::array<std::string_view, 8> itens = {
        "abacate", "abacaxi", "alface", "alho", "amora", "arroz", "azeite", "aveia",
    };
    std::array<int, 16> gavetas{};
    for (std::string_view s : itens) {
        ++gavetas[bom ? djb2(s, 16) : primeira_letra(s, 16)];
    }
    int maior = std::ranges::max(gavetas);
    std::println("{}: maior listinha = {}", nome, maior);
}

int main() {
    std::println("8 itens em 16 gavetas: fator {}", 8 / 16.0);
    encher("1a letra", false);
    encher("djb2    ", true);
}
```

```output
8 itens em 16 gavetas: fator 0.5
1a letra: maior listinha = 8
djb2    : maior listinha = 1
```

```notes
9 = "Todos começam com 'a' (97): tudo cai na gaveta 1."
17 = "`% n` transforma o número de 32 bits numa gaveta."
```

```panel
kind = "list"
title = "Máquinas que não servem"
items = [
  "Sempre 1: consistente, mas tudo colide.",
  "Sorteio: inconsistente, nunca mais acha.",
  "\"Próxima gaveta vazia\": depende do armário, não da chave.",
  "Nº de letras: \"maçã\" e \"pera\" colidem.",
]
```

# Cheio demais: dobrar e recalcular

- Fator de carga = itens ÷ gavetas. O HashMap começa com 16 gavetas e dobra ao passar de 12 (16 × 0,75).
- Ao dobrar, todo item é recalculado, porque o resto da divisão muda.
- Redimensionar é O(n), mas dobrar deixa isso raro: cada inserção é O(1) amortizado.
- O(1) é caso médio. Tudo numa gaveta dá O(n), ou O(log n) com a gaveta em árvore do Java 8.

## ideia.md

```md
# Cheio demais: dobre e recalcule
- **Fator de carga** = itens ÷ gavetas. Muita tabela didática dobra em 0,7; o `HashMap`, em **0,75**.
- Padrão: 16 gavetas. O 13º item passa de 16 × 0,75 = 12, e a tabela dobra para 32.
- Ao dobrar, **todo item é recalculado**: o resto da divisão muda com o novo total.
- Custa O(n), mas fica raro: n + n/2 + n/4... < 2n. Cada inserção sai **O(1) amortizado**, como no `ArrayList`.
- O(1) é **caso médio**: hash que espalha e carga limitada. Tudo numa gaveta: **O(n)**.
- `new HashMap<>(1000)` é capacidade, não itens. Para n itens sem redimensionar: `HashMap.newHashMap(n)` (Java 19+).
```

```notes
2 = "Por que não 1,0? Quase cheio, cada item novo quase sempre cai em gaveta ocupada. 0,75 troca memória (gavetas vazias) por tempo."
4 = "Dobrar não salva hash ruim: se tudo tem a mesma 1ª letra, cai tudo junto de novo."
6 = "Java 8+: gaveta com mais de 8 itens, numa tabela de 64+, vira árvore rubro-negra. Aquela gaveta cai para O(log n)."
```

```panel
kind = "table"
title = "Antes e depois de dobrar (djb2)"
caption = "TabelaHashSimples da página: 6 ÷ 8 = 0,75 passou de 0,7. Alguns ficam, outros mudam: só a conta diz quem."
header = ["Item", "8 gavetas", "16 gavetas"]
rows = [
  ["leite", "0", "8"],
  ["ovos", "4", "12"],
  ["maçã", "5", "13"],
  ["banana", "6", "6"],
  ["abacate", "6", "6"],
  ["pão", "7", "7"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Cheio demais: crescer e recalcular {track=rust}

- Fator de carga: o HashMap enche cerca de 7/8 antes de crescer; capacity() diz quantos itens cabem.
- Crescer dobra as gavetas e refaz o hash de todo item. É O(n), mas raro: insert sai O(1) amortizado.
- with_capacity(n) e reserve(n) evitam isso. O(1) é o caso médio: a std não tem gaveta em árvore: chaves colidindo vão a O(n), e o hasher padrão é o SipHash.

## ideia.md

```md
# Cheio demais: cresça e recalcule
- **Fator de carga**: o `HashMap` enche cerca de **7/8** antes de crescer. `capacity()` é quantos itens cabem.
- Começa em 0, depois dobra: 3, 7, 14, 28, 56... O 15º item passa de 14.
- Dobrar **refaz o hash de todo item**: a gaveta sai do hash e do novo tamanho.
- O(n), mas raro: cada insert sai **O(1) amortizado**, como no `Vec`.
- `with_capacity(n)` conta **itens**, não gavetas; `reserve(n)` faz isso num mapa que já existe.
- O(1) é o **caso médio**. Sem gaveta em árvore: tudo numa gaveta é **O(n)**, daí o SipHash.
```

```notes
2 = "Por que não 1,0? Quase cheio, item novo quase sempre cai em gaveta ocupada. 7/8 troca memória por tempo."
3 = "A std só promete \"pelo menos n itens\": os números de hoje podem mudar."
7 = "O SipHash tem chaves aleatórias por mapa: mais lento que uma multiplicação simples, mas ninguém mira colisões nele."
```

## capacidade.rs

```rust
use std::collections::HashMap;
use std::hash::{BuildHasher, DefaultHasher};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

static CHAMADAS: AtomicUsize = AtomicUsize::new(0);

// conta quantas vezes o mapa pede um hash
#[derive(Default)]
struct Contando;

impl BuildHasher for Contando {
    type Hasher = DefaultHasher;
    fn build_hasher(&self) -> DefaultHasher {
        CHAMADAS.fetch_add(1, Relaxed);
        DefaultHasher::new()
    }
}

fn carregar(mut mapa: HashMap<u32, u32, Contando>, n: u32) {
    CHAMADAS.store(0, Relaxed);
    let mut caps = vec![mapa.capacity()];
    for i in 0..n {
        mapa.insert(i, i);
        if mapa.capacity() != *caps.last().unwrap() {
            caps.push(mapa.capacity());
        }
    }
    println!("capacidade: {caps:?}");
    println!("{n} inserts, {} chamadas de hash", CHAMADAS.load(Relaxed));
}

fn main() {
    println!("-- HashMap::default()");
    carregar(HashMap::default(), 100);
    println!("-- with_capacity(100)");
    carregar(HashMap::with_capacity_and_hasher(100, Contando), 100);
}
```

```output
-- HashMap::default()
capacidade: [0, 3, 7, 14, 28, 56, 112]
100 inserts, 208 chamadas de hash
-- with_capacity(100)
capacidade: [112]
100 inserts, 100 chamadas de hash
```

```notes
15 = "DefaultHasher::new() tem chaves fixas, então toda execução sai igual. HashMap::new() sorteia chaves para cada mapa."
29 = "208 = 100 inserts + 108 hashes refeitos pelos cinco redimensionamentos (3 + 7 + 14 + 28 + 56)."
36 = "A capacidade é em itens: a tabela nasce com espaço para 112 e nunca redimensiona."
```

## armadilha.rs

{{quiz:c2-trap-2}}

# Cheio demais: o dict cresce sozinho {track=python}

- O dict do CPython usa endereçamento aberto: numa colisão, ele procura outra posição da mesma tabela, sem lista por gaveta.
- A tabela deixa no máximo 2/3 das posições ocupadas. Passou disso, cresce e recoloca todos os itens, usando o hash já guardado. Cada inserção continua O(1) amortizado.
- Não existe argumento de capacidade. O(1) é a média: chaves que colidem deixam a busca O(n).
- O hash de `str` e `bytes` muda a cada processo (SipHash, com semente sorteada); um `int` pequeno é o próprio hash.

## ideia.md

```md
# Cheio demais: a tabela cresce
- A tabela do dict tem um número de posições que é potência de 2.
- Começa pequena: com 8 posições, cabem **5** itens.
- O 6º item faz a tabela crescer, e **todos** são recolocados: a posição depende do tamanho.
- O hash de cada chave fica **guardado** junto do item, e o CPython o reaproveita.
- Caro quando acontece, raro: cada inserção sai **O(1) amortizado**.
- O(1) é o **caso médio**: não há árvore por gaveta, como no Java.
```

```notes
2 = "2/3 de 8, arredondado para baixo. Trocar memória por buscas curtas."
6 = "Quem escolhe as chaves para colidir força o caso O(n)."
```

## capacidade.py

```python
import sys


class Chave:
    chamadas = 0

    def __init__(self, n):
        self.n = n

    def __eq__(self, other):
        return self.n == other.n

    def __hash__(self):
        Chave.chamadas += 1
        return hash(self.n)


tabela, tamanho, cresceu = {}, sys.getsizeof({}), []
for n in range(100):
    tabela[Chave(n)] = n
    if sys.getsizeof(tabela) != tamanho:
        tamanho = sys.getsizeof(tabela)
        cresceu.append(len(tabela))
print(f"dict cresceu no item: {cresceu}")
print(f"100 inserções, {Chave.chamadas} chamadas de hash")
```

```output
dict cresceu no item: [1, 6, 11, 22, 43, 86]
100 inserções, 100 chamadas de hash
```

```notes
14 = "Conta cada chamada de hash feita pelo dict."
21 = "O tamanho em bytes só muda quando a tabela é trocada."
25 = "Crescer não chama `__hash__` de novo: o valor ficou guardado."
```

## armadilha.py

{{quiz:c2-trap-3}}

# Cheio demais: crescer e refazer o hash {track=go}

- Um map do Go cresce quando uma tabela passa de 7/8 das gavetas ocupadas; a capacidade não aparece.
- Crescer refaz o hash de todo item da tabela. Passou de 1024 gavetas, ela se divide em duas: insert O(1) amortizado.
- make(map[K]V, n) reserva espaço. O(1) é o caso médio: todas as chaves no mesmo lugar dá O(n).

## ideia.md

```md
# Cheio demais: cresça e refaça o hash
- Um **map** guarda as entradas em **grupos** de 8 gavetas; o hash diz onde olhar primeiro.
- **Fator de carga** = itens ÷ gavetas. Uma tabela do Go cresce quando passa de **7/8**.
- Até 1024 gavetas, a tabela dobra e **refaz o hash de todo item**. Depois disso, divide-se em duas.
- Custa O(n) para uma tabela, mas é raro: **O(1) amortizado**, como no `append`.
- `make(map[string]int, n)` recebe uma **dica** contada em itens, não em gavetas.
- O(1) é o **caso médio**: se toda chave cai no mesmo lugar, a busca é **O(n)**.
- Os itens mudam de lugar ao crescer, por isso `&m[k]` não compila.
```

```notes
3 = "Por que não 1,0? Quase cheio, a busca confere muitos grupos. 7/8 troca memória por tempo."
4 = "Dividir limita o trabalho de um insert: o map inteiro nunca é refeito de uma vez."
```

## crescimento.go

```go
package main

import (
	"fmt"
	"testing"
)

// guardado para o mapa morar de fato no heap
var ultimo map[int]int

// alocacoes no heap para por n entradas num mapa com esta dica
func alocacoes(dica, n int) float64 {
	return testing.AllocsPerRun(20, func() {
		m := make(map[int]int, dica)
		for i := range n {
			m[i] = i
		}
		ultimo = m
	})
}

func main() {
	for _, n := range []int{100, 500} {
		fmt.Printf("%d entradas: sem dica %v, com dica %v\n",
			n, alocacoes(0, n), alocacoes(n, n))
	}
}
```

```output
100 entradas: sem dica 11, com dica 4
500 entradas: sem dica 17, com dica 4
```

```notes
14 = "O mesmo laço nas duas vezes: só a dica muda."
13 = "Faz a média das alocações no heap por execução, mesmo fora de um teste."
25 = "Sem a dica, cada crescimento aloca uma tabela nova e refaz o hash do que já estava lá."
```

## armadilha.go

{{quiz:c2-trap-4}}

# Um Map cresce sozinho {track=js-ts}

- `Map` e `Set` não têm ajuste de capacidade: crescem sozinhos.
- No motor do Node, o V8, uma tabela cheia é refeita com o dobro de espaço, então inserir é O(1) amortizado.
- A ordem de inserção sobrevive a cada crescimento.
- A linguagem só promete busca mais rápida que ler tudo, em média; numa tabela sua, é você quem recalcula as gavetas.

## ideia.md

```md
# Um Map cresce sozinho
- O **V8** começa um `Map` com espaço para 4 entradas, em gavetas com uma listinha cada.
- O **fator de carga** aqui é entradas ÷ gavetas, e o V8 deixa chegar a **2**.
- Quando enche, o V8 monta uma tabela **com o dobro** e coloca cada entrada de novo.
- Isso custa O(n), mas é raro: cada `set` sai **O(1) amortizado**.
- Não há o que reservar: o construtor recebe entradas, não um tamanho.
- O **ECMAScript** pede acesso sublinear em média. O(1) é o que o V8 entrega, também em média.
```

```notes
3 = "Por que não encher cada gaveta só uma vez? Listinhas curtas saem barato, e menos gavetas economizam memória."
4 = "Dobrar é o que torna raro o passo caro."
```

## crescimento.ts

```typescript
const tamanho = JSON.parse("1000");
try {
  new Map<string, number>(tamanho);
} catch (erro) {
  console.log((erro as Error).name);
}
console.log(Object.keys(Object.getOwnPropertyDescriptors(Map.prototype))
  .filter((nome) => /capacity|reserve|resize/.test(nome)));

const senhas = new Map<string, number>();
for (let n = 0; n < 100_000; n++) senhas.set(`senha-${n}`, n);
console.log(senhas.size, senhas.get("senha-0"));
console.log([...senhas.keys()].slice(0, 3));
```

```output
TypeError
[]
100000 0
[ 'senha-0', 'senha-1', 'senha-2' ]
```

```notes
3 = "Um número não é uma lista de entradas: não é um tamanho."
8 = "`Map.prototype` não tem nada para reservar ou redimensionar."
13 = "Depois de vários crescimentos, as primeiras chaves seguem primeiro."
```

## armadilha.ts

{{quiz:c2-trap-5}}

# Cheio demais: o mapa cresce sozinho {track=kotlin}

- `hashMapOf` e `HashMap()` começam com 16 gavetas e dobram quando passam de 12 entradas (16 × 0,75).
- Ao dobrar, cada entrada é reposicionada, então a ordem em que um HashMap é percorrido pode mudar. `mutableMapOf` cria um LinkedHashMap, que mantém a ordem de inserção.
- Redimensionar é O(n), mas dobrar torna isso raro: cada inserção é O(1) amortizado.
- O(1) é o caso médio. Tudo numa gaveta dá O(n), ou O(log n) com a gaveta em árvore da JVM.

## ideia.md

```md
# O mapa cresce sozinho
- **Fator de carga** = entradas ÷ gavetas. O `HashMap` da JVM dobra quando passa de **0,75**: partindo de 16 gavetas, na 13ª entrada.
- Ao dobrar, cada entrada ganha sua gaveta na tabela nova: a ordem de iteração do `HashMap` pode mudar.
- `mutableMapOf` devolve um `LinkedHashMap`: ele lembra a ordem de inserção em qualquer redimensionamento.
- Redimensionar custa O(n), mas é raro: n + n/2 + n/4... < 2n, então cada inserção sai **O(1) amortizado**.
- `HashMap<K, V>(n)` pede uma tabela de n gavetas, arredondada para uma potência de dois. O limite de 0,75 continua valendo sobre ela.
- O(1) é o **caso médio**: um hash que espalha e uma carga limitada.
```

```notes
2 = "Por que não encher antes? Quase cheia, cada entrada nova cai quase sempre em gaveta ocupada."
4 = "Duas tabelas com os mesmos dados: uma lembra quem chegou primeiro, a outra não."
```

## capacidade.kt

```kotlin
fun main() {
    val pedidos = HashMap<Int, String>()
    pedidos[17] = "pizza"
    pedidos[2] = "sushi"
    for (id in 3..12) pedidos[id] = "sopa"
    println("${pedidos.size} itens: ${pedidos.keys}")
    pedidos[13] = "bolo"
    println("${pedidos.size} itens: ${pedidos.keys}")
}
```

```output
12 itens: [17, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]
13 itens: [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 17]
```

```notes
5 = "12 entradas: ainda 16 gavetas, e o 17 fica na gaveta 1 (17 % 16)."
7 = "A 13ª entrada passa de 12: a tabela vai a 32 gavetas, e o 17 muda para a gaveta 17."
```

## armadilha.kt

{{quiz:c2-trap-6}}

# Cheio demais: o array dobra sozinho {track=php}

- O array do PHP é uma tabela hash: o tamanho é potência de 2, no mínimo 8, e dobra quando enche.
- Dobrar refaz o índice das gavetas, porque o número de gavetas mudou.
- Custa O(n), raramente: cada inserção é O(1) amortizado.
- O(1) é o caso médio: chaves que colidem todas formam uma cadeia só, O(n). O PHP nunca vira árvore numa cadeia.

## ideia.md

```md
# O array se redimensiona
- **Capacidade**: 8, 16, 32, 64... Dobra quando uma chave nova não cabe.
- Dobrar refaz o índice: **gaveta = hash e tamanho**.
- Chave **int** é o próprio hash; o hash de uma string é uma conta sobre os bytes.
```

```panel
kind = "table"
title = "Espaço no array"
header = ["Chaves", "Capacidade"]
rows = [
  ["1 a 8", "8"],
  ["9 a 16", "16"],
  ["17 a 32", "32"],
]
```

## capacidade.php

```php
<?php

declare(strict_types=1);

$mapa = [];
$mapa["k0"] = 0;
$antes = memory_get_usage();
for ($i = 2; $i <= 40; $i++) {
    $chave = "k$i"; // criadas antes de medir
    $valor = $i;
    $mapa[$chave] = $valor;
    $agora = memory_get_usage();
    if ($agora - $antes > 200) {
        echo "item $i: a tabela dobrou\n";
    }
    unset($chave);
    $antes = memory_get_usage();
}
```

```output
item 9: a tabela dobrou
item 17: a tabela dobrou
item 33: a tabela dobrou
```

```notes
12 = "Um salto de memória é a tabela nova, maior."
```

## armadilha.php

{{quiz:c2-trap-7}}

# Cheia demais: mais gavetas, lugares novos {track=c-cpp}

- `std::unordered_map` encadeia os itens em gavetas. Passou de `max_load_factor()` itens por gaveta (1.0 por padrão), faz rehash: mais gavetas, todos os itens redistribuídos.
- Um rehash invalida iteradores, mas referências e ponteiros para os elementos continuam válidos.
- É O(n), mas raro: cada inserção é O(1) amortizado. `reserve(n)` prepara lugar para n itens.
- O(1) é o caso médio: chaves que colidem levam a O(n).

## ideia.md

```md
# Cheia demais: mais gavetas
- **Fator de carga**: itens / gavetas; o `load_factor()` responde.
- Passou de **`max_load_factor()`**, a tabela faz **rehash**: todo item ganha a gaveta de novo.
- Um rehash invalida **iteradores**; referências continuam válidas: cada item mora no seu nó.
- O(n), mas raro: cada inserção é **O(1) amortizado**.
- `reserve(n)` conta **itens**; `rehash(n)` conta **gavetas**.
- O(1) é o **caso médio**: tudo numa gaveta só é **O(n)**.
```

## capacidade.cpp

```cpp
#include <cstddef>
#include <print>
#include <string>
#include <unordered_map>

int main() {
    std::unordered_map<std::string, int> estoque;
    std::println("fator maximo: {}", estoque.max_load_factor());

    std::size_t gavetas = estoque.bucket_count();
    for (int i = 1; i <= 30; ++i) {
        estoque.emplace("item-" + std::to_string(i), i);
        if (estoque.bucket_count() != gavetas) {
            gavetas = estoque.bucket_count();
            std::println("{:2} itens -> {:2} gavetas", estoque.size(), gavetas);
        }
    }

    const int& primeiro = estoque.at("item-1");
    estoque.reserve(100);
    std::println("depois de reserve(100): {} gavetas", estoque.bucket_count());
    std::println("continua no lugar: {}", &primeiro == &estoque.at("item-1"));
}
```

```output
fator maximo: 1
 1 itens ->  2 gavetas
 3 itens ->  5 gavetas
 6 itens -> 11 gavetas
12 itens -> 23 gavetas
24 itens -> 47 gavetas
depois de reserve(100): 101 gavetas
continua no lugar: true
```

```notes
8 = "O limite padrão é 1 item por gaveta (`max_load_factor()`)."
13 = "Imprime só quando o `bucket_count()` muda."
20 = "O `reserve` pede lugar para 100 itens."
```

## armadilha.cpp

{{quiz:c2-trap-8}}

# hashCode escolhe a gaveta, equals decide

- hashCode() escolhe a gaveta; equals() decide qual item da listinha é o certo.
- Iguais por equals precisam ter o mesmo hashCode. O inverso não vale: hash igual é só colisão.
- Chave de mapa é record ou classe imutável: mudar um campo do hashCode depois do put "some" com o item.

## ideia.md

```md
# Duas peças: hashCode e equals
- `hashCode()` escolhe a gaveta. `equals()` decide qual item da listinha é o certo.
- **Contrato**: iguais por `equals` têm o mesmo `hashCode`. O inverso não vale: hash igual é só colisão.
- Sem `hashCode`, vale o de **identidade**: cada `new` cai numa gaveta, e `get` e `contains` falham.
- Mudar um campo do `hashCode` depois do `put` deixa o item na gaveta antiga: ele "some" e segue ocupando memória.
- Chave de mapa: **record** ou classe imutável.
```

```notes
3 = "Errar o sentido é o erro clássico de entrevista: hash igual não obriga equals igual."
```

```panel
kind = "flow"
title = "O que o get faz"
steps = [
  "`get(chave)`",
  "`hashCode()`",
  "`equals`",
  "valor ou `null`",
]
```

## Contrato.java

```java
import java.util.*;

public class Contrato {
    static class CpfSemHash {
        final String n;
        CpfSemHash(String n) { this.n = n; }
        public boolean equals(Object o) {
            return o instanceof CpfSemHash c
                && c.n.equals(n);
        }
    }

    record Cpf(String n) {}

    public static void main(String[] a) {
        var s1 = new HashSet<CpfSemHash>();
        s1.add(new CpfSemHash("123"));
        System.out.println("sem hashCode: "
            + s1.contains(new CpfSemHash("123")));

        var s2 = new HashSet<Cpf>();
        s2.add(new Cpf("123"));
        System.out.println("record: "
            + s2.contains(new Cpf("123")));

        var k = new ArrayList<>(List.of("a"));
        Map<List<String>, Integer> map =
            new HashMap<>();
        map.put(k, 1);
        k.add("b");
        System.out.println("chave mudou: "
            + map.get(k)
            + " (size " + map.size() + ")");
    }
}
```

```output
sem hashCode: false
record: true
chave mudou: null (size 1)
```

```notes
13 = "O record gera equals e hashCode a partir dos componentes: mesmo n, mesma gaveta."
19 = "Sem hashCode, vale o de identidade: os dois new caem em gavetas diferentes, e o equals nem roda."
30 = "O hash da lista mudou, mas o item ficou na gaveta do hash antigo."
```

## incidente-cache.log

{{quiz:c3-incident-1}}

# Hash escolhe a gaveta, Eq decide {track=rust}

- `Hash` escolhe a gaveta; `Eq` decide o item certo do grupo.
- Se k1 == k2, então hash(k1) == hash(k2); o inverso é só colisão.
- O derive mantém isso por construção; PartialEq e Hash escritos à mão sobre campos diferentes quebram.

## ideia.md

```md
# Duas peças: Hash e Eq
- `Hash` escolhe a gaveta. `Eq` decide qual item do grupo é o certo.
- **Contrato**: se `k1 == k2`, então `hash(k1) == hash(k2)`. O inverso não vale: hash igual é só colisão.
- Sem identidade de reserva: sem `Hash`, o tipo não é chave, e o compilador recusa.
- `#[derive(Hash, PartialEq, Eq)]` usa os mesmos campos: o contrato vale por construção.
- À mão, sobre campos diferentes, quebra: a busca falha. O Clippy nega um `Hash` derivado ao lado de um `PartialEq` escrito à mão.
- O mapa é dono da chave: não há `&mut` para mudar. Um `Cell` dentro pode: o item fica na gaveta antiga e "some".
```

```notes
3 = "Errar o sentido é o erro clássico de entrevista: hash igual não obriga `==`."
```

## contrato.rs

```rust
use std::cell::Cell;
use std::collections::HashSet;
use std::hash::{BuildHasherDefault, DefaultHasher, Hash, Hasher};

// chaves fixas, para toda execucao dar a mesma saida
type Conjunto<T> = HashSet<T, BuildHasherDefault<DefaultHasher>>;

#[derive(Hash, PartialEq, Eq)]
struct Cpf(String);

// igual sem olhar maiuscula, mas o hash usa o texto cru
struct Nome(String);

impl PartialEq for Nome {
    fn eq(&self, outro: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&outro.0)
    }
}

impl Eq for Nome {}

impl Hash for Nome {
    fn hash<H: Hasher>(&self, estado: &mut H) {
        self.0.hash(estado);
    }
}

// uma chave que pode mudar depois do insert
#[derive(PartialEq, Eq)]
struct Chave(Cell<u32>);

impl Hash for Chave {
    fn hash<H: Hasher>(&self, estado: &mut H) {
        self.0.get().hash(estado);
    }
}

fn main() {
    let mut c1: Conjunto<Cpf> = Conjunto::default();
    c1.insert(Cpf("123".into()));
    println!("derive: {}", c1.contains(&Cpf("123".into())));

    let mut c2: Conjunto<Nome> = Conjunto::default();
    c2.insert(Nome("Ana".into()));
    let q = Nome("ana".into());
    println!("igual: {}, achou: {}", q == Nome("Ana".into()), c2.contains(&q));

    let mut c3: Conjunto<Chave> = Conjunto::default();
    c3.insert(Chave(Cell::new(1)));
    let k = c3.iter().next().unwrap();
    k.0.set(2);
    println!("chave mudou: {} (len {})", c3.contains(k), c3.len());
}
```

```output
derive: true
igual: true, achou: false
chave mudou: false (len 1)
```

```notes
8 = "CPF é o documento de identificação fiscal brasileiro. O derive gera Hash e Eq a partir do mesmo campo: mesmo texto, mesma gaveta."
24 = "Igual sem olhar maiúscula, mas o hash lê o texto cru: \"Ana\" e \"ana\" são iguais e caem em gavetas diferentes. A correção: hash de to_ascii_lowercase()."
51 = "O hash mudou, mas o item ficou na gaveta do hash antigo."
```

## incidente-cache.log

{{quiz:c3-incident-2}}

# __hash__ escolhe, __eq__ decide {track=python}

- `__hash__` escolhe a posição; `__eq__` decide qual item é o certo.
- Se `a == b`, então `hash(a) == hash(b)`. O contrário não vale: hash igual é só colisão.
- Chave de dict é um valor que não muda: tupla, `str` ou dataclass congelada.

## ideia.md

```md
# Duas peças: __hash__ e __eq__
- `__hash__` escolhe a posição. `__eq__` decide qual item daquela busca é o certo.
- **Contrato**: se `a == b`, então `hash(a) == hash(b)`.
- Sem nenhum dos dois, vale a **identidade**: cada objeto novo é outra chave.
- Definir só `__eq__` apaga o `__hash__`: o objeto vira **não hashable**.
- `@dataclass(frozen=True)` gera os dois a partir dos campos. Sem `frozen`, gera `__eq__` e apaga o `__hash__`.
- Mudar um campo que entra no hash depois de inserir deixa o item "perdido".
```

```notes
2 = "Errar o sentido é o erro clássico de entrevista: hash igual não obriga a `==`."
```

```panel
kind = "flow"
title = "O que o get faz"
steps = [
  "`get(key)`",
  "`__hash__()`",
  "`__eq__`",
  "valor ou `None`",
]
```

## contrato.py

```python
from dataclasses import dataclass


class CpfSemHash:
    def __init__(self, n):
        self.n = n

    def __eq__(self, other):
        return self.n == other.n


@dataclass(frozen=True)
class Cpf:
    n: str


class Tag:
    def __init__(self, nome):
        self.nome = nome

    def __eq__(self, other):
        return self.nome == other.nome

    def __hash__(self):
        return ord(self.nome[0])


try:
    {CpfSemHash("123")}
except TypeError as erro:
    print(f"sem __hash__: {type(erro).__name__}")
print(f"dataclass congelada: {Cpf('123') in {Cpf('123')}}")
chave = Tag("a")
tabela = {chave: 1}
chave.nome = "b"
print(f"chave mudou: {tabela.get(chave)} (size {len(tabela)})")
```

```output
sem __hash__: TypeError
dataclass congelada: True
chave mudou: None (size 1)
```

```notes
4 = "CPF é o documento fiscal brasileiro. A classe define `__eq__` e fica sem `__hash__`."
12 = "Gera `__eq__` e `__hash__` dos campos: mesmo valor, mesma posição."
35 = "O hash mudou, mas o item continuou na posição do hash antigo."
```

## incidente-cache.log

{{quiz:c3-incident-3}}

# A chave compara com == {track=go}

- Chave de map precisa de ==: o Go calcula o hash do que o == compara, sem hashCode nem equals.
- Chave struct compara campo a campo; chave ponteiro compara o endereço, não o conteúdo.
- Slice, map e func não podem ser chave. A ordem do range é aleatória: ordene as chaves para mostrar.

## ideia.md

```md
# Chaves comparáveis, ordem aleatória
- O tipo da chave precisa de `==`. O runtime calcula o hash do que o `==` compara: você não escreve a função.
- Chave **struct** compara campo a campo: dois valores iguais acham a mesma entrada.
- Chave **ponteiro** compara endereços: um segundo `&CPF{...}` é outra chave.
- Chave slice, map ou func não compila; dentro de uma chave `any`, dá panic.
- O map guarda uma cópia da chave: mudar a sua variável depois não move a entrada.
- A ordem do `range` é aleatória de propósito: use `slices.Sorted(maps.Keys(m))`.
- Cada map tem sua semente aleatória; numa tabela sua, o `hash/maphash` dá essa defesa.
```

```notes
2 = "Duas chaves podem ter o mesmo hash: o map ainda confirma com ==."
```

```panel
kind = "flow"
title = "O que m[k] faz"
steps = [
  "hash de `k` com a semente do map",
  "escolhe o grupo",
  "compara com `==`",
  "valor ou valor zero",
]
```

## contrato.go

```go
package main

import (
	"fmt"
	"maps"
	"slices"
)

type CPF struct{ Numero string }

func main() {
	porValor := map[CPF]bool{{"123"}: true}
	fmt.Println("chave struct:", porValor[CPF{"123"}])

	porPonteiro := map[*CPF]bool{&CPF{"123"}: true}
	fmt.Println("chave ponteiro:", porPonteiro[&CPF{"123"}])

	estoque := map[string]int{"leite": 4, "ovos": 2, "arroz": 7}
	fmt.Println("chaves em ordem:", slices.Sorted(maps.Keys(estoque)))

	var caixa any = []string{"a"}
	defer func() { fmt.Println("recuperado:", recover()) }()
	porAny := map[any]int{}
	porAny[caixa] = 1
}
```

```output
chave struct: true
chave ponteiro: false
chaves em ordem: [arroz leite ovos]
recuperado: runtime error: hash of unhashable type []string
```

```notes
12 = "CPF é o documento de identificação fiscal brasileiro. Campos iguais, mesma chave."
15 = "Dois valores separados com o mesmo texto: os endereços diferem, e o segundo não é achado."
19 = "maps.Keys entrega em ordem aleatória; Sorted coleta e ordena."
24 = "O compilador aceita any como chave; um slice dentro dele dá panic na execução."
```

## incidente-cache.log

{{quiz:c3-incident-4}}

# Mesmo valor ou mesmo objeto {track=js-ts}

- `Map` e `Set` comparam chaves com SameValueZero: primitivos pelo valor, objetos pela identidade.
- Não existe `hashCode` nem `equals` para sobrescrever.
- Mudar os campos de um objeto não move a entrada dele.
- Para usar o conteúdo como chave, monte um primitivo a partir dos campos.

## ideia.md

```md
# Dois tipos de chave
- **SameValueZero** é como `===`, só que `NaN` é igual a `NaN`.
- Strings e números casam pelo valor: dois textos iguais são uma chave.
- Um objeto casa só com **ele mesmo**. Outro objeto com os mesmos campos é outra chave.
- Não há `hashCode` para escrever: um método `equals` não muda nada.
- A chave é o objeto, não os campos: editá-los deixa a entrada achável.
- Para casar pelo conteúdo, junte os campos numa **string**.
```

```notes
4 = "Identidade, não conteúdo."
5 = "O Java pergunta à sua classe; um `Map` nunca pergunta."
```

```panel
kind = "flow"
title = "O que o get faz"
steps = [
  "`get(chave)`",
  "hash da chave",
  "compara com SameValueZero",
  "valor ou `undefined`",
]
```

## contrato.ts

```typescript
class Cpf {
  numero: string;
  constructor(numero: string) {
    this.numero = numero;
  }
  equals(outro: Cpf): boolean {
    return this.numero === outro.numero;
  }
}

const vistos = new Set<Cpf>([new Cpf("123")]);
console.log("mesmos campos:", vistos.has(new Cpf("123")));
const porTexto = new Set<string>(["123"]);
console.log("mesmo texto:", porTexto.has(new Cpf("123").numero));
const chave = new Cpf("456");
const nomes = new Map<Cpf, string>([[chave, "Ana"]]);
chave.numero = "789";
console.log("chave mudou:", nomes.get(chave));
console.log("NaN:", new Set([NaN]).has(Number("x")));
```

```output
mesmos campos: false
mesmo texto: true
chave mudou: Ana
NaN: true
```

```notes
6 = "O `Set` e o `Map` nunca chamam."
12 = "CPF é o documento de quem paga imposto. Dois `new` fazem dois objetos, logo duas chaves."
14 = "O mesmo número como string é achado."
18 = "O objeto mudou depois da inserção, e a entrada ainda é achada."
```

## incidente-cache.log

{{quiz:c3-incident-5}}

# hashCode escolhe a gaveta, equals decide {track=kotlin}

- hashCode() escolhe a gaveta; equals(), que o `==` chama, decide qual entrada da gaveta é a chave.
- Objetos iguais precisam ter o mesmo hashCode. O contrário não vale: hash igual é só uma colisão.
- Um `data class` gera os dois a partir das propriedades do construtor.
- Uma chave que muda de hash depois de inserida se perde no mapa.

## ideia.md

```md
# Dois métodos, um contrato
- `map[k]` chama `k.hashCode()` para escolher a gaveta, depois `equals` no que está nela.
- **Contrato**: `a == b` implica `a.hashCode() == b.hashCode()`. Sobrescreveu um, sobrescreva o outro.
- Um `data class` escreve os dois a partir das propriedades do **construtor**.
- Ele vale o que vale o `equals` de cada propriedade.
- Uma `class` comum que não sobrescreve nenhum usa identidade: dois objetos com os mesmos campos são duas chaves.
- Uma chave não deve mudar enquanto está no mapa: prefira `val` e tipos somente leitura.
```

```notes
3 = "Por que os dois juntos? O equals sozinho nem roda se os dois objetos caem em gavetas diferentes."
5 = "`data class` compara o que você listou entre os parênteses, um a um."
```

## contrato.kt

```kotlin
class CpfSemHash(val n: String) {
    override fun equals(other: Any?) =
        other is CpfSemHash && other.n == n
}

data class Cpf(val n: String)

fun main() {
    val simples = hashSetOf(CpfSemHash("123"))
    println("sem hashCode: ${CpfSemHash("123") in simples}")

    val dados = hashSetOf(Cpf("123"))
    println("data class: ${Cpf("123") in dados}")

    val chave = mutableListOf("a")
    val mapa = HashMap<List<String>, Int>()
    mapa[chave] = 1
    chave.add("b")
    println("chave mudou: ${mapa[chave]} (size ${mapa.size})")
}
```

```output
sem hashCode: false
data class: true
chave mudou: null (size 1)
```

```notes
6 = "O data class gera equals e hashCode a partir das propriedades do construtor: mesmo n, mesma gaveta."
10 = "Sem hashCode, vale o de identidade: as duas instâncias caem em gavetas diferentes, e o equals nem roda."
18 = "O hash da lista mudou, mas o item ficou na gaveta do hash antigo."
```

## incidente-cache.log

{{quiz:c3-incident-6}}

# A chave é int ou string {track=php}

- O array só aceita chave int ou string, e elas são comparadas pelo valor.
- Antes de guardar, o array pode converter a chave: `"8"` e `8` viram uma entrada só.
- Objeto como chave lança TypeError. O SplObjectStorage aceita objetos, por identidade.
- Para achar pelo conteúdo, monte uma string com campos que não mudam.

## ideia.md

```md
# Dois tipos de chave
- **Array**: int ou string. Valor igual, mesma entrada.
- **Conversão**: `"8"` e `8` são uma chave.
- **SplObjectStorage** e **WeakMap**: cada objeto é a sua própria chave, mesmo com campos iguais.
- Chave por conteúdo: uma string como cep, um separador, peso.
- Uma chave que muda depois não é achada pelo valor novo.
```

```panel
kind = "flow"
title = "O que $mapa[$chave] faz"
steps = [
  "int ou string",
  "hash",
  "chave igual",
  "valor",
]
```

## contrato.php

```php
<?php

declare(strict_types=1);

final class Cpf
{
    public function __construct(public string $n)
    {
    }
}

$vistos = new SplObjectStorage();
$vistos[new Cpf("123")] = true;
echo "objeto: ", isset($vistos[new Cpf("123")]) ? "achou" : "não achou", "\n";

/** @var array<int|string, bool> $porNumero */
$porNumero = [];
$porNumero[new Cpf("123")->n] = true;
echo "campo: ", isset($porNumero["123"]) ? "achou" : "não achou", "\n";

try {
    // @phpstan-ignore-next-line (de propósito: mostra o TypeError)
    $porNumero[new Cpf("123")] = true;
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
```

```output
objeto: não achou
campo: achou
Cannot access offset of type Cpf on array
```

```notes
14 = "Dois objetos iguais, duas chaves: o segundo `new` é outro."
```

## incidente-cache.log

{{quiz:c3-incident-7}}

# std::hash escolhe a gaveta, == decide {track=c-cpp}

- `std::hash` escolhe a gaveta; `==` decide qual item dela é o certo.
- Chaves iguais por `==` precisam ter o mesmo hash. O contrário não vale: hash igual é só colisão.
- Um tipo seu precisa de `==` e de um hash: especialização de `std::hash` ou um hasher passado ao mapa. Sem eles não compila.
- A chave é `const` no mapa, o que ela aponta não: mudar o que o hash lê é comportamento indefinido.

## ideia.md

```md
# Duas peças: hash e ==
- `std::hash<T>` escolhe a gaveta. `==` decide qual item dela é o certo.
- **Contrato**: chaves iguais têm o mesmo hash. O contrário não vale.
- Sem `std::hash` nem hasher seu para o tipo: o mapa **não compila**. O `operator==` pode ser `= default`.
- Uma chave ponteiro é comparada e tem o hash pelo **endereço**.
- Mudar o que o hash lê depois da inserção é comportamento indefinido; na prática, a busca falha.
```

```panel
kind = "flow"
title = "O que o find faz"
steps = [
  "`find(key)`",
  "`std::hash`",
  "`==`",
  "item ou `end()`",
]
```

## contrato.cpp

```cpp
#include <cstddef>
#include <functional>
#include <memory>
#include <print>
#include <string>
#include <unordered_map>
#include <unordered_set>
#include <vector>

struct Cpf {
    std::string n;
    bool operator==(const Cpf&) const = default;
};

template <> struct std::hash<Cpf> {
    std::size_t operator()(const Cpf& c) const { return std::hash<std::string>{}(c.n); }
};

using Marcas = std::shared_ptr<std::vector<std::string>>;

struct HashPeloConteudo {
    std::size_t operator()(const Marcas& t) const {
        std::size_t h = 0;
        for (const std::string& s : *t) {
            h = h * 31 + std::hash<std::string>{}(s);
        }
        return h;
    }
};

struct IgualPeloConteudo {
    bool operator()(const Marcas& a, const Marcas& b) const { return *a == *b; }
};

int main() {
    std::unordered_set<std::shared_ptr<Cpf>> por_endereco;
    por_endereco.insert(std::make_shared<Cpf>("123"));
    std::println("chave ponteiro: {}", por_endereco.contains(std::make_shared<Cpf>("123")));

    std::unordered_set<Cpf> por_valor;
    por_valor.insert(Cpf{"123"});
    std::println("chave valor: {}", por_valor.contains(Cpf{"123"}));

    Marcas chave = std::make_shared<std::vector<std::string>>(1, "a");
    std::unordered_map<Marcas, int, HashPeloConteudo, IgualPeloConteudo> marcas;
    marcas.emplace(chave, 1);
    chave->push_back("b");
    std::println("chave mudou: {} (size {})", marcas.contains(chave), marcas.size());
}
```

```output
chave ponteiro: false
chave valor: true
chave mudou: false (size 1)
```

```notes
16 = "`std::hash<Cpf>` reaproveita o hash da string: mesmo `n`, mesma gaveta."
38 = "Dois `make_shared` dão dois endereços, qualquer que seja o `n`."
47 = "Comportamento indefinido; aqui o hash mudou e a busca não achou o item."
```

## incidente-cache.log

{{quiz:c3-incident-8}}

# Já vi, conta e cache

- Três usos resolvem quase tudo: "já vi?" com HashSet, "quantos?" com merge e cache.
- Primeiro caractere único: conto numa passada e varro a String na outra, porque o HashMap não guarda ordem. O(n) tempo, O(k) espaço.
- LRU é HashMap chave → nó mais lista duplamente encadeada por uso; em Java, LinkedHashMap com accessOrder true.
- Com accessOrder true o get escreve: compartilhado entre threads, precisa de lock ou de uma biblioteca de cache.

## ideia.md

```md
# Três usos que resolvem quase tudo
- **Já vi?** `Set.add` devolve `false` se já existia: deduplica ids de mensagem num passo.
- **Quantos?** `HashMap` com `merge`: cada chave soma 1 na própria gaveta.
- **Cache**: chave → resultado pronto. Com tamanho limitado, alguém precisa sair.
- **LRU** (Least Recently Used, Usado Menos Recentemente): sai quem foi usado há mais tempo.
- LRU = `HashMap` chave → nó + lista duplamente encadeada por uso: get e put em O(1).
- O mapa entrega o nó; a lista sabe quem é o mais antigo. Pronto em Java: `LinkedHashMap` com `accessOrder` true.
```

```notes
2 = "Um voto por eleitor é a idempotência do pagamento: guarde a chave já processada."
7 = "Com accessOrder true, cada get move a entrada para o fim; removeEldestEntry diz quando apagar a mais antiga."
```

```panel
kind = "list"
title = "Em produção"
items = [
  "`HashSet` em memória some no restart e não vale entre instâncias: constraint única no banco ou Redis com TTL.",
  "Cache compartilhado entre threads: Caffeine com `maximumSize`.",
]
```

## Usos.java

```java
import java.util.*;

public class Usos {
    static int primeiroUnico(String s) {
        Map<Character, Integer> conta =
            new HashMap<>();
        for (char c : s.toCharArray())
            conta.merge(c, 1, Integer::sum);
        for (int i = 0; i < s.length(); i++)
            if (conta.get(s.charAt(i)) == 1)
                return i;
        return -1;
    }

    public static void main(String[] a) {
        var vistos = new HashSet<String>();
        var ids = List.of("m1", "m2", "m3", "m2");
        for (String id : ids)
            if (!vistos.add(id))
                System.out.println(
                    "duplicada: " + id);

        String s = "aabbcdc";
        int i = primeiroUnico(s);
        System.out.println("1º único: '"
            + s.charAt(i) + "' no índice " + i);
    }
}
```

```output
duplicada: m2
1º único: 'd' no índice 5
```

```notes
5 = "Só minúsculas? int[26] indexado por c - 'a' é uma tabela hash cuja função é a própria letra."
8 = "Soma 1 na gaveta da chave, ou cria com 1."
9 = "O HashMap não guarda ordem: quem dá a ordem é a String."
```

```rust name=usos.rs
use std::collections::{HashMap, HashSet};

fn primeiro_unico(s: &str) -> Option<usize> {
    let mut conta: HashMap<char, u32> = HashMap::new();
    for c in s.chars() {
        *conta.entry(c).or_insert(0) += 1;
    }
    s.chars().position(|c| conta[&c] == 1)
}

fn main() {
    let mut vistos = HashSet::new();
    for id in ["m1", "m2", "m3", "m2"] {
        if !vistos.insert(id) {
            println!("duplicada: {id}");
        }
    }

    let s = "aabbcdc";
    let i = primeiro_unico(s).unwrap();
    println!("1o unico: '{}' no indice {i}", s.chars().nth(i).unwrap());
}
```

```output
duplicada: m2
1o unico: 'd' no indice 5
```

```notes
4 = "Só minúsculas? Um int[26] indexado por c - 'a' é uma tabela hash cuja função é a própria letra."
6 = "Soma 1 na gaveta da chave, ou cria com 1."
8 = "O HashMap não guarda ordem: quem dá a ordem é a String."
```

```python name=usos.py
def primeiro_unico(s):
    contagem = {}
    for c in s:
        contagem[c] = contagem.get(c, 0) + 1
    for i, c in enumerate(s):
        if contagem[c] == 1:
            return i
    return -1


vistos = set()
for mensagem in ["m1", "m2", "m3", "m2"]:
    if mensagem in vistos:
        print(f"duplicada: {mensagem}")
    vistos.add(mensagem)

s = "aabbcdc"
i = primeiro_unico(s)
print(f"1º único: '{s[i]}' no índice {i}")
```

```output
duplicada: m2
1º único: 'd' no índice 5
```

```notes
4 = "Soma 1 na posição da letra, ou cria com 1. `collections.Counter` faz isso pronto."
5 = "O dict guarda a ordem de inserção, mas é a string que dá o índice."
```

```go name=usos.go
package main

import "fmt"

// indice do primeiro caractere que aparece uma vez, ou -1
func primeiroUnico(s string) int {
	conta := map[rune]int{}
	for _, c := range s {
		conta[c]++
	}
	for i, c := range s {
		if conta[c] == 1 {
			return i
		}
	}
	return -1
}

func main() {
	vistos := map[string]bool{}
	for _, id := range []string{"m1", "m2", "m3", "m2"} {
		if vistos[id] {
			fmt.Println("duplicada:", id)
		}
		vistos[id] = true
	}

	s := "aabbcdc"
	i := primeiroUnico(s)
	fmt.Printf("1o unico: '%c' no indice %d\n", s[i], i)
}
```

```output
duplicada: m2
1o unico: 'd' no indice 5
```

```notes
7 = "Só minúsculas? Um [26]int indexado por c - 'a' é uma tabela hash cuja função é a própria letra."
9 = "Chave ausente vale 0, então o ++ soma 1 na gaveta ou a cria com 1."
11 = "O map não guarda ordem: quem dá a ordem é a string."
```

```typescript name=usos.ts
function primeiroUnico(texto: string): number {
  const conta = new Map<string, number>();
  for (const c of texto) conta.set(c, (conta.get(c) ?? 0) + 1);
  return [...texto].findIndex((c) => conta.get(c) === 1);
}

const vistos = new Set<string>();
for (const id of ["m1", "m2", "m3", "m2"]) {
  if (vistos.has(id)) console.log(`duplicada: ${id}`);
  vistos.add(id);
}

const texto = "aabbcdc";
const i = primeiroUnico(texto);
console.log(`1o unico: '${texto[i]}' no indice ${i}`);
```

```output
duplicada: m2
1o unico: 'd' no indice 5
```

```notes
3 = "Soma 1 na letra, ou começa em 1. Um `Map` é percorrido na ordem de inserção."
4 = "A string dá o índice que você precisa devolver."
```

```kotlin name=usos.kt
fun primeiroUnico(s: String): Int {
    val conta = s.groupingBy { it }.eachCount()
    return s.indexOfFirst { conta[it] == 1 }
}

fun main() {
    val vistos = mutableSetOf<String>()
    for (id in listOf("m1", "m2", "m3", "m2"))
        if (!vistos.add(id)) println("duplicada: $id")

    val s = "aabbcdc"
    val i = primeiroUnico(s)
    println("1º único: '${s[i]}' no índice $i")
}
```

```output
duplicada: m2
1º único: 'd' no índice 5
```

```notes
1 = "Só minúsculas? IntArray(26) indexado por c - 'a' é uma tabela hash cuja função é a própria letra."
2 = "Soma 1 na gaveta da chave, ou cria com 1."
3 = "Percorre a String, não o mapa: quem dá a ordem é o texto."
```

```php name=usos.php
<?php

declare(strict_types=1);

function primeiroUnico(string $s): int
{
    $conta = [];
    foreach (str_split($s) as $c) {
        $conta[$c] = ($conta[$c] ?? 0) + 1;
    }
    for ($i = 0; $i < strlen($s); $i++) {
        if ($conta[$s[$i]] === 1) {
            return $i;
        }
    }
    return -1;
}

$vistos = [];
foreach (["m1", "m2", "m3", "m2"] as $id) {
    if (isset($vistos[$id])) {
        echo "repetida: $id\n";
    }
    $vistos[$id] = true;
}

$s = "aabbcdc";
$i = primeiroUnico($s);
echo "1o único: '{$s[$i]}' no índice $i\n";
```

```output
repetida: m2
1o único: 'd' no índice 5
```

```notes
9 = "Soma 1 na gaveta da chave, ou cria com 1."
21 = "isset vai pelo hash: uma consulta, não importa quantos ids há."
```

```cpp name=usos.cpp
#include <cstddef>
#include <print>
#include <string>
#include <unordered_map>
#include <unordered_set>
#include <vector>

std::size_t primeiro_unico(const std::string& s) {
    std::unordered_map<char, int> conta;
    for (char c : s) {
        ++conta[c];
    }
    for (std::size_t i = 0; i < s.size(); ++i) {
        if (conta[s[i]] == 1) {
            return i;
        }
    }
    return std::string::npos;
}

int main() {
    std::unordered_set<std::string> vistos;
    std::vector<std::string> ids = {"m1", "m2", "m3", "m2"};
    for (const std::string& id : ids) {
        if (!vistos.insert(id).second) {
            std::println("duplicada: {}", id);
        }
    }

    std::string s = "aabbcdc";
    std::size_t i = primeiro_unico(s);
    std::println("1o unico: '{}' no indice {}", s[i], i);
}
```

```output
duplicada: m2
1o unico: 'd' no indice 5
```

```notes
13 = "Uma segunda volta, na ordem da string, acha o primeiro com contagem 1."
25 = "`insert(...).second` é false quando o id já estava no conjunto."
```

## armadilha.java

{{quiz:c4-trap-1}}

# Mais fundo: o que o entrevistador cava

- O HashMap mistura h ^ (h >>> 16) e indexa com (n - 1) & hash, que só olha os bits de baixo.
- Se o atacante escolhe as chaves e o hash é público, ele força colisões: limito a entrada, uso semente secreta e gavetas em árvore.
- Com várias instâncias, cache compartilhado com TTL; ao dividir entre nós, consistent hashing ou slots, nunca hash % n.

## ideia.md

```md
# Do hashCode ao índice
- O objeto entrega `hashCode()`, um int de 32 bits.
- O HashMap faz o XOR (eXclusive OR, OU exclusivo) da metade de cima com a de baixo: `h ^ (h >>> 16)`.
- Gavetas sempre em potência de 2; o índice é `(n - 1) & hash`.
- Sem a mistura, hashCodes que só mudam nos bits de cima colidem todos.
```

```notes
4 = "16 gavetas: n - 1 = 15 = 1111 em binário. Só os 4 bits de baixo contam."
```

```panel
kind = "table"
title = "Dois hashCodes, 16 gavetas"
caption = "A árvore da gaveta lotada desce bem com chaves Comparable (String, Integer). Sem isso, pode voltar a percorrer muitos nós."
header = ["hashCode", "sem mistura", "com mistura"]
rows = [
  ["`0x00010000`", "gaveta 0", "gaveta 1"],
  ["`0x00020000`", "gaveta 0", "gaveta 2"],
]
```

## incidente-flood.log

{{quiz:c5-incident-1}}

## ModVsAnel.java

```java
import java.util.*;

public class ModVsAnel {
    // espalha os bits (MurmurHash3)
    static int mix(String s) {
        int h = s.hashCode();
        h ^= h >>> 16; h *= 0x85ebca6b;
        h ^= h >>> 13; h *= 0xc2b2ae35;
        return h ^ (h >>> 16);
    }

    static int mod(String k, int n) {
        return Math.floorMod(mix(k), n);
    }

    // 100 pontos por servidor no anel
    static TreeMap<Integer, Integer> anel(int n) {
        var a = new TreeMap<Integer, Integer>();
        for (int no = 0; no < n; no++)
            for (int v = 0; v < 100; v++)
                a.put(mix(no + "#" + v), no);
        return a;
    }

    static int noAnel(TreeMap<Integer, Integer> a,
                      String k) {
        var e = a.ceilingEntry(mix(k));
        if (e == null) e = a.firstEntry();
        return e.getValue();
    }

    public static void main(String[] args) {
        var a4 = anel(4);
        var a5 = anel(5);
        int n = 10_000, porMod = 0, porAnel = 0;
        for (int i = 0; i < n; i++) {
            String k = "pedido:" + i;
            if (mod(k, 4) != mod(k, 5)) porMod++;
            if (noAnel(a4, k) != noAnel(a5, k))
                porAnel++;
        }
        System.out.println("4 -> 5 nós, "
            + n + " chaves");
        System.out.println("% n : " + porMod
            + " mudam de nó");
        System.out.println("anel: " + porAnel
            + " mudam de nó");
    }
}
```

```output
4 -> 5 nós, 10000 chaves
% n : 8006 mudam de nó
anel: 2164 mudam de nó
```

```notes
27 = "ceilingEntry é o \"próximo no sentido horário\": o mesmo TreeMap do cap. 1. Passou do fim, volta ao começo."
```

```rust name=mod_vs_anel.rs
use std::collections::BTreeMap;

// espalha os bits (MurmurHash3)
fn mix(s: &str) -> u32 {
    let mut h = s.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

// 100 pontos por servidor no anel
fn anel(n: u32) -> BTreeMap<u32, u32> {
    let mut a = BTreeMap::new();
    for no in 0..n {
        for v in 0..100 {
            a.insert(mix(&format!("{no}#{v}")), no);
        }
    }
    a
}

fn no_anel(a: &BTreeMap<u32, u32>, k: &str) -> u32 {
    let e = a.range(mix(k)..).next().or_else(|| a.iter().next());
    *e.unwrap().1
}

fn main() {
    let (a4, a5) = (anel(4), anel(5));
    let n = 10_000;
    let (mut por_mod, mut por_anel) = (0, 0);
    for i in 0..n {
        let k = format!("pedido:{i}");
        if (mix(&k) as i32).rem_euclid(4) != (mix(&k) as i32).rem_euclid(5) {
            por_mod += 1;
        }
        if no_anel(&a4, &k) != no_anel(&a5, &k) {
            por_anel += 1;
        }
    }
    println!("4 -> 5 nos, {n} chaves");
    println!("% n : {por_mod} mudam de no");
    println!("anel: {por_anel} mudam de no");
}
```

```output
4 -> 5 nos, 10000 chaves
% n : 8006 mudam de no
anel: 2164 mudam de no
```

```notes
25 = "range(h..) é o \"próximo no sentido horário\": o mesmo mapa ordenado do cap. 1. Passou do fim, volta ao começo."
```

```python name=mod_vs_anel.py
from bisect import bisect_left


# o hashCode do Java e o embaralhamento do MurmurHash3
def mix(s):
    h = 0
    for c in s:
        h = (31 * h + ord(c)) & 0xFFFFFFFF
    h ^= h >> 16
    h = (h * 0x85EBCA6B) & 0xFFFFFFFF
    h ^= h >> 13
    h = (h * 0xC2B2AE35) & 0xFFFFFFFF
    h ^= h >> 16
    return h - 2**32 if h >= 2**31 else h


# 100 pontos por servidor no anel
def anel(n):
    dono = {mix(f"{no}#{v}"): no for no in range(n) for v in range(100)}
    return sorted(dono), dono


def no_anel(a, k):
    pontos, dono = a
    i = bisect_left(pontos, mix(k)) % len(pontos)
    return dono[pontos[i]]


r4, r5 = anel(4), anel(5)
n, por_mod, por_anel = 10_000, 0, 0
for i in range(n):
    k = f"pedido:{i}"
    por_mod += mix(k) % 4 != mix(k) % 5
    por_anel += no_anel(r4, k) != no_anel(r5, k)

print(f"4 -> 5 nós, {n} chaves")
print(f"% n : {por_mod} mudam de nó")
print(f"anel: {por_anel} mudam de nó")
```

```output
4 -> 5 nós, 10000 chaves
% n : 8006 mudam de nó
anel: 2164 mudam de nó
```

```notes
14 = "Volta ao int de 32 bits com sinal, como no Java: a ordem no anel fica igual."
25 = "É o próximo no sentido horário. Passou do fim, o `%` volta ao começo."
```

```go name=mod_vs_anel.go
package main

import (
	"fmt"
	"slices"
)

// espalha os bits (MurmurHash3)
func mix(s string) uint32 {
	var h uint32
	for i := range len(s) {
		h = h*31 + uint32(s[i])
	}
	h ^= h >> 16
	h *= 0x85ebca6b
	h ^= h >> 13
	h *= 0xc2b2ae35
	return h ^ (h >> 16)
}

type Anel struct {
	pontos []uint32 // em ordem
	dono   map[uint32]int
}

// 100 pontos por servidor no anel
func novoAnel(n int) Anel {
	a := Anel{dono: map[uint32]int{}}
	for no := range n {
		for v := range 100 {
			p := mix(fmt.Sprintf("%d#%d", no, v))
			a.pontos = append(a.pontos, p)
			a.dono[p] = no
		}
	}
	slices.Sort(a.pontos)
	return a
}

func (a Anel) buscar(k string) int {
	i, _ := slices.BinarySearch(a.pontos, mix(k))
	return a.dono[a.pontos[i%len(a.pontos)]]
}

func main() {
	a4, a5 := novoAnel(4), novoAnel(5)
	const n = 10_000
	porMod, porAnel := 0, 0
	for i := range n {
		k := fmt.Sprintf("pedido:%d", i)
		if mix(k)%4 != mix(k)%5 {
			porMod++
		}
		if a4.buscar(k) != a5.buscar(k) {
			porAnel++
		}
	}
	fmt.Println("4 -> 5 nos,", n, "chaves")
	fmt.Println("% n :", porMod, "mudam de no")
	fmt.Println("anel:", porAnel, "mudam de no")
}
```

```output
4 -> 5 nos, 10000 chaves
% n : 7989 mudam de no
anel: 2164 mudam de no
```

```notes
41 = "O BinarySearch no slice ordenado dá o \"próximo no sentido horário\". Passou do fim, o % volta ao começo."
```

```typescript name=mod-vs-anel.ts
// espalha os bits (MurmurHash3)
function misturar(texto: string): number {
  let h = 0;
  for (const c of texto) h = (Math.imul(h, 31) + c.charCodeAt(0)) | 0;
  h ^= h >>> 16;
  h = Math.imul(h, 0x85ebca6b);
  h ^= h >>> 13;
  h = Math.imul(h, 0xc2b2ae35);
  return h ^ (h >>> 16);
}

const resto = (chave: string, n: number) => ((misturar(chave) % n) + n) % n;

// 100 pontos por servidor no anel
function anel(n: number): (chave: string) => number {
  const dono = new Map<number, number>();
  for (let no = 0; no < n; no++)
    for (let v = 0; v < 100; v++) dono.set(misturar(`${no}#${v}`), no);
  const pontos = [...dono.keys()].sort((a, b) => a - b);
  return (chave) => {
    const h = misturar(chave);
    let baixo = 0, alto = pontos.length;
    while (baixo < alto) {
      const meio = (baixo + alto) >> 1;
      if (pontos[meio] < h) baixo = meio + 1;
      else alto = meio;
    }
    return dono.get(pontos[baixo % pontos.length])!;
  };
}

const [quatro, cinco] = [anel(4), anel(5)];
let peloResto = 0, peloAnel = 0;
for (let i = 0; i < 10_000; i++) {
  const chave = `pedido:${i}`;
  if (resto(chave, 4) !== resto(chave, 5)) peloResto++;
  if (quatro(chave) !== cinco(chave)) peloAnel++;
}
console.log("4 -> 5 nos, 10000 chaves");
console.log(`% n : ${peloResto} mudam de no`);
console.log(`anel: ${peloAnel} mudam de no`);
```

```output
4 -> 5 nos, 10000 chaves
% n : 8006 mudam de no
anel: 2164 mudam de no
```

```notes
4 = "`Math.imul` multiplica como inteiro de 32 bits, e `| 0` mantém o resultado em 32 bits."
23 = "Pesquisa binária pelo \"próximo no sentido horário\". No fim, o `%` volta ao começo."
```

```kotlin name=mod_vs_anel.kt
import java.util.TreeMap

// espalha os bits (MurmurHash3)
fun mix(s: String): Int {
    var h = s.hashCode()
    h = h xor (h ushr 16)
    h *= 0x85ebca6b.toInt()
    h = h xor (h ushr 13)
    h *= 0xc2b2ae35.toInt()
    return h xor (h ushr 16)
}

fun mod(chave: String, n: Int) = mix(chave).mod(n)

// 100 pontos por servidor no anel
fun anel(n: Int) = TreeMap<Int, Int>().apply {
    for (no in 0..<n)
        for (v in 0..<100) put(mix("$no#$v"), no)
}

fun noAnel(anel: TreeMap<Int, Int>, chave: String): Int {
    val e = anel.ceilingEntry(mix(chave)) ?: anel.firstEntry()
    return e.value
}

fun main() {
    val a4 = anel(4)
    val a5 = anel(5)
    val chaves = List(10_000) { "pedido:$it" }
    val porMod = chaves.count { mod(it, 4) != mod(it, 5) }
    val porAnel = chaves.count { noAnel(a4, it) != noAnel(a5, it) }
    println("4 -> 5 nós, ${chaves.size} chaves")
    println("% n : $porMod mudam de nó")
    println("anel: $porAnel mudam de nó")
}
```

```output
4 -> 5 nós, 10000 chaves
% n : 8006 mudam de nó
anel: 2164 mudam de nó
```

```notes
22 = "ceilingEntry é o \"próximo no sentido horário\": o mesmo TreeMap do cap. 1. Passou do fim, volta ao começo."
```

```php name=mod_vs_anel.php
<?php

declare(strict_types=1);

// multiplica em 32 bits sem estourar o int do PHP
function mul32(int $a, int $b): int
{
    $alto = ($a * ($b >> 16)) & 0xFFFF;
    return ($a * ($b & 0xFFFF) + ($alto << 16)) & 0xFFFFFFFF;
}

// o hashCode do Java e o misturador MurmurHash3
function mix(string $s): int
{
    $h = 0;
    foreach (str_split($s) as $c) {
        $h = (31 * $h + ord($c)) & 0xFFFFFFFF;
    }
    $h = mul32($h ^ ($h >> 16), 0x85ebca6b);
    $h = mul32($h ^ ($h >> 13), 0xc2b2ae35);
    return $h ^ ($h >> 16);
}

// 32 bits com sinal, depois o resto, como o floorMod do Java
function mod(string $chave, int $n): int
{
    $h = mix($chave);
    $sinal = $h >= 2 ** 31 ? $h - 2 ** 32 : $h;
    return ($sinal % $n + $n) % $n;
}

// 100 pontos por servidor no anel
/** @return array{list<int>, array<int, int>} */
function anel(int $n): array
{
    $dono = [];
    for ($node = 0; $node < $n; $node++) {
        for ($v = 0; $v < 100; $v++) {
            $dono[mix("$node#$v")] = $node;
        }
    }
    ksort($dono);
    return [array_keys($dono), $dono];
}

/** @param array{list<int>, array<int, int>} $anel */
function noAnel(array $anel, string $chave): int
{
    [$pontos, $dono] = $anel;
    $ponto = mix($chave);
    $lo = 0;
    $hi = count($pontos);
    while ($lo < $hi) { // 1o ponto >= o da chave
        $meio = ($lo + $hi) >> 1;
        if ($pontos[$meio] < $ponto) {
            $lo = $meio + 1;
        } else {
            $hi = $meio;
        }
    }
    return $dono[$pontos[$lo % count($pontos)]];
}

$r4 = anel(4);
$r5 = anel(5);
$n = 10_000;
$porResto = $porAnel = 0;
for ($i = 0; $i < $n; $i++) {
    $chave = "pedido:$i";
    $porResto += (int) (mod($chave, 4) !== mod($chave, 5));
    $porAnel += (int) (noAnel($r4, $chave) !== noAnel($r5, $chave));
}
echo "4 -> 5 nós, $n chaves\n";
echo "% n : $porResto mudam de nó\n";
echo "anel: $porAnel mudam de nó\n";
```

```output
4 -> 5 nós, 10000 chaves
% n : 8006 mudam de nó
anel: 2164 mudam de nó
```

```notes
6 = "O int do PHP tem 64 bits e vira float além do limite: multiplique em duas metades."
53 = "O primeiro ponto igual ou depois da chave é o \"próximo no sentido horário\". No fim, volta ao começo."
```

```cpp name=mod_vs_anel.cpp
#include <cstdint>
#include <map>
#include <print>
#include <string>

// o String.hashCode do Java, para as mesmas chaves
std::uint32_t java_hash(const std::string& s) {
    std::uint32_t h = 0;
    for (unsigned char c : s) {
        h = 31 * h + c;
    }
    return h;
}

// espalha os bits (MurmurHash3)
std::int32_t mix(const std::string& s) {
    std::uint32_t h = java_hash(s);
    h ^= h >> 16;
    h *= 0x85ebca6b;
    h ^= h >> 13;
    h *= 0xc2b2ae35;
    return static_cast<std::int32_t>(h ^ (h >> 16));
}

int mod(const std::string& k, int n) { return ((mix(k) % n) + n) % n; }

// 100 pontos por servidor no anel
std::map<std::int32_t, int> anel(int n) {
    std::map<std::int32_t, int> a;
    for (int no = 0; no < n; ++no) {
        for (int v = 0; v < 100; ++v) {
            a[mix(std::to_string(no) + "#" + std::to_string(v))] = no;
        }
    }
    return a;
}

int no_anel(const std::map<std::int32_t, int>& a, const std::string& k) {
    auto e = a.lower_bound(mix(k));
    if (e == a.end()) {
        e = a.begin();
    }
    return e->second;
}

int main() {
    auto a4 = anel(4);
    auto a5 = anel(5);
    int n = 10'000;
    int por_mod = 0;
    int por_anel = 0;
    for (int i = 0; i < n; ++i) {
        std::string k = "pedido:" + std::to_string(i);
        por_mod += mod(k, 4) != mod(k, 5);
        por_anel += no_anel(a4, k) != no_anel(a5, k);
    }
    std::println("4 -> 5 nos, {} chaves", n);
    std::println("% n : {} mudam de no", por_mod);
    std::println("anel: {} mudam de no", por_anel);
}
```

```output
4 -> 5 nos, 10000 chaves
% n : 8006 mudam de no
anel: 2164 mudam de no
```

```notes
10 = "A mesma conta de 32 bits do `String.hashCode` do Java."
39 = "`lower_bound` é o próximo ponto no sentido horário; no fim, dá a volta."
```

```panel
kind = "table"
title = "Quando um nó entra ou sai"
header = ["Estratégia", "Quem muda de nó"]
rows = [
  ["`hash % n`", "quase todas as chaves: o cache esvazia"],
  ["consistent hashing", "só o trecho do anel do nó novo"],
  ["Redis Cluster, 16.384 slots", "só os slots transferidos"],
]
```

```panel
kind = "list"
title = "Cache compartilhado"
items = [
  "Várias instâncias, uma cópia em cada: dado velho e menos acerto.",
  "Redis com TTL e `allkeys-lru`, pagando um salto de rede.",
  "Cache local pequeno na frente para as chaves quentes, se aceitar dado um pouco velho.",
]
```
