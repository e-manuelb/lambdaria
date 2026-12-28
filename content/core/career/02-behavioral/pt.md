+++
title = "Behavioral: STAR e banco de histórias"
npc = "Maggie Okafor"
hello = [
  "Primeiro andar, sala de behavioral. O café é por minha conta. Toda pergunta começa com \"Tell me about a time\".",
  "Eu contrato pessoas, não times. Então me conte o que você fez.",
]
after = "Agora consigo escrever três linhas firmes sobre você no debrief. É isso."

[techniques.i-in-the-action]
name = "\"I\" na Ação"
desc = "Diga o que você fez com \"I\"; deixe \"we\" para o contexto e o time."

[techniques.measured-result]
name = "Resultado com número"
desc = "Feche com o que mudou, medido, ou um fato concreto verificável."

[techniques.two-stories-per-theme]
name = "Duas histórias por tema"
desc = "Mapeie o banco para cada pergunta clássica ter duas histórias."
+++

# STAR: a forma da resposta

- STAR (Situation, Task, Action, Result; Situação, Tarefa, Ação, Resultado) é a forma da resposta: uma história de 2 a 3 minutos, uns 280 a 420 palavras.
- Situação e Tarefa são curtas, um quarto do tempo. A Ação é o centro: minhas decisões e os porquês, contadas com "I".
- "We" cabe no contexto e no resultado do time. Na Ação ele esconde a minha parte, e quem é avaliado sou eu, não o time.
- O Resultado fecha com número ou fato verificável. Detalhe técnico é só contexto do trade-off.

## ideia.md

```md
# STAR: história de pescador com balança
Sem balança, ninguém acredita no peixe. Dez minutos de rio, ninguém escuta.
**Situação** e **Tarefa**: curtas.
**Ação**: o centro. O que **eu** decidi, e por quê.
**Resultado**: um número ou um fato que alguém confere.
Em voz alta, leva de 2 a 3 minutos.
```

```notes
4 = "\"We\" no contexto e no resultado é natural. O problema é a Ação no plural."
```

```panel
kind = "bars"
title = "Onde vai o tempo de uma história de 2 min"
caption = "Heurística de treino, não regra."
unit = "%"
stacked = true
items = [
  { label = "Situação", value = 10.0, color = "tipo", text = "~10%" },
  { label = "Tarefa", value = 15.0, color = "fn", text = "~15%" },
  { label = "Ação", value = 55.0, color = "acento", text = "~55%" },
  { label = "Resultado", value = 20.0, color = "ok", text = "~20%" },
]
```

## StarCheck.java

```java
import java.util.*;

public class StarCheck {
    static String[] words(String s) {
        return s.toLowerCase().split("\\W+");
    }

    public static void main(String[] args) {
        String[][] star = {
          {"S", "Our nightly billing job took 6 hours."},
          {"T", "I owned the job and had to fix it."},
          {"A", "I profiled it and found one query per"
              + " row. I rewrote the hot path with batch"
              + " reads and paired with a junior on the"
              + " tests."},
          {"R", "The run dropped from 6 hours to 40"
              + " minutes."}};
        int total = 0;
        for (String[] p : star)
            total += words(p[1]).length;
        for (String[] p : star) {
            int w = words(p[1]).length;
            System.out.printf("%s %2d words %3d%%%n",
                p[0], w, 100 * w / total);
        }
        System.out.printf("~%d s at 140 words/min%n",
            total * 60 / 140);
        long we = Arrays.stream(words(star[2][1]))
            .filter("we"::equals).count();
        System.out.println("'we' in Action: " + we);
        System.out.println("number in Result: "
            + star[3][1].matches(".*\\d.*"));
    }
}
```

```output
S  7 words  14%
T  9 words  18%
A 25 words  50%
R  9 words  18%
~21 s at 140 words/min
'we' in Action: 0
number in Result: true
```

```notes
27 = "Falar em segunda língua é mais lento: grave-se e meça o seu ritmo."
32 = "Um número, ou um fato que alguém pode conferir."
```

```python name=checa_star.py
import re


def palavras(texto):
    return re.findall(r"\w+", texto.lower())


historia = {
    "S": "Our nightly billing job took 6 hours.",
    "T": "I owned the job and had to fix it.",
    "A": "I profiled it and found one query per"
         " row. I rewrote the hot path with batch"
         " reads and paired with a junior on the"
         " tests.",
    "R": "The run dropped from 6 hours to 40"
         " minutes.",
}
total = sum(len(palavras(t)) for t in historia.values())
for passo, texto in historia.items():
    n = len(palavras(texto))
    print(f"{passo} {n:2} palavras {100 * n // total:3}%")
print(f"~{total * 60 // 140} s a 140 palavras/min")
nos = palavras(historia["A"]).count("we")
print("'we' na Ação:", nos)
tem_numero = bool(re.search(r"\d", historia["R"]))
print("número no Resultado:", tem_numero)
```

```output
S  7 palavras  14%
T  9 palavras  18%
A 25 palavras  50%
R  9 palavras  18%
~21 s a 140 palavras/min
'we' na Ação: 0
número no Resultado: True
```

```notes
22 = "Falar em segunda língua é mais lento: grave-se e meça o seu próprio ritmo."
25 = "Um número, ou um fato que alguém possa verificar."
```

```typescript name=checa-star.ts
function palavras(texto: string): string[] {
  return texto.toLowerCase().match(/\w+/g) ?? [];
}

const historia: Record<string, string> = {
  S: "Our nightly billing job took 6 hours.",
  T: "I owned the job and had to fix it.",
  A: "I profiled it and found one query per"
    + " row. I rewrote the hot path with batch"
    + " reads and paired with a junior on the"
    + " tests.",
  R: "The run dropped from 6 hours to 40"
    + " minutes.",
};
let total = 0;
for (const texto of Object.values(historia))
  total += palavras(texto).length;
for (const [passo, texto] of Object.entries(historia)) {
  const n = palavras(texto).length;
  const fatia = Math.trunc((100 * n) / total);
  console.log(`${passo} ${String(n).padStart(2)} palavras `
    + `${String(fatia).padStart(3)}%`);
}
const segundos = Math.trunc((total * 60) / 140);
console.log(`~${segundos} s a 140 palavras/min`);
const nos = palavras(historia.A)
  .filter((p) => p === "we").length;
console.log("'we' na Ação:", nos);
const temNumero = /\d/.test(historia.R);
console.log("número no Resultado:", temNumero);
```

```output
S  7 palavras  14%
T  9 palavras  18%
A 25 palavras  50%
R  9 palavras  18%
~21 s a 140 palavras/min
'we' na Ação: 0
número no Resultado: true
```

```notes
24 = "Falar em segunda língua é mais lento: grave-se e meça o seu ritmo."
29 = "Um número, ou um fato que alguém pode conferir."
```

```go name=checar_star.go
package main

import (
	"fmt"
	"regexp"
	"strings"
)

func words(text string) []string {
	return regexp.MustCompile(`\w+`).
		FindAllString(strings.ToLower(text), -1)
}

func main() {
	historia := []struct{ passo, texto string }{
		{"S", "Our nightly billing job took 6 hours."},
		{"T", "I owned the job and had to fix it."},
		{"A", "I profiled it and found one query per" +
			" row. I rewrote the hot path with batch" +
			" reads and paired with a junior on the" +
			" tests."},
		{"R", "The run dropped from 6 hours to 40" +
			" minutes."},
	}
	total := 0
	for _, p := range historia {
		total += len(words(p.texto))
	}
	for _, p := range historia {
		n := len(words(p.texto))
		fmt.Printf("%s %2d words %3d%%\n",
			p.passo, n, 100*n/total)
	}
	fmt.Printf("~%d s at 140 words/min\n", total*60/140)
	we := 0
	for _, w := range words(historia[2].texto) {
		if w == "we" {
			we++
		}
	}
	fmt.Println("'we' in Action:", we)
	temNumero := regexp.MustCompile(`\d`).
		MatchString(historia[3].texto)
	fmt.Println("number in Result:", temNumero)
}
```

```output
S  7 words  14%
T  9 words  18%
A 25 words  50%
R  9 words  18%
~21 s at 140 words/min
'we' in Action: 0
number in Result: true
```

```notes
34 = "Falar em segunda língua é mais lento: grave-se e meça o seu ritmo."
43 = "Um número, ou um fato que alguém pode conferir."
```

```kotlin name=checa_star.kt
fun palavras(s: String) =
    s.lowercase().split(Regex("\\W+")).filter { it.isNotEmpty() }

fun main() {
    val historia = listOf(
        "S" to "Our nightly billing job took 6 hours.",
        "T" to "I owned the job and had to fix it.",
        "A" to "I profiled it and found one query per" +
            " row. I rewrote the hot path with batch" +
            " reads and paired with a junior on the" +
            " tests.",
        "R" to "The run dropped from 6 hours to 40" +
            " minutes.",
    )
    val total = historia.sumOf { (_, texto) -> palavras(texto).size }
    for ((passo, texto) in historia) {
        val n = palavras(texto).size
        println("%s %2d palavras %3d%%".format(passo, n, 100 * n / total))
    }
    println("~${total * 60 / 140} s a 140 palavras/min")
    val (_, acao) = historia[2]
    println("'we' na Ação: " + palavras(acao).count { it == "we" })
    val (_, resultado) = historia[3]
    println("número no Resultado: " + resultado.any { it.isDigit() })
}
```

```output
S  7 palavras  14%
T  9 palavras  18%
A 25 palavras  50%
R  9 palavras  18%
~21 s a 140 palavras/min
'we' na Ação: 0
número no Resultado: true
```

```notes
20 = "Falar em segunda língua é mais lento: grave-se e meça o seu próprio ritmo."
24 = "Um número, ou um fato que alguém possa verificar."
```

```cpp name=checa_star.cpp
#include <algorithm>
#include <cctype>
#include <print>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

std::vector<std::string> palavras(std::string_view texto) {
    std::vector<std::string> saida;
    std::string atual;
    for (unsigned char c : texto) {
        if (std::isalnum(c) || c == '_') {
            atual += static_cast<char>(std::tolower(c));
        } else if (!atual.empty()) {
            saida.push_back(std::exchange(atual, {}));
        }
    }
    if (!atual.empty()) {
        saida.push_back(atual);
    }
    return saida;
}

int main() {
    const std::vector<std::pair<char, std::string>> historia{
        {'S', "Our nightly billing job took 6 hours."},
        {'T', "I owned the job and had to fix it."},
        {'A', "I profiled it and found one query per row. I rewrote the hot path "
              "with batch reads and paired with a junior on the tests."},
        {'R', "The run dropped from 6 hours to 40 minutes."}};
    int total = 0;
    for (const auto& [passo, texto] : historia) {
        total += static_cast<int>(palavras(texto).size());
    }
    for (const auto& [passo, texto] : historia) {
        const int n = static_cast<int>(palavras(texto).size());
        std::println("{} {:2} palavras {:3}%", passo, n, 100 * n / total);
    }
    std::println("~{} s a 140 palavras/min", total * 60 / 140);
    const auto we = std::ranges::count(palavras(historia[2].second), "we");
    std::println("'we' na Ação: {}", we);
    const auto digito = [](unsigned char c) { return std::isdigit(c) != 0; };
    const bool numero = std::ranges::any_of(historia[3].second, digito);
    std::println("número no Resultado: {}", numero);
}
```

```output
S  7 palavras  14%
T  9 palavras  18%
A 25 palavras  50%
R  9 palavras  18%
~21 s a 140 palavras/min
'we' na Ação: 0
número no Resultado: true
```

```notes
40 = "Falar em segunda língua é mais lento: grave-se e meça o seu ritmo."
44 = "Um número, ou um fato que alguém pode conferir."
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-seis-minutos.log

{{quiz:c1-incident-1}}

# Banco de histórias

- As perguntas se repetem: conflito, fracasso, influência, ambiguidade, mentoria, prazo, discordância. 6 a 8 histórias reais em STAR cobrem quase todas.
- Toda pergunta clássica precisa de pelo menos duas histórias candidatas: os entrevistadores comparam notas no debrief, e a mesma história três vezes parece uma experiência só.
- Boa matéria-prima de sênior tem decisão com trade-off, gente envolvida e resultado medível.
- Anoto data e alcance de cada história: dos últimos 2 ou 3 anos, e ao menos uma além do meu time. Antes de cada processo, leio os valores da empresa e escolho as que conversam com eles.

## ideia.md

```md
# Um guarda-roupa cápsula de histórias
12 peças fazem 30 looks. Ninguém compra roupa nova para cada ocasião.
6 a 8 histórias; cada uma serve a várias perguntas, com ênfase diferente.
Pelo menos **duas** candidatas por pergunta clássica.
Matéria-prima de sênior: decisão com trade-off, gente, resultado medível.
Anote a data e o alcance de cada uma.
```

```panel
kind = "list"
title = "Onde garimpar"
items = [
  "O incidente que você conduziu",
  "A migração",
  "A discussão de arquitetura que você perdeu ou ganhou",
  "O prazo que você renegociou",
  "O júnior que você destravou",
]
```

## StoryBank.java

```java
import java.util.*;

public class StoryBank {
    record Story(String id, int year,
                 String reach, Set<String> answers) {}

    static long count(List<Story> bank, String q) {
        return bank.stream()
            .filter(s -> s.answers().contains(q))
            .count();
    }

    public static void main(String[] args) {
        var bank = List.of(
            new Story("kafka-vs-polling", 2025, "team",
                Set.of("conflict", "disagreement")),
            new Story("boleto-deploy", 2024, "team",
                Set.of("failure", "deadline")),
            new Story("db-proxy-limit", 2025, "company",
                Set.of("influence", "conflict")),
            new Story("partner-503", 2025, "company",
                Set.of("ambiguity", "failure")),
            new Story("pr-reviews", 2021, "team",
                Set.of("conflict", "disagreement")),
            new Story("pix-launch", 2024, "team",
                Set.of("ambiguity", "deadline")));
        for (String q : List.of("conflict", "failure",
                "influence", "ambiguity", "mentoring",
                "deadline", "disagreement")) {
            long n = count(bank, q);
            System.out.println(q + ": " + n
                + (n < 2 ? "  <- need 2" : ""));
        }
        var old = bank.stream()
            .filter(s -> s.year() < 2023)
            .map(Story::id).toList();
        System.out.println("older than 3 years: " + old);
        long wide = bank.stream()
            .filter(s -> !s.reach().equals("team"))
            .count();
        System.out.println("beyond the team: " + wide);
    }
}
```

```output
conflict: 3
failure: 2
influence: 1  <- need 2
ambiguity: 2
mentoring: 0  <- need 2
deadline: 2
disagreement: 2
older than 3 years: [pr-reviews]
beyond the team: 2
```

```notes
4 = "\"Do you have a more recent example?\" é uma sonda comum."
5 = "Sênior precisa de pelo menos uma história com outro time ou a empresa."
```

```python name=banco_historias.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Historia:
    nome: str
    ano: int
    alcance: str
    responde: set[str]


banco = [
    Historia("kafka-vs-polling", 2025, "time",
             {"conflict", "disagreement"}),
    Historia("boleto-deploy", 2024, "time",
             {"failure", "deadline"}),
    Historia("db-proxy-limit", 2025, "empresa",
             {"influence", "conflict"}),
    Historia("partner-503", 2025, "empresa",
             {"ambiguity", "failure"}),
    Historia("pr-reviews", 2021, "time",
             {"conflict", "disagreement"}),
    Historia("pix-launch", 2024, "time",
             {"ambiguity", "deadline"}),
]
for tema in ["conflict", "failure", "influence",
             "ambiguity", "mentoring", "deadline",
             "disagreement"]:
    n = sum(tema in h.responde for h in banco)
    aviso = "  <- precisa de 2" if n < 2 else ""
    print(f"{tema}: {n}{aviso}")
velhas = [h.nome for h in banco if h.ano < 2023]
print("mais de 3 anos:", velhas)
amplas = sum(h.alcance != "time" for h in banco)
print("além do time:", amplas)
```

```output
conflict: 3
failure: 2
influence: 1  <- precisa de 2
ambiguity: 2
mentoring: 0  <- precisa de 2
deadline: 2
disagreement: 2
mais de 3 anos: ['pr-reviews']
além do time: 2
```

```notes
7 = "\"Você tem um exemplo mais recente?\" é uma sondagem comum."
8 = "Um sênior precisa de ao menos uma história com outro time ou a empresa inteira."
```

```typescript name=banco-historias.ts
type Historia = {
  nome: string;
  ano: number;
  alcance: string;
  responde: Set<string>;
};

function historia(nome: string, ano: number,
  alcance: string, ...temas: string[]): Historia {
  return { nome, ano, alcance, responde: new Set(temas) };
}

const banco = [
  historia("kafka-vs-polling", 2025, "time",
    "conflict", "disagreement"),
  historia("boleto-deploy", 2024, "time",
    "failure", "deadline"),
  historia("db-proxy-limit", 2025, "empresa",
    "influence", "conflict"),
  historia("partner-503", 2025, "empresa",
    "ambiguity", "failure"),
  historia("pr-reviews", 2021, "time",
    "conflict", "disagreement"),
  historia("pix-launch", 2024, "time",
    "ambiguity", "deadline"),
];
for (const tema of ["conflict", "failure",
  "influence", "ambiguity", "mentoring",
  "deadline", "disagreement"]) {
  const n = banco
    .filter((h) => h.responde.has(tema)).length;
  const aviso = n < 2 ? "  <- precisa de 2" : "";
  console.log(`${tema}: ${n}${aviso}`);
}
const velhas = banco.filter((h) => h.ano < 2023)
  .map((h) => h.nome);
console.log("mais de 3 anos:", velhas);
const amplas = banco
  .filter((h) => h.alcance !== "time").length;
console.log("além do time:", amplas);
```

```output
conflict: 3
failure: 2
influence: 1  <- precisa de 2
ambiguity: 2
mentoring: 0  <- precisa de 2
deadline: 2
disagreement: 2
mais de 3 anos: [ 'pr-reviews' ]
além do time: 2
```

```notes
3 = "\"Você tem um exemplo mais recente?\" é uma sondagem comum."
4 = "Um sênior precisa de ao menos uma história com outro time ou a empresa inteira."
```

```go name=banco_historias.go
package main

import (
	"fmt"
	"slices"
)

type historia struct {
	id      string
	ano     int
	alcance string
	temas   []string
}

func main() {
	banco := []historia{
		{"kafka-vs-polling", 2025, "team",
			[]string{"conflict", "disagreement"}},
		{"boleto-deploy", 2024, "team",
			[]string{"failure", "deadline"}},
		{"db-proxy-limit", 2025, "company",
			[]string{"influence", "conflict"}},
		{"partner-503", 2025, "company",
			[]string{"ambiguity", "failure"}},
		{"pr-reviews", 2021, "team",
			[]string{"conflict", "disagreement"}},
		{"pix-launch", 2024, "team",
			[]string{"ambiguity", "deadline"}},
	}
	for _, q := range []string{"conflict", "failure",
		"influence", "ambiguity", "mentoring",
		"deadline", "disagreement"} {
		n := 0
		for _, s := range banco {
			if slices.Contains(s.temas, q) {
				n++
			}
		}
		aviso := ""
		if n < 2 {
			aviso = "  <- need 2"
		}
		fmt.Printf("%s: %d%s\n", q, n, aviso)
	}
	var antigas []string
	amplas := 0
	for _, s := range banco {
		if s.ano < 2023 {
			antigas = append(antigas, s.id)
		}
		if s.alcance != "team" {
			amplas++
		}
	}
	fmt.Println("older than 3 years:", antigas)
	fmt.Println("beyond the team:", amplas)
}
```

```output
conflict: 3
failure: 2
influence: 1  <- need 2
ambiguity: 2
mentoring: 0  <- need 2
deadline: 2
disagreement: 2
older than 3 years: [pr-reviews]
beyond the team: 2
```

```notes
10 = "\"Do you have a more recent example?\" é uma sonda comum."
11 = "Sênior precisa de pelo menos uma história com outro time ou a empresa."
```

```kotlin name=banco_historias.kt
data class Historia(val id: String, val ano: Int,
                    val alcance: String, val responde: Set<String>)

fun main() {
    val banco = listOf(
        Historia("kafka-vs-polling", 2025, "time",
            setOf("conflict", "disagreement")),
        Historia("boleto-deploy", 2024, "time",
            setOf("failure", "deadline")),
        Historia("db-proxy-limit", 2025, "empresa",
            setOf("influence", "conflict")),
        Historia("partner-503", 2025, "empresa",
            setOf("ambiguity", "failure")),
        Historia("pr-reviews", 2021, "time",
            setOf("conflict", "disagreement")),
        Historia("pix-launch", 2024, "time",
            setOf("ambiguity", "deadline")),
    )
    val temas = listOf("conflict", "failure", "influence",
        "ambiguity", "mentoring", "deadline", "disagreement")
    for (tema in temas) {
        val n = banco.count { tema in it.responde }
        println("$tema: $n" + if (n < 2) "  <- precisa de 2" else "")
    }
    val antigas = banco.filter { it.ano < 2023 }.map { it.id }
    println("mais de 3 anos: $antigas")
    val amplas = banco.count { it.alcance != "time" }
    println("além do time: $amplas")
}
```

```output
conflict: 3
failure: 2
influence: 1  <- precisa de 2
ambiguity: 2
mentoring: 0  <- precisa de 2
deadline: 2
disagreement: 2
mais de 3 anos: [pr-reviews]
além do time: 2
```

```notes
25 = "\"Você tem um exemplo mais recente?\" é uma sondagem comum."
27 = "Um sênior precisa de ao menos uma história com outro time ou com a empresa toda."
```

```cpp name=banco_historias.cpp
#include <algorithm>
#include <print>
#include <set>
#include <string>
#include <vector>

struct Historia {
    std::string id;
    int ano;
    std::string alcance;
    std::set<std::string> responde;
};

int main() {
    const std::vector<Historia> banco{
        {"kafka-vs-polling", 2025, "time", {"conflict", "disagreement"}},
        {"boleto-deploy", 2024, "time", {"failure", "deadline"}},
        {"db-proxy-limit", 2025, "empresa", {"influence", "conflict"}},
        {"partner-503", 2025, "empresa", {"ambiguity", "failure"}},
        {"pr-reviews", 2021, "time", {"conflict", "disagreement"}},
        {"pix-launch", 2024, "time", {"ambiguity", "deadline"}},
    };
    for (const std::string tema : {"conflict", "failure", "influence", "ambiguity", "mentoring",
                                   "deadline", "disagreement"}) {
        const auto n = std::ranges::count_if(
            banco, [&](const Historia& h) { return h.responde.contains(tema); });
        std::println("{}: {}{}", tema, n, n < 2 ? "  <- precisa de 2" : "");
    }
    std::vector<std::string> antigas;
    for (const Historia& h : banco) {
        if (h.ano < 2023) {
            antigas.push_back(h.id);
        }
    }
    std::println("mais de 3 anos: {::s}", antigas);
    const auto amplas =
        std::ranges::count_if(banco, [](const Historia& h) { return h.alcance != "time"; });
    std::println("além do time: {}", amplas);
}
```

```output
conflict: 3
failure: 2
influence: 1  <- precisa de 2
ambiguity: 2
mentoring: 0  <- precisa de 2
deadline: 2
disagreement: 2
mais de 3 anos: [pr-reviews]
além do time: 2
```

```notes
31 = "Perguntam por um recente."
37 = "Sênior precisa ir além do time."
```

## incidente-debrief.log

{{quiz:c2-incident-1}}

# O que o entrevistador cava

- A 1ª resposta é a porta. Vêm quatro sondas: o que cedeu, o que o outro achou, como mediu, o que mudaria.
- Medir: métrica escolhida antes, fonte verificável, período equivalente. Sem métrica? Fato verificável, nunca número inventado.
- Sênior é escopo, não dificuldade: até onde a decisão chegou, a ambiguidade resolvida, pessoas movidas sem autoridade.
- Crítica real que mudou você vale mais que elogio. "Diferente" muda como você influencia, não só o resultado.

## ideia.md

```md
# A primeira resposta é só a porta
1. O que você cedeu? Testa honestidade sobre o trade-off.
2. O que o outro achou? Testa autoconsciência.
3. Como você mediu? Testa dado versus impressão.
4. O que faria diferente? Testa maturidade.
Prepare cada história do banco com as quatro respostas anotadas.
```

```notes
4 = "Em histórias de pessoas a medida pode ser comportamento observável. \"Ele agradeceu\" mede gentileza, não efeito."
5 = "Mais dados, mais cedo, é mais do mesmo. Mudança real fala com aquilo pelo que o outro é cobrado."
```

```panel
kind = "table"
title = "As quatro sondas"
header = ["Sonda", "Forte", "Armadilha"]
rows = [
  ["Cedeu", "O preço com nome e como limitei", "\"Não tinha desvantagem\""],
  ["Visão do outro", "Crítica real que mudou meu comportamento", "\"Ele gostou\""],
  ["Medido", "Métrica escolhida antes, fonte verificável", "Número criado na hora"],
  ["Diferente", "Mudança concreta na forma de influenciar", "\"Nada\" / \"Comunicaria melhor\""],
]
```

## Medida.java

```java
public class Medida {
    public static void main(String[] args) {
        int before = 11, after = 4;  // pages per week
        int fixed = 7;               // noisy alerts fixed
        int lastYear = 10;  // same weeks, last year
        int drop = before - after;
        System.out.println("drop: " + drop
            + " pages/week");
        System.out.println("explained by fixed sources: "
            + Math.min(fixed, drop) + " of " + drop);
        String season = lastYear >= before - 2
            ? " -> not a quiet season" : "";
        System.out.println("same weeks last year: "
            + lastYear + season);
        System.out.println("after-hours: 5 -> 1");
    }
}
```

```output
drop: 7 pages/week
explained by fixed sources: 7 of 7
same weeks last year: 10 -> not a quiet season
after-hours: 5 -> 1
```

```notes
9 = "Liga a queda à causa."
11 = "Compara com período equivalente: descarta a sazonalidade."
```

```python name=medida.py
antes, depois = 11, 4  # alertas por semana
corrigidos = 7         # alertas ruidosos corrigidos
ano_passado = 10       # mesmas semanas, ano passado
queda = antes - depois
print(f"queda: {queda} alertas/semana")
print("explicada pelas fontes corrigidas:",
      f"{min(corrigidos, queda)} de {queda}")
estacao = ""
if ano_passado >= antes - 2:
    estacao = " -> não era época calma"
print(f"mesmas semanas no ano passado: {ano_passado}{estacao}")
print("fora do horário: 5 -> 1")
```

```output
queda: 7 alertas/semana
explicada pelas fontes corrigidas: 7 de 7
mesmas semanas no ano passado: 10 -> não era época calma
fora do horário: 5 -> 1
```

```notes
6 = "Liga a queda à sua causa."
9 = "Descarta sazonalidade."
```

```typescript name=medida.ts
const antes = 11, depois = 4; // alertas por semana
const corrigidos = 7; // alertas ruidosos corrigidos
const anoPassado = 10; // mesmas semanas, ano passado
const queda = antes - depois;
console.log(`queda: ${queda} alertas/semana`);
console.log("explicada pelas fontes corrigidas:",
  `${Math.min(corrigidos, queda)} de ${queda}`);
const estacao = anoPassado >= antes - 2
  ? " -> não era época calma" : "";
console.log(`mesmas semanas no ano passado: ${anoPassado}${estacao}`);
console.log("fora do horário: 5 -> 1");
```

```output
queda: 7 alertas/semana
explicada pelas fontes corrigidas: 7 de 7
mesmas semanas no ano passado: 10 -> não era época calma
fora do horário: 5 -> 1
```

```notes
4 = "Liga a queda à causa."
8 = "Compara com período equivalente: descarta a sazonalidade."
```

```go name=medida.go
package main

import "fmt"

func main() {
	antes, depois := 11, 4 // chamadas por semana
	corrigidos := 7        // alertas ruidosos corrigidos
	anoPassado := 10       // mesmas semanas, ano passado
	queda := antes - depois
	fmt.Println("drop:", queda, "pages/week")
	fmt.Println("explained by fixed sources:",
		min(corrigidos, queda), "of", queda)
	sazonal := ""
	if anoPassado >= antes-2 {
		sazonal = " -> not a quiet season"
	}
	fmt.Printf("same weeks last year: %d%s\n",
		anoPassado, sazonal)
	fmt.Println("after-hours: 5 -> 1")
}
```

```output
drop: 7 pages/week
explained by fixed sources: 7 of 7
same weeks last year: 10 -> not a quiet season
after-hours: 5 -> 1
```

```notes
12 = "Liga a queda à causa."
14 = "Período equivalente: não é sazonal."
```

```kotlin name=medida.kt
fun main() {
    val antes = 11      // alertas por semana
    val depois = 4
    val corrigidos = 7  // alertas ruidosos corrigidos
    val anoPassado = 10 // mesmas semanas, ano passado
    val queda = antes - depois
    println("queda: $queda alertas/semana")
    println("explicada pelas fontes corrigidas: " +
        "${minOf(corrigidos, queda)} de $queda")
    val epoca =
        if (anoPassado >= antes - 2) " -> não era época calma" else ""
    println("mesmas semanas no ano passado: $anoPassado$epoca")
    println("fora do horário: 5 -> 1")
}
```

```output
queda: 7 alertas/semana
explicada pelas fontes corrigidas: 7 de 7
mesmas semanas no ano passado: 10 -> não era época calma
fora do horário: 5 -> 1
```

```notes
8 = "Liga a queda à sua causa."
11 = "Compare com um período equivalente: isso descarta sazonalidade."
```

```cpp name=medida.cpp
#include <algorithm>
#include <print>

int main() {
    constexpr int antes = 11; // páginas por semana
    constexpr int depois = 4;
    constexpr int corrigidos = 7;   // alertas ruidosos corrigidos
    constexpr int ano_passado = 10; // mesmas semanas, ano passado
    constexpr int queda = antes - depois;
    std::println("queda: {} páginas/semana", queda);
    std::println("explicada pelas fontes corrigidas: {} de {}", std::min(corrigidos, queda), queda);
    const char* epoca = ano_passado >= antes - 2 ? " -> não era época calma" : "";
    std::println("mesmas semanas no ano passado: {}{}", ano_passado, epoca);
    std::println("fora do horário: 5 -> 1");
}
```

```output
queda: 7 páginas/semana
explicada pelas fontes corrigidas: 7 de 7
mesmas semanas no ano passado: 10 -> não era época calma
fora do horário: 5 -> 1
```

```notes
11 = "Liga a queda à causa."
12 = "Compara com período equivalente: descarta a sazonalidade."
```

```panel
kind = "list"
title = "De onde vem o número"
items = [
  "A ferramenta de paging",
  "Um dashboard",
  "A contagem de tickets",
  "Escolhida ANTES de começar",
]
```

## incidente-sonda.log

{{quiz:c3-incident-1}}

# Fracasso e discordância

- Fracasso bom é um erro meu, real e com consequência, assumido em 1ª pessoa sem culpar ninguém, e termina num mecanismo, não em "aprendi a ter mais cuidado". Falso defeito ("sou perfeccionista") é sinal vermelho.
- Na ordem que o entrevistador quer ouvir: estancar primeiro (rollback seguro), confirmar, depois investigar; consertar o dano (reemitir) e escrever o postmortem sem culpados.
- Disagree and commit: discordo com dados enquanto a decisão está aberta; tomada, executo como se fosse minha, meço o risco e deixo no ADR (Architecture Decision Record, Registro de Decisão de Arquitetura) quando revisitar. A história não termina em "eu estava certo".
- Feedback difícil a um par: cedo, em particular, sobre um comportamento concreto, com uma pergunta aberta antes de concluir. Ir ao gestor primeiro é a armadilha.

## ideia.md

```md
# Três roteiros que eles esperam
**Fracasso**: meu erro, assumido, com consequência.
Termina num mecanismo que impede o próximo.
**Disagree and commit**: dados enquanto está aberto.
Decidido: executo como minha e escrevo quando revisitar.
**Feedback a um par**: cedo, em particular, concreto, pergunte antes.
```

```notes
3 = "Canário de 5% e teste de contrato contra o sandbox de cada banco: o checklist decide, não a minha confiança."
6 = "Muitas vezes a causa é sobrecarga ou processo."
```

```panel
kind = "table"
caption = "STAR + L (Learning): em fracasso, o aprendizado é o ponto."
header = ["Pergunta", "Ele quer", "Armadilha"]
rows = [
  ["Fracasso", "Erro seu, mecanismo", "Falso defeito, culpar outros"],
  ["Discordância", "Dados, depois executar", "Insistir, ou se calar"],
  ["Feedback a um par", "Particular, concreto, pergunta aberta", "Gestor primeiro"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## incidente-commit.log

{{quiz:c4-incident-1}}

# Mais fundo: dizer não, decidir sem certeza e "por que aqui?"

- O sênior diz não ao prazo ou ao custo, nunca ao problema do cliente, e leva alternativas com estimativa ("isto em 3 semanas, aquilo em 2 meses"). O risco vai na língua de produto: confiança, data, suporte.
- Separo decisões reversíveis (flag, fila de retry: rápido, sozinho) das irreversíveis ou que não são minhas (trocar de fornecedor, contrato: levo a quem decide), e em paralelo reduzo a incerteza com evidência. A Amazon chama isso de Bias for Action.
- "Why here, why now?" liga a minha experiência ao problema daquele time e fala do que busco, não do que fujo, sem criticar o emprego atual.
- A Amazon publica 16 Leadership Principles e pode pôr um Bar Raiser de outro time no loop; outras empresas têm rubricas menos públicas.

## incidente-sexta.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# Dizer não sem dizer não ao cliente
Não ao prazo. Não ao problema.
Duas opções, cada uma com estimativa.
Nomeie o que se perde e a mitigação, em língua de produto.
Sinal de sucesso: a pessoa reusa seu argumento com o chefe dela.
```

```notes
3 = "O pedido era saldo em tempo real em 3 semanas. Opção: cache de 30 s, com refresh forçado após a própria transação do usuário."
4 = "Pergunta seguinte: \"e se tivesse dito sim?\". Conte o risco como confiança do cliente, data de lançamento ou suporte, não em jargão técnico."
```

```panel
kind = "list"
title = "Por que aqui, por que agora"
caption = "A Amazon avalia pelos Leadership Principles; leia os valores da empresa e escolha histórias que conversem com eles."
items = [
  "Ligue sua experiência ao problema deles",
  "O escopo e a cultura que você busca",
  "O que você busca, não do que foge",
]
```
