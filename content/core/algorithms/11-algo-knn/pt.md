+++
title = "K-vizinhos mais próximos"
npc = "Jardineira Pomona"
hello = [
  "Laranja ou toranja? Na minha estufa, quem decide são as vizinhas.",
  "Mas cuidado com a régua: medir em mm em vez de cm muda tudo.",
]
after = "Normalize antes de medir. As frutas da estufa agradecem."

[techniques.normalize-scale]
name = "Normalizar as características"
desc = "Põe cada característica de 0 a 1 para nenhuma mandar sozinha na distância."

[techniques.max-heap-k]
name = "Heap de máximo dos K"
desc = "Fila de tamanho K com o mais distante no topo: acha os K mais próximos em O(n log K)."

[techniques.no-leakage]
name = "Só dado da hora da previsão"
desc = "Toda característica precisa existir no momento de prever; senão o modelo brilha no teste e falha em produção."
+++

# Pergunte aos vizinhos

- O KNN descreve cada coisa com números, mede a distância e deixa os K mais próximos decidirem.
- Classificar é os vizinhos votarem; regressão é tirar a média deles, como os 218,75 pães da padaria com K = 4.
- K = 1 copia o vizinho esquisito, K grande apaga o detalhe e dá a classe mais comum; K pequeno e ímpar é o ponto de partida.
- Não existe treino: guardar o exemplo é aprender, e todo o custo fica na consulta.

## ideia.md

```md
# Pergunte aos vizinhos
**KNN** (K-Nearest Neighbors, K Vizinhos Mais Próximos): decide sobre algo novo pelos K exemplos mais parecidos.
**Característica** é um número que descreve a coisa: tamanho em cm, vermelhidão de 0 a 10.
**Distância euclidiana** = √(soma das diferenças ao quadrado). Menor é mais parecido.
Os K mais perto **votam** (classificação) ou dão a **média** (regressão).
Não há treino: guardar o exemplo já é aprender.
```

```notes
4 = "A(2,2) e C(5,6): 3 para o lado e 4 para cima. 9 + 16 = 25, raiz 5."
5 = "Com duas classes, K ímpar evita empate."
```

```panel
kind = "table"
title = "Votar ou tirar média"
header = ["Tipo", "Pergunta", "K vizinhos", "Resposta"]
rows = [
  ["Classificação", "fruta (10,4 cm; 5,4)", "4 laranjas × 1 toranja", "laranja"],
  ["Regressão", "hoje: clima 4, fim de semana, sem jogo", "(300 + 150 + 225 + 200) / 4", "218,75 pães"],
]
```

## Vizinhos.java

```java
import java.util.*;

public class Vizinhos {
    record Fruta(double cm, double cor,
                 String tipo) {}

    static Fruta l(double c, double r) {
        return new Fruta(c, r, "laranja");
    }
    static Fruta t(double c, double r) {
        return new Fruta(c, r, "toranja");
    }

    static final List<Fruta> FRUTAS = List.of(
        l(9.7, 4.9), l(9.8, 5.4), l(10.8, 3.5),
        l(6.6, 4.0), l(7.3, 4.7), l(6.3, 3.8),
        l(7.5, 6.0), l(5.6, 5.0), l(6.2, 4.5),
        l(9.1, 2.2), l(7.3, 3.5), l(9.0, 3.4),
        l(9.7, 4.4), l(9.7, 2.6), t(10.2, 8.9),
        t(12.7, 4.8), t(13.4, 5.6), t(13.2, 5.6),
        t(13.5, 8.1), t(12.2, 6.8), t(14.9, 7.7),
        t(12.9, 7.0), t(11.7, 7.3), t(12.8, 6.6),
        t(12.4, 6.3), t(10.3, 6.9), t(12.7, 6.2),
        t(13.9, 7.3), l(12.2, 6.4), t(8.6, 4.6));

    static double dist(Fruta a, Fruta b) {
        double dx = a.cm() - b.cm();
        double dy = a.cor() - b.cor();
        return Math.sqrt(dx * dx + dy * dy);
    }

    static String knn(Fruta q, int k) {
        var ord = new ArrayList<>(FRUTAS);
        ord.sort(Comparator.comparingDouble(
            f -> dist(f, q)));
        int lar = 0;
        for (Fruta f : ord.subList(0, k))
            if (f.tipo().equals("laranja")) lar++;
        int tor = k - lar;
        return (lar > tor ? "laranja" : "toranja")
            + " (" + lar + "x" + tor + ")";
    }

    public static void main(String[] a) {
        var nova = new Fruta(12.0, 6.2, "?");
        for (int k : new int[] {1, 3, 5, 15})
            System.out.println("K=" + k + ": "
                + knn(nova, k));
    }
}
```

```output
K=1: laranja (1x0)
K=3: toranja (1x2)
K=5: toranja (1x4)
K=15: toranja (3x12)
```

```notes
24 = "A laranja perdida (12,2; 6,4), no meio das toranjas. A fruta nova cai colada nela."
34 = "Ordenar tudo é O(n log n). O cap. 3 faz melhor."
46 = "K=1 copiou a laranja perdida: sobreajuste. Com K=15, metade das frutas vota, inclusive as longe."
```

```rust name=vizinhos.rs
struct Fruta {
    cm: f64,
    cor: f64,
    tipo: &'static str,
}

fn l(cm: f64, cor: f64) -> Fruta {
    Fruta { cm, cor, tipo: "laranja" }
}

fn t(cm: f64, cor: f64) -> Fruta {
    Fruta { cm, cor, tipo: "toranja" }
}

fn dist(a: &Fruta, b: &Fruta) -> f64 {
    let dx = a.cm - b.cm;
    let dy = a.cor - b.cor;
    (dx * dx + dy * dy).sqrt()
}

fn knn(frutas: &[Fruta], q: &Fruta, k: usize) -> String {
    let mut ord: Vec<&Fruta> = frutas.iter().collect();
    ord.sort_by(|a, b| dist(a, q).total_cmp(&dist(b, q)));
    let lar = ord[..k].iter().filter(|f| f.tipo == "laranja").count();
    let tor = k - lar;
    let voto = if lar > tor { "laranja" } else { "toranja" };
    format!("{voto} ({lar}x{tor})")
}

fn main() {
    let frutas = vec![
        l(9.7, 4.9), l(9.8, 5.4), l(10.8, 3.5),
        l(6.6, 4.0), l(7.3, 4.7), l(6.3, 3.8),
        l(7.5, 6.0), l(5.6, 5.0), l(6.2, 4.5),
        l(9.1, 2.2), l(7.3, 3.5), l(9.0, 3.4),
        l(9.7, 4.4), l(9.7, 2.6), t(10.2, 8.9),
        t(12.7, 4.8), t(13.4, 5.6), t(13.2, 5.6),
        t(13.5, 8.1), t(12.2, 6.8), t(14.9, 7.7),
        t(12.9, 7.0), t(11.7, 7.3), t(12.8, 6.6),
        t(12.4, 6.3), t(10.3, 6.9), t(12.7, 6.2),
        t(13.9, 7.3), l(12.2, 6.4), t(8.6, 4.6),
    ];
    let nova = Fruta { cm: 12.0, cor: 6.2, tipo: "?" };
    for k in [1, 3, 5, 15] {
        println!("K={k}: {}", knn(&frutas, &nova, k));
    }
}
```

```output
K=1: laranja (1x0)
K=3: toranja (1x2)
K=5: toranja (1x4)
K=15: toranja (3x12)
```

```notes
23 = "Ordenar tudo é O(n log n). O cap. 3 faz melhor."
41 = "A laranja perdida (12,2; 6,4), no meio das toranjas. A fruta nova cai colada nela."
45 = "K=1 copiou a laranja perdida: sobreajuste. Com K=15, metade das frutas vota, inclusive as longe."
```

```python name=vizinhos.py
from math import dist


LARANJAS = [
    (9.7, 4.9), (9.8, 5.4), (10.8, 3.5), (6.6, 4.0), (7.3, 4.7),
    (6.3, 3.8), (7.5, 6.0), (5.6, 5.0), (6.2, 4.5), (9.1, 2.2),
    (7.3, 3.5), (9.0, 3.4), (9.7, 4.4), (9.7, 2.6), (12.2, 6.4),
]
TORANJAS = [
    (10.2, 8.9), (12.7, 4.8), (13.4, 5.6), (13.2, 5.6), (13.5, 8.1),
    (12.2, 6.8), (14.9, 7.7), (12.9, 7.0), (11.7, 7.3), (12.8, 6.6),
    (12.4, 6.3), (10.3, 6.9), (12.7, 6.2), (13.9, 7.3), (8.6, 4.6),
]
FRUTAS = ([(p, "laranja") for p in LARANJAS]
          + [(p, "toranja") for p in TORANJAS])


def knn(consulta, k):
    proximas = sorted(FRUTAS, key=lambda f: dist(f[0], consulta))[:k]
    laranjas = sum(tipo == "laranja" for _, tipo in proximas)
    voto = "laranja" if laranjas > k - laranjas else "toranja"
    return f"{voto} ({laranjas}x{k - laranjas})"


for k in (1, 3, 5, 15):
    print(f"K={k}: {knn((12.0, 6.2), k)}")
```

```output
K=1: laranja (1x0)
K=3: toranja (1x2)
K=5: toranja (1x4)
K=15: toranja (3x12)
```

```notes
7 = "A última laranja é a perdida (12,2; 6,4), no meio das toranjas. A fruta nova cai colada nela."
19 = "Ordenar tudo é O(n log n). O cap. 3 faz melhor."
26 = "K=1 copiou a laranja perdida: sobreajuste. Com K=15, metade das frutas vota, inclusive as longe."
```

```go name=vizinhos.go
package main

import (
	"cmp"
	"fmt"
	"math"
	"slices"
)

type Fruta struct {
	cm, cor float64
	tipo    string
}

const (
	laranja = "laranja"
	toranja = "toranja"
)

var frutas = []Fruta{
	{9.7, 4.9, laranja}, {9.8, 5.4, laranja}, {10.8, 3.5, laranja},
	{6.6, 4.0, laranja}, {7.3, 4.7, laranja}, {6.3, 3.8, laranja},
	{7.5, 6.0, laranja}, {5.6, 5.0, laranja}, {6.2, 4.5, laranja},
	{9.1, 2.2, laranja}, {7.3, 3.5, laranja}, {9.0, 3.4, laranja},
	{9.7, 4.4, laranja}, {9.7, 2.6, laranja}, {10.2, 8.9, toranja},
	{12.7, 4.8, toranja}, {13.4, 5.6, toranja}, {13.2, 5.6, toranja},
	{13.5, 8.1, toranja}, {12.2, 6.8, toranja}, {14.9, 7.7, toranja},
	{12.9, 7.0, toranja}, {11.7, 7.3, toranja}, {12.8, 6.6, toranja},
	{12.4, 6.3, toranja}, {10.3, 6.9, toranja}, {12.7, 6.2, toranja},
	{13.9, 7.3, toranja}, {12.2, 6.4, laranja}, {8.6, 4.6, toranja},
}

func dist(a, b Fruta) float64 {
	return math.Hypot(a.cm-b.cm, a.cor-b.cor)
}

func knn(q Fruta, k int) string {
	ord := slices.Clone(frutas)
	slices.SortStableFunc(ord, func(a, b Fruta) int {
		return cmp.Compare(dist(a, q), dist(b, q))
	})
	lar := 0
	for _, f := range ord[:k] {
		if f.tipo == laranja {
			lar++
		}
	}
	tor := k - lar
	voto := toranja
	if lar > tor {
		voto = laranja
	}
	return fmt.Sprintf("%s (%dx%d)", voto, lar, tor)
}

func main() {
	nova := Fruta{cm: 12.0, cor: 6.2}
	for _, k := range []int{1, 3, 5, 15} {
		fmt.Printf("K=%d: %s\n", k, knn(nova, k))
	}
}
```

```output
K=1: laranja (1x0)
K=3: toranja (1x2)
K=5: toranja (1x4)
K=15: toranja (3x12)
```

```notes
30 = "A laranja perdida (12,2; 6,4), no meio das toranjas. A fruta nova cai colada nela."
39 = "Ordenar tudo é O(n log n). O cap. 3 faz melhor."
59 = "K=1 copiou a laranja perdida: sobreajuste. Com K=15, metade das frutas vota, inclusive as longe."
```

```typescript name=vizinhos.ts
type Tipo = "laranja" | "toranja";
type Ponto = [cm: number, cor: number];
type Fruta = { pos: Ponto; tipo: Tipo };

const rotular = (tipo: Tipo, pontos: Ponto[]): Fruta[] =>
  pontos.map((pos) => ({ pos, tipo }));

const frutas: Fruta[] = [
  ...rotular("laranja", [
    [9.7, 4.9], [9.8, 5.4], [10.8, 3.5], [6.6, 4.0], [7.3, 4.7],
    [6.3, 3.8], [7.5, 6.0], [5.6, 5.0], [6.2, 4.5], [9.1, 2.2],
    [7.3, 3.5], [9.0, 3.4], [9.7, 4.4], [9.7, 2.6], [12.2, 6.4],
  ]),
  ...rotular("toranja", [
    [10.2, 8.9], [12.7, 4.8], [13.4, 5.6], [13.2, 5.6], [13.5, 8.1],
    [12.2, 6.8], [14.9, 7.7], [12.9, 7.0], [11.7, 7.3], [12.8, 6.6],
    [12.4, 6.3], [10.3, 6.9], [12.7, 6.2], [13.9, 7.3], [8.6, 4.6],
  ]),
];

function knn([cm, cor]: Ponto, k: number): string {
  const dist = ({ pos }: Fruta) => Math.hypot(pos[0] - cm, pos[1] - cor);
  const proximas = frutas.toSorted((a, b) => dist(a) - dist(b)).slice(0, k);
  const laranjas = proximas.filter((f) => f.tipo === "laranja").length;
  const voto: Tipo = laranjas > k - laranjas ? "laranja" : "toranja";
  return `${voto} (${laranjas}x${k - laranjas})`;
}

for (const k of [1, 3, 5, 15]) {
  console.log(`K=${k}: ${knn([12.0, 6.2], k)}`);
}
```

```output
K=1: laranja (1x0)
K=3: toranja (1x2)
K=5: toranja (1x4)
K=15: toranja (3x12)
```

```notes
12 = "A última laranja é a perdida (12,2; 6,4), no meio das toranjas. A fruta nova cai colada nela."
23 = "Ordenar tudo é O(n log n). O cap. 3 faz melhor."
29 = "K=1 copiou a laranja perdida: sobreajuste. Com K=15, metade das frutas vota, inclusive as longe."
```

```kotlin name=vizinhos.kt
import kotlin.math.hypot

data class Fruta(val cm: Double, val cor: Double, val tipo: String)

fun l(c: Double, r: Double) = Fruta(c, r, "laranja")
fun t(c: Double, r: Double) = Fruta(c, r, "toranja")

val frutas = listOf(
    l(9.7, 4.9), l(9.8, 5.4), l(10.8, 3.5),
    l(6.6, 4.0), l(7.3, 4.7), l(6.3, 3.8),
    l(7.5, 6.0), l(5.6, 5.0), l(6.2, 4.5),
    l(9.1, 2.2), l(7.3, 3.5), l(9.0, 3.4),
    l(9.7, 4.4), l(9.7, 2.6), t(10.2, 8.9),
    t(12.7, 4.8), t(13.4, 5.6), t(13.2, 5.6),
    t(13.5, 8.1), t(12.2, 6.8), t(14.9, 7.7),
    t(12.9, 7.0), t(11.7, 7.3), t(12.8, 6.6),
    t(12.4, 6.3), t(10.3, 6.9), t(12.7, 6.2),
    t(13.9, 7.3), l(12.2, 6.4), t(8.6, 4.6),
)

fun dist(a: Fruta, b: Fruta) = hypot(a.cm - b.cm, a.cor - b.cor)

fun knn(q: Fruta, k: Int): String {
    val vizinhas = frutas.sortedBy { dist(it, q) }.take(k)
    val lar = vizinhas.count { it.tipo == "laranja" }
    val voto = if (lar > k - lar) "laranja" else "toranja"
    return "$voto (${lar}x${k - lar})"
}

fun main() {
    val nova = Fruta(12.0, 6.2, "?")
    for (k in listOf(1, 3, 5, 15))
        println("K=$k: ${knn(nova, k)}")
}
```

```output
K=1: laranja (1x0)
K=3: toranja (1x2)
K=5: toranja (1x4)
K=15: toranja (3x12)
```

```notes
18 = "Nesta linha, (12,2; 6,4) é a laranja perdida, no meio das toranjas. A fruta nova cai bem do lado dela."
24 = "Ordenar tudo é O(n log n). O cap. 3 faz melhor."
32 = "K=1 copiou a laranja perdida: overfitting. Com K=15, metade das frutas vota, até as distantes."
```

```ruby name=vizinhos.rb
LARANJAS = [
  [9.7, 4.9], [9.8, 5.4], [10.8, 3.5], [6.6, 4.0], [7.3, 4.7],
  [6.3, 3.8], [7.5, 6.0], [5.6, 5.0], [6.2, 4.5], [9.1, 2.2],
  [7.3, 3.5], [9.0, 3.4], [9.7, 4.4], [9.7, 2.6], [12.2, 6.4]
].freeze
TORANJAS = [
  [10.2, 8.9], [12.7, 4.8], [13.4, 5.6], [13.2, 5.6], [13.5, 8.1],
  [12.2, 6.8], [14.9, 7.7], [12.9, 7.0], [11.7, 7.3], [12.8, 6.6],
  [12.4, 6.3], [10.3, 6.9], [12.7, 6.2], [13.9, 7.3], [8.6, 4.6]
].freeze
FRUTAS = (LARANJAS.map { [it, :laranja] } +
          TORANJAS.map { [it, :toranja] }).freeze

def knn(consulta, quantos)
  x, y = consulta
  proximas = FRUTAS.sort_by { |(cm, cor), _| Math.hypot(cm - x, cor - y) }
                   .first(quantos)
  laranjas = proximas.count { |_, tipo| tipo == :laranja }
  voto = laranjas > quantos - laranjas ? "laranja" : "toranja"
  "#{voto} (#{laranjas}x#{quantos - laranjas})"
end

[1, 3, 5, 15].each { puts "K=#{it}: #{knn([12.0, 6.2], it)}" }
```

```output
K=1: laranja (1x0)
K=3: toranja (1x2)
K=5: toranja (1x4)
K=15: toranja (3x12)
```

```notes
4 = "Nesta linha, (12,2; 6,4) é a laranja perdida, no meio das toranjas. A fruta nova cai bem do lado dela."
16 = "Ordenar tudo é O(n log n). O cap. 3 faz melhor."
23 = "K=1 copiou a laranja perdida: overfitting. Com K=15, metade das frutas vota, até as distantes."
```

```cpp name=vizinhos.cpp
#include <algorithm>
#include <cmath>
#include <print>
#include <string>
#include <vector>

struct Fruta {
    double cm;
    double cor;
    std::string tipo;
};

Fruta l(double c, double r) { return {c, r, "laranja"}; }
Fruta t(double c, double r) { return {c, r, "toranja"}; }

const std::vector<Fruta> frutas = {
    l(9.7, 4.9),  l(9.8, 5.4),  l(10.8, 3.5), l(6.6, 4.0),  l(7.3, 4.7),  l(6.3, 3.8),
    l(7.5, 6.0),  l(5.6, 5.0),  l(6.2, 4.5),  l(9.1, 2.2),  l(7.3, 3.5),  l(9.0, 3.4),
    l(9.7, 4.4),  l(9.7, 2.6),  t(10.2, 8.9), t(12.7, 4.8), t(13.4, 5.6), t(13.2, 5.6),
    t(13.5, 8.1), t(12.2, 6.8), t(14.9, 7.7), t(12.9, 7.0), t(11.7, 7.3), t(12.8, 6.6),
    t(12.4, 6.3), t(10.3, 6.9), t(12.7, 6.2), t(13.9, 7.3), l(12.2, 6.4), t(8.6, 4.6)};

double dist(const Fruta& a, const Fruta& b) { return std::hypot(a.cm - b.cm, a.cor - b.cor); }

std::string knn(const Fruta& q, int k) {
    auto ordem = frutas;
    std::ranges::stable_sort(ordem, {}, [&](const Fruta& f) { return dist(f, q); });
    int lar = 0;
    for (int i = 0; i < k; ++i) {
        if (ordem[i].tipo == "laranja")
            ++lar;
    }
    const int tor = k - lar;
    const std::string vence = lar > tor ? "laranja" : "toranja";
    return vence + " (" + std::to_string(lar) + "x" + std::to_string(tor) + ")";
}

int main() {
    const Fruta nova{12.0, 6.2, "?"};
    for (int k : {1, 3, 5, 15}) {
        std::println("K={}: {}", k, knn(nova, k));
    }
}
```

```output
K=1: laranja (1x0)
K=3: toranja (1x2)
K=5: toranja (1x4)
K=15: toranja (3x12)
```

```notes
21 = "A laranja perdida (12,2; 6,4), no meio das toranjas. A fruta nova cai colada nela."
27 = "Ordenar tudo é O(n log n). O cap. 3 faz melhor."
40 = "K=1 copiou a laranja perdida: sobreajuste. Com K=15, metade das frutas vota, inclusive as longe."
```

# A régua decide quem é vizinho

- A distância soma as diferenças, então a característica de faixa maior manda: trocar cm por mm muda o vizinho, se eu não normalizar.
- Normalizo com min-max ou padronização; min, max e média saem do treino e são reusados na consulta.
- Euclidiana mede intensidade; cosseno mede só o padrão, por isso é o padrão para embeddings de texto.

## ideia.md

```md
# A régua decide quem é vizinho
A distância **soma** as diferenças de cada característica.
Quem tem a faixa maior **domina** a soma, só porque o número é maior.
**Normalizar** dá peso justo: cada característica na mesma faixa.
Min-max: `(x - min) / (max - min)`, de 0 a 1. Padronização: `(x - média) / desvio`.
```

```notes
2 = "Manhattan soma os módulos, sem raiz. Em geral concorda com a euclidiana e tem o mesmo problema de escala."
4 = "Os min e max saem do histórico e ficam guardados: a consulta usa os mesmos, senão a régua muda a cada pedido."
```

```panel
kind = "table"
title = "Duas frutas que diferem 2 cm e 5 de vermelhidão"
header = ["Tamanho em", "Δ tamanho", "Δ cor", "Quem manda"]
rows = [
  ["cm", "2", "5", "a cor pesa mais"],
  ["mm", "20", "5", "o tamanho manda"],
  ["normalizado", "≈ 0,17", "≈ 0,56", "peso justo"],
]
```

## Escala.java

```java
import java.util.*;
import java.util.function.DoubleUnaryOperator;

public class Escala {
    // {tamanho cm, vermelhidão 0-10, 1 = laranja}
    static final double[][] F = {
        {9.7, 4.9, 1}, {9.8, 5.4, 1}, {10.8, 3.5, 1},
        {6.6, 4.0, 1}, {7.3, 4.7, 1}, {6.3, 3.8, 1},
        {7.5, 6.0, 1}, {5.6, 5.0, 1}, {6.2, 4.5, 1},
        {9.1, 2.2, 1}, {7.3, 3.5, 1}, {9.0, 3.4, 1},
        {9.7, 4.4, 1}, {9.7, 2.6, 1}, {10.2, 8.9, 0},
        {12.7, 4.8, 0}, {13.4, 5.6, 0}, {13.2, 5.6, 0},
        {13.5, 8.1, 0}, {12.2, 6.8, 0}, {14.9, 7.7, 0},
        {12.9, 7.0, 0}, {11.7, 7.3, 0}, {12.8, 6.6, 0},
        {12.4, 6.3, 0}, {10.3, 6.9, 0}, {12.7, 6.2, 0},
        {13.9, 7.3, 0}, {12.2, 6.4, 1}, {8.6, 4.6, 0},
    };

    // fx, fy: transformam cada característica
    static String knn(double[] q, int k,
            DoubleUnaryOperator fx,
            DoubleUnaryOperator fy) {
        double qx = fx.applyAsDouble(q[0]);
        double qy = fy.applyAsDouble(q[1]);
        var ord = new ArrayList<>(List.of(F));
        ord.sort(Comparator.comparingDouble(f ->
            Math.hypot(fx.applyAsDouble(f[0]) - qx,
                       fy.applyAsDouble(f[1]) - qy)));
        int lar = 0;
        for (double[] f : ord.subList(0, k))
            lar += (int) f[2];
        return (lar > k - lar ? "laranja" : "toranja")
            + " (" + lar + "x" + (k - lar) + ")";
    }

    static DoubleUnaryOperator minMax(int i) {
        double min = Double.MAX_VALUE, max = -min;
        for (double[] f : F) {
            min = Math.min(min, f[i]);
            max = Math.max(max, f[i]);
        }
        double lo = min, faixa = max - min;
        return x -> (x - lo) / faixa;
    }

    public static void main(String[] a) {
        double[] fruta = {9.0, 8.0};
        DoubleUnaryOperator igual = x -> x;
        System.out.println("cm:   " + knn(fruta, 5,
            igual, igual));
        System.out.println("mm:   " + knn(fruta, 5,
            x -> x * 10, igual));
        System.out.println("norm: " + knn(fruta, 5,
            minMax(0), minMax(1)));
    }
}
```

```output
cm:   toranja (2x3)
mm:   laranja (4x1)
norm: toranja (1x4)
```

```notes
38 = "Min e max vêm das frutas conhecidas, o histórico. A fruta da consulta passa pela mesma régua."
52 = "Nada mudou na fruta, só a unidade, e a resposta virou."
```

```rust name=escala.rs
// {tamanho cm, vermelhidao 0-10, 1 = laranja}
const F: [[f64; 3]; 30] = [
    [9.7, 4.9, 1.0], [9.8, 5.4, 1.0], [10.8, 3.5, 1.0],
    [6.6, 4.0, 1.0], [7.3, 4.7, 1.0], [6.3, 3.8, 1.0],
    [7.5, 6.0, 1.0], [5.6, 5.0, 1.0], [6.2, 4.5, 1.0],
    [9.1, 2.2, 1.0], [7.3, 3.5, 1.0], [9.0, 3.4, 1.0],
    [9.7, 4.4, 1.0], [9.7, 2.6, 1.0], [10.2, 8.9, 0.0],
    [12.7, 4.8, 0.0], [13.4, 5.6, 0.0], [13.2, 5.6, 0.0],
    [13.5, 8.1, 0.0], [12.2, 6.8, 0.0], [14.9, 7.7, 0.0],
    [12.9, 7.0, 0.0], [11.7, 7.3, 0.0], [12.8, 6.6, 0.0],
    [12.4, 6.3, 0.0], [10.3, 6.9, 0.0], [12.7, 6.2, 0.0],
    [13.9, 7.3, 0.0], [12.2, 6.4, 1.0], [8.6, 4.6, 0.0],
];

// fx, fy: transformam cada caracteristica
fn knn(q: [f64; 2], k: usize, fx: impl Fn(f64) -> f64, fy: impl Fn(f64) -> f64) -> String {
    let (qx, qy) = (fx(q[0]), fy(q[1]));
    let dist = |f: &[f64; 3]| (fx(f[0]) - qx).hypot(fy(f[1]) - qy);
    let mut ord = F.to_vec();
    ord.sort_by(|a, b| dist(a).total_cmp(&dist(b)));
    let lar = ord[..k].iter().filter(|f| f[2] == 1.0).count();
    let voto = if lar > k - lar { "laranja" } else { "toranja" };
    format!("{voto} ({lar}x{})", k - lar)
}

fn min_max(i: usize) -> impl Fn(f64) -> f64 {
    let min = F.iter().map(|f| f[i]).fold(f64::MAX, f64::min);
    let max = F.iter().map(|f| f[i]).fold(f64::MIN, f64::max);
    move |x| (x - min) / (max - min)
}

fn main() {
    let fruta = [9.0, 8.0];
    let igual = |x: f64| x;
    println!("cm:   {}", knn(fruta, 5, igual, igual));
    println!("mm:   {}", knn(fruta, 5, |x| x * 10.0, igual));
    println!("norm: {}", knn(fruta, 5, min_max(0), min_max(1)));
}
```

```output
cm:   toranja (2x3)
mm:   laranja (4x1)
norm: toranja (1x4)
```

```notes
27 = "Min e max vêm das frutas conhecidas, o histórico. A fruta da consulta passa pela mesma régua."
36 = "Nada mudou na fruta, só a unidade, e a resposta virou."
```

```python name=escala.py
from math import dist

# (tamanho cm, vermelhidão 0-10)
LARANJAS = [
    (9.7, 4.9), (9.8, 5.4), (10.8, 3.5), (6.6, 4.0), (7.3, 4.7),
    (6.3, 3.8), (7.5, 6.0), (5.6, 5.0), (6.2, 4.5), (9.1, 2.2),
    (7.3, 3.5), (9.0, 3.4), (9.7, 4.4), (9.7, 2.6), (12.2, 6.4),
]
TORANJAS = [
    (10.2, 8.9), (12.7, 4.8), (13.4, 5.6), (13.2, 5.6), (13.5, 8.1),
    (12.2, 6.8), (14.9, 7.7), (12.9, 7.0), (11.7, 7.3), (12.8, 6.6),
    (12.4, 6.3), (10.3, 6.9), (12.7, 6.2), (13.9, 7.3), (8.6, 4.6),
]
FRUTAS = ([(p, "laranja") for p in LARANJAS]
          + [(p, "toranja") for p in TORANJAS])


def knn(consulta, k, reguas):
    def medir(ponto):
        return tuple(regua(x) for regua, x in zip(reguas, ponto))

    alvo = medir(consulta)
    proximas = sorted(FRUTAS, key=lambda f: dist(medir(f[0]), alvo))[:k]
    laranjas = sum(tipo == "laranja" for _, tipo in proximas)
    voto = "laranja" if laranjas > k - laranjas else "toranja"
    return f"{voto} ({laranjas}x{k - laranjas})"


def min_max(coluna):
    menor, maior = min(coluna), max(coluna)
    return lambda x: (x - menor) / (maior - menor)


def igual(x):
    return x


tamanhos, cores = zip(*(ponto for ponto, _ in FRUTAS))
fruta = (9.0, 8.0)
print("cm:  ", knn(fruta, 5, (igual, igual)))
print("mm:  ", knn(fruta, 5, (lambda x: x * 10, igual)))
print("norm:", knn(fruta, 5, (min_max(tamanhos), min_max(cores))))
```

```output
cm:   toranja (2x3)
mm:   laranja (4x1)
norm: toranja (1x4)
```

```notes
30 = "Min e max vêm das frutas conhecidas, o histórico. A fruta da consulta passa pela mesma régua."
41 = "Nada mudou na fruta, só a unidade, e a resposta virou."
```

```go name=escala.go
package main

import (
	"cmp"
	"fmt"
	"math"
	"slices"
)

// {tamanho cm, vermelhidão 0-10, 1 = laranja}
var F = [][3]float64{
	{9.7, 4.9, 1}, {9.8, 5.4, 1}, {10.8, 3.5, 1},
	{6.6, 4.0, 1}, {7.3, 4.7, 1}, {6.3, 3.8, 1},
	{7.5, 6.0, 1}, {5.6, 5.0, 1}, {6.2, 4.5, 1},
	{9.1, 2.2, 1}, {7.3, 3.5, 1}, {9.0, 3.4, 1},
	{9.7, 4.4, 1}, {9.7, 2.6, 1}, {10.2, 8.9, 0},
	{12.7, 4.8, 0}, {13.4, 5.6, 0}, {13.2, 5.6, 0},
	{13.5, 8.1, 0}, {12.2, 6.8, 0}, {14.9, 7.7, 0},
	{12.9, 7.0, 0}, {11.7, 7.3, 0}, {12.8, 6.6, 0},
	{12.4, 6.3, 0}, {10.3, 6.9, 0}, {12.7, 6.2, 0},
	{13.9, 7.3, 0}, {12.2, 6.4, 1}, {8.6, 4.6, 0},
}

// fx, fy: transformam cada característica
func knn(q [2]float64, k int, fx, fy func(float64) float64) string {
	qx, qy := fx(q[0]), fy(q[1])
	dist := func(f [3]float64) float64 {
		return math.Hypot(fx(f[0])-qx, fy(f[1])-qy)
	}
	ord := slices.Clone(F)
	slices.SortStableFunc(ord, func(a, b [3]float64) int {
		return cmp.Compare(dist(a), dist(b))
	})
	lar := 0
	for _, f := range ord[:k] {
		lar += int(f[2])
	}
	voto := "toranja"
	if lar > k-lar {
		voto = "laranja"
	}
	return fmt.Sprintf("%s (%dx%d)", voto, lar, k-lar)
}

func minMax(i int) func(float64) float64 {
	menor, maior := F[0][i], F[0][i]
	for _, f := range F {
		menor = min(menor, f[i])
		maior = max(maior, f[i])
	}
	faixa := maior - menor
	return func(x float64) float64 { return (x - menor) / faixa }
}

func main() {
	fruta := [2]float64{9.0, 8.0}
	igual := func(x float64) float64 { return x }
	mm := func(x float64) float64 { return x * 10 }
	fmt.Println("cm:  ", knn(fruta, 5, igual, igual))
	fmt.Println("mm:  ", knn(fruta, 5, mm, igual))
	fmt.Println("norm:", knn(fruta, 5, minMax(0), minMax(1)))
}
```

```output
cm:   toranja (2x3)
mm:   laranja (4x1)
norm: toranja (1x4)
```

```notes
45 = "Min e max vêm do histórico; a consulta usa a mesma régua."
60 = "Só a unidade mudou, e a resposta virou."
```

```typescript name=escala.ts
// [tamanho cm, vermelhidao 0-10, 1 = laranja]
type Linha = [cm: number, cor: number, laranja: 0 | 1];
const conhecidas: Linha[] = [
  [9.7, 4.9, 1], [9.8, 5.4, 1], [10.8, 3.5, 1],
  [6.6, 4.0, 1], [7.3, 4.7, 1], [6.3, 3.8, 1],
  [7.5, 6.0, 1], [5.6, 5.0, 1], [6.2, 4.5, 1],
  [9.1, 2.2, 1], [7.3, 3.5, 1], [9.0, 3.4, 1],
  [9.7, 4.4, 1], [9.7, 2.6, 1], [10.2, 8.9, 0],
  [12.7, 4.8, 0], [13.4, 5.6, 0], [13.2, 5.6, 0],
  [13.5, 8.1, 0], [12.2, 6.8, 0], [14.9, 7.7, 0],
  [12.9, 7.0, 0], [11.7, 7.3, 0], [12.8, 6.6, 0],
  [12.4, 6.3, 0], [10.3, 6.9, 0], [12.7, 6.2, 0],
  [13.9, 7.3, 0], [12.2, 6.4, 1], [8.6, 4.6, 0],
];

type Regua = (x: number) => number;

function knn(q: [number, number], k: number, fx: Regua, fy: Regua) {
  const dist = (r: Linha) =>
    Math.hypot(fx(r[0]) - fx(q[0]), fy(r[1]) - fy(q[1]));
  const laranjas = conhecidas
    .toSorted((a, b) => dist(a) - dist(b))
    .slice(0, k)
    .reduce((soma, r) => soma + r[2], 0);
  const voto = laranjas > k - laranjas ? "laranja" : "toranja";
  return `${voto} (${laranjas}x${k - laranjas})`;
}

function minMax(coluna: 0 | 1): Regua {
  const valores = conhecidas.map((r) => r[coluna]);
  const menor = Math.min(...valores);
  const faixa = Math.max(...valores) - menor;
  return (x) => (x - menor) / faixa;
}

const fruta: [number, number] = [9.0, 8.0];
const igual: Regua = (x) => x;
console.log("cm:  ", knn(fruta, 5, igual, igual));
console.log("mm:  ", knn(fruta, 5, (x) => x * 10, igual));
console.log("norm:", knn(fruta, 5, minMax(0), minMax(1)));
```

```output
cm:   toranja (2x3)
mm:   laranja (4x1)
norm: toranja (1x4)
```

```notes
30 = "Min e max vêm do histórico; a consulta usa a mesma régua."
39 = "Só a unidade mudou, e a resposta virou."
```

```kotlin name=escala.kt
import kotlin.math.hypot

// {tamanho cm, vermelhidão 0-10, é laranja?}
data class Conhecida(val tamanho: Double, val cor: Double, val ehLaranja: Boolean)

val conhecidas = listOf(
    Conhecida(9.7, 4.9, true), Conhecida(9.8, 5.4, true),
    Conhecida(10.8, 3.5, true), Conhecida(6.6, 4.0, true),
    Conhecida(7.3, 4.7, true), Conhecida(6.3, 3.8, true),
    Conhecida(7.5, 6.0, true), Conhecida(5.6, 5.0, true),
    Conhecida(6.2, 4.5, true), Conhecida(9.1, 2.2, true),
    Conhecida(7.3, 3.5, true), Conhecida(9.0, 3.4, true),
    Conhecida(9.7, 4.4, true), Conhecida(9.7, 2.6, true),
    Conhecida(10.2, 8.9, false), Conhecida(12.7, 4.8, false),
    Conhecida(13.4, 5.6, false), Conhecida(13.2, 5.6, false),
    Conhecida(13.5, 8.1, false), Conhecida(12.2, 6.8, false),
    Conhecida(14.9, 7.7, false), Conhecida(12.9, 7.0, false),
    Conhecida(11.7, 7.3, false), Conhecida(12.8, 6.6, false),
    Conhecida(12.4, 6.3, false), Conhecida(10.3, 6.9, false),
    Conhecida(12.7, 6.2, false), Conhecida(13.9, 7.3, false),
    Conhecida(12.2, 6.4, true), Conhecida(8.6, 4.6, false),
)

typealias Regua = (Double) -> Double

// fx, fy: transformam cada característica
fun knn(consulta: Pair<Double, Double>, k: Int, fx: Regua, fy: Regua): String {
    val (x, y) = consulta
    val lar = conhecidas
        .sortedBy { hypot(fx(it.tamanho) - fx(x), fy(it.cor) - fy(y)) }
        .take(k)
        .count { it.ehLaranja }
    val voto = if (lar > k - lar) "laranja" else "toranja"
    return "$voto (${lar}x${k - lar})"
}

fun minMax(valores: List<Double>): Regua {
    val menor = valores.min()
    val faixa = valores.max() - menor
    return { (it - menor) / faixa }
}

fun main() {
    val fruta = 9.0 to 8.0
    val igual: Regua = { it }
    val porTamanho = minMax(conhecidas.map { it.tamanho })
    val porCor = minMax(conhecidas.map { it.cor })
    println("cm:   " + knn(fruta, 5, igual, igual))
    println("mm:   " + knn(fruta, 5, { it * 10 }, igual))
    println("norm: " + knn(fruta, 5, porTamanho, porCor))
}
```

```output
cm:   toranja (2x3)
mm:   laranja (4x1)
norm: toranja (1x4)
```

```notes
46 = "Mínimo e máximo saem do histórico."
49 = "Só a unidade mudou."
```

```ruby name=escala.rb
# [tamanho cm, vermelhidão 0-10]
LARANJAS = [
  [9.7, 4.9], [9.8, 5.4], [10.8, 3.5], [6.6, 4.0], [7.3, 4.7],
  [6.3, 3.8], [7.5, 6.0], [5.6, 5.0], [6.2, 4.5], [9.1, 2.2],
  [7.3, 3.5], [9.0, 3.4], [9.7, 4.4], [9.7, 2.6], [12.2, 6.4]
].freeze
TORANJAS = [
  [10.2, 8.9], [12.7, 4.8], [13.4, 5.6], [13.2, 5.6], [13.5, 8.1],
  [12.2, 6.8], [14.9, 7.7], [12.9, 7.0], [11.7, 7.3], [12.8, 6.6],
  [12.4, 6.3], [10.3, 6.9], [12.7, 6.2], [13.9, 7.3], [8.6, 4.6]
].freeze
FRUTAS = (LARANJAS.map { [it, :laranja] } +
          TORANJAS.map { [it, :toranja] }).freeze

def vizinhas(consulta, quantas, reguas)
  medir = ->(ponto) { reguas.zip(ponto).map { |regua, x| regua.call(x) } }
  x, y = medir.call(consulta)
  FRUTAS.sort_by do |ponto, _|
    a, b = medir.call(ponto)
    Math.hypot(a - x, b - y)
  end.first(quantas)
end

def knn(consulta, quantas, reguas)
  proximas = vizinhas(consulta, quantas, reguas)
  laranjas = proximas.count { |_, tipo| tipo == :laranja }
  voto = laranjas > quantas - laranjas ? "laranja" : "toranja"
  "#{voto} (#{laranjas}x#{quantas - laranjas})"
end

def min_max(coluna)
  menor, maior = coluna.minmax
  ->(x) { (x - menor) / (maior - menor) }
end

igual = ->(x) { x }
tamanhos, cores = FRUTAS.map(&:first).transpose
fruta = [9.0, 8.0]
puts "cm:   #{knn(fruta, 5, [igual, igual])}"
puts "mm:   #{knn(fruta, 5, [->(x) { x * 10 }, igual])}"
puts "norm: #{knn(fruta, 5, [min_max(tamanhos), min_max(cores)])}"
```

```output
cm:   toranja (2x3)
mm:   laranja (4x1)
norm: toranja (1x4)
```

```notes
32 = "Mínimo e máximo saem do histórico."
40 = "Só a unidade mudou."
```

```cpp name=escala.cpp
#include <algorithm>
#include <cmath>
#include <functional>
#include <print>
#include <string>
#include <vector>

// {tamanho cm, vermelho 0-10, 1 = laranja}
struct Linha {
    double x, y;
    int laranja;
};

const std::vector<Linha> dados = {
    {9.7, 4.9, 1},  {9.8, 5.4, 1},  {10.8, 3.5, 1}, {6.6, 4.0, 1},  {7.3, 4.7, 1},  {6.3, 3.8, 1},
    {7.5, 6.0, 1},  {5.6, 5.0, 1},  {6.2, 4.5, 1},  {9.1, 2.2, 1},  {7.3, 3.5, 1},  {9.0, 3.4, 1},
    {9.7, 4.4, 1},  {9.7, 2.6, 1},  {10.2, 8.9, 0}, {12.7, 4.8, 0}, {13.4, 5.6, 0}, {13.2, 5.6, 0},
    {13.5, 8.1, 0}, {12.2, 6.8, 0}, {14.9, 7.7, 0}, {12.9, 7.0, 0}, {11.7, 7.3, 0}, {12.8, 6.6, 0},
    {12.4, 6.3, 0}, {10.3, 6.9, 0}, {12.7, 6.2, 0}, {13.9, 7.3, 0}, {12.2, 6.4, 1}, {8.6, 4.6, 0}};

using Transforma = std::function<double(double)>;

// fx, fy: transforma cada característica
std::string knn(double x, double y, int k, const Transforma& fx, const Transforma& fy) {
    const double qx = fx(x);
    const double qy = fy(y);
    auto ordem = dados;
    auto distancia = [&](const Linha& f) { return std::hypot(fx(f.x) - qx, fy(f.y) - qy); };
    std::ranges::stable_sort(ordem, {}, distancia);
    int lar = 0;
    for (int i = 0; i < k; ++i)
        lar += ordem[i].laranja;
    const std::string vence = lar > k - lar ? "laranja" : "toranja";
    return vence + " (" + std::to_string(lar) + "x" + std::to_string(k - lar) + ")";
}

Transforma minimo_maximo(double Linha::* campo) {
    const auto [lo, hi] = std::ranges::minmax(dados, {}, campo);
    const double min = lo.*campo;
    const double faixa = hi.*campo - min;
    return [=](double v) { return (v - min) / faixa; };
}

int main() {
    const Transforma igual = [](double v) { return v; };
    std::println("cm:   {}", knn(9.0, 8.0, 5, igual, igual));
    std::println("mm:   {}", knn(9.0, 8.0, 5, [](double v) { return v * 10; }, igual));
    std::println("norm: {}", knn(9.0, 8.0, 5, minimo_maximo(&Linha::x), minimo_maximo(&Linha::y)));
}
```

```output
cm:   toranja (2x3)
mm:   laranja (4x1)
norm: toranja (1x4)
```

```notes
38 = "Min e max vêm das frutas conhecidas, o histórico. A fruta da consulta passa pela mesma régua."
47 = "Nada mudou na fruta, só a unidade, e a resposta virou."
```

## incidente-similares.log

{{quiz:c2-incident-1}}

## cosseno.md

```md
# Mesmo padrão, intensidade diferente
**Cosseno** = produto escalar / (tamanho × tamanho). 1 = mesmo padrão.
Ignora a intensidade: a Pinky dá notas baixas, mas gosta das mesmas coisas.
É o padrão para **embeddings** de texto: o sentido está na direção do vetor.
```

```panel
kind = "table"
title = "Pinky, vista da Priyanka (K = 5)"
caption = "Pela régua parece longe; pelo padrão, é vizinha."
header = ["Medida", "Valor", "Posição", "Nota prevista"]
rows = [
  ["distância", "2,65", "6ª: fica de fora", "4,20"],
  ["cosseno", "0,986", "4ª: entra", "3,80"],
]
```

# Os K melhores sem ordenar tudo

- Cada consulta mede n distâncias em d dimensões, O(n·d), sem fase de treino: o KNN é um aprendiz preguiçoso.
- Para os K menores, um heap de máximo de tamanho K, com o pior dos melhores no topo: O(n log K) de tempo e O(K) de memória.
- Comparo a distância ao quadrado, porque a raiz não muda a ordem; e o PriorityQueue do Java é de mínimo, então inverto o comparador.

## ideia.md

```md
# Os K melhores sem ordenar tudo
Cada consulta mede todas as distâncias: **O(n·d)**. Não há treino; o custo fica na pergunta.
Ordenar tudo, O(n log n), é desperdício: você só quer os K menores.
**Heap de máximo** de tamanho K: `offer` cada um; passou de K, `poll`.
Compare a **distância ao quadrado**: a raiz não muda a ordem.
```

```notes
2 = "20 mil produtos × 16 características ≈ 320 mil contas: cabe num pedido. Dezenas de milhões de vetores, não."
4 = "Topo = o mais distante entre os escolhidos: é barato descobrir quem sai."
```

```panel
kind = "bars"
title = "n = 1 milhão, K = 5"
caption = "Com K pequeno, log K é quase nada. Quickselect faz O(n) médio se puder reordenar a entrada: fica no extra."
unit = "milhões de comparações"
items = [
  { label = "ordenar tudo (n log₂ n)", value = 20.0, color = "erro", text = "≈ 20" },
  { label = "heap de 5 (n log₂ K)", value = 2.3, color = "ok", text = "≈ 2,3" },
]
```

## VizinhosHeap.java

```java
import java.util.Locale;
import java.util.PriorityQueue;

public class VizinhosHeap {
    record Fruta(double cm, double cor,
                 String tipo) {}

    // a fruta misteriosa: 10,4 cm, vermelhidão 5,4
    static final double X = 10.4, Y = 5.4;

    // distância ao quadrado: sem raiz, mesma ordem
    static double d2(Fruta f) {
        double dx = f.cm() - X, dy = f.cor() - Y;
        return dx * dx + dy * dy;
    }

    public static void main(String[] args) {
        Locale.setDefault(Locale.of("pt", "BR"));
        Fruta[] conhecidas = {
            new Fruta(9.8, 5.4, "laranja"),
            new Fruta(12.7, 6.2, "toranja"),
            new Fruta(9.7, 4.9, "laranja"),
            new Fruta(9.7, 4.4, "laranja"),
            new Fruta(10.3, 6.9, "toranja"),
            new Fruta(10.8, 3.5, "laranja"),
        };
        int k = 5;
        // heap de MÁXIMO: o mais longe fica no topo
        var heap = new PriorityQueue<Fruta>(
            (a, b) -> Double.compare(d2(b), d2(a)));
        for (Fruta f : conhecidas) {
            heap.offer(f);
            // passou de k? sai o pior (o topo)
            if (heap.size() > k) heap.poll();
        }
        int laranjas = 0;
        // sai do mais longe para o mais perto
        while (!heap.isEmpty()) {
            Fruta f = heap.poll();
            if (f.tipo().equals("laranja")) laranjas++;
            System.out.printf("%s a %.2f%n",
                f.tipo(), Math.sqrt(d2(f)));
        }
        System.out.println("votos: " + laranjas
            + " laranja x " + (k - laranjas)
            + " toranja");
    }
}
```

```output
laranja a 1,94
toranja a 1,50
laranja a 1,22
laranja a 0,86
laranja a 0,60
votos: 4 laranja x 1 toranja
```

```notes
12 = "Sem Math.sqrt: se a < b, √a < √b. A raiz só entra para imprimir."
30 = "b antes de a: o comparador invertido faz o maior ficar no topo."
38 = "Sai do mais longe para o mais perto: é a ordem do heap de máximo."
```

```rust name=vizinhos_heap.rs
use std::cmp::Ordering;
use std::collections::BinaryHeap;

// a fruta misteriosa: 10,4 cm, vermelhidao 5,4
const X: f64 = 10.4;
const Y: f64 = 5.4;

struct Fruta {
    cm: f64,
    cor: f64,
    tipo: &'static str,
}

// distancia ao quadrado: sem raiz, mesma ordem
fn d2(f: &Fruta) -> f64 {
    let dx = f.cm - X;
    let dy = f.cor - Y;
    dx * dx + dy * dy
}

// f64 nao e Ord: a ordem da fila e a da distancia
impl PartialEq for Fruta {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for Fruta {}
impl PartialOrd for Fruta {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Fruta {
    fn cmp(&self, o: &Self) -> Ordering {
        d2(self).total_cmp(&d2(o))
    }
}

fn main() {
    let conhecidas = [
        Fruta { cm: 9.8, cor: 5.4, tipo: "laranja" },
        Fruta { cm: 12.7, cor: 6.2, tipo: "toranja" },
        Fruta { cm: 9.7, cor: 4.9, tipo: "laranja" },
        Fruta { cm: 9.7, cor: 4.4, tipo: "laranja" },
        Fruta { cm: 10.3, cor: 6.9, tipo: "toranja" },
        Fruta { cm: 10.8, cor: 3.5, tipo: "laranja" },
    ];
    let k = 5;
    // o BinaryHeap ja e de MAXIMO: o mais longe fica no topo
    let mut heap = BinaryHeap::new();
    for f in conhecidas {
        heap.push(f);
        // passou de k? sai o pior (o topo)
        if heap.len() > k {
            heap.pop();
        }
    }
    let mut laranjas = 0;
    // sai do mais longe para o mais perto
    while let Some(f) = heap.pop() {
        if f.tipo == "laranja" {
            laranjas += 1;
        }
        let d = d2(&f).sqrt();
        println!("{} a {}", f.tipo, format!("{d:.2}").replace('.', ","));
    }
    println!("votos: {laranjas} laranja x {} toranja", k - laranjas);
}
```

```output
laranja a 1,94
toranja a 1,50
laranja a 1,22
laranja a 0,86
laranja a 0,60
votos: 4 laranja x 1 toranja
```

```notes
14 = "Sem .sqrt(): se a < b, √a < √b. A raiz só entra para imprimir."
50 = "O BinaryHeap já é de máximo: sem inverter comparador, o mais distante fica no topo."
60 = "Sai do mais longe para o mais perto: é a ordem do heap de máximo."
```

```python name=vizinhos_heap.py
import heapq
from math import sqrt

# a fruta misteriosa: 10,4 cm, vermelhidão 5,4
X, Y = 10.4, 5.4
CONHECIDAS = [
    (9.8, 5.4, "laranja"), (12.7, 6.2, "toranja"),
    (9.7, 4.9, "laranja"), (9.7, 4.4, "laranja"),
    (10.3, 6.9, "toranja"), (10.8, 3.5, "laranja"),
]
K = 5

# heapq é de mínimo: guardo -distância² para o mais longe ficar no topo
fila = []
for cm, cor, tipo in CONHECIDAS:
    d2 = (cm - X) ** 2 + (cor - Y) ** 2  # sem raiz, mesma ordem
    heapq.heappush(fila, (-d2, tipo))
    if len(fila) > K:  # passou de K? sai o pior (o topo)
        heapq.heappop(fila)

laranjas = 0
while fila:  # sai do mais longe para o mais perto
    negativo, tipo = heapq.heappop(fila)
    laranjas += tipo == "laranja"
    print(f"{tipo} a {sqrt(-negativo):.2f}".replace(".", ","))
print(f"votos: {laranjas} laranja x {K - laranjas} toranja")
```

```output
laranja a 1,94
toranja a 1,50
laranja a 1,22
laranja a 0,86
laranja a 0,60
votos: 4 laranja x 1 toranja
```

```notes
16 = "Sem raiz: se a < b, √a < √b. A raiz só entra para imprimir."
17 = "A distância negativa faz o heap de mínimo virar de máximo: o mais distante fica no topo."
22 = "Sai do mais longe para o mais perto: é a ordem do heap de máximo."
```

```go name=vizinhos_heap.go
package main

import (
	"container/heap"
	"fmt"
	"math"
	"strings"
)

type Fruta struct {
	cm, cor float64
	tipo    string
}

// a fruta misteriosa: 10,4 cm, vermelhidão 5,4
const X, Y = 10.4, 5.4

const separador = ","

// distância ao quadrado: sem raiz, mesma ordem
func d2(f Fruta) float64 {
	dx, dy := f.cm-X, f.cor-Y
	return dx*dx + dy*dy
}

// heap de MÁXIMO: o mais longe fica no topo
type filaMax []Fruta

func (h filaMax) Len() int           { return len(h) }
func (h filaMax) Less(i, j int) bool { return d2(h[i]) > d2(h[j]) }
func (h filaMax) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *filaMax) Push(x any)        { *h = append(*h, x.(Fruta)) }
func (h *filaMax) Pop() any {
	antiga := *h
	ultimo := antiga[len(antiga)-1]
	*h = antiga[:len(antiga)-1]
	return ultimo
}

func main() {
	conhecidas := []Fruta{
		{9.8, 5.4, "laranja"},
		{12.7, 6.2, "toranja"},
		{9.7, 4.9, "laranja"},
		{9.7, 4.4, "laranja"},
		{10.3, 6.9, "toranja"},
		{10.8, 3.5, "laranja"},
	}
	k := 5
	fila := &filaMax{}
	for _, f := range conhecidas {
		heap.Push(fila, f)
		// passou de k? sai o pior (o topo)
		if fila.Len() > k {
			heap.Pop(fila)
		}
	}
	laranjas := 0
	// sai do mais longe para o mais perto
	for fila.Len() > 0 {
		f := heap.Pop(fila).(Fruta)
		if f.tipo == "laranja" {
			laranjas++
		}
		dist := fmt.Sprintf("%.2f", math.Sqrt(d2(f)))
		fmt.Printf("%s a %s\n", f.tipo, strings.Replace(dist, ".", separador, 1))
	}
	fmt.Printf("votos: %d laranja x %d toranja\n", laranjas, k-laranjas)
}
```

```output
laranja a 1,94
toranja a 1,50
laranja a 1,22
laranja a 0,86
laranja a 0,60
votos: 4 laranja x 1 toranja
```

```notes
23 = "Sem math.Sqrt: se a < b, √a < √b. A raiz só entra para imprimir."
30 = "O > inverte a ordem: o container/heap põe no topo quem o Less diz que vem antes, aqui o mais distante."
61 = "Sai do mais longe para o mais perto: é a ordem do heap de máximo."
```

```typescript name=vizinhos-heap.ts
type Fruta = { cm: number; cor: number; tipo: "laranja" | "toranja" };

// distancia ao quadrado ate a fruta misteriosa (10,4; 5,4)
const d2 = (f: Fruta) => (f.cm - 10.4) ** 2 + (f.cor - 5.4) ** 2;

// heap de maximo num array: o pai nunca esta mais perto que os filhos
const heap: Fruta[] = [];
const maisLonge = (i: number, j: number) => d2(heap[i]!) > d2(heap[j]!);
const trocar = (i: number, j: number) => {
  [heap[i], heap[j]] = [heap[j]!, heap[i]!];
};

function offer(fruta: Fruta): void {
  let i = heap.push(fruta) - 1;
  for (let pai = (i - 1) >> 1; i > 0 && maisLonge(i, pai); pai = (i - 1) >> 1) {
    trocar(i, pai);
    i = pai;
  }
}

function poll(): Fruta {
  trocar(0, heap.length - 1);
  const topo = heap.pop()!;
  for (let i = 0, prox = 0; ; i = prox) {
    for (const filho of [2 * i + 1, 2 * i + 2]) {
      if (filho < heap.length && maisLonge(filho, prox)) prox = filho;
    }
    if (prox === i) return topo;
    trocar(i, prox);
  }
}

const conhecidas: Fruta[] = [
  { cm: 9.8, cor: 5.4, tipo: "laranja" },
  { cm: 12.7, cor: 6.2, tipo: "toranja" },
  { cm: 9.7, cor: 4.9, tipo: "laranja" },
  { cm: 9.7, cor: 4.4, tipo: "laranja" },
  { cm: 10.3, cor: 6.9, tipo: "toranja" },
  { cm: 10.8, cor: 3.5, tipo: "laranja" },
];
const k = 5;
for (const fruta of conhecidas) {
  offer(fruta);
  if (heap.length > k) poll(); // sai a mais distante
}

let laranjas = 0;
while (heap.length > 0) {
  const fruta = poll();
  if (fruta.tipo === "laranja") laranjas++;
  const distancia = Math.sqrt(d2(fruta)).toFixed(2).replace(".", ",");
  console.log(`${fruta.tipo} a ${distancia}`);
}
console.log(`votos: ${laranjas} laranja x ${k - laranjas} toranja`);
```

```output
laranja a 1,94
toranja a 1,50
laranja a 1,22
laranja a 0,86
laranja a 0,60
votos: 4 laranja x 1 toranja
```

```notes
4 = "Sem Math.sqrt: se a < b, √a < √b. A raiz só entra para imprimir."
7 = "O JavaScript não traz fila de prioridade, então offer e poll são escritos aqui. heap[0] é a mais distante."
48 = "Sai do mais longe para o mais perto: é a ordem do heap de máximo."
```

```kotlin name=vizinhos_heap.kt
import java.util.Locale
import java.util.PriorityQueue
import kotlin.math.sqrt

data class Fruta(val cm: Double, val cor: Double, val tipo: String)

// a fruta misteriosa: 10,4 cm, vermelhidão 5,4
const val X = 10.4
const val Y = 5.4

// distância ao quadrado: sem raiz, mesma ordem
fun d2(f: Fruta): Double {
    val dx = f.cm - X
    val dy = f.cor - Y
    return dx * dx + dy * dy
}

fun main() {
    val conhecidas = listOf(
        Fruta(9.8, 5.4, "laranja"),
        Fruta(12.7, 6.2, "toranja"),
        Fruta(9.7, 4.9, "laranja"),
        Fruta(9.7, 4.4, "laranja"),
        Fruta(10.3, 6.9, "toranja"),
        Fruta(10.8, 3.5, "laranja"),
    )
    val k = 5
    // heap de MÁXIMO: o mais longe fica no topo
    val heap = PriorityQueue<Fruta>(compareByDescending { d2(it) })
    for (f in conhecidas) {
        heap.add(f)
        // passou de k? sai o pior (o topo)
        if (heap.size > k) heap.poll()
    }
    var laranjas = 0
    // sai do mais longe para o mais perto
    while (heap.isNotEmpty()) {
        val f = heap.poll()
        if (f.tipo == "laranja") laranjas++
        println("%s a %.2f".format(Locale.of("pt", "BR"), f.tipo, sqrt(d2(f))))
    }
    println("votos: $laranjas laranja x ${k - laranjas} toranja")
}
```

```output
laranja a 1,94
toranja a 1,50
laranja a 1,22
laranja a 0,86
laranja a 0,60
votos: 4 laranja x 1 toranja
```

```notes
15 = "Sem sqrt: se a < b, √a < √b. A raiz só entra na hora de imprimir."
29 = "A PriorityQueue do Java, com compareByDescending: a maior distância fica no topo."
37 = "Sai do mais longe para o mais perto: é a ordem do heap de máximo."
```

```ruby name=vizinhos_heap.rb
# coloca no heap de máximo: sobe enquanto for maior que o pai
def empurrar(heap, item)
  heap << item
  i = heap.size - 1
  while i.positive?
    pai = (i - 1) / 2
    break if heap[pai][0] >= heap[i][0]

    heap[pai], heap[i] = heap[i], heap[pai]
    i = pai
  end
end

def maior_filho(heap, pos)
  filhos = [(2 * pos) + 1, (2 * pos) + 2].select { it < heap.size }
  filhos.max_by { heap[it][0] }
end

# troca a raiz (o mais distante) e desce o novo item
def trocar_topo(heap, item)
  heap[0] = item
  i = 0
  loop do
    maior = maior_filho(heap, i)
    break if maior.nil? || heap[maior][0] <= heap[i][0]

    heap[maior], heap[i] = heap[i], heap[maior]
    i = maior
  end
end

frutas = [
  [[9.8, 5.4], "laranja"], [[12.7, 6.2], "toranja"],
  [[9.7, 4.9], "laranja"], [[9.7, 4.4], "laranja"],
  [[10.3, 6.9], "toranja"], [[10.8, 3.5], "laranja"]
]
x = 10.4
y = 5.4
k = 5
heap = []
frutas.each do |(cm, cor), tipo|
  d = Math.hypot(cm - x, cor - y)
  if heap.size < k
    empurrar(heap, [d, tipo]) # (A) heap ainda não encheu
  elsif d < heap[0][0]
    trocar_topo(heap, [d, tipo]) # (B) sai o mais distante dos K
  end
end

laranjas = heap.count { |_, tipo| tipo == "laranja" }
heap.each do |d, tipo|
  longe = format("%.2f", d).tr(".", ",")
  puts "#{tipo} a #{longe}"
end
puts "votos: #{laranjas} laranja x #{k - laranjas} toranja"
```

```output
laranja a 1,94
toranja a 1,50
laranja a 0,86
laranja a 0,60
laranja a 1,22
votos: 4 laranja x 1 toranja
```

```notes
2 = "A stdlib do Ruby não traz heap: subir e descer o item num array resolve."
45 = "Mais perto que o topo, o pior dos K? Então troca."
51 = "A saída segue a ordem do array do heap, não a das distâncias; só o primeiro é garantidamente o mais longe."
```

```cpp name=vizinhos_heap.cpp
#include <algorithm>
#include <cmath>
#include <format>
#include <print>
#include <queue>
#include <string>
#include <vector>

struct Fruta {
    double cm;
    double cor;
    std::string tipo;
};

// a fruta misteriosa: 10,4 cm, vermelho 5,4
constexpr double X = 10.4, Y = 5.4;
constexpr char marca = ','; // marca decimal

// distância ao quadrado: sem raiz, mesma ordem
double d2(const Fruta& f) {
    const double dx = f.cm - X, dy = f.cor - Y;
    return dx * dx + dy * dy;
}

std::string com_marca(double v) {
    std::string s = std::format("{:.2f}", v);
    std::ranges::replace(s, '.', marca);
    return s;
}

int main() {
    const std::vector<Fruta> conhecidas = {
        {9.8, 5.4, "laranja"}, {12.7, 6.2, "toranja"}, {9.7, 4.9, "laranja"},
        {9.7, 4.4, "laranja"}, {10.3, 6.9, "toranja"}, {10.8, 3.5, "laranja"},
    };
    const int k = 5;
    // heap de MÁXIMO: o mais longe fica no topo
    auto mais_perto = [](const Fruta& a, const Fruta& b) { return d2(a) < d2(b); };
    std::priority_queue<Fruta, std::vector<Fruta>, decltype(mais_perto)> heap(mais_perto);
    for (const Fruta& f : conhecidas) {
        heap.push(f);
        // passou de k? o pior (o topo) sai
        if (heap.size() > k)
            heap.pop();
    }
    int laranjas = 0;
    // sai do mais longe para o mais perto
    while (!heap.empty()) {
        const Fruta f = heap.top();
        heap.pop();
        if (f.tipo == "laranja")
            ++laranjas;
        std::println("{} a {}", f.tipo, com_marca(std::sqrt(d2(f))));
    }
    std::println("votos: {} laranja x {} toranja", laranjas, k - laranjas);
}
```

```output
laranja a 1,94
toranja a 1,50
laranja a 1,22
laranja a 0,86
laranja a 0,60
votos: 4 laranja x 1 toranja
```

```notes
20 = "Sem std::sqrt: se a < b, √a < √b. A raiz só entra para imprimir."
39 = "std::priority_queue deixa o maior no topo: comparando pela distância, é o mais longe."
48 = "Sai do mais longe para o mais perto: é a ordem do heap de máximo."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Características que mentem

- O algoritmo é sempre o mesmo; acerta ou erra pelas características: ligadas à pergunta, sem favoritismo e na mesma escala.
- Toda característica precisa existir na hora de prever; se não, é vazamento de dados: brilha no teste e falha em produção.
- Cada característica a mais soma ruído em toda distância e, com muitas dimensões, as distâncias se igualam; fico com menos e melhores e confiro em dados separados.

## ideia.md

```md
# Características que mentem
Boa característica **tem a ver com a pergunta**: notas de gêneros, não de fotos de gatos nem só de Toy Story 1, 2 e 3.
Ela precisa **existir na hora de prever**. Se não, é **vazamento de dados**.
Característica irrelevante soma **ruído** em toda distância.
Com muitas dimensões, **as distâncias se igualam**: maldição da dimensionalidade.
```

```notes
3 = "Pergunte de cada uma: eu teria esse valor de manhã, quando decido quantos pães assar?"
```

## incidente-previsao.log

{{quiz:c4-incident-1}}

## Dimensoes.java

```java
import java.util.*;

public class Dimensoes {
    public static void main(String[] a) {
        Locale.setDefault(Locale.of("pt", "BR"));
        for (int d : new int[] {2, 10, 100, 1000})
            System.out.printf("d=%-4d longe/perto"
                + " = %.2f%n", d, razao(d));
    }

    // 1.000 pontos aleatórios e uma consulta
    static double razao(int d) {
        var rnd = new Random(42);
        double[] q = ponto(rnd, d);
        double perto = Double.MAX_VALUE;
        double longe = 0;
        for (int i = 0; i < 1000; i++) {
            double x = dist(q, ponto(rnd, d));
            perto = Math.min(perto, x);
            longe = Math.max(longe, x);
        }
        return longe / perto;
    }

    static double[] ponto(Random rnd, int d) {
        double[] p = new double[d];
        for (int i = 0; i < d; i++)
            p[i] = rnd.nextDouble();
        return p;
    }

    static double dist(double[] a, double[] b) {
        double s = 0;
        for (int i = 0; i < a.length; i++)
            s += (a[i] - b[i]) * (a[i] - b[i]);
        return Math.sqrt(s);
    }
}
```

```output
d=2    longe/perto = 121,39
d=10   longe/perto = 4,05
d=100  longe/perto = 1,43
d=1000 longe/perto = 1,13
```

```notes
22 = "Perto de 1, o mais próximo e o mais distante quase empatam: vizinho perde o sentido."
```

```rust name=dimensoes.rs
// gerador congruencial: sem sorteio de verdade, sempre a mesma serie
struct Gerador(u64);

impl Gerador {
    fn proximo(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn ponto(g: &mut Gerador, d: usize) -> Vec<f64> {
    (0..d).map(|_| g.proximo()).collect()
}

fn dist(a: &[f64], b: &[f64]) -> f64 {
    let s: f64 = a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum();
    s.sqrt()
}

// 1.000 pontos pseudoaleatorios e uma consulta
fn razao(d: usize) -> f64 {
    let mut g = Gerador(42);
    let q = ponto(&mut g, d);
    let mut perto = f64::MAX;
    let mut longe = 0.0;
    for _ in 0..1000 {
        let x = dist(&q, &ponto(&mut g, d));
        perto = f64::min(perto, x);
        longe = f64::max(longe, x);
    }
    longe / perto
}

fn main() {
    for d in [2, 10, 100, 1000] {
        let r = format!("{:.2}", razao(d)).replace('.', ",");
        println!("d={d:<4} longe/perto = {r}");
    }
}
```

```output
d=2    longe/perto = 27,05
d=10   longe/perto = 3,70
d=100  longe/perto = 1,45
d=1000 longe/perto = 1,13
```

```notes
40 = "Perto de 1, o mais próximo e o mais distante quase empatam: vizinho perde o sentido."
```

```python name=dimensoes.py
from math import dist
from random import Random


# 1.000 pontos sorteados e uma consulta
def razao(d):
    sorteio = Random(42)

    def ponto():
        return [sorteio.random() for _ in range(d)]

    consulta = ponto()
    distancias = [dist(consulta, ponto()) for _ in range(1000)]
    return max(distancias) / min(distancias)


for d in (2, 10, 100, 1000):
    print(f"d={d:<4} longe/perto = {razao(d):.2f}".replace(".", ","))
```

```output
d=2    longe/perto = 322,01
d=10   longe/perto = 3,90
d=100  longe/perto = 1,44
d=1000 longe/perto = 1,10
```

```notes
14 = "Perto de 1, o mais próximo e o mais distante quase empatam: vizinho perde o sentido."
```

```go name=dimensoes.go
package main

import (
	"fmt"
	"math"
	"math/rand/v2"
	"strings"
)

const separador = ","

// 1.000 pontos pseudoaleatórios e uma consulta
func razao(d int) float64 {
	sorteio := rand.New(rand.NewPCG(42, 0))
	consulta := ponto(sorteio, d)
	perto, longe := math.MaxFloat64, 0.0
	for range 1000 {
		x := dist(consulta, ponto(sorteio, d))
		perto = min(perto, x)
		longe = max(longe, x)
	}
	return longe / perto
}

func ponto(sorteio *rand.Rand, d int) []float64 {
	p := make([]float64, d)
	for i := range p {
		p[i] = sorteio.Float64()
	}
	return p
}

func dist(a, b []float64) float64 {
	s := 0.0
	for i := range a {
		s += (a[i] - b[i]) * (a[i] - b[i])
	}
	return math.Sqrt(s)
}

func main() {
	for _, d := range []int{2, 10, 100, 1000} {
		line := fmt.Sprintf("d=%-4d longe/perto = %.2f", d, razao(d))
		fmt.Println(strings.Replace(line, ".", separador, 1))
	}
}
```

```output
d=2    longe/perto = 49,04
d=10   longe/perto = 3,91
d=100  longe/perto = 1,40
d=1000 longe/perto = 1,13
```

```notes
22 = "Perto de 1, o mais próximo e o mais distante quase empatam: vizinho perde o sentido."
```

```typescript name=dimensoes.ts
// mesma semente, mesmos pontos em toda execucao
function gerador(semente: number): () => number {
  let estado = semente;
  return () => {
    estado = (estado * 48271) % 2147483647;
    return estado / 2147483647;
  };
}

function dist(a: number[], b: number[]): number {
  return Math.sqrt(a.reduce((soma, x, i) => soma + (x - b[i]!) ** 2, 0));
}

// 1.000 pontos pseudoaleatorios e uma consulta
function razao(d: number): number {
  const sortear = gerador(2024);
  const ponto = () => Array.from({ length: d }, sortear);
  const consulta = ponto();
  const todas = Array.from({ length: 1000 }, () => dist(consulta, ponto()));
  return Math.max(...todas) / Math.min(...todas);
}

for (const d of [2, 10, 100, 1000]) {
  const valor = razao(d).toFixed(2).replace(".", ",");
  console.log(`d=${String(d).padEnd(4)} longe/perto = ${valor}`);
}
```

```output
d=2    longe/perto = 49,04
d=10   longe/perto = 3,73
d=100  longe/perto = 1,40
d=1000 longe/perto = 1,12
```

```notes
20 = "Perto de 1, o mais próximo e o mais distante quase empatam: vizinho perde o sentido."
```

```kotlin name=dimensoes.kt
import java.util.Locale
import java.util.Random
import kotlin.math.sqrt

fun ponto(sorteio: Random, d: Int) = DoubleArray(d) { sorteio.nextDouble() }

fun dist(a: DoubleArray, b: DoubleArray) =
    sqrt(a.indices.sumOf { (a[it] - b[it]) * (a[it] - b[it]) })

// 1.000 pontos aleatórios e uma consulta
fun razao(d: Int): Double {
    val sorteio = Random(42)
    val consulta = ponto(sorteio, d)
    val distancias = List(1000) { dist(consulta, ponto(sorteio, d)) }
    return distancias.max() / distancias.min()
}

fun main() {
    for (d in listOf(2, 10, 100, 1000))
        println("d=%-4d longe/perto = %.2f".format(Locale.of("pt", "BR"), d, razao(d)))
}
```

```output
d=2    longe/perto = 121,39
d=10   longe/perto = 4,05
d=100  longe/perto = 1,43
d=1000 longe/perto = 1,13
```

```notes
15 = "Perto de 1, o mais próximo e o mais distante quase empatam: vizinho perde o sentido."
```

```ruby name=dimensoes.rb
def distancia(ponto, outro)
  Math.sqrt(ponto.zip(outro).sum { |x, y| (x - y)**2 })
end

sorteio = Random.new(42)
[2, 10, 100, 1000].each do |d|
  ponto = -> { Array.new(d) { sorteio.rand } }
  consulta = ponto.call
  dist = Array.new(1000) { distancia(consulta, ponto.call) }
  razao = dist.max / dist.min
  puts format("d=%<d>-4d longe/perto = %<razao>.2f", d:, razao:).tr(".", ",")
end
```

```output
d=2    longe/perto = 46,31
d=10   longe/perto = 5,98
d=100  longe/perto = 1,44
d=1000 longe/perto = 1,11
```

```notes
10 = "Perto de 1, o mais próximo e o mais distante quase empatam: vizinho perde o sentido."
```

```cpp name=dimensoes.cpp
#include <algorithm>
#include <cmath>
#include <cstddef>
#include <format>
#include <limits>
#include <print>
#include <random>
#include <string>
#include <vector>

constexpr char marca = ','; // marca decimal

std::vector<double> ponto(std::mt19937& rnd, int d) {
    std::uniform_real_distribution<double> sorteio(0.0, 1.0);
    std::vector<double> p(d);
    for (double& v : p)
        v = sorteio(rnd);
    return p;
}

double dist(const std::vector<double>& a, const std::vector<double>& b) {
    double s = 0;
    for (std::size_t i = 0; i < a.size(); ++i)
        s += (a[i] - b[i]) * (a[i] - b[i]);
    return std::sqrt(s);
}

// 1.000 pontos ao acaso e uma consulta
double razao(int d) {
    std::mt19937 rnd(42); // semente fixa
    const auto q = ponto(rnd, d);
    double perto = std::numeric_limits<double>::max();
    double longe = 0;
    for (int i = 0; i < 1000; ++i) {
        const double x = dist(q, ponto(rnd, d));
        perto = std::min(perto, x);
        longe = std::max(longe, x);
    }
    return longe / perto;
}

int main() {
    for (int d : {2, 10, 100, 1000}) {
        std::string texto = std::format("{:.2f}", razao(d));
        std::ranges::replace(texto, '.', marca);
        std::println("d={:<4} longe/perto = {}", d, texto);
    }
}
```

```output
d=2    longe/perto = 327,80
d=10   longe/perto = 4,30
d=100  longe/perto = 1,42
d=1000 longe/perto = 1,15
```

```notes
39 = "Perto de 1, o mais próximo e o mais distante quase empatam: vizinho perde o sentido."
```

# Mais fundo: milhões de vetores

- Com dezenas de milhões de vetores, a força bruta O(n·d) estoura a latência; um índice ANN olha só uma fração e troca um pouco de recall por velocidade.
- HNSW é um grafo em camadas descido de forma gulosa, perto de log n e com mais memória; IVF busca só nos clusters mais próximos. ef_search e nprobe regulam a troca.
- Meço recall@k contra a busca exata numa amostra de consultas reais, fora do pico, ajusto até a meta caber na latência e, num RAG, confiro a resposta final.
- Com vetores normalizados, |a − b|² = 2 − 2·cos: euclidiana e cosseno ordenam igual, e vale o que o índice suporta e o modelo recomenda.

## ann.md

```md
# Olhar só uma fração
**HNSW** (Hierarchical Navigable Small World, Mundo Pequeno Navegável Hierárquico): grafo em camadas. Entra pelo topo e desce guloso: rodovia, bairro, rua.
**IVF** (Inverted File Index, Índice de Arquivo Invertido): agrupa em clusters e busca só nos de centro mais próximo.
A troca é **recall × latência**. No HNSW, `ef_search` = quantos candidatos a busca mantém.
**recall@k**: a busca exata numa amostra de consultas reais, fora do pico, é o gabarito.
```

```notes
3 = "No IVF o botão é nprobe: quantos clusters visitar. Mais clusters, mais recall, mais latência."
5 = "Num RAG (Retrieval-Augmented Generation, Geração Aumentada por Recuperação), confira também a resposta final: o modelo pode tolerar uma busca um pouco pior."
```

```panel
kind = "table"
title = "HNSW × IVF"
header = ["", "HNSW", "IVF"]
rows = [
  ["como busca", "desce o grafo, guloso", "centros, depois os clusters escolhidos"],
  ["custo da consulta", "perto de log n", "linear, mas numa fração"],
  ["memória", "mais: guarda as ligações", "menos"],
  ["botão", "`ef_search`", "`nprobe`"],
]
```

## incidente-catalogo.log

{{quiz:c5-incident-1}}

## Unitarios.java

```java
import java.util.Locale;

public class Unitarios {
    // vetor dividido pelo próprio tamanho: |v| = 1
    static double[] unit(double... v) {
        double n = Math.sqrt(dot(v, v));
        for (int i = 0; i < v.length; i++)
            v[i] /= n;
        return v;
    }

    static double dot(double[] a, double[] b) {
        double s = 0;
        for (int i = 0; i < a.length; i++)
            s += a[i] * b[i];
        return s;
    }

    public static void main(String[] a) {
        Locale.setDefault(Locale.of("pt", "BR"));
        double[] q = unit(3, 4, 0);
        double[][] docs = {unit(4, 3, 0),
            unit(0, 1, 1), unit(1, 1, 1)};
        for (int i = 0; i < docs.length; i++) {
            double d2 = 0;
            for (int j = 0; j < q.length; j++) {
                double x = q[j] - docs[i][j];
                d2 += x * x;
            }
            double cos = dot(q, docs[i]);
            System.out.printf(
                "doc%d: |q-d|²=%.4f  2-2cos=%.4f%n",
                i, d2, 2 - 2 * cos);
        }
    }
}
```

```output
doc0: |q-d|²=0,0800  2-2cos=0,0800
doc1: |q-d|²=0,8686  2-2cos=0,8686
doc2: |q-d|²=0,3834  2-2cos=0,3834
```

```notes
33 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```rust name=unitarios.rs
// vetor dividido pelo proprio tamanho: |v| = 1
fn unit(v: [f64; 3]) -> [f64; 3] {
    let n = dot(&v, &v).sqrt();
    v.map(|x| x / n)
}

fn dot(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn pt(x: f64) -> String {
    format!("{x:.4}").replace('.', ",")
}

fn main() {
    let q = unit([3.0, 4.0, 0.0]);
    let docs = [
        unit([4.0, 3.0, 0.0]),
        unit([0.0, 1.0, 1.0]),
        unit([1.0, 1.0, 1.0]),
    ];
    for (i, d) in docs.iter().enumerate() {
        let d2: f64 = q.iter().zip(d).map(|(a, b)| (a - b) * (a - b)).sum();
        let cos = dot(&q, d);
        println!("doc{i}: |q-d|^2={}  2-2cos={}", pt(d2), pt(2.0 - 2.0 * cos));
    }
}
```

```output
doc0: |q-d|^2=0,0800  2-2cos=0,0800
doc1: |q-d|^2=0,8686  2-2cos=0,8686
doc2: |q-d|^2=0,3834  2-2cos=0,3834
```

```notes
25 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```python name=unitarios.py
from math import hypot, sumprod


# vetor dividido pelo próprio tamanho: |v| = 1
def unitario(*v):
    tamanho = hypot(*v)
    return [x / tamanho for x in v]


q = unitario(3, 4, 0)
docs = [unitario(4, 3, 0), unitario(0, 1, 1), unitario(1, 1, 1)]
for i, doc in enumerate(docs):
    d2 = sum((a - b) ** 2 for a, b in zip(q, doc))
    cos = sumprod(q, doc)
    print(f"doc{i}: |q-d|²={d2:.4f}  2-2cos={2 - 2 * cos:.4f}".replace(".", ","))
```

```output
doc0: |q-d|²=0,0800  2-2cos=0,0800
doc1: |q-d|²=0,8686  2-2cos=0,8686
doc2: |q-d|²=0,3834  2-2cos=0,3834
```

```notes
7 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```go name=unitarios.go
package main

import (
	"fmt"
	"math"
	"strings"
)

const separador = ","

// vetor dividido pelo próprio tamanho: |v| = 1
func unitario(v ...float64) []float64 {
	tamanho := math.Sqrt(dot(v, v))
	for i := range v {
		v[i] /= tamanho
	}
	return v
}

func dot(a, b []float64) float64 {
	s := 0.0
	for i := range a {
		s += a[i] * b[i]
	}
	return s
}

func main() {
	q := unitario(3, 4, 0)
	docs := [][]float64{unitario(4, 3, 0),
		unitario(0, 1, 1), unitario(1, 1, 1)}
	for i, doc := range docs {
		d2 := 0.0
		for j := range q {
			x := q[j] - doc[j]
			d2 += x * x
		}
		cos := dot(q, doc)
		line := fmt.Sprintf("doc%d: |q-d|²=%.4f  2-2cos=%.4f", i, d2, 2-2*cos)
		fmt.Println(strings.ReplaceAll(line, ".", separador))
	}
}
```

```output
doc0: |q-d|²=0,0800  2-2cos=0,0800
doc1: |q-d|²=0,8686  2-2cos=0,8686
doc2: |q-d|²=0,3834  2-2cos=0,3834
```

```notes
38 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```typescript name=unitarios.ts
type Vetor = number[];

const dot = (a: Vetor, b: Vetor) =>
  a.reduce((soma, x, i) => soma + x * b[i]!, 0);

// vetor dividido pelo proprio tamanho: |v| = 1
function unitario(...v: Vetor): Vetor {
  const tamanho = Math.hypot(...v);
  return v.map((x) => x / tamanho);
}

const consulta = unitario(3, 4, 0);
const docs = [unitario(4, 3, 0), unitario(0, 1, 1), unitario(1, 1, 1)];

for (const [i, doc] of docs.entries()) {
  const d2 = consulta.reduce((soma, q, j) => soma + (q - doc[j]!) ** 2, 0);
  const outra = 2 - 2 * dot(consulta, doc);
  const [a, b] = [d2, outra].map((x) => x.toFixed(4).replace(".", ","));
  console.log(`doc${i}: |q-d|²=${a}  2-2cos=${b}`);
}
```

```output
doc0: |q-d|²=0,0800  2-2cos=0,0800
doc1: |q-d|²=0,8686  2-2cos=0,8686
doc2: |q-d|²=0,3834  2-2cos=0,3834
```

```notes
17 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```kotlin name=unitarios.kt
import java.util.Locale
import kotlin.math.sqrt

fun dot(a: DoubleArray, b: DoubleArray) = a.indices.sumOf { a[it] * b[it] }

// vetor dividido pelo próprio tamanho: |v| = 1
fun unit(vararg v: Double): DoubleArray {
    val tamanho = sqrt(dot(v, v))
    return DoubleArray(v.size) { v[it] / tamanho }
}

fun main() {
    val q = unit(3.0, 4.0, 0.0)
    val docs = listOf(
        unit(4.0, 3.0, 0.0),
        unit(0.0, 1.0, 1.0),
        unit(1.0, 1.0, 1.0),
    )
    for ((i, doc) in docs.withIndex()) {
        val d2 = q.indices.sumOf { (q[it] - doc[it]) * (q[it] - doc[it]) }
        val cos = dot(q, doc)
        println("doc%d: |q-d|²=%.4f  2-2cos=%.4f".format(Locale.of("pt", "BR"), i, d2, 2 - 2 * cos))
    }
}
```

```output
doc0: |q-d|²=0,0800  2-2cos=0,0800
doc1: |q-d|²=0,8686  2-2cos=0,8686
doc2: |q-d|²=0,3834  2-2cos=0,3834
```

```notes
21 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```ruby name=unitarios.rb
def unitario(vetor)
  norma = Math.sqrt(vetor.sum { it * it })
  vetor.map { it / norma }
end

q = unitario([3.0, 4.0, 0.0])
docs = [[4.0, 3.0, 0.0], [0.0, 1.0, 1.0], [1.0, 1.0, 1.0]]
docs.map { unitario(it) }.each_with_index do |d, i|
  quadrado = q.zip(d).sum { |a, b| (a - b)**2 } # |q - d|²
  cosseno = q.zip(d).sum { |a, b| a * b } # unitários: produto interno
  outro = 2 - (2 * cosseno)
  puts format("doc%<i>d: |q-d|²=%<quadrado>.4f  2-2cos=%<outro>.4f",
              i:, quadrado:, outro:)
end
```

```output
doc0: |q-d|²=0.0800  2-2cos=0.0800
doc1: |q-d|²=0.8686  2-2cos=0.8686
doc2: |q-d|²=0.3834  2-2cos=0.3834
```

```notes
9 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```cpp name=unitarios.cpp
#include <algorithm>
#include <array>
#include <cmath>
#include <cstddef>
#include <format>
#include <print>
#include <string>

using Vetor = std::array<double, 3>;

constexpr char marca = ','; // marca decimal

double escalar(const Vetor& a, const Vetor& b) {
    double s = 0;
    for (std::size_t i = 0; i < a.size(); ++i)
        s += a[i] * b[i];
    return s;
}

// vetor dividido pelo próprio tamanho: |v| = 1
Vetor unitario(Vetor v) {
    const double n = std::sqrt(escalar(v, v));
    for (double& x : v)
        x /= n;
    return v;
}

std::string com_marca(double v) {
    std::string s = std::format("{:.4f}", v);
    std::ranges::replace(s, '.', marca);
    return s;
}

int main() {
    const Vetor q = unitario({3, 4, 0});
    const std::array<Vetor, 3> docs = {
        unitario({4, 3, 0}),
        unitario({0, 1, 1}),
        unitario({1, 1, 1}),
    };
    for (std::size_t i = 0; i < docs.size(); ++i) {
        double d2 = 0;
        for (std::size_t j = 0; j < q.size(); ++j) {
            const double x = q[j] - docs[i][j];
            d2 += x * x;
        }
        const double cos = escalar(q, docs[i]);
        std::println("doc{}: |q-d|²={}  2-2cos={}", i, com_marca(d2), com_marca(2 - 2 * cos));
    }
}
```

```output
doc0: |q-d|²=0,0800  2-2cos=0,0800
doc1: |q-d|²=0,8686  2-2cos=0,8686
doc2: |q-d|²=0,3834  2-2cos=0,3834
```

```notes
48 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```panel
kind = "text"
title = "Mesma ordem"
lines = [
  "Pelas duas medidas: doc0, doc2, doc1. Cosseno maior é distância menor, na mesma proporção.",
]
```
