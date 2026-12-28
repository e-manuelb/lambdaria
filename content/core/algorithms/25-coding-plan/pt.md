+++
title = "Plano de prática"
npc = "Cronometrista Hiroshi"
hello = [
  "Ninguém corre meia maratona lendo sobre corrida no sofá.",
  "Aqui tem quadro de katas, cronômetro e caderno. Volume moderado, todo dia.",
]
after = "Kata que você não refaz em dez dias não é seu. Volta para o quadro."

[techniques.review-at-3-and-10]
name = "Refazer em 3 e 10 dias"
desc = "Todo problema resolvido volta do zero, com cronômetro, 3 e 10 dias depois; não saiu, volta para a fila."

[techniques.time-limit-then-help]
name = "Tempo-limite, depois \"com ajuda\""
desc = "Passou de 15, 25 ou 40 minutos: leia a solução, reescreva do zero sem olhar e marque como resolvido com ajuda."

[techniques.due-before-new]
name = "Revisão vencida antes de nova"
desc = "Revisões vencidas vêm antes de problema novo; semana que não fechou atrasa o plano, não dobra a seguinte."
+++

# Um problema, um cronômetro

- Treino com tempo-limite: 15 minutos no fácil, 25 no médio, 40 no difícil. São números de treino.
- Sem ideia em ~10 minutos, leio só a categoria ou uma dica, nunca a solução.
- No limite, leio, entendo, fecho e reescrevo do zero. Marco "com ajuda", não "resolvido".
- Fecho com a complexidade, um caso de borda e o truque numa linha.

## ideia.md

```md
# O laço de um problema
- Antes: repito o enunciado em inglês, em voz alta, com as perguntas e um exemplo pequeno.
- Em 5 a 8 min: a força bruta numa frase, depois o padrão.
- ~10 min sem ideia: leio só a categoria ou uma dica.
- No limite: leio a solução, entendo, fecho e reescrevo sem olhar. Marco **com ajuda**.
- Depois: complexidade, borda e o truque numa linha, ex.: "prefixo − k no mapa, {0: 1}".
```

```notes
1 = "Os tempos são heurística de treino. Confira o formato da sua vaga com o recrutador."
5 = "Regra de plantão: travou no prazo, escala. Não some 2 h calado."
```

```panel
kind = "flow"
title = "Um médio de 25 min"
steps = [
  "0–3",
  "3–8",
  "8–20",
  "20–25",
]
```

## incidente-caderno.log

{{quiz:c1-incident-1}}

# Refazer do zero em 3 e 10 dias

- Reler dá sensação de domínio. Refazer do zero depois de esquecer um pouco é o que fixa.
- Todo problema volta em 3 dias e de novo em 10, com cronômetro e sem olhar a anotação.
- Não saiu: marco revisar, vence hoje e o ciclo recomeça.
- Revisão vencida vem antes de problema novo.

## ideia.md

```md
# Recuperar não é reler
- Reler a solução engana: parece familiar, mas você não a produziu.
- Refaço do zero em 3 dias e de novo em 10, sem olhar a anotação.
- Saiu limpo nas duas vezes? O padrão é meu.
- Não saiu: marco **revisar**. Vence hoje, e o ciclo recomeça.
- Revisão vencida vem antes de problema novo.
```

```notes
3 = "3 e 10 são heurística. A base é que revisão espaçada retém mais que estudo concentrado."
4 = "As revisões chegam misturadas de semanas anteriores. É ali que você treina reconhecer o padrão sem saber o tema, como na entrevista."
```

```panel
kind = "flow"
title = "O ciclo de um problema"
caption = "Ramo: não saiu, marco revisar, vence hoje. Refez? Recomeça do zero, a partir do dia em que refez."
steps = [
  "resolvi",
  "refiz",
  "refiz",
  "padrão consolidado",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# O plano cabe na semana

- Cada novo gera duas revisões: em regime, 9 novos viram 27 sessões na semana.
- Com ~40 min por novo e ~15 por revisão, o núcleo de 78 em 10 semanas pede ~10 h por semana.
- Semana que não fechou atrasa o plano em uma semana. Não dobro a seguinte.

## ideia.md

```md
# A conta da semana
- Em regime, a partir da 3ª semana, as revisões de 10 dias já chegam.
- A semana tem os novos mais o dobro em revisões: 9 novos viram 27 sessões.
- ~40 min por novo e ~15 por revisão dão ~10 h: 1 h 30 nos dias úteis e ~3 h no fim de semana.
- Semana que não fechou atrasa o plano. Não dobro a seguinte. A última semana é só revisão.
```

```panel
kind = "table"
title = "Os 3 planos"
caption = "Estimativas de treino, não medições."
header = ["Plano", "Problemas", "Semanas", "Por semana", "Horas"]
rows = [
  ["Núcleo", "78", "9 + 1", "~9 novos, ~18 rev.", "~10 h"],
  ["Completo", "122", "14 + 1", "~9 novos, ~18 rev.", "~10 h"],
  ["Leve", "78", "14 + 1", "~6 novos, ~12 rev.", "~7 h"],
]
```

## Plano.java

```java
import java.util.Locale;

public class Plano {
    static final int MIN_NOVO = 40;    // estimativa
    static final int MIN_REVISAO = 15; // estimativa

    static void plano(String nome, int problemas,
                      int semanas) {
        int novos = (problemas + semanas - 1)
            / semanas;                 // por semana
        int revisoes = novos * 2;      // 3 e 10 dias
        int min = novos * MIN_NOVO
            + revisoes * MIN_REVISAO;
        System.out.printf(Locale.forLanguageTag("pt-BR"),
            "%-9s %d novos + %d rev"
            + " = %.1f h/semana%n", nome, novos,
            revisoes, min / 60.0);
    }

    public static void main(String[] args) {
        // semanas de problemas novos (+1 de revisão)
        plano("núcleo", 78, 9);
        plano("completo", 122, 14);
        plano("leve", 78, 14);
        int dia = 0; // resolveu hoje
        System.out.println("revisões nos dias "
            + (dia + 3) + " e " + (dia + 10));
    }
}
```

```output
núcleo    9 novos + 18 rev = 10,5 h/semana
completo  9 novos + 18 rev = 10,5 h/semana
leve      6 novos + 12 rev = 7,0 h/semana
revisões nos dias 3 e 10
```

```notes
9 = "Arredonda para cima: 78 em 9 semanas dá 9 por semana, não 8."
11 = "Uma revisão em 3 dias e outra em 10."
```

```python name=plano.py
from math import ceil

MIN_NOVO = 40     # estimativa
MIN_REVISAO = 15  # estimativa


def plano(nome, problemas, semanas):
    novos = ceil(problemas / semanas)  # por semana
    revisoes = novos * 2               # 3 e 10 dias
    minutos = novos * MIN_NOVO + revisoes * MIN_REVISAO
    horas = f"{minutos / 60:.1f}".replace(".", ",")
    print(f"{nome:<9} {novos} novos + {revisoes} rev"
          f" = {horas} h/semana")


# semanas de problemas novos (+1 de revisão)
plano("núcleo", 78, 9)
plano("completo", 122, 14)
plano("leve", 78, 14)
dia = 0  # resolveu hoje
print(f"revisões nos dias {dia + 3} e {dia + 10}")
```

```output
núcleo    9 novos + 18 rev = 10,5 h/semana
completo  9 novos + 18 rev = 10,5 h/semana
leve      6 novos + 12 rev = 7,0 h/semana
revisões nos dias 3 e 10
```

```notes
8 = "Arredonda para cima: 78 em 9 semanas dá 9 por semana, não 8."
9 = "Uma revisão em 3 dias e outra em 10."
```

```go name=plano.go
package main

import "fmt"

const (
	minNovo    = 40 // estimativa
	minRevisao = 15 // estimativa
)

func plano(nome string, problemas, semanas int) {
	novos := (problemas + semanas - 1) / semanas // por semana
	revisoes := novos * 2                        // 3 e 10 dias
	minutos := novos*minNovo + revisoes*minRevisao
	fmt.Printf("%-9s %d novos + %d rev = %.1f h/sem\n",
		nome, novos, revisoes, float64(minutos)/60)
}

func main() {
	// semanas de novos (+1 de revisao)
	plano("nucleo", 78, 9)
	plano("completo", 122, 14)
	plano("leve", 78, 14)
	dia := 0 // resolvido hoje
	fmt.Println("revisoes nos dias", dia+3, "e", dia+10)
}
```

```output
nucleo    9 novos + 18 rev = 10.5 h/sem
completo  9 novos + 18 rev = 10.5 h/sem
leve      6 novos + 12 rev = 7.0 h/sem
revisoes nos dias 3 e 10
```

```notes
11 = "Arredonda para cima: 78 em 9 semanas dá 9 por semana, não 8."
12 = "Uma revisão aos 3 dias e outra aos 10."
```

```typescript name=plano.ts
const MIN_NOVO = 40; // estimativa
const MIN_REVISAO = 15; // estimativa

function plano(nome: string, problemas: number, semanas: number): void {
  const novos = Math.ceil(problemas / semanas); // por semana
  const revisoes = novos * 2; // 3 e 10 dias
  const minutos = novos * MIN_NOVO + revisoes * MIN_REVISAO;
  console.log(
    `${nome.padEnd(9)} ${novos} novos + ${revisoes} rev` +
    ` = ${(minutos / 60).toFixed(1)} h/semana`);
}

// semanas de problemas novos (+1 de revisao)
plano("nucleo", 78, 9);
plano("completo", 122, 14);
plano("leve", 78, 14);
const dia = 0; // resolvido hoje
console.log(`revisoes nos dias ${dia + 3} e ${dia + 10}`);
```

```output
nucleo    9 novos + 18 rev = 10.5 h/semana
completo  9 novos + 18 rev = 10.5 h/semana
leve      6 novos + 12 rev = 7.0 h/semana
revisoes nos dias 3 e 10
```

```notes
5 = "`Math.ceil` arredonda para cima: 78 em 9 semanas dá 9 por semana, não 8."
6 = "Uma revisão aos 3 dias e outra aos 10."
```

```kotlin name=plano.kt
import java.util.Locale
import kotlin.math.ceil

const val MIN_NOVO = 40    // estimativa
const val MIN_REVISAO = 15 // estimativa

fun plano(nome: String, problemas: Int, semanas: Int) {
    val novos = ceil(problemas / semanas.toDouble())
        .toInt()               // por semana
    val revisoes = novos * 2   // 3 e 10 dias
    val min = novos * MIN_NOVO + revisoes * MIN_REVISAO
    val linha = "%-9s %d novos + %d rev = %.1f h/semana"
    println(linha.format(Locale.forLanguageTag("pt-BR"),
        nome, novos, revisoes, min / 60.0))
}

fun main() {
    // semanas de problemas novos (+1 de revisão)
    plano("núcleo", 78, 9)
    plano("completo", 122, 14)
    plano("leve", 78, 14)
    val dia = 0 // resolveu hoje
    println("revisões nos dias ${dia + 3} e ${dia + 10}")
}
```

```output
núcleo    9 novos + 18 rev = 10,5 h/semana
completo  9 novos + 18 rev = 10,5 h/semana
leve      6 novos + 12 rev = 7,0 h/semana
revisões nos dias 3 e 10
```

```notes
8 = "`ceil` arredonda para cima: 78 em 9 semanas dá 9 por semana, não 8."
10 = "Uma revisão aos 3 dias e outra aos 10."
```

## incidente-semana.log

{{quiz:c3-incident-1}}

# Simulado e semanas finais

- Resolver e narrar em inglês são habilidades separadas. Gravo uma sessão por semana e corto silêncios.
- Da metade do plano em diante, um simulado por semana: dois problemas inéditos em 35 minutos.
- Nas semanas finais troco parte dos novos pela lista da empresa-alvo, para conhecer o estilo, não decorar.

## ideia.md

```md
# Falar também se treina
- Gravo uma sessão por semana. Ao ouvir, corto silêncios longos e "hmm".
- Da metade do plano em diante: um simulado por semana, dois problemas inéditos em 35 min, com alguém olhando. Nas duas últimas semanas, dois.
- O guia oficial da Meta descreve esse formato para o tech screen. Confirmo o da minha vaga com o recrutador.
- Nas semanas finais troco parte dos novos pela lista da empresa-alvo.
```

```notes
2 = "O entrevistador avalia o raciocínio que ouve. Pensar calado, mesmo no caminho certo, não aparece."
3 = "O problema da entrevista raramente vem idêntico ao da lista."
5 = "Problema premium? Treine o padrão no gratuito equivalente, ex.: Car Pooling no lugar de Meeting Rooms II."
```

```panel
kind = "flow"
title = "Simulado de 35 min"
steps = [
  "0–16",
  "16–18",
  "18–33",
  "33–35",
]
```

## incidente-mock.txt

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Problema que já vi: digo logo e ofereço explicar o raciocínio ou trocar.
- Cinco minutos e código incompleto: descrevo o que falta, testo a função principal e digo a complexidade.
- Em dois problemas: poucas perguntas, ótima direto se reconheço, e ~15 minutos para o segundo.

## ideia.md

```md
# A hora H
- Já vi o problema: digo logo, com naturalidade. Fingir transparece, porque chego rápido demais na ótima.
- Cinco minutos e código incompleto: uma frase sobre o que falta, teste da função principal, complexidade.
- Dois problemas: 1 ou 2 perguntas, ótima direto se a reconheço, peço para codar e guardo ~15 min.
- Sei onde meu código quebra: "abba" e string vazia na janela, intervalos que se encostam.
```

```notes
3 = "Lógica central testada vale mais que um helper escrito às pressas."
5 = "Encostar (9 às 10 e 10 às 11) é a borda a perguntar. Costuma valer como compatível, comparando início ≥ fim anterior, mas confirme e diga a suposição."
```

```panel
kind = "table"
title = "Situação e frase"
header = ["Situação", "Frase em inglês"]
rows = [
  ["Já vi o problema", "Yes, I've practiced something very similar... happy to walk through my reasoning anyway, or take a different problem."],
  ["Silêncio longo", "Let me think out loud. The brute force is quadratic; I'm trying to see if a hash map removes the inner loop."],
  ["Faltam 5 min", "I'll describe what remains... then test the main function on the example and state the complexity."],
]
```

## rodada-dupla.txt

{{quiz:c5-incident-1}}
