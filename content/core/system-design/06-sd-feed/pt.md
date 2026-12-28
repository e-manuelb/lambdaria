+++
title = "Feed de notícias"
npc = "Urbanista Abigail Praça"
hello = [
  "Bem-vindo ao bairro do feed. Cada post é um panfleto.",
  "Panfleto de vizinho vai em cada caixa de correio. O da estrela, não: fica no mural da praça.",
]
after = "Caixa de correio cheia a gente esvazia pelo fundo, nunca pela frente."

[techniques.celebrity-hybrid-feed]
name = "Celebridade puxada na leitura"
desc = "Push para contas comuns; acima do limite de seguidores, os posts são buscados na leitura e juntados à timeline."

[techniques.trimmed-timeline]
name = "Timeline aparada, só ids"
desc = "A timeline guarda só os ids mais recentes e corta os mais antigos a cada inserção; o corpo vem na hidratação."

[techniques.hysteresis]
name = "Dois limites para trocar"
desc = "Vira pull acima de 1 milhão e só volta a push abaixo de 800 mil, para a conta na linha não ficar trocando."
+++

# Pagar na escrita ou na leitura

- A pergunta do feed é quando a lista é montada: ao publicar (push) ou ao abrir o app (pull).
- Push custa posts × seguidores; pull custa aberturas × seguidos. Pago onde a operação é rara.
- Com 20 leituras para cada escrita, o padrão é push, e a consistência eventual aceita o atraso de segundos.

## ideia.md

```md
# Feed: quando montar a lista?
- O feed é a lista dos posts recentes de quem você segue, do mais novo ao mais antigo.
- **Push** (fan-out na escrita): ao publicar, copia o id do post para a timeline de cada seguidor.
- **Pull** (fan-out na leitura): ao abrir, busca os posts de cada pessoa seguida e junta tudo.
- Aviso de professor: ou uma cópia na mochila de cada aluno (push), ou escrito no quadro (pull).
- Os requisitos permitem o push: p99 abaixo de 200 ms na leitura da **API** (Application Programming Interface, Interface de Programação de Aplicações) e post chegando segundos depois.
```

```panel
kind = "bars"
title = "Operações por segundo, 200 seguidores em média"
caption = "200 milhões de usuários por dia: ~46 mil aberturas/s contra 2.300 posts/s."
unit = "ops/s"
items = [
  { label = "push: escrita", value = 460000.0, color = "acento", text = "460 mil" },
  { label = "push: leitura", value = 46000.0, color = "ok", text = "46 mil" },
  { label = "pull: escrita", value = 2300.0, color = "ok", text = "2,3 mil" },
  { label = "pull: leitura", value = 9200000.0, color = "erro", text = "9,2 milhões" },
]
```

## CustoDoFeed.java

```java
public class CustoDoFeed {
    public static void main(String[] args) {
        long posts = 2_300;      // posts por segundo
        long aberturas = 46_000; // aberturas do feed/s
        long seguidores = 200;   // em media
        long razao = aberturas / posts;

        // push: o id vai para cada timeline
        long pushEscritas = posts * seguidores;
        // pull: cada abertura busca cada seguido
        long pullLeituras = aberturas * seguidores;

        System.out.println("push: " + pushEscritas
            + " escritas/s, " + aberturas
            + " leituras/s");
        System.out.println("pull: " + posts
            + " escritas/s, " + pullLeituras
            + " leituras/s");
        System.out.println("leitura por escrita: "
            + razao + "x");
    }
}
```

```output
push: 460000 escritas/s, 46000 leituras/s
pull: 2300 escritas/s, 9200000 leituras/s
leitura por escrita: 20x
```

```notes
6 = "Abrir o feed é 20x mais frequente que postar."
9 = "Push: 2.300 × 200 = 460 mil inserções/s, no lado raro."
11 = "Pull: 46 mil × 200 = 9,2 milhões de buscas/s, no lado frequente."
```

```python name=custo_do_feed.py
posts = 2_300  # posts por segundo
aberturas = 46_000  # aberturas do feed/s
seguidores = 200  # em média
razao = aberturas // posts

# push: o id vai para cada timeline
push_escritas = posts * seguidores
# pull: cada abertura busca cada seguido
pull_leituras = aberturas * seguidores

print(f"push: {push_escritas} escritas/s, "
      f"{aberturas} leituras/s")
print(f"pull: {posts} escritas/s, "
      f"{pull_leituras} leituras/s")
print(f"leitura por escrita: {razao}x")
```

```output
push: 460000 escritas/s, 46000 leituras/s
pull: 2300 escritas/s, 9200000 leituras/s
leitura por escrita: 20x
```

```notes
4 = "Abrir o feed é 20x mais frequente que postar."
7 = "Push: 2.300 × 200 = 460 mil inserções/s, no lado raro."
9 = "Pull: 46 mil × 200 = 9,2 milhões de buscas/s, no lado frequente."
```

```typescript name=custo-do-feed.ts
const posts = 2_300; // posts por segundo
const aberturas = 46_000; // aberturas do feed/s
const seguidores = 200; // em média
const razao = Math.floor(aberturas / posts);

// push: o id vai para cada timeline
const pushEscritas = posts * seguidores;
// pull: cada abertura busca cada seguido
const pullLeituras = aberturas * seguidores;

console.log(
  `push: ${pushEscritas} escritas/s, ${aberturas} leituras/s`,
);
console.log(
  `pull: ${posts} escritas/s, ${pullLeituras} leituras/s`,
);
console.log(`leitura por escrita: ${razao}x`);
```

```output
push: 460000 escritas/s, 46000 leituras/s
pull: 2300 escritas/s, 9200000 leituras/s
leitura por escrita: 20x
```

```notes
4 = "Abrir o feed é 20x mais frequente que postar."
7 = "Push: 2.300 × 200 = 460 mil inserções/s, no lado raro."
9 = "Pull: 46 mil × 200 = 9,2 milhões de buscas/s, no lado frequente."
```

```kotlin name=custoDoFeed.kt
fun main() {
    val posts = 2_300L // posts por segundo
    val aberturas = 46_000L // aberturas do feed/s
    val seguidores = 200L // em média
    val razao = aberturas / posts

    // push: o id vai para cada timeline
    val pushEscritas = posts * seguidores
    // pull: cada abertura busca cada seguido
    val pullLeituras = aberturas * seguidores

    println("push: $pushEscritas escritas/s, " +
        "$aberturas leituras/s")
    println("pull: $posts escritas/s, " +
        "$pullLeituras leituras/s")
    println("leitura por escrita: ${razao}x")
}
```

```output
push: 460000 escritas/s, 46000 leituras/s
pull: 2300 escritas/s, 9200000 leituras/s
leitura por escrita: 20x
```

```notes
5 = "Abrir o feed é 20x mais frequente que postar."
8 = "Push: 2.300 × 200 = 460 mil inserções/s, no lado raro."
10 = "Pull: 46 mil × 200 = 9,2 milhões de buscas/s, no lado frequente."
```

```go name=custo_do_feed.go
package main

import "fmt"

func main() {
	posts := 2_300      // posts por segundo
	aberturas := 46_000 // aberturas do feed/s
	seguidores := 200   // em média
	razao := aberturas / posts

	// push: o id vai para cada timeline
	pushEscritas := posts * seguidores
	// pull: cada abertura busca cada seguido
	pullLeituras := aberturas * seguidores

	fmt.Printf("push: %d escritas/s, %d leituras/s\n",
		pushEscritas, aberturas)
	fmt.Printf("pull: %d escritas/s, %d leituras/s\n",
		posts, pullLeituras)
	fmt.Printf("leitura por escrita: %dx\n", razao)
}
```

```output
push: 460000 escritas/s, 46000 leituras/s
pull: 2300 escritas/s, 9200000 leituras/s
leitura por escrita: 20x
```

```notes
9 = "Abrir o feed é 20x mais frequente que postar."
12 = "Push: 2.300 × 200 = 460 mil inserções/s, no lado raro."
14 = "Pull: 46 mil × 200 = 9,2 milhões de buscas/s, no lado frequente."
```

```ruby name=custo_do_feed.rb
posts = 2_300      # posts por segundo
aberturas = 46_000 # aberturas do feed/s
seguidores = 200   # em media
razao = aberturas / posts

# push: o id vai para cada timeline
escritas_push = posts * seguidores
# pull: cada abertura busca cada seguido
leituras_pull = aberturas * seguidores

puts "push: #{escritas_push} escritas/s, " \
     "#{aberturas} leituras/s"
puts "pull: #{posts} escritas/s, " \
     "#{leituras_pull} leituras/s"
puts "leitura por escrita: #{razao}x"
```

```output
push: 460000 escritas/s, 46000 leituras/s
pull: 2300 escritas/s, 9200000 leituras/s
leitura por escrita: 20x
```

```notes
4 = "Abrir o feed é 20x mais frequente que postar."
7 = "Push: 2.300 × 200 = 460 mil inserções/s, no lado raro."
9 = "Pull: 46 mil × 200 = 9,2 milhões de buscas/s, no lado frequente."
```

```csharp name=custo_do_feed.cs
long posts = 2_300;      // posts por segundo
long aberturas = 46_000; // aberturas de feed/s
long seguidores = 200;   // em média
var razao = aberturas / posts;

// push: o id vai para cada timeline
var escritasPush = posts * seguidores;
// pull: cada abertura busca cada seguido
var leiturasPull = aberturas * seguidores;

Console.WriteLine($"push: {escritasPush} escritas/s, "
    + $"{aberturas} leituras/s");
Console.WriteLine($"pull: {posts} escritas/s, "
    + $"{leiturasPull} leituras/s");
Console.WriteLine($"leituras por escrita: {razao}x");
```

```output
push: 460000 escritas/s, 46000 leituras/s
pull: 2300 escritas/s, 9200000 leituras/s
leituras por escrita: 20x
```

```notes
4 = "Abrir o feed é 20x mais frequente que postar."
7 = "Push: 2.300 × 200 = 460 mil inserções/s, no lado raro."
9 = "Pull: 46 mil × 200 = 9,2 milhões de buscas/s, no lado frequente."
```

# A celebridade e o híbrido

- O custo do push é proporcional aos seguidores: uma conta de 50 milhões vira 50 milhões de inserções.
- O híbrido faz push para contas comuns e pull só para as acima de um limite, que é parâmetro ajustável.
- Dois limites (1 milhão para virar pull, 800 mil para voltar) evitam a troca de modo a cada seguidor.

## ideia.md

```md
# Celebridade: o push não escala com seguidores
- Um post de quem tem 50 milhões vira 50 milhões de inserções.
- A 100 mil inserções/s, o último fã vê o post 500 s depois do primeiro.
- **Híbrido**: push para contas comuns, pull só acima de um limite. O leitor junta a timeline pronta com os posts recentes das ~10 celebridades que segue.
- As listas das celebridades são **chaves quentes**: ficam em cache, replicadas em vários nós.
```

```panel
kind = "flow"
title = "O que acontece ao publicar"
steps = [
  "Publica o post",
  "Passa do limite?",
  "Sim: só grava",
  "Não: fan-out",
]
```

## FeedHibrido.java

```java
import java.util.Map;
import java.util.TreeMap;

public class FeedHibrido {
    static final long LIMITE = 1_000_000;
    static final long VOLTA = 800_000;
    static final long RITMO = 100_000; // ins./s

    public static void main(String[] args) {
        var autores = new TreeMap<>(Map.of(
            "ana", 200L, "bia", 350L,
            "cantora", 50_000_000L));
        long push = 0, hibrido = 0;
        for (long seg : autores.values()) {
            push += seg;
            if (seg < LIMITE) hibrido += seg;
        }
        System.out.println("so push: " + push);
        System.out.println("hibrido: " + hibrido);
        System.out.println("ultimo fa, so push: "
            + autores.get("cantora") / RITMO + " s");
        // histerese: dois limites, sem pisca-pisca
        boolean pull = false;
        for (long s : new long[]{990_000, 1_010_000,
                950_000, 1_001_000, 790_000}) {
            if (!pull && s > LIMITE) pull = true;
            else if (pull && s < VOLTA) pull = false;
            System.out.println(s + " -> "
                + (pull ? "pull" : "push"));
        }
    }
}
```

```output
so push: 50000550
hibrido: 550
ultimo fa, so push: 500 s
990000 -> push
1010000 -> pull
950000 -> pull
1001000 -> pull
790000 -> push
```

```notes
7 = "Ilustrativo: 100 mil inserções por segundo no total, com poucos consumidores no post."
22 = "Um limite só faz pisca-pisca: perto de 1 milhão, a conta trocaria de modo a cada seguidor."
27 = "Só volta a push abaixo de 800 mil, não de 1 milhão."
```

```python name=feed_hibrido.py
LIMITE = 1_000_000
VOLTA = 800_000
RITMO = 100_000  # ins./s

autores = {"ana": 200, "bia": 350, "cantora": 50_000_000}
push = sum(autores.values())
hibrido = sum(s for s in autores.values() if s < LIMITE)
print(f"só push: {push}")
print(f"híbrido: {hibrido}")
print(f"último fã, só push: "
      f"{autores['cantora'] // RITMO} s")

# histerese: dois limites, sem pisca-pisca
pull = False
for s in (990_000, 1_010_000, 950_000,
          1_001_000, 790_000):
    if not pull and s > LIMITE:
        pull = True
    elif pull and s < VOLTA:
        pull = False
    print(f"{s} -> {'pull' if pull else 'push'}")
```

```output
só push: 50000550
híbrido: 550
último fã, só push: 500 s
990000 -> push
1010000 -> pull
950000 -> pull
1001000 -> pull
790000 -> push
```

```notes
3 = "Ilustrativo: 100 mil inserções por segundo no total, com poucos consumidores no post."
17 = "Um limite só faz pisca-pisca: perto de 1 milhão, a conta trocaria de modo a cada seguidor."
19 = "Só volta a push abaixo de 800 mil, não de 1 milhão."
```

```typescript name=feed-hibrido.ts
const LIMITE = 1_000_000;
const VOLTA = 800_000;
const RITMO = 100_000; // ins./s

const autores = new Map([
  ["ana", 200],
  ["bia", 350],
  ["cantora", 50_000_000],
]);
const contagens = [...autores.values()];
const somar = (xs: number[]): number =>
  xs.reduce((total, x) => total + x, 0);
console.log(`só push: ${somar(contagens)}`);
const comuns = contagens.filter((n) => n < LIMITE);
console.log(`híbrido: ${somar(comuns)}`);
const ultimo = autores.get("cantora")! / RITMO;
console.log(`último fã, só push: ${ultimo} s`);

// histerese: dois limites, sem pisca-pisca
let pull = false;
for (const s of [
  990_000, 1_010_000, 950_000, 1_001_000, 790_000,
]) {
  if (!pull && s > LIMITE) pull = true;
  else if (pull && s < VOLTA) pull = false;
  console.log(`${s} -> ${pull ? "pull" : "push"}`);
}
```

```output
só push: 50000550
híbrido: 550
último fã, só push: 500 s
990000 -> push
1010000 -> pull
950000 -> pull
1001000 -> pull
790000 -> push
```

```notes
3 = "Ilustrativo: 100 mil inserções por segundo no total, com poucos consumidores no post."
24 = "Um limite só faz pisca-pisca: perto de 1 milhão, a conta trocaria de modo a cada seguidor."
25 = "Só volta a push abaixo de 800 mil, não de 1 milhão."
```

```kotlin name=feedHibrido.kt
const val LIMITE = 1_000_000L
const val VOLTA = 800_000L
const val RITMO = 100_000L // ins./s

fun main() {
    val autores = mapOf(
        "ana" to 200L, "bia" to 350L,
        "cantora" to 50_000_000L)
    val push = autores.values.sum()
    val hibrido = autores.values.filter { it < LIMITE }.sum()
    println("só push: $push")
    println("híbrido: $hibrido")
    println("último fã, só push: " +
        "${autores.getValue("cantora") / RITMO} s")
    // histerese: dois limites, sem pisca-pisca
    var pull = false
    val medidas = longArrayOf(990_000, 1_010_000,
        950_000, 1_001_000, 790_000)
    for (s in medidas) {
        pull = if (pull) s >= VOLTA else s > LIMITE
        println("$s -> ${if (pull) "pull" else "push"}")
    }
}
```

```output
só push: 50000550
híbrido: 550
último fã, só push: 500 s
990000 -> push
1010000 -> pull
950000 -> pull
1001000 -> pull
790000 -> push
```

```notes
3 = "Ilustrativo: 100 mil inserções por segundo no total, com poucos consumidores no post."
16 = "Um limite só faz pisca-pisca: perto de 1 milhão, a conta trocaria de modo a cada seguidor."
20 = "Só volta a push abaixo de 800 mil, não de 1 milhão."
```

```go name=feed_hibrido.go
package main

import "fmt"

const (
	limite = 1_000_000
	volta  = 800_000
	ritmo  = 100_000 // ins./s
)

type autor struct {
	nome       string
	seguidores int
}

func main() {
	cantora := autor{"cantora", 50_000_000}
	autores := []autor{
		{"ana", 200}, {"bia", 350}, cantora}
	push, hibrido := 0, 0
	for _, a := range autores {
		push += a.seguidores
		if a.seguidores < limite {
			hibrido += a.seguidores
		}
	}
	fmt.Println("so push:", push)
	fmt.Println("hibrido:", hibrido)
	fmt.Printf("ultimo fa, so push: %d s\n",
		cantora.seguidores/ritmo)
	// histerese: dois limites, sem pisca-pisca
	pull := false
	for _, s := range []int{990_000, 1_010_000,
		950_000, 1_001_000, 790_000} {
		if !pull && s > limite {
			pull = true
		} else if pull && s < volta {
			pull = false
		}
		modo := "push"
		if pull {
			modo = "pull"
		}
		fmt.Println(s, "->", modo)
	}
}
```

```output
so push: 50000550
hibrido: 550
ultimo fa, so push: 500 s
990000 -> push
1010000 -> pull
950000 -> pull
1001000 -> pull
790000 -> push
```

```notes
8 = "Ilustrativo: 100 mil inserções por segundo no total, com poucos consumidores no post."
35 = "Um limite só faz pisca-pisca: perto de 1 milhão, a conta trocaria de modo a cada seguidor."
37 = "Só volta a push abaixo de 800 mil, não de 1 milhão."
```

```ruby name=feed_hibrido.rb
LIMITE = 1_000_000
VOLTA = 800_000
RITMO = 100_000 # ins./s

autores = {
  "ana" => 200, "bia" => 350, "cantora" => 50_000_000
}
puts "so push: #{autores.values.sum}"
puts "hibrido: #{autores.values.select { it < LIMITE }.sum}"
puts "ultimo fa, so push: #{autores["cantora"] / RITMO} s"

# histerese: dois limites, sem pisca-pisca
pull = false
totais = [990_000, 1_010_000, 950_000,
          1_001_000, 790_000]
totais.each do |seguidores|
  if !pull && seguidores > LIMITE
    pull = true
  elsif pull && seguidores < VOLTA
    pull = false
  end
  puts "#{seguidores} -> #{pull ? "pull" : "push"}"
end
```

```output
so push: 50000550
hibrido: 550
ultimo fa, so push: 500 s
990000 -> push
1010000 -> pull
950000 -> pull
1001000 -> pull
790000 -> push
```

```notes
3 = "Ilustrativo: 100 mil inserções por segundo no total, com poucos consumidores no post."
17 = "Um limite só faz pisca-pisca: perto de 1 milhão, a conta trocaria de modo a cada seguidor."
19 = "Só volta a push abaixo de 800 mil, não de 1 milhão."
```

```csharp name=feed_hibrido.cs
const long Limite = 1_000_000;
const long Volta = 800_000;
const long Taxa = 100_000; // ins./s

var autores = new SortedDictionary<string, long>
{
    ["ana"] = 200,
    ["bia"] = 350,
    ["cantora"] = 50_000_000,
};
long push = 0, hibrido = 0;
foreach (var segs in autores.Values)
{
    push += segs;
    if (segs < Limite) hibrido += segs;
}
Console.WriteLine($"só push: {push}");
Console.WriteLine($"híbrido: {hibrido}");
Console.WriteLine("último fã, só push: "
    + $"{autores["cantora"] / Taxa} s");
// histerese: dois limites, sem pisca
var pull = false;
foreach (var s in new long[]
    { 990_000, 1_010_000, 950_000, 1_001_000, 790_000 })
{
    if (!pull && s > Limite) pull = true;
    else if (pull && s < Volta) pull = false;
    Console.WriteLine($"{s} -> {(pull ? "pull" : "push")}");
}
```

```output
só push: 50000550
híbrido: 550
último fã, só push: 500 s
990000 -> push
1010000 -> pull
950000 -> pull
1001000 -> pull
790000 -> push
```

```notes
3 = "Ilustrativo: 100 mil inserções por segundo no total, com poucos consumidores no post."
26 = "Um limite só faz pisca-pisca: perto de 1 milhão, a conta trocaria de modo a cada seguidor."
27 = "Só volta a push abaixo de 800 mil, não de 1 milhão."
```

## armadilha.java

{{quiz:c2-trap-1}}

# A timeline: só ids, aparada e derivada

- A timeline guarda só os ~800 ids mais recentes, apara a cada inserção e o corpo do post vem depois, em lote.
- O Redis cabe porque a estrutura é compacta: LIST ocupa ~10x menos que ZSET, e só quem está ativo tem timeline.
- É dado derivado: se o Redis perde um shard, o feed é montado na leitura e a timeline é refeita no 1º acesso.

## ideia.md

```md
# A timeline guarda ids, não posts
- Só os ~800 ids mais recentes, aparados a cada inserção: `ZADD` e `ZREMRANGEBYRANK 0 -801`.
- O corpo do post e os contadores vêm depois, numa busca em lote no cache de posts: a **hidratação**.
- Timeline é dado **derivado**. A verdade são os posts e quem segue quem.
- Se um shard do Redis cai, só se perde velocidade. A reconstrução limita quantas rodam juntas, para não derrubar o banco de posts.
```

```panel
kind = "table"
title = "Memória por timeline de 800 ids"
caption = "Medido com MEMORY USAGE no Redis 7. Por isso: só quem está ativo tem timeline, ela é curta e compacta."
header = ["Estrutura", "Por usuário", "200 milhões"]
rows = [
  ["ZSET", "~84 KB", "~17 TB"],
  ["LIST", "~8 KB", "~1,7 TB"],
  ["ZSET até 128 membros", "~3 KB", "só se for curta"],
]
```

## JuntarFeed.java

```java
import java.util.*;

public class JuntarFeed {
    record Fonte(Iterator<Integer> it, int atual) {}

    public static void main(String[] args) {
        var listas = List.of(
            List.of(90, 70, 50, 30), // timeline pronta
            List.of(95, 60),         // celebridade A
            List.of(80, 70));        // celebridade B
        // heap: o id maior (mais novo) sai primeiro
        var heap = new PriorityQueue<Fonte>(
            (x, y) -> y.atual() - x.atual());
        for (var l : listas) {
            var it = l.iterator();
            heap.add(new Fonte(it, it.next()));
        }
        var vistos = new HashSet<Integer>();
        var feed = new ArrayList<Integer>();
        while (feed.size() < 5 && !heap.isEmpty()) {
            var f = heap.poll();
            if (!vistos.add(f.atual()))
                System.out.println("repetido descartado: "
                    + f.atual());
            else feed.add(f.atual());
            if (f.it().hasNext()) {
                int prox = f.it().next();
                heap.add(new Fonte(f.it(), prox));
            }
        }
        System.out.println("feed: " + feed);
    }
}
```

```output
repetido descartado: 70
feed: [95, 90, 80, 70, 60]
```

```notes
12 = "Juntar k listas ordenadas com um heap custa O(n log k), sem reordenar tudo."
18 = "O post empurrado antes da troca de modo pode chegar também pela celebridade: o Set descarta o repetido."
```

```python name=juntar_feed.py
from heapq import merge

listas = [
    [90, 70, 50, 30],  # timeline pronta
    [95, 60],  # celebridade A
    [80, 70],  # celebridade B
]

vistos: set[int] = set()
feed: list[int] = []
# merge preguiçoso: o id maior (mais novo) sai primeiro
for post in merge(*listas, reverse=True):
    if post in vistos:
        print(f"repetido descartado: {post}")
        continue
    vistos.add(post)
    feed.append(post)
    if len(feed) == 5:
        break
print(f"feed: {feed}")
```

```output
repetido descartado: 70
feed: [95, 90, 80, 70, 60]
```

```notes
12 = "O `heapq.merge` junta k listas ordenadas com um heap: cada item custa O(log k), sem reordenar tudo."
13 = "O post empurrado antes da troca de modo pode chegar também pela celebridade: o set descarta o repetido."
```

```typescript name=juntar-feed.ts
const listas = [
  [90, 70, 50, 30], // timeline pronta
  [95, 60], // celebridade A
  [80, 70], // celebridade B
];

// merge preguiçoso: o id maior (mais novo) sai primeiro
function* juntar(fontes: number[][]): Generator<number> {
  const proximo = fontes.map(() => 0);
  const frente = (i: number): number =>
    fontes[i][proximo[i]] ?? -Infinity;
  while (true) {
    let maior = 0;
    for (let i = 1; i < fontes.length; i++) {
      if (frente(i) > frente(maior)) maior = i;
    }
    if (frente(maior) === -Infinity) return;
    yield frente(maior);
    proximo[maior]++;
  }
}

const vistos = new Set<number>();
const feed: number[] = [];
for (const post of juntar(listas)) {
  if (vistos.has(post)) {
    console.log(`repetido descartado: ${post}`);
    continue;
  }
  vistos.add(post);
  feed.push(post);
  if (feed.length === 5) break;
}
console.log(`feed: ${feed.join(", ")}`);
```

```output
repetido descartado: 70
feed: 95, 90, 80, 70, 60
```

```notes
14 = "O JavaScript não tem heap pronto. Olhar k frentes custa O(k) por item, bom para ~10 listas; com muitas, use um heap: O(log k)."
26 = "O post empurrado antes da troca de modo pode chegar também pela celebridade: o Set descarta o repetido."
```

```kotlin name=juntarFeed.kt
import java.util.PriorityQueue

class Fonte(val atual: Int, val resto: Iterator<Int>)

fun main() {
    val listas = listOf(
        listOf(90, 70, 50, 30), // timeline pronta
        listOf(95, 60), // celebridade A
        listOf(80, 70)) // celebridade B
    // heap: o id maior (mais novo) sai primeiro
    val heap = PriorityQueue<Fonte>(
        compareByDescending { it.atual })
    for (lista in listas) {
        val it = lista.iterator()
        heap += Fonte(it.next(), it)
    }
    val vistos = mutableSetOf<Int>()
    val feed = mutableListOf<Int>()
    while (feed.size < 5 && heap.isNotEmpty()) {
        val f = heap.remove()
        if (vistos.add(f.atual)) feed += f.atual
        else println("repetido descartado: ${f.atual}")
        if (f.resto.hasNext())
            heap += Fonte(f.resto.next(), f.resto)
    }
    println("feed: $feed")
}
```

```output
repetido descartado: 70
feed: [95, 90, 80, 70, 60]
```

```notes
12 = "Juntar k listas ordenadas com um heap custa O(n log k), sem reordenar tudo."
21 = "O post empurrado antes da troca de modo pode chegar também pela celebridade: o Set descarta o repetido."
```

```go name=juntar_feed.go
package main

import (
	"container/heap"
	"fmt"
)

// max-heap: a lista com o id mais novo no topo
type fontes [][]int

func (f fontes) Len() int           { return len(f) }
func (f fontes) Less(i, j int) bool { return f[i][0] > f[j][0] }
func (f fontes) Swap(i, j int)      { f[i], f[j] = f[j], f[i] }
func (f *fontes) Push(x any)        { *f = append(*f, x.([]int)) }
func (f *fontes) Pop() any {
	antigo := *f
	ultimo := antigo[len(antigo)-1]
	*f = antigo[:len(antigo)-1]
	return ultimo
}

func main() {
	h := &fontes{
		{90, 70, 50, 30}, // timeline pronta
		{95, 60},         // celebridade A
		{80, 70},         // celebridade B
	}
	heap.Init(h)
	vistos := map[int]bool{}
	var feed []int
	for len(feed) < 5 && h.Len() > 0 {
		lista := heap.Pop(h).([]int)
		id := lista[0]
		if vistos[id] {
			fmt.Println("repetido descartado:", id)
		} else {
			vistos[id] = true
			feed = append(feed, id)
		}
		if len(lista) > 1 {
			heap.Push(h, lista[1:])
		}
	}
	fmt.Println("feed:", feed)
}
```

```output
repetido descartado: 70
feed: [95 90 80 70 60]
```

```notes
28 = "Juntar k listas ordenadas com um heap custa O(n log k), sem reordenar tudo."
34 = "O post empurrado antes da troca de modo pode chegar também pela celebridade: o map descarta o repetido."
```

```ruby name=juntar_feed.rb
listas = [
  [90, 70, 50, 30], # timeline pronta
  [95, 60],         # celebridade A
  [80, 70]          # celebridade B
]
vistos = Set.new
feed = []
while feed.size < 5
  # a lista com o topo mais novo (id maior)
  nova = listas.reject(&:empty?).max_by(&:first)
  break unless nova

  id = nova.shift
  if vistos.add?(id)
    feed << id
  else
    puts "repetido descartado: #{id}"
  end
end
puts "feed: #{feed}"
```

```output
repetido descartado: 70
feed: [95, 90, 80, 70, 60]
```

```notes
10 = "A biblioteca padrão do Ruby não tem heap: `max_by` nos k topos custa O(k) por id. Basta para ~10 listas; para muitas, use um heap."
14 = "`add?` devolve nil se o id já está lá: o post empurrado antes da troca de modo também chega pela celebridade."
```

```csharp name=juntar_feed.cs
int[][] listas =
[
    [90, 70, 50, 30], // timeline pronta
    [95, 60],         // celebridade A
    [80, 70],         // celebridade B
];
// min-heap: prioridade -id, o mais novo sai primeiro
var heap = new PriorityQueue<IEnumerator<int>, int>();
foreach (var lista in listas)
{
    var it = ((IEnumerable<int>)lista).GetEnumerator();
    it.MoveNext();
    heap.Enqueue(it, -it.Current);
}
var vistos = new HashSet<int>();
var feed = new List<int>();
while (feed.Count < 5 && heap.Count > 0)
{
    var it = heap.Dequeue();
    if (!vistos.Add(it.Current))
        Console.WriteLine($"repetido descartado: {it.Current}");
    else feed.Add(it.Current);
    if (it.MoveNext()) heap.Enqueue(it, -it.Current);
}
Console.WriteLine($"feed: [{string.Join(", ", feed)}]");
```

```output
repetido descartado: 70
feed: [95, 90, 80, 70, 60]
```

```notes
8 = "A `PriorityQueue` tira primeiro a menor prioridade, por isso o id entra negado. Juntar k listas ordenadas assim custa O(n log k), sem reordenar tudo."
20 = "O post empurrado antes da troca de modo pode chegar também pela celebridade: o `HashSet` descarta o repetido."
```

## incidente-timeline.log

{{quiz:c3-incident-1}}

# Publicar sem travar, paginar sem repetir

- Quem publica grava o post e um evento; workers fazem o fan-out em lotes de 1.000, dimensionados pelo pico.
- Seguir pede backfill dos últimos N posts; deixar de seguir filtra na leitura e limpa de forma assíncrona.
- OFFSET repete posts num feed que muda; o cursor é o id do último post visto, com Slice no Spring Data.

## ideia.md

```md
# Publicar sem travar
- A API grava o post e publica um evento no Kafka. Quem publica não espera a entrega.
- Workers leem os seguidores em páginas de mil e inserem os ids em lote, com pipeline no Redis.
- Dimensione os workers pelo pico, não pela média: senão o atraso vira minutos.
- Seguir: o push só cobre o futuro, então um job de backfill insere os últimos N posts.
- Deixar de seguir: a leitura filtra pelo conjunto atual e a limpeza é assíncrona.
```

```notes
3 = "No Kafka, a chave da mensagem decide a partição, e cada partição é lida por um só consumidor do grupo de cada vez."
```

```panel
kind = "flow"
title = "O caminho da escrita"
caption = "Leitura: timeline + celebridades, hidratação, página."
steps = [
  "Publicar",
  "Posts (banco)",
  "evento no Kafka",
  "workers",
  "timelines no Redis",
]
```

## incidente-particao.log

{{quiz:c4-incident-1}}

## PaginaOffset.java

```java
import java.util.*;

public class PaginaOffset {
    // ids crescem com o tempo; o mais novo vem primeiro
    static List<Integer> feed = new ArrayList<>();

    static List<Integer> offset(int off) {
        return List.copyOf(feed.subList(off, off + 20));
    }

    static List<Integer> cursor(int ultimo) {
        return feed.stream().filter(id -> id < ultimo)
            .limit(20).toList();
    }

    static List<Integer> repetidos(List<Integer> a,
            List<Integer> b) {
        return b.stream().filter(a::contains).toList();
    }

    public static void main(String[] args) {
        for (int id = 100; id >= 61; id--) feed.add(id);
        var p1 = offset(0);
        for (int id = 101; id <= 103; id++)
            feed.add(0, id); // chegam 3 posts novos
        var p2 = offset(20);
        var c2 = cursor(p1.get(19));
        System.out.println("offset: repetidos "
            + repetidos(p1, p2));
        System.out.println("cursor: repetidos "
            + repetidos(p1, c2));
    }
}
```

```output
offset: repetidos [83, 82, 81]
cursor: repetidos []
```

```notes
26 = "A página 1 tem os ids 100 a 81. Com 3 posts novos no topo, o OFFSET 20 começa três posições antes."
27 = "Em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada): `WHERE id < :ultimoVisto`. No Spring Data, `Slice<Post> findByIdLessThanOrderByIdDesc`, sem o COUNT que o Page faz."
```

```python name=pagina_offset.py
# ids crescem com o tempo; o mais novo vem primeiro
feed = list(range(100, 60, -1))


def por_offset(off: int) -> list[int]:
    return feed[off:off + 20]


def por_cursor(ultimo: int) -> list[int]:
    return [i for i in feed if i < ultimo][:20]


def repetidos(a: list[int], b: list[int]) -> list[int]:
    return [i for i in b if i in a]


p1 = por_offset(0)
for i in range(101, 104):
    feed.insert(0, i)  # chegam 3 posts novos
p2 = por_offset(20)
c2 = por_cursor(p1[-1])
print(f"offset: repetidos {repetidos(p1, p2)}")
print(f"cursor: repetidos {repetidos(p1, c2)}")
```

```output
offset: repetidos [83, 82, 81]
cursor: repetidos []
```

```notes
20 = "A página 1 tem os ids 100 a 81. Com 3 posts novos no topo, o offset 20 começa três posições antes."
21 = "Em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada): `WHERE id < :ultimo_visto ORDER BY id DESC LIMIT 20`, sem COUNT."
```

```typescript name=pagina-offset.ts
// ids crescem com o tempo; o mais novo vem primeiro
const feed = Array.from({ length: 40 }, (_, i) => 100 - i);

const porOffset = (off: number): number[] =>
  feed.slice(off, off + 20);
const porCursor = (ultimo: number): number[] =>
  feed.filter((id) => id < ultimo).slice(0, 20);
const repetidos = (a: number[], b: number[]): number[] => {
  const primeira = new Set(a);
  return b.filter((id) => primeira.has(id));
};

const p1 = porOffset(0);
for (const id of [101, 102, 103]) {
  feed.unshift(id); // chegam 3 posts novos
}
const p2 = porOffset(20);
const c2 = porCursor(p1.at(-1)!);
console.log(
  `offset: repetidos ${JSON.stringify(repetidos(p1, p2))}`,
);
console.log(
  `cursor: repetidos ${JSON.stringify(repetidos(p1, c2))}`,
);
```

```output
offset: repetidos [83,82,81]
cursor: repetidos []
```

```notes
17 = "A página 1 tem os ids 100 a 81. Com 3 posts novos no topo, o offset 20 começa três posições antes."
18 = "Em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada): `WHERE id < $1 ORDER BY id DESC LIMIT 20`, sem COUNT."
```

```kotlin name=paginaOffset.kt
// ids crescem com o tempo; o mais novo vem primeiro
val feed = (100 downTo 61).toMutableList()

fun offset(inicio: Int): List<Int> =
    feed.subList(inicio, inicio + 20).toList()

fun cursor(ultimo: Int): List<Int> =
    feed.filter { it < ultimo }.take(20)

fun main() {
    val p1 = offset(0)
    for (id in 101..103)
        feed.add(0, id) // chegam 3 posts novos
    val p2 = offset(20)
    val c2 = cursor(p1.last())
    println("offset: repetidos ${p2.filter { it in p1 }}")
    println("cursor: repetidos ${c2.filter { it in p1 }}")
}
```

```output
offset: repetidos [83, 82, 81]
cursor: repetidos []
```

```notes
7 = "Em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada): `WHERE id < :ultimoVisto`. No Spring Data, `Slice<Post> findByIdLessThanOrderByIdDesc`, sem o COUNT que o Page faz."
14 = "A página 1 tem os ids 100 a 81. Com 3 posts novos no topo, o OFFSET 20 começa três posições antes."
```

```go name=pagina_offset.go
package main

import (
	"fmt"
	"slices"
)

// ids crescem com o tempo; o mais novo vem primeiro
var feed []int

func offset(off int) []int {
	return slices.Clone(feed[off : off+20])
}

func cursor(ultimo int) []int {
	var pagina []int
	for _, id := range feed {
		if id < ultimo && len(pagina) < 20 {
			pagina = append(pagina, id)
		}
	}
	return pagina
}

func repetidos(a, b []int) []int {
	var saida []int
	for _, id := range b {
		if slices.Contains(a, id) {
			saida = append(saida, id)
		}
	}
	return saida
}

func main() {
	for id := 100; id >= 61; id-- {
		feed = append(feed, id)
	}
	p1 := offset(0)
	for id := 101; id <= 103; id++ {
		feed = slices.Insert(feed, 0, id) // 3 posts novos
	}
	p2 := offset(20)
	c2 := cursor(p1[19])
	fmt.Println("offset: repetidos", repetidos(p1, p2))
	fmt.Println("cursor: repetidos", repetidos(p1, c2))
}
```

```output
offset: repetidos [83 82 81]
cursor: repetidos []
```

```notes
43 = "A página 1 tem os ids 100 a 81. Com 3 posts novos no topo, o OFFSET 20 começa três posições antes."
44 = "Em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada): `WHERE id < :ultimo_visto ORDER BY id DESC LIMIT 20`, com o último id como parâmetro da consulta e sem COUNT."
```

```ruby name=pagina_offset.rb
# ids crescem com o tempo; o mais novo vem primeiro
feed = 100.downto(61).to_a

offset = ->(pula) { feed[pula, 20] }
cursor = lambda do |ultimo|
  feed.lazy.select { it < ultimo }.first(20)
end

pagina1 = offset.call(0)
feed.unshift(103, 102, 101) # chegam 3 posts novos
pagina2 = offset.call(20)
seguinte = cursor.call(pagina1.last)
puts "offset: repetidos #{pagina1 & pagina2}"
puts "cursor: repetidos #{pagina1 & seguinte}"
```

```output
offset: repetidos [83, 82, 81]
cursor: repetidos []
```

```notes
11 = "A página 1 tem os ids 100 a 81. Com 3 posts novos no topo, o OFFSET 20 começa três posições antes."
12 = "Em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada): `WHERE id < :ultimo_visto`. No Active Record, `where(id: ...ultimo).order(id: :desc).limit(20)`, sem COUNT."
```

```csharp name=pagina_offset.cs
// ids crescem com o tempo; o mais novo vem primeiro
var feed = new List<int>();

List<int> Offset(int off) => feed.GetRange(off, 20);

List<int> Cursor(int ultimo) =>
    feed.Where(id => id < ultimo).Take(20).ToList();

List<int> Repetidos(List<int> a, List<int> b) =>
    b.Where(a.Contains).ToList();

for (var id = 100; id >= 61; id--) feed.Add(id);
var p1 = Offset(0);
for (var id = 101; id <= 103; id++)
    feed.Insert(0, id); // chegam 3 posts novos
var p2 = Offset(20);
var c2 = Cursor(p1[19]);
Console.WriteLine("offset: repetidos "
    + $"[{string.Join(", ", Repetidos(p1, p2))}]");
Console.WriteLine("cursor: repetidos "
    + $"[{string.Join(", ", Repetidos(p1, c2))}]");
```

```output
offset: repetidos [83, 82, 81]
cursor: repetidos []
```

```notes
6 = "Em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada): `WHERE id < :ultimoVisto`. No EF Core, `Where(p => p.Id < ultimoVisto).OrderByDescending(p => p.Id).Take(20)`, sem COUNT."
16 = "A página 1 tem os ids 100 a 81. Com 3 posts novos no topo, o OFFSET 20 começa três posições antes."
```

# Mais fundo: o que o entrevistador cava

- Ranking em dois estágios: a timeline gera candidatos, o ranking pontua, e a lista ranqueada fica em cache curto para as páginas serem fatias dela.
- Contador quente: divida em subcontadores ou use buffer por instância; a curtida é a linha, com ON CONFLICT DO NOTHING.
- Visualização não precisa ser exata: pré-agregue e use HyperLogLog. Exatidão fica para o que vira dinheiro.

## ideia.md

```md
# Contador quente e precisão
- O contador dividido tem N subcontadores, e a leitura soma. Ou um buffer por instância grava uma vez por segundo.
- A curtida é a linha `(post_id, user_id)` com `ON CONFLICT DO NOTHING`. Só o insert que criou a linha emite +1.
- Visualização não precisa ser exata: pré-agregue por post por segundo e conte únicos com **HyperLogLog**.
- Ranking: a timeline gera centenas de candidatos e o ranking dá nota a cada um. As notas mudam a cada segundo: ranquear de novo a cada página faz posts pularem de uma página para outra.
```

```notes
2 = "Uma chave única no Redis só muda o lugar da disputa: ela mora num nó só e recebe todos os incrementos."
```

```panel
kind = "table"
title = "Precisa ser exato?"
header = ["Contagem", "Precisão"]
rows = [
  ["curtida exibida", "alguns segundos de atraso"],
  ["visualização", "aproximada, HyperLogLog"],
  ["visualização monetizada", "exata, pipeline deduplicado"],
]
```

```panel
kind = "list"
title = "Mídia: os bytes não passam pela API"
items = [
  "O cliente sobe direto com uma presigned **URL** (Uniform Resource Locator, Localizador Uniforme de Recursos).",
  "A entrega é por **CDN** (Content Delivery Network, Rede de Entrega de Conteúdo), com URL imutável e cache de um ano.",
  "Apagar do **S3** (Simple Storage Service, Serviço de Armazenamento Simples) não tira a cópia da CDN: ela segue servindo até expirar, a menos que se chame a invalidação (purge) daqueles caminhos.",
]
```

## incidente-curtidas.log

{{quiz:c5-incident-1}}
