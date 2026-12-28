+++
title = "Testes avançados: propriedades e mutação"
npc = "Dona Prumo"
hello = [
  "Eu não passo o prumo em três chapas escolhidas. Passo em mil, sorteadas.",
  "E de vez em quando risco uma de propósito, para ver se o inspetor percebe.",
]
after = "Risco que passa pelo inspetor é inspetor que precisa de treino."

[techniques.general-property]
name = "Propriedade, não só exemplo"
desc = "Declare o que vale para qualquer entrada e deixe a ferramenta gerar centenas de casos e encolher a falha."

[techniques.boundary-test]
name = "Assert na fronteira"
desc = "Mutante sobrevivente pede um teste com assert no valor exato da regra: R$ 100,00, o teto, o zero."
+++

# Propriedade em vez de exemplo

- O teste por exemplo confere o caso em que pensei; a propriedade diz o que vale para qualquer entrada válida.
- A ferramenta gera muitas entradas, com bordas como 0 e 1, e encolhe a falha ao menor caso que ainda falha.
- Depois de corrigir, o caso encolhido vira um teste por exemplo fixo: outra semente pode não sortear esse caso.

## ideia.md

```md
# Propriedade em vez de exemplo
- **Exemplo**: testa o caso em que você pensou. O bug mora no outro.
- **Propriedade**: diz o que vale para toda entrada válida. A soma das partes é o total, nenhuma é negativa.
- A ferramenta gera muitas entradas (1000 no jqwik, 100 no Hypothesis), com bordas como 0, 1 e o máximo.
- Quando uma falha, ela **encolhe** a entrada até o menor caso que ainda falha.
- A **semente** do sorteio reproduz a falha. Outra semente pode não sorteá-lo: o caso encolhido, corrigido, vira teste fixo.
```

```notes
3 = "Outro invariante: a lista ordenada tem os mesmos elementos que a original."
```

```panel
kind = "list"
title = "Em jqwik e Hypothesis"
caption = "jqwik: JUnit 5, 1000; Hypothesis: pytest, 100."
items = [
  "`@Property`",
  "`@ForAll @LongRange(min = 0, max = 1_000_000) long total`",
  "`@ForAll @IntRange(min = 1, max = 12) int n`",
  "`@given(st.integers(0,1_000_000),` `st.integers(1,12))`",
  "`@example(2,4)`",
]
```

## Propriedade.java

```java
import java.util.*;

public class Propriedade {
    // com bug: arredonda e joga a sobra na última
    static long[] dividir(long total, int n) {
        long[] p = new long[n];
        long parte = Math.round((double) total / n);
        Arrays.fill(p, parte);
        p[n - 1] = total - parte * (n - 1);
        return p;
    }
    // vale para QUALQUER entrada válida
    static boolean vale(long total, int n) {
        long[] p = dividir(total, n);
        var s = Arrays.stream(p).summaryStatistics();
        return s.getSum() == total && s.getMin() >= 0
            && s.getMax() - s.getMin() <= 1;
    }

    public static void main(String[] a) {
        System.out.println("exemplo 1000 em 4: "
            + Arrays.toString(dividir(1000, 4)));
        Random rnd = new Random(7);
        for (int i = 1; i <= 1000; i++) {
            long t = rnd.nextLong(1_000_000);
            int n = 1 + rnd.nextInt(12);
            if (vale(t, n)) continue;
            System.out.println("tentativa " + i
                + ": falhou com " + t + " em " + n);
            // encolher enquanto o menor ainda falha
            for (boolean mudou = true; mudou; ) {
                mudou = false;
                for (long m = 0; m < t; m++)
                    if (!vale(m, n)) {
                        t = m; mudou = true; break;
                    }
                if (n > 1 && !vale(t, n - 1)) {
                    n--; mudou = true;
                }
            }
            System.out.println("encolhido: " + t
                + " em " + n + " = "
                + Arrays.toString(dividir(t, n)));
            return;
        }
        System.out.println("1000 entradas, tudo vale");
    }
}
```

```output
exemplo 1000 em 4: [250, 250, 250, 250]
tentativa 7: falhou com 114151 em 11
encolhido: 2 em 4 = [1, 1, 1, -1]
```

```notes
7 = "Arredonda cada parte e joga a sobra na última. Com 2 em 4, a parte é 1 e a última fica 2 − 3 = −1."
13 = "Três propriedades, nenhum valor esperado fixo: soma igual ao total, nenhuma negativa, diferença de no máximo 1."
23 = "Semente fixa: a mesma falha se repete. O jqwik imprime a semente pelo mesmo motivo."
31 = "Tenta entradas menores e fica com a primeira que ainda falha."
```

```kotlin name=propriedade.kt
import java.util.Random
import kotlin.math.roundToLong

// com bug: arredonda e joga a sobra na última
fun dividir(total: Long, n: Int): LongArray {
    val parte = (total.toDouble() / n).roundToLong()
    val p = LongArray(n) { parte }
    p[n - 1] = total - parte * (n - 1)
    return p
}

// vale para QUALQUER entrada válida
fun vale(total: Long, n: Int): Boolean {
    val p = dividir(total, n)
    return p.sum() == total && p.min() >= 0
        && p.max() - p.min() <= 1
}

fun main() {
    println("exemplo 1000 em 4: " +
        dividir(1000, 4).contentToString())
    val rnd = Random(7)
    for (i in 1..1000) {
        var t = rnd.nextLong(1_000_000)
        var n = 1 + rnd.nextInt(12)
        if (vale(t, n)) continue
        println("tentativa $i: falhou com $t em $n")
        // encolher enquanto o menor ainda falha
        do {
            var mudou = false
            val menor = (0 until t).firstOrNull { !vale(it, n) }
            if (menor != null) { t = menor; mudou = true }
            if (n > 1 && !vale(t, n - 1)) { n--; mudou = true }
        } while (mudou)
        println("encolhido: $t em $n = " +
            dividir(t, n).contentToString())
        return
    }
    println("1000 entradas, tudo vale")
}
```

```output
exemplo 1000 em 4: [250, 250, 250, 250]
tentativa 7: falhou com 114151 em 11
encolhido: 2 em 4 = [1, 1, 1, -1]
```

```notes
6 = "Arredonda cada parte e joga a sobra na última. Com 2 em 4, a parte é 1 e a última fica 2 − 3 = −1."
15 = "Três propriedades, nenhum valor esperado fixo: soma igual ao total, nenhuma negativa, diferença de no máximo 1."
22 = "Semente fixa: a mesma falha se repete. O jqwik imprime a semente pelo mesmo motivo."
31 = "Tenta entradas menores e fica com a primeira que ainda falha."
```

```python name=propriedade.py
import random


# com bug: arredonda e joga a sobra na última
def dividir(total: int, n: int) -> list[int]:
    parte = round(total / n)
    partes = [parte] * n
    partes[-1] = total - parte * (n - 1)
    return partes


# vale para QUALQUER entrada válida
def vale(total: int, n: int) -> bool:
    p = dividir(total, n)
    return sum(p) == total and min(p) >= 0 and max(p) - min(p) <= 1


def encolher(total: int, n: int) -> tuple[int, int]:
    # encolher enquanto o menor ainda falha
    while True:
        menores = (m for m in range(total) if not vale(m, n))
        m = next(menores, None)
        if m is not None:
            total = m
        elif n > 1 and not vale(total, n - 1):
            n -= 1
        else:
            return total, n


print("exemplo 1000 em 4:", dividir(1000, 4))
rnd = random.Random(7)
for i in range(1, 1001):
    total = rnd.randrange(1_000_000)
    n = rnd.randint(1, 12)
    if not vale(total, n):
        print(f"tentativa {i}: falhou com {total} em {n}")
        total, n = encolher(total, n)
        print(f"encolhido: {total} em {n} = {dividir(total, n)}")
        break
else:
    print("1000 entradas, tudo vale")
```

```output
exemplo 1000 em 4: [250, 250, 250, 250]
tentativa 2: falhou com 414002 em 11
encolhido: 2 em 4 = [0, 0, 0, 2]
```

```notes
6 = "O `round` do Python leva o meio para o número par: com 2 em 4 a parte é `round(0.5)` = 0 e a última fica 2."
15 = "Três propriedades, nenhum valor esperado fixo: soma igual ao total, nenhuma negativa, diferença de no máximo 1."
32 = "Semente fixa: a mesma falha se repete. Já o Hypothesis guarda o exemplo que falhou e o roda de novo."
21 = "Tenta entradas menores e fica com a primeira que ainda falha."
```

```go name=propriedade.go
package main

import (
	"fmt"
	"math"
	"math/rand/v2"
	"slices"
)

// com bug: arredonda e joga a sobra na última
func dividir(total, n int) []int {
	parte := int(math.Round(float64(total) / float64(n)))
	partes := slices.Repeat([]int{parte}, n)
	partes[n-1] = total - parte*(n-1)
	return partes
}

// vale para QUALQUER entrada válida
func vale(total, n int) bool {
	p := dividir(total, n)
	soma := 0
	for _, v := range p {
		soma += v
	}
	menor, maior := slices.Min(p), slices.Max(p)
	return soma == total && menor >= 0 && maior-menor <= 1
}

// encolher enquanto o menor ainda falha
func encolher(total, n int) (int, int) {
	for mudou := true; mudou; {
		mudou = false
		for m := range total {
			if !vale(m, n) {
				total, mudou = m, true
				break
			}
		}
		if n > 1 && !vale(total, n-1) {
			n, mudou = n-1, true
		}
	}
	return total, n
}

func main() {
	fmt.Println("exemplo 1000 em 4:", dividir(1000, 4))
	rnd := rand.New(rand.NewPCG(7, 0))
	for i := 1; i <= 1000; i++ {
		total := rnd.IntN(1_000_000)
		n := 1 + rnd.IntN(12)
		if vale(total, n) {
			continue
		}
		fmt.Printf("tentativa %d: falhou com %d em %d\n",
			i, total, n)
		total, n = encolher(total, n)
		fmt.Printf("encolhido: %d em %d = %v\n",
			total, n, dividir(total, n))
		return
	}
	fmt.Println("1000 entradas, tudo vale")
}
```

```output
exemplo 1000 em 4: [250 250 250 250]
tentativa 3: falhou com 865393 em 10
encolhido: 2 em 4 = [1 1 1 -1]
```

```notes
12 = "`math.Round` leva o meio para longe do zero: com 2 em 4 a parte é 1 e a última fica 2 − 3 = −1."
26 = "Três propriedades, nenhum valor esperado fixo: soma igual ao total, nenhuma negativa, diferença de no máximo 1."
48 = "Semente fixa: a mesma falha se repete. Já o fuzzing do Go (`go test -fuzz`) grava a entrada que falhou em testdata/ e o `go test` a roda de novo."
33 = "Tenta entradas menores e fica com a primeira que ainda falha."
```

```typescript name=propriedade.ts
// com bug: arredonda e joga a sobra na última
function dividir(total: number, n: number): number[] {
  const parte = Math.round(total / n);
  const partes = Array<number>(n).fill(parte);
  partes[n - 1] = total - parte * (n - 1);
  return partes;
}

// vale para QUALQUER entrada válida
function vale(total: number, n: number): boolean {
  const p = dividir(total, n);
  const soma = p.reduce((a, b) => a + b, 0);
  const menor = Math.min(...p);
  return soma === total && menor >= 0 && Math.max(...p) - menor <= 1;
}

// Math.random não aceita semente: este gerador aceita
function semeado(semente: number): (limite: number) => number {
  let estado = semente;
  return (limite) => {
    estado = (estado * 48271) % 2147483647;
    return estado % limite;
  };
}

// encolher enquanto o menor ainda falha
function encolher(total: number, n: number): [number, number] {
  for (let mudou = true; mudou; ) {
    mudou = false;
    for (let m = 0; m < total; m++)
      if (!vale(m, n)) {
        total = m;
        mudou = true;
        break;
      }
    if (n > 1 && !vale(total, n - 1)) {
      n--;
      mudou = true;
    }
  }
  return [total, n];
}

function mostrar(partes: number[]): string {
  return `[${partes.join(", ")}]`;
}

function principal(): void {
  console.log(`exemplo 1000 em 4: ${mostrar(dividir(1000, 4))}`);
  const sortear = semeado(7);
  for (let i = 1; i <= 1000; i++) {
    const total = sortear(1_000_000);
    const n = 1 + sortear(12);
    if (vale(total, n)) continue;
    console.log(`tentativa ${i}: falhou com ${total} em ${n}`);
    const [t, k] = encolher(total, n);
    const partes = mostrar(dividir(t, k));
    console.log(`encolhido: ${t} em ${k} = ${partes}`);
    return;
  }
  console.log("1000 entradas, tudo vale");
}

principal();
```

```output
exemplo 1000 em 4: [250, 250, 250, 250]
tentativa 3: falhou com 781405 em 11
encolhido: 2 em 4 = [1, 1, 1, -1]
```

```notes
3 = "Arredonda cada parte e joga a sobra na última. Com 2 em 4, a parte é 1 e a última é 2 − 3 = −1."
10 = "Três propriedades, nenhum valor esperado fixo: soma igual ao total, nenhuma negativa, diferença de no máximo 1."
28 = "Tenta entradas menores e fica com a primeira que ainda falha."
50 = "O `Math.random` não tem semente. A semente fixa repete a falha."
51 = "O fast-check faz este laço: `await fc.assert(fc.property(...))` sorteia 100 entradas por padrão e informa semente e contraexemplo encolhido."
```

```cpp name=propriedade.cpp
#include <algorithm>
#include <cmath>
#include <numeric>
#include <print>
#include <random>
#include <vector>

// com bug: arredonda e joga a sobra na ultima
std::vector<long> dividir(long total, int n) {
    long parte = std::lround(static_cast<double>(total) / n);
    std::vector<long> p(n, parte);
    p[n - 1] = total - parte * (n - 1);
    return p;
}

// vale para QUALQUER entrada valida
bool vale(long total, int n) {
    auto p = dividir(total, n);
    auto [min, max] = std::ranges::minmax(p);
    return std::accumulate(p.begin(), p.end(), 0L) == total && min >= 0 && max - min <= 1;
}

int main() {
    std::println("exemplo 1000 em 4: {}", dividir(1000, 4));
    std::mt19937 rnd(7);
    std::uniform_int_distribution<long> totais(0, 999'999);
    std::uniform_int_distribution<int> partes(1, 12);
    for (int i = 1; i <= 1000; i++) {
        long t = totais(rnd);
        int n = partes(rnd);
        if (vale(t, n))
            continue;
        std::println("tentativa {}: falhou com {} em {}", i, t, n);
        // encolher enquanto o menor ainda falha
        for (bool mudou = true; mudou;) {
            mudou = false;
            for (long m = 0; m < t; m++)
                if (!vale(m, n)) {
                    t = m;
                    mudou = true;
                    break;
                }
            if (n > 1 && !vale(t, n - 1)) {
                n--;
                mudou = true;
            }
        }
        std::println("encolhido: {} em {} = {}", t, n, dividir(t, n));
        return 0;
    }
    std::println("1000 entradas, tudo vale");
}
```

```output
exemplo 1000 em 4: [250, 250, 250, 250]
tentativa 1: falhou com 585903 em 5
encolhido: 2 em 4 = [1, 1, 1, -1]
```

```notes
12 = "Arredonda cada parte e joga a sobra na última. Com 2 em 4, a parte é 1 e a última fica 2 − 3 = −1."
20 = "Três propriedades, nenhum valor esperado fixo: soma igual ao total, nenhuma negativa, diferença de no máximo 1."
25 = "Semente fixa: a mesma falha se repete. Sem anotar a semente, uma falha sorteada não volta."
37 = "Tenta entradas menores e fica com a primeira que ainda falha."
```

## incidente-desconto.log

{{quiz:c1-incident-1}}

# Que propriedade escrever

- Propriedade vale onde a lógica é pura e a regra é clara: dinheiro, parsers, serialização, máquinas de estado.
- Nunca reimplemento a função no teste, nem comparo o resultado com ele mesmo: passa com qualquer bug.
- A ida e volta do JSON pega campo esquecido, fuso, escala de `BigDecimal` ou `Decimal` e Unicode.

## ideia.md

```md
# Que propriedade escrever
- Vale onde a lógica é pura e a regra é clara: dinheiro, parsers, serialização, máquinas de estado.
- Não vale em código de cola, como o controller que só repassa.
- Não reimplemente a função no teste: se a regra estiver errada, teste e código erram juntos.
- Não compare o resultado consigo mesmo.
```

```panel
kind = "table"
title = "Os padrões"
header = ["Padrão", "Exemplo no backend"]
rows = [
  ["invariante", "a soma das partes é o total"],
  ["ida e volta", "ler o JSON (JavaScript Object Notation, Notação de Objetos JavaScript) escrito devolve o DTO (Data Transfer Object, Objeto de Transferência de Dados) original"],
  ["oráculo", "a versão otimizada dá o mesmo que a antiga, lenta e certa; apague a antiga depois do deploy"],
  ["idempotência", "processar a mesma mensagem duas vezes dá o mesmo saldo"],
  ["determinismo", "a mesma entrada dá a mesma saída: pega relógio, ordem de HashMap ou de set, estado compartilhado"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-fuso.log

{{quiz:c2-incident-1}}

# Quem testa os testes: mutação

- Cobertura diz que a linha rodou, não que um assert conferiu o resultado.
- A mutação planta um bug pequeno e roda a suíte: mutante morto foi pego; sobrevivente aponta o que ninguém verifica.
- Quem mata o mutante de fronteira é o assert no valor exato da regra: R$ 100,00, o teto, o zero.

## ideia.md

```md
# Quem testa os testes
- **Cobertura** diz que a linha rodou. Não diz que um assert conferiu o resultado.
- **Mutação** é soltar fumaça perto do detector e ver se ele apita: a ferramenta planta um bug pequeno e roda a suíte.
- Mutante **morto**: algum teste pegou. **Sobrevivente**: a linha e a mudança que ninguém verifica.
- No Java, o **PIT** (pitest) muta o bytecode e roda só os testes que cobrem a linha mutada. No Python, o **mutmut** muta o código-fonte e roda os testes que usam a função mutada.
```

```notes
4 = "Pontuação de mutação = mortos ÷ total."
```

```panel
kind = "table"
title = "Mutadores que mais pegam bug"
header = ["Mutador", "O que troca"]
rows = [
  ["fronteira", "`<` por `<=` e o inverso"],
  ["matemática", "`*` por `/`, `+` por `-`"],
  ["condição negada (PIT)", "`if (x)` vira `if (!x)`"],
  ["retorno (PIT)", "o retorno vira vazio ou 0"],
  ["chamada removida (PIT)", "a chamada some"],
]
```

## Mutacao.java

```java
import java.util.*;
import java.util.function.Predicate;

public class Mutacao {
    interface T { long c(long v); }
    record Teste(String nome, Predicate<T> ok) {}
    static final String[] M = {"v < 0", "v < 10_000",
        "v * 3", "sem Math.min"};

    // k = 0 é o original; 1 a 4 mudam um ponto só
    static T tarifa(int k) {
        return v -> {
            if (k == 1 ? v < 0 : v <= 0)
                throw new IllegalArgumentException();
            if (k == 2 ? v < 10_000 : v <= 10_000)
                return 0;
            long x = v * (k == 3 ? 3 : 2) / 100;
            return k == 4 ? x : Math.min(500, x);
        };
    }

    static boolean lanca(T t) {
        try { t.c(0); return false; }
        catch (IllegalArgumentException e) {
            return true;
        }
    }

    static void rodar(String nome, List<Teste> ts) {
        for (var t : ts)
            if (!t.ok().test(tarifa(0)))
                throw new AssertionError(t.nome());
        int mortos = 0;
        System.out.println(nome);
        for (int k = 1; k <= 4; k++) {
            var m = tarifa(k);
            var matou = ts.stream()
                .filter(t -> !t.ok().test(m))
                .findFirst();
            if (matou.isPresent()) mortos++;
            System.out.println("  " + M[k - 1] + ": "
                + (matou.isPresent() ? "MORTO por "
                    + matou.get().nome()
                    : "SOBREVIVEU"));
        }
        System.out.println("  mortos: " + mortos + "/4");
    }

    public static void main(String[] a) {
        var fraca = List.of(
            new Teste("R$ 50", t -> t.c(5_000) == 0),
            new Teste("R$ 200",
                t -> t.c(20_000) == 400));
        var forte = new ArrayList<>(fraca);
        forte.add(new Teste("R$ 100,00",
            t -> t.c(10_000) == 0));
        forte.add(new Teste("teto",
            t -> t.c(100_000) == 500));
        forte.add(new Teste("zero", Mutacao::lanca));
        rodar("suíte fraca", fraca);
        rodar("suíte forte", forte);
    }
}
```

```output
suíte fraca
  v < 0: SOBREVIVEU
  v < 10_000: SOBREVIVEU
  v * 3: MORTO por R$ 200
  sem Math.min: SOBREVIVEU
  mortos: 1/4
suíte forte
  v < 0: MORTO por zero
  v < 10_000: MORTO por R$ 100,00
  v * 3: MORTO por R$ 200
  sem Math.min: MORTO por teto
  mortos: 4/4
```

```notes
13 = "Mutante de fronteira: `v < 0` deixa o zero passar. Só um teste com o zero exato o mata."
30 = "Pré-condição do PIT: todos os testes passam no código original. Se algum falhar, não há o que comparar."
```

```kotlin name=mutacao.kt
typealias Tarifa = (Long) -> Long

class Teste(val nome: String, val ok: (Tarifa) -> Boolean)

val mutantes = listOf("v < 0", "v < 10_000",
    "v * 3", "sem minOf")

// k = 0 é o original; 1 a 4 mudam um ponto só
fun tarifa(k: Int): Tarifa = { v ->
    require(!(if (k == 1) v < 0 else v <= 0))
    if (if (k == 2) v < 10_000 else v <= 10_000) 0L
    else {
        val x = v * (if (k == 3) 3 else 2) / 100
        if (k == 4) x else minOf(500, x)
    }
}

fun lanca(t: Tarifa): Boolean =
    try { t(0).let { false } }
    catch (e: IllegalArgumentException) { true }

fun rodar(nome: String, ts: List<Teste>) {
    for (t in ts) check(t.ok(tarifa(0))) { t.nome }
    var mortos = 0
    println(nome)
    for (k in 1..4) {
        val m = tarifa(k)
        val matou = ts.firstOrNull { !it.ok(m) }
        if (matou != null) mortos++
        println("  ${mutantes[k - 1]}: " +
            (matou?.let { "MORTO por ${it.nome}" }
                ?: "SOBREVIVEU"))
    }
    println("  mortos: $mortos/4")
}

fun main() {
    val fraca = listOf(
        Teste("R$ 50") { it(5_000) == 0L },
        Teste("R$ 200") { it(20_000) == 400L })
    val forte = fraca + listOf(
        Teste("R$ 100,00") { it(10_000) == 0L },
        Teste("teto") { it(100_000) == 500L },
        Teste("zero", ::lanca))
    rodar("suíte fraca", fraca)
    rodar("suíte forte", forte)
}
```

```output
suíte fraca
  v < 0: SOBREVIVEU
  v < 10_000: SOBREVIVEU
  v * 3: MORTO por R$ 200
  sem minOf: SOBREVIVEU
  mortos: 1/4
suíte forte
  v < 0: MORTO por zero
  v < 10_000: MORTO por R$ 100,00
  v * 3: MORTO por R$ 200
  sem minOf: MORTO por teto
  mortos: 4/4
```

```notes
10 = "Mutante de fronteira: `v < 0` deixa o zero passar. Só um teste com o zero exato o mata."
23 = "Pré-condição do PIT: todos os testes passam no código original. Se algum falhar, não há o que comparar."
```

```python name=mutacao.py
# k = 0 é o original; 1 a 4 mudam um ponto só
def tarifa(k: int):
    def calcular(v: int) -> int:
        if v < 0 if k == 1 else v <= 0:
            raise ValueError("valor inválido")
        if v < 10_000 if k == 2 else v <= 10_000:
            return 0
        x = v * (3 if k == 3 else 2) // 100
        return x if k == 4 else min(500, x)

    return calcular


def rejeita_zero(f) -> bool:
    try:
        f(0)
    except ValueError:
        return True
    return False


def rodar(titulo: str, testes: dict) -> None:
    for nome, ok in testes.items():
        if not ok(tarifa(0)):
            raise AssertionError(nome)
    mortos = 0
    print(titulo)
    mutantes = ["v < 0", "v < 10_000", "v * 3", "sem min()"]
    for k, mutante in enumerate(mutantes, start=1):
        matam = (n for n, ok in testes.items() if not ok(tarifa(k)))
        matou = next(matam, None)
        mortos += matou is not None
        fim = f"MORTO por {matou}" if matou else "SOBREVIVEU"
        print(f"  {mutante}: {fim}")
    print(f"  mortos: {mortos}/4")


fraca = {
    "R$ 50": lambda f: f(5_000) == 0,
    "R$ 200": lambda f: f(20_000) == 400,
}
forte = fraca | {
    "R$ 100,00": lambda f: f(10_000) == 0,
    "teto": lambda f: f(100_000) == 500,
    "zero": rejeita_zero,
}
rodar("suíte fraca", fraca)
rodar("suíte forte", forte)
```

```output
suíte fraca
  v < 0: SOBREVIVEU
  v < 10_000: SOBREVIVEU
  v * 3: MORTO por R$ 200
  sem min(): SOBREVIVEU
  mortos: 1/4
suíte forte
  v < 0: MORTO por zero
  v < 10_000: MORTO por R$ 100,00
  v * 3: MORTO por R$ 200
  sem min(): MORTO por teto
  mortos: 4/4
```

```notes
4 = "Mutante de fronteira: `v < 0` deixa o zero passar. Só um teste com o zero exato o mata."
24 = "Pré-condição também do mutmut: os testes passam no código original. Se algum falhar, não há o que comparar."
```

```go name=mutacao.go
package main

import (
	"errors"
	"fmt"
)

type Calculo func(int64) (int64, error)

type Teste struct {
	nome string
	ok   func(Calculo) bool
}

// k = 0 é o original; 1 a 4 mudam um ponto só
func tarifa(k int) Calculo {
	return func(v int64) (int64, error) {
		invalido, isento := v <= 0, v <= 10_000
		if k == 1 {
			invalido = v < 0
		}
		if k == 2 {
			isento = v < 10_000
		}
		if invalido {
			return 0, errors.New("valor inválido")
		}
		if isento {
			return 0, nil
		}
		taxa := int64(2)
		if k == 3 {
			taxa = 3
		}
		x := v * taxa / 100
		if k == 4 {
			return x, nil
		}
		return min(500, x), nil
	}
}

func cobra(valor, esperado int64) func(Calculo) bool {
	return func(f Calculo) bool {
		x, err := f(valor)
		return err == nil && x == esperado
	}
}

func rejeitaZero(f Calculo) bool {
	_, err := f(0)
	return err != nil
}

func rodar(titulo string, testes []Teste) {
	for _, t := range testes {
		if !t.ok(tarifa(0)) {
			panic(t.nome)
		}
	}
	mortos := 0
	fmt.Println(titulo)
	mutantes := []string{"v < 0", "v < 10_000",
		"v * 3", "sem min()"}
	for i, mutante := range mutantes {
		fim := "SOBREVIVEU"
		for _, t := range testes {
			if !t.ok(tarifa(i + 1)) {
				fim = "MORTO por " + t.nome
				mortos++
				break
			}
		}
		fmt.Printf("  %s: %s\n", mutante, fim)
	}
	fmt.Printf("  mortos: %d/4\n", mortos)
}

func main() {
	fraca := []Teste{
		{"R$ 50", cobra(5_000, 0)},
		{"R$ 200", cobra(20_000, 400)},
	}
	forte := append(fraca,
		Teste{"R$ 100,00", cobra(10_000, 0)},
		Teste{"teto", cobra(100_000, 500)},
		Teste{"zero", rejeitaZero})
	rodar("suíte fraca", fraca)
	rodar("suíte forte", forte)
}
```

```output
suíte fraca
  v < 0: SOBREVIVEU
  v < 10_000: SOBREVIVEU
  v * 3: MORTO por R$ 200
  sem min(): SOBREVIVEU
  mortos: 1/4
suíte forte
  v < 0: MORTO por zero
  v < 10_000: MORTO por R$ 100,00
  v * 3: MORTO por R$ 200
  sem min(): MORTO por teto
  mortos: 4/4
```

```notes
19 = "Mutante de fronteira: `v < 0` deixa o zero passar. Só um teste com o zero exato o mata."
57 = "Pré-condição de qualquer mutação: os testes passam no código original. Se algum falhar, não há o que comparar."
```

```typescript name=mutacao.ts
type Tarifa = (v: number) => number;
type Testes = Record<string, (f: Tarifa) => boolean>;

// k = 0 é o original; 1 a 4 mudam um ponto só
function tarifa(k: number): Tarifa {
  return (v) => {
    if (k === 1 ? v < 0 : v <= 0) throw new RangeError("inválido");
    if (k === 2 ? v < 10_000 : v <= 10_000) return 0;
    const x = Math.trunc((v * (k === 3 ? 3 : 2)) / 100);
    return k === 4 ? x : Math.min(500, x);
  };
}

function rejeitaZero(f: Tarifa): boolean {
  try {
    f(0);
    return false;
  } catch (e) {
    return e instanceof RangeError;
  }
}

function rodar(titulo: string, testes: Testes): void {
  const todos = Object.entries(testes);
  for (const [nome, ok] of todos)
    if (!ok(tarifa(0))) throw new Error(nome);
  console.log(titulo);
  const mutantes = ["v < 0", "v < 10_000", "v * 3", "sem Math.min"];
  let mortos = 0;
  mutantes.forEach((mutante, i) => {
    const quem = todos.find(([, ok]) => !ok(tarifa(i + 1)));
    if (quem) mortos++;
    const fim = quem ? `MORTO por ${quem[0]}` : "SOBREVIVEU";
    console.log(`  ${mutante}: ${fim}`);
  });
  console.log(`  mortos: ${mortos}/4`);
}

const fraca: Testes = {
  "R$ 50": (f) => f(5_000) === 0,
  "R$ 200": (f) => f(20_000) === 400,
};
const forte: Testes = {
  ...fraca,
  "R$ 100,00": (f) => f(10_000) === 0,
  teto: (f) => f(100_000) === 500,
  zero: rejeitaZero,
};
rodar("suíte fraca", fraca);
rodar("suíte forte", forte);
```

```output
suíte fraca
  v < 0: SOBREVIVEU
  v < 10_000: SOBREVIVEU
  v * 3: MORTO por R$ 200
  sem Math.min: SOBREVIVEU
  mortos: 1/4
suíte forte
  v < 0: MORTO por zero
  v < 10_000: MORTO por R$ 100,00
  v * 3: MORTO por R$ 200
  sem Math.min: MORTO por teto
  mortos: 4/4
```

```notes
7 = "Mutante de borda: `v < 0` deixa o zero passar. Só um teste com o zero exato o mata."
9 = "`v` é o preço (`price`) em centavos: a tarifa é 2% dele."
26 = "Pré-condição de qualquer rodada de mutação: os testes passam no código original. O StrykerJS também começa rodando os testes no código sem mutação."
28 = "Estes quatro foram escritos à mão. O StrykerJS os cria sozinho: `mutate` escolhe os arquivos, e `thresholds.break` reprova a execução abaixo da pontuação."
```

```cpp name=mutacao.cpp
#include <algorithm>
#include <functional>
#include <print>
#include <stdexcept>
#include <string>
#include <vector>

using Taxa = std::function<long(long)>;

struct Teste {
    std::string nome;
    std::function<bool(const Taxa&)> ok;
};

const std::string M[] = {"v < 0", "v < 10'000", "v * 3", "sem std::min"};

// k = 0 e o original; 1 a 4 mudam um ponto so
Taxa taxa(int k) {
    return [k](long v) {
        if (k == 1 ? v < 0 : v <= 0)
            throw std::invalid_argument("valor");
        if (k == 2 ? v < 10'000 : v <= 10'000)
            return 0L;
        long x = v * (k == 3 ? 3 : 2) / 100;
        return k == 4 ? x : std::min(500L, x);
    };
}

bool lanca(const Taxa& t) {
    try {
        t(0);
        return false;
    } catch (const std::invalid_argument&) {
        return true;
    }
}

void rodar(const std::string& nome, const std::vector<Teste>& ts) {
    for (const auto& t : ts)
        if (!t.ok(taxa(0)))
            throw std::logic_error(t.nome);
    int mortos = 0;
    std::println("{}", nome);
    for (int k = 1; k <= 4; k++) {
        auto m = taxa(k);
        auto matou = std::ranges::find_if(ts, [&](const auto& t) { return !t.ok(m); });
        if (matou != ts.end()) {
            mortos++;
            std::println("  {}: MORTO por {}", M[k - 1], matou->nome);
        } else {
            std::println("  {}: SOBREVIVEU", M[k - 1]);
        }
    }
    std::println("  mortos: {}/4", mortos);
}

int main() {
    std::vector<Teste> fraca{{"R$ 50", [](const Taxa& t) { return t(5'000) == 0; }},
                             {"R$ 200", [](const Taxa& t) { return t(20'000) == 400; }}};
    auto forte = fraca;
    forte.push_back({"R$ 100,00", [](const Taxa& t) { return t(10'000) == 0; }});
    forte.push_back({"teto", [](const Taxa& t) { return t(100'000) == 500; }});
    forte.push_back({"zero", lanca});
    rodar("suite fraca", fraca);
    rodar("suite forte", forte);
}
```

```output
suite fraca
  v < 0: SOBREVIVEU
  v < 10'000: SOBREVIVEU
  v * 3: MORTO por R$ 200
  sem std::min: SOBREVIVEU
  mortos: 1/4
suite forte
  v < 0: MORTO por zero
  v < 10'000: MORTO por R$ 100,00
  v * 3: MORTO por R$ 200
  sem std::min: MORTO por teto
  mortos: 4/4
```

```notes
20 = "Mutante de fronteira: `v < 0` deixa o zero passar. Só um teste com o zero exato o mata."
40 = "Pré-condição do teste de mutação: todos os testes passam no código original. Se algum falhar, não há o que comparar."
```

```panel
kind = "text"
title = "O código sob teste"
lines = [
  "Tarifa em centavos. Até R$ 100,00 é isento; acima, 2% com teto de R$ 5; valor ≤ 0 é inválido.",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

# Mutação no CI, cobertura como piso

- Cobertura como meta vira teste sem assert. Como piso, serve: linha não coberta é com certeza não testada.
- Mutação (PIT, mutmut) é cara: roda no domínio crítico e de forma incremental, só no que mudou.
- Um limite de pontuação de mutação nesse pacote reprova o build no CI.

## ideia.md

```md
# Cobertura é piso, mutação é medida
- Cobertura como meta ("90% ou o build falha") vira teste sem assert. Como piso, ela serve: linha não coberta é com certeza não testada.
- Mutação é cara: rode no domínio crítico (tarifas, pagamentos), não em controller e configuração.
- Rode de forma incremental: no PIT, só nas classes do PR; o mutmut refaz só as funções que mudaram.
- Um limite de pontuação reprova o build na **CI** (Continuous Integration, Integração Contínua).
```

```notes
2 = "Lei de Goodhart: quando uma medida vira meta, deixa de ser boa medida."
```

```panel
kind = "table"
title = "PIT no pom e mutmut no pyproject"
caption = "`mvn test-compile org.pitest:pitest-maven:mutationCoverage` ou `mutmut run`"
header = ["Parâmetro", "Valor", "Efeito"]
rows = [
  ["`targetClasses`", "`com.acme.pagamentos.tarifas.*`", "só o domínio"],
  ["`mutationThreshold`", "`80`", "o build falha abaixo"],
  ["`withHistory`", "`true`", "reaproveita o resultado anterior e refaz só o que mudou"],
  ["`source_paths` (mutmut)", "`[\"src/pagamentos/\"]`", "só o domínio"],
  ["`mutmut export-cicd-stats`", "JSON", "o CI lê e reprova: não há opção de limite"],
]
```

## incidente-pit.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Teste com estado gera sequências de comandos, confere o invariante depois de cada um e encolhe a sequência.
- Propriedade que falha na CI e passa no rerun não é instável: é uma entrada rara. Reproduzo pela semente, corrijo e fixo o caso. Nunca @Disabled.
- Mutante equivalente nunca morre; por isso o limite é 80%, não 100%.

## estado.md

```md
# Estado e mutantes que não morrem
- **Teste com estado**: gere sequências aleatórias de comandos (autorizar, capturar, estornar) e confira o invariante depois de cada um.
- O encolhimento reduz a sequência à menor que ainda quebra.
- **Mutante equivalente**: muda o código sem mudar o comportamento, como `i < n` virar `i != n` num laço de 0 até n ≥ 0, de 1 em 1. Nunca morre.
- Não se escreve teste para ele. É por isso que o limite é 80%.
- Propriedade não aposenta exemplo: os exemplos fixam os casos de negócio conhecidos, e as propriedades cobrem todas as outras entradas.
```

```notes
2 = "Geram e encolhem as sequências: `ActionChain` no jqwik, `RuleBasedStateMachine` no Hypothesis."
```

## Sequencias.java

```java
import java.util.*;

public class Sequencias {
    record Cmd(char op, int v) {
        public String toString() { return op + "" + v; }
    }

    static boolean falha(List<Cmd> seq) {
        int aut = 0, cap = 0, est = 0;
        for (var c : seq) {
            switch (c.op()) {
                case 'A' -> aut += c.v();
                case 'C' -> {
                    if (cap + c.v() <= aut) cap += c.v();
                }
                default -> {
                    // bug: devia comparar com cap
                    if (est + c.v() <= aut) est += c.v();
                }
            }
            if (est > cap) return true; // invariante
        }
        return false;
    }

    static List<Cmd> encolher(List<Cmd> s) {
        for (boolean m = true; m; ) {
            m = false;
            for (int i = 0; i < s.size() && !m; i++) {
                var t = new ArrayList<>(s);
                var c = t.remove(i);
                if (falha(t)) { s = t; m = true; }
                else if (c.v() > 1) {
                    t.add(i, new Cmd(c.op(), c.v() / 2));
                    if (falha(t)) { s = t; m = true; }
                }
            }
        }
        return s;
    }

    public static void main(String[] a) {
        var r = new Random(11);
        for (int n = 1; n <= 1000; n++) {
            var s = new ArrayList<Cmd>();
            int tam = 2 + r.nextInt(7);
            for (int i = 0; i < tam; i++)
                s.add(new Cmd("ACE".charAt(r.nextInt(3)),
                    1 + r.nextInt(200)));
            if (!falha(s)) continue;
            System.out.println("falhou na " + n
                + ": " + s);
            System.out.println("encolhida: "
                + encolher(s));
            return;
        }
    }
}
```

```output
falhou na 2: [A108, E95, A10, C119, E92]
encolhida: [A1, E1]
```

```notes
18 = "O bug: o estorno confere contra o autorizado, não contra o capturado. Estornar sem capturar passa."
27 = "Tenta tirar cada comando, ou cortar o valor ao meio, e fica com o que ainda falha."
```

```kotlin name=sequencias.kt
import java.util.Random

data class Cmd(val op: Char, val v: Int) {
    override fun toString() = "$op$v"
}

fun falha(seq: List<Cmd>): Boolean {
    var aut = 0
    var cap = 0
    var est = 0
    for ((op, v) in seq) {
        when (op) {
            'A' -> aut += v
            'C' -> if (cap + v <= aut) cap += v
            // bug: devia comparar com cap
            else -> if (est + v <= aut) est += v
        }
        if (est > cap) return true // invariante
    }
    return false
}

fun encolher(inicial: List<Cmd>): List<Cmd> {
    var s = inicial
    var mudou = true
    while (mudou) {
        mudou = false
        var i = 0
        while (i < s.size && !mudou) {
            val t = s.toMutableList()
            val c = t.removeAt(i)
            if (falha(t)) { s = t; mudou = true }
            else if (c.v > 1) {
                t.add(i, c.copy(v = c.v / 2))
                if (falha(t)) { s = t; mudou = true }
            }
            i++
        }
    }
    return s
}

fun main() {
    val r = Random(11)
    for (n in 1..1000) {
        val s = List(2 + r.nextInt(7)) {
            Cmd("ACE"[r.nextInt(3)], 1 + r.nextInt(200))
        }
        if (!falha(s)) continue
        println("falhou na $n: $s")
        println("encolhida: ${encolher(s)}")
        return
    }
}
```

```output
falhou na 2: [A108, E95, A10, C119, E92]
encolhida: [A1, E1]
```

```notes
15 = "O bug: o estorno confere contra o autorizado, não contra o capturado. Estornar sem capturar passa."
31 = "Tenta tirar cada comando, ou cortar o valor ao meio, e fica com o que ainda falha."
```

```python name=sequencias.py
import random

type Cmd = tuple[str, int]  # (operação, valor)


def falha(seq: list[Cmd]) -> bool:
    aut = cap = est = 0
    for op, v in seq:
        match op:
            case "A":
                aut += v
            case "C":
                if cap + v <= aut:
                    cap += v
            case "E":
                # bug: devia comparar com cap
                if est + v <= aut:
                    est += v
        if est > cap:  # invariante
            return True
    return False


def menores(seq: list[Cmd]):
    for i, (op, v) in enumerate(seq):
        yield seq[:i] + seq[i + 1:]
        if v > 1:
            yield seq[:i] + [(op, v // 2)] + seq[i + 1:]


def encolher(seq: list[Cmd]) -> list[Cmd]:
    while True:
        menor = next(filter(falha, menores(seq)), None)
        if menor is None:
            return seq
        seq = menor


def mostrar(seq: list[Cmd]) -> str:
    return " ".join(f"{op}{v}" for op, v in seq)


rnd = random.Random(11)
for n in range(1, 1001):
    seq = [(rnd.choice("ACE"), rnd.randint(1, 200))
           for _ in range(rnd.randint(2, 8))]
    if falha(seq):
        print(f"falhou na {n}: {mostrar(seq)}")
        print("encolhida:", mostrar(encolher(seq)))
        break
```

```output
falhou na 2: E48 A115 C37 A138 E163 A153 C116
encolhida: A1 E1
```

```notes
16 = "O bug: o estorno confere contra o autorizado, não contra o capturado. Estornar sem capturar passa."
24 = "Candidatas: a sequência sem um comando, ou com um valor cortado ao meio."
```

```go name=sequencias.go
package main

import (
	"fmt"
	"math/rand/v2"
	"slices"
	"strings"
)

type Cmd struct {
	op byte
	v  int
}

func falha(seq []Cmd) bool {
	aut, cpt, est := 0, 0, 0
	for _, c := range seq {
		switch c.op {
		case 'A':
			aut += c.v
		case 'C':
			if cpt+c.v <= aut {
				cpt += c.v
			}
		default:
			// bug: devia comparar com cpt
			if est+c.v <= aut {
				est += c.v
			}
		}
		if est > cpt { // invariante
			return true
		}
	}
	return false
}

func encolher(s []Cmd) []Cmd {
	for mudou := true; mudou; {
		mudou = false
		for i := 0; i < len(s) && !mudou; i++ {
			c := s[i]
			t := slices.Delete(slices.Clone(s), i, i+1)
			if falha(t) {
				s, mudou = t, true
			} else if c.v > 1 {
				t = slices.Insert(t, i, Cmd{c.op, c.v / 2})
				if falha(t) {
					s, mudou = t, true
				}
			}
		}
	}
	return s
}

func mostrar(seq []Cmd) string {
	var partes []string
	for _, c := range seq {
		partes = append(partes, fmt.Sprintf("%c%d", c.op, c.v))
	}
	return strings.Join(partes, " ")
}

func main() {
	rnd := rand.New(rand.NewPCG(11, 0))
	for n := 1; n <= 1000; n++ {
		s := make([]Cmd, 2+rnd.IntN(7))
		for i := range s {
			s[i] = Cmd{"ACE"[rnd.IntN(3)], 1 + rnd.IntN(200)}
		}
		if !falha(s) {
			continue
		}
		fmt.Printf("falhou na %d: %s\n", n, mostrar(s))
		fmt.Println("encolhida:", mostrar(encolher(s)))
		return
	}
}
```

```output
falhou na 2: A15 A147 E122 E198
encolhida: A1 E1
```

```notes
26 = "O bug: o estorno confere contra o autorizado, não contra o capturado. Estornar sem capturar passa."
43 = "Candidatas: a sequência sem um comando, ou com um valor cortado ao meio."
```

```typescript name=sequencias.ts
type Cmd = { op: "A" | "C" | "E"; v: number };

function falha(seq: Cmd[]): boolean {
  let aut = 0;
  let cap = 0;
  let est = 0;
  for (const { op, v } of seq) {
    if (op === "A") aut += v;
    else if (op === "C") {
      if (cap + v <= aut) cap += v;
    } else {
      // bug: devia comparar com cap
      if (est + v <= aut) est += v;
    }
    if (est > cap) return true; // invariante
  }
  return false;
}

function* menores(seq: Cmd[]): Generator<Cmd[]> {
  for (const [i, { op, v }] of seq.entries()) {
    yield seq.toSpliced(i, 1);
    if (v > 1) yield seq.with(i, { op, v: Math.floor(v / 2) });
  }
}

function encolher(seq: Cmd[]): Cmd[] {
  for (;;) {
    const menor = menores(seq).find(falha);
    if (!menor) return seq;
    seq = menor;
  }
}

function mostrar(seq: Cmd[]): string {
  return seq.map(({ op, v }) => `${op}${v}`).join(" ");
}

// Math.random não aceita semente: este gerador aceita
function semeado(semente: number): (limite: number) => number {
  let estado = semente;
  return (limite) => {
    estado = (estado * 48271) % 2147483647;
    return estado % limite;
  };
}

function principal(): void {
  const sortear = semeado(11);
  const ops = ["A", "C", "E"] as const;
  for (let n = 1; n <= 1000; n++) {
    const seq: Cmd[] = Array.from({ length: 2 + sortear(7) }, () => ({
      op: ops[sortear(3)]!,
      v: 1 + sortear(200),
    }));
    if (!falha(seq)) continue;
    console.log(`falhou na ${n}: ${mostrar(seq)}`);
    console.log(`encolhida: ${mostrar(encolher(seq))}`);
    return;
  }
}

principal();
```

```output
falhou na 1: A65 E182 E137 A108 E82
encolhida: A1 E1
```

```notes
13 = "O bug: o estorno confere com o valor autorizado, não com o capturado. Estornar sem capturar passa."
29 = "Candidatas: a sequência sem um comando, ou com um valor pela metade. Fica a primeira que ainda falha."
```

```cpp name=sequencias.cpp
#include <print>
#include <random>
#include <string>
#include <vector>

struct Cmd {
    char op;
    int v;
};

bool falha(const std::vector<Cmd>& seq) {
    int aut = 0, cap = 0, est = 0;
    for (const Cmd& c : seq) {
        switch (c.op) {
        case 'A':
            aut += c.v;
            break;
        case 'C':
            if (cap + c.v <= aut)
                cap += c.v;
            break;
        default:
            // bug: devia comparar com cap
            if (est + c.v <= aut)
                est += c.v;
        }
        if (est > cap)
            return true; // invariante
    }
    return false;
}

std::vector<Cmd> encolher(std::vector<Cmd> s) {
    for (bool m = true; m;) {
        m = false;
        for (std::size_t i = 0; i < s.size() && !m; i++) {
            auto t = s;
            Cmd c = t[i];
            t.erase(t.begin() + i);
            if (falha(t)) {
                s = t;
                m = true;
            } else if (c.v > 1) {
                t.insert(t.begin() + i, Cmd{c.op, c.v / 2});
                if (falha(t)) {
                    s = t;
                    m = true;
                }
            }
        }
    }
    return s;
}

std::vector<std::string> texto(const std::vector<Cmd>& s) {
    std::vector<std::string> saida;
    for (const Cmd& c : s)
        saida.push_back(c.op + std::to_string(c.v));
    return saida;
}

int main() {
    std::mt19937 r(11);
    std::uniform_int_distribution<int> tamanhos(2, 8), ops(0, 2), valores(1, 200);
    for (int n = 1; n <= 1000; n++) {
        std::vector<Cmd> s(tamanhos(r));
        for (Cmd& c : s) {
            c.op = "ACE"[ops(r)];
            c.v = valores(r);
        }
        if (!falha(s))
            continue;
        std::println("falhou na {}: {::}", n, texto(s));
        std::println("encolhida: {::}", texto(encolher(s)));
        return 0;
    }
}
```

```output
falhou na 3: [A126, A35, A130, E38, C82, A146, E172]
encolhida: [A1, E1]
```

```notes
24 = "O bug: o estorno confere contra o autorizado, não contra o capturado. Estornar sem capturar passa."
39 = "Tenta tirar cada comando, ou cortar o valor ao meio, e fica com o que ainda falha."
```

```panel
kind = "text"
title = "Como ler a sequência"
lines = [
  "`A108` autoriza 108, `C` captura e `E` estorna. O invariante: o estornado nunca passa do capturado.",
]
```

## incidente-semente.log

{{quiz:c5-incident-1}}
