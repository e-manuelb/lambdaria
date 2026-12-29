+++
title = "Como um LLM funciona, para quem faz backend"
npc = "Calibrador Augusto Lote"
hello = [
  "Eu afino a máquina que vira texto em números e números de volta em texto.",
  "Ela cobra por pedaço e espera um pedaço de cada vez. Entenda os pedaços e a conta faz sentido.",
]
after = "Agora você conta em tokens, limita a resposta e mantém o começo do prompt parado."

[techniques.count-in-tokens]
name = "Contar em tokens"
desc = "Dimensione prompts, respostas e orçamentos com o tokenizador do próprio modelo, porque limite e preço contam tokens, não palavras."

[techniques.cap-the-reply]
name = "Limitar a resposta"
desc = "Defina um tamanho máximo de resposta e use streaming: cada token da resposta é mais um passo sequencial de espera e mais uma cobrança."

[techniques.stable-prefix-first]
name = "Começo estável primeiro"
desc = "Instruções e exemplos vão no começo do prompt e o que muda vai por último, para o cache de prefixo conseguir casar."
+++

# O texto vira tokens

- O modelo lê ids de tokens, não palavras. Texto raro se parte em muitos pedaços pequenos.
- Cada id escolhe uma linha de embedding, e cada modelo tem a sua lista. Limites e preços contam tokens.

## idea.md

```md
# O texto vira tokens
- Um **tokenizador** corta o texto em **tokens**, pedaços de uma lista fixa. Cada um tem um id inteiro.
- Palavras comuns são um token só. Palavras raras, nomes e códigos se partem em pedaços menores.
- O **BPE** (byte-pair encoding) monta a lista: parte de caracteres e cola o par vizinho mais frequente, de novo e de novo.
- Dentro do modelo, um id escolhe uma linha de uma tabela, o seu **embedding**.
- Outro modelo tem outra lista, então os ids não passam de um modelo para outro.
- Janela, preço e latência são em tokens. Uma regra de bolso estima; o tokenizador conta.
```

```notes
3 = "Outros idiomas, código e stack traces costumam gastar mais tokens por palavra que prosa em inglês. Meça os seus dados."
```


## Tokens.java

```java
import java.util.*;

public class Tokens {
    static List<String> chars(String word) {
        var out = new ArrayList<String>();
        for (char c : word.toCharArray()) out.add("" + c);
        return out;
    }

    // cola todo par vizinho (a, b) em um pedaco so
    static void merge(List<String> w, String a, String b) {
        for (int i = 0; i + 1 < w.size(); i++) {
            if (w.get(i).equals(a) && w.get(i + 1).equals(b)) {
                w.set(i, a + b);
                w.remove(i + 1);
            }
        }
    }

    public static void main(String[] args) {
        // texto de treino: palavra -> quantas vezes aparece
        var corpus = new LinkedHashMap<String, Integer>();
        corpus.put("order", 5);
        corpus.put("orders", 4);
        corpus.put("ordered", 3);
        corpus.put("reorder", 2);
        corpus.put("border", 1);

        var words = new LinkedHashMap<String, List<String>>();
        for (var w : corpus.keySet()) words.put(w, chars(w));

        var rules = new ArrayList<String[]>();
        for (int round = 1; round <= 6; round++) {
            // conta cada par vizinho, pesado pela frequencia da palavra
            var pairs = new TreeMap<String, Integer>();
            for (var e : words.entrySet()) {
                var p = e.getValue();
                for (int i = 0; i + 1 < p.size(); i++)
                    pairs.merge(p.get(i) + " " + p.get(i + 1),
                        corpus.get(e.getKey()), Integer::sum);
            }
            String best = null;
            for (var e : pairs.entrySet())
                if (best == null || e.getValue() > pairs.get(best))
                    best = e.getKey();
            var ab = best.split(" ");
            rules.add(ab);
            for (var p : words.values()) merge(p, ab[0], ab[1]);
            System.out.println("regra " + round + ": "
                + ab[0] + " + " + ab[1] + " -> " + ab[0] + ab[1]
                + " (" + pairs.get(best) + "x)");
        }

        // as mesmas regras, na mesma ordem, em palavras novas
        for (var w : new String[]{"ordering", "reordered", "xqzv"}) {
            var p = chars(w);
            for (var r : rules) merge(p, r[0], r[1]);
            System.out.println(w + ": " + p.size()
                + " tokens " + p);
        }
    }
}
```

```output
regra 1: d + e -> de (15x)
regra 2: de + r -> der (15x)
regra 3: o + r -> or (15x)
regra 4: or + der -> order (15x)
regra 5: order + s -> orders (4x)
regra 6: e + d -> ed (3x)
ordering: 4 tokens [order, i, n, g]
reordered: 4 tokens [r, e, order, ed]
xqzv: 4 tokens [x, q, z, v]
```

```notes
55 = "Uma palavra nova cai em pedaços conhecidos, e uma string aleatória em caracteres soltos."
```

```python name=tokens.py
# cola todo par vizinho (a, b) em um pedaco so
def juntar(palavra: list[str], a: str, b: str) -> None:
    i = 0
    while i + 1 < len(palavra):
        if (palavra[i], palavra[i + 1]) == (a, b):
            palavra[i:i + 2] = [a + b]
        i += 1


# texto de treino: palavra -> quantas vezes aparece
corpus = {"order": 5, "orders": 4, "ordered": 3, "reorder": 2, "border": 1}
palavras = {p: list(p) for p in corpus}

regras = []
for numero in range(1, 7):
    # conta cada par vizinho, pesado pela frequencia da palavra
    pares: dict[tuple[str, str], int] = {}
    for palavra, pedacos in palavras.items():
        for par in zip(pedacos, pedacos[1:]):
            pares[par] = pares.get(par, 0) + corpus[palavra]
    # ordena antes: max fica com o primeiro de um empate
    a, b = melhor = max(sorted(pares), key=pares.get)
    regras.append(melhor)
    for pedacos in palavras.values():
        juntar(pedacos, a, b)
    print(f"regra {numero}: {a} + {b} -> {a + b} ({pares[melhor]}x)")

# as mesmas regras, na mesma ordem, em palavras novas
for palavra in ("ordering", "reordered", "xqzv"):
    pedacos = list(palavra)
    for a, b in regras:
        juntar(pedacos, a, b)
    print(f"{palavra}: {len(pedacos)} tokens {pedacos}")
```

```output
regra 1: d + e -> de (15x)
regra 2: de + r -> der (15x)
regra 3: o + r -> or (15x)
regra 4: or + der -> order (15x)
regra 5: order + s -> orders (4x)
regra 6: e + d -> ed (3x)
ordering: 4 tokens ['order', 'i', 'n', 'g']
reordered: 4 tokens ['r', 'e', 'order', 'ed']
xqzv: 4 tokens ['x', 'q', 'z', 'v']
```

```notes
29 = "Uma palavra nova cai em pedaços conhecidos, e uma string aleatória em caracteres soltos."
```

```go name=tokens.go
package main

import (
	"fmt"
	"maps"
	"slices"
	"strings"
)

// cola todo par vizinho (a, b) em um pedaço só
func juntar(pedacos []string, a, b string) []string {
	for i := 0; i+1 < len(pedacos); i++ {
		if pedacos[i] == a && pedacos[i+1] == b {
			pedacos = slices.Replace(pedacos, i, i+2, a+b)
		}
	}
	return pedacos
}

type palavra struct {
	vezes   int
	pedacos []string
}

func main() {
	// texto de treino: cada palavra e quantas vezes aparece
	corpus := map[string]int{
		"order": 5, "orders": 4, "ordered": 3, "reorder": 2, "border": 1,
	}
	var palavras []palavra
	for _, texto := range slices.Sorted(maps.Keys(corpus)) {
		palavras = append(palavras,
			palavra{corpus[texto], strings.Split(texto, "")})
	}

	var regras [][2]string
	for rodada := range 6 {
		// conta cada par vizinho, pesado pela frequência da palavra
		pares := map[[2]string]int{}
		for _, p := range palavras {
			for i := range len(p.pedacos) - 1 {
				pares[[2]string{p.pedacos[i], p.pedacos[i+1]}] += p.vezes
			}
		}
		// ordena antes: map não tem ordem, e empate pede um vencedor
		porTexto := func(x, y [2]string) int {
			return slices.Compare(x[:], y[:])
		}
		chaves := slices.SortedFunc(maps.Keys(pares), porTexto)
		melhor := chaves[0]
		for _, c := range chaves {
			if pares[c] > pares[melhor] {
				melhor = c
			}
		}
		regras = append(regras, melhor)
		a, b := melhor[0], melhor[1]
		for i := range palavras {
			palavras[i].pedacos = juntar(palavras[i].pedacos, a, b)
		}
		fmt.Printf("regra %d: %s + %s -> %s (%dx)\n",
			rodada+1, a, b, a+b, pares[melhor])
	}

	// as mesmas regras, na mesma ordem, em palavras novas
	for _, texto := range []string{"ordering", "reordered", "xqzv"} {
		pedacos := strings.Split(texto, "")
		for _, r := range regras {
			pedacos = juntar(pedacos, r[0], r[1])
		}
		fmt.Printf("%s: %d tokens %v\n", texto, len(pedacos), pedacos)
	}
}
```

```output
regra 1: d + e -> de (15x)
regra 2: de + r -> der (15x)
regra 3: o + r -> or (15x)
regra 4: or + der -> order (15x)
regra 5: order + s -> orders (4x)
regra 6: e + d -> ed (3x)
ordering: 4 tokens [order i n g]
reordered: 4 tokens [r e order ed]
xqzv: 4 tokens [x q z v]
```

```notes
65 = "Uma palavra nova cai em pedaços conhecidos, e uma string aleatória em caracteres soltos."
```

```typescript name=tokens.ts
// cola todo par vizinho (a, b) em um pedaço só
function juntar(pedacos: string[], a: string, b: string): void {
  for (let i = 0; i + 1 < pedacos.length; i++) {
    if (pedacos[i] === a && pedacos[i + 1] === b) {
      pedacos.splice(i, 2, a + b);
    }
  }
}

// texto de treino: cada palavra e quantas vezes aparece
const corpus = new Map([
  ["order", 5], ["orders", 4], ["ordered", 3],
  ["reorder", 2], ["border", 1],
]);
const palavras = [...corpus].map(([texto, vezes]) => ({
  vezes,
  pedacos: [...texto],
}));

const regras: [string, string][] = [];
for (let rodada = 1; rodada <= 6; rodada++) {
  // conta cada par vizinho, pesado pela frequência da palavra
  const pares = new Map<string, number>();
  for (const { vezes, pedacos } of palavras) {
    pedacos.slice(1).forEach((direita, i) => {
      const par = `${pedacos[i]} ${direita}`;
      pares.set(par, (pares.get(par) ?? 0) + vezes);
    });
  }
  // o Map guarda a ordem de inserção: o próprio par desempata
  const [[melhor, quantas]] = [...pares].toSorted(
    ([p, m], [q, n]) => n - m || (p < q ? -1 : 1),
  ) as [[string, number]];
  const [a, b] = melhor.split(" ") as [string, string];
  regras.push([a, b]);
  for (const { pedacos } of palavras) juntar(pedacos, a, b);
  console.log(`regra ${rodada}: ${a} + ${b} -> ${a + b} (${quantas}x)`);
}

// as mesmas regras, na mesma ordem, em palavras novas
for (const texto of ["ordering", "reordered", "xqzv"]) {
  const pedacos = [...texto];
  for (const [a, b] of regras) juntar(pedacos, a, b);
  console.log(`${texto}: ${pedacos.length} tokens`, pedacos);
}
```

```output
regra 1: d + e -> de (15x)
regra 2: de + r -> der (15x)
regra 3: o + r -> or (15x)
regra 4: or + der -> order (15x)
regra 5: order + s -> orders (4x)
regra 6: e + d -> ed (3x)
ordering: 4 tokens [ 'order', 'i', 'n', 'g' ]
reordered: 4 tokens [ 'r', 'e', 'order', 'ed' ]
xqzv: 4 tokens [ 'x', 'q', 'z', 'v' ]
```

```notes
40 = "Uma palavra nova cai em pedaços conhecidos, e uma string aleatória em caracteres soltos."
```

```kotlin name=tokens.kt
// cola todo par vizinho (a, b) em um pedaco so
fun juntar(pedacos: MutableList<String>, a: String, b: String) {
    var i = 0
    while (i + 1 < pedacos.size) {
        if (pedacos[i] == a && pedacos[i + 1] == b) {
            pedacos[i] = a + b
            pedacos.removeAt(i + 1)
        }
        i++
    }
}

fun main() {
    // texto de treino: palavra -> quantas vezes aparece
    val corpus = mapOf(
        "order" to 5, "orders" to 4, "ordered" to 3,
        "reorder" to 2, "border" to 1,
    )
    val palavras = corpus.keys.associateWith { palavra ->
        palavra.map { it.toString() }.toMutableList()
    }

    val regras = mutableListOf<Pair<String, String>>()
    for (rodada in 1..6) {
        // conta cada par vizinho, pesado pela frequencia da palavra
        val pares = mutableMapOf<Pair<String, String>, Int>()
        for ((palavra, pedacos) in palavras) {
            for (par in pedacos.zipWithNext()) {
                pares[par] = (pares[par] ?: 0) + corpus.getValue(palavra)
            }
        }
        // ordena antes: maxBy fica com o primeiro de um empate
        val (melhor, vezes) = pares.entries
            .sortedBy { "${it.key.first} ${it.key.second}" }
            .maxBy { it.value }
        regras += melhor
        val (a, b) = melhor
        palavras.values.forEach { juntar(it, a, b) }
        println("regra $rodada: $a + $b -> $a$b (${vezes}x)")
    }

    // as mesmas regras, na mesma ordem, em palavras novas
    for (palavra in listOf("ordering", "reordered", "xqzv")) {
        val pedacos = palavra.map { it.toString() }.toMutableList()
        for ((a, b) in regras) juntar(pedacos, a, b)
        println("$palavra: ${pedacos.size} tokens $pedacos")
    }
}
```

```output
regra 1: d + e -> de (15x)
regra 2: de + r -> der (15x)
regra 3: o + r -> or (15x)
regra 4: or + der -> order (15x)
regra 5: order + s -> orders (4x)
regra 6: e + d -> ed (3x)
ordering: 4 tokens [order, i, n, g]
reordered: 4 tokens [r, e, order, ed]
xqzv: 4 tokens [x, q, z, v]
```

```notes
42 = "Uma palavra nova cai em pedaços conhecidos, e uma string aleatória em caracteres soltos."
```

```csharp name=Tokens.cs
// texto de treino: palavra -> quantas vezes aparece
(string Palavra, int Vezes)[] corpus =
[
    ("order", 5), ("orders", 4), ("ordered", 3),
    ("reorder", 2), ("border", 1),
];
var palavras = corpus
    .Select(entrada => (Pedacos: Letras(entrada.Palavra), entrada.Vezes))
    .ToList();
List<(string A, string B)> regras = [];

for (var rodada = 1; rodada <= 6; rodada++)
{
    // conta cada par vizinho, pesado pela frequência da palavra
    var pares = new SortedDictionary<string, int>(
        StringComparer.Ordinal);
    foreach (var (pedacos, vezes) in palavras)
        for (var i = 0; i + 1 < pedacos.Count; i++)
        {
            var chave = $"{pedacos[i]} {pedacos[i + 1]}";
            pares[chave] = pares.GetValueOrDefault(chave) + vezes;
        }
    var melhor = pares.MaxBy(par => par.Value);
    var (a, b) = (melhor.Key.Split(' ')[0], melhor.Key.Split(' ')[1]);
    regras.Add((a, b));
    foreach (var palavra in palavras) Colar(palavra.Pedacos, a, b);
    Console.WriteLine(
        $"regra {rodada}: {a} + {b} -> {a}{b} ({melhor.Value}x)");
}

// as mesmas regras, na mesma ordem, em palavras novas
foreach (var nova in (string[])["ordering", "reordered", "xqzv"])
{
    var pedacos = Letras(nova);
    foreach (var (a, b) in regras) Colar(pedacos, a, b);
    Console.WriteLine($"{nova}: {pedacos.Count} tokens "
        + $"[{string.Join(", ", pedacos)}]");
}

static List<string> Letras(string palavra) =>
    [.. palavra.Select(c => c.ToString())];

// cola todo par vizinho (a, b) em um pedaço só
static void Colar(List<string> pedacos, string a, string b)
{
    for (var i = 0; i + 1 < pedacos.Count; i++)
        if (pedacos[i] == a && pedacos[i + 1] == b)
        {
            pedacos[i] = a + b;
            pedacos.RemoveAt(i + 1);
        }
}
```

```output
regra 1: d + e -> de (15x)
regra 2: de + r -> der (15x)
regra 3: o + r -> or (15x)
regra 4: or + der -> order (15x)
regra 5: order + s -> orders (4x)
regra 6: e + d -> ed (3x)
ordering: 4 tokens [order, i, n, g]
reordered: 4 tokens [r, e, order, ed]
xqzv: 4 tokens [x, q, z, v]
```

```notes
35 = "Uma palavra nunca vista cai em pedaços conhecidos, e um texto aleatório em letras soltas."
```

```ruby name=tokens.rb
# cola todo par vizinho (esquerdo, direito) em um pedaco so
def colar!(pedacos, esquerdo, direito)
  i = 0
  while i + 1 < pedacos.size
    pedacos[i, 2] = esquerdo + direito if pedacos[i, 2] == [esquerdo, direito]
    i += 1
  end
end

# texto de treino: palavra -> quantas vezes aparece
CORPUS = {
  "order" => 5, "orders" => 4, "ordered" => 3,
  "reorder" => 2, "border" => 1
}.freeze

palavras = CORPUS.keys.to_h { [it, it.chars] }
regras = (1..6).map do |rodada|
  # conta cada par vizinho, pesado pela frequencia da palavra
  pares = Hash.new(0)
  palavras.each do |palavra, pedacos|
    pedacos.each_cons(2) { pares[it] += CORPUS[palavra] }
  end
  # ordena antes: no empate, vence o primeiro em ordem alfabetica
  (a, b), vezes = pares.sort.max_by(&:last)
  palavras.each_value { colar!(it, a, b) }
  puts "regra #{rodada}: #{a} + #{b} -> #{a}#{b} (#{vezes}x)"
  [a, b]
end

# as mesmas regras, na mesma ordem, em palavras novas
%w[ordering reordered xqzv].each do |palavra|
  pedacos = palavra.chars
  regras.each { |a, b| colar!(pedacos, a, b) }
  puts "#{palavra}: #{pedacos.size} tokens [#{pedacos.join(", ")}]"
end
```

```output
regra 1: d + e -> de (15x)
regra 2: de + r -> der (15x)
regra 3: o + r -> or (15x)
regra 4: or + der -> order (15x)
regra 5: order + s -> orders (4x)
regra 6: e + d -> ed (3x)
ordering: 4 tokens [order, i, n, g]
reordered: 4 tokens [r, e, order, ed]
xqzv: 4 tokens [x, q, z, v]
```

```notes
31 = "Uma palavra nova cai em pedaços conhecidos, e uma string aleatória em caracteres soltos."
```

## trap-budget.java

{{quiz:c1-trap-1}}

## incident-invoice.log

{{quiz:c1-incident-1}}

# Atenção: cada token olha para trás

- Cada token pergunta quais tokens anteriores importam e mistura os valores deles por peso.
- Todo token encontra todos os anteriores, então o trabalho do prefill cresce com o quadrado do tamanho.

## idea.md

```md
# Atenção: cada token olha para trás
- Um **transformer** é uma pilha de camadas iguais, cada uma com um passo de **atenção**.
- Cada token faz uma **consulta** (query, o que precisa), uma **chave** (key, o que oferece) e um **valor** (value, o que entrega).
- Nota = consulta vezes chave. O **softmax** vira as notas em pesos que somam 1. A saída é a mistura dos valores pelos pesos.
- Uma **máscara causal** esconde os tokens de depois, então cada token só olha para trás.
- Ler o prompt inteiro de uma vez é o **prefill**. Todo token encontra todo anterior, então o trabalho cresce com o **quadrado** do tamanho.
- Janela longa não garante que cada detalhe seja bem usado. Teste a sua tarefa.
```

```notes
6 = "Dobrar o prompt dá cerca de quatro vezes mais pares para pontuar, como o exemplo mostra."
```


## Attention.java

```java
import java.util.*;

public class Attention {
    static double dot(double[] a, double[] b) {
        double s = 0;
        for (int i = 0; i < a.length; i++) s += a[i] * b[i];
        return s;
    }

    static double[] softmax(double[] x) {
        double sum = 0;
        var out = new double[x.length];
        for (int i = 0; i < x.length; i++) {
            out[i] = Math.exp(x[i]);
            sum += out[i];
        }
        for (int i = 0; i < x.length; i++) out[i] /= sum;
        return out;
    }

    public static void main(String[] args) {
        var words = new String[]{"o", "reembolso", "falhou"};
        // uma chave e um valor por token (escolhidos a mao, 2 numeros)
        double[][] keys = {{0.1, 0.2}, {1.0, 0.5}, {0.9, 0.9}};
        double[][] vals = {{0.0, 0.1}, {1.0, 0.0}, {0.2, 0.8}};
        // a consulta do ultimo token: o que ele procura
        double[] query = {1.0, 1.0};

        // nota = consulta . chave, dividida por raiz(largura)
        var scores = new double[keys.length];
        for (int i = 0; i < keys.length; i++)
            scores[i] = dot(query, keys[i]) / Math.sqrt(2);
        var weight = softmax(scores);

        var mix = new double[2];
        for (int i = 0; i < keys.length; i++) {
            System.out.printf(Locale.ROOT, "%-9s peso %.2f%n",
                words[i], weight[i]);
            for (int d = 0; d < 2; d++) mix[d] += weight[i] * vals[i][d];
        }
        System.out.printf(Locale.ROOT, "vetor novo: [%.2f, %.2f]%n",
            mix[0], mix[1]);

        // cada token so olha para tras: n(n+1)/2 pares por cabeca
        for (int n : new int[]{1_000, 2_000, 4_000}) {
            long pairs = (long) n * (n + 1) / 2;
            System.out.println(n + " tokens: " + pairs + " pares");
        }
    }
}
```

```output
o         peso 0.16
reembolso peso 0.38
falhou    peso 0.46
vetor novo: [0.47, 0.39]
1000 tokens: 500500 pares
2000 tokens: 2001000 pares
4000 tokens: 8002000 pares
```

```notes
32 = "Dividir pela raiz da largura mantém as notas pequenas, e o softmax não se concentra num token só."
44 = "A máscara causal é o motivo de só os tokens anteriores contarem: os pares são n(n+1)/2, não n vezes n."
```

```python name=atencao.py
from math import exp, sqrt, sumprod


def softmax(notas: list[float]) -> list[float]:
    saida = [exp(n) for n in notas]
    total = sum(saida)
    return [v / total for v in saida]


palavras = ["o", "reembolso", "falhou"]
# uma chave e um valor por token (escolhidos a mao, 2 numeros)
chaves = [(0.1, 0.2), (1.0, 0.5), (0.9, 0.9)]
valores = [(0.0, 0.1), (1.0, 0.0), (0.2, 0.8)]
# a consulta do ultimo token: o que ele procura
consulta = (1.0, 1.0)

# nota = consulta . chave, dividida por raiz(largura)
pesos = softmax([sumprod(consulta, c) / sqrt(2) for c in chaves])

mistura = [0.0, 0.0]
for palavra, peso, valor in zip(palavras, pesos, valores, strict=True):
    print(f"{palavra:<9} peso {peso:.2f}")
    mistura = [m + peso * v for m, v in zip(mistura, valor)]
print(f"vetor novo: [{mistura[0]:.2f}, {mistura[1]:.2f}]")

# cada token so olha para tras: n(n+1)/2 pares por cabeca
for n in (1_000, 2_000, 4_000):
    print(f"{n} tokens: {n * (n + 1) // 2} pares")
```

```output
o         peso 0.16
reembolso peso 0.38
falhou    peso 0.46
vetor novo: [0.47, 0.39]
1000 tokens: 500500 pares
2000 tokens: 2001000 pares
4000 tokens: 8002000 pares
```

```notes
18 = "Dividir pela raiz da largura mantém as notas pequenas, e o softmax não se concentra num token só."
26 = "A máscara causal é o motivo de só os tokens anteriores contarem: os pares são n(n+1)/2, não n vezes n."
```

```go name=atencao.go
package main

import (
	"fmt"
	"math"
)

type vetor [2]float64

func escalar(a, b vetor) float64 {
	return a[0]*b[0] + a[1]*b[1]
}

func softmax(notas []float64) []float64 {
	saida := make([]float64, len(notas))
	total := 0.0
	for i, n := range notas {
		saida[i] = math.Exp(n)
		total += saida[i]
	}
	for i := range saida {
		saida[i] /= total
	}
	return saida
}

func main() {
	palavras := []string{"o", "reembolso", "falhou"}
	// uma chave e um valor por token (escolhidos à mão, 2 números)
	chaves := []vetor{{0.1, 0.2}, {1.0, 0.5}, {0.9, 0.9}}
	valores := []vetor{{0.0, 0.1}, {1.0, 0.0}, {0.2, 0.8}}
	// a consulta do último token: o que ele procura
	consulta := vetor{1.0, 1.0}

	// nota = consulta . chave, dividida por raiz(largura)
	notas := make([]float64, len(chaves))
	for i, chave := range chaves {
		notas[i] = escalar(consulta, chave) / math.Sqrt(2)
	}

	var mistura vetor
	for i, peso := range softmax(notas) {
		fmt.Printf("%-9s peso %.2f\n", palavras[i], peso)
		for d, v := range valores[i] {
			mistura[d] += peso * v
		}
	}
	fmt.Printf("vetor novo: [%.2f, %.2f]\n", mistura[0], mistura[1])

	// cada token só olha para trás: n(n+1)/2 pares por cabeça
	for _, n := range []int{1_000, 2_000, 4_000} {
		fmt.Println(n, "tokens:", n*(n+1)/2, "pares")
	}
}
```

```output
o         peso 0.16
reembolso peso 0.38
falhou    peso 0.46
vetor novo: [0.47, 0.39]
1000 tokens: 500500 pares
2000 tokens: 2001000 pares
4000 tokens: 8002000 pares
```

```notes
38 = "Dividir pela raiz da largura mantém as notas pequenas, e o softmax não se concentra num token só."
52 = "A máscara causal é o motivo de só os tokens anteriores contarem: os pares são n(n+1)/2, não n vezes n."
```

```typescript name=atencao.ts
const escalar = (a: number[], b: number[]): number =>
  a.reduce((soma, x, i) => soma + x * (b[i] ?? 0), 0);

function softmax(notas: number[]): number[] {
  const saida = notas.map(Math.exp);
  const total = saida.reduce((soma, v) => soma + v, 0);
  return saida.map((v) => v / total);
}

// uma chave e um valor por token (escolhidos à mão, 2 números)
const tokens = [
  { palavra: "o", chave: [0.1, 0.2], valor: [0.0, 0.1] },
  { palavra: "reembolso", chave: [1.0, 0.5], valor: [1.0, 0.0] },
  { palavra: "falhou", chave: [0.9, 0.9], valor: [0.2, 0.8] },
];
// a consulta do último token: o que ele procura
const consulta = [1.0, 1.0];

// nota = consulta . chave, dividida por raiz(largura)
const pesos = softmax(
  tokens.map(({ chave }) =>
    escalar(consulta, chave) / Math.sqrt(consulta.length)),
);

const mistura = [0, 0];
for (const [i, { palavra, valor }] of tokens.entries()) {
  const peso = pesos[i] ?? 0;
  console.log(`${palavra.padEnd(9)} peso ${peso.toFixed(2)}`);
  valor.forEach((v, d) => (mistura[d] = (mistura[d] ?? 0) + peso * v));
}
console.log(`vetor novo: [${mistura.map((v) => v.toFixed(2)).join(", ")}]`);

// cada token só olha para trás: n(n+1)/2 pares por cabeça
for (const n of [1_000, 2_000, 4_000]) {
  console.log(`${n} tokens: ${(n * (n + 1)) / 2} pares`);
}
```

```output
o         peso 0.16
reembolso peso 0.38
falhou    peso 0.46
vetor novo: [0.47, 0.39]
1000 tokens: 500500 pares
2000 tokens: 2001000 pares
4000 tokens: 8002000 pares
```

```notes
22 = "Dividir pela raiz da largura mantém as notas pequenas, e o softmax não se concentra num token só."
35 = "A máscara causal é o motivo de só os tokens anteriores contarem: os pares são n(n+1)/2, não n vezes n."
```

```kotlin name=atencao.kt
import java.util.Locale
import kotlin.math.exp
import kotlin.math.sqrt

fun escalar(a: DoubleArray, b: DoubleArray) = a.indices.sumOf { a[it] * b[it] }

fun softmax(notas: List<Double>): List<Double> {
    val saida = notas.map { exp(it) }
    val total = saida.sum()
    return saida.map { it / total }
}

class Token(val palavra: String, val chave: DoubleArray, val valor: DoubleArray)

fun main() {
    // uma chave e um valor por token (escolhidos a mao, 2 numeros)
    val tokens = listOf(
        Token("o", doubleArrayOf(0.1, 0.2), doubleArrayOf(0.0, 0.1)),
        Token("reembolso", doubleArrayOf(1.0, 0.5), doubleArrayOf(1.0, 0.0)),
        Token("falhou", doubleArrayOf(0.9, 0.9), doubleArrayOf(0.2, 0.8)),
    )
    // a consulta do ultimo token: o que ele procura
    val consulta = doubleArrayOf(1.0, 1.0)

    // nota = consulta . chave, dividida por raiz(largura)
    val pesos = softmax(tokens.map { escalar(consulta, it.chave) / sqrt(2.0) })

    val mistura = DoubleArray(2)
    for ((token, peso) in tokens.zip(pesos)) {
        println("%-9s peso %.2f".format(Locale.ROOT, token.palavra, peso))
        for (d in mistura.indices) mistura[d] += peso * token.valor[d]
    }
    println("vetor novo: [%.2f, %.2f]".format(Locale.ROOT, mistura[0], mistura[1]))

    // cada token so olha para tras: n(n+1)/2 pares por cabeca
    for (n in listOf(1_000L, 2_000L, 4_000L)) {
        println("$n tokens: ${n * (n + 1) / 2} pares")
    }
}
```

```output
o         peso 0.16
reembolso peso 0.38
falhou    peso 0.46
vetor novo: [0.47, 0.39]
1000 tokens: 500500 pares
2000 tokens: 2001000 pares
4000 tokens: 8002000 pares
```

```notes
26 = "Dividir pela raiz da largura mantém as notas pequenas, e o softmax não se concentra num token só."
36 = "A máscara causal é o motivo de só os tokens anteriores contarem: os pares são n(n+1)/2, não n vezes n."
```

```csharp name=Atencao.cs
using System.Globalization;

var cultura = CultureInfo.GetCultureInfo("en-US");
string[] palavras = ["o", "reembolso", "falhou"];
// uma chave e um valor por token (escolhidos à mão, 2 números)
double[][] chaves = [[0.1, 0.2], [1.0, 0.5], [0.9, 0.9]];
double[][] valores = [[0.0, 0.1], [1.0, 0.0], [0.2, 0.8]];
// a consulta do último token: o que ele procura
double[] consulta = [1.0, 1.0];

// nota = consulta . chave, dividida por raiz(largura)
var pesos = Softmax(
    [.. chaves.Select(chave => Escalar(consulta, chave) / Math.Sqrt(2))]);

var mistura = new double[2];
foreach (var (palavra, peso, valor) in palavras.Zip(pesos, valores))
{
    Console.WriteLine(string.Create(cultura,
        $"{palavra,-9} peso {peso:F2}"));
    for (var d = 0; d < 2; d++) mistura[d] += peso * valor[d];
}
Console.WriteLine(string.Create(cultura,
    $"vetor novo: [{mistura[0]:F2}, {mistura[1]:F2}]"));

// cada token só olha para trás: n(n+1)/2 pares por cabeça
foreach (var n in (int[])[1_000, 2_000, 4_000])
    Console.WriteLine($"{n} tokens: {(long)n * (n + 1) / 2} pares");

static double Escalar(double[] a, double[] b) =>
    a.Zip(b, (x, y) => x * y).Sum();

static double[] Softmax(double[] x)
{
    var soma = x.Sum(Math.Exp);
    return [.. x.Select(v => Math.Exp(v) / soma)];
}
```

```output
o         peso 0.16
reembolso peso 0.38
falhou    peso 0.46
vetor novo: [0.47, 0.39]
1000 tokens: 500500 pares
2000 tokens: 2001000 pares
4000 tokens: 8002000 pares
```

```notes
13 = "Dividir pela raiz da largura mantém as notas pequenas, e o softmax não se fecha em um token só."
27 = "A máscara causal faz só os tokens anteriores contarem: são n(n+1)/2 pares, não n vezes n."
```

```ruby name=atencao.rb
def produto(esquerdo, direito)
  esquerdo.zip(direito).sum { |x, y| x * y }
end

def softmax(notas)
  exps = notas.map { Math.exp(it) }
  total = exps.sum
  exps.map { it / total }
end

palavras = %w[o reembolso falhou]
# uma chave e um valor por token (escolhidos a mao, 2 numeros)
chaves = [[0.1, 0.2], [1.0, 0.5], [0.9, 0.9]]
valores = [[0.0, 0.1], [1.0, 0.0], [0.2, 0.8]]
# a consulta do ultimo token: o que ele procura
consulta = [1.0, 1.0]

# nota = consulta . chave, dividida por raiz(largura)
pesos = softmax(chaves.map { produto(consulta, it) / Math.sqrt(2) })
palavras.zip(pesos) do |palavra, peso|
  puts format("%<palavra>-9s peso %<peso>.2f", palavra:, peso:)
end
novo = valores.transpose.map { produto(pesos, it) }
puts "vetor novo: [#{novo.map { format("%.2f", it) }.join(", ")}]"

# cada token so olha para tras: n(n+1)/2 pares por cabeca
[1_000, 2_000, 4_000].each do |n|
  puts "#{n} tokens: #{n * (n + 1) / 2} pares"
end
```

```output
o         peso 0.16
reembolso peso 0.38
falhou    peso 0.46
vetor novo: [0.47, 0.39]
1000 tokens: 500500 pares
2000 tokens: 2001000 pares
4000 tokens: 8002000 pares
```

```notes
19 = "Dividir pela raiz da largura mantém as notas pequenas, e o softmax não se concentra num token só."
28 = "A máscara causal é o motivo de só os tokens anteriores contarem: os pares são n(n+1)/2, não n vezes n."
```

## incident-slow-start.log

{{quiz:c2-incident-1}}

# De onde vêm as respostas

- O pre-training ensina a prever o próximo token; o fine-tuning e o ajuste por preferência moldam formato, papel e tom.
- A alucinação tem causas nos dados, no treino e no texto do próprio modelo. Temperatura baixa não a remove.
- O top-p guarda o menor conjunto de tokens cujas chances chegam a p.

## idea.md

```md
# De onde vêm as respostas
- O **pre-training** aprende uma tarefa num texto enorme: prever o próximo token. Nada premia a verdade, só a continuação provável.
- O que ele aprende para numa data de **corte** (cutoff), e um fato raro deixa um rastro fraco.
- O **fine-tuning** em conversas de exemplo ensina o formato do chat e o papel de assistente.
- O **ajuste por preferência** ordena respostas e empurra o modelo para as preferidas: úteis, educadas, seguras.
- A **alucinação** vem de lacunas, dados velhos, da pressão para sempre responder e do próprio texto: uma frase errada no começo da resposta alimenta os próximos tokens.
- O **top-k** guarda os k tokens mais prováveis. O **top-p** guarda o menor conjunto cujas chances somam p. Depois as chances são renormalizadas e um token é sorteado.
- O top-p se adapta: modelo seguro deixa um token, inseguro deixa vários.
```

```notes
6 = "Temperatura 0 não cura: o token mais provável ainda pode ser falso."
```


## Sampler.java

```java
import java.util.*;

public class Sampler {
    // guarda os tokens mais provaveis ate a soma chegar em p
    static int nucleus(double[] sorted, double p) {
        double sum = 0;
        for (int i = 0; i < sorted.length; i++) {
            sum += sorted[i];
            if (sum >= p) return i + 1;
        }
        return sorted.length;
    }

    static void show(String label, double[] sorted, double p) {
        int keep = nucleus(sorted, p);
        double sum = 0;
        for (int i = 0; i < keep; i++) sum += sorted[i];
        var sb = new StringBuilder();
        for (int i = 0; i < keep; i++)
            sb.append(String.format(Locale.ROOT, " %.2f", sorted[i] / sum));
        System.out.println(label + " p=" + p + ": guarda " + keep
            + " de " + sorted.length + ", renormalizado:" + sb);
    }

    public static void main(String[] args) {
        // probabilidades ja ordenadas, da maior para a menor
        double[] sure = {0.90, 0.05, 0.02, 0.01, 0.01, 0.01};
        double[] unsure = {0.40, 0.25, 0.15, 0.10, 0.06, 0.04};
        show("certo   ", sure, 0.85);
        show("incerto ", unsure, 0.85);
        show("incerto ", unsure, 0.5);
    }
}
```

```output
certo    p=0.85: guarda 1 de 6, renormalizado: 1.00
incerto  p=0.85: guarda 4 de 6, renormalizado: 0.44 0.28 0.17 0.11
incerto  p=0.5: guarda 2 de 6, renormalizado: 0.62 0.38
```

```notes
9 = "A soma corrente é o corte: o conjunto é o menor cujas chances chegam a p."
```

```python name=amostrador.py
# guarda os tokens mais provaveis ate a soma chegar em p
def nucleo(ordenadas: list[float], p: float) -> int:
    total = 0.0
    for i, chance in enumerate(ordenadas, start=1):
        total += chance
        if total >= p:
            return i
    return len(ordenadas)


def mostrar(rotulo: str, ordenadas: list[float], p: float) -> None:
    ficam = ordenadas[:nucleo(ordenadas, p)]
    total = sum(ficam)
    fatias = " ".join(f"{chance / total:.2f}" for chance in ficam)
    print(f"{rotulo} p={p}: guarda {len(ficam)} de {len(ordenadas)}, "
          f"renormalizado: {fatias}")


# probabilidades ja ordenadas, da maior para a menor
certo = [0.90, 0.05, 0.02, 0.01, 0.01, 0.01]
incerto = [0.40, 0.25, 0.15, 0.10, 0.06, 0.04]
mostrar("certo   ", certo, 0.85)
mostrar("incerto ", incerto, 0.85)
mostrar("incerto ", incerto, 0.5)
```

```output
certo    p=0.85: guarda 1 de 6, renormalizado: 1.00
incerto  p=0.85: guarda 4 de 6, renormalizado: 0.44 0.28 0.17 0.11
incerto  p=0.5: guarda 2 de 6, renormalizado: 0.62 0.38
```

```notes
6 = "A soma corrente é o corte: o conjunto é o menor cujas chances chegam a p."
```

```go name=amostrador.go
package main

import (
	"fmt"
	"strings"
)

// guarda os tokens mais prováveis até a soma chegar em p
func nucleo(ordenadas []float64, p float64) []float64 {
	total := 0.0
	for i, chance := range ordenadas {
		total += chance
		if total >= p {
			return ordenadas[:i+1]
		}
	}
	return ordenadas
}

func mostrar(rotulo string, ordenadas []float64, p float64) {
	ficam := nucleo(ordenadas, p)
	total := 0.0
	for _, chance := range ficam {
		total += chance
	}
	var fatias strings.Builder
	for _, chance := range ficam {
		fmt.Fprintf(&fatias, " %.2f", chance/total)
	}
	fmt.Printf("%s p=%v: guarda %d de %d, renormalizado:%s\n",
		rotulo, p, len(ficam), len(ordenadas), fatias.String())
}

func main() {
	// probabilidades já ordenadas, da maior para a menor
	certo := []float64{0.90, 0.05, 0.02, 0.01, 0.01, 0.01}
	incerto := []float64{0.40, 0.25, 0.15, 0.10, 0.06, 0.04}
	mostrar("certo  ", certo, 0.85)
	mostrar("incerto", incerto, 0.85)
	mostrar("incerto", incerto, 0.5)
}
```

```output
certo   p=0.85: guarda 1 de 6, renormalizado: 1.00
incerto p=0.85: guarda 4 de 6, renormalizado: 0.44 0.28 0.17 0.11
incerto p=0.5: guarda 2 de 6, renormalizado: 0.62 0.38
```

```notes
13 = "A soma corrente é o corte: o conjunto é o menor cujas chances chegam a p."
```

```typescript name=amostrador.ts
// guarda os tokens mais prováveis até a soma chegar em p
function nucleo(ordenadas: number[], p: number): number[] {
  let soma = 0;
  const ultimo = ordenadas.findIndex((chance) => (soma += chance) >= p);
  return ultimo === -1 ? ordenadas : ordenadas.slice(0, ultimo + 1);
}

function mostrar(rotulo: string, ordenadas: number[], p: number): void {
  const ficam = nucleo(ordenadas, p);
  const total = ficam.reduce((soma, chance) => soma + chance, 0);
  const fatias = ficam.map((c) => (c / total).toFixed(2)).join(" ");
  console.log(`${rotulo.padEnd(7)} p=${p}: guarda ${ficam.length} ` +
    `de ${ordenadas.length}, renormalizado: ${fatias}`);
}

// probabilidades já ordenadas, da maior para a menor
const certo = [0.9, 0.05, 0.02, 0.01, 0.01, 0.01];
const incerto = [0.4, 0.25, 0.15, 0.1, 0.06, 0.04];
mostrar("certo", certo, 0.85);
mostrar("incerto", incerto, 0.85);
mostrar("incerto", incerto, 0.5);
```

```output
certo   p=0.85: guarda 1 de 6, renormalizado: 1.00
incerto p=0.85: guarda 4 de 6, renormalizado: 0.44 0.28 0.17 0.11
incerto p=0.5: guarda 2 de 6, renormalizado: 0.62 0.38
```

```notes
4 = "A soma corrente é o corte: o conjunto é o menor cujas chances chegam a p."
```

```kotlin name=amostrador.kt
import java.util.Locale

// guarda os tokens mais provaveis ate a soma chegar em p
fun nucleo(ordenadas: List<Double>, p: Double): List<Double> {
    var total = 0.0
    val ultimo = ordenadas.indexOfFirst { total += it; total >= p }
    return if (ultimo == -1) ordenadas else ordenadas.take(ultimo + 1)
}

fun mostrar(rotulo: String, ordenadas: List<Double>, p: Double) {
    val ficam = nucleo(ordenadas, p)
    val total = ficam.sum()
    val fatias = ficam.joinToString(" ") {
        "%.2f".format(Locale.ROOT, it / total)
    }
    println("$rotulo p=$p: guarda ${ficam.size} de ${ordenadas.size}, " +
        "renormalizado: $fatias")
}

fun main() {
    // probabilidades ja ordenadas, da maior para a menor
    val certo = listOf(0.90, 0.05, 0.02, 0.01, 0.01, 0.01)
    val incerto = listOf(0.40, 0.25, 0.15, 0.10, 0.06, 0.04)
    mostrar("certo   ", certo, 0.85)
    mostrar("incerto ", incerto, 0.85)
    mostrar("incerto ", incerto, 0.5)
}
```

```output
certo    p=0.85: guarda 1 de 6, renormalizado: 1.00
incerto  p=0.85: guarda 4 de 6, renormalizado: 0.44 0.28 0.17 0.11
incerto  p=0.5: guarda 2 de 6, renormalizado: 0.62 0.38
```

```notes
6 = "A soma corrente é o corte: o conjunto é o menor cujas chances chegam a p."
```

```csharp name=Amostrador.cs
using System.Globalization;

var cultura = CultureInfo.GetCultureInfo("en-US");
// probabilidades já ordenadas, da maior para a menor
double[] certo = [0.90, 0.05, 0.02, 0.01, 0.01, 0.01];
double[] incerto = [0.40, 0.25, 0.15, 0.10, 0.06, 0.04];
Mostrar("certo   ", certo, 0.85);
Mostrar("incerto ", incerto, 0.85);
Mostrar("incerto ", incerto, 0.5);

// guarda os tokens mais prováveis até a soma chegar em p
static int Nucleo(double[] ordenadas, double p)
{
    double soma = 0;
    for (var i = 0; i < ordenadas.Length; i++)
    {
        soma += ordenadas[i];
        if (soma >= p) return i + 1;
    }
    return ordenadas.Length;
}

void Mostrar(string rotulo, double[] ordenadas, double p)
{
    var ficam = ordenadas[..Nucleo(ordenadas, p)];
    var soma = ficam.Sum();
    var partes = ficam.Select(v => (v / soma).ToString("F2", cultura));
    Console.WriteLine(string.Create(cultura,
        $"{rotulo} p={p}: guarda {ficam.Length} de {ordenadas.Length}, ")
        + $"renormalizado: {string.Join(" ", partes)}");
}
```

```output
certo    p=0.85: guarda 1 de 6, renormalizado: 1.00
incerto  p=0.85: guarda 4 de 6, renormalizado: 0.44 0.28 0.17 0.11
incerto  p=0.5: guarda 2 de 6, renormalizado: 0.62 0.38
```

```notes
18 = "A soma acumulada é o corte: fica o menor grupo cuja probabilidade chega a p."
```

```ruby name=amostrador.rb
# guarda os tokens mais provaveis ate a soma chegar no alvo
def nucleo(ordenadas, alvo)
  soma = 0.0
  corte = ordenadas.find_index { (soma += it) >= alvo }
  corte ? ordenadas.take(corte + 1) : ordenadas
end

def mostrar(rotulo, ordenadas, alvo)
  mantidas = nucleo(ordenadas, alvo)
  total = mantidas.sum
  novas = mantidas.map { format(" %.2f", it / total) }.join
  puts "#{rotulo} p=#{alvo}: guarda #{mantidas.size} " \
       "de #{ordenadas.size}, renormalizado:#{novas}"
end

# probabilidades ja ordenadas, da maior para a menor
certo = [0.90, 0.05, 0.02, 0.01, 0.01, 0.01]
incerto = [0.40, 0.25, 0.15, 0.10, 0.06, 0.04]
mostrar("certo   ", certo, 0.85)
mostrar("incerto ", incerto, 0.85)
mostrar("incerto ", incerto, 0.5)
```

```output
certo    p=0.85: guarda 1 de 6, renormalizado: 1.00
incerto  p=0.85: guarda 4 de 6, renormalizado: 0.44 0.28 0.17 0.11
incerto  p=0.5: guarda 2 de 6, renormalizado: 0.62 0.38
```

```notes
4 = "A soma corrente é o corte: o conjunto é o menor cujas chances chegam a p."
```

## incident-invented-flag.txt

{{quiz:c3-incident-1}}

# Duas fases e um cache

- Uma requisição tem um prefill paralelo, sentido como o tempo até o primeiro token, e um decode sequencial, sentido como tokens por segundo.
- O KV cache evita recalcular tokens antigos e custa memória por token e por chat.
- O tamanho da resposta define o resto da espera: limito e uso streaming.

## idea.md

```md
# Duas fases e um cache
- O **prefill** passa o prompt inteiro de uma vez, em paralelo. É limitado por computação e define o **tempo até o primeiro token**.
- O **decode** faz um token por passo, cada um precisando do anterior. É limitado pelo tráfego de memória: todo passo lê os pesos de novo.
- Sem ajuda, cada passo recalcularia as chaves e os valores de todo token anterior. O **KV cache** guarda isso na memória da GPU.
- O cache cresce um tamanho fixo por token: 2 x camadas x cabeças kv x tamanho da cabeça x bytes por número.
- Cada chat ativo guarda o seu cache, então a memória costuma limitar quantos chats uma GPU atende.
- Depois do primeiro token, a espera é o tamanho da resposta vezes o tempo do passo. Use **streaming** e um limite de **max output tokens**.
```

```notes
5 = "O 2 é uma chave mais um valor. Muitos modelos compartilham chaves e valores entre cabeças para reduzir esse número."
```


## KvCache.java

```java
public class KvCache {
    public static void main(String[] args) {
        // modelo ilustrativo, nao e um produto real
        int layers = 32, kvHeads = 8, headSize = 128, bytes = 2;

        // uma chave e um valor, por camada, por cabeca, por token
        long perToken = 2L * layers * kvHeads * headSize * bytes;
        System.out.println("por token: " + perToken / 1024 + " KiB");

        long freeGiB = 24; // memoria que sobra depois dos pesos
        for (int tokens : new int[]{1_000, 8_000, 32_000}) {
            double seqGiB = perToken * tokens / 1024.0 / 1024 / 1024;
            long users = (long) (freeGiB / seqGiB);
            System.out.printf(java.util.Locale.ROOT,
                "%d tokens: %.2f GiB por chat, cabem %d chats%n",
                tokens, seqGiB, users);
        }
    }
}
```

```output
por token: 128 KiB
1000 tokens: 0.12 GiB por chat, cabem 196 chats
8000 tokens: 0.98 GiB por chat, cabem 24 chats
32000 tokens: 3.91 GiB por chat, cabem 6 chats
```

```notes
10 = "Os pesos ocupam a sua parte da memória da GPU. O cache precisa caber no que sobra."
```

```python name=cache_kv.py
# modelo ilustrativo, nao e um produto real
camadas, cabecas_kv, largura_cabeca, tamanho_bytes = 32, 8, 128, 2

# uma chave e um valor, por camada, por cabeca, por token
por_token = 2 * camadas * cabecas_kv * largura_cabeca * tamanho_bytes
print(f"por token: {por_token // 1024} KiB")

livre_gib = 24  # memoria que sobra depois dos pesos
for tokens in (1_000, 8_000, 32_000):
    chat_gib = por_token * tokens / 1024**3
    usuarios = int(livre_gib / chat_gib)
    print(f"{tokens} tokens: {chat_gib:.2f} GiB por chat, "
          f"cabem {usuarios} chats")
```

```output
por token: 128 KiB
1000 tokens: 0.12 GiB por chat, cabem 196 chats
8000 tokens: 0.98 GiB por chat, cabem 24 chats
32000 tokens: 3.91 GiB por chat, cabem 6 chats
```

```notes
8 = "Os pesos ocupam a sua parte da memória da GPU. O cache precisa caber no que sobra."
```

```go name=cache_kv.go
package main

import "fmt"

func main() {
	// modelo ilustrativo, não é um produto real
	camadas, cabecasKV, larguraCabeca, tamanho := 32, 8, 128, 2

	// uma chave e um valor, por camada, por cabeça, por token
	porToken := 2 * camadas * cabecasKV * larguraCabeca * tamanho
	fmt.Println("por token:", porToken/1024, "KiB")

	livreGiB := 24.0 // memória que sobra depois dos pesos
	for _, tokens := range []int{1_000, 8_000, 32_000} {
		chatGiB := float64(porToken*tokens) / (1 << 30)
		fmt.Printf("%d tokens: %.2f GiB por chat, cabem %d chats\n",
			tokens, chatGiB, int(livreGiB/chatGiB))
	}
}
```

```output
por token: 128 KiB
1000 tokens: 0.12 GiB por chat, cabem 196 chats
8000 tokens: 0.98 GiB por chat, cabem 24 chats
32000 tokens: 3.91 GiB por chat, cabem 6 chats
```

```notes
13 = "Os pesos ocupam a sua parte da memória da GPU. O cache precisa caber no que sobra."
```

```typescript name=cache_kv.ts
// modelo ilustrativo, não é um produto real
const camadas = 32, cabecasKv = 8, larguraCabeca = 128, tamanhoBytes = 2;

// uma chave e um valor, por camada, por cabeça, por token
const porToken = 2 * camadas * cabecasKv * larguraCabeca * tamanhoBytes;
console.log(`por token: ${porToken / 1024} KiB`);

const livreGiB = 24; // memória que sobra depois dos pesos
for (const tokens of [1_000, 8_000, 32_000]) {
  const chatGiB = (porToken * tokens) / 1024 ** 3;
  console.log(`${tokens} tokens: ${chatGiB.toFixed(2)} GiB por chat, ` +
    `cabem ${Math.floor(livreGiB / chatGiB)} chats`);
}
```

```output
por token: 128 KiB
1000 tokens: 0.12 GiB por chat, cabem 196 chats
8000 tokens: 0.98 GiB por chat, cabem 24 chats
32000 tokens: 3.91 GiB por chat, cabem 6 chats
```

```notes
8 = "Os pesos ocupam a sua parte da memória da GPU. O cache precisa caber no que sobra."
```

```kotlin name=cache_kv.kt
import java.util.Locale

fun main() {
    // modelo ilustrativo, nao e um produto real
    val camadas = 32
    val cabecasKv = 8
    val larguraCabeca = 128
    val bytes = 2

    // uma chave e um valor, por camada, por cabeca, por token
    val porToken = 2L * camadas * cabecasKv * larguraCabeca * bytes
    println("por token: ${porToken / 1024} KiB")

    val livreGiB = 24.0 // memoria que sobra depois dos pesos
    for (tokens in listOf(1_000, 8_000, 32_000)) {
        val chatGiB = porToken * tokens / (1024.0 * 1024 * 1024)
        val chats = (livreGiB / chatGiB).toInt()
        println("%d tokens: %.2f GiB por chat, cabem %d chats"
            .format(Locale.ROOT, tokens, chatGiB, chats))
    }
}
```

```output
por token: 128 KiB
1000 tokens: 0.12 GiB por chat, cabem 196 chats
8000 tokens: 0.98 GiB por chat, cabem 24 chats
32000 tokens: 3.91 GiB por chat, cabem 6 chats
```

```notes
14 = "Os pesos ocupam a sua parte da memória da GPU. O cache precisa caber no que sobra."
```

```csharp name=CacheKv.cs
using System.Globalization;

var cultura = CultureInfo.GetCultureInfo("en-US");
// modelo ilustrativo, não é um produto real
int camadas = 32, cabecasKv = 8, largura = 128, bytes = 2;

// uma chave e um valor, por camada, por cabeça, por token
var porToken = 2L * camadas * cabecasKv * largura * bytes;
Console.WriteLine($"por token: {porToken / 1024} KiB");

long livreGiB = 24; // memória que sobra depois dos pesos
foreach (var tokens in (int[])[1_000, 8_000, 32_000])
{
    var conversaGiB = porToken * tokens / 1024.0 / 1024 / 1024;
    var conversas = (long)(livreGiB / conversaGiB);
    Console.WriteLine(string.Create(cultura,
        $"{tokens} tokens: {conversaGiB:F2} GiB por chat, "
        + $"cabem {conversas} chats"));
}
```

```output
por token: 128 KiB
1000 tokens: 0.12 GiB por chat, cabem 196 chats
8000 tokens: 0.98 GiB por chat, cabem 24 chats
32000 tokens: 3.91 GiB por chat, cabem 6 chats
```

```notes
11 = "Os pesos ocupam a parte deles da memória da GPU. O cache precisa caber no que sobra."
```

```ruby name=cache_kv.rb
# modelo ilustrativo, nao e um produto real
CAMADAS = 32
CABECAS_KV = 8
TAMANHO_CABECA = 128
BYTES = 2
LIVRE_GIB = 24 # memoria que sobra depois dos pesos

# uma chave e um valor, por camada, por cabeca, por token
por_token = 2 * CAMADAS * CABECAS_KV * TAMANHO_CABECA * BYTES
puts "por token: #{por_token / 1024} KiB"

[1_000, 8_000, 32_000].each do |tokens|
  seq_gib = por_token * tokens / (1024.0**3)
  chats = (LIVRE_GIB / seq_gib).floor
  puts format("%<tokens>d tokens: %<gib>.2f GiB por chat, " \
              "cabem %<chats>d chats", tokens:, gib: seq_gib, chats:)
end
```

```output
por token: 128 KiB
1000 tokens: 0.12 GiB por chat, cabem 196 chats
8000 tokens: 0.98 GiB por chat, cabem 24 chats
32000 tokens: 3.91 GiB por chat, cabem 6 chats
```

```notes
6 = "Os pesos ocupam a sua parte da memória da GPU. O cache precisa caber no que sobra."
```

## incident-oom.log

{{quiz:c4-incident-1}}

# Vazão, tamanho e preço

- O lote aumenta a vazão total e atrasa cada chat um pouco; a quantização encolhe os pesos.
- Token de saída custa mais que token de entrada, e um começo de prompt idêntico pode sair mais barato.
- Deixo o começo estável do prompt primeiro.

## idea.md

```md
# Vazão, tamanho e preço
- A **latência** é a espera de um usuário. A **vazão** é quantos tokens por segundo a máquina inteira produz. Elas puxam para lados opostos.
- **Lote** (batching): um passo de decode lê os pesos uma vez para vários chats, então um lote maior aumenta a vazão e atrasa cada chat um pouco.
- No **lote contínuo**, um chat entra ou sai entre os passos, em vez de esperar o mais lento.
- A **quantização** guarda os pesos em menos bits (de 16 para 8 ou 4). Reduz memória e tráfego de memória. A qualidade pode cair um pouco, então teste.
- O **preço por token** segue o trabalho: token de saída custa mais que token de entrada, porque cada um é um passo só dele.
- O **cache de prefixo** reaproveita o trabalho de um começo de prompt idêntico, por um preço menor. Ele casa a partir do primeiro token: o que muda cedo, como um relógio, quebra o casamento.
- Então a parte estável vai primeiro e a que muda por último.
- Custo = tokens de entrada x preço de entrada + tokens de saída x preço de saída. Deixe preços em configuração, não no código.
```

```notes
6 = "Cada token de resposta é um passo completo pelo modelo, enquanto a entrada é lida em paralelo. Por isso os dois preços diferem."
```

```panel
kind = "table"
title = "O que cada alavanca troca"
header = ["Alavanca", "Ganha", "Custa"]
rows = [
  ["Lote maior", "vazão total", "uma resposta mais lenta para cada chat"],
  ["Menos bits por peso", "memória e velocidade", "um pequeno risco para a qualidade"],
  ["Prefixo estável", "um preço de entrada menor", "uma ordem que o prompt precisa manter"],
]
```

## Serving.java

```java
import java.util.Locale;

public class Serving {
    public static void main(String[] args) {
        // ilustrativo: um passo de decode le os pesos uma vez
        double stepBase = 20.0, stepPerChat = 0.5; // ms
        for (int batch : new int[]{1, 8, 32, 64}) {
            double step = stepBase + stepPerChat * batch;
            System.out.printf(Locale.ROOT,
                "lote %2d: %.0f tokens/s por chat, %.0f no total%n",
                batch, 1000 / step, batch * 1000 / step);
        }

        // pesos de um modelo de 8 bilhoes de parametros
        for (int bits : new int[]{16, 8, 4})
            System.out.println(bits + " bits: "
                + 8_000_000_000L * bits / 8 / 1_000_000_000 + " GB");

        // preco ilustrativo por milhao de tokens
        double in = 1.00, cachedIn = 0.10, out = 4.00;
        int prefix = 5_000, fresh = 1_000, answer = 400;
        double plain = (prefix + fresh) * in / 1e6 + answer * out / 1e6;
        double cached = prefix * cachedIn / 1e6 + fresh * in / 1e6
            + answer * out / 1e6;
        System.out.printf(Locale.ROOT, "sem cache: %.4f%n", plain);
        System.out.printf(Locale.ROOT, "com cache: %.4f%n", cached);
    }
}
```

```output
lote  1: 49 tokens/s por chat, 49 no total
lote  8: 42 tokens/s por chat, 333 no total
lote 32: 28 tokens/s por chat, 889 no total
lote 64: 19 tokens/s por chat, 1231 no total
16 bits: 16 GB
8 bits: 8 GB
4 bits: 4 GB
sem cache: 0.0076
com cache: 0.0031
```

```notes
5 = "Ler os pesos é a parte fixa de todo passo. Cada chat a mais acrescenta só um pouco."
23 = "O cache de prefixo cobra o começo repetido por uma taxa menor. A economia só vale quando o começo é idêntico."
```

```python name=servindo.py
# ilustrativo: um passo de decode le os pesos uma vez
passo_base, passo_por_chat = 20.0, 0.5  # ms
for lote in (1, 8, 32, 64):
    passo = passo_base + passo_por_chat * lote
    print(f"lote {lote:2}: {1000 / passo:.0f} tokens/s por chat, "
          f"{lote * 1000 / passo:.0f} no total")

# pesos de um modelo de 8 bilhoes de parametros
for bits in (16, 8, 4):
    print(f"{bits} bits: {8_000_000_000 * bits // 8 // 10**9} GB")

# preco ilustrativo por milhao de tokens
preco_entrada, preco_cache, preco_saida = 1.00, 0.10, 4.00
prefixo, novos, resposta = 5_000, 1_000, 400
sem = (prefixo + novos) * preco_entrada / 1e6 + resposta * preco_saida / 1e6
com = (prefixo * preco_cache / 1e6 + novos * preco_entrada / 1e6
       + resposta * preco_saida / 1e6)
print(f"sem cache: {sem:.4f}")
print(f"com cache: {com:.4f}")
```

```output
lote  1: 49 tokens/s por chat, 49 no total
lote  8: 42 tokens/s por chat, 333 no total
lote 32: 28 tokens/s por chat, 889 no total
lote 64: 19 tokens/s por chat, 1231 no total
16 bits: 16 GB
8 bits: 8 GB
4 bits: 4 GB
sem cache: 0.0076
com cache: 0.0031
```

```notes
1 = "Ler os pesos é a parte fixa de todo passo. Cada chat a mais acrescenta só um pouco."
16 = "O cache de prefixo cobra o começo repetido por uma taxa menor. A economia só vale quando o começo é idêntico."
```

```go name=servindo.go
package main

import "fmt"

func main() {
	// ilustrativo: um passo de decode lê os pesos uma vez
	passoBase, passoPorChat := 20.0, 0.5 // ms
	for _, lote := range []float64{1, 8, 32, 64} {
		passo := passoBase + passoPorChat*lote
		fmt.Printf("lote %2.0f: %.0f tokens/s por chat, %.0f no total\n",
			lote, 1000/passo, lote*1000/passo)
	}

	// pesos de um modelo de 8 bilhões de parâmetros
	for _, bits := range []int64{16, 8, 4} {
		gb := 8_000_000_000 * bits / 8 / 1_000_000_000
		fmt.Println(bits, "bits:", gb, "GB")
	}

	// preço ilustrativo por milhão de tokens
	precoEntrada, precoCache, precoSaida := 1.00, 0.10, 4.00
	prefixo, novos, resposta := 5_000.0, 1_000.0, 400.0
	sem := (prefixo+novos)*precoEntrada/1e6 + resposta*precoSaida/1e6
	com := prefixo*precoCache/1e6 + novos*precoEntrada/1e6 +
		resposta*precoSaida/1e6
	fmt.Printf("sem cache: %.4f\n", sem)
	fmt.Printf("com cache: %.4f\n", com)
}
```

```output
lote  1: 49 tokens/s por chat, 49 no total
lote  8: 42 tokens/s por chat, 333 no total
lote 32: 28 tokens/s por chat, 889 no total
lote 64: 19 tokens/s por chat, 1231 no total
16 bits: 16 GB
8 bits: 8 GB
4 bits: 4 GB
sem cache: 0.0076
com cache: 0.0031
```

```notes
7 = "Ler os pesos é a parte fixa de todo passo. Cada chat a mais acrescenta só um pouco."
24 = "O cache de prefixo cobra o começo repetido por uma taxa menor. A economia só vale quando o começo é idêntico."
```

```typescript name=servindo.ts
// ilustrativo: um passo de decode lê os pesos uma vez
const passoBase = 20, passoPorChat = 0.5; // ms
for (const lote of [1, 8, 32, 64]) {
  const passo = passoBase + passoPorChat * lote;
  console.log(`lote ${String(lote).padStart(2)}: ` +
    `${(1000 / passo).toFixed(0)} tokens/s por chat, ` +
    `${((lote * 1000) / passo).toFixed(0)} no total`);
}

// pesos de um modelo de 8 bilhões de parâmetros
for (const bits of [16, 8, 4]) {
  console.log(`${bits} bits: ${(8e9 * bits) / 8 / 1e9} GB`);
}

// preço ilustrativo por milhão de tokens
const preco = { entrada: 1.0, emCache: 0.1, saida: 4.0 };
const prefixo = 5_000, novos = 1_000, resposta = 400;
const custoSaida = (resposta * preco.saida) / 1e6;
const sem = ((prefixo + novos) * preco.entrada) / 1e6 + custoSaida;
const com = (prefixo * preco.emCache) / 1e6 +
  (novos * preco.entrada) / 1e6 + custoSaida;
console.log(`sem cache: ${sem.toFixed(4)}`);
console.log(`com cache: ${com.toFixed(4)}`);
```

```output
lote  1: 49 tokens/s por chat, 49 no total
lote  8: 42 tokens/s por chat, 333 no total
lote 32: 28 tokens/s por chat, 889 no total
lote 64: 19 tokens/s por chat, 1231 no total
16 bits: 16 GB
8 bits: 8 GB
4 bits: 4 GB
sem cache: 0.0076
com cache: 0.0031
```

```notes
2 = "Ler os pesos é a parte fixa de todo passo. Cada chat a mais acrescenta só um pouco."
20 = "O cache de prefixo cobra o começo repetido por uma taxa menor. A economia só vale quando o começo é idêntico."
```

```kotlin name=servindo.kt
import java.util.Locale

fun main() {
    // ilustrativo: um passo de decode le os pesos uma vez
    val passoBase = 20.0
    val passoPorChat = 0.5 // ms
    for (lote in listOf(1, 8, 32, 64)) {
        val passo = passoBase + passoPorChat * lote
        println("lote %2d: %.0f tokens/s por chat, %.0f no total"
            .format(Locale.ROOT, lote, 1000 / passo, lote * 1000 / passo))
    }

    // pesos de um modelo de 8 bilhoes de parametros
    for (bits in listOf(16, 8, 4)) {
        println("$bits bits: ${8_000_000_000L * bits / 8 / 1_000_000_000} GB")
    }

    // preco ilustrativo por milhao de tokens
    val precoEntrada = 1.00
    val precoCache = 0.10
    val precoSaida = 4.00
    val prefixo = 5_000
    val novos = 1_000
    val resposta = 400
    val sem = (prefixo + novos) * precoEntrada / 1e6 + resposta * precoSaida / 1e6
    val com = prefixo * precoCache / 1e6 + novos * precoEntrada / 1e6 +
        resposta * precoSaida / 1e6
    println("sem cache: %.4f".format(Locale.ROOT, sem))
    println("com cache: %.4f".format(Locale.ROOT, com))
}
```

```output
lote  1: 49 tokens/s por chat, 49 no total
lote  8: 42 tokens/s por chat, 333 no total
lote 32: 28 tokens/s por chat, 889 no total
lote 64: 19 tokens/s por chat, 1231 no total
16 bits: 16 GB
8 bits: 8 GB
4 bits: 4 GB
sem cache: 0.0076
com cache: 0.0031
```

```notes
8 = "Ler os pesos é a parte fixa de todo passo. Cada chat a mais acrescenta só um pouco."
26 = "O cache de prefixo cobra o começo repetido por uma taxa menor. A economia só vale quando o começo é idêntico."
```

```csharp name=Servindo.cs
using System.Globalization;

var cultura = CultureInfo.GetCultureInfo("en-US");
// ilustrativo: um passo de decode lê os pesos uma vez
double passoBase = 20.0, passoPorChat = 0.5; // ms
foreach (var lote in (int[])[1, 8, 32, 64])
{
    var passo = passoBase + passoPorChat * lote;
    Console.WriteLine(string.Create(cultura,
        $"lote {lote,2}: {1000 / passo:F0} tokens/s por chat, "
        + $"{lote * 1000 / passo:F0} no total"));
}

// pesos de um modelo de 8 bilhões de parâmetros
foreach (var bits in (int[])[16, 8, 4])
{
    var gigabytes = 8_000_000_000L * bits / 8 / 1_000_000_000;
    Console.WriteLine($"{bits} bits: {gigabytes} GB");
}

// preço ilustrativo por milhão de tokens
double entrada = 1.00, entradaEmCache = 0.10, saida = 4.00;
int prefixo = 5_000, novos = 1_000, resposta = 400;
var cheio = (prefixo + novos) * entrada / 1e6 + resposta * saida / 1e6;
var comCache = prefixo * entradaEmCache / 1e6 + novos * entrada / 1e6
    + resposta * saida / 1e6;
Console.WriteLine(string.Create(cultura, $"sem cache: {cheio:F4}"));
Console.WriteLine(string.Create(cultura, $"com cache: {comCache:F4}"));
```

```output
lote  1: 49 tokens/s por chat, 49 no total
lote  8: 42 tokens/s por chat, 333 no total
lote 32: 28 tokens/s por chat, 889 no total
lote 64: 19 tokens/s por chat, 1231 no total
16 bits: 16 GB
8 bits: 8 GB
4 bits: 4 GB
sem cache: 0.0076
com cache: 0.0031
```

```notes
8 = "Ler os pesos é a parte fixa de cada passo. Cada chat a mais acrescenta pouco."
25 = "O cache de prefixo cobra o começo repetido por um preço menor. A economia só existe se o começo for idêntico."
```

```ruby name=servindo.rb
# ilustrativo: um passo de decode le os pesos uma vez
PASSO_BASE_MS = 20.0
POR_CHAT_MS = 0.5

[1, 8, 32, 64].each do |lote|
  passo = PASSO_BASE_MS + (POR_CHAT_MS * lote)
  puts format("lote %<lote>2d: %<cada>.0f tokens/s por chat, " \
              "%<total>.0f no total",
              lote:, cada: 1000 / passo, total: lote * 1000 / passo)
end

# pesos de um modelo de 8 bilhoes de parametros
[16, 8, 4].each do |bits|
  puts "#{bits} bits: #{8_000_000_000 * bits / 8 / 1_000_000_000} GB"
end

# preco ilustrativo por milhao de tokens
ENTRADA = 1.00
EM_CACHE = 0.10
SAIDA = 4.00
PREFIXO = 5_000
NOVO = 1_000
RESPOSTA = 400

geracao = RESPOSTA * SAIDA / 1e6
sem = ((PREFIXO + NOVO) * ENTRADA / 1e6) + geracao
com = (PREFIXO * EM_CACHE / 1e6) + (NOVO * ENTRADA / 1e6) + geracao
puts format("sem cache: %.4f", sem)
puts format("com cache: %.4f", com)
```

```output
lote  1: 49 tokens/s por chat, 49 no total
lote  8: 42 tokens/s por chat, 333 no total
lote 32: 28 tokens/s por chat, 889 no total
lote 64: 19 tokens/s por chat, 1231 no total
16 bits: 16 GB
8 bits: 8 GB
4 bits: 4 GB
sem cache: 0.0076
com cache: 0.0031
```

```notes
6 = "Ler os pesos é a parte fixa de todo passo. Cada chat a mais acrescenta só um pouco."
27 = "O cache de prefixo cobra o começo repetido por uma taxa menor. A economia só vale quando o começo é idêntico."
```

## trap-prompt.java

{{quiz:c5-trap-1}}

## incident-throughput.log

{{quiz:c5-incident-1}}
