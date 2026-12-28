+++
title = "Algoritmos gulosos e NP-completos"
npc = "Despenseiro Bocarra"
hello = [
  "Na ceia da torre eu pego sempre a maior fatia. Sem pensar.",
  "Às vezes acerto o banquete inteiro. Às vezes não. Descubra quando.",
]
after = "Não acredite num guloso sem prova. Um contraexemplo derruba."

[techniques.earliest-finish]
name = "Termina mais cedo"
desc = "Para encaixar o máximo de reuniões numa sala, ordene pelo término e pegue a próxima que não conflita."

[techniques.counterexample]
name = "Contraexemplo pequeno"
desc = "Um caso pequeno derruba um guloso: moedas 1, 3 e 4 com troco 6 dão 4+1+1, mas 3+3 basta."

[techniques.approximate]
name = "Aproximar, não perfeito"
desc = "Em problema NP-completo, use heurística rápida e meça a distância do ótimo, em vez de testar tudo."
+++

# Pegar o melhor agora

- Guloso escolhe, a cada passo, o que parece melhor naquele momento e nunca volta atrás; por isso é rápido.
- Com as moedas do Real o troco guloso dá o mínimo; com 1, 3 e 4 ele dá 4+1+1 para 6, e 3+3 bastava.
- Um contraexemplo pequeno derruba um guloso; quando ele erra, a resposta segura é a DP, em O(valor × moedas).

## ideia.md

```md
# Pegue o melhor agora
**Guloso**: a cada passo, a escolha que parece melhor agora. Nunca volta atrás.
É o caixa dando troco: sempre a maior moeda que cabe no que falta.
Por isso é rápido: uma passada, sem testar combinações.
Com as moedas do Real, acerta. Com moedas de 1, 3 e 4, erra o troco de 6.
"Parece certo" não é prova. **Um contraexemplo pequeno derruba um guloso.**
```

```notes
2 = "Em resumo: ele escolhe o **ótimo local** (o melhor deste passo) esperando chegar ao **ótimo global** (a melhor resposta de todas)."
```

```panel
kind = "table"
title = "Mesma regra, dois resultados"
header = ["Moedas", "Troco", "Guloso", "Mínimo"]
rows = [
  ["Real", "90", "50+25+10+5", "4 moedas: acertou"],
  ["1, 3 e 4", "6", "4+1+1", "3+3: errou"],
]
```

## Troco.java

```java
import java.util.*;

public class Troco {
    static List<Integer> guloso(int v, int[] moedas) {
        List<Integer> dadas = new ArrayList<>();
        for (int m : moedas) // da maior p/ a menor
            while (m <= v) { dadas.add(m); v -= m; }
        return dadas;
    }

    // gabarito: menor[v] = menos moedas para v
    static int minimo(int valor, int[] moedas) {
        int[] menor = new int[valor + 1];
        for (int v = 1; v <= valor; v++) {
            menor[v] = Integer.MAX_VALUE;
            for (int m : moedas)
                if (m <= v) menor[v] = Math.min(
                    menor[v], 1 + menor[v - m]);
        }
        return menor[valor];
    }

    static void testar(int valor, int[] moedas) {
        System.out.println("troco " + valor
            + ": guloso " + guloso(valor, moedas)
            + ", mínimo " + minimo(valor, moedas));
    }

    public static void main(String[] args) {
        testar(90, new int[]{100, 50, 25, 10, 5, 1});
        testar(6, new int[]{4, 3, 1});
    }
}
```

```output
troco 90: guloso [50, 25, 10, 5], mínimo 4
troco 6: guloso [4, 1, 1], mínimo 2
```

```notes
6 = "As moedas precisam vir da maior para a menor."
17 = "Isto é **DP** (Dynamic Programming, Programação Dinâmica): cada valor usa respostas menores. O(valor × moedas). Detalhes no próximo mestre."
31 = "A moeda de 4 parecia ótima e deixou um resto de 2, que só sai com 1+1."
```

```rust name=troco.rs
fn guloso(mut v: usize, moedas: &[usize]) -> Vec<usize> {
    let mut dadas = Vec::new();
    for &m in moedas { // da maior p/ a menor
        while m <= v {
            dadas.push(m);
            v -= m;
        }
    }
    dadas
}

// gabarito: menor[v] = menos moedas para v
fn minimo(valor: usize, moedas: &[usize]) -> usize {
    let mut menor = vec![0; valor + 1];
    for v in 1..=valor {
        menor[v] = usize::MAX;
        for &m in moedas {
            if m <= v {
                menor[v] = menor[v].min(1 + menor[v - m]);
            }
        }
    }
    menor[valor]
}

fn testar(valor: usize, moedas: &[usize]) {
    println!(
        "troco {}: guloso {:?}, minimo {}",
        valor,
        guloso(valor, moedas),
        minimo(valor, moedas)
    );
}

fn main() {
    testar(90, &[100, 50, 25, 10, 5, 1]);
    testar(6, &[4, 3, 1]);
}
```

```output
troco 90: guloso [50, 25, 10, 5], minimo 4
troco 6: guloso [4, 1, 1], minimo 2
```

```notes
3 = "As moedas precisam vir da maior para a menor."
19 = "Isto é **DP** (Dynamic Programming, Programação Dinâmica): cada valor usa respostas menores. O(valor × moedas). Detalhes no próximo mestre."
37 = "A moeda de 4 parecia ótima e deixou um resto de 2, que só sai com 1+1."
```

```python name=troco.py
def guloso(valor, moedas):
    dadas = []
    for moeda in moedas:  # da maior p/ a menor
        quantas, valor = divmod(valor, moeda)
        dadas += [moeda] * quantas
    return dadas


# gabarito: menor[v] = menos moedas para v
def minimo(valor, moedas):
    menor = [0]
    for v in range(1, valor + 1):
        menor.append(1 + min(menor[v - m] for m in moedas if m <= v))
    return menor[valor]


for valor, moedas in [(90, [100, 50, 25, 10, 5, 1]), (6, [4, 3, 1])]:
    print(f"troco {valor}: guloso {guloso(valor, moedas)}, "
          f"mínimo {minimo(valor, moedas)}")
```

```output
troco 90: guloso [50, 25, 10, 5], mínimo 4
troco 6: guloso [4, 1, 1], mínimo 2
```

```notes
3 = "As moedas precisam vir da maior para a menor; o `divmod` leva todas de uma moeda de uma vez."
13 = "Isto é **DP** (Dynamic Programming, Programação Dinâmica): cada valor usa respostas menores. O(valor × moedas). Detalhes no próximo mestre."
17 = "A moeda de 4 parecia ótima e deixou um resto de 2, que só sai com 1+1."
```

```go name=troco.go
package main

import (
	"fmt"
	"math"
)

func guloso(v int, moedas []int) []int {
	var dadas []int
	for _, m := range moedas { // da maior p/ a menor
		for v >= m {
			dadas = append(dadas, m)
			v -= m
		}
	}
	return dadas
}

// gabarito: menor[v] = menos moedas para v
func minimo(valor int, moedas []int) int {
	menor := make([]int, valor+1)
	for v := 1; v <= valor; v++ {
		menor[v] = math.MaxInt
		for _, m := range moedas {
			if m <= v {
				menor[v] = min(menor[v], 1+menor[v-m])
			}
		}
	}
	return menor[valor]
}

func testar(valor int, moedas []int) {
	fmt.Printf("troco %d: guloso %v, minimo %d\n",
		valor, guloso(valor, moedas), minimo(valor, moedas))
}

func main() {
	testar(90, []int{100, 50, 25, 10, 5, 1})
	testar(6, []int{4, 3, 1})
}
```

```output
troco 90: guloso [50 25 10 5], minimo 4
troco 6: guloso [4 1 1], minimo 2
```

```notes
10 = "As moedas precisam vir da maior para a menor."
22 = "Isto é **DP** (Dynamic Programming, Programação Dinâmica): cada valor usa respostas menores. O(valor × moedas). Detalhes no próximo mestre."
40 = "A moeda de 4 parecia ótima e deixou um resto de 2, que só sai com 1+1."
```

```typescript name=troco.ts
function guloso(valor: number, moedas: number[]): number[] {
  let falta = valor;
  return moedas.flatMap((moeda) => { // da maior p/ a menor
    const quantas = Math.floor(falta / moeda);
    falta %= moeda;
    return Array<number>(quantas).fill(moeda);
  });
}

// gabarito: menor[v] = menos moedas para v
function minimo(valor: number, moedas: number[]): number {
  const menor = [0];
  for (let v = 1; v <= valor; v++) {
    const cabem = moedas.filter((m) => m <= v);
    menor.push(1 + Math.min(...cabem.map((m) => menor[v - m]!)));
  }
  return menor[valor]!;
}

function testar(valor: number, moedas: number[]): void {
  const dadas = guloso(valor, moedas).join("+");
  console.log(
    `troco ${valor}: guloso ${dadas}, minimo ${minimo(valor, moedas)}`,
  );
}

testar(90, [100, 50, 25, 10, 5, 1]);
testar(6, [4, 3, 1]);
```

```output
troco 90: guloso 50+25+10+5, minimo 4
troco 6: guloso 4+1+1, minimo 2
```

```notes
3 = "As moedas precisam vir da maior para a menor; cada uma entra de uma vez, quantas couberem."
13 = "Isto é **DP** (Dynamic Programming, Programação Dinâmica): cada valor usa respostas menores. O(valor × moedas). Detalhes no próximo mestre."
28 = "A moeda de 4 parecia ótima e deixou um resto de 2, que só sai com 1+1."
```

```kotlin name=troco.kt
fun guloso(valor: Int, moedas: List<Int>): List<Int> {
    var resta = valor
    return buildList {
        for (moeda in moedas) // da maior p/ a menor
            while (moeda <= resta) {
                add(moeda)
                resta -= moeda
            }
    }
}

// gabarito: menor[v] = menos moedas para v
fun minimo(valor: Int, moedas: List<Int>): Int {
    val menor = IntArray(valor + 1)
    for (v in 1..valor) {
        val cabem = moedas.filter { it <= v }
        menor[v] = 1 + cabem.minOf { menor[v - it] }
    }
    return menor[valor]
}

fun testar(valor: Int, moedas: List<Int>) {
    println("troco $valor: guloso ${guloso(valor, moedas)}, " +
        "mínimo ${minimo(valor, moedas)}")
}

fun main() {
    testar(90, listOf(100, 50, 25, 10, 5, 1))
    testar(6, listOf(4, 3, 1))
}
```

```output
troco 90: guloso [50, 25, 10, 5], mínimo 4
troco 6: guloso [4, 1, 1], mínimo 2
```

```notes
4 = "As moedas precisam vir da maior para a menor."
14 = "Isto é **DP** (Dynamic Programming, Programação Dinâmica): cada valor usa respostas menores. O(valor × moedas). Detalhes no próximo mestre."
29 = "A moeda de 4 parecia ótima e deixou um resto de 2, que só sai com 1+1."
```

```ruby name=troco.rb
def guloso(valor, moedas)
  moedas.flat_map do |moeda| # da maior p/ a menor
    quantas, valor = valor.divmod(moeda)
    [moeda] * quantas
  end
end

# gabarito: menor[v] = menos moedas para v
def minimo(valor, moedas)
  menor = [0]
  (1..valor).each do |v|
    cabem = moedas.filter { it <= v }
    menor << (1 + cabem.map { menor[v - it] }.min)
  end
  menor[valor]
end

[[90, [100, 50, 25, 10, 5, 1]], [6, [4, 3, 1]]].each do |valor, moedas|
  dadas = guloso(valor, moedas).join("+")
  puts "troco #{valor}: guloso #{dadas}, mínimo #{minimo(valor, moedas)}"
end
```

```output
troco 90: guloso 50+25+10+5, mínimo 4
troco 6: guloso 4+1+1, mínimo 2
```

```notes
3 = "As moedas precisam vir da maior para a menor; o `divmod` leva todas de uma moeda de uma vez."
13 = "Isto é **DP** (Dynamic Programming, Programação Dinâmica): cada valor usa respostas menores. O(valor × moedas). Detalhes no próximo mestre."
18 = "A moeda de 4 parecia ótima e deixou um resto de 2, que só sai com 1+1."
```

```cpp name=troco.cpp
#include <algorithm>
#include <limits>
#include <print>
#include <vector>

std::vector<int> guloso(int v, const std::vector<int>& moedas) {
    std::vector<int> dadas;
    for (int m : moedas) { // da maior p/ a menor
        while (m <= v) {
            dadas.push_back(m);
            v -= m;
        }
    }
    return dadas;
}

// gabarito: menor[v] = menos moedas para v
int minimo(int valor, const std::vector<int>& moedas) {
    std::vector<int> menor(valor + 1, 0);
    for (int v = 1; v <= valor; ++v) {
        menor[v] = std::numeric_limits<int>::max();
        for (int m : moedas) {
            if (m <= v) {
                menor[v] = std::min(menor[v], 1 + menor[v - m]);
            }
        }
    }
    return menor[valor];
}

void testar(int valor, const std::vector<int>& moedas) {
    std::println("troco {}: guloso {}, minimo {}", valor, guloso(valor, moedas),
                 minimo(valor, moedas));
}

int main() {
    testar(90, {100, 50, 25, 10, 5, 1});
    testar(6, {4, 3, 1});
}
```

```output
troco 90: guloso [50, 25, 10, 5], minimo 4
troco 6: guloso [4, 1, 1], minimo 2
```

```notes
8 = "As moedas precisam vir da maior para a menor."
24 = "Isto é **DP** (Dynamic Programming, Programação Dinâmica): cada valor usa respostas menores. O(valor × moedas). Detalhes no próximo mestre."
38 = "A moeda de 4 parecia ótima e deixou um resto de 2, que só sai com 1+1."
```

# A regra certa e a prova

- Para encaixar o máximo de reuniões numa sala, ordeno pelo término e pego a próxima que começa quando a sala já está livre: O(n log n), por causa da ordenação.
- Pelo início ou pela duração, o mesmo guloso erra: a palestra longa das 8h às 13h e a reunião curta que bate com duas aulas são os contraexemplos.
- Provo com o argumento de troca: numa agenda ótima, troco a 1ª reunião pela que termina mais cedo sem criar conflito, e repito para o resto.

## ideia.md

```md
# Termina mais cedo
Problema: o máximo de reuniões numa sala que só comporta uma por vez.
Regra: ordene pelo **término** e pegue a próxima que começa com a sala livre. Quem termina primeiro libera a sala o quanto antes.
**Propriedade da escolha gulosa**: a escolha de agora sempre cabe em alguma resposta ótima.
**Argumento de troca**: X termina primeiro; Y é a 1ª de uma agenda ótima. Troque Y por X.
A agenda segue sem conflito e do mesmo tamanho. Repita para o que sobra depois de X.
```

```notes
5 = "X termina antes ou junto de Y, então não bate com nada que vinha depois de Y."
```

```panel
kind = "table"
title = "Outras regras gulosas"
header = ["Regra", "Contraexemplo"]
rows = [
  ["começa mais cedo", "palestra das 8h às 13h: reserva 1 aula em vez de 4"],
  ["mais curta", "reunião das 10h30 às 11h30 bate com 2 aulas: reserva 2 em vez de 3"],
  ["termina mais cedo", "nenhum: sempre ótimo"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## Agenda.java

```java
import java.util.*;

public class Agenda {
    record Aula(String nome, int inicio, int fim) {}

    static int agenda(List<Aula> aulas,
            Comparator<Aula> regra) {
        var ordem = new ArrayList<>(aulas);
        ordem.sort(regra);
        int livreDesde = 0, n = 0;
        for (Aula a : ordem)
            if (a.inicio() >= livreDesde) {
                n++;
                livreDesde = a.fim();
            }
        return n;
    }

    static void testar(String nome,
            List<Aula> aulas) {
        int fim = agenda(aulas,
            Comparator.comparingInt(Aula::fim));
        int ini = agenda(aulas,
            Comparator.comparingInt(Aula::inicio));
        int curta = agenda(aulas,
            Comparator.comparingInt(
                a -> a.fim() - a.inicio()));
        System.out.println(nome + ": fim " + fim
            + ", início " + ini + ", curta " + curta);
    }

    // minutos desde 0h: 8h = 480, 8h30 = 510
    public static void main(String[] args) {
        testar("Armadilha 1", List.of(
            new Aula("Palestra", 480, 780),
            new Aula("Química", 510, 570),
            new Aula("Física", 570, 630),
            new Aula("História", 630, 690),
            new Aula("Geografia", 690, 750)));
        testar("Armadilha 2", List.of(
            new Aula("Biologia", 480, 660),
            new Aula("Reunião", 630, 690),
            new Aula("Filosofia", 660, 840),
            new Aula("Redação", 840, 900)));
    }
}
```

```output
Armadilha 1: fim 4, início 1, curta 4
Armadilha 2: fim 3, início 3, curta 2
```

```notes
12 = "Aula que só encosta (uma termina às 10h, a outra começa às 10h) não bate horário."
21 = "A ordenação domina: O(n log n). O laço depois é O(n)."
```

```rust name=agenda.rs
struct Aula {
    #[allow(dead_code)] // o nome so documenta
    nome: &'static str,
    inicio: u32,
    fim: u32,
}

fn aula(nome: &'static str, inicio: u32, fim: u32) -> Aula {
    Aula { nome, inicio, fim }
}

fn agenda(aulas: &[Aula], regra: impl Fn(&Aula) -> u32) -> usize {
    let mut ordem: Vec<&Aula> = aulas.iter().collect();
    ordem.sort_by_key(|a| regra(a));
    let mut livre_desde = 0;
    let mut n = 0;
    for a in ordem {
        if a.inicio >= livre_desde {
            n += 1;
            livre_desde = a.fim;
        }
    }
    n
}

fn testar(nome: &str, aulas: &[Aula]) {
    let fim = agenda(aulas, |a| a.fim);
    let ini = agenda(aulas, |a| a.inicio);
    let curta = agenda(aulas, |a| a.fim - a.inicio);
    println!("{}: fim {}, inicio {}, curta {}", nome, fim, ini, curta);
}

// minutos desde 0h: 8h = 480, 8h30 = 510
fn main() {
    testar("Armadilha 1", &[
        aula("Palestra", 480, 780),
        aula("Quimica", 510, 570),
        aula("Fisica", 570, 630),
        aula("Historia", 630, 690),
        aula("Geografia", 690, 750),
    ]);
    testar("Armadilha 2", &[
        aula("Biologia", 480, 660),
        aula("Reuniao", 630, 690),
        aula("Filosofia", 660, 840),
        aula("Redacao", 840, 900),
    ]);
}
```

```output
Armadilha 1: fim 4, inicio 1, curta 4
Armadilha 2: fim 3, inicio 3, curta 2
```

```notes
14 = "A ordenação domina: O(n log n). O laço depois é O(n)."
18 = "Aula que só encosta (uma termina às 10h, a outra começa às 10h) não bate horário."
```

```python name=agenda.py
from operator import itemgetter


def agenda(aulas, regra):
    livre_desde, marcadas = 0, 0
    for _, inicio, fim in sorted(aulas, key=regra):
        if inicio >= livre_desde:
            marcadas += 1
            livre_desde = fim
    return marcadas


def testar(nome, aulas):
    pelo_fim = agenda(aulas, itemgetter(2))
    pelo_inicio = agenda(aulas, itemgetter(1))
    curta = agenda(aulas, lambda a: a[2] - a[1])
    print(f"{nome}: fim {pelo_fim}, início {pelo_inicio}, curta {curta}")


# (nome, início, fim), minutos desde 0h: 8h = 480
testar("Armadilha 1", [
    ("Palestra", 480, 780), ("Química", 510, 570), ("Física", 570, 630),
    ("História", 630, 690), ("Geografia", 690, 750),
])
testar("Armadilha 2", [
    ("Biologia", 480, 660), ("Reunião", 630, 690),
    ("Filosofia", 660, 840), ("Redação", 840, 900),
])
```

```output
Armadilha 1: fim 4, início 1, curta 4
Armadilha 2: fim 3, início 3, curta 2
```

```notes
6 = "A ordenação domina: O(n log n). O laço depois é O(n)."
7 = "Aula que só encosta (uma termina às 10h, a outra começa às 10h) não bate horário."
```

```go name=agenda.go
package main

import (
	"cmp"
	"fmt"
	"slices"
)

type aula struct {
	nome   string
	inicio int
	fim    int
}

func agenda(aulas []aula, regra func(aula) int) int {
	ordem := slices.Clone(aulas)
	slices.SortStableFunc(ordem, func(a, b aula) int {
		return cmp.Compare(regra(a), regra(b))
	})
	livreDesde, n := 0, 0
	for _, a := range ordem {
		if a.inicio >= livreDesde {
			n++
			livreDesde = a.fim
		}
	}
	return n
}

func testar(nome string, aulas []aula) {
	peloFim := agenda(aulas, func(a aula) int { return a.fim })
	peloInicio := agenda(aulas, func(a aula) int { return a.inicio })
	curta := agenda(aulas, func(a aula) int { return a.fim - a.inicio })
	fmt.Printf("%s: fim %d, inicio %d, curta %d\n",
		nome, peloFim, peloInicio, curta)
}

// minutos desde 0h: 8h = 480, 8h30 = 510
func main() {
	testar("Armadilha 1", []aula{
		{"Palestra", 480, 780},
		{"Quimica", 510, 570},
		{"Fisica", 570, 630},
		{"Historia", 630, 690},
		{"Geografia", 690, 750},
	})
	testar("Armadilha 2", []aula{
		{"Biologia", 480, 660},
		{"Reuniao", 630, 690},
		{"Filosofia", 660, 840},
		{"Redacao", 840, 900},
	})
}
```

```output
Armadilha 1: fim 4, inicio 1, curta 4
Armadilha 2: fim 3, inicio 3, curta 2
```

```notes
17 = "A ordenação domina: O(n log n) comparações. O laço depois é O(n)."
22 = "Aula que só encosta (uma termina às 10h, a outra começa às 10h) não bate horário."
```

```typescript name=agenda.ts
type Aula = { nome: string; inicio: number; fim: number };
type Regra = (aula: Aula) => number;

function agendar(aulas: Aula[], regra: Regra): number {
  const ordem = aulas.toSorted((a, b) => regra(a) - regra(b));
  let livreDesde = 0;
  return ordem.filter(({ inicio, fim }) => {
    if (inicio < livreDesde) return false;
    livreDesde = fim;
    return true;
  }).length;
}

function testar(titulo: string, aulas: Aula[]): void {
  const fim = agendar(aulas, (a) => a.fim);
  const ini = agendar(aulas, (a) => a.inicio);
  const curta = agendar(aulas, (a) => a.fim - a.inicio);
  console.log(`${titulo}: fim ${fim}, inicio ${ini}, curta ${curta}`);
}

// minutos desde 0h: 8h = 480, 8h30 = 510
testar("Armadilha 1", [
  { nome: "Palestra", inicio: 480, fim: 780 },
  { nome: "Quimica", inicio: 510, fim: 570 },
  { nome: "Fisica", inicio: 570, fim: 630 },
  { nome: "Historia", inicio: 630, fim: 690 },
  { nome: "Geografia", inicio: 690, fim: 750 },
]);
testar("Armadilha 2", [
  { nome: "Biologia", inicio: 480, fim: 660 },
  { nome: "Reuniao", inicio: 630, fim: 690 },
  { nome: "Filosofia", inicio: 660, fim: 840 },
  { nome: "Redacao", inicio: 840, fim: 900 },
]);
```

```output
Armadilha 1: fim 4, inicio 1, curta 4
Armadilha 2: fim 3, inicio 3, curta 2
```

```notes
5 = "A ordenação domina: O(n log n). O filtro depois é O(n)."
8 = "Aula que só encosta (uma termina às 10h, a outra começa às 10h) não bate horário."
```

```kotlin name=agenda.kt
data class Aula(val nome: String, val inicio: Int, val fim: Int)

fun agenda(aulas: List<Aula>, regra: (Aula) -> Int): Int {
    var livreDesde = 0
    var marcadas = 0
    for (aula in aulas.sortedBy(regra))
        if (aula.inicio >= livreDesde) {
            marcadas++
            livreDesde = aula.fim
        }
    return marcadas
}

fun testar(nome: String, aulas: List<Aula>) {
    val fim = agenda(aulas, Aula::fim)
    val ini = agenda(aulas, Aula::inicio)
    val curta = agenda(aulas) { it.fim - it.inicio }
    println("$nome: fim $fim, início $ini, curta $curta")
}

// minutos desde 0h: 8h = 480, 8h30 = 510
fun main() {
    testar("Armadilha 1", listOf(
        Aula("Palestra", 480, 780),
        Aula("Química", 510, 570),
        Aula("Física", 570, 630),
        Aula("História", 630, 690),
        Aula("Geografia", 690, 750)))
    testar("Armadilha 2", listOf(
        Aula("Biologia", 480, 660),
        Aula("Reunião", 630, 690),
        Aula("Filosofia", 660, 840),
        Aula("Redação", 840, 900)))
}
```

```output
Armadilha 1: fim 4, início 1, curta 4
Armadilha 2: fim 3, início 3, curta 2
```

```notes
6 = "A ordenação domina: O(n log n). O laço depois é O(n)."
7 = "Aula que só encosta (uma termina às 10h, a outra começa às 10h) não bate horário."
```

```ruby name=agenda.rb
Aula = Data.define(:nome, :inicio, :fim)

def agendar(aulas, &regra)
  ordem = aulas.sort_by.with_index { |aula, i| [regra.call(aula), i] }
  livre_desde = 0
  ordem.count do |aula|
    cabe = aula.inicio >= livre_desde
    livre_desde = aula.fim if cabe
    cabe
  end
end

def testar(titulo, aulas)
  fim = agendar(aulas, &:fim)
  ini = agendar(aulas, &:inicio)
  curta = agendar(aulas) { it.fim - it.inicio }
  puts "#{titulo}: fim #{fim}, início #{ini}, curta #{curta}"
end

# minutos desde 0h: 8h = 480, 8h30 = 510
armadilha1 = [
  Aula.new("Palestra", 480, 780),
  Aula.new("Química", 510, 570),
  Aula.new("Física", 570, 630),
  Aula.new("História", 630, 690),
  Aula.new("Geografia", 690, 750)
]
testar("Armadilha 1", armadilha1)
armadilha2 = [
  Aula.new("Biologia", 480, 660),
  Aula.new("Reunião", 630, 690),
  Aula.new("Filosofia", 660, 840),
  Aula.new("Redação", 840, 900)
]
testar("Armadilha 2", armadilha2)
```

```output
Armadilha 1: fim 4, início 1, curta 4
Armadilha 2: fim 3, início 3, curta 2
```

```notes
4 = "A ordenação domina: O(n log n). O laço depois é O(n). O índice `i` mantém os empates na ordem da lista."
7 = "Aula que só encosta (uma termina às 10h, a outra começa às 10h) não bate horário."
```

```cpp name=agenda.cpp
#include <algorithm>
#include <print>
#include <string>
#include <vector>

struct Aula {
    std::string nome;
    int inicio;
    int fim;
};

int agenda(std::vector<Aula> aulas, auto regra) {
    std::ranges::stable_sort(aulas, {}, regra); // ordena a copia
    int livre_desde = 0, n = 0;
    for (const Aula& a : aulas) {
        if (a.inicio >= livre_desde) {
            ++n;
            livre_desde = a.fim;
        }
    }
    return n;
}

void testar(const std::string& nome, const std::vector<Aula>& aulas) {
    int pelo_fim = agenda(aulas, &Aula::fim);
    int pelo_inicio = agenda(aulas, &Aula::inicio);
    int curta = agenda(aulas, [](const Aula& a) { return a.fim - a.inicio; });
    std::println("{}: fim {}, inicio {}, curta {}", nome, pelo_fim, pelo_inicio, curta);
}

// minutos desde a meia-noite: 8:00 = 480, 8:30 = 510
int main() {
    testar("Armadilha 1", {{"Palestra", 480, 780},
                           {"Quimica", 510, 570},
                           {"Fisica", 570, 630},
                           {"Historia", 630, 690},
                           {"Geografia", 690, 750}});
    testar("Armadilha 2", {{"Biologia", 480, 660},
                           {"Reuniao", 630, 690},
                           {"Filosofia", 660, 840},
                           {"Redacao", 840, 900}});
}
```

```output
Armadilha 1: fim 4, inicio 1, curta 4
Armadilha 2: fim 3, inicio 3, curta 2
```

```notes
13 = "A ordenação domina: O(n log n). O laço depois é O(n)."
16 = "Aula que só encosta (uma termina às 10h, a outra começa às 10h) não bate horário."
```

```panel
kind = "text"
title = "Outro problema"
lines = [
  "O **mínimo de salas** para todas as reuniões pede um heap de términos: está na página de pilha monotônica e intervalos.",
]
```

# Problemas sem atalho

- Testar todos os grupos custa 2ⁿ e todas as ordens custa n!: 30 itens já dão mais de 1 bilhão de grupos.
- NP-completo quer dizer que ninguém conhece algoritmo polinomial exato, e um rápido para um daria para todos.
- Se o problema vira cobertura de conjuntos ou caixeiro-viajante, eu não prometo o ótimo: uso heurística, aproximação com garantia ou solver com limite de tempo, e combino o "bom o bastante" com quem pediu.

## ideia.md

```md
# Problemas sem atalho
Todos os grupos: cada item a mais **dobra** a conta, 2ⁿ. Todas as ordens: **n!**.
**Polinomial** (n, n², n³) roda. **Exponencial** (2ⁿ, n!) explode quando a entrada cresce.
**NP** (Nondeterministic Polynomial, Polinomial Não Determinístico)**-completo**: ninguém conhece algoritmo polinomial exato. Eles se reescrevem uns nos outros: um rápido daria todos.
Sinais: "todas as combinações de um conjunto" ou "a melhor ordem de uma sequência".
Disfarces: menor grupo que cobre tudo = estações de rádio. Rota mais curta por várias paradas = caixeiro-viajante.
```

```notes
4 = "NP é a classe cuja resposta se confere rápido. O entrevistador não quer mais teoria que isso."
6 = "Dijkstra acha o caminho de A até B rápido. Passar por várias paradas já é o caixeiro."
```

```panel
kind = "bars"
title = "Grupos (2ⁿ) contra o guloso (n²)"
caption = "O guloso cresce como n²: as barras verdes nem aparecem."
items = [
  { label = "2ⁿ, n = 10", value = 1024.0, color = "erro", text = "≈ 1 mil" },
  { label = "2ⁿ, n = 20", value = 1048576.0, color = "erro", text = "≈ 1 milhão" },
  { label = "2ⁿ, n = 30", value = 1073741824.0, color = "erro", text = "≈ 1 bilhão" },
  { label = "n², n = 10", value = 100.0, color = "ok", text = "100" },
  { label = "n², n = 20", value = 400.0, color = "ok", text = "400" },
  { label = "n², n = 30", value = 900.0, color = "ok", text = "900" },
]
```

```panel
kind = "table"
title = "As três saídas"
header = ["Saída", "O que garante"]
rows = [
  ["heurística", "nada; costuma ir bem (ex.: vizinho mais próximo)"],
  ["algoritmo de aproximação", "prova de \"no máximo X vezes pior que o ótimo\""],
  ["solver exato com limite", "o ótimo em instância pequena, ou o melhor até o tempo máximo"],
]
```

## incidente-combinacoes.log

{{quiz:c3-incident-1}}

# Mais fundo: o que o entrevistador cava

- O scheduler do Kubernetes é guloso: escolhe o melhor nó para cada pod naquele instante, e o encaixe ótimo de todos seria empacotamento NP-difícil, por isso o cluster fragmenta.
- Rotas de 200 paradas são roteamento de veículos, NP-difícil: rota inicial gulosa (vizinho mais próximo), busca local (2-opt) ou solver como o OR-Tools com limite de tempo.
- Sem o ótimo, meço contra um limite inferior de uma relaxação: 1.050 km contra 1.000 km é no máximo 5% de gap; ao negócio, proponho gap aceitável e orçamento de tempo.

## incidente-pending.log

{{quiz:c4-incident-1}}

## rotas.md

```md
# 200 entregas por dia
Vários veículos, capacidade e janelas: **roteamento de veículos**, o caixeiro com mais regras.
Fase 1: **vizinho mais próximo**, O(n²). O resultado depende da cidade de partida.
Fase 2: **2-opt**: desfaz dois trechos e religa invertendo o meio. Tira os cruzamentos.
Em produção: um solver pronto com limite de tempo devolve a melhor rota até ali.
Medir: **limite inferior** de uma relaxação dá o **gap**. Compare também com o plano manual: distância, janelas cumpridas, horas de motorista.
```

```notes
6 = "Relaxação: o mesmo problema com alguma regra afrouxada. É fácil de resolver e nunca pior que o real."
```

```panel
kind = "list"
title = "Guloso que é ótimo"
items = [
  "Raro, mas existe: os códigos de Huffman do gzip juntam sempre os dois símbolos menos frequentes, e têm prova.",
]
```
