+++
title = "Comece aqui: o que é um algoritmo"
npc = "Dona Receita, a Cozinheira"
hello = [
  "Bem-vindo ao térreo da Torre! Na minha cozinha todo prato começa por uma receita.",
  "Passo errado na ordem, o bolo desanda. Passo a mais, você perde a tarde.",
]
after = "Lá em cima vão te perguntar: se o caldeirão dobrar, quanto cresce o trabalho?"

[techniques.count-steps]
name = "Contar passos, não segundos"
desc = "Compare receitas pelo número de passos e por como ele cresce com n, não pelo relógio."

[techniques.contains-in-loop]
name = "Set para consultar no laço"
desc = "Procurar numa lista custa O(n) por item; um conjunto hash montado antes do laço consulta em O(1) (em Java, um HashSet no lugar de contains numa List)."

[techniques.two-pointers]
name = "Dois dedos em listas ordenadas"
desc = "Com as duas listas em ordem, avance o dedo do menor: os comuns saem em O(n + m), sem memória extra."
+++

# Contar passos, não segundos

- Algoritmo é uma receita: entrada, passos numa ordem, saída. Roda igual em qualquer linguagem e máquina.
- Comparo receitas contando passos em função de n, não segundos: a máquina muda, os passos não.
- Um por um é O(n): n dobra, o trabalho dobra. Cortar ao meio é O(log n): n dobra, +1 passo.
- Em backend, n é linhas, itens ou registros: a pergunta é "se n crescer 100x, o que acontece?".

## ideia.md

```md
# Contar passos, não segundos
Algoritmo é uma **receita**: passos claros, numa ordem, com um fim.
Compare receitas **contando passos**, não segundos: a máquina muda, os passos não.
**n** é o tamanho da entrada. Se n cresce, quanto cresce o trabalho?
- Olhar um por um é **O(n)**: n dobra, o trabalho dobra.
- Cortar ao meio é **O(log n)**: n dobra, só +1 passo.
```

```notes
4 = "No backend, n é linhas, itens ou pedidos do lote, nunca o tamanho do código."
```

```panel
kind = "flow"
title = "Entrada, passos, saída"
steps = [
  "Entrada",
  "Algoritmo",
  "Saída",
]
```

```panel
kind = "table"
title = "Dobrar a lista"
caption = "Passos no pior caso. Ao meio, mil vezes mais itens custam só 10 passos a mais."
header = ["n", "um por um", "ao meio"]
rows = [
  ["16", "16", "5"],
  ["1.024", "1.024", "11"],
  ["1 milhão", "1 milhão", "20"],
  ["1 bilhão", "1 bilhão", "30"],
]
```

## ContarPassos.java

```java
public class ContarPassos {
    // olhar um por um: até n passos
    static int umPorUm(int n) {
        return n;
    }

    // cortar ao meio até sobrar 1 carta
    static int aoMeio(int n) {
        int passos = 1;
        while (n > 1) {
            n = n / 2;
            passos++;
        }
        return passos;
    }

    public static void main(String[] args) {
        System.out.println("     n | um por um | ao meio");
        for (int n = 16; n <= 256; n *= 2) {
            System.out.printf("%6d | %9d | %7d%n",
                n, umPorUm(n), aoMeio(n));
        }
        System.out.println("n dobrou: O(n) dobra junto.");
        System.out.println("O(log n) ganha só +1 passo.");
    }
}
```

```output
     n | um por um | ao meio
    16 |        16 |       5
    32 |        32 |       6
    64 |        64 |       7
   128 |       128 |       8
   256 |       256 |       9
n dobrou: O(n) dobra junto.
O(log n) ganha só +1 passo.
```

```notes
9 = "Começa em 1: conta a última carta virada. 16 cartas, 5 viradas, como no jogo da página."
11 = "Cada volta descarta metade do que sobrou. Por isso n dobrar custa só +1 volta."
```

```rust name=contar_passos.rs
// olhar um por um: até n passos
fn um_por_um(n: u32) -> u32 {
    n
}

// cortar ao meio até sobrar 1 carta
fn ao_meio(mut n: u32) -> u32 {
    let mut passos = 1;
    while n > 1 {
        n /= 2;
        passos += 1;
    }
    passos
}

fn main() {
    println!("     n | um por um | ao meio");
    let mut n = 16;
    while n <= 256 {
        println!("{n:6} | {:9} | {:7}", um_por_um(n), ao_meio(n));
        n *= 2;
    }
    println!("n dobrou: O(n) dobra junto.");
    println!("O(log n) ganha só +1 passo.");
}
```

```output
     n | um por um | ao meio
    16 |        16 |       5
    32 |        32 |       6
    64 |        64 |       7
   128 |       128 |       8
   256 |       256 |       9
n dobrou: O(n) dobra junto.
O(log n) ganha só +1 passo.
```

```notes
8 = "Começa em 1: conta a última carta virada. 16 cartas, 5 viradas, como no jogo da página."
10 = "Cada volta descarta metade do que sobrou. Por isso n dobrar custa só +1 volta."
```

```python name=contar_passos.py
# olhar um por um: até n passos
def um_por_um(n):
    return n


# cortar ao meio até sobrar 1 carta
def ao_meio(n):
    passos = 1
    while n > 1:
        n //= 2
        passos += 1
    return passos


print("     n | um por um | ao meio")
for n in (16, 32, 64, 128, 256):
    print(f"{n:6} | {um_por_um(n):9} | {ao_meio(n):7}")
print("n dobrou: O(n) dobra junto.")
print("O(log n) ganha só +1 passo.")
```

```output
     n | um por um | ao meio
    16 |        16 |       5
    32 |        32 |       6
    64 |        64 |       7
   128 |       128 |       8
   256 |       256 |       9
n dobrou: O(n) dobra junto.
O(log n) ganha só +1 passo.
```

```notes
8 = "Começa em 1: conta a última carta virada. 16 cartas, 5 viradas, como no jogo da página."
10 = "Cada volta joga fora metade do que sobrou. Por isso dobrar n custa só +1 volta."
```

```go name=contar_passos.go
package main

import "fmt"

// olhar um por um: até n passos
func umPorUm(n int) int {
	return n
}

// cortar ao meio até sobrar 1 carta
func aoMeio(n int) int {
	passos := 1
	for n > 1 {
		n /= 2
		passos++
	}
	return passos
}

func main() {
	fmt.Println("     n | um por um | ao meio")
	for n := 16; n <= 256; n *= 2 {
		fmt.Printf("%6d | %9d | %7d\n", n, umPorUm(n), aoMeio(n))
	}
	fmt.Println("n dobrou: O(n) dobra junto.")
	fmt.Println("O(log n) ganha só +1 passo.")
}
```

```output
     n | um por um | ao meio
    16 |        16 |       5
    32 |        32 |       6
    64 |        64 |       7
   128 |       128 |       8
   256 |       256 |       9
n dobrou: O(n) dobra junto.
O(log n) ganha só +1 passo.
```

```notes
12 = "Começa em 1: conta a última carta virada. 16 cartas, 5 viradas, como no jogo da página."
14 = "Cada volta descarta metade do que sobrou. Por isso dobrar n custa só +1 volta."
```

```typescript name=contar-passos.ts
// olhar um por um: até n passos
const umPorUm = (n: number) => n;

// cortar ao meio até sobrar 1 carta
function aoMeio(n: number) {
  let passos = 1;
  for (let resto = n; resto > 1; resto = Math.floor(resto / 2)) {
    passos++;
  }
  return passos;
}

const col = (valor: number, largura: number) => String(valor).padStart(largura);

console.log("     n | um por um | ao meio");
for (const n of [16, 32, 64, 128, 256]) {
  console.log(`${col(n, 6)} | ${col(umPorUm(n), 9)} | ${col(aoMeio(n), 7)}`);
}
console.log("n dobrou: O(n) dobra junto.");
console.log("O(log n) ganha só +1 passo.");
```

```output
     n | um por um | ao meio
    16 |        16 |       5
    32 |        32 |       6
    64 |        64 |       7
   128 |       128 |       8
   256 |       256 |       9
n dobrou: O(n) dobra junto.
O(log n) ganha só +1 passo.
```

```notes
6 = "Começa em 1: conta a última carta virada. 16 cartas, 5 viradas, como no jogo da página."
7 = "Cada volta descarta metade do que sobrou. Por isso n dobrar custa só +1 volta."
```

```kotlin name=contar_passos.kt
// olhar um por um: até n passos
fun umPorUm(n: Int) = n

// cortar ao meio até sobrar 1 carta
fun aoMeio(n: Int): Int {
    var resto = n
    var passos = 1
    while (resto > 1) {
        resto /= 2
        passos++
    }
    return passos
}

fun main() {
    println("     n | um por um | ao meio")
    for (n in listOf(16, 32, 64, 128, 256)) {
        println("%6d | %9d | %7d".format(n, umPorUm(n), aoMeio(n)))
    }
    println("n dobrou: O(n) dobra junto.")
    println("O(log n) ganha só +1 passo.")
}
```

```output
     n | um por um | ao meio
    16 |        16 |       5
    32 |        32 |       6
    64 |        64 |       7
   128 |       128 |       8
   256 |       256 |       9
n dobrou: O(n) dobra junto.
O(log n) ganha só +1 passo.
```

```notes
7 = "Começa em 1: conta a última carta virada. 16 cartas, 5 viradas, como no jogo da página."
9 = "Cada volta descarta metade do que sobrou. Por isso n dobrar custa só +1 volta."
```

```cpp name=contar_passos.cpp
#include <print>

// olhar um por um: ate n passos
int um_por_um(int n) { return n; }

// cortar ao meio ate sobrar 1 carta
int ao_meio(int n) {
    int passos = 1;
    while (n > 1) {
        n /= 2;
        passos++;
    }
    return passos;
}

int main() {
    std::println("     n | um por um | ao meio");
    for (int n = 16; n <= 256; n *= 2) {
        std::println("{:6} | {:9} | {:7}", n, um_por_um(n), ao_meio(n));
    }
    std::println("n dobrou: O(n) dobra junto.");
    std::println("O(log n) ganha so +1 passo.");
}
```

```output
     n | um por um | ao meio
    16 |        16 |       5
    32 |        32 |       6
    64 |        64 |       7
   128 |       128 |       8
   256 |       256 |       9
n dobrou: O(n) dobra junto.
O(log n) ganha so +1 passo.
```

```notes
8 = "Começa em 1: conta a última carta virada. 16 cartas, 5 viradas, como no jogo da página."
10 = "Cada volta descarta metade do que sobrou. Por isso n dobrar custa só +1 volta."
```

```php name=contar_passos.php
<?php
declare(strict_types=1);

// olhar um por um: até n passos
function umPorUm(int $n): int
{
    return $n;
}

// cortar ao meio até sobrar 1 carta
function aoMeio(int $n): int
{
    $passos = 1;
    while ($n > 1) {
        $n = intdiv($n, 2);
        $passos++;
    }
    return $passos;
}

echo "     n | um por um | ao meio\n";
for ($n = 16; $n <= 256; $n *= 2) {
    printf("%6d | %9d | %7d\n",
        $n, umPorUm($n), aoMeio($n));
}
echo "n dobrou: O(n) dobra junto.\n";
echo "O(log n) ganha só +1 passo.\n";
```

```output
     n | um por um | ao meio
    16 |        16 |       5
    32 |        32 |       6
    64 |        64 |       7
   128 |       128 |       8
   256 |       256 |       9
n dobrou: O(n) dobra junto.
O(log n) ganha só +1 passo.
```

```notes
13 = "Começa em 1: conta a última carta virada. 16 cartas, 5 viradas, como no jogo da página."
15 = "`intdiv` divide e descarta o resto. Cada volta joga fora metade, então dobrar n custa só +1 volta."
```

# O que o Big O guarda e o que joga fora

- Big O é a forma do crescimento de tempo ou memória, em geral no pior caso.
- Joga fora constantes e termos menores, então não diz segundos.
- n ×100 dá ×100 em O(n) e ×10.000 em O(n²): 1 s com mil linhas vira ~3 h com 100 mil.
- N+1 é O(n) em idas ao banco: corto as idas, não troco o servidor.

## ideia.md

```md
# O que o Big O guarda e o que joga fora
- Guarda a **forma do crescimento** de tempo ou memória, em geral no **pior caso**.
- Joga fora **constantes**: 2n + 10 passos é O(n).
- Joga fora **termos menores**: n² + n é O(n²).
- **Não diz segundos**: num n concreto, a constante decide quem ganha.
- Para estimar, aplique a razão de n à classe: n ×100 é ×100 em O(n), ×10.000 em O(n²).
```

```notes
3 = "Na entrevista em inglês: worst case, constant factors, lower-order terms."
5 = "Uma ida ao banco custa ~1 ms; uma comparação na memória, ~1 ns. Uma ida por item vira n idas: traga tudo de uma vez."
```

```panel
kind = "table"
title = "As classes que você vai ver"
header = ["Classe", "Em palavras", "No backend"]
rows = [
  ["O(1)", "não depende de n", "`HashMap.get`, `HashSet.contains`"],
  ["O(log n)", "corta ao meio", "índice do banco, `Collections.binarySearch`"],
  ["O(n)", "olha um por um", "`List.contains`, varrer o resultado"],
  ["O(n log n)", "bom jeito de ordenar", "`list.sort`, ORDER BY sem índice"],
  ["O(n²)", "cada um contra todos", "laço dentro de laço"],
]
```

## Estimar.java

```java
import java.util.Locale;

public class Estimar {
    static Locale BR = Locale.of("pt", "BR");

    public static void main(String[] args) {
        double base = 1.0;    // s, medido com n0
        double n0 = 1_000;    // no teste
        double n1 = 100_000;  // em produção
        double r = n1 / n0;   // n cresceu 100x

        long lin = Math.round(base * r);
        long nlog = Math.round(base * r
            * Math.log(n1) / Math.log(n0));
        long quad = Math.round(base * r * r);

        linha("O(n):", lin);
        linha("O(n log n):", nlog);
        linha("O(n²):", quad);
        System.out.printf(BR, "~%.1f h no O(n²)%n",
            quad / 3600.0);
    }

    static void linha(String classe, long s) {
        System.out.printf(BR, "%-11s %,6d s%n",
            classe, s);
    }
}
```

```output
O(n):          100 s
O(n log n):    167 s
O(n²):      10.000 s
~2,8 h no O(n²)
```

```notes
13 = "log de 100 mil ÷ log de mil = 5 ÷ 3: só ~1,7x mais que O(n)."
15 = "O código não mudou; mudou o n. É o \"funciona no meu computador\" da página."
```

```rust name=estimar.rs
fn main() {
    let base = 1.0_f64; // s, medido com n0
    let n0 = 1_000.0_f64; // no teste
    let n1 = 100_000.0_f64; // em produção
    let r = n1 / n0; // n cresceu 100x

    let lin = (base * r).round() as u64;
    let nlog = (base * r * n1.ln() / n0.ln()).round() as u64;
    let quad = (base * r * r).round() as u64;

    linha("O(n):", lin);
    linha("O(n log n):", nlog);
    linha("O(n²):", quad);
    let horas = format!("{:.1}", quad as f64 / 3600.0);
    println!("~{} h no O(n²)", horas.replace('.', ","));
}

// milhar com ponto
fn milhar(n: u64) -> String {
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

fn linha(classe: &str, s: u64) {
    println!("{classe:<11} {:>6} s", milhar(s));
}
```

```output
O(n):          100 s
O(n log n):    167 s
O(n²):      10.000 s
~2,8 h no O(n²)
```

```notes
8 = "log de 100 mil ÷ log de mil = 5 ÷ 3: só ~1,7x o O(n)."
9 = "O código não mudou; mudou o n. É o \"funciona no meu computador\" da página."
```

```python name=estimar.py
import math

base = 1.0  # s, medido com n0
n0 = 1_000  # no teste
n1 = 100_000  # em produção
r = n1 / n0  # n cresceu 100x

lin = round(base * r)
nlog = round(base * r * math.log(n1) / math.log(n0))
quad = round(base * r * r)

for nome, s in (("O(n):", lin), ("O(n log n):", nlog), ("O(n²):", quad)):
    print(f"{nome:<11} {f'{s:,}'.replace(',', '.'):>6} s")
print(f"~{quad / 3600:.1f} h no O(n²)".replace(".", ","))
```

```output
O(n):          100 s
O(n log n):    167 s
O(n²):      10.000 s
~2,8 h no O(n²)
```

```notes
9 = "log 100.000 ÷ log 1.000 = 5 ÷ 3: só ~1,7x a mais que O(n)."
10 = "O código não mudou; o n mudou. É o \"na minha máquina funciona\" da página."
```

```go name=estimar.go
package main

import (
	"fmt"
	"math"
)

func main() {
	base := 1.0    // s, medido com n0
	n0 := 1000.0   // no teste
	n1 := 100000.0 // em produção
	r := n1 / n0   // n cresceu 100x

	lin := base * r
	nlog := base * r * math.Log(n1) / math.Log(n0)
	quad := base * r * r

	fmt.Printf("%-11s %6.0f s\n", "O(n):", lin)
	fmt.Printf("%-11s %6.0f s\n", "O(n log n):", nlog)
	fmt.Printf("%-11s %6.0f s\n", "O(n²):", quad)
	decimos := int(math.Round(quad / 360))
	fmt.Printf("~%d,%d h no O(n²)\n", decimos/10, decimos%10)
}
```

```output
O(n):          100 s
O(n log n):    167 s
O(n²):       10000 s
~2,8 h no O(n²)
```

```notes
15 = "log 100.000 ÷ log 1.000 = 5 ÷ 3: só ~1,7x a mais que o O(n)."
12 = "O código não mudou; o n mudou. É o \"na minha máquina funciona\" da página."
```

```typescript name=estimar.ts
const base = 1.0; // s, medido com n0
const n0 = 1_000; // no teste
const n1 = 100_000; // em produção
const r = n1 / n0; // n cresceu 100x

const estimativas: [string, number][] = [
  ["O(n):", base * r],
  ["O(n log n):", base * r * (Math.log(n1) / Math.log(n0))],
  ["O(n²):", base * r * r],
];

const inteiro = new Intl.NumberFormat("pt-BR", { maximumFractionDigits: 0 });
for (const [nome, segundos] of estimativas) {
  console.log(`${nome.padEnd(11)} ${inteiro.format(segundos).padStart(6)} s`);
}
const horas = (base * r * r) / 3600;
console.log(`~${horas.toFixed(1).replace(".", ",")} h no O(n²)`);
```

```output
O(n):          100 s
O(n log n):    167 s
O(n²):      10.000 s
~2,8 h no O(n²)
```

```notes
8 = "log de 100 mil ÷ log de mil = 5 ÷ 3: só ~1,7x mais que O(n)."
9 = "O código não mudou; mudou o n. É o \"funciona no meu computador\" da página."
```

```kotlin name=estimar.kt
import java.util.Locale
import kotlin.math.ln
import kotlin.math.roundToLong

val br: Locale = Locale.of("pt", "BR")

fun main() {
    val base = 1.0       // s, medido com n0
    val n0 = 1_000.0     // no teste
    val n1 = 100_000.0   // em produção
    val r = n1 / n0      // n cresceu 100x

    val lin = (base * r).roundToLong()
    val nlog = (base * r * ln(n1) / ln(n0)).roundToLong()
    val quad = (base * r * r).roundToLong()

    linha("O(n):", lin)
    linha("O(n log n):", nlog)
    linha("O(n²):", quad)
    println("~%.1f h no O(n²)".format(br, quad / 3600.0))
}

fun linha(classe: String, s: Long) =
    println("%-11s %,6d s".format(br, classe, s))
```

```output
O(n):          100 s
O(n log n):    167 s
O(n²):      10.000 s
~2,8 h no O(n²)
```

```notes
14 = "log de 100 mil ÷ log de mil = 5 ÷ 3: só ~1,7x mais que O(n)."
15 = "O código não mudou; mudou o n. É o \"funciona no meu computador\" da página."
```

```cpp name=estimar.cpp
#include <cmath>
#include <print>

int main() {
    double base = 1.0;   // s, medido com n0
    double n0 = 1'000;   // no teste
    double n1 = 100'000; // em producao
    double r = n1 / n0;  // n cresceu 100x

    double quad = base * r * r;
    std::println("{:<11} {:6.0f} s", "O(n):", base * r);
    std::println("{:<11} {:6.0f} s", "O(n log n):", base * r * std::log(n1) / std::log(n0));
    std::println("{:<11} {:6.0f} s", "O(n^2):", quad);

    long long decimos = std::llround(quad / 360);
    std::println("~{},{} h no O(n^2)", decimos / 10, decimos % 10);
}
```

```output
O(n):          100 s
O(n log n):    167 s
O(n^2):      10000 s
~2,8 h no O(n^2)
```

```notes
12 = "log de 100 mil ÷ log de mil = 5 ÷ 3: só ~1,7x mais que O(n)."
13 = "O código não mudou; mudou o n. É o \"funciona no meu computador\" da página."
```

```php name=estimar.php
<?php
declare(strict_types=1);

$base = 1.0;    // s, medido com n0
$n0 = 1_000;    // no teste
$n1 = 100_000;  // em produção
$r = $n1 / $n0; // n cresceu 100x

$lin = round($base * $r);
$nlog = round($base * $r * log($n1) / log($n0));
$quad = round($base * $r * $r);

$linhas = ["O(n):" => $lin, "O(n log n):" => $nlog,
    "O(n²):" => $quad];
foreach ($linhas as $classe => $s) {
    // mb_str_pad conta caracteres: ² ocupa dois bytes
    printf("%s %6s s\n", mb_str_pad($classe, 11),
        number_format($s, 0, ',', '.'));
}
printf("~%s h no O(n²)\n",
    number_format($quad / 3600, 1, ',', '.'));
```

```output
O(n):          100 s
O(n log n):    167 s
O(n²):      10.000 s
~2,8 h no O(n²)
```

```notes
10 = "log 100.000 ÷ log 1.000 = 5 ÷ 3: só ~1,7x a mais que O(n)."
20 = "O código não mudou; n mudou. É o \"na minha máquina funciona\" da página."
```

## incidente-relatorio.log

{{quiz:c2-incident-1}}

# A estrutura decide o preço do passo

- List.contains olha um por um, O(n); HashSet.contains vai direto, O(1) em média.
- contains numa List dentro de um laço vira O(n²); um HashSet montado antes do laço deixa O(n).
- Interseção de duas listas: dois laços O(n·m); HashSet O(n + m) com O(n) de memória; dois ponteiros O(n + m) sem memória, se já vêm em ordem.
- Trocar memória por tempo é a decisão: digo o que ganho e quanto de memória pago.

## ideia.md

```md
# A estrutura decide o preço do passo
Gaveta com divisórias acha rápido; cesto guarda rápido. Cada estrutura escolhe o que fica barato.
- `List.contains` olha um por um: **O(n)**. `HashSet.contains` vai direto: **O(1)** em média.
- `contains` de List dentro do laço: n × n. HashSet montado antes do laço: n.
- O preço é memória: o conjunto ocupa O(n). É **trocar memória por tempo**.
- Listas já em ordem: **dois ponteiros**, um dedo em cada, sem memória extra.
```

```notes
3 = "Em média: o hash leva direto à gaveta. O pior caso aparece no extra."
6 = "Avance o dedo do menor: ele não pode aparecer mais adiante na outra lista."
```

```panel
kind = "table"
title = "Duas listas: quais IDs estão nas duas?"
caption = "Com 100 mil em cada: 10 bilhões de comparações contra ~200 mil passos."
header = ["Receita", "Tempo", "Memória extra", "Quando serve"]
rows = [
  ["dois laços", "O(n·m)", "nenhuma", "listas pequenas"],
  ["HashSet de uma, consulta a outra", "O(n + m)", "O(n)", "caso geral"],
  ["dois ponteiros", "O(n + m)", "nenhuma", "listas que já chegam ordenadas (ORDER BY)"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Intersecao.java

```java
import java.util.*;

public class Intersecao {
    public static void main(String[] args) {
        List<Integer> a = new ArrayList<>();
        List<Integer> b = new ArrayList<>();
        for (int i = 1; i <= 10_000; i++) {
            a.add(i * 2); // pares
            b.add(i * 3); // múltiplos de 3
        }

        long passos = 0;
        int comuns = 0;
        for (int x : a)
            for (int y : b) {
                passos++;
                if (x == y) comuns++;
            }
        System.out.println("dois laços: " + passos
            + " passos, " + comuns + " comuns");

        passos = 0;
        comuns = 0;
        Set<Integer> vistos = new HashSet<>(a);
        passos += a.size();
        for (int y : b) {
            passos++;
            if (vistos.contains(y)) comuns++;
        }
        System.out.println("HashSet: " + passos
            + " passos, " + comuns + " comuns");
    }
}
```

```output
dois laços: 100000000 passos, 3333 comuns
HashSet: 20000 passos, 3333 comuns
```

```notes
24 = "Uma passada: O(n). É aqui que você paga a memória."
28 = "Cada consulta vai direto à gaveta: O(1) em média."
```

```rust name=interseccao.rs
use std::collections::HashSet;

fn main() {
    let a: Vec<u32> = (1..=10_000).map(|i| i * 2).collect(); // pares
    let b: Vec<u32> = (1..=10_000).map(|i| i * 3).collect(); // múltiplos de 3

    let mut passos: u64 = 0;
    let mut comuns = 0;
    for x in &a {
        for y in &b {
            passos += 1;
            if x == y {
                comuns += 1;
            }
        }
    }
    println!("dois laços: {passos} passos, {comuns} comuns");

    passos = 0;
    comuns = 0;
    let vistos: HashSet<u32> = a.iter().copied().collect();
    passos += a.len() as u64;
    for y in &b {
        passos += 1;
        if vistos.contains(y) {
            comuns += 1;
        }
    }
    println!("HashSet: {passos} passos, {comuns} comuns");
}
```

```output
dois laços: 100000000 passos, 3333 comuns
HashSet: 20000 passos, 3333 comuns
```

```notes
21 = "Uma passada: O(n). É aqui que você paga a memória."
25 = "Cada consulta vai direto à gaveta: O(1) em média."
```

```python name=interseccao.py
a = [i * 2 for i in range(1, 3_001)]  # pares
b = [i * 3 for i in range(1, 3_001)]  # múltiplos de 3

passos = comuns = 0
for x in a:
    for y in b:
        passos += 1
        if x == y:
            comuns += 1
print(f"dois laços: {passos} passos, {comuns} comuns")

vistos = set(a)
passos = len(a)
comuns = 0
for y in b:
    passos += 1
    if y in vistos:
        comuns += 1
print(f"set: {passos} passos, {comuns} comuns")
```

```output
dois laços: 9000000 passos, 1000 comuns
set: 6000 passos, 1000 comuns
```

```notes
12 = "Uma passada: O(n). É aqui que se paga a memória."
17 = "Cada busca vai direto à gaveta: O(1) em média."
```

```go name=interseccao.go
package main

import "fmt"

func main() {
	var a, b []int
	for i := 1; i <= 3000; i++ {
		a = append(a, i*2) // pares
		b = append(b, i*3) // múltiplos de 3
	}

	passos, comuns := 0, 0
	for _, x := range a {
		for _, y := range b {
			passos++
			if x == y {
				comuns++
			}
		}
	}
	fmt.Printf("dois laços: %d passos, %d comuns\n", passos, comuns)

	vistos := make(map[int]bool, len(a))
	for _, x := range a {
		vistos[x] = true
	}
	passos, comuns = len(a), 0
	for _, y := range b {
		passos++
		if vistos[y] {
			comuns++
		}
	}
	fmt.Printf("set: %d passos, %d comuns\n", passos, comuns)
}
```

```output
dois laços: 9000000 passos, 1000 comuns
set: 6000 passos, 1000 comuns
```

```notes
23 = "Uma passada: O(n). É aqui que se paga a memória."
30 = "Cada consulta vai direto à gaveta: O(1) em média."
```

```typescript name=interseccao.ts
const a = Array.from({ length: 10_000 }, (_, i) => (i + 1) * 2); // pares
const b = Array.from({ length: 10_000 }, (_, i) => (i + 1) * 3); // múltiplos de 3

let passos = 0;
let comuns = 0;
for (const x of a) {
  for (const y of b) {
    passos++;
    if (x === y) comuns++;
  }
}
console.log(`dois laços: ${passos} passos, ${comuns} comuns`);

const vistos = new Set(a);
passos = a.length;
comuns = 0;
for (const y of b) {
  passos++;
  if (vistos.has(y)) comuns++;
}
console.log(`Set: ${passos} passos, ${comuns} comuns`);
```

```output
dois laços: 100000000 passos, 3333 comuns
Set: 20000 passos, 3333 comuns
```

```notes
14 = "Uma passada: O(n). É aqui que você paga a memória."
19 = "Cada consulta vai direto à gaveta: O(1) em média."
```

```kotlin name=interseccao.kt
fun main() {
    val a = (1..10_000).map { it * 2 } // pares
    val b = (1..10_000).map { it * 3 } // múltiplos de 3

    var passos = 0L
    var comuns = 0
    for (x in a) {
        for (y in b) {
            passos++
            if (x == y) comuns++
        }
    }
    println("dois laços: $passos passos, $comuns comuns")

    val vistos = a.toHashSet()
    passos = a.size.toLong()
    comuns = 0
    for (y in b) {
        passos++
        if (y in vistos) comuns++
    }
    println("HashSet: $passos passos, $comuns comuns")
}
```

```output
dois laços: 100000000 passos, 3333 comuns
HashSet: 20000 passos, 3333 comuns
```

```notes
15 = "Uma passada: O(n). É aqui que você paga a memória."
20 = "Cada consulta vai direto à gaveta: O(1) em média."
```

```cpp name=interseccao.cpp
#include <print>
#include <unordered_set>
#include <vector>

int main() {
    std::vector<int> a;
    std::vector<int> b;
    for (int i = 1; i <= 10'000; i++) {
        a.push_back(i * 2); // pares
        b.push_back(i * 3); // multiplos de 3
    }

    long long passos = 0;
    int comuns = 0;
    for (int x : a) {
        for (int y : b) {
            passos++;
            if (x == y) {
                comuns++;
            }
        }
    }
    std::println("dois lacos: {} passos, {} comuns", passos, comuns);

    passos = 0;
    comuns = 0;
    std::unordered_set<int> vistos(a.begin(), a.end());
    passos += std::ssize(a);
    for (int y : b) {
        passos++;
        if (vistos.contains(y)) {
            comuns++;
        }
    }
    std::println("unordered_set: {} passos, {} comuns", passos, comuns);
}
```

```output
dois lacos: 100000000 passos, 3333 comuns
unordered_set: 20000 passos, 3333 comuns
```

```notes
27 = "Uma passada: O(n). É aqui que você paga a memória."
31 = "Cada consulta vai direto à gaveta: O(1) em média."
```

```php name=intersecao.php
<?php
declare(strict_types=1);

$a = [];
$b = [];
for ($i = 1; $i <= 3_000; $i++) {
    $a[] = $i * 2; // pares
    $b[] = $i * 3; // múltiplos de 3
}

$passos = 0;
$comuns = 0;
foreach ($a as $x) {
    foreach ($b as $y) {
        $passos++;
        if ($x === $y) {
            $comuns++;
        }
    }
}
echo "dois laços: $passos passos, $comuns comuns\n";

$comuns = 0;
$vistos = array_flip($a); // valores viram chaves
$passos = count($a);
foreach ($b as $y) {
    $passos++;
    if (isset($vistos[$y])) {
        $comuns++;
    }
}
echo "chaves: $passos passos, $comuns comuns\n";
```

```output
dois laços: 9000000 passos, 1000 comuns
chaves: 6000 passos, 1000 comuns
```

```notes
24 = "Uma passada: O(n). É aqui que se paga a memória. O PHP não tem um tipo conjunto na linguagem: os valores viram chaves de um array."
28 = "`isset` pergunta por uma chave e vai direto nela: O(1) em média. `in_array` olharia um por um, O(n)."
```

# Mais fundo: o que o entrevistador cava

- O O(1) do HashSet é médio: um hashCode ruim põe tudo na mesma gaveta, e o lote vira O(n²).
- Pior caso, médio e amortizado são coisas diferentes: ArrayList.add é O(1) amortizado.
- Memória tem Big O e tem constante: um HashSet<Long> pesa umas 8 vezes um long[].
- Ordenar só para usar dois ponteiros custa O(n log n): vale quando a ordem vem de graça ou a memória é o limite.

## pior-medio.md

```md
# Pior caso, caso médio, amortizado
- **Pior**: a entrada mais azarada. **Médio**: o esperado. **Amortizado**: a média numa sequência.
- O O(1) do HashSet é médio: depende do `hashCode` espalhar as chaves pelas gavetas.
- `hashCode` ruim: todas na mesma gaveta, cada consulta O(n), o lote O(n²).
- `ArrayList.add` é O(1) amortizado: cheio, cresce ~50% e copia tudo, mas raramente.
- Memória também tem constante: um `HashSet<Long>` pesa várias vezes um `long[]`.
```

```notes
4 = "Desde o Java 8, gaveta muito cheia vira árvore e cai para O(log n), mas só ajuda se a chave for Comparable."
```

```panel
kind = "bars"
title = "Memória de 100 mil IDs"
caption = "Por item: nó de 32 bytes e Long de 24, mais a tabela de 262.144 gavetas. Conta de 64 bits."
unit = "MB"
items = [
  { label = "long[]", value = 0.8, color = "ok", text = "0,8 MB" },
  { label = "HashSet<Long>", value = 6.6, color = "erro", text = "~6,6 MB" },
]
```

## incidente-hashcode.log

{{quiz:c4-incident-1}}
