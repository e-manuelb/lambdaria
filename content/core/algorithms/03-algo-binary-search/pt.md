+++
title = "Pesquisa binária e notação Big O"
npc = "Bissecta, a Maga do Meio"
hello = [
  "Pense num número de 1 a 100. Eu acerto em 7 feitiços, no máximo.",
  "Meu segredo? Corto o pergaminho ao meio. Mas só se ele estiver em ordem.",
]
after = "Lista dobrou? Eu só preciso de mais um feitiço. Agora é a sua vez."

[techniques.cut-in-half]
name = "Cortar ao meio"
desc = "Em lista ordenada com acesso direto ao meio, cada chute descarta metade: O(log n)."

[techniques.midpoint-without-overflow]
name = "Meio sem estouro"
desc = "Use lo + (hi - lo) / 2: lo + hi passa de 2,1 bilhões, dá a volta e vira negativo."

[techniques.real-n]
name = "Qual é o n real"
desc = "Antes de reescrever um O(n²), pergunte o maior n realista: 50 itens dão só 2.500 operações."
+++

# Cortar ao meio, e o que isso exige

- Cada chute corta o que sobrou ao meio: a lista dobra, eu pago só +1 chute; um bilhão cabe em 30.
- Só funciona com a lista ordenada pelo mesmo critério da busca e com acesso direto ao meio, como num array.
- Fora de ordem, o binarySearch do Java não reclama: devolve lixo em silêncio.

## ideia.md

```md
# Sempre o meio
Número de 1 a 100: chute 50. "Muito baixo" apaga metade de uma vez.
Cada chute corta o que sobrou ao meio: uns log₂ n chutes, **O(log n)**. A lista dobra, +1 chute.
Conta de cabeça: 2¹⁰ ≈ mil, 2²⁰ ≈ um milhão, 2³⁰ ≈ um bilhão.
Exigência 1: lista **ordenada pelo mesmo critério** da busca.
Exigência 2: **acesso direto ao meio** em O(1). Array e ArrayList sim; LinkedList não.
```

```notes
6 = "Cada nó só conhece o próximo: até o meio são n/2 saltos antes do 1º chute."
```

```panel
kind = "table"
title = "Pior caso, em chutes"
caption = "Mil vezes mais itens, só uns 10 chutes a mais."
header = ["n", "um por um", "binária"]
rows = [
  ["100", "100", "7"],
  ["1 milhão", "1.000.000", "20"],
  ["1 bilhão", "1.000.000.000", "30"],
]
```

## Binaria.java

```java
public class Binaria {
    static int buscar(int[] lista, int alvo) {
        int baixo = 0, alto = lista.length - 1;
        int chutes = 0;
        while (baixo <= alto) {
            int meio = baixo + (alto - baixo) / 2;
            chutes++;
            if (lista[meio] == alvo) {
                System.out.println(chutes + " chutes");
                return meio;
            }
            if (lista[meio] > alvo) alto = meio - 1;
            else baixo = meio + 1;
        }
        return -1;
    }

    static int[] de1Ate(int n) {
        int[] lista = new int[n];
        for (int i = 0; i < n; i++) lista[i] = i + 1;
        return lista;
    }

    public static void main(String[] args) {
        System.out.print("63 em 1..100: ");
        buscar(de1Ate(100), 63);

        // pior caso: buscar o último
        for (int n : new int[] {100, 200, 1_000_000}) {
            System.out.print("último de " + n + ": ");
            buscar(de1Ate(n), n);
        }
    }
}
```

```output
63 em 1..100: 6 chutes
último de 100: 7 chutes
último de 200: 8 chutes
último de 1000000: 20 chutes
```

```notes
5 = "Enquanto sobrar alguém para olhar."
6 = "Por que não (baixo + alto) / 2? Cap. 3."
12 = "O meio já foi olhado: corta com ±1."
```

```rust name=busca_binaria.rs
fn buscar(lista: &[u32], alvo: u32) -> Option<usize> {
    let mut baixo: isize = 0;
    let mut alto = lista.len() as isize - 1; // com sinal: alto chega a -1
    let mut chutes = 0;
    while baixo <= alto {
        let meio = baixo + (alto - baixo) / 2;
        chutes += 1;
        let valor = lista[meio as usize];
        if valor == alvo {
            println!("{chutes} chutes");
            return Some(meio as usize);
        }
        if valor > alvo {
            alto = meio - 1;
        } else {
            baixo = meio + 1;
        }
    }
    None
}

fn de_1_ate(n: u32) -> Vec<u32> {
    (1..=n).collect()
}

fn main() {
    print!("63 em 1..100: ");
    buscar(&de_1_ate(100), 63);

    // pior caso: buscar o ultimo
    for n in [100, 200, 1_000_000] {
        print!("ultimo de {n}: ");
        buscar(&de_1_ate(n), n);
    }
}
```

```output
63 em 1..100: 6 chutes
ultimo de 100: 7 chutes
ultimo de 200: 8 chutes
ultimo de 1000000: 20 chutes
```

```notes
3 = "Com sinal: ao fim da lista o alto desce a -1, e num usize isso seria um erro."
5 = "Enquanto sobrar alguém para olhar."
6 = "Por que não (baixo + alto) / 2? Cap. 3."
14 = "O meio já foi olhado: corta com ±1."
```

```python name=busca_binaria.py
def buscar(itens, alvo):
    baixo, alto = 0, len(itens) - 1
    chutes = 0
    while baixo <= alto:
        meio = (baixo + alto) // 2
        chutes += 1
        if itens[meio] == alvo:
            print(f"{chutes} chutes")
            return meio
        if itens[meio] > alvo:
            alto = meio - 1
        else:
            baixo = meio + 1
    return None


print("63 em 1..100: ", end="")
buscar(range(1, 101), 63)

# pior caso: buscar o último
for n in (100, 200, 1_000_000):
    print(f"último de {n}: ", end="")
    buscar(range(1, n + 1), n)
```

```output
63 em 1..100: 6 chutes
último de 100: 7 chutes
último de 200: 8 chutes
último de 1000000: 20 chutes
```

```notes
4 = "Enquanto sobrar alguém para olhar."
5 = "O int do Python nunca estoura, então aqui a soma é segura. Com inteiro de tamanho fixo não é: cap. 3."
11 = "O meio já foi conferido: corta com ±1."
18 = "Um range calcula qualquer posição na hora: acesso direto, sem montar lista."
```

```go name=busca_binaria.go
package main

import "fmt"

func buscar(lista []int, alvo int) int {
	baixo, alto := 0, len(lista)-1
	chutes := 0
	for baixo <= alto {
		meio := baixo + (alto-baixo)/2
		chutes++
		if lista[meio] == alvo {
			fmt.Printf("%d chutes\n", chutes)
			return meio
		}
		if lista[meio] > alvo {
			alto = meio - 1
		} else {
			baixo = meio + 1
		}
	}
	return -1
}

func de1Ate(n int) []int {
	lista := make([]int, n)
	for i := range lista {
		lista[i] = i + 1
	}
	return lista
}

func main() {
	fmt.Print("63 em 1..100: ")
	buscar(de1Ate(100), 63)

	// pior caso: buscar o último
	for _, n := range []int{100, 200, 1_000_000} {
		fmt.Printf("último de %d: ", n)
		buscar(de1Ate(n), n)
	}
}
```

```output
63 em 1..100: 6 chutes
último de 100: 7 chutes
último de 200: 8 chutes
último de 1000000: 20 chutes
```

```notes
9 = "Escrito assim, o meio não tem como estourar."
34 = "`buscar` imprime a contagem sozinha; o índice devolvido não é usado aqui."
```

```typescript name=busca-binaria.ts
function buscar(lista: readonly number[], alvo: number): number {
  let baixo = 0;
  let alto = lista.length - 1;
  let chutes = 0;
  while (baixo <= alto) {
    const meio = baixo + Math.floor((alto - baixo) / 2);
    const valor = lista[meio]!;
    chutes++;
    if (valor === alvo) {
      console.log(`${chutes} chutes`);
      return meio;
    }
    if (valor > alvo) alto = meio - 1;
    else baixo = meio + 1;
  }
  return -1;
}

const de1Ate = (n: number) => Array.from({ length: n }, (_, i) => i + 1);

process.stdout.write("63 em 1..100: ");
buscar(de1Ate(100), 63);

// pior caso: procurar o ultimo
for (const n of [100, 200, 1_000_000]) {
  process.stdout.write(`ultimo de ${n}: `);
  buscar(de1Ate(n), n);
}
```

```output
63 em 1..100: 6 chutes
ultimo de 100: 7 chutes
ultimo de 200: 8 chutes
ultimo de 1000000: 20 chutes
```

```notes
6 = "`Math.floor`: `/` entre números guarda a fração, e um índice como 2.5 lê `undefined`."
19 = "`Array.from` monta 1..n a partir do tamanho."
```

```kotlin name=busca_binaria.kt
fun buscar(lista: IntArray, alvo: Int): Int {
    var inicio = 0
    var fim = lista.lastIndex
    var chutes = 0
    while (inicio <= fim) {
        val meio = inicio + (fim - inicio) / 2
        chutes++
        if (lista[meio] == alvo) {
            println("$chutes chutes")
            return meio
        }
        if (lista[meio] > alvo) fim = meio - 1
        else inicio = meio + 1
    }
    return -1
}

fun de1Ate(n: Int) = IntArray(n) { it + 1 }

fun main() {
    print("63 em 1..100: ")
    buscar(de1Ate(100), 63)

    // pior caso: buscar o último
    for (n in listOf(100, 200, 1_000_000)) {
        print("último de $n: ")
        buscar(de1Ate(n), n)
    }
}
```

```output
63 em 1..100: 6 chutes
último de 100: 7 chutes
último de 200: 8 chutes
último de 1000000: 20 chutes
```

```notes
5 = "Enquanto sobrar alguém para olhar."
6 = "Por que não (inicio + fim) / 2? Cap. 3."
12 = "O meio já foi olhado: corta com ±1."
```

```cpp name=busca_binaria.cpp
#include <cstddef>
#include <numeric>
#include <print>
#include <span>
#include <vector>

int buscar(std::span<const int> lista, int alvo) {
    int baixo = 0;
    int alto = static_cast<int>(lista.size()) - 1;
    int chutes = 0;
    while (baixo <= alto) {
        int meio = baixo + (alto - baixo) / 2;
        ++chutes;
        if (lista[meio] == alvo) {
            std::println("{} chutes", chutes);
            return meio;
        }
        if (lista[meio] > alvo) {
            alto = meio - 1;
        } else {
            baixo = meio + 1;
        }
    }
    return -1;
}

std::vector<int> de_1_ate(std::size_t n) {
    std::vector<int> lista(n);
    std::iota(lista.begin(), lista.end(), 1);
    return lista;
}

int main() {
    std::print("63 em 1..100: ");
    buscar(de_1_ate(100), 63);

    // pior caso: buscar o ultimo
    for (int n : {100, 200, 1'000'000}) {
        std::print("ultimo de {}: ", n);
        buscar(de_1_ate(n), n);
    }
}
```

```output
63 em 1..100: 6 chutes
ultimo de 100: 7 chutes
ultimo de 200: 8 chutes
ultimo de 1000000: 20 chutes
```

```notes
11 = "Enquanto ainda sobra item para olhar."
12 = "Meio sem estouro: veja o capítulo 3."
19 = "O meio já foi olhado: sai do intervalo."
```

```php name=busca_binaria.php
<?php
declare(strict_types=1);

/** @param list<int> $lista */
function buscar(array $lista, int $alvo): int
{
    $baixo = 0;
    $alto = count($lista) - 1;
    $chutes = 0;
    while ($baixo <= $alto) {
        $meio = $baixo + intdiv($alto - $baixo, 2);
        $chutes++;
        if ($lista[$meio] === $alvo) {
            echo "$chutes chutes\n";
            return $meio;
        }
        if ($lista[$meio] > $alvo) {
            $alto = $meio - 1;
        } else {
            $baixo = $meio + 1;
        }
    }
    return -1;
}

echo "63 em 1..100: ";
buscar(range(1, 100), 63);

// pior caso: buscar o último
foreach ([100, 200, 1_000_000] as $n) {
    echo "último de $n: ";
    buscar(range(1, $n), $n);
}
```

```output
63 em 1..100: 6 chutes
último de 100: 7 chutes
último de 200: 8 chutes
último de 1000000: 20 chutes
```

```notes
10 = "Enquanto sobrar alguém para olhar."
11 = "Por que não (baixo + alto) / 2? Cap. 3. `intdiv` mantém o meio um int."
18 = "O meio já foi conferido: corta com ±1."
```

## incidente-busca-cliente.log

{{quiz:c1-incident-1}}

# Big O é crescimento, e qual é o n?

- Big O diz como o trabalho cresce com n no pior caso, não quanto tempo leva.
- Antes de reescrever um O(n²), pergunto qual o maior n realista e meço.
- Ordenar para buscar só se paga com muitas buscas, umas log n; para chave exata, uso um Map.

## ideia.md

```md
# O trabalho cresce como?
Contamos **passos**, não segundos: o relógio depende da máquina, os passos dependem do método.
Big O é o **pior caso**: a garantia "nunca pior que isso".
- **O(1)**: `a[i]` num array.
- **O(log n)**: `Arrays.binarySearch`.
- **O(n)**: um laço sobre a lista.
- **O(n log n)**: `Arrays.sort`, os bons sorts.
- **O(n²)**: laço dentro de laço.
- **O(n!)**: testar todas as ordens.
Antes de otimizar: **qual é o maior n realista?**
```

```notes
8 = "n dobra, o trabalho quadruplica."
9 = "Roteirizar 20 entregas por força bruta passa de 10¹⁸ rotas: logística usa heurística (algo-gulosos)."
```

```panel
kind = "table"
title = "O erro do Bob, a 1 ms por passo"
caption = "Com 100 itens parecia 15× mais rápida. A distância cresce com n."
header = ["n", "um por um", "binária"]
rows = [
  ["100", "100 ms", "7 ms"],
  ["1 bilhão", "11 dias", "30 ms"],
]
```

## OrdenarCompensa.java

```java
import java.util.Locale;

public class OrdenarCompensa {
    static final Locale BR = Locale.of("pt", "BR");

    public static void main(String[] args) {
        long n = 1_000_000;
        double log = Math.log(n) / Math.log(2);
        for (long k : new long[] {1, 20, 1000}) {
            long linear = k * n;
            long ordenar = Math.round(
                n * log + k * log);
            String ganha = linear < ordenar
                ? "linear" : "ordenar";
            System.out.println(String.format(BR,
                "k=%d: %,d x %,d, ganha %s",
                k, linear, ordenar, ganha));
        }
    }
}
```

```output
k=1: 1.000.000 x 19.931.589, ganha linear
k=20: 20.000.000 x 19.931.967, ganha ordenar
k=1000: 1.000.000.000 x 19.951.500, ganha ordenar
```

```notes
10 = "k buscas lineares: k · n."
12 = "Arrays.sort, O(n log n), mais k buscas binárias de log n."
```

```rust name=ordenar_compensa.rs
// separador de milhar com ponto, como no Brasil
fn com_pontos(n: u64) -> String {
    let digitos = n.to_string();
    let mut saida = String::new();
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i) % 3 == 0 {
            saida.push('.');
        }
        saida.push(c);
    }
    saida
}

fn main() {
    let n: u64 = 1_000_000;
    let log = (n as f64).log2();
    for k in [1u64, 20, 1000] {
        let linear = k * n;
        let ordenar = (n as f64 * log + k as f64 * log).round() as u64;
        let ganha = if linear < ordenar { "linear" } else { "ordenar" };
        println!(
            "k={k}: {} x {}, ganha {ganha}",
            com_pontos(linear),
            com_pontos(ordenar)
        );
    }
}
```

```output
k=1: 1.000.000 x 19.931.589, ganha linear
k=20: 20.000.000 x 19.931.967, ganha ordenar
k=1000: 1.000.000.000 x 19.951.500, ganha ordenar
```

```notes
18 = "k buscas lineares: k · n."
19 = "Ordenar, O(n log n), mais k buscas binárias de log n."
```

```python name=ordenar_compensa.py
import math

n = 1_000_000
log = math.log2(n)
for k in (1, 20, 1000):
    linear = k * n  # k buscas lineares
    ordenar = round(n * log + k * log)  # ordena uma vez, depois k buscas
    ganha = "linear" if linear < ordenar else "ordenar"
    a, b = (f"{v:,}".replace(",", ".") for v in (linear, ordenar))
    print(f"k={k}: {a} x {b}, ganha {ganha}")
```

```output
k=1: 1.000.000 x 19.931.589, ganha linear
k=20: 20.000.000 x 19.931.967, ganha ordenar
k=1000: 1.000.000.000 x 19.951.500, ganha ordenar
```

```notes
6 = "k buscas lineares: k · n."
7 = "Ordenar, O(n log n), mais k buscas binárias de log n."
```

```go name=ordenar_compensa.go
package main

import (
	"fmt"
	"math"
	"strconv"
)

// separador de milhar com ponto, como no Brasil
func separado(n int) string {
	s := strconv.Itoa(n)
	for i := len(s) - 3; i > 0; i -= 3 {
		s = s[:i] + "." + s[i:]
	}
	return s
}

func main() {
	n := 1_000_000
	log := math.Log2(float64(n))
	for _, k := range []int{1, 20, 1000} {
		linear := k * n // k buscas lineares
		// ordena uma vez, depois k buscas binárias
		ordenar := int(math.Round(float64(n)*log + float64(k)*log))
		ganha := "ordenar"
		if linear < ordenar {
			ganha = "linear"
		}
		fmt.Printf("k=%d: %s x %s, ganha %s\n",
			k, separado(linear), separado(ordenar), ganha)
	}
}
```

```output
k=1: 1.000.000 x 19.931.589, ganha linear
k=20: 20.000.000 x 19.931.967, ganha ordenar
k=1000: 1.000.000.000 x 19.951.500, ganha ordenar
```

```notes
22 = "Cada busca linear custa até n passos."
24 = "Ordenar custa cerca de n log n uma vez; depois cada busca custa log n."
```

```typescript name=ordenar-compensa.ts
const n = 1_000_000;
const log = Math.log2(n);
const fmt = (valor: number) => Math.round(valor).toLocaleString("pt-BR");

for (const k of [1, 20, 1000]) {
  const linear = k * n; // k buscas lineares
  const ordenar = n * log + k * log; // ordenar uma vez, depois k binarias
  const vence = linear < ordenar ? "linear" : "ordenar";
  console.log(`k=${k}: ${fmt(linear)} x ${fmt(ordenar)}, vence ${vence}`);
}
```

```output
k=1: 1.000.000 x 19.931.589, vence linear
k=20: 20.000.000 x 19.931.967, vence ordenar
k=1000: 1.000.000.000 x 19.951.500, vence ordenar
```

```notes
6 = "k buscas lineares: k · n."
7 = "Ordenar, O(n log n), mais k buscas binárias de log n."
```

```kotlin name=ordenar_compensa.kt
import java.util.Locale
import kotlin.math.log2
import kotlin.math.roundToLong

fun main() {
    val n = 1_000_000L
    val log = log2(n.toDouble())
    for (k in longArrayOf(1, 20, 1000)) {
        val linear = k * n // k buscas lineares
        // ordena uma vez, depois k buscas binárias
        val ordenar = (n * log + k * log).roundToLong()
        val ganha = if (linear < ordenar) "linear" else "ordenar"
        println(String.format(Locale.of("pt", "BR"),
            "k=%d: %,d x %,d, ganha %s",
            k, linear, ordenar, ganha))
    }
}
```

```output
k=1: 1.000.000 x 19.931.589, ganha linear
k=20: 20.000.000 x 19.931.967, ganha ordenar
k=1000: 1.000.000.000 x 19.951.500, ganha ordenar
```

```notes
9 = "k buscas lineares: k · n."
11 = "Uma ordenação O(n log n), mais k buscas binárias de log n."
```

```cpp name=ordenar_compensa.cpp
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <print>
#include <string>

// separador de milhar com ponto, como no Brasil
std::string com_pontos(std::int64_t n) {
    std::string s = std::to_string(n);
    for (std::size_t i = s.size(); i > 3; i -= 3) {
        s.insert(i - 3, ".");
    }
    return s;
}

int main() {
    std::int64_t n = 1'000'000;
    double log = std::log2(static_cast<double>(n));
    for (std::int64_t k : {1, 20, 1000}) {
        std::int64_t linear = k * n;
        std::int64_t ordenar = std::llround(n * log + k * log);
        std::string ganha = linear < ordenar ? "linear" : "ordenar";
        std::println("k={}: {} x {}, ganha {}", k, com_pontos(linear), com_pontos(ordenar), ganha);
    }
}
```

```output
k=1: 1.000.000 x 19.931.589, ganha linear
k=20: 20.000.000 x 19.931.967, ganha ordenar
k=1000: 1.000.000.000 x 19.951.500, ganha ordenar
```

```notes
20 = "k buscas lineares: k × n passos."
21 = "Ordenar uma vez (n log n) e fazer k buscas binárias."
```

```php name=ordenar_compensa.php
<?php
declare(strict_types=1);

$n = 1_000_000;
$log = log($n, 2);
foreach ([1, 20, 1000] as $k) {
    $linear = $k * $n;
    $ordenar = (int) round($n * $log + $k * $log);
    $ganha = $linear < $ordenar ? 'linear' : 'ordenar';
    printf("k=%d: %s x %s, ganha %s\n", $k,
        number_format($linear, 0, ',', '.'),
        number_format($ordenar, 0, ',', '.'), $ganha);
}
```

```output
k=1: 1.000.000 x 19.931.589, ganha linear
k=20: 20.000.000 x 19.931.967, ganha ordenar
k=1000: 1.000.000.000 x 19.951.500, ganha ordenar
```

```notes
7 = "k buscas lineares: k · n."
8 = "`sort`, O(n log n), mais k buscas binárias de log n."
```

```panel
kind = "list"
title = "E se a busca é por chave exata?"
caption = "Com k = 20, quase empate: a virada fica perto de log₂ n ≈ 20."
items = [
  "`HashSet` ou `HashMap`: O(1) em média, sem ordenar. Ordem só se paga para faixa, vizinho, menor ou maior.",
]
```

## incidente-conciliacao.log

{{quiz:c2-incident-1}}

# Escrever sem bug e ler o que o JDK devolve

- Cada linha sai do invariante: se o alvo existe, está entre lo e hi, então laço com <= e cortes com ±1.
- O meio é lo + (hi - lo) / 2: lo + hi estoura o int, e o bug ficou anos no JDK.
- Para a primeira ocorrência, ao achar eu guardo e continuo à esquerda; o binarySearch do JDK devolve qualquer uma, e negativo diz onde inserir.

## ideia.md

```md
# O invariante escreve o código
Invariante: **se o alvo existe, está em [lo, hi]**.
Começa com `lo = 0` e `hi = n - 1`: a lista inteira.
`while (lo <= hi)`: o intervalo ainda não está vazio.
Cortes `mid + 1` e `mid - 1`: a[mid] já foi olhado, e o intervalo sempre encolhe.
Meio: `lo + (hi - lo) / 2`. Somar `lo + hi` num array enorme passa do maior `int` (~2,1 bilhões) e vira negativo.
Laço acabou: o alvo não existe, devolve -1. Errar o ±1 vira laço infinito ou item pulado.
```

```notes
4 = "Com lo == hi ainda sobra um item para olhar."
```

```panel
kind = "flow"
title = "A busca no quadro"
steps = [
  "lo = 0, hi = n - 1",
  "enquanto lo <= hi",
  "mid = lo + (hi - lo) / 2",
  "a[mid] == alvo",
  "a[mid] < alvo",
  "a[mid] > alvo",
  "laço acabou",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## PrimeiraOcorrencia.java

```java
import java.util.Arrays;

public class PrimeiraOcorrencia {
    static int primeira(int[] a, int alvo) {
        int lo = 0, hi = a.length - 1;
        int candidato = -1;
        while (lo <= hi) {
            int mid = lo + (hi - lo) / 2;
            if (a[mid] == alvo) {
                candidato = mid;
                hi = mid - 1;
            } else if (a[mid] < alvo) lo = mid + 1;
            else hi = mid - 1;
        }
        return candidato;
    }

    public static void main(String[] args) {
        int[] a = {10, 20, 20, 20, 30};
        System.out.println("JDK, 20: "
            + Arrays.binarySearch(a, 20));
        System.out.println("primeira, 20: "
            + primeira(a, 20));
        System.out.println("JDK, 25: "
            + Arrays.binarySearch(a, 25));
    }
}
```

```output
JDK, 20: 2
primeira, 20: 1
JDK, 25: -5
```

```notes
10 = "Achou: guarda e continua à esquerda."
21 = "Com duplicados, o JDK devolve uma ocorrência qualquer."
25 = "-(4) - 1: o 25 entraria na posição 4."
```

```panel
kind = "text"
title = "O retorno do binarySearch"
lines = [
  "Achou: índice ≥ 0. Não achou: **-(ponto de inserção) - 1**, onde inserir para manter a ordem.",
  "Variante **lower bound**, com intervalo [lo, hi) meio aberto: a 1ª posição cujo valor não é menor que o alvo, sem candidato.",
]
```

# Escrever sem bug e ler o que a std devolve {track=rust}

- Cada linha sai do invariante: se o alvo existe, está entre lo e hi, então laço com < e cortes com mid + 1 e mid.
- O meio é lo + (hi - lo) / 2: lo + hi estoura o inteiro, com panic em debug e, em release, dá a volta e devolve um valor errado, sem aviso.
- A std devolve Ok(índice) de uma ocorrência qualquer, ou Err(ponto de inserção); para a primeira, uso partition_point.

## ideia.md

```md
# O invariante escreve o código
Invariante: **se o alvo existe, está em [lo, hi)**, um intervalo meio aberto.
Começa com `lo = 0` e `hi = a.len()`: a fatia inteira.
`while lo < hi`: o intervalo ainda não está vazio.
Cortes `lo = mid + 1` e `hi = mid`: `a[mid]` já foi olhado, e o intervalo sempre encolhe.
Meio: `lo + (hi - lo) / 2`. Somar `lo + hi` passa do maior valor do tipo: panic em debug; em release, dá a volta e devolve um valor errado, sem aviso.
Num `usize`, `mid - 1` com `mid == 0` estoura: o meio aberto evita a conta.
Laço acabou: o alvo não existe, devolva `None`. Errar o ±1 vira laço infinito ou item pulado.
```

```notes
4 = "Com lo == hi o intervalo é vazio: não sobra item para olhar."
```

## armadilha.rs

{{quiz:c3-trap-2}}

## meio_sem_estouro.rs

```rust
// indices de 32 bits, como o usize do wasm32
fn meio_ingenuo(lo: u32, hi: u32) -> Option<u32> {
    Some(lo.checked_add(hi)? / 2)
}

fn meio_seguro(lo: u32, hi: u32) -> u32 {
    lo + (hi - lo) / 2
}

fn main() {
    let (lo, hi): (u32, u32) = (3_000_000_000, 4_000_000_000);
    println!("lo + hi: {:?}", lo.checked_add(hi));
    println!("(lo + hi) / 2: {:?}", meio_ingenuo(lo, hi));
    println!("sem checar: {}", lo.wrapping_add(hi) / 2);
    println!("lo + (hi - lo) / 2: {}", meio_seguro(lo, hi));
}
```

```output
lo + hi: None
(lo + hi) / 2: None
sem checar: 1352516352
lo + (hi - lo) / 2: 3500000000
```

```notes
3 = "checked_add devolve None no estouro, e o ? repassa o None."
14 = "O que o release faz sem avisar: um índice válido e errado."
```

## primeira_ocorrencia.rs

```rust
fn primeira(a: &[i32], alvo: i32) -> Option<usize> {
    let (mut lo, mut hi) = (0, a.len()); // meio aberto: [lo, hi)
    let mut candidato = None;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if a[mid] == alvo {
            candidato = Some(mid);
            hi = mid;
        } else if a[mid] < alvo {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    candidato
}

fn main() {
    let a = [10, 20, 20, 20, 30];
    if let Ok(i) = a.binary_search(&20) {
        println!("std, 20: Ok, a[i] = {}", a[i]);
    }
    println!("primeira, 20: {:?}", primeira(&a, 20));
    println!("partition_point, 20: {}", a.partition_point(|&x| x < 20));
    println!("std, 25: {:?}", a.binary_search(&25));
}
```

```output
std, 20: Ok, a[i] = 20
primeira, 20: Some(1)
partition_point, 20: 1
std, 25: Err(4)
```

```notes
7 = "Achou: guarda e continua à esquerda."
20 = "Com duplicados, a std devolve uma ocorrência qualquer: o contrato não diz qual."
24 = "A 1ª posição onde x < 20 deixa de valer: a primeira ocorrência, sem escrever o laço."
25 = "Err(4): o 25 entraria na posição 4. Sem o -(p) - 1 do Java."
```

```panel
kind = "text"
title = "O retorno do binary_search"
lines = [
  "Achou: **Ok(índice)**. Não achou: **Err(ponto de inserção)**, onde inserir para manter a ordem.",
  "Com duplicados, o Ok é de uma ocorrência qualquer. A primeira sai do **partition_point**.",
]
```

# Escrever sem bug e ler o que o bisect devolve {track=python}

- Cada linha sai do invariante: se o alvo existe, está entre lo e hi, então laço com < e cortes com mid + 1 e mid.
- O int do Python nunca estoura, então (lo + hi) // 2 é seguro; num inteiro fixo de 32 bits a soma dá a volta, e lo + (hi - lo) // 2 não.
- bisect devolve uma posição, nunca -1: confiro se ela está dentro da list e guarda o alvo.
- bisect_left dá a primeira ocorrência; bisect_right, a posição depois da última.

## ideia.md

```md
# O invariante escreve o código
Invariante: **se o alvo existe, está em [lo, hi)**, um intervalo semiaberto.
Comece com `lo = 0` e `hi = len(a)`: a list inteira.
`while lo < hi`: o intervalo ainda não está vazio.
Cortes `lo = mid + 1` e `hi = mid`: `a[mid]` já foi conferido, e o intervalo sempre encolhe.
Meio: `(lo + hi) // 2`. O `int` do Python nunca estoura; um inteiro de 32 bits (NumPy, C) dá a volta: use `lo + (hi - lo) // 2`.
Acabou o laço: o alvo não existe. Errar o ±1 dá laço infinito ou item pulado.
`bisect` roda esse laço por você e devolve o **ponto de inserção**: teste `i < len(a) and a[i] == alvo`.
```

```notes
4 = "Com lo == hi o intervalo está vazio: não sobrou item para conferir."
```

## armadilha.py

{{quiz:c3-trap-3}}

## meio_sem_estouro.py

```python
from ctypes import c_int32

lo, hi = 1_500_000_000, 2_000_000_000  # índices perto do limite do int32
print("int do Python:", (lo + hi) // 2)

# o que um inteiro fixo de 32 bits (NumPy, C, coluna do banco) guarda
print("soma int32:", c_int32(lo + hi).value)
print("meio int32:", c_int32(lo + hi).value // 2)

print("lo + (hi - lo) // 2:", c_int32(lo + (hi - lo) // 2).value)
```

```output
int do Python: 1750000000
soma int32: -794967296
meio int32: -397483648
lo + (hi - lo) // 2: 1750000000
```

```notes
7 = "`c_int32` guarda só 32 bits, como um int32 do NumPy: a soma fica negativa."
10 = "A diferença hi - lo é pequena, então essa soma nunca sai da faixa."
```

## primeira_ocorrencia.py

```python
from bisect import bisect_left, bisect_right

a = [10, 20, 20, 20, 30]
i = bisect_left(a, 20)
print("bisect_left, 20:", i, "achou:", i < len(a) and a[i] == 20)
print("bisect_right, 20:", bisect_right(a, 20))

j = bisect_left(a, 25)
print("bisect_left, 25:", j, "achou:", j < len(a) and a[j] == 25)

j = bisect_left(a, 99)
print("bisect_left, 99:", j, "achou:", j < len(a) and a[j] == 99)
```

```output
bisect_left, 20: 1 achou: True
bisect_right, 20: 4
bisect_left, 25: 4 achou: False
bisect_left, 99: 5 achou: False
```

```notes
4 = "Com repetidos, o primeiro deles."
6 = "A posição logo depois do último 20."
11 = "O 99 cai em len(a), depois do fim da list."
```

```panel
kind = "text"
title = "O que o bisect devolve"
lines = [
  "Sempre uma **posição** entre 0 e len(a): onde o alvo está, ou onde entraria para manter a ordem.",
  "Ele nunca diz \"não achei\": compare **a[i]** com o alvo, depois de conferir que i está dentro da list.",
]
```

# Escrever sem bug e ler o que a std devolve {track=go}

- Cada linha sai da invariante: se o alvo existe, ele está em [baixo, alto), então o laço usa baixo < alto e corta com meio + 1 e meio.
- Uma soma de tamanho fixo pode dar a volta: (baixo + alto) / 2 fica negativo além do limite; baixo + (alto - baixo) / 2, não.
- slices.BinarySearch devolve posição e achou, nunca -1: quando não acha, a posição é onde o alvo entraria.
- Com itens repetidos, devolve o primeiro; sort.Search acha a primeira posição em que uma condição vira verdadeira.

## ideia.md

```md
# A invariante escreve o código
- **Invariante:** se o alvo está lá, está em `[baixo, alto)`. Comece com `alto = len(a)`.
- `a[meio] < alvo` → `baixo = meio + 1`; senão `alto = meio`.
- Meio: `baixo + (alto-baixo)/2`. Em `int32`, `(baixo+alto)/2` dá a volta sem panic.
- `slices.BinarySearch(a, x)` devolve `(i, achou)`; com `achou` falso, `i` é o ponto de inserção.
- `slices.BinarySearchFunc` busca por um campo, com a sua comparação.
- `sort.Search(n, f)`: o primeiro `i` em que `f(i)` é verdadeira, ou `n`; `f` tem de ir de falsa a verdadeira.
- O slice precisa estar ordenado pelo critério da busca: se não estiver, não há erro.
```

```panel
kind = "table"
title = "Como ler (i, achou)"
header = ["Resultado", "Significado"]
rows = [
  ["`(i, true)`", "primeira ocorrência em i"],
  ["`(i, false)`, `i < len(a)`", "inserir antes de `a[i]`"],
  ["`(len(a), false)`", "maior que todos os itens"],
]
```

## armadilha.go

{{quiz:c3-trap-4}}

## meio_sem_estouro.go

```go
package main

import "fmt"

func main() {
	var baixo, alto int32 = 1_500_000_000, 2_000_000_000
	soma := (baixo + alto) / 2
	seguro := baixo + (alto-baixo)/2
	fmt.Println("(baixo + alto) / 2        =", soma)
	fmt.Println("baixo + (alto - baixo) / 2 =", seguro)
}
```

```output
(baixo + alto) / 2        = -397483648
baixo + (alto - baixo) / 2 = 1750000000
```

```notes
7 = "A soma passa do limite do int32 antes da divisão."
8 = "A diferença cabe, e o meio sai certo."
```

## primeira_ocorrencia.go

```go
package main

import (
	"fmt"
	"slices"
	"sort"
)

func main() {
	a := []int{10, 20, 20, 20, 30}

	i, achou := slices.BinarySearch(a, 20)
	fmt.Println("20:", i, achou)

	i, achou = slices.BinarySearch(a, 25)
	fmt.Println("25:", i, achou)

	primeira := sort.Search(len(a), func(i int) bool {
		return a[i] >= 20
	})
	fmt.Println("primeira com sort.Search:", primeira)
}
```

```output
20: 1 true
25: 4 false
primeira com sort.Search: 1
```

```notes
12 = "20 aparece três vezes: volta a primeira posição."
15 = "25 não existe: 4 é onde ele entraria."
18 = "A condição é falsa e depois verdadeira: Search acha a virada."
```

# Escrever sem bug sem pesquisa binária pronta {track=js-ts}

- Cada linha sai do invariante: se o alvo existe, ele está em [baixo, alto), então o laço usa baixo < alto e corta com meio + 1 e meio.
- Arrays não têm binarySearch: indexOf e findIndex andam um por um.
- (baixo + alto) >>> 1 dá um meio inteiro para somas abaixo de 2^32; >> 1 fica negativo a partir de 2^31.
- Um limite inferior devolve uma posição: confiro se o item ali é o alvo.

## ideia.md

```md
# O invariante escreve o código
- **Invariante:** se o alvo existe, ele está em `[baixo, alto)`, faixa meio aberta.
- Comece com `baixo = 0` e `alto = a.length`; `while (baixo < alto)` é "ainda não vazio".
- Cortes: `baixo = meio + 1` e `alto = meio`. A faixa sempre encolhe.
- Um `number` não dá a volta como um inteiro de 32 bits, mas `/` guarda a fração.
- Operadores de bit veem 32 bits: `>> 1` lê com sinal, `>>> 1` sem sinal.
- Sempre seguro: `baixo + Math.floor((alto - baixo) / 2)`.
- `sort()` sem comparador ordena números como texto: passe `(x, y) => x - y`.
```

```panel
kind = "text"
title = "O que um limite inferior devolve"
lines = [
  "Uma **posição** de 0 ao tamanho: o primeiro item que não é menor que o alvo.",
  "Alvo ausente? É onde ele entraria. Confira o item dali.",
]
```

## armadilha.ts

{{quiz:c3-trap-5}}

## meio-sem-estouro.ts

```typescript
const baixo = 1_500_000_000;
const alto = 2_000_000_000; // indices perto do limite do int32

console.log("(baixo + alto) >> 1:", (baixo + alto) >> 1);
console.log("(baixo + alto) >>> 1:", (baixo + alto) >>> 1);
console.log("baixo + floor:", baixo + Math.floor((alto - baixo) / 2));

const [a, b] = [3_000_000_000, 4_000_000_000];
console.log("soma acima de 2^32, >>> 1:", (a + b) >>> 1);

const metade = (0 + 5) / 2;
console.log("sem arredondar:", metade, [10, 20, 30, 40, 50][metade]);
```

```output
(baixo + alto) >> 1: -397483648
(baixo + alto) >>> 1: 1750000000
baixo + floor: 1750000000
soma acima de 2^32, >>> 1: 1352516352
sem arredondar: 2.5 undefined
```

```notes
4 = "`>> 1` lê os 32 bits com sinal: acima de 2^31 o meio fica negativo."
9 = "Acima de 2^32 até `>>> 1` perde bits."
12 = "O índice 2.5 não tem nada: o array dá `undefined`, sem erro."
```

## primeira-ocorrencia.ts

```typescript
function limiteInferior(lista: readonly number[], alvo: number): number {
  let baixo = 0;
  let alto = lista.length; // meio aberto: [baixo, alto)
  while (baixo < alto) {
    const meio = (baixo + alto) >>> 1;
    if (lista[meio]! < alvo) baixo = meio + 1;
    else alto = meio;
  }
  return baixo;
}

const precos = [10, 20, 20, 20, 30];
for (const alvo of [20, 25, 99]) {
  const i = limiteInferior(precos, alvo);
  console.log(`${alvo}: posicao ${i}, achou: ${precos[i] === alvo}`);
}
console.log("indexOf 20:", precos.indexOf(20));
```

```output
20: posicao 1, achou: true
25: posicao 4, achou: false
99: posicao 5, achou: false
indexOf 20: 1
```

```notes
7 = "Igual ou maior: fica o lado esquerdo, e a primeira cópia sobrevive."
15 = "Um alvo ausente também tem posição: confira o item dali."
17 = "`indexOf` também acha, andando um por um: O(n)."
```

# Escrever sem bug e ler o que a stdlib devolve {track=kotlin}

- Cada linha sai do invariante: se o alvo existe, está entre inicio e fim, então laço com <= e cortes com ±1.
- O Int estoura sem avisar: para o meio uso inicio + (fim - inicio) / 2 ou (inicio + fim) ushr 1.
- O binarySearch devolve uma ocorrência qualquer, e um negativo diz onde inserir; para a primeira, guardo e sigo à esquerda.

## ideia.md

```md
# O invariante escreve o código
Invariante: **se o alvo existe, está em [inicio, fim]**.
Começa com `inicio = 0` e `fim = a.lastIndex`: a lista inteira.
`while (inicio <= fim)`: o intervalo ainda não está vazio.
Cortes `meio + 1` e `meio - 1`: a[meio] já foi olhado, e o intervalo sempre encolhe.
Meio: `inicio + (fim - inicio) / 2`. Somar `inicio + fim` num array enorme passa de `Int.MAX_VALUE` (~2,1 bilhões) e vira negativo.
O `binarySearch` vale para arrays e `List`, com `fromIndex` e `toIndex` para um trecho; o `binarySearchBy` busca por um campo.
```

```notes
4 = "Com inicio == fim ainda falta olhar um item."
```

```panel
kind = "text"
title = "O que o binarySearch devolve"
lines = [
  "Achou: índice ≥ 0. Não achou: **-(ponto de inserção) - 1**, onde inserir mantendo a ordem.",
  "A lista já precisa estar ordenada pelo que a busca compara.",
]
```

## armadilha.kt

{{quiz:c3-trap-6}}

## meio_sem_estouro.kt

```kotlin
fun main() {
    val inicio = 1_500_000_000
    val fim = 2_000_000_000 // índices perto do limite do Int
    println("(inicio + fim) / 2:     ${(inicio + fim) / 2}")
    println("(inicio + fim) ushr 1:  ${(inicio + fim) ushr 1}")
    val meio = inicio + (fim - inicio) / 2
    println("início + metade:        $meio")
}
```

```output
(inicio + fim) / 2:     -397483648
(inicio + fim) ushr 1:  1750000000
início + metade:        1750000000
```

```notes
5 = "O `ushr` entra com zero: a soma é lida sem sinal."
6 = "A diferença cabe num Int quando 0 ≤ inicio ≤ fim."
```

## primeira_ocorrencia.kt

```kotlin
fun primeira(a: IntArray, alvo: Int): Int {
    var inicio = 0
    var fim = a.lastIndex
    var candidato = -1
    while (inicio <= fim) {
        val meio = inicio + (fim - inicio) / 2
        if (a[meio] == alvo) {
            candidato = meio
            fim = meio - 1
        } else if (a[meio] < alvo) inicio = meio + 1
        else fim = meio - 1
    }
    return candidato
}

fun main() {
    val a = intArrayOf(10, 20, 20, 20, 30)
    println("stdlib, 20: ${a.binarySearch(20)}")
    println("primeira, 20: ${primeira(a, 20)}")
    println("stdlib, 25: ${a.binarySearch(25)}")
}
```

```output
stdlib, 20: 2
primeira, 20: 1
stdlib, 25: -5
```

```notes
9 = "Achou: guarda e continua à esquerda."
18 = "Com repetidos, a stdlib devolve uma ocorrência qualquer."
20 = "-(4) - 1: o 25 entraria na posição 4."
```

# Escrever sem bug e ler o que a std devolve {track=c-cpp}

- Cada linha sai do invariante: se o alvo existe, está em [baixo, alto]; laço com `<=` e cortes com ±1.
- `(baixo + alto) / 2` pode estourar: com `int` é comportamento indefinido, sem sinal dá a volta calado. Uso `baixo + (alto - baixo) / 2` ou `std::midpoint`.
- `std::binary_search` só diz sim ou não; `std::lower_bound` devolve um iterador para o primeiro item não menor que o alvo, ou `end()`.

## ideia.md

```md
# O invariante escreve o código
Invariante: **se o alvo existe, está em [baixo, alto]**.
Comece com `baixo = 0` e `alto = size() - 1`: o vetor inteiro.
`while (baixo <= alto)`: o intervalo ainda não está vazio.
Cortes `meio + 1` e `meio - 1`: a[meio] já foi olhado, e o intervalo sempre encolhe.
Meio: `baixo + (alto - baixo) / 2`. A soma `baixo + alto` pode passar do limite do tipo.
`std::midpoint(baixo, alto)` faz essa conta sem estourar.
```

```notes
4 = "Com `baixo == alto` ainda falta olhar um item."
```

## armadilha.cpp

{{quiz:c3-trap-7}}

## meio_sem_estouro.cpp

```cpp
#include <cstdint>
#include <numeric>
#include <print>

// indices de 32 bits sem sinal
std::uint32_t meio_ingenuo(std::uint32_t lo, std::uint32_t hi) { return (lo + hi) / 2; }

std::uint32_t meio_seguro(std::uint32_t lo, std::uint32_t hi) { return lo + (hi - lo) / 2; }

int main() {
    std::uint32_t lo = 3'000'000'000;
    std::uint32_t hi = 4'000'000'000;
    std::println("soma em 64 bits: {}", std::uint64_t{lo} + hi);
    std::println("(lo + hi) / 2: {}", meio_ingenuo(lo, hi));
    std::println("lo + (hi - lo) / 2: {}", meio_seguro(lo, hi));
    std::println("std::midpoint: {}", std::midpoint(lo, hi));
}
```

```output
soma em 64 bits: 7000000000
(lo + hi) / 2: 1352516352
lo + (hi - lo) / 2: 3500000000
std::midpoint: 3500000000
```

```notes
6 = "A soma passa de 2^32 e dá a volta."
8 = "`hi - lo` cabe no tipo sempre que `lo <= hi`."
```

## primeira_ocorrencia.cpp

```cpp
#include <algorithm>
#include <cstddef>
#include <print>
#include <span>
#include <vector>

int primeira(std::span<const int> a, int alvo) {
    std::size_t lo = 0;
    std::size_t hi = a.size(); // meio-aberto: [lo, hi)
    while (lo < hi) {
        std::size_t meio = lo + (hi - lo) / 2;
        if (a[meio] < alvo) {
            lo = meio + 1;
        } else {
            hi = meio;
        }
    }
    bool achou = lo < a.size() && a[lo] == alvo;
    return achou ? static_cast<int>(lo) : -1;
}

int main() {
    std::vector<int> a{10, 20, 20, 20, 30};
    std::println("binary_search, 20: {}", std::ranges::binary_search(a, 20));
    std::println("primeira, 20: {}", primeira(a, 20));

    auto it = std::ranges::lower_bound(a, 20);
    std::println("lower_bound, 20: {}", it - a.begin());
    auto vaga = std::ranges::lower_bound(a, 25);
    std::println("lower_bound, 25: {}", vaga - a.begin());
    std::println("*vaga: {}", *vaga);
}
```

```output
binary_search, 20: true
primeira, 20: 1
lower_bound, 20: 1
lower_bound, 25: 4
*vaga: 30
```

```notes
9 = "Outro invariante, outro laço: `<` e `hi = mid`."
28 = "Iterador menos `begin()` é a posição."
31 = "O 25 não existe: o iterador para no 30."
```

```panel
kind = "text"
title = "O que a std devolve"
lines = [
  "`binary_search`: um `bool`.",
  "`lower_bound`: um iterador; `end()` se todos são menores. Antes de usar `*it`, confira.",
  "As duas exigem a sequência já ordenada.",
]
```

# Escrever sua própria busca binária sem bug {track=php}

- Cada linha sai do invariante: se o alvo existe, está entre lo e hi, então laço com <= e cortes com ±1.
- O meio é lo + intdiv(hi - lo, 2): passando de PHP_INT_MAX a soma vira float, que o intdiv recusa.
- O PHP não traz busca binária: array_search anda um por um, O(n).
- Os índices precisam ser 0, 1, 2…: depois de unset, array_values os renumera.

## ideia.md

```md
# O invariante escreve o código
Invariante: **se o alvo existe, está em [lo, hi]**.
Comece com `$lo = 0` e `$hi = count($a) - 1`: a lista toda.
`while ($lo <= $hi)`: o intervalo ainda não esvaziou.
Cortes `$mid + 1` e `$mid - 1`: `$a[$mid]` já foi conferido, e o intervalo sempre encolhe.
Meio: `$lo + intdiv($hi - $lo, 2)`, que continua int.
Numa lista de textos ordenada com `SORT_STRING`, compare com `strcmp`, não com `<`.
Acabou o laço: o alvo não existe. Errar o ±1 dá laço infinito ou item pulado.
```

```notes
4 = "Com `$lo == $hi` ainda falta conferir um item."
```

```panel
kind = "flow"
title = "A busca no quadro"
steps = [
  "lo = 0, hi = n - 1",
  "while lo <= hi",
  "mid = lo + intdiv(hi - lo, 2)",
  "a[mid] === alvo",
  "a[mid] < alvo",
  "a[mid] > alvo",
  "fim do laço",
]
```

## armadilha.php

{{quiz:c3-trap-8}}

## meio_sem_estouro.php

```php
<?php
declare(strict_types=1);

function metade(mixed $soma): int
{
    return intdiv($soma, 2);
}

// dois índices perto do maior int
$baixo = PHP_INT_MAX - 10;
$alto = PHP_INT_MAX - 2;

echo "baixo + alto: ", gettype($baixo + $alto), "\n";
try {
    $meio = metade($baixo + $alto);
} catch (TypeError $e) {
    echo "intdiv recusa um float\n";
}

$meio = $baixo + intdiv($alto - $baixo, 2);
echo "meio seguro: ", gettype($meio), ", ",
    $meio === PHP_INT_MAX - 6 ? "certo" : "errado", "\n";
```

```output
baixo + alto: double
intdiv recusa um float
meio seguro: integer, certo
```

```notes
13 = "Passando de `PHP_INT_MAX` a soma vira float, e um float não guarda todo int."
20 = "A diferença entre as pontas é pequena, então essa soma nunca sai do limite."
```

## primeira_ocorrencia.php

```php
<?php
declare(strict_types=1);

/** @param list<int> $a */
function primeira(array $a, int $alvo): int
{
    $lo = 0;
    $hi = count($a) - 1;
    $candidato = -1;
    while ($lo <= $hi) {
        $mid = $lo + intdiv($hi - $lo, 2);
        if ($a[$mid] === $alvo) {
            $candidato = $mid;
            $hi = $mid - 1;
        } elseif ($a[$mid] < $alvo) {
            $lo = $mid + 1;
        } else {
            $hi = $mid - 1;
        }
    }
    return $candidato;
}

$a = [10, 20, 20, 20, 30];
echo "array_search, 20: ", array_search(20, $a), "\n";
echo "primeira, 20: ", primeira($a, 20), "\n";
echo "primeira, 25: ", primeira($a, 25), "\n";

unset($a[0]); // as chaves agora começam em 1
echo "chaves: ", implode(' ', array_keys($a)), "\n";
$a = array_values($a); // renumera a partir de 0
echo "chaves: ", implode(' ', array_keys($a)), "\n";
```

```output
array_search, 20: 1
primeira, 20: 1
primeira, 25: -1
chaves: 1 2 3 4
chaves: 0 1 2 3
```

```notes
13 = "Achou: guarda e continua à esquerda."
25 = "`array_search` olha um por um, então não precisa de lista ordenada."
29 = "`unset` mantém as outras chaves: a posição 0 passa a faltar."
```

```panel
kind = "text"
title = "O que as funções devolvem"
lines = [
  "`array_search`: a chave, ou **false**. Compara um por um.",
  "Uma busca binária sua: o índice, ou **-1** (ou o marcador que você escolher).",
]
```

# Mais fundo: do índice do banco ao problema sem atalho

- O B-tree divide por centenas a cada nível, por isso um bilhão de linhas cabe em 3 ou 4 leituras de página.
- O planejador troca o índice por seq scan quando a consulta traz boa parte da tabela: leitura aleatória custa mais que sequencial.
- Problema O(n!) não se resolve com hardware: troco por heurística.

## ideia.md

```md
# Do meio ao B-tree
A binária divide por 2. O índice **B-tree** divide pelo **fan-out**: cada nó é uma página com centenas de chaves.
Fan-out 500: um nível cobre 500 chaves, dois 250 mil, três 125 milhões, quatro passam de 60 bilhões.
Os níveis de cima são poucos e muito usados: ficam em memória.
Mas cada linha achada pelo índice é uma leitura de página num lugar qualquer do disco. Ler a tabela inteira em ordem (**seq scan**) custa bem menos por página.
```

```panel
kind = "bars"
title = "Leituras para achar 1 entre 1 bilhão"
caption = "Mesma ideia, outro fator de divisão. Detalhes no módulo de índices."
items = [
  { label = "binária", value = 30.0, color = "num" },
  { label = "B-tree (fan-out 500)", value = 4.0, color = "ok" },
]
```

## incidente-plano.log

{{quiz:c4-incident-1}}
