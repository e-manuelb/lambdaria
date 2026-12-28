+++
title = "Inglês técnico para entrevistas"
npc = "Fiona MacLeod"
hello = [
  "Segundo andar, sala de idiomas! Não se preocupe com o sotaque. O meu é escocês.",
  "O que me preocupa é o silêncio, e palavras que dizem o contrário.",
]
after = "Ótimo. Claro vale mais que perfeito, sempre."

[techniques.think-out-loud]
name = "Pensar em voz alta"
desc = "Anuncie o próximo passo com uma frase pronta em vez de calar."

[techniques.check-false-friends]
name = "Conferir o falso cognato"
desc = "Diga \"currently\", \"sometimes\", \"plan to\", e não \"actually\", \"eventually\", \"pretend\"."

[techniques.ask-to-rephrase]
name = "Pedir para reformular"
desc = "\"Could you rephrase that?\" custa segundos; responder errado custa a etapa."
+++

# Preencha o silêncio com placas (pensar em voz alta)

- O entrevistador só avalia o que ouve: silêncio parece que você está perdido.
- Tenho uma frase pronta por etapa: esclarecer, propor, trade-off, pedir um minuto, admitir que não sei, pedir dica, encerrar.
- Quando não sei, marco o palpite como palpite e digo como descobriria; nunca invento com segurança.
- Antes de codar anuncio o roteiro: primeiro premissas, depois força bruta e gargalo, então codar e testar.

## ideia.md

```md
# Seja o GPS, não o silêncio
O GPS (Global Positioning System, Sistema de Posicionamento Global) anuncia cada curva e diz "recalculando" em voz alta.
O entrevistador só avalia o que ouve.
Uma frase por etapa, dita em voz alta muitas vezes.
Muletas (basically, like, you know) → uma pausa curta ou uma placa: "So the next step is…"
Não sabe? "I'm not sure, but my best guess is… because…"
```

```notes
4 = "Dois deslizes comuns nessas frases: adjetivo em inglês não vai para o plural (\"expensives\"), e é \"depend on\", não \"depend of\"."
5 = "Muletas equivalem a \"tipo\" e \"né\": um pouco soa fluente, demais distrai."
```

```panel
kind = "table"
title = "Uma frase por etapa"
caption = "O modo Treinar da página treina as outras."
header = ["Stage", "Say"]
rows = [
  ["Clarify", "Just to make sure I understand: … right?"],
  ["Propose", "Let me start with a brute-force approach, and then we can optimize."],
  ["Trade-off", "The trade-off here is memory for speed."],
  ["Need a minute", "Let me think out loud for a second."],
  ["Don't know", "I haven't worked with that directly, but here's how I'd reason about it."],
  ["Stuck", "I'm a bit stuck on X. Could you give me a hint?"],
  ["Wrap up", "To summarize: O(n) time, O(n) extra space. Anything you'd like me to go deeper on?"],
]
```

## incidente-silencio.txt

{{quiz:c1-incident-1}}

## armadilha.txt

{{quiz:c1-trap-1}}

# Falsos cognatos invertem o sentido

- Um erro de gramática o entrevistador ignora; um falso cognato ele entende ao pé da letra.
- "Actually" corrige alguém; para "atualmente" digo "currently".
- "Eventually" é "no fim", como em eventual consistency; para frequência digo "sometimes" ou "occasionally".
- Pretend é fingir: digo "plan to". Incontáveis não levam -s: feedback, information, software.

## ideia.md

```md
# A porta "PUSH" que você puxa
Um erro de gramática é ignorado; um falso cognato é entendido ao pé da letra.
actually = de fato (currently = "atualmente")
eventually = no fim (sometimes / occasionally = "às vezes")
Brasileirismos não reprovam, mas se acumulam: "make a question", "depends of", "feedbacks".
```

```notes
4 = "Em system design \"eventual consistency\" é vocabulário central, então este erro custa mais justamente ali."
```

```panel
kind = "table"
title = "Disse → entendido → diga"
header = ["Said", "Heard", "Say instead"]
rows = [
  ["actually", "uma correção", "currently"],
  ["pretend", "fingir", "plan to"],
  ["realize", "perceber", "deliver, carry out"],
  ["assist", "ajudar", "attend"],
  ["sensible", "sensato", "sensitive (data)"],
  ["doubt", "desconfiança", "question"],
  ["discussion", "conversa neutra; briga é \"argument\"", "discussion"],
  ["push back", "contestar; \"push the release back\" = adiar", "push back"],
]
```

## incidente-eventually.txt

{{quiz:c2-incident-1}}

## armadilha.java

{{quiz:c2-trap-1}}

# Diga de um jeito que reconheçam (pronúncia, código e números)

- Sotaque não reprova; palavra técnica que o outro não reconhece, sim: cache é "késh", queue soa como a letra Q, schema é "SKÍ-mã".
- Leio código pela intenção, não símbolo a símbolo: nums[i] é "nums of i", map.get(x) é "map dot get of x".
- O(n log n) é "O of n log n", O(1) é "constant time"; 1.5 TB é "one point five terabytes", nunca "comma".

## ideia.md

```md
# Pedir "pingado" em Lisboa
Sotaque tudo bem. Uma palavra que não reconhecem custa meio segundo, e isso se soma.
Leia código pela intenção, não pelo símbolo.
Números: PONTO decimal, p99 é "p ninety-nine", 10k RPS (Requests Per Second, Requisições por Segundo) é "ten K R-P-S".
```

```panel
kind = "table"
title = "Soa como"
caption = "SQL (Structured Query Language, Linguagem de Consulta Estruturada). Confira no Cambridge Dictionary ou no YouGlish qualquer termo que você só conhece escrito."
header = ["Term", "Sounds like", "Common mistake"]
rows = [
  ["cache", "késh", "\"cachê\""],
  ["queue", "kiú", "\"kuê\""],
  ["schema", "SKÍ-mã", "\"xema\""],
  ["suite", "suít", "\"suíte\""],
  ["Nginx", "engine x", "\"enginks\""],
  ["SQL", "és-kiú-él, ou \"sequel\"", "\"esse-quê-éle\""],
  ["PostgreSQL", "post-gres-kiú-él", "\"postgre-es-que-éle\""],
  ["throughput", "THRÚ-put", "\"trôu-put\""],
  ["integer", "ÍN-ti-djer", "\"in-TÉ-guer\""],
  ["deprecate", "DÉ-pre-queit", "\"de-pre-CA-te\""],
]
```

## TwoSum.java

```java
import java.util.*;

public class TwoSum {
    static int[] twoSum(int[] nums, int target) {
        Map<Integer, Integer> map = new HashMap<>();
        for (int i = 0; i < nums.length; i++) {
            if (map.containsKey(target - nums[i]))
                return new int[] {
                    map.get(target - nums[i]), i };
            map.put(nums[i], i);
        }
        return new int[0];
    }

    public static void main(String[] args) {
        System.out.println(Arrays.toString(
            twoSum(new int[] {2, 7, 11, 15}, 9)));
    }
}
```

```output
[0, 1]
```

```notes
6 = "Leia: \"for i from zero to nums dot length\"."
7 = "Leia: \"if map dot containsKey, open paren, target minus nums of i, close paren\"."
10 = "Leia: \"otherwise, map dot put, nums of i, i\"."
```

```typescript name=soma-dois-falada.ts
function somaDois(nums: number[], alvo: number): number[] {
  const vistos = new Map<number, number>();
  for (let i = 0; i < nums.length; i++) {
    const j = vistos.get(alvo - nums[i]);
    if (j !== undefined) return [j, i];
    vistos.set(nums[i], i);
  }
  return [];
}

console.log(somaDois([2, 7, 11, 15], 9));
```

```output
[ 0, 1 ]
```

```notes
3 = "Leia: \"for i from zero to nums dot length\"."
4 = "Leia: \"j equals vistos dot get of alvo minus nums of i\"."
6 = "Leia: \"otherwise, vistos dot set, nums of i, i\"."
```

```python name=soma_dois.py
def soma_dois(nums, alvo):
    vistos = {}
    for i, x in enumerate(nums):
        if alvo - x in vistos:
            return [vistos[alvo - x], i]
        vistos[x] = i
    return []


print(soma_dois([2, 7, 11, 15], 9))
```

```output
[0, 1]
```

```notes
3 = "Diga: \"for i and x in enumerate nums\"."
4 = "Diga: \"if alvo minus x is in vistos\"."
6 = "Diga: \"otherwise, vistos of x equals i\"."
```

```go name=soma_dois_falada.go
package main

import "fmt"

func somaDois(nums []int, alvo int) []int {
	m := map[int]int{}
	for i := 0; i < len(nums); i++ {
		if j, ok := m[alvo-nums[i]]; ok {
			return []int{j, i}
		}
		m[nums[i]] = i
	}
	return nil
}

func main() {
	fmt.Println(somaDois([]int{2, 7, 11, 15}, 9))
}
```

```output
[0 1]
```

```notes
7 = "Leia: \"for i from zero to len of nums\"."
8 = "Leia: \"if j and ok come from m at alvo minus nums at i, and ok is true\"."
11 = "Leia: \"otherwise, m at nums at i equals i\"."
```

```kotlin name=soma_dois_falada.kt
fun somaDois(nums: IntArray, alvo: Int): IntArray {
    val mapa = mutableMapOf<Int, Int>()
    for (i in nums.indices) {
        if (alvo - nums[i] in mapa)
            return intArrayOf(
                mapa.getValue(alvo - nums[i]), i)
        mapa[nums[i]] = i
    }
    return intArrayOf()
}

fun main() {
    println(somaDois(intArrayOf(2, 7, 11, 15), 9).contentToString())
}
```

```output
[0, 1]
```

```notes
3 = "Diga: \"for i in nums dot indices\"."
4 = "Diga: \"if alvo minus nums of i is in mapa\"."
7 = "Diga: \"otherwise, mapa at nums of i equals i\"."
```

```cpp name=soma_dois_falada.cpp
#include <print>
#include <unordered_map>
#include <vector>

std::vector<int> dois_somam(const std::vector<int>& nums, int alvo) {
    std::unordered_map<int, int> mapa;
    for (int i = 0; i < std::ssize(nums); ++i) {
        if (mapa.contains(alvo - nums[i])) {
            return {mapa.at(alvo - nums[i]), i};
        }
        mapa[nums[i]] = i;
    }
    return {};
}

int main() { std::println("{}", dois_somam({2, 7, 11, 15}, 9)); }
```

```output
[0, 1]
```

```notes
7 = "Leia: \"for i from zero to the size of nums\"."
8 = "Leia: \"if mapa dot contains, open paren, alvo minus nums of i, close paren\"."
11 = "Leia: \"otherwise, mapa of nums of i equals i\"."
```

```panel
kind = "table"
title = "Símbolo → leitura"
header = ["Symbol", "Said"]
rows = [
  [".", "dot"],
  ["( )", "open / close paren"],
  ["[ ]", "square brackets"],
  ["{ }", "curly braces"],
  ["==", "equals equals"],
  ["!=", "not equals, or bang equals"],
  ["->", "arrow"],
  [";", "semicolon"],
]
```

```panel
kind = "text"
title = "Complexidade, em voz alta"
lines = [
  "\"O of n time, O of n extra space for the hash map.\"",
]
```

## incidente-tela.txt

{{quiz:c3-incident-1}}

# Confirme, depois discorde (ouvir, discordar, mudar de ideia)

- Se não peguei a pergunta, peço: "Sorry, could you rephrase that?" Custa segundos; responder a pergunta errada custa a etapa.
- Confirmo palavras carregadas: "When you say consistent, do you mean strongly consistent?"
- Para discordar, concordo com a parte certa, nomeio uma preocupação e faço a pergunta que decide.
- Quando chega um dado novo, mudar de ideia conta a favor se eu disser por quê: "That changes things. Given that, I'd…"

## ideia.md

```md
Não pegou? "Sorry, could you rephrase that? I want to make sure I got it right."
Confirme palavras carregadas: consistent, real-time, scale.
Concordar com tudo conta contra você; "No, that's wrong" soa agressivo.
O caminho do meio: concorde com a parte certa, nomeie a preocupação, faça a pergunta que decide.
Dado novo? Mude de ideia e diga por quê.
```

```notes
1 = "Na página, o sotaque escocês fez o candidato responder outra pergunta."
2 = "Para quem não é técnico, diga o que o usuário vê e o que ganha em troca."
```

```panel
kind = "flow"
title = "Discordar com jeito"
steps = [
  "That could work at today's volume",
  ["One concern I have is…", "ou \"I'd lean towards…\" / \"Have we considered…?\""],
  ["Could I check one thing first: …?", "a pergunta que decide"],
  ["That changes things. Given that, I'd…", "quando o dado novo chega"],
]
```

## incidente-postgres.txt

{{quiz:c4-incident-1}}

## armadilha.txt

{{quiz:c4-trap-1}}

# Mais fundo: abrir, fechar e negociar

- "Tell me about yourself" é um pitch de 60 a 90 segundos: quem sou, um feito com número, o que procuro; nunca o currículo em ordem.
- "Any questions for us?" também é avaliado: levo três, sobre a semana, como decidem e como é o sucesso em seis meses.
- Na ligação da oferta: agradeço, dou um número justificado por nível e mercado e pergunto pela flexibilidade; nunca digo OK na hora nem blefo oferta concorrente.

## ideia.md

```md
Pitch = papel + anos + domínio + stack, um feito com número, o que você quer a seguir.
Escreva, corte, ensaie em voz alta até não precisar ler.
Três perguntas prontas: a semana, as decisões, os seis primeiros meses.
Oferta: agradecer → número com motivo → uma pergunta, não uma exigência.
```

```panel
kind = "list"
title = "O pitch modelo da página, em 3 partes"
items = [
  "Quem: 5 anos, pagamentos, linguagem e framework principais",
  "Feito: alguns milhões de transações por dia, liderou a emissão de boletos para fora do monolito",
  "Próximo passo: um papel sênior com escopo maior entre times",
]
```

## armadilha.txt

{{quiz:c5-trap-1}}

## incidente-oferta.txt

{{quiz:c5-incident-1}}
