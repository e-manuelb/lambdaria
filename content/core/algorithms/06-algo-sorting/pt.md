+++
title = "Ordenação: seleção, quicksort e merge sort"
npc = "Arquivista Ordália"
hello = [
  "Dez mil grimórios passam por este andar, e saem todos em ordem.",
  "Eu só comparo dois por vez. O segredo é como escolho a dupla.",
]
after = "Sorteie o pivô, aprendiz. Estante já arrumada não perdoa."

[techniques.random-pivot]
name = "Pivô sorteado"
desc = "Sorteie o pivô do quicksort: com o primeiro item, uma lista já ordenada vira o pior caso, O(n²)."

[techniques.stable-sort]
name = "Ordenação estável"
desc = "Com sort estável, empates mantêm a ordem anterior: ordene pelo critério secundário e depois pelo principal."

[techniques.external-merge-sort]
name = "Merge sort externo"
desc = "Dados maiores que a memória: ordene pedaços, grave corridas no disco e intercale com um min-heap."
+++

# Contar comparações

- O computador ordena só comparando dois itens e trocando de lugar; contar comparações mede o trabalho.
- A seleção sempre faz n(n-1)/2 comparações, em ordem ou não: dobrou a lista, o trabalho fica 4 vezes maior.
- n log n é outra escala: com 1.000 itens, uns 500 mil comparações contra uns 10 mil.
- Quem só compara não fica abaixo de n log n no pior caso, porque são n! ordens possíveis. Counting e radix sort escapam usando o valor da chave.

## ideia.md

```md
# Contar comparações
- O computador só **compara** dois itens e **troca** de lugar. Contar comparações mede o trabalho.
- **Seleção**: acha o menor do que sobrou e põe na frente. Repete.
- São cerca de **n × n** olhadas: dobrou a lista, o trabalho fica **4×** maior. É O(n²).
- **n log n** é outra escala. O log conta quantas metades cabem: 1.000 → 500 → 250… ≈ 10.
- Com 1.000 itens: uns 500 mil comparações contra uns 10 mil.
```

```notes
3 = "Com 6 cartas são sempre 5 + 4 + 3 + 2 + 1 = 15 comparações."
5 = "Cada comparação é sim ou não e corta no máximo metade das n! ordens possíveis. Por isso log₂(n!) ≈ n log n é o piso de quem só compara."
```

```panel
kind = "table"
title = "Comparações, de perto"
caption = "Counting sort é O(n + k) para inteiros num intervalo pequeno, como idades de 0 a 120: conta quantos há de cada valor, sem comparar."
header = ["n", "seleção (n²/2)", "n log n"]
rows = [
  ["1.000", "~500 mil", "~10 mil"],
  ["2.000", "~2 milhões", "~22 mil"],
  ["1.000.000", "~500 bilhões", "~20 milhões"],
]
```

## Selecao.java

```java
public class Selecao {
    static long comparacoes;

    static void selecao(int[] a) {
        for (int i = 0; i < a.length - 1; i++) {
            int menor = i;
            for (int j = i + 1; j < a.length; j++) {
                comparacoes++;
                if (a[j] < a[menor]) menor = j;
            }
            int t = a[i];
            a[i] = a[menor];
            a[menor] = t;
        }
    }

    static long contar(int n) {
        int[] a = new int[n];
        for (int i = 0; i < n; i++) a[i] = i;
        comparacoes = 0;
        selecao(a); // lista JÁ em ordem
        return comparacoes;
    }

    public static void main(String[] args) {
        long mil = contar(1000), dois = contar(2000);
        System.out.println("n = 1000: " + mil);
        System.out.println("n = 2000: " + dois);
        System.out.println("dobrou n, trabalho x"
            + Math.round((double) dois / mil));
    }
}
```

```output
n = 1000: 499500
n = 2000: 1999000
dobrou n, trabalho x4
```

```notes
7 = "Roda inteiro mesmo se a lista já estiver em ordem: a seleção não percebe."
```

```rust name=selecao.rs
fn selecao(a: &mut [u32], comparacoes: &mut u64) {
    for i in 0..a.len() - 1 {
        let mut menor = i;
        for j in i + 1..a.len() {
            *comparacoes += 1;
            if a[j] < a[menor] {
                menor = j;
            }
        }
        a.swap(i, menor);
    }
}

fn contar(n: u32) -> u64 {
    let mut a: Vec<u32> = (0..n).collect(); // lista JA em ordem
    let mut comparacoes = 0;
    selecao(&mut a, &mut comparacoes);
    comparacoes
}

fn main() {
    let (mil, dois) = (contar(1000), contar(2000));
    println!("n = 1000: {mil}");
    println!("n = 2000: {dois}");
    println!("dobrou n, trabalho x{}", (dois as f64 / mil as f64).round());
}
```

```output
n = 1000: 499500
n = 2000: 1999000
dobrou n, trabalho x4
```

```notes
4 = "Roda inteiro mesmo se a lista já estiver em ordem: a seleção não percebe."
```

```python name=selecao.py
def selecao(a):
    comparacoes = 0
    for i in range(len(a) - 1):
        menor = i
        for j in range(i + 1, len(a)):
            comparacoes += 1
            if a[j] < a[menor]:
                menor = j
        a[i], a[menor] = a[menor], a[i]
    return comparacoes


def contar(n):
    return selecao(list(range(n)))  # lista JÁ em ordem


mil, dois = contar(1000), contar(2000)
print(f"n = 1000: {mil}")
print(f"n = 2000: {dois}")
print(f"dobrou n, trabalho x{round(dois / mil)}")
```

```output
n = 1000: 499500
n = 2000: 1999000
dobrou n, trabalho x4
```

```notes
5 = "Roda inteiro mesmo com a lista já em ordem: a seleção não percebe."
```

```go name=selecao.go
package main

import (
	"fmt"
	"math"
)

var comparacoes int

func selecao(a []int) {
	for i := range len(a) - 1 {
		menor := i
		for j := i + 1; j < len(a); j++ {
			comparacoes++
			if a[j] < a[menor] {
				menor = j
			}
		}
		a[i], a[menor] = a[menor], a[i]
	}
}

func contar(n int) int {
	a := make([]int, n)
	for i := range a {
		a[i] = i
	}
	comparacoes = 0
	selecao(a) // lista JA em ordem
	return comparacoes
}

func main() {
	mil, dois := contar(1000), contar(2000)
	fmt.Println("n = 1000:", mil)
	fmt.Println("n = 2000:", dois)
	fmt.Printf("dobrou n, trabalho x%.0f\n", math.Round(float64(dois)/float64(mil)))
}
```

```output
n = 1000: 499500
n = 2000: 1999000
dobrou n, trabalho x4
```

```notes
14 = "Roda inteiro mesmo se a lista já estiver em ordem: a seleção não percebe."
```

```typescript name=selecao.ts
let comparacoes = 0;

function selecao(a: number[]): void {
  for (let i = 0; i < a.length - 1; i++) {
    let menor = i;
    for (let j = i + 1; j < a.length; j++) {
      comparacoes++;
      if (a[j] < a[menor]) menor = j;
    }
    [a[i], a[menor]] = [a[menor], a[i]];
  }
}

function contar(n: number): number {
  const emOrdem = Array.from({ length: n }, (_, i) => i);
  comparacoes = 0;
  selecao(emOrdem); // lista JA em ordem
  return comparacoes;
}

const [mil, doisMil] = [contar(1000), contar(2000)];
console.log(`n = 1000: ${mil}`);
console.log(`n = 2000: ${doisMil}`);
console.log(`dobrou n, trabalho x${Math.round(doisMil / mil)}`);
```

```output
n = 1000: 499500
n = 2000: 1999000
dobrou n, trabalho x4
```

```notes
6 = "Roda inteiro mesmo se a lista já estiver em ordem: a seleção não percebe."
```

```kotlin name=selecao.kt
var comparacoes = 0L

fun selecao(a: IntArray) {
    for (i in 0 until a.size - 1) {
        var menor = i
        for (j in i + 1 until a.size) {
            comparacoes++
            if (a[j] < a[menor]) menor = j
        }
        val t = a[i]
        a[i] = a[menor]
        a[menor] = t
    }
}

fun contar(n: Int): Long {
    val a = IntArray(n) { it }
    comparacoes = 0
    selecao(a) // lista JA em ordem
    return comparacoes
}

fun main() {
    val mil = contar(1000)
    val dois = contar(2000)
    println("n = 1000: $mil")
    println("n = 2000: $dois")
    println("dobrou n, trabalho x${Math.round(dois.toDouble() / mil)}")
}
```

```output
n = 1000: 499500
n = 2000: 1999000
dobrou n, trabalho x4
```

```notes
6 = "Roda inteiro mesmo se a lista já estiver em ordem: a seleção não percebe."
```

```php name=selecao.php
<?php

declare(strict_types=1);

/** @param array<int, int> $a */
function selecionar(array &$a, int &$comparacoes): void
{
    $n = count($a);
    for ($i = 0; $i < $n - 1; $i++) {
        $menor = $i;
        for ($j = $i + 1; $j < $n; $j++) {
            $comparacoes++;
            if ($a[$j] < $a[$menor]) {
                $menor = $j;
            }
        }
        [$a[$i], $a[$menor]] = [$a[$menor], $a[$i]];
    }
}

function contar(int $n): int
{
    $a = range(0, $n - 1);
    $comparacoes = 0;
    selecionar($a, $comparacoes); // lista JA em ordem
    return $comparacoes;
}

$mil = contar(1000);
$doisMil = contar(2000);
echo "n = 1000: $mil\n";
echo "n = 2000: $doisMil\n";
echo "n dobrou, trabalho x", round($doisMil / $mil), "\n";
```

```output
n = 1000: 499500
n = 2000: 1999000
n dobrou, trabalho x4
```

```notes
11 = "Roda inteiro mesmo com a lista já em ordem: a seleção não percebe."
```

```cpp name=selecao.cpp
#include <cmath>
#include <numeric>
#include <print>
#include <utility>
#include <vector>

long long comparacoes = 0;

void selecao(std::vector<int>& a) {
    for (std::size_t i = 0; i + 1 < a.size(); ++i) {
        std::size_t menor = i;
        for (std::size_t j = i + 1; j < a.size(); ++j) {
            ++comparacoes;
            if (a[j] < a[menor]) {
                menor = j;
            }
        }
        std::swap(a[i], a[menor]);
    }
}

long long contar(int n) {
    std::vector<int> a(n);
    std::iota(a.begin(), a.end(), 0);
    comparacoes = 0;
    selecao(a); // lista JA em ordem
    return comparacoes;
}

int main() {
    long long mil = contar(1000);
    long long dois_mil = contar(2000);
    std::println("n = 1000: {}", mil);
    std::println("n = 2000: {}", dois_mil);
    std::println("dobrou n, trabalho x{}", std::llround(static_cast<double>(dois_mil) / mil));
}
```

```output
n = 1000: 499500
n = 2000: 1999000
dobrou n, trabalho x4
```

```notes
13 = "Todo par é comparado, mesmo com a lista já em ordem."
```

# O pivô decide

- Quicksort: escolho um pivô, separo menores e maiores e repito em cada lado até sobrar grupo de 0 ou 1 item.
- Pivô no meio divide em metades: log n rodadas de até n comparações, O(n log n).
- Pivô sempre no extremo, como o primeiro numa lista já ordenada, tira um item por rodada: ~n²/2 comparações e a pilha do tamanho da lista.
- Sorteio o pivô para nenhuma entrada comum cair no pior caso; em produção, uso Arrays.sort, não um quicksort feito à mão.

## ideia.md

```md
# O pivô decide
- **Quicksort**: alunos por altura. Escolho um **pivô**; os mais baixos vão para a esquerda, os mais altos para a direita.
- Repito em cada grupo até sobrar 0 ou 1 aluno: o **caso-base**.
- Pivô no meio: 100 → 50 → 25 → 13 → 7 → 4 → 2 → 1. São 7 rodadas, ~700 comparações: **O(n log n)**.
- Pivô = primeiro numa fila **já ordenada**: ninguém vai para a esquerda. 100 rodadas, ~5.000 comparações: **O(n²)**.
- Cada rodada é uma chamada esperando na **pilha**: 100 rodadas, pilha de 100.
```

```notes
5 = "Repetidos também atrapalham: os iguais ao pivô caem do mesmo lado. O `Arrays.sort` do Java tira os pivôs de uma amostra de cinco e não afunda com lista ordenada."
```

```panel
kind = "table"
title = "n = 100, lista já ordenada"
caption = "Com a lista embaralhada, os dois ficam perto."
header = ["Pivô", "Comparações", "Pilha máx."]
rows = [
  ["primeiro", "4.950", "100"],
  ["sorteado", "659", "13"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## PivoSorteado.java

```java
import java.util.Random;

public class PivoSorteado {
    static long comparacoes;
    static int pilhaMax;
    static Random sorteio = new Random(42);

    static void quick(int[] a, int ini, int fim,
                      boolean sortear, int nivel) {
        pilhaMax = Math.max(pilhaMax, nivel);
        if (ini >= fim) return;
        if (sortear) troca(a, ini,
            ini + sorteio.nextInt(fim - ini + 1));
        int pivo = a[ini], i = ini;
        for (int j = ini + 1; j <= fim; j++) {
            comparacoes++;
            if (a[j] < pivo) troca(a, ++i, j);
        }
        troca(a, ini, i);
        quick(a, ini, i - 1, sortear, nivel + 1);
        quick(a, i + 1, fim, sortear, nivel + 1);
    }

    static void troca(int[] a, int x, int y) {
        int t = a[x]; a[x] = a[y]; a[y] = t;
    }

    static String rodar(boolean sortear) {
        int[] a = new int[100];
        for (int i = 0; i < 100; i++) a[i] = i;
        comparacoes = 0;
        pilhaMax = 0;
        quick(a, 0, 99, sortear, 1); // JÁ ordenada
        return comparacoes + " comparações, pilha "
            + pilhaMax;
    }

    public static void main(String[] args) {
        System.out.println("100 itens já em ordem");
        System.out.println("pivô = primeiro: "
            + rodar(false));
        System.out.println("pivô sorteado:   "
            + rodar(true));
    }
}
```

```output
100 itens já em ordem
pivô = primeiro: 4950 comparações, pilha 100
pivô sorteado:   659 comparações, pilha 13
```

```notes
10 = "Cada chamada dentro de outra soma um nível. Com o pivô ruim, são 100 chamadas esperando ao mesmo tempo."
12 = "Leva o sorteado para o começo; o resto do código não muda."
```

```rust name=pivo_sorteado.rs
// mesma receita do java.util.Random, com semente fixa
struct Sorteio(u64);

impl Sorteio {
    const MASCARA: u64 = (1 << 48) - 1;

    fn new(semente: u64) -> Self {
        Sorteio((semente ^ 0x5DEECE66D) & Self::MASCARA)
    }

    fn proximo(&mut self, bits: u32) -> i32 {
        self.0 = (self.0.wrapping_mul(0x5DEECE66D).wrapping_add(0xB)) & Self::MASCARA;
        (self.0 >> (48 - bits)) as i32
    }

    // sorteia de 0 a limite - 1
    fn ate(&mut self, limite: i32) -> i32 {
        if limite & (limite - 1) == 0 {
            return ((limite as i64 * self.proximo(31) as i64) >> 31) as i32;
        }
        loop {
            let bits = self.proximo(31);
            let resto = bits % limite;
            if bits.wrapping_sub(resto).wrapping_add(limite - 1) >= 0 {
                return resto;
            }
        }
    }
}

struct Contagem {
    comparacoes: u64,
    pilha_max: u32,
    sorteio: Sorteio,
}

fn quick(a: &mut [u32], sortear: bool, nivel: u32, c: &mut Contagem) {
    c.pilha_max = c.pilha_max.max(nivel);
    if a.len() <= 1 {
        return;
    }
    if sortear {
        let p = c.sorteio.ate(a.len() as i32) as usize;
        a.swap(0, p);
    }
    let pivo = a[0];
    let mut i = 0;
    for j in 1..a.len() {
        c.comparacoes += 1;
        if a[j] < pivo {
            i += 1;
            a.swap(i, j);
        }
    }
    a.swap(0, i);
    let (esq, dir) = a.split_at_mut(i);
    quick(esq, sortear, nivel + 1, c);
    quick(&mut dir[1..], sortear, nivel + 1, c);
}

fn rodar(sortear: bool) -> String {
    let mut a: Vec<u32> = (0..100).collect(); // JA ordenada
    let mut c = Contagem { comparacoes: 0, pilha_max: 0, sorteio: Sorteio::new(42) };
    quick(&mut a, sortear, 1, &mut c);
    format!("{} comparacoes, pilha {}", c.comparacoes, c.pilha_max)
}

fn main() {
    println!("100 itens ja em ordem");
    println!("pivo = primeiro: {}", rodar(false));
    println!("pivo sorteado:   {}", rodar(true));
}
```

```output
100 itens ja em ordem
pivo = primeiro: 4950 comparacoes, pilha 100
pivo sorteado:   659 comparacoes, pilha 13
```

```notes
37 = "Em produção, uso o `sort_unstable` da std, não um quicksort feito à mão."
38 = "Cada chamada dentro de outra soma um nível. Com o pivô ruim, são 100 chamadas esperando ao mesmo tempo."
44 = "Leva o sorteado para o começo; o resto do código não muda."
```

```python name=pivo_sorteado.py
# mesma receita do java.util.Random, com semente fixa
class Sorteio:
    def __init__(self, semente):
        self.estado = (semente ^ 0x5DEECE66D) & (2**48 - 1)

    def _proximo(self):
        self.estado = (self.estado * 0x5DEECE66D + 0xB) & (2**48 - 1)
        return self.estado >> 17

    def abaixo_de(self, limite):  # sorteia de 0 a limite - 1
        if limite & (limite - 1) == 0:
            return (limite * self._proximo()) >> 31
        while True:
            bits = self._proximo()
            resto = bits % limite
            if bits - resto + limite - 1 < 2**31:
                return resto


def quick(a, ini, fim, sortear, nivel, conta):
    conta["pilha"] = max(conta["pilha"], nivel)
    if ini >= fim:
        return
    if sortear:
        p = ini + conta["sorteio"].abaixo_de(fim - ini + 1)
        a[ini], a[p] = a[p], a[ini]
    pivo, i = a[ini], ini
    for j in range(ini + 1, fim + 1):
        conta["comparacoes"] += 1
        if a[j] < pivo:
            i += 1
            a[i], a[j] = a[j], a[i]
    a[ini], a[i] = a[i], a[ini]
    quick(a, ini, i - 1, sortear, nivel + 1, conta)
    quick(a, i + 1, fim, sortear, nivel + 1, conta)


def rodar(sortear):
    a = list(range(100))  # JÁ ordenada
    conta = {"comparacoes": 0, "pilha": 0, "sorteio": Sorteio(42)}
    quick(a, 0, 99, sortear, 1, conta)
    return f"{conta['comparacoes']} comparações, pilha {conta['pilha']}"


print("100 itens já em ordem")
print(f"pivô = primeiro: {rodar(False)}")
print(f"pivô sorteado:   {rodar(True)}")
```

```output
100 itens já em ordem
pivô = primeiro: 4950 comparações, pilha 100
pivô sorteado:   659 comparações, pilha 13
```

```notes
2 = "Sorteio do Java, para bater com a tabela."
21 = "Pivô ruim: 100 chamadas esperam juntas."
26 = "O sorteado vai para o começo."
```

```go name=pivo_sorteado.go
package main

import "fmt"

// mesma receita do java.util.Random, com semente fixa
type sorteio struct{ estado uint64 }

const mascara = 1<<48 - 1

func novoSorteio(semente uint64) *sorteio {
	return &sorteio{(semente ^ 0x5DEECE66D) & mascara}
}

func (s *sorteio) proximo() int32 {
	s.estado = (s.estado*0x5DEECE66D + 0xB) & mascara
	return int32(s.estado >> 17)
}

// sorteia de 0 a limite - 1
func (s *sorteio) ate(limite int32) int32 {
	if limite&(limite-1) == 0 {
		return int32(int64(limite) * int64(s.proximo()) >> 31)
	}
	for {
		bits := s.proximo()
		resto := bits % limite
		if bits-resto+(limite-1) >= 0 {
			return resto
		}
	}
}

type contagem struct {
	comparacoes, pilhaMax int
	sorteio               *sorteio
}

func quick(a []int, sortear bool, nivel int, c *contagem) {
	c.pilhaMax = max(c.pilhaMax, nivel)
	if len(a) <= 1 {
		return
	}
	if sortear {
		p := c.sorteio.ate(int32(len(a)))
		a[0], a[p] = a[p], a[0]
	}
	pivo, i := a[0], 0
	for j := 1; j < len(a); j++ {
		c.comparacoes++
		if a[j] < pivo {
			i++
			a[i], a[j] = a[j], a[i]
		}
	}
	a[0], a[i] = a[i], a[0]
	quick(a[:i], sortear, nivel+1, c)
	quick(a[i+1:], sortear, nivel+1, c)
}

func rodar(sortear bool) string {
	a := make([]int, 100)
	for i := range a {
		a[i] = i // JA ordenada
	}
	c := &contagem{sorteio: novoSorteio(42)}
	quick(a, sortear, 1, c)
	return fmt.Sprintf("%d comparacoes, pilha %d", c.comparacoes, c.pilhaMax)
}

func main() {
	fmt.Println("100 itens ja em ordem")
	fmt.Println("pivo = primeiro:", rodar(false))
	fmt.Println("pivo sorteado:  ", rodar(true))
}
```

```output
100 itens ja em ordem
pivo = primeiro: 4950 comparacoes, pilha 100
pivo sorteado:   659 comparacoes, pilha 13
```

```notes
38 = "Em produção, uso `slices.Sort`, não um quicksort feito à mão."
39 = "Cada chamada dentro de outra soma um nível. Com o pivô ruim, são 100 chamadas esperando ao mesmo tempo."
45 = "Leva o sorteado para o começo; o resto do código não muda."
```

```typescript name=pivo-sorteado.ts
// mesma receita do java.util.Random, com semente fixa
function javaRandom(semente: bigint): (limite: number) => number {
  const mascara = (1n << 48n) - 1n;
  let estado = (semente ^ 0x5DEECE66Dn) & mascara;
  const proximo = () => {
    estado = (estado * 0x5DEECE66Dn + 0xBn) & mascara;
    return Number(estado >> 17n); // 31 bits
  };
  // sorteia de 0 a limite - 1
  return (limite) => {
    if ((limite & (limite - 1)) === 0)
      return Math.floor((limite * proximo()) / 2 ** 31);
    for (;;) {
      const bits = proximo();
      const resto = bits % limite;
      if (bits - resto + (limite - 1) < 2 ** 31) return resto;
    }
  };
}

let sortear = javaRandom(42n);
let comparacoes = 0;
let pilhaMax = 0;

function quick(
  a: number[],
  ini: number,
  fim: number,
  sorteado: boolean,
  nivel: number,
): void {
  pilhaMax = Math.max(pilhaMax, nivel);
  if (ini >= fim) return;
  if (sorteado) troca(a, ini, ini + sortear(fim - ini + 1));
  const pivo = a[ini];
  let i = ini;
  for (let j = ini + 1; j <= fim; j++) {
    comparacoes++;
    if (a[j] < pivo) troca(a, ++i, j);
  }
  troca(a, ini, i);
  quick(a, ini, i - 1, sorteado, nivel + 1);
  quick(a, i + 1, fim, sorteado, nivel + 1);
}

function troca(a: number[], x: number, y: number): void {
  [a[x], a[y]] = [a[y], a[x]];
}

function rodar(sorteado: boolean): string {
  const emOrdem = Array.from({ length: 100 }, (_, i) => i);
  comparacoes = pilhaMax = 0;
  sortear = javaRandom(42n);
  quick(emOrdem, 0, 99, sorteado, 1); // JA ordenada
  return `${comparacoes} comparacoes, pilha ${pilhaMax}`;
}

console.log("100 itens ja em ordem");
console.log(`pivo = primeiro: ${rodar(false)}`);
console.log(`pivo sorteado:   ${rodar(true)}`);
```

```output
100 itens ja em ordem
pivo = primeiro: 4950 comparacoes, pilha 100
pivo sorteado:   659 comparacoes, pilha 13
```

```notes
2 = "`Math.random` não aceita semente: uso a receita do Java."
34 = "O sorteado vai para o começo."
43 = "Pivô ruim: 100 chamadas esperam juntas."
```

```kotlin name=pivo_sorteado.kt
import java.util.Random

var comparacoes = 0
var pilhaMax = 0
val sorteio = Random(42)

fun quick(a: IntArray, lo: Int, hi: Int, sortear: Boolean, nivel: Int) {
    pilhaMax = maxOf(pilhaMax, nivel)
    if (lo >= hi) return
    if (sortear) trocar(a, lo, lo + sorteio.nextInt(hi - lo + 1))
    val pivo = a[lo]
    var i = lo
    for (j in lo + 1..hi) {
        comparacoes++
        if (a[j] < pivo) trocar(a, ++i, j)
    }
    trocar(a, lo, i)
    quick(a, lo, i - 1, sortear, nivel + 1)
    quick(a, i + 1, hi, sortear, nivel + 1)
}

fun trocar(a: IntArray, x: Int, y: Int) {
    val t = a[x]
    a[x] = a[y]
    a[y] = t
}

fun rodar(sortear: Boolean): String {
    val a = IntArray(100) { it }
    comparacoes = 0
    pilhaMax = 0
    quick(a, 0, 99, sortear, 1) // JA ordenada
    return "$comparacoes comparacoes, pilha $pilhaMax"
}

fun main() {
    println("100 itens ja em ordem")
    println("pivo = primeiro: ${rodar(false)}")
    println("pivo sorteado:  ${rodar(true)}")
}
```

```output
100 itens ja em ordem
pivo = primeiro: 4950 comparacoes, pilha 100
pivo sorteado:  659 comparacoes, pilha 13
```

```notes
8 = "Cada chamada dentro de outra soma um nível. Com o pivô ruim, são 100 chamadas esperando ao mesmo tempo."
10 = "Leva o sorteado para o começo; o resto do código não muda."
```

```php name=pivo_sorteado.php
<?php

declare(strict_types=1);

use Random\Engine\Mt19937;
use Random\Randomizer;

/**
 * @param array<int, int> $a
 * @param array{comparacoes: int, maiorPilha: int} $dados
 */
function quick(array &$a, int $lo, int $hi, ?Randomizer $sorteio,
    array &$dados, int $nivel): void
{
    $dados['maiorPilha'] = max($dados['maiorPilha'], $nivel);
    if ($lo >= $hi) {
        return;
    }
    if ($sorteio !== null) {
        $sorteado = $sorteio->getInt($lo, $hi);
        [$a[$lo], $a[$sorteado]] = [$a[$sorteado], $a[$lo]];
    }
    $pivo = $a[$lo];
    $i = $lo;
    for ($j = $lo + 1; $j <= $hi; $j++) {
        $dados['comparacoes']++;
        if ($a[$j] < $pivo) {
            $i++;
            [$a[$i], $a[$j]] = [$a[$j], $a[$i]];
        }
    }
    [$a[$lo], $a[$i]] = [$a[$i], $a[$lo]];
    quick($a, $lo, $i - 1, $sorteio, $dados, $nivel + 1);
    quick($a, $i + 1, $hi, $sorteio, $dados, $nivel + 1);
}

function rodar(?Randomizer $sorteio): string
{
    $a = range(0, 99);
    $dados = ['comparacoes' => 0, 'maiorPilha' => 0];
    quick($a, 0, 99, $sorteio, $dados, 1); // JA ordenada
    return "{$dados['comparacoes']} comparacoes, stack {$dados['maiorPilha']}";
}

echo "100 itens ja em ordem\n";
echo "pivo = primeiro: ", rodar(null), "\n";
echo "pivo sorteado:   ", rodar(new Randomizer(new Mt19937(12))), "\n";
```

```output
100 itens ja em ordem
pivo = primeiro: 4950 comparacoes, stack 100
pivo sorteado:   659 comparacoes, stack 13
```

```notes
15 = "Cada chamada dentro de outra soma um nível. No pivô ruim, são 100 chamadas esperando ao mesmo tempo."
21 = "Leva o sorteado para o começo; o resto do código não muda."
47 = "Uma semente fixa faz o sorteio se repetir a cada execução."
```

```cpp name=pivo_sorteado.cpp
#include <algorithm>
#include <format>
#include <numeric>
#include <print>
#include <random>
#include <string>
#include <utility>
#include <vector>

long long comparacoes = 0;
int pilha_max = 0;
std::mt19937 sorteio{328};

void quick(std::vector<int>& a, int ini, int fim, bool sortear, int nivel) {
    pilha_max = std::max(pilha_max, nivel);
    if (ini >= fim) {
        return;
    }
    if (sortear) {
        std::uniform_int_distribution<int> escolha(ini, fim);
        std::swap(a[ini], a[escolha(sorteio)]);
    }
    int pivo = a[ini];
    int i = ini;
    for (int j = ini + 1; j <= fim; ++j) {
        ++comparacoes;
        if (a[j] < pivo) {
            std::swap(a[++i], a[j]);
        }
    }
    std::swap(a[ini], a[i]);
    quick(a, ini, i - 1, sortear, nivel + 1);
    quick(a, i + 1, fim, sortear, nivel + 1);
}

std::string rodar(bool sortear) {
    std::vector<int> a(100);
    std::iota(a.begin(), a.end(), 0);
    comparacoes = 0;
    pilha_max = 0;
    quick(a, 0, 99, sortear, 1); // JA ordenada
    return std::format("{} comparacoes, pilha {}", comparacoes, pilha_max);
}

int main() {
    std::println("100 itens ja em ordem");
    std::println("pivo = primeiro: {}", rodar(false));
    std::println("pivo sorteado:   {}", rodar(true));
}
```

```output
100 itens ja em ordem
pivo = primeiro: 4950 comparacoes, pilha 100
pivo sorteado:   659 comparacoes, pilha 13
```

```notes
12 = "Semente fixa: toda execução sorteia os mesmos pivôs."
15 = "`nivel` registra quantas chamadas esperavam ao mesmo tempo."
21 = "Troca o sorteado para o começo; o resto do código não muda."
```

## incidente-pilha.log

{{quiz:c2-incident-1}}

# Intercalar e o custo fixo

- Merge sort: divido ao meio até sobrar 1 item e junto duas metades ordenadas pegando sempre o menor dos topos.
- São log n níveis de junção, cada um passando por n itens: O(n log n) em qualquer entrada, com uma mesa extra do tamanho da lista.
- No empate, pego da esquerda, e a ordenação fica estável.
- Com o mesmo Big O, decide o custo de cada passo: o quicksort não copia e costuma ganhar; o merge sort ganha em garantia, estabilidade, lista ligada e dados fora da memória.

## ideia.md

```md
# Intercalar e o custo fixo
- **Merge sort**: pilha de provas. Divido ao meio até sobrar 1 prova em cada monte.
- **Intercalar**: olho o topo de dois montes ordenados e pego sempre o menor.
- São **log n** níveis de junção, cada um passando por n itens: **O(n log n) sempre**.
- Precisa de uma **mesa extra** do tamanho da lista: O(n) de memória.
- No empate, pego da esquerda: a ordenação fica **estável**.
- Mesmo Big O? Decide o **custo fixo** de cada passo. O quicksort não copia para a mesa e lê vizinhos: costuma ganhar.
```

```notes
7 = "Duas pessoas leem a mesma lista; uma espera 1 s antes de cada nome. Mesmo número de passos, tempos diferentes."
```

```panel
kind = "table"
title = "Os 4 eixos que o entrevistador quer"
caption = "A inserção é quase O(n) em lista quase em ordem: por isso ela vive dentro dos sorts profissionais."
header = ["", "Média", "Pior caso", "Memória extra", "Estável"]
rows = [
  ["quicksort sorteado", "n log n", "n², quase impossível", "só a pilha", "não"],
  ["merge sort", "n log n", "n log n", "O(n)", "sim"],
  ["seleção", "n²", "n²", "nenhuma", "não"],
  ["inserção", "n²", "n²", "nenhuma", "sim"],
]
```

## MergeSort.java

```java
import java.util.*;

public class MergeSort {
    static long escritas;

    static void mergeSort(int[] a, int[] mesa,
                          int ini, int fim) {
        if (fim <= ini) return; // 1 item
        int meio = (ini + fim) / 2;
        mergeSort(a, mesa, ini, meio);
        mergeSort(a, mesa, meio + 1, fim);
        intercala(a, mesa, ini, meio, fim);
    }

    static void intercala(int[] a, int[] mesa,
                          int ini, int meio, int fim) {
        for (int k = ini; k <= fim; k++) {
            mesa[k] = a[k]; // copia para a mesa
            escritas++;
        }
        int i = ini, j = meio + 1;
        for (int k = ini; k <= fim; k++) {
            escritas++;
            if (i > meio) a[k] = mesa[j++];
            else if (j > fim) a[k] = mesa[i++];
            else if (mesa[j] < mesa[i])
                a[k] = mesa[j++];
            else a[k] = mesa[i++]; // empate: esquerda
        }
    }

    static Random sorteio = new Random(42);

    static void quick(int[] a, int ini, int fim) {
        if (ini >= fim) return;
        troca(a, ini,
            ini + sorteio.nextInt(fim - ini + 1));
        int pivo = a[ini], i = ini;
        for (int j = ini + 1; j <= fim; j++)
            if (a[j] < pivo) troca(a, ++i, j);
        troca(a, ini, i);
        quick(a, ini, i - 1);
        quick(a, i + 1, fim);
    }

    static void troca(int[] a, int x, int y) {
        int t = a[x]; a[x] = a[y]; a[y] = t;
        escritas += 2;
    }

    public static void main(String[] args) {
        int[] oito = {38, 27, 43, 3, 9, 82, 10, 3};
        mergeSort(oito, new int[8], 0, 7);
        System.out.println(Arrays.toString(oito));

        int[] m = new int[2000];
        for (int i = 0; i < m.length; i++) m[i] = i;
        var r = new Random(7);
        for (int i = m.length - 1; i > 0; i--)
            troca(m, i, r.nextInt(i + 1));
        int[] q = m.clone();

        escritas = 0;
        mergeSort(m, new int[m.length], 0, 1999);
        System.out.println("merge sort: " + escritas
            + " escritas");
        escritas = 0;
        quick(q, 0, 1999);
        System.out.println("quicksort:  " + escritas
            + " escritas");
    }
}
```

```output
[3, 3, 9, 10, 27, 38, 43, 82]
merge sort: 43904 escritas
quicksort:  28672 escritas
```

```notes
18 = "Cada nível copia n itens para a mesa e de volta: é aqui que mora o custo fixo."
28 = "É isso que faz o merge sort estável: no empate, o da esquerda, que veio antes, sai primeiro."
```

```rust name=merge_sort.rs
// mesma receita do java.util.Random, com semente fixa
struct Sorteio(u64);

impl Sorteio {
    const MASCARA: u64 = (1 << 48) - 1;

    fn new(semente: u64) -> Self {
        Sorteio((semente ^ 0x5DEECE66D) & Self::MASCARA)
    }

    fn proximo(&mut self, bits: u32) -> i32 {
        self.0 = (self.0.wrapping_mul(0x5DEECE66D).wrapping_add(0xB)) & Self::MASCARA;
        (self.0 >> (48 - bits)) as i32
    }

    // sorteia de 0 a limite - 1
    fn ate(&mut self, limite: i32) -> i32 {
        if limite & (limite - 1) == 0 {
            return ((limite as i64 * self.proximo(31) as i64) >> 31) as i32;
        }
        loop {
            let bits = self.proximo(31);
            let resto = bits % limite;
            if bits.wrapping_sub(resto).wrapping_add(limite - 1) >= 0 {
                return resto;
            }
        }
    }
}

fn merge_sort(a: &mut [u32], mesa: &mut [u32], escritas: &mut u64) {
    if a.len() <= 1 {
        return; // 1 item
    }
    let meio = a.len() / 2;
    merge_sort(&mut a[..meio], &mut mesa[..meio], escritas);
    merge_sort(&mut a[meio..], &mut mesa[meio..], escritas);
    intercala(a, mesa, meio, escritas);
}

fn intercala(a: &mut [u32], mesa: &mut [u32], meio: usize, escritas: &mut u64) {
    mesa.copy_from_slice(a); // copia para a mesa
    *escritas += a.len() as u64;
    let (mut i, mut j) = (0, meio);
    for k in 0..a.len() {
        *escritas += 1;
        if i == meio {
            a[k] = mesa[j];
            j += 1;
        } else if j == a.len() {
            a[k] = mesa[i];
            i += 1;
        } else if mesa[j] < mesa[i] {
            a[k] = mesa[j];
            j += 1;
        } else {
            a[k] = mesa[i]; // empate: esquerda
            i += 1;
        }
    }
}

fn troca(a: &mut [u32], x: usize, y: usize, escritas: &mut u64) {
    a.swap(x, y);
    *escritas += 2;
}

fn quick(a: &mut [u32], sorteio: &mut Sorteio, escritas: &mut u64) {
    if a.len() <= 1 {
        return;
    }
    let p = sorteio.ate(a.len() as i32) as usize;
    troca(a, 0, p, escritas);
    let pivo = a[0];
    let mut i = 0;
    for j in 1..a.len() {
        if a[j] < pivo {
            i += 1;
            troca(a, i, j, escritas);
        }
    }
    troca(a, 0, i, escritas);
    let (esq, dir) = a.split_at_mut(i);
    quick(esq, sorteio, escritas);
    quick(&mut dir[1..], sorteio, escritas);
}

fn main() {
    let mut escritas = 0;
    let mut oito = [38, 27, 43, 3, 9, 82, 10, 3];
    merge_sort(&mut oito, &mut [0; 8], &mut escritas);
    println!("{oito:?}");

    let mut m: Vec<u32> = (0..2000).collect();
    let mut r = Sorteio::new(7);
    for i in (1..m.len()).rev() {
        let j = r.ate(i as i32 + 1) as usize;
        troca(&mut m, i, j, &mut escritas);
    }
    let mut q = m.clone();

    escritas = 0;
    let mut mesa = vec![0; m.len()];
    merge_sort(&mut m, &mut mesa, &mut escritas);
    println!("merge sort: {escritas} escritas");
    escritas = 0;
    quick(&mut q, &mut Sorteio::new(42), &mut escritas);
    println!("quicksort:  {escritas} escritas");
}
```

```output
[3, 3, 9, 10, 27, 38, 43, 82]
merge sort: 43904 escritas
quicksort:  28672 escritas
```

```notes
42 = "Cada nível copia n itens para a mesa e de volta: é aqui que mora o custo fixo."
57 = "É isso que faz o merge sort estável: no empate, o da esquerda, que veio antes, sai primeiro."
```

```python name=merge_sort.py
# mesma receita do java.util.Random, com semente fixa
class Sorteio:
    def __init__(self, semente):
        self.estado = (semente ^ 0x5DEECE66D) & (2**48 - 1)

    def _proximo(self):
        self.estado = (self.estado * 0x5DEECE66D + 0xB) & (2**48 - 1)
        return self.estado >> 17

    def abaixo_de(self, limite):  # sorteia de 0 a limite - 1
        if limite & (limite - 1) == 0:
            return (limite * self._proximo()) >> 31
        while True:
            bits = self._proximo()
            resto = bits % limite
            if bits - resto + limite - 1 < 2**31:
                return resto


def merge_sort(a, mesa, ini, fim, escritas):
    if fim <= ini:
        return  # 1 item
    meio = (ini + fim) // 2
    merge_sort(a, mesa, ini, meio, escritas)
    merge_sort(a, mesa, meio + 1, fim, escritas)
    intercala(a, mesa, ini, meio, fim, escritas)


def intercala(a, mesa, ini, meio, fim, escritas):
    mesa[ini : fim + 1] = a[ini : fim + 1]  # copia para a mesa
    escritas[0] += fim - ini + 1
    i, j = ini, meio + 1
    for k in range(ini, fim + 1):
        escritas[0] += 1
        if i > meio or (j <= fim and mesa[j] < mesa[i]):
            a[k], j = mesa[j], j + 1
        else:
            a[k], i = mesa[i], i + 1  # empate: esquerda


def troca(a, x, y, escritas):
    a[x], a[y] = a[y], a[x]
    escritas[0] += 2


def quick(a, ini, fim, sorteio, escritas):
    if ini >= fim:
        return
    troca(a, ini, ini + sorteio.abaixo_de(fim - ini + 1), escritas)
    pivo, i = a[ini], ini
    for j in range(ini + 1, fim + 1):
        if a[j] < pivo:
            i += 1
            troca(a, i, j, escritas)
    troca(a, ini, i, escritas)
    quick(a, ini, i - 1, sorteio, escritas)
    quick(a, i + 1, fim, sorteio, escritas)


oito = [38, 27, 43, 3, 9, 82, 10, 3]
merge_sort(oito, [0] * 8, 0, 7, [0])
print(oito)

m = list(range(2000))
r = Sorteio(7)
for i in range(len(m) - 1, 0, -1):
    troca(m, i, r.abaixo_de(i + 1), [0])
q = m.copy()

escritas = [0]
merge_sort(m, [0] * len(m), 0, 1999, escritas)
print(f"merge sort: {escritas[0]} escritas")
escritas = [0]
quick(q, 0, 1999, Sorteio(42), escritas)
print(f"quicksort:  {escritas[0]} escritas")
```

```output
[3, 3, 9, 10, 27, 38, 43, 82]
merge sort: 43904 escritas
quicksort:  28672 escritas
```

```notes
30 = "Cada nível copia n itens para a mesa e de volta: é aqui que mora o custo fixo."
38 = "No empate, sai o da esquerda, que veio antes: o merge sort fica estável."
```

```go name=merge_sort.go
package main

import "fmt"

// mesma receita do java.util.Random, com semente fixa
type sorteio struct{ estado uint64 }

const mascara = 1<<48 - 1

func novoSorteio(semente uint64) *sorteio {
	return &sorteio{(semente ^ 0x5DEECE66D) & mascara}
}

func (s *sorteio) proximo() int32 {
	s.estado = (s.estado*0x5DEECE66D + 0xB) & mascara
	return int32(s.estado >> 17)
}

// sorteia de 0 a limite - 1
func (s *sorteio) ate(limite int32) int32 {
	if limite&(limite-1) == 0 {
		return int32(int64(limite) * int64(s.proximo()) >> 31)
	}
	for {
		bits := s.proximo()
		resto := bits % limite
		if bits-resto+(limite-1) >= 0 {
			return resto
		}
	}
}

var escritas int

func mergeSort(a, mesa []int) {
	if len(a) <= 1 {
		return // 1 item
	}
	meio := len(a) / 2
	mergeSort(a[:meio], mesa[:meio])
	mergeSort(a[meio:], mesa[meio:])
	intercala(a, mesa, meio)
}

func intercala(a, mesa []int, meio int) {
	escritas += copy(mesa, a) // copia para a mesa
	i, j := 0, meio
	for k := range a {
		escritas++
		switch {
		case i == meio:
			a[k] = mesa[j]
			j++
		case j == len(a):
			a[k] = mesa[i]
			i++
		case mesa[j] < mesa[i]:
			a[k] = mesa[j]
			j++
		default:
			a[k] = mesa[i] // empate: esquerda
			i++
		}
	}
}

func troca(a []int, x, y int) {
	a[x], a[y] = a[y], a[x]
	escritas += 2
}

func quick(a []int, s *sorteio) {
	if len(a) <= 1 {
		return
	}
	troca(a, 0, int(s.ate(int32(len(a)))))
	pivo, i := a[0], 0
	for j := 1; j < len(a); j++ {
		if a[j] < pivo {
			i++
			troca(a, i, j)
		}
	}
	troca(a, 0, i)
	quick(a[:i], s)
	quick(a[i+1:], s)
}

func main() {
	oito := []int{38, 27, 43, 3, 9, 82, 10, 3}
	mergeSort(oito, make([]int, 8))
	fmt.Println(oito)

	m := make([]int, 2000)
	for i := range m {
		m[i] = i
	}
	r := novoSorteio(7)
	for i := len(m) - 1; i > 0; i-- {
		troca(m, i, int(r.ate(int32(i+1))))
	}
	q := append([]int(nil), m...)

	escritas = 0
	mergeSort(m, make([]int, len(m)))
	fmt.Println("merge sort:", escritas, "escritas")
	escritas = 0
	quick(q, novoSorteio(42))
	fmt.Println("quicksort: ", escritas, "escritas")
}
```

```output
[3 3 9 10 27 38 43 82]
merge sort: 43904 escritas
quicksort:  28672 escritas
```

```notes
46 = "Cada nível copia n itens para a mesa e de volta: é aqui que mora o custo fixo."
60 = "É isso que faz o merge sort estável: no empate, o da esquerda, que veio antes, sai primeiro."
```

```typescript name=merge-sort.ts
let escritas = 0;

function mergeSort(
  a: number[],
  mesa: number[],
  ini: number,
  fim: number,
): void {
  if (fim <= ini) return; // 1 item
  const meio = Math.floor((ini + fim) / 2);
  mergeSort(a, mesa, ini, meio);
  mergeSort(a, mesa, meio + 1, fim);
  intercala(a, mesa, ini, meio, fim);
}

function intercala(
  a: number[],
  mesa: number[],
  ini: number,
  meio: number,
  fim: number,
): void {
  for (let k = ini; k <= fim; k++) {
    mesa[k] = a[k]; // copia para a mesa
    escritas++;
  }
  let i = ini;
  let j = meio + 1;
  for (let k = ini; k <= fim; k++) {
    escritas++;
    if (i > meio) a[k] = mesa[j++];
    else if (j > fim) a[k] = mesa[i++];
    else if (mesa[j] < mesa[i]) a[k] = mesa[j++];
    else a[k] = mesa[i++]; // empate: esquerda
  }
}

// mesma receita do java.util.Random, com semente fixa
function javaRandom(semente: bigint): (limite: number) => number {
  const mascara = (1n << 48n) - 1n;
  let estado = (semente ^ 0x5DEECE66Dn) & mascara;
  const proximo = () => {
    estado = (estado * 0x5DEECE66Dn + 0xBn) & mascara;
    return Number(estado >> 17n); // 31 bits
  };
  // sorteia de 0 a limite - 1
  return (limite) => {
    if ((limite & (limite - 1)) === 0)
      return Math.floor((limite * proximo()) / 2 ** 31);
    for (;;) {
      const bits = proximo();
      const resto = bits % limite;
      if (bits - resto + (limite - 1) < 2 ** 31) return resto;
    }
  };
}

let sortear = javaRandom(42n);

function troca(a: number[], x: number, y: number): void {
  [a[x], a[y]] = [a[y], a[x]];
  escritas += 2;
}

function quick(a: number[], ini: number, fim: number): void {
  if (ini >= fim) return;
  troca(a, ini, ini + sortear(fim - ini + 1));
  const pivo = a[ini];
  let i = ini;
  for (let j = ini + 1; j <= fim; j++) {
    if (a[j] < pivo) troca(a, ++i, j);
  }
  troca(a, ini, i);
  quick(a, ini, i - 1);
  quick(a, i + 1, fim);
}

const oito = [38, 27, 43, 3, 9, 82, 10, 3];
mergeSort(oito, [], 0, 7);
console.log(oito);

const listaM = Array.from({ length: 2000 }, (_, i) => i);
sortear = javaRandom(7n);
for (let i = listaM.length - 1; i > 0; i--) troca(listaM, i, sortear(i + 1));
const listaQ = [...listaM];

escritas = 0;
mergeSort(listaM, [], 0, 1999);
console.log(`merge sort: ${escritas} escritas`);
escritas = 0;
sortear = javaRandom(42n);
quick(listaQ, 0, 1999);
console.log(`quicksort:  ${escritas} escritas`);
```

```output
[
   3,  3,  9, 10,
  27, 38, 43, 82
]
merge sort: 43904 escritas
quicksort:  28672 escritas
```

```notes
24 = "Cada nível copia n itens para a mesa e de volta: é aqui que mora o custo fixo."
34 = "É isto que deixa o merge sort estável: no empate, sai primeiro o da esquerda, que chegou antes."
```

```kotlin name=merge_sort.kt
import java.util.Random

var escritas = 0L
val sorteio = Random(42)

fun mergeSort(a: IntArray, mesa: IntArray, lo: Int, hi: Int) {
    if (hi <= lo) return // 1 item
    val meio = (lo + hi) / 2
    mergeSort(a, mesa, lo, meio)
    mergeSort(a, mesa, meio + 1, hi)
    juntar(a, mesa, lo, meio, hi)
}

fun juntar(a: IntArray, mesa: IntArray, lo: Int, meio: Int, hi: Int) {
    for (k in lo..hi) {
        mesa[k] = a[k] // copia para a mesa
        escritas++
    }
    var i = lo
    var j = meio + 1
    for (k in lo..hi) {
        escritas++
        if (i > meio) a[k] = mesa[j++]
        else if (j > hi) a[k] = mesa[i++]
        else if (mesa[j] < mesa[i]) a[k] = mesa[j++]
        else a[k] = mesa[i++] // empate: esquerda
    }
}

fun quick(a: IntArray, lo: Int, hi: Int) {
    if (lo >= hi) return
    trocar(a, lo, lo + sorteio.nextInt(hi - lo + 1))
    val pivo = a[lo]
    var i = lo
    for (j in lo + 1..hi)
        if (a[j] < pivo) trocar(a, ++i, j)
    trocar(a, lo, i)
    quick(a, lo, i - 1)
    quick(a, i + 1, hi)
}

fun trocar(a: IntArray, x: Int, y: Int) {
    val t = a[x]
    a[x] = a[y]
    a[y] = t
    escritas += 2
}

fun main() {
    val oito = intArrayOf(38, 27, 43, 3, 9, 82, 10, 3)
    mergeSort(oito, IntArray(8), 0, 7)
    println(oito.contentToString())

    val m = IntArray(2000) { it }
    val r = Random(7)
    for (i in m.size - 1 downTo 1) trocar(m, i, r.nextInt(i + 1))
    val q = m.copyOf()

    escritas = 0
    mergeSort(m, IntArray(m.size), 0, 1999)
    println("merge sort: $escritas escritas")
    escritas = 0
    quick(q, 0, 1999)
    println("quicksort:  $escritas escritas")
}
```

```output
[3, 3, 9, 10, 27, 38, 43, 82]
merge sort: 43904 escritas
quicksort:  28672 escritas
```

```notes
16 = "Cada nível copia n itens para a mesa e de volta: é aqui que mora o custo fixo."
26 = "É isso que faz o merge sort estável: no empate, o da esquerda, que veio antes, sai primeiro."
```

```php name=merge_sort.php
<?php

declare(strict_types=1);

use Random\Engine\Mt19937;
use Random\Randomizer;

/**
 * @param array<int, int> $a
 * @param array<int, int> $mesa
 */
function mergeSort(array &$a, array &$mesa, int $lo, int $hi,
    int &$escritas): void
{
    if ($hi <= $lo) {
        return; // 1 item so
    }
    $meio = intdiv($lo + $hi, 2);
    mergeSort($a, $mesa, $lo, $meio, $escritas);
    mergeSort($a, $mesa, $meio + 1, $hi, $escritas);
    intercalar($a, $mesa, $lo, $meio, $hi, $escritas);
}

/**
 * @param array<int, int> $a
 * @param array<int, int> $mesa
 */
function intercalar(array &$a, array &$mesa, int $lo, int $meio, int $hi,
    int &$escritas): void
{
    for ($k = $lo; $k <= $hi; $k++) {
        $mesa[$k] = $a[$k]; // copia para a mesa
        $escritas++;
    }
    $i = $lo;
    $j = $meio + 1;
    for ($k = $lo; $k <= $hi; $k++) {
        $escritas++;
        if ($i > $meio) {
            $a[$k] = $mesa[$j++];
        } elseif ($j > $hi) {
            $a[$k] = $mesa[$i++];
        } elseif ($mesa[$j] < $mesa[$i]) {
            $a[$k] = $mesa[$j++];
        } else {
            $a[$k] = $mesa[$i++]; // empate: esquerda
        }
    }
}

/** @param array<int, int> $a */
function quick(array &$a, int $lo, int $hi, Randomizer $sorteio,
    int &$escritas): void
{
    if ($lo >= $hi) {
        return;
    }
    trocar($a, $lo, $sorteio->getInt($lo, $hi), $escritas);
    $pivo = $a[$lo];
    $i = $lo;
    for ($j = $lo + 1; $j <= $hi; $j++) {
        if ($a[$j] < $pivo) {
            trocar($a, ++$i, $j, $escritas);
        }
    }
    trocar($a, $lo, $i, $escritas);
    quick($a, $lo, $i - 1, $sorteio, $escritas);
    quick($a, $i + 1, $hi, $sorteio, $escritas);
}

/** @param array<int, int> $a */
function trocar(array &$a, int $x, int $y, int &$escritas): void
{
    [$a[$x], $a[$y]] = [$a[$y], $a[$x]];
    $escritas += 2;
}

$oito = [38, 27, 43, 3, 9, 82, 10, 3];
$mesa = $oito;
$escritas = 0;
mergeSort($oito, $mesa, 0, 7, $escritas);
echo "[", implode(", ", $oito), "]\n";

$m = range(0, 1999);
$embaralhador = new Randomizer(new Mt19937(7));
for ($i = count($m) - 1; $i > 0; $i--) {
    trocar($m, $i, $embaralhador->getInt(0, $i), $escritas);
}
$q = $m; // atribuir um array copia

$escritas = 0;
$mesa = $m;
mergeSort($m, $mesa, 0, 1999, $escritas);
echo "merge sort: $escritas escritas\n";
$escritas = 0;
quick($q, 0, 1999, new Randomizer(new Mt19937(3397)), $escritas);
echo "quicksort:  $escritas escritas\n";
```

```output
[3, 3, 9, 10, 27, 38, 43, 82]
merge sort: 43904 escritas
quicksort:  28672 escritas
```

```notes
32 = "Cada nível copia n itens para a mesa e de volta: é aqui que o custo fixo mora."
46 = "É isso que faz o merge sort estável: no empate, sai primeiro o da esquerda, que veio antes."
```

```cpp name=merge_sort.cpp
#include <algorithm>
#include <numeric>
#include <print>
#include <random>
#include <utility>
#include <vector>

long long escritas = 0;

void intercala(std::vector<int>& a, std::vector<int>& mesa, int ini, int meio, int fim) {
    for (int k = ini; k <= fim; ++k) {
        mesa[k] = a[k]; // copia para a mesa
        ++escritas;
    }
    int i = ini;
    int j = meio + 1;
    for (int k = ini; k <= fim; ++k) {
        ++escritas;
        if (i > meio) {
            a[k] = mesa[j++];
        } else if (j > fim) {
            a[k] = mesa[i++];
        } else if (mesa[j] < mesa[i]) {
            a[k] = mesa[j++];
        } else {
            a[k] = mesa[i++]; // empate: esquerda
        }
    }
}

void merge_sort(std::vector<int>& a, std::vector<int>& mesa, int ini, int fim) {
    if (fim <= ini) {
        return; // 1 item
    }
    int meio = (ini + fim) / 2;
    merge_sort(a, mesa, ini, meio);
    merge_sort(a, mesa, meio + 1, fim);
    intercala(a, mesa, ini, meio, fim);
}

std::mt19937 sorteio{2361};

void troca(std::vector<int>& a, int x, int y) {
    std::swap(a[x], a[y]);
    escritas += 2;
}

void quick(std::vector<int>& a, int ini, int fim) {
    if (ini >= fim) {
        return;
    }
    std::uniform_int_distribution<int> escolha(ini, fim);
    troca(a, ini, escolha(sorteio));
    int pivo = a[ini];
    int i = ini;
    for (int j = ini + 1; j <= fim; ++j) {
        if (a[j] < pivo) {
            troca(a, ++i, j);
        }
    }
    troca(a, ini, i);
    quick(a, ini, i - 1);
    quick(a, i + 1, fim);
}

int main() {
    std::vector<int> oito{38, 27, 43, 3, 9, 82, 10, 3};
    std::vector<int> mesa(8);
    merge_sort(oito, mesa, 0, 7);
    std::println("{}", oito);

    std::vector<int> m(2000);
    std::iota(m.begin(), m.end(), 0);
    std::mt19937 r{7};
    std::ranges::shuffle(m, r);
    std::vector<int> q = m;

    mesa.resize(m.size());
    escritas = 0;
    merge_sort(m, mesa, 0, 1999);
    std::println("merge sort: {} escritas", escritas);
    escritas = 0;
    quick(q, 0, 1999);
    std::println("quicksort:  {} escritas", escritas);
}
```

```output
[3, 3, 9, 10, 27, 38, 43, 82]
merge sort: 43904 escritas
quicksort:  28672 escritas
```

```notes
12 = "Cada nível copia o seu trecho para `mesa` e de volta."
26 = "No empate sai o da esquerda: o merge sort continua estável."
45 = "`troca` conta duas escritas por troca."
```

```panel
kind = "bars"
title = "Escritas na mesma lista de 2.000 embaralhada"
caption = "Uma troca conta 2 escritas. O merge sort copia e devolve cada item em cada um dos ~11 níveis, em qualquer entrada."
items = [
  { label = "merge sort", value = 43904.0, color = "erro", text = "43.904" },
  { label = "quicksort sorteado", value = 28672.0, color = "ok", text = "28.672" },
]
```

# Ordenar no backend Java

- Arrays.sort(int[]) usa quicksort de dois pivôs, instável. Tanto faz: int iguais não se distinguem.
- List.sort, Collections.sort e Arrays.sort(Object[]) usam o TimSort: merge sort estável.
- Com sort estável, ordeno pelo secundário e depois pelo principal, ou uso thenComparing.
- ORDER BY sem desempate único: a paginação repete ou pula itens. Ponho o id no fim.
- Sort maior que o work_mem vai para o disco; com LIMIT, o PostgreSQL usa top-N heapsort.

## ideia.md

```md
# Dois algoritmos no mesmo Arrays.sort
- **Primitivos** (`int[]`, `long[]`): quicksort de dois pivôs. Rápido, no lugar, **instável**.
- **Objetos**: **TimSort**, merge sort **estável**, perto de O(n) em lista quase ordenada.
- **Estável**: e-mails por remetente, depois por data. No mesmo dia, seguem por remetente.
- Duas passadas: critério **secundário** antes, **principal** depois.
```

```notes
2 = "Tanto faz: ninguém sabe se dois 7 trocaram de lugar."
```

```panel
kind = "table"
title = "Qual sort roda"
header = ["Chamada", "Algoritmo", "Estável?"]
rows = [
  ["`Arrays.sort(int[])`", "quicksort de dois pivôs", "não"],
  ["`Arrays.sort(Object[])`", "TimSort", "sim"],
  ["`List.sort`, `Collections.sort`", "TimSort", "sim"],
]
```

## Pedidos.java

```java
import java.util.*;

public class Pedidos {
    record Pedido(String cliente, int dia) {}

    public static void main(String[] args) {
        var pedidos = new ArrayList<>(List.of(
            new Pedido("Bia", 12),
            new Pedido("Ana", 9),
            new Pedido("Bia", 3),
            new Pedido("Ana", 15),
            new Pedido("Caio", 1)));

        pedidos.sort(Comparator
            .comparing(Pedido::cliente)
            .thenComparingInt(Pedido::dia));

        for (var p : pedidos)
            System.out.println(p.cliente()
                + " dia " + p.dia());
    }
}
```

```output
Ana dia 9
Ana dia 15
Bia dia 3
Bia dia 12
Caio dia 1
```

```notes
14 = "`List.sort` é TimSort: estável."
16 = "Desempate explícito, sem depender de estabilidade. No banco, ORDER BY sem desempate devolve os empatados em ordem qualquer, que muda entre consultas."
```

## incidente-paginacao.log

{{quiz:c4-incident-1}}

## incidente-explain.log

{{quiz:c4-incident-2}}

# Ordenar no backend Rust {track=rust}

- `sort`, `sort_by` e `sort_by_key` são estáveis (merge sort adaptativo, com memória extra); `sort_unstable` ordena no lugar, sem alocar, e é instável. Tanto faz para `u32`: iguais não se distinguem.
- `sort()` pede `Ord`, e `f64` só tem `PartialOrd`: para floats uso `sort_by` com `total_cmp`.
- Com sort estável, ordeno pelo secundário e depois pelo principal, ou ponho os dois numa tupla em `sort_by_key`.
- ORDER BY sem desempate único: a paginação repete ou pula itens. Ponho o id no fim.
- Sort maior que o work_mem vai para o disco; com LIMIT, o PostgreSQL usa top-N heapsort.

## ideia.md

```md
# Dois sorts no mesmo slice
- **`sort`, `sort_by`, `sort_by_key`**: merge sort adaptativo, **estável**, com memória extra. Perto de O(n) em lista quase ordenada.
- **`sort_unstable`**: quicksort **no lugar**, sem alocar, **instável**.
- **Estável**: e-mails por remetente, depois por data. No mesmo dia, seguem por remetente.
- Duas passadas: critério **secundário** antes, **principal** depois.
- `sort()` pede **`Ord`**, a ordem total. `f64` só tem `PartialOrd`: o NaN não compara com ninguém.
```

```notes
2 = "O Java usa outro merge sort adaptativo, o TimSort."
3 = "Tanto faz para `u32`: ninguém sabe se dois 7 trocaram de lugar."
6 = "`sort()` num `Vec<f64>` nem compila. Com `sort_by(|a, b| a.total_cmp(b))`, o NaN ganha um lugar fixo."
```

```panel
kind = "table"
title = "Qual sort roda"
header = ["Chamada", "Algoritmo", "Estável?"]
rows = [
  ["`sort`, `sort_by`, `sort_by_key`", "merge sort adaptativo", "sim"],
  ["`sort_unstable`, `sort_unstable_by`", "quicksort no lugar", "não"],
]
```

## pedidos.rs

```rust
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Pedido {
    cliente: &'static str,
    dia: u32,
}

fn main() {
    let mut pedidos = vec![
        Pedido { cliente: "Bia", dia: 12 },
        Pedido { cliente: "Ana", dia: 9 },
        Pedido { cliente: "Bia", dia: 3 },
        Pedido { cliente: "Ana", dia: 15 },
        Pedido { cliente: "Caio", dia: 1 },
    ];

    // derive(Ord) compara campo a campo: cliente, depois dia
    pedidos.sort();

    for p in &pedidos {
        println!("{} dia {}", p.cliente, p.dia);
    }

    // f64 so tem PartialOrd (NaN): precisa de um criterio explicito
    let mut valores: Vec<f64> = vec![30.5, 12.0, 99.9, 45.25];
    valores.sort_by(|a, b| b.total_cmp(a));
    println!("{valores:?}");
}
```

```output
Ana dia 9
Ana dia 15
Bia dia 3
Bia dia 12
Caio dia 1
[99.9, 45.25, 30.5, 12.0]
```

```notes
17 = "`sort` é estável, mas aqui nem precisa: o `dia` é o 2º campo e desempata. No banco, sem desempate, os empatados saem em ordem qualquer."
25 = "`total_cmp` dá ordem total ao `f64`: o NaN ganha um lugar fixo, em vez de um `None` como no `partial_cmp`."
```

# Ordenação no backend Python {track=python}

- `sorted(x)` devolve uma lista nova; `list.sort()` ordena no lugar e devolve `None`. Os dois usam o Timsort: estável, com memória extra, e perto de O(n) em dados quase ordenados.
- `key=` diz o que comparar. Comparar `None` com número dá `TypeError`.
- Com ordenação estável, ordeno pela chave secundária e depois pela principal, ou uso uma tupla como chave.
- ORDER BY sem desempate único: a paginação repete ou pula itens. Ponho o id no fim.
- Sort maior que work_mem vai para o disco; com LIMIT, o PostgreSQL usa um top-N heapsort.

## ideia.md

```md
# Duas formas, um algoritmo
- **`sorted(x)`** cria uma lista nova; **`x.sort()`** muda a própria lista.
- O **Timsort** é um merge sort adaptativo e **estável**: aproveita trechos que já vêm em ordem.
- **Estável**: emails por remetente, depois por data. No mesmo dia, continuam por remetente.
- Duas passadas: primeiro a chave **secundária**, depois a **principal**.
- `key=` é calculada uma vez por item, e as comparações usam o resultado.
```

```notes
3 = "O Java usa o mesmo tipo de algoritmo para objetos."
```

```panel
kind = "table"
title = "Qual ordenação roda"
header = ["Chamada", "Resultado", "Estável?"]
rows = [
  ["`sorted(x)`", "lista nova", "sim"],
  ["`x.sort()`", "a própria lista", "sim"],
  ["`heapq.nlargest(n, x)`", "os n maiores", "empates como em `sorted`"],
]
```

## pedidos.py

```python
from dataclasses import dataclass


@dataclass(order=True)
class Pedido:
    cliente: str
    dia: int


pedidos = [
    Pedido("Bia", 12),
    Pedido("Ana", 9),
    Pedido("Bia", 3),
    Pedido("Ana", 15),
    Pedido("Caio", 1),
]

# order=True compara campo a campo: cliente, depois dia
for p in sorted(pedidos):
    print(f"{p.cliente} dia {p.dia}")

# None não se compara com número: a key decide onde ele fica
valores = [30.5, None, 99.9, 45.25]
valores.sort(key=lambda v: (v is None, -(v or 0)))
print(valores)
```

```output
Ana dia 9
Ana dia 15
Bia dia 3
Bia dia 12
Caio dia 1
[99.9, 45.25, 30.5, None]
```

```notes
4 = "Gera as comparações, campo a campo, na ordem da declaração."
24 = "A tupla põe os `None` no fim e os números do maior para o menor."
```
# Ordenar no backend Go {track=go}

- O Go não tem TimSort: o sort estável é o `slices.SortStableFunc`.
- ORDER BY pede desempate único, senão páginas repetem itens.
- Sort além do work_mem vai ao disco; LIMIT permite top-N heapsort.

## ideia.md

```md
# Duas famílias em `slices`
- **`slices.Sort`, `slices.SortFunc`**: **pdqsort** (pattern-defeating quicksort, quicksort que vence padrões), no lugar, **instável**.
- **`slices.SortStableFunc`**: **estável**, empates mantêm a ordem.
- Duas passadas: critério **secundário** antes, **principal** depois.
- `cmp.Compare` devolve negativo, zero ou positivo; `cmp.Or` encadeia chaves.
```

```panel
kind = "table"
title = "Qual sort"
header = ["Chamada", "Estável?"]
rows = [
  ["`slices.Sort`", "não"],
  ["`slices.SortFunc`", "não"],
  ["`slices.SortStableFunc`", "sim"],
]
```

## pedidos.go

```go
package main

import (
	"cmp"
	"fmt"
	"slices"
)

type pedido struct {
	cliente string
	dia     int
}

func main() {
	pedidos := []pedido{
		{"Bia", 12},
		{"Ana", 9},
		{"Bia", 3},
		{"Ana", 15},
		{"Caio", 1},
	}

	slices.SortFunc(pedidos, func(a, b pedido) int {
		return cmp.Or(
			cmp.Compare(a.cliente, b.cliente),
			cmp.Compare(a.dia, b.dia),
		)
	})

	for _, p := range pedidos {
		fmt.Println(p.cliente, "dia", p.dia)
	}
}
```

```output
Ana dia 9
Ana dia 15
Bia dia 3
Bia dia 12
Caio dia 1
```

```notes
23 = "Instável: a segunda chave ordena os empates."
24 = "Vale o primeiro resultado diferente de 0."
```

## incidente-busca.log

{{quiz:c4-incident-3}}

## incidente-relatorio.log

{{quiz:c4-incident-4}}

# Ordenação no backend Node {track=js-ts}

- `sort()` muda o array e o devolve; `toSorted()` devolve uma cópia. Os dois são estáveis.
- Números pedem `(a, b) => a - b`.
- Duas chaves: encadeio com `||`.
- ORDER BY sem desempate único repete ou pula itens na paginação.
- Acima do work_mem a ordenação vai para o disco; LIMIT permite top-N heapsort.

## ideia.md

```md
# Ordenar um array
- **`sort(compare)`** reordena o array; **`toSorted(compare)`** monta um novo.
- O V8 usa **TimSort**, **estável**.
- `compare(a, b)`: negativo põe a antes, positivo põe b antes, zero é empate.
- Sem `compare`, os itens são comparados como strings.
- `localeCompare` segue as regras de um idioma.
```

```panel
kind = "table"
title = "Qual chamada"
header = ["Chamada", "Devolve", "Estável?"]
rows = [
  ["`sort`", "o mesmo array", "sim"],
  ["`toSorted`", "um array novo", "sim"],
]
```

## pedidos.ts

```typescript
type Pedido = { cliente: string; dia: number };

const pedidos: Pedido[] = [
  { cliente: "Bia", dia: 12 },
  { cliente: "Ana", dia: 9 },
  { cliente: "Bia", dia: 3 },
  { cliente: "Ana", dia: 15 },
  { cliente: "Caio", dia: 1 },
];

const emOrdem = pedidos.toSorted(
  (a, b) => a.cliente.localeCompare(b.cliente, "pt-BR") || a.dia - b.dia,
);

for (const { cliente, dia } of emOrdem) console.log(`${cliente} dia ${dia}`);
console.log("o original ainda comeca com", pedidos[0].cliente);
console.log("sem comparacao:", [10, 9, 1].toSorted());
```

```output
Ana dia 9
Ana dia 15
Bia dia 3
Bia dia 12
Caio dia 1
o original ainda comeca com Bia
sem comparacao: [ 1, 10, 9 ]
```

```notes
12 = "Nomes empatados: o `localeCompare` dá 0 e o `||` passa para o dia."
17 = "Comparados como texto: '10' vem antes de '9'."
```

## incidente-catalogo.log

{{quiz:c4-incident-5}}

# Ordenar no backend Kotlin {track=kotlin}

- `sorted`, `sortedBy` e `sortedWith` devolvem uma lista nova; `sort`, `sortBy` e `sortWith` reordenam a própria `MutableList`. Em listas, todos são estáveis (TimSort na JVM); `IntArray.sort()` é um quicksort de dois pivôs, instável, e ints iguais não se distinguem.
- Duas chaves: `compareBy { }.thenBy { }`, com `compareByDescending` e `thenByDescending` para inverter uma delas. Ou duas passadas estáveis: a secundária antes, a principal depois.
- ORDER BY sem desempate único: a paginação repete ou pula itens. Ponho o id no fim.
- Sort maior que o work_mem vai para o disco; com LIMIT, o PostgreSQL usa top-N heapsort.

## ideia.md

```md
# Ordenar uma lista
- **`sorted…`** cria uma lista nova; **`sort…`** muda a própria `MutableList`.
- Na JVM, listas são ordenadas pelo **TimSort**, um merge sort **estável**, perto de O(n) em lista quase ordenada.
- **Estável**: e-mails por remetente, depois por data. No mesmo dia, seguem por remetente.
- Duas passadas: critério **secundário** antes, **principal** depois.
- `compareBy` diz a chave; `thenBy` desempata.
```

```notes
3 = "O Java usa o mesmo TimSort: na JVM, é ele que o Kotlin chama."
```

```panel
kind = "table"
title = "Qual sort roda"
header = ["Chamada", "Algoritmo", "Estável?"]
rows = [
  ["`sort`, `sortBy`, `sortWith` (lista)", "TimSort", "sim"],
  ["`sorted`, `sortedBy`, `sortedWith`", "TimSort, numa cópia", "sim"],
  ["`IntArray.sort()`", "quicksort de dois pivôs", "não"],
]
```

## pedidos.kt

```kotlin
data class Pedido(val cliente: String, val dia: Int)

fun main() {
    val pedidos = mutableListOf(
        Pedido("Bia", 12),
        Pedido("Ana", 9),
        Pedido("Bia", 3),
        Pedido("Ana", 15),
        Pedido("Caio", 1),
    )

    pedidos.sortWith(
        compareBy<Pedido> { it.cliente }
            .thenBy { it.dia },
    )

    for (p in pedidos) println("${p.cliente} dia ${p.dia}")
}
```

```output
Ana dia 9
Ana dia 15
Bia dia 3
Bia dia 12
Caio dia 1
```

```notes
12 = "`sortWith` reordena a própria lista, com TimSort: estável."
14 = "Desempate explícito, sem depender de estabilidade. No banco, ORDER BY sem desempate devolve os empatados em ordem qualquer, que muda entre consultas."
```

## incidente-placar.log

{{quiz:c4-incident-6}}

# Ordenar no backend PHP {track=php}

- `sort` e `usort` reordenam o array que você passa; desde o PHP 8.0 os dois são estáveis: empates mantêm a ordem.
- Duas chaves: compare dois arrays com `<=>` dentro do `usort`. Ou duas passadas estáveis: chave secundária primeiro, depois a principal.
- ORDER BY sem desempate único: a paginação repete ou pula itens. Ponho o id no fim.
- Ordenação maior que o work_mem vai para o disco; com LIMIT, o PostgreSQL usa um heapsort top-N.

## ideia.md

```md
# Ordenar um array
- **`sort`** e **`usort`** mudam o array que você passa; não criam outro.
- O motor mistura insertion sort e quicksort e é **estável** desde o PHP 8.0.
- **Estável**: e-mails por remetente, depois por data. No mesmo dia, seguem por remetente.
- Duas passadas: a chave **secundária** primeiro, a **principal** depois.
- `<=>` responde -1, 0 ou 1; dois arrays são comparados elemento a elemento.
```

```panel
kind = "table"
title = "Qual sort chamar"
header = ["Chamada", "Quem compara", "Estável?"]
rows = [
  ["`sort`", "o PHP, crescente", "sim"],
  ["`rsort`", "o PHP, decrescente", "sim"],
  ["`usort`", "a sua função", "sim"],
]
```

## pedidos.php

```php
<?php

declare(strict_types=1);

final readonly class Pedido
{
    public function __construct(
        public string $cliente,
        public int $dia,
    ) {}
}

$pedidos = [
    new Pedido("Bia", 12),
    new Pedido("Ana", 9),
    new Pedido("Bia", 3),
    new Pedido("Ana", 15),
    new Pedido("Caio", 1),
];

usort($pedidos, fn (Pedido $x, Pedido $y): int =>
    [$x->cliente, $x->dia] <=> [$y->cliente, $y->dia]);

foreach ($pedidos as $o) {
    echo "{$o->cliente} dia {$o->dia}\n";
}
```

```output
Ana dia 9
Ana dia 15
Bia dia 3
Bia dia 12
Caio dia 1
```

```notes
21 = "O `usort` reordena o próprio array, e é estável."
22 = "Desempate explícito, sem contar com a estabilidade. No banco, ORDER BY sem desempate devolve empates em qualquer ordem, variando entre consultas."
```

## incidente-versao.log

{{quiz:c4-incident-7}}

# Ordenação no backend C++ {track=c-cpp}

- `std::sort` e `std::ranges::sort` são instáveis; `std::stable_sort` e `std::ranges::stable_sort` mantêm os empates na ordem, usando memória extra quando há.
- O comparador precisa ser uma ordem fraca estrita; quebrar isso é comportamento indefinido.
- Duas chaves: `std::tie` num só comparador. Ou duas passadas: a chave secundária primeiro, depois uma ordenação estável pela principal.
- ORDER BY sem desempate único: a paginação repete ou pula itens. Ponho o id no fim.
- Uma ordenação maior que o work_mem vai para o disco; com LIMIT, o PostgreSQL usa um top-N heapsort.

## ideia.md

```md
# Duas ordenações no mesmo vector
- **`std::sort`**: introsort (quicksort que recorre ao heapsort), O(n log n), **instável**.
- **`std::stable_sort`**: **estável**, com um buffer extra.
- **Estável**: e-mails por remetente, depois por data. No mesmo dia, continuam por remetente.
- Duas passadas: a chave **secundária** primeiro, a **principal** depois.
- O comparador responde "a vem antes de b?".
```

```panel
kind = "table"
title = "Qual ordenação roda"
header = ["Chamada", "Memória extra", "Estável?"]
rows = [
  ["`std::sort`, `std::ranges::sort`", "sem buffer", "não"],
  ["`std::stable_sort`, `std::ranges::stable_sort`", "um buffer", "sim"],
]
```

## pedidos.cpp

```cpp
#include <algorithm>
#include <print>
#include <string>
#include <tuple>
#include <vector>

struct Pedido {
    std::string cliente;
    int dia;
};

int main() {
    std::vector<Pedido> pedidos{
        {"Bia", 12}, {"Ana", 9}, {"Bia", 3}, {"Ana", 15}, {"Caio", 1},
    };

    std::ranges::sort(pedidos, [](const Pedido& a, const Pedido& b) {
        return std::tie(a.cliente, a.dia) < std::tie(b.cliente, b.dia);
    });

    for (const Pedido& o : pedidos) {
        std::println("{} dia {}", o.cliente, o.dia);
    }
}
```

```output
Ana dia 9
Ana dia 15
Bia dia 3
Bia dia 12
Caio dia 1
```

```notes
17 = "`std::ranges::sort` recebe o vector inteiro e um comparador."
18 = "`std::tie` compara `cliente` primeiro, depois `dia`."
```

# Mais fundo: o que o entrevistador cava

- Sorts de verdade escolhem o pivô por amostra, como a mediana de três; o introsort troca para heapsort quando a pilha passa de um limite proporcional a log n.
- Regra de pivô fixa e conhecida é alavanca de ataque: quem controla a entrada monta o caso quadrático e queima CPU.
- 100 GB com 8 GB de memória: ordeno pedaços, gravo corridas e intercalo k corridas com um min-heap, O(N log k) de CPU, mas o disco domina.
- Em várias máquinas, cada uma ordena a sua parte, os dados são redistribuídos por faixa de chave e cada uma intercala a sua: é o shuffle do MapReduce e do Spark.

## pivos.md

```md
# Como os sorts de verdade escolhem o pivô
- **Mediana de três**: olha o primeiro, o do meio e o último e usa o do meio. Numa lista ordenada, dá o meio exato.
- Sorteio e mediana não garantem nada: azar ou entrada montada ainda descem fundo.
- **Introsort**: quicksort que vigia a pilha. Passou de um limite proporcional a log n, troca para **heapsort** naquela parte.
- O `Arrays.sort` de primitivos escolhe dois pivôs entre cinco amostras e também cai para heapsort.
- Pivô fixo e conhecido é alavanca: o atacante monta a entrada quadrática e queima **CPU** (Central Processing Unit, Unidade Central de Processamento). É negação de serviço.
- O quicksort ganha por **localidade de cache**.
- O merge sort ganha em **lista ligada** e em dados que não cabem na memória.
```

```notes
4 = "Heapsort monta um heap e tira um item por vez: sempre O(n log n), mas com custo fixo maior que o quicksort."
7 = "O processador traz a memória em blocos; quem lê vizinhos aproveita o bloco inteiro."
8 = "Sem posição numerada, não dá para pular ao meio nem trocar por índice. Intercalar é só religar ponteiros."
```

## MergeK.java

```java
import java.util.*;

public class MergeK {
    record Topo(int valor, int corrida) {}

    public static void main(String[] args) {
        int[][] corridas = {     // já no disco
            {3, 17, 40}, {1, 8, 22, 50},
            {5, 9}, {2, 30, 31}};
        int[] prox = new int[corridas.length];
        var heap = new PriorityQueue<Topo>(
            Comparator.comparingInt(Topo::valor));
        for (int c = 0; c < corridas.length; c++) {
            heap.offer(new Topo(corridas[c][0], c));
            prox[c] = 1;
        }

        var saida = new ArrayList<Integer>();
        while (!heap.isEmpty()) {
            Topo t = heap.poll();
            saida.add(t.valor());
            int c = t.corrida();
            if (prox[c] < corridas[c].length)
                heap.offer(new Topo(
                    corridas[c][prox[c]++], c));
        }
        System.out.println(saida);
        System.out.println(saida.size()
            + " itens passaram pelo heap de "
            + corridas.length);
    }
}
```

```output
[1, 2, 3, 5, 8, 9, 17, 22, 30, 31, 40, 50]
12 itens passaram pelo heap de 4
```

```notes
11 = "O heap tem só k itens: cada passagem custa log k, não log N."
20 = "Tira o menor; abaixo, repõe o próximo da mesma corrida."
```

```rust name=merge_k.rs
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    let corridas = [
        // ja no disco
        vec![3, 17, 40],
        vec![1, 8, 22, 50],
        vec![5, 9],
        vec![2, 30, 31],
    ];
    let mut prox = vec![1; corridas.len()];
    let mut heap = BinaryHeap::new(); // max-heap: Reverse vira min-heap
    for (c, corrida) in corridas.iter().enumerate() {
        heap.push(Reverse((corrida[0], c)));
    }

    let mut saida = Vec::new();
    while let Some(Reverse((valor, c))) = heap.pop() {
        saida.push(valor);
        if prox[c] < corridas[c].len() {
            heap.push(Reverse((corridas[c][prox[c]], c)));
            prox[c] += 1;
        }
    }
    println!("{saida:?}");
    println!("{} itens passaram pelo heap de {}", saida.len(), corridas.len());
}
```

```output
[1, 2, 3, 5, 8, 9, 17, 22, 30, 31, 40, 50]
12 itens passaram pelo heap de 4
```

```notes
13 = "O heap tem só k itens: cada passagem custa log k, não log N."
19 = "Tira o menor; abaixo, repõe o próximo da mesma corrida."
```

```python name=merge_k.py
import heapq

corridas = [[3, 17, 40], [1, 8, 22, 50], [5, 9], [2, 30, 31]]  # já no disco
proximo = [1] * len(corridas)
heap = [(corrida[0], c) for c, corrida in enumerate(corridas)]
heapq.heapify(heap)

saida = []
while heap:
    valor, c = heapq.heappop(heap)
    saida.append(valor)
    if proximo[c] < len(corridas[c]):
        heapq.heappush(heap, (corridas[c][proximo[c]], c))
        proximo[c] += 1
print(saida)
print(f"{len(saida)} itens passaram pelo heap de {len(corridas)}")
```

```output
[1, 2, 3, 5, 8, 9, 17, 22, 30, 31, 40, 50]
12 itens passaram pelo heap de 4
```

```notes
6 = "O heap tem só k itens: cada passo custa log k, não log N. `heapq.merge` faz isso pronto."
10 = "Tira o menor; abaixo, repõe o próximo da mesma corrida."
```

```go name=merge_k.go
package main

import (
	"container/heap"
	"fmt"
)

type topo struct{ valor, corrida int }

// container/heap deixa no topo quem o Less poe primeiro
type topos []topo

func (t topos) Len() int           { return len(t) }
func (t topos) Less(i, j int) bool { return t[i].valor < t[j].valor }
func (t topos) Swap(i, j int)      { t[i], t[j] = t[j], t[i] }
func (t *topos) Push(x any)        { *t = append(*t, x.(topo)) }
func (t *topos) Pop() any {
	antes := *t
	ultimo := antes[len(antes)-1]
	*t = antes[:len(antes)-1]
	return ultimo
}

func main() {
	corridas := [][]int{ // ja no disco
		{3, 17, 40}, {1, 8, 22, 50},
		{5, 9}, {2, 30, 31},
	}
	prox := make([]int, len(corridas))
	h := &topos{}
	for c, corrida := range corridas {
		heap.Push(h, topo{corrida[0], c})
		prox[c] = 1
	}

	var saida []int
	for h.Len() > 0 {
		menor := heap.Pop(h).(topo)
		saida = append(saida, menor.valor)
		c := menor.corrida
		if prox[c] < len(corridas[c]) {
			heap.Push(h, topo{corridas[c][prox[c]], c})
			prox[c]++
		}
	}
	fmt.Println(saida)
	fmt.Println(len(saida), "itens passaram pelo heap de", len(corridas))
}
```

```output
[1 2 3 5 8 9 17 22 30 31 40 50]
12 itens passaram pelo heap de 4
```

```notes
32 = "O heap tem só k itens: cada passagem custa log k, não log N."
38 = "Tira o menor; abaixo, repõe o próximo da mesma corrida."
```

```typescript name=merge-k.ts
type Topo = { valor: number; corrida: number };

// o Node nao traz fila de prioridade: um min-heap minimo num array
const heap: Topo[] = [];

function inserir(topo: Topo): void {
  let i = heap.push(topo) - 1;
  while (i > 0) {
    const pai = (i - 1) >> 1;
    if (heap[pai].valor <= heap[i].valor) return;
    [heap[i], heap[pai]] = [heap[pai], heap[i]];
    i = pai;
  }
}

function retirar(): Topo {
  const menor = heap[0];
  const fim = heap.pop()!;
  if (heap.length > 0) heap[0] = fim;
  for (let i = 0; ; ) {
    let filho = 2 * i + 1;
    const direito = filho + 1;
    if (direito < heap.length && heap[direito].valor < heap[filho].valor) {
      filho = direito;
    }
    if (filho >= heap.length || heap[i].valor <= heap[filho].valor) return menor;
    [heap[i], heap[filho]] = [heap[filho], heap[i]];
    i = filho;
  }
}

// no disco
const corridas = [[3, 17, 40], [1, 8, 22, 50], [5, 9], [2, 30, 31]];
const prox = corridas.map(() => 1);
corridas.forEach((valores, corrida) => inserir({ valor: valores[0], corrida }));

const saida: number[] = [];
while (heap.length > 0) {
  const { valor, corrida } = retirar();
  saida.push(valor);
  if (prox[corrida] < corridas[corrida].length) {
    inserir({ valor: corridas[corrida][prox[corrida]++], corrida });
  }
}
console.log(saida.join(" "));
console.log(`${saida.length} itens passaram pelo heap de ${corridas.length}`);
```

```output
1 2 3 5 8 9 17 22 30 31 40 50
12 itens passaram pelo heap de 4
```

```notes
4 = "O heap guarda só k itens: cada passo custa log k, não log N."
39 = "Tira o menor; abaixo, repõe o próximo da mesma corrida."
```

```kotlin name=merge_k.kt
import java.util.PriorityQueue

data class Topo(val valor: Int, val corrida: Int)

fun main() {
    val corridas = listOf(          // ja no disco
        listOf(3, 17, 40), listOf(1, 8, 22, 50),
        listOf(5, 9), listOf(2, 30, 31),
    )
    val prox = IntArray(corridas.size)
    val heap = PriorityQueue<Topo>(compareBy { it.valor })
    for (c in 0 until corridas.size) {
        heap.offer(Topo(corridas[c][0], c))
        prox[c] = 1
    }

    val saida = mutableListOf<Int>()
    while (heap.isNotEmpty()) {
        val t = heap.poll()
        saida.add(t.valor)
        val c = t.corrida
        if (prox[c] < corridas[c].size)
            heap.offer(Topo(corridas[c][prox[c]++], c))
    }
    println(saida)
    println("${saida.size} itens passaram pelo heap de ${corridas.size}")
}
```

```output
[1, 2, 3, 5, 8, 9, 17, 22, 30, 31, 40, 50]
12 itens passaram pelo heap de 4
```

```notes
11 = "O heap tem só k itens: cada passagem custa log k, não log N."
19 = "Tira o menor; abaixo, repõe o próximo da mesma corrida."
```

```php name=merge_k.php
<?php

declare(strict_types=1);

$trechos = [ // ja no disco
    [3, 17, 40], [1, 8, 22, 50],
    [5, 9], [2, 30, 31],
];
$proximo = array_fill(0, count($trechos), 1);
$heap = new SplMinHeap();
foreach ($trechos as $c => $trecho) {
    $heap->insert([$trecho[0], $c]);
}

$saida = [];
while (!$heap->isEmpty()) {
    [$valor, $c] = $heap->extract();
    $saida[] = $valor;
    if ($proximo[$c] < count($trechos[$c])) {
        $heap->insert([$trechos[$c][$proximo[$c]++], $c]);
    }
}
echo "[", implode(", ", $saida), "]\n";
echo count($saida), " itens passaram por um heap de ", count($trechos), "\n";
```

```output
[1, 2, 3, 5, 8, 9, 17, 22, 30, 31, 40, 50]
12 itens passaram por um heap de 4
```

```notes
10 = "O heap guarda só k itens: cada passo custa log k, não log N. Arrays são comparados elemento a elemento, então o valor decide."
17 = "Tira o menor; abaixo, repõe o próximo do mesmo trecho."
```

```cpp name=merge_k.cpp
#include <cstddef>
#include <print>
#include <queue>
#include <vector>

struct Topo {
    int valor;
    std::size_t corrida;
};

struct Maior {
    bool operator()(const Topo& a, const Topo& b) const { return a.valor > b.valor; }
};

int main() {
    std::vector<std::vector<int>> corridas = {
        // ja no disco
        {3, 17, 40},
        {1, 8, 22, 50},
        {5, 9},
        {2, 30, 31},
    };
    std::vector<std::size_t> prox(corridas.size(), 1);
    std::priority_queue<Topo, std::vector<Topo>, Maior> heap;
    for (std::size_t c = 0; c < corridas.size(); ++c) {
        heap.push({corridas[c][0], c});
    }

    std::vector<int> saida;
    while (!heap.empty()) {
        Topo t = heap.top();
        heap.pop();
        saida.push_back(t.valor);
        std::size_t c = t.corrida;
        if (prox[c] < corridas[c].size()) {
            heap.push({corridas[c][prox[c]++], c});
        }
    }
    std::println("{}", saida);
    std::println("{} itens passaram pelo heap de {}", saida.size(), corridas.size());
}
```

```output
[1, 2, 3, 5, 8, 9, 17, 22, 30, 31, 40, 50]
12 itens passaram pelo heap de 4
```

```notes
12 = "A `priority_queue` deixa o maior no topo; `Maior` inverte para o menor."
26 = "Um item por trecho: o heap nunca passa de k."
```

```panel
kind = "list"
title = "Ordenar 100 GB com 8 GB de memória"
items = [
  "Fase 1: lê pedaços que cabem, ordena e grava cada um. É uma **corrida**.",
  "Fase 2: intercala as k corridas com um min-heap: O(N log k) de CPU.",
  "O disco domina: tudo é lido e gravado de novo.",
  "Buffer para cada corrida: uma passada. Corridas demais: várias, cada uma relendo tudo.",
  "Várias máquinas: cada uma ordena a sua parte, redistribui por faixa de chave e intercala a sua faixa.",
]
```
