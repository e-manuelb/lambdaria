+++
title = "Arrays e hash: prefixo, janela e contagem"
npc = "Sensei Akemi do Placar"
hello = [
  "Bem-vindo ao tatame. Eu anoto cada golpe no placar, um por um.",
  "Pergunta do dia: quantos trechos seguidos somam 7, com golpes negativos no meio?",
]
after = "Placar acumulado e um mapa: nunca mais um laço dentro do outro."

[techniques.prefix-sum-zero-seed]
name = "Prefixo com {0: 1}"
desc = "Soma acumulada e um mapa prefixo → vezes que começa em {0: 1}: conta trechos de soma k mesmo com negativos."

[techniques.count-as-key]
name = "Contagem como chave"
desc = "Anagramas caem no mesmo grupo quando a chave do mapa é a contagem das 26 letras."

[techniques.window-start-never-moves-back]
name = "Início da janela não volta"
desc = "Ao achar uma repetição, só pule o início se ela está dentro da janela atual."
+++

# O mapa que lembra

- "Já vi?" é um conjunto; "quantas vezes?" é um mapa de chave para contagem. Uma consulta O(1) troca o laço.
- Anagramas: a chave é a contagem das 26 letras (no Java, em String, não int[]).
- Alfabeto pequeno: um array de 26 contadores; Unicode: um mapa.
- Java: compare Integer com equals, não ==.

## ideia.md

```md
# O mapa que lembra
- **"Já vi?"** é um conjunto: uma consulta O(1) no lugar do laço de dentro.
- **"Quantas vezes?"** é um mapa de chave para contagem (Java: `merge`).
- Uma contagem pode ser a chave: anagramas têm a mesma, então caem no mesmo grupo.
- Alfabeto pequeno e conhecido? `int[26]`, ou `int[128]` para **ASCII** (American Standard Code for Information Interchange, Código Padrão Americano para Troca de Informações).
```

```notes
3 = "Java: == compara referências de Integer, reaproveitadas só de -128 a 127. Use equals."
```

```panel
kind = "table"
title = "Como reconhecer o padrão"
caption = "Este é o mapa do mestre: cada capítulo abre uma linha."
header = ["O enunciado diz", "Pense em", "Por quê"]
rows = [
  ["já apareceu, duplicado, par que soma", "HashSet / HashMap", "troca o laço interno por consulta O(1)"],
  ["agrupe, anagramas", "contagem como chave", "anagramas têm as mesmas contagens"],
  ["subarray soma k, com negativos", "prefixo + HashMap", "a janela quebra (cap. 2)"],
  ["ordenado, par ou trio que soma", "dois ponteiros", "a ordem diz quem anda (cap. 4)"],
  ["maior trecho tal que...", "janela variável", "encolher só ajuda (cap. 3)"],
  ["todo trecho de tamanho k", "janela fixa", "soma quem entra, subtrai quem sai"],
  ["produto de todos menos eu", "prefixo e sufixo prontos", "cada consulta vira O(1)"],
]
```

## Anagramas.java

```java
import java.util.*;

public class Anagramas {
    static List<List<String>> agrupar(String[] ws) {
        var grupos = new LinkedHashMap<String,
            List<String>>();
        for (String w : ws) {
            int[] cont = new int[26];
            for (char c : w.toCharArray())
                cont[c - 'a']++;
            grupos.computeIfAbsent(
                Arrays.toString(cont),
                x -> new ArrayList<>()).add(w);
        }
        return new ArrayList<>(grupos.values());
    }

    public static void main(String[] args) {
        System.out.println(agrupar(new String[] {
            "eat", "tea", "tan", "ate", "nat", "bat"}));
        var m = new HashMap<int[], String>();
        m.put(new int[] {1, 0}, "a");
        System.out.println(m.get(new int[] {1, 0}));
    }
}
```

```output
[[eat, tea, ate], [tan, nat], [bat]]
null
```

```notes
10 = "O índice é a conta: sem hash nem boxing."
23 = "int[] como chave não funciona: array não sobrescreve equals/hashCode."
```

```rust name=anagramas.rs
use std::collections::HashMap;

fn agrupar(ps: &[&str]) -> Vec<Vec<String>> {
    let mut indice: HashMap<[u8; 26], usize> = HashMap::new();
    let mut grupos: Vec<Vec<String>> = Vec::new();
    for p in ps {
        let mut cont = [0u8; 26];
        for b in p.bytes() {
            cont[(b - b'a') as usize] += 1;
        }
        let pos = *indice.entry(cont).or_insert_with(|| {
            grupos.push(Vec::new());
            grupos.len() - 1
        });
        grupos[pos].push(p.to_string());
    }
    grupos
}

fn main() {
    println!("{:?}", agrupar(&["eat", "tea", "tan", "ate", "nat", "bat"]));
    let mut m: HashMap<[i32; 2], &str> = HashMap::new();
    m.insert([1, 0], "a");
    println!("{:?}", m.get(&[1, 0]));
}
```

```output
[["eat", "tea", "ate"], ["tan", "nat"], ["bat"]]
Some("a")
```

```notes
9 = "O índice é a conta: sem hash nem boxing."
24 = "Em Rust, array é valor: `[i32; 2]` serve de chave."
```

```python name=anagramas.py
from collections import defaultdict


def agrupar(palavras):
    grupos = defaultdict(list)
    for p in palavras:
        cont = [0] * 26
        for c in p:
            cont[ord(c) - ord("a")] += 1
        grupos[tuple(cont)].append(p)
    return list(grupos.values())


print(agrupar(["eat", "tea", "tan", "ate", "nat", "bat"]))
try:
    {[1, 0]: "a"}
except TypeError:
    print("TypeError: lista não serve de chave")
```

```output
[['eat', 'tea', 'ate'], ['tan', 'nat'], ['bat']]
TypeError: lista não serve de chave
```

```notes
10 = "A tupla é imutável e faz hash pelo conteúdo: contagens iguais caem no mesmo grupo."
16 = "A lista é mutável e não tem hash: como chave, levanta `TypeError` na hora."
```

```go name=anagramas.go
package main

import "fmt"

func agrupar(palavras []string) [][]string {
	indice := map[[26]int]int{}
	var grupos [][]string
	for _, p := range palavras {
		var cont [26]int
		for _, c := range p {
			cont[c-'a']++
		}
		pos, visto := indice[cont]
		if !visto {
			pos = len(grupos)
			indice[cont] = pos
			grupos = append(grupos, nil)
		}
		grupos[pos] = append(grupos[pos], p)
	}
	return grupos
}

func main() {
	fmt.Println(agrupar([]string{"eat", "tea", "tan", "ate", "nat", "bat"}))
	m := map[[2]int]string{{1, 0}: "a"}
	fmt.Println(m[[2]int{1, 0}])
}
```

```output
[[eat tea ate] [tan nat] [bat]]
a
```

```notes
11 = "O índice é a conta: sem hash."
27 = "`[2]int` vale como chave; um slice `[]int` não."
```

```typescript name=anagramas.ts
function agrupar(palavras: string[]): string[][] {
  const grupos = new Map<string, string[]>();
  for (const p of palavras) {
    const cont = new Array<number>(26).fill(0);
    for (const c of p) cont[c.charCodeAt(0) - 97] += 1;
    const chave = cont.join(",");
    const grupo = grupos.get(chave);
    if (grupo) grupo.push(p);
    else grupos.set(chave, [p]);
  }
  return [...grupos.values()];
}

console.log(agrupar(["eat", "tea", "tan", "ate", "nat", "bat"]));
const m = new Map<number[], string>([[[1, 0], "a"]]);
console.log(m.get([1, 0]));
```

```output
[ [ 'eat', 'tea', 'ate' ], [ 'tan', 'nat' ], [ 'bat' ] ]
undefined
```

```notes
5 = "Índice: a letra."
16 = "Chave array: vale a referência."
```

```kotlin name=anagramas.kt
fun agrupar(ws: List<String>): List<List<String>> =
    ws.groupBy { w ->
        val cont = IntArray(26)
        for (c in w) cont[c - 'a']++
        cont.contentToString()
    }.values.toList()

fun main() {
    println(agrupar(listOf(
        "eat", "tea", "tan", "ate", "nat", "bat")))
    val m = hashMapOf(intArrayOf(1, 0) to "a")
    println(m[intArrayOf(1, 0)])
}
```

```output
[[eat, tea, ate], [tan, nat], [bat]]
null
```

```notes
4 = "O índice é a conta: sem boxing."
12 = "Array como chave falha: IntArray compara identidade."
```

```ruby name=anagramas.rb
def agrupar(palavras)
  palavras.group_by do |palavra|
    cont = Array.new(26, 0)
    palavra.each_char { cont[it.ord - "a".ord] += 1 }
    cont
  end.values
end

p agrupar(%w[eat tea tan ate nat bat])

indice = { [1, 0] => "a" }
p indice[[1, 0]]
```

```output
[["eat", "tea", "ate"], ["tan", "nat"], ["bat"]]
"a"
```

```notes
4 = "O índice é a posição da letra no alfabeto."
12 = "O hash vem do conteúdo: [1, 0] acha."
```

```csharp name=Anagramas.cs
var palavras = new[] { "eat", "tea", "tan",
    "ate", "nat", "bat" };
var grupos = Agrupar(palavras)
    .Select(g => $"[{string.Join(", ", g)}]");
Console.WriteLine($"[{string.Join(", ", grupos)}]");

var mapa = new Dictionary<int[], string>();
mapa[[1, 0]] = "a";
Console.WriteLine(mapa.ContainsKey([1, 0]));

static List<List<string>> Agrupar(string[] ws)
{
    var grupos =
        new OrderedDictionary<string, List<string>>();
    foreach (var w in ws)
    {
        var cont = new int[26];
        foreach (var c in w)
            cont[c - 'a']++;
        var chave = string.Join(",", cont);
        if (!grupos.TryGetValue(chave, out var g))
            grupos[chave] = g = [];
        g.Add(w);
    }
    return [.. grupos.Values];
}
```

```output
[[eat, tea, ate], [tan, nat], [bat]]
False
```

```notes
8 = "int[] não serve de chave: compara por referência, e um array igual não é achado."
14 = "Mantém a ordem de inserção; o Dictionary não garante nenhuma."
19 = "O índice é a contagem: sem hash, sem boxing."
```

```panel
kind = "table"
title = "Contar letras"
header = ["Estrutura", "Quando", "Custo escondido"]
rows = [
  ["`int[26]`", "só minúsculas", "nenhum: contadores lado a lado; comparar duas é O(26)"],
  ["`int[128]`", "ASCII", "igual, com mais espaço"],
  ["mapa hash", "Unicode, qualquer chave", "hash, nós no heap; no Java, boxing"],
]
```

## incidente-contagem.log

{{quiz:c1-incident-1}}

# Soma do trecho é uma subtração

- A soma de i..j é prefixo[j] − prefixo[i−1]: em cada posição pergunto ao mapa quantos prefixos anteriores valem prefixo − k.
- O mapa começa com {0: 1} e eu consulto antes de registrar.
- Com negativos a janela quebra, porque encolher pode aumentar a soma. Prefixo + mapa é O(n) e O(n) com qualquer sinal.
- Com 10⁵ valores de até 10⁹, o prefixo estoura 32 bits: uso inteiro de 64 bits.

## ideia.md

```md
# Soma do trecho é uma subtração
Como o hodômetro: a distância entre paradas é chegada menos partida.
Se `prefixo[j] − prefixo[i−1] = k`, procuro `prefixo − k` no mapa.
O mapa conta prefixos e começa em `{0: 1}`. Consulto antes de registrar.
Força bruta é O(n²); com o mapa, O(n).
```

```notes
3 = "`SUM(valor) OVER (ORDER BY data)` do **SQL** (Structured Query Language, Linguagem de Consulta Estruturada) é prefix sum: saldo do período = prefixo de hoje − o de ontem."
4 = "Com nums = [7], k = 7: o único trecho só é contado se o 0 estiver no mapa."
```

```panel
kind = "table"
title = "Rastro com nums = [1, 2, 3], k = 3"
caption = "Total 2."
header = ["i", "prefixo", "procuro", "mapa antes", "+total"]
rows = [
  ["0", "1", "-2", "{0: 1}", "0"],
  ["1", "3", "0", "{0: 1, 1: 1}", "1 (trecho 1, 2)"],
  ["2", "6", "3", "{0: 1, 1: 1, 3: 1}", "1 (trecho 3)"],
]
```

## SomaK.java

```java
import java.util.*;

public class SomaK {
    static int prefixo(int[] a, int k) {
        Map<Integer, Integer> m = new HashMap<>();
        m.put(0, 1); // prefixo vazio
        int p = 0, total = 0;
        for (int x : a) {
            p += x;
            total += m.getOrDefault(p - k, 0);
            m.merge(p, 1, Integer::sum);
        }
        return total;
    }

    static int janela(int[] a, int k) {
        int ini = 0, soma = 0, total = 0;
        for (int fim = 0; fim < a.length; fim++) {
            soma += a[fim];
            while (soma > k && ini <= fim)
                soma -= a[ini++];
            if (soma == k && ini <= fim) total++;
        }
        return total;
    }

    public static void main(String[] args) {
        int[] golpes = {3, 4, -7, 1, 3, 3, 1, -4};
        System.out.println("prefixo + mapa: "
            + prefixo(golpes, 7) + " trechos");
        System.out.println("janela:         "
            + janela(golpes, 7) + " trechos");
    }
}
```

```output
prefixo + mapa: 4 trechos
janela:         2 trechos
```

```notes
6 = "O prefixo vazio."
7 = "Com 10⁵ valores de até 10⁹, use long: o int dá a volta sem aviso."
10 = "Consulta ANTES de registrar."
20 = "A premissa: tirar do início diminui a soma. O −7 quebra isso."
```

```rust name=soma_k.rs
use std::collections::HashMap;

fn prefixo(a: &[i32], k: i64) -> usize {
    let mut m: HashMap<i64, usize> = HashMap::new();
    m.insert(0, 1); // prefixo vazio
    let (mut p, mut total) = (0i64, 0);
    for &x in a {
        p += x as i64;
        total += m.get(&(p - k)).copied().unwrap_or(0);
        *m.entry(p).or_insert(0) += 1;
    }
    total
}

fn janela(a: &[i32], k: i64) -> usize {
    let (mut ini, mut soma, mut total) = (0, 0i64, 0);
    for fim in 0..a.len() {
        soma += a[fim] as i64;
        while soma > k && ini <= fim {
            soma -= a[ini] as i64;
            ini += 1;
        }
        if soma == k && ini <= fim {
            total += 1;
        }
    }
    total
}

fn main() {
    let golpes = [3, 4, -7, 1, 3, 3, 1, -4];
    println!("prefixo + mapa: {} subarrays", prefixo(&golpes, 7));
    println!("janela:         {} subarrays", janela(&golpes, 7));
}
```

```output
prefixo + mapa: 4 subarrays
janela:         2 subarrays
```

```notes
5 = "O prefixo vazio."
8 = "Com 10⁵ valores de até 10⁹, use `i64`: `i32` dá pânico no debug e dá a volta no release."
9 = "Consulte ANTES de registrar."
19 = "A premissa: tirar do começo diminui a soma. O −7 quebra isso."
```

```python name=soma_k.py
from collections import Counter


def prefixo(a, k):
    vistos = Counter({0: 1})  # prefixo vazio
    p = total = 0
    for x in a:
        p += x
        total += vistos[p - k]
        vistos[p] += 1
    return total


def janela(a, k):
    ini = soma = total = 0
    for fim, x in enumerate(a):
        soma += x
        while soma > k and ini <= fim:
            soma -= a[ini]
            ini += 1
        if soma == k and ini <= fim:
            total += 1
    return total


golpes = [3, 4, -7, 1, 3, 3, 1, -4]
print(f"prefixo + mapa: {prefixo(golpes, 7)} trechos")
print(f"janela:         {janela(golpes, 7)} trechos")
```

```output
prefixo + mapa: 4 trechos
janela:         2 trechos
```

```notes
5 = "O `Counter` responde 0 para chave ausente; `{0: 1}` é o prefixo vazio."
9 = "Consulte ANTES de registrar. O `int` do Python não estoura."
18 = "A premissa: tirar do início diminui a soma. O −7 quebra isso."
```

```go name=soma_k.go
package main

import "fmt"

func prefixo(a []int, k int) int {
	vistos := map[int]int{0: 1} // prefixo vazio
	p, total := 0, 0
	for _, x := range a {
		p += x
		total += vistos[p-k]
		vistos[p]++
	}
	return total
}

func janela(a []int, k int) int {
	ini, soma, total := 0, 0, 0
	for fim, x := range a {
		soma += x
		for soma > k && ini <= fim {
			soma -= a[ini]
			ini++
		}
		if soma == k && ini <= fim {
			total++
		}
	}
	return total
}

func main() {
	golpes := []int{3, 4, -7, 1, 3, 3, 1, -4}
	fmt.Printf("prefixo + mapa: %d trechos\n", prefixo(golpes, 7))
	fmt.Printf("janela:         %d trechos\n", janela(golpes, 7))
}
```

```output
prefixo + mapa: 4 trechos
janela:         2 trechos
```

```notes
6 = "O prefixo vazio."
9 = "Em 32 bits, `int` dá a volta: use `int64`."
10 = "Buscar ANTES de registrar."
20 = "A premissa: tirar do começo diminui a soma. O −7 quebra isso."
```

```typescript name=soma-k.ts
function prefixo(a: number[], k: number): number {
  const vistos = new Map<number, number>([[0, 1]]); // prefixo vazio
  let p = 0;
  let total = 0;
  for (const x of a) {
    p += x;
    total += vistos.get(p - k) ?? 0;
    vistos.set(p, (vistos.get(p) ?? 0) + 1);
  }
  return total;
}

function janela(a: number[], k: number): number {
  let ini = 0;
  let soma = 0;
  let total = 0;
  for (let fim = 0; fim < a.length; fim++) {
    soma += a[fim];
    while (soma > k && ini <= fim) soma -= a[ini++];
    if (soma === k && ini <= fim) total++;
  }
  return total;
}

const golpes = [3, 4, -7, 1, 3, 3, 1, -4];
console.log(`prefixo + mapa: ${prefixo(golpes, 7)} trechos`);
console.log(`janela:         ${janela(golpes, 7)} trechos`);
```

```output
prefixo + mapa: 4 trechos
janela:         2 trechos
```

```notes
2 = "O prefixo vazio."
6 = "A soma chega no máximo a 10¹⁴, abaixo de 2^53: não precisa de `BigInt`. O limite de 32 bits do resumo é do Java."
7 = "Consulta ANTES de registrar."
19 = "A premissa: tirar do início diminui a soma. O −7 quebra isso."
```

```kotlin name=soma_k.kt
fun prefixo(a: IntArray, k: Int): Int {
    val vistos = hashMapOf(0 to 1) // prefixo vazio
    var p = 0
    var total = 0
    for (x in a) {
        p += x
        total += vistos.getOrDefault(p - k, 0)
        vistos[p] = vistos.getOrDefault(p, 0) + 1
    }
    return total
}

fun janela(a: IntArray, k: Int): Int {
    var ini = 0
    var soma = 0
    var total = 0
    for (fim in a.indices) {
        soma += a[fim]
        while (soma > k && ini <= fim)
            soma -= a[ini++]
        if (soma == k && ini <= fim) total++
    }
    return total
}

fun main() {
    val golpes = intArrayOf(3, 4, -7, 1, 3, 3, 1, -4)
    println("prefixo + mapa: ${prefixo(golpes, 7)} trechos")
    println("janela:         ${janela(golpes, 7)} trechos")
}
```

```output
prefixo + mapa: 4 trechos
janela:         2 trechos
```

```notes
2 = "O prefixo vazio."
3 = "Com 10⁵ valores de até 10⁹, use Long: o Int dá a volta sem aviso."
7 = "Consulta ANTES de registrar."
19 = "A premissa: tirar do início diminui a soma. O −7 quebra isso."
```

```ruby name=soma_k.rb
def prefixo(nums, alvo)
  vistos = Hash.new(0)
  vistos[0] = 1 # prefixo vazio
  soma = total = 0
  nums.each do |x|
    soma += x
    total += vistos[soma - alvo]
    vistos[soma] += 1
  end
  total
end

def janela(nums, alvo)
  ini = soma = total = 0
  nums.each_with_index do |x, fim|
    soma += x
    while soma > alvo && ini <= fim
      soma -= nums[ini]
      ini += 1
    end
    total += 1 if soma == alvo && ini <= fim
  end
  total
end

golpes = [3, 4, -7, 1, 3, 3, 1, -4]
puts "prefixo + hash: #{prefixo(golpes, 7)} trechos"
puts "janela:         #{janela(golpes, 7)} trechos"
```

```output
prefixo + hash: 4 trechos
janela:         2 trechos
```

```notes
3 = "O prefixo vazio."
6 = "Integer não tem tamanho fixo: a soma não dá a volta."
7 = "Consultar ANTES de registrar."
17 = "A premissa: tirar do começo diminui a soma. O −7 quebra isso."
```

```csharp name=SomaK.cs
int[] golpes = [3, 4, -7, 1, 3, 3, 1, -4];
Console.WriteLine($"prefixo + mapa: "
    + $"{Prefixo(golpes, 7)} trechos");
Console.WriteLine($"janela:         "
    + $"{Janela(golpes, 7)} trechos");

static int Prefixo(int[] a, int k)
{
    var vistos = new Dictionary<int, int>
    {
        [0] = 1
    };
    int p = 0, total = 0;
    foreach (var x in a)
    {
        p += x;
        total += vistos.GetValueOrDefault(p - k);
        vistos[p] = vistos.GetValueOrDefault(p) + 1;
    }
    return total;
}

static int Janela(int[] a, int k)
{
    int ini = 0, soma = 0, total = 0;
    for (var fim = 0; fim < a.Length; fim++)
    {
        soma += a[fim];
        while (soma > k && ini <= fim)
            soma -= a[ini++];
        if (soma == k && ini <= fim)
            total++;
    }
    return total;
}
```

```output
prefixo + mapa: 4 trechos
janela:         2 trechos
```

```notes
11 = "O prefixo vazio."
13 = "Com 10⁵ valores de até 10⁹, use long: em C#, por padrão, o int dá a volta sem aviso."
17 = "Procure ANTES de registrar."
29 = "A premissa: tirar do começo diminui a soma. O −7 quebra isso."
```

## incidente-conciliacao.log

{{quiz:c2-incident-1}}

# Janela: o início nunca volta

- Na janela variável o fim sempre avança e o início só avança quando a condição quebra.
- Ela só é correta se a condição for monotônica: toda janela menor dentro de uma válida também é válida.
- O while dentro do for é O(n): cada índice entra uma vez e sai no máximo uma.
- Janela fixa soma quem entra e subtrai quem sai.
- Em "sem repetir", só pulo o início se a repetição está dentro da janela.

## ideia.md

```md
# Janela: o início nunca volta
- O **fim** sempre avança. O **início** só avança quando a condição quebra.
- Serve se encolher nunca piora: janela válida tem só subjanelas válidas (**monotonicidade**).
- Custo: conto movimentos dos ponteiros, não multiplico laços. No máximo 2n passos.
- **Janela fixa**: soma quem entra, subtrai quem sai.
```

```notes
2 = "Em \"sem repetir\", o mapa guarda a última posição de cada letra, e ela pode ser de antes do início. Pular para lá faria o início voltar."
5 = "Painel de latência: média dos últimos 60 s a cada segundo. Refazer a soma é O(60) por ponto; a janela, O(1)."
```

```panel
kind = "table"
title = "A janela serve?"
header = ["Problema", "Serve?"]
rows = [
  ["maior trecho sem repetir", "sim"],
  ["maior trecho com no máximo k distintos", "sim"],
  ["soma ≤ k, só com positivos", "sim"],
  ["soma = k, com negativos", "não: volta ao cap. 2"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## SemRepetir.java

```java
import java.util.*;

public class SemRepetir {
    static int passos;

    static int maior(String s) {
        var ultima = new HashMap<Character, Integer>();
        int ini = 0, melhor = 0;
        passos = 0;
        for (int fim = 0; fim < s.length(); fim++) {
            Integer v = ultima.get(s.charAt(fim));
            if (v != null && v >= ini) {
                passos += v + 1 - ini;
                ini = v + 1;
            }
            ultima.put(s.charAt(fim), fim);
            melhor = Math.max(melhor, fim - ini + 1);
        }
        return melhor;
    }

    public static void main(String[] args) {
        String[] casos = {"abcabcbb", "abba", ""};
        for (String s : casos) {
            int r = maior(s);
            System.out.println("\"" + s + "\" -> " + r
                + " (n=" + s.length()
                + ", início andou " + passos + ")");
        }
    }
}
```

```output
"abcabcbb" -> 3 (n=8, início andou 7)
"abba" -> 2 (n=4, início andou 2)
"" -> 0 (n=0, início andou 0)
```

```notes
12 = "A correção da armadilha: repetição fora da janela não move o início."
17 = "Guarda o maior tamanho visto. O início andou no máximo n vezes no total: é isso que torna o laço O(n)."
```

```rust name=sem_repetir.rs
use std::collections::HashMap;

fn maior(s: &str) -> (usize, usize) {
    let mut ultimo: HashMap<char, usize> = HashMap::new();
    let (mut ini, mut melhor, mut passos) = (0, 0, 0);
    for (fim, c) in s.chars().enumerate() {
        if let Some(&v) = ultimo.get(&c)
            && v >= ini
        {
            passos += v + 1 - ini;
            ini = v + 1;
        }
        ultimo.insert(c, fim);
        melhor = melhor.max(fim - ini + 1);
    }
    (melhor, passos)
}

fn main() {
    for s in ["abcabcbb", "abba", ""] {
        let (r, passos) = maior(s);
        println!(
            "\"{s}\" -> {r} (n={}, inicio andou {passos})",
            s.chars().count()
        );
    }
}
```

```output
"abcabcbb" -> 3 (n=8, inicio andou 7)
"abba" -> 2 (n=4, inicio andou 2)
"" -> 0 (n=0, inicio andou 0)
```

```notes
8 = "A correção da armadilha: repetição fora da janela não move o início."
14 = "Guarda o maior tamanho visto. O início andou no máximo n vezes no total: é isso que deixa o laço O(n)."
```

```python name=sem_repetir.py
def maior(s):
    ultima = {}
    ini = melhor = passos = 0
    for fim, c in enumerate(s):
        if ultima.get(c, -1) >= ini:
            passos += ultima[c] + 1 - ini
            ini = ultima[c] + 1
        ultima[c] = fim
        melhor = max(melhor, fim - ini + 1)
    return melhor, passos


for s in ["abcabcbb", "abba", ""]:
    r, passos = maior(s)
    print(f'"{s}" -> {r} (n={len(s)}, início andou {passos})')
```

```output
"abcabcbb" -> 3 (n=8, início andou 7)
"abba" -> 2 (n=4, início andou 2)
"" -> 0 (n=0, início andou 0)
```

```notes
5 = "A correção da armadilha: o início nunca volta. Aqui, repetição fora da janela não o move. -1 marca letra nunca vista."
9 = "Guarda o maior tamanho visto. O início andou no máximo n vezes no total: é isso que torna o laço O(n)."
```

```go name=sem_repetir.go
package main

import (
	"fmt"
	"unicode/utf8"
)

func maior(s string) (int, int) {
	ultima := map[rune]int{}
	ini, melhor, passos := 0, 0, 0
	for fim, c := range []rune(s) {
		if v, ok := ultima[c]; ok && v >= ini {
			passos += v + 1 - ini
			ini = v + 1
		}
		ultima[c] = fim
		melhor = max(melhor, fim-ini+1)
	}
	return melhor, passos
}

func main() {
	for _, s := range []string{"abcabcbb", "abba", ""} {
		r, passos := maior(s)
		n := utf8.RuneCountInString(s)
		fmt.Printf("%q -> %d (n=%d, início andou %d)\n", s, r, n, passos)
	}
}
```

```output
"abcabcbb" -> 3 (n=8, início andou 7)
"abba" -> 2 (n=4, início andou 2)
"" -> 0 (n=0, início andou 0)
```

```notes
11 = "`[]rune(s)` conta caracteres: `range` numa string dá posições em bytes."
12 = "Uma repetição anterior à janela não move o início."
17 = "Guarda o maior tamanho visto. O início andou no máximo n vezes no total: é o que deixa o laço O(n)."
```

```typescript name=sem-repetir.ts
function maior(s: string): [number, number] {
  const ultima = new Map<string, number>();
  let ini = 0;
  let melhor = 0;
  let passos = 0;
  for (let fim = 0; fim < s.length; fim++) {
    const v = ultima.get(s[fim]);
    if (v !== undefined && v >= ini) {
      passos += v + 1 - ini;
      ini = v + 1;
    }
    ultima.set(s[fim], fim);
    melhor = Math.max(melhor, fim - ini + 1);
  }
  return [melhor, passos];
}

for (const s of ["abcabcbb", "abba", ""]) {
  const [r, passos] = maior(s);
  console.log(`"${s}" -> ${r} (n=${s.length}, inicio andou ${passos})`);
}
```

```output
"abcabcbb" -> 3 (n=8, inicio andou 7)
"abba" -> 2 (n=4, inicio andou 2)
"" -> 0 (n=0, inicio andou 0)
```

```notes
8 = "Repetição fora da janela não move o início."
13 = "Guarda o maior tamanho visto. O início andou no máximo n vezes no total: é isso que torna o laço O(n)."
```

```kotlin name=sem_repetir.kt
var passos = 0

fun maior(s: String): Int {
    val ultima = HashMap<Char, Int>()
    var ini = 0
    var melhor = 0
    passos = 0
    s.forEachIndexed { fim, c ->
        val v = ultima[c]
        if (v != null && v >= ini) {
            passos += v + 1 - ini
            ini = v + 1
        }
        ultima[c] = fim
        melhor = maxOf(melhor, fim - ini + 1)
    }
    return melhor
}

fun main() {
    for (s in listOf("abcabcbb", "abba", "")) {
        val r = maior(s)
        println("\"$s\" -> $r" +
            " (n=${s.length}, início andou $passos)")
    }
}
```

```output
"abcabcbb" -> 3 (n=8, início andou 7)
"abba" -> 2 (n=4, início andou 2)
"" -> 0 (n=0, início andou 0)
```

```notes
10 = "A correção da armadilha: repetição fora da janela não move o início."
15 = "Guarda o maior tamanho visto. O início andou no máximo n vezes no total: é isso que torna o laço O(n)."
```

```ruby name=sem_repetir.rb
def maior(texto)
  ultima = {}
  ini = melhor = andou = 0
  texto.each_char.with_index do |letra, fim|
    salto = [ultima.fetch(letra, -1) + 1, ini].max
    andou += salto - ini
    ini = salto
    ultima[letra] = fim
    melhor = [melhor, fim - ini + 1].max
  end
  [melhor, andou]
end

["abcabcbb", "abba", ""].each do |s|
  r, andou = maior(s)
  puts "\"#{s}\" -> #{r} (n=#{s.size}, início andou #{andou})"
end
```

```output
"abcabcbb" -> 3 (n=8, início andou 7)
"abba" -> 2 (n=4, início andou 2)
"" -> 0 (n=0, início andou 0)
```

```notes
5 = "Com max, repetida fora da janela não move o início."
9 = "Guarda o maior tamanho visto. O início andou no máximo n vezes no total: é isso que faz o laço ser O(n)."
```

```csharp name=SemRepetir.cs
foreach (var s in new[] { "abcabcbb", "abba", "" })
{
    var (r, passos) = Maior(s);
    Console.WriteLine($"\"{s}\" -> {r} (n={s.Length}, "
        + $"início andou {passos})");
}

static (int, int) Maior(string s)
{
    var ultima = new Dictionary<char, int>();
    int ini = 0, melhor = 0, passos = 0;
    for (var fim = 0; fim < s.Length; fim++)
    {
        if (ultima.TryGetValue(s[fim], out var v)
            && v >= ini)
        {
            passos += v + 1 - ini;
            ini = v + 1;
        }
        ultima[s[fim]] = fim;
        melhor = Math.Max(melhor, fim - ini + 1);
    }
    return (melhor, passos);
}
```

```output
"abcabcbb" -> 3 (n=8, início andou 7)
"abba" -> 2 (n=4, início andou 2)
"" -> 0 (n=0, início andou 0)
```

```notes
15 = "A correção da armadilha: repetição fora da janela não move o início."
21 = "Guarda o maior tamanho visto. O início andou no máximo n vezes no total: é o que faz o laço ser O(n)."
```

```panel
kind = "text"
title = "Espaço"
lines = [
  "O(min(n, alfabeto)). Se só minúsculas, um `int[26]` de última posição serve (cap. 1).",
]
```

# Dois ponteiros: a ordem decide quem anda

- Ordenado: um ponteiro em cada ponta. Soma pequena, a esquerda anda; grande, a direita recua. O(n) e O(1) de memória.
- Prova: se a soma com o maior que sobrou ainda é pequena, a esquerda não faz par com ninguém.
- 3Sum é fixar um número e rodar dois ponteiros no resto: O(n²). Sem Set: pulo os repetidos depois de ordenar.
- Hash é O(n) de tempo e de memória; ordenar + ponteiros é O(n log n) com O(1) extra.

## ideia.md

```md
# Dois ponteiros: a ordem decide quem anda
- Vale com entrada ordenada (ou ordenável) e uma regra que diz quem anda.
- Um ponteiro em cada ponta: soma pequena, a esquerda anda; grande, a direita recua.
- Prova: se a soma com o maior que sobrou ainda é pequena, a esquerda não faz par com ninguém que sobrou.
- **3Sum**: fixo um número e rodo dois ponteiros no resto. Pulo os repetidos.
```

```notes
4 = "Diga em voz alta, e em inglês: it can't pair with anything still in range."
```

```panel
kind = "table"
title = "Alternativas"
caption = "A força bruta também é o oráculo para testar a otimizada com entradas aleatórias."
header = ["Abordagem", "Tempo", "Espaço", "Prefira quando"]
rows = [
  ["HashMap / HashSet", "O(n) esperado", "O(n)", "padrão; entrada não ordenada"],
  ["Ordenar + dois ponteiros", "O(n log n)", "O(1) extra", "memória apertada ou saída em ordem"],
  ["Vetor de contagem", "O(n)", "O(alfabeto)", "alfabeto pequeno e conhecido"],
  ["Força bruta", "O(n²)", "O(1)", "ponto de partida"],
]
```

## TresSoma.java

```java
import java.util.*;

public class TresSoma {
    static int[] doisOrdenado(int[] a, int alvo) {
        int esq = 0, dir = a.length - 1;
        while (esq < dir) {
            int soma = a[esq] + a[dir];
            if (soma == alvo)
                return new int[] {esq + 1, dir + 1};
            if (soma < alvo) esq++; else dir--;
        }
        return new int[0];
    }

    static List<List<Integer>> tresSoma(int[] nums) {
        int[] a = nums.clone(); // preserva o original
        Arrays.sort(a);
        var out = new ArrayList<List<Integer>>();
        for (int i = 0; i < a.length - 2; i++) {
            if (i > 0 && a[i] == a[i - 1]) continue;
            int esq = i + 1, dir = a.length - 1;
            while (esq < dir) {
                int s = a[i] + a[esq] + a[dir];
                if (s < 0) esq++;
                else if (s > 0) dir--;
                else {
                    out.add(List.of(
                        a[i], a[esq], a[dir]));
                    while (esq < dir
                        && a[esq] == a[esq + 1]) esq++;
                    while (esq < dir
                        && a[dir] == a[dir - 1]) dir--;
                    esq++;
                    dir--;
                }
            }
        }
        return out;
    }

    public static void main(String[] args) {
        int[] par = {2, 7, 11, 15};
        System.out.println(Arrays.toString(
            doisOrdenado(par, 9)));
        System.out.println(tresSoma(
            new int[] {-1, 0, 1, 2, -1, -4}));
        int[] zeros = {0, 0, 0, 0};
        System.out.println(tresSoma(zeros));
    }
}
```

```output
[1, 2]
[[-1, -1, 2], [-1, 0, 1]]
[[0, 0, 0]]
```

```notes
10 = "Cada passo descarta um índice para sempre."
16 = "Clone antes do sort: não ordene o array de quem chamou."
20 = "Mesmo primeiro número, mesmos trios."
29 = "Depois do acerto, os dois while passam por cima dos repetidos."
```

```rust name=tres_soma.rs
use std::cmp::Ordering;

fn dois_ordenado(a: &[i32], alvo: i32) -> Vec<usize> {
    let (mut esq, mut dir) = (0, a.len().saturating_sub(1));
    while esq < dir {
        let soma = a[esq] + a[dir];
        if soma == alvo {
            return vec![esq + 1, dir + 1];
        }
        if soma < alvo {
            esq += 1;
        } else {
            dir -= 1;
        }
    }
    vec![]
}

fn tres_soma(nums: &[i32]) -> Vec<Vec<i32>> {
    let mut a = nums.to_vec(); // preserva o original
    a.sort();
    let mut saida = Vec::new();
    for i in 0..a.len().saturating_sub(2) {
        if i > 0 && a[i] == a[i - 1] {
            continue;
        }
        let (mut esq, mut dir) = (i + 1, a.len() - 1);
        while esq < dir {
            match (a[i] + a[esq] + a[dir]).cmp(&0) {
                Ordering::Less => esq += 1,
                Ordering::Greater => dir -= 1,
                Ordering::Equal => {
                    saida.push(vec![a[i], a[esq], a[dir]]);
                    while esq < dir && a[esq] == a[esq + 1] {
                        esq += 1;
                    }
                    while esq < dir && a[dir] == a[dir - 1] {
                        dir -= 1;
                    }
                    esq += 1;
                    dir -= 1;
                }
            }
        }
    }
    saida
}

fn main() {
    println!("{:?}", dois_ordenado(&[2, 7, 11, 15], 9));
    println!("{:?}", tres_soma(&[-1, 0, 1, 2, -1, -4]));
    println!("{:?}", tres_soma(&[0, 0, 0, 0]));
}
```

```output
[1, 2]
[[-1, -1, 2], [-1, 0, 1]]
[[0, 0, 0]]
```

```notes
10 = "Cada passo descarta um índice para sempre."
20 = "Copie antes de ordenar: um `&[i32]` não pode ser ordenado no lugar, e o compilador já protege os dados de quem chamou."
24 = "Mesmo primeiro número, mesmas triplas."
34 = "Depois de um acerto, os dois whiles pulam as repetições."
```

```python name=tres_soma.py
def dois_ordenado(a, alvo):
    esq, dir = 0, len(a) - 1
    while esq < dir:
        soma = a[esq] + a[dir]
        if soma == alvo:
            return [esq + 1, dir + 1]
        if soma < alvo:
            esq += 1
        else:
            dir -= 1
    return []


def tres_soma(nums):
    a = sorted(nums)  # uma cópia: o original fica
    saida = []
    for i, primeiro in enumerate(a):
        if i > 0 and primeiro == a[i - 1]:
            continue
        esq, dir = i + 1, len(a) - 1
        while esq < dir:
            soma = primeiro + a[esq] + a[dir]
            if soma < 0:
                esq += 1
            elif soma > 0:
                dir -= 1
            else:
                saida.append([primeiro, a[esq], a[dir]])
                while esq < dir and a[esq] == a[esq + 1]:
                    esq += 1
                while esq < dir and a[dir] == a[dir - 1]:
                    dir -= 1
                esq += 1
                dir -= 1
    return saida


print(dois_ordenado([2, 7, 11, 15], 9))
print(tres_soma([-1, 0, 1, 2, -1, -4]))
print(tres_soma([0, 0, 0, 0]))
```

```output
[1, 2]
[[-1, -1, 2], [-1, 0, 1]]
[[0, 0, 0]]
```

```notes
15 = "O `sorted` devolve uma lista nova: a de quem chamou não é reordenada."
18 = "Mesmo primeiro número, mesmos trios."
29 = "Depois do acerto, os dois while passam por cima dos repetidos."
```

```go name=tres_soma.go
package main

import (
	"fmt"
	"slices"
)

func doisOrdenados(a []int, alvo int) []int {
	esq, dir := 0, len(a)-1
	for esq < dir {
		soma := a[esq] + a[dir]
		if soma == alvo {
			return []int{esq + 1, dir + 1}
		}
		if soma < alvo {
			esq++
		} else {
			dir--
		}
	}
	return nil
}

func tresSoma(nums []int) [][]int {
	a := slices.Clone(nums) // preserva o original
	slices.Sort(a)
	var saida [][]int
	for i := 0; i < len(a)-2; i++ {
		if i > 0 && a[i] == a[i-1] {
			continue
		}
		esq, dir := i+1, len(a)-1
		for esq < dir {
			s := a[i] + a[esq] + a[dir]
			switch {
			case s < 0:
				esq++
			case s > 0:
				dir--
			default:
				saida = append(saida, []int{a[i], a[esq], a[dir]})
				for esq < dir && a[esq] == a[esq+1] {
					esq++
				}
				for esq < dir && a[dir] == a[dir-1] {
					dir--
				}
				esq++
				dir--
			}
		}
	}
	return saida
}

func main() {
	fmt.Println(doisOrdenados([]int{2, 7, 11, 15}, 9))
	fmt.Println(tresSoma([]int{-1, 0, 1, 2, -1, -4}))
	fmt.Println(tresSoma([]int{0, 0, 0, 0}))
}
```

```output
[1 2]
[[-1 -1 2] [-1 0 1]]
[[0 0 0]]
```

```notes
16 = "Cada passo descarta um índice para sempre."
25 = "Clone primeiro: `slices.Sort` ordena no próprio lugar, e um slice divide o array com quem chamou."
29 = "Mesmo primeiro número, mesmos trios."
42 = "Depois de um acerto, os dois laços pulam os repetidos."
```

```typescript name=tres-soma.ts
function doisOrdenado(a: number[], alvo: number): number[] {
  let esq = 0;
  let dir = a.length - 1;
  while (esq < dir) {
    const soma = a[esq] + a[dir];
    if (soma === alvo) return [esq + 1, dir + 1];
    if (soma < alvo) esq++;
    else dir--;
  }
  return [];
}

function tresSoma(nums: number[]): number[][] {
  const a = nums.toSorted((x, y) => x - y); // o original fica
  const saida: number[][] = [];
  for (let i = 0; i < a.length - 2; i++) {
    if (i > 0 && a[i] === a[i - 1]) continue;
    let esq = i + 1;
    let dir = a.length - 1;
    while (esq < dir) {
      const s = a[i] + a[esq] + a[dir];
      if (s < 0) esq++;
      else if (s > 0) dir--;
      else {
        saida.push([a[i], a[esq], a[dir]]);
        while (esq < dir && a[esq] === a[esq + 1]) esq++;
        while (esq < dir && a[dir] === a[dir - 1]) dir--;
        esq++;
        dir--;
      }
    }
  }
  return saida;
}

console.log(doisOrdenado([2, 7, 11, 15], 9));
console.log(tresSoma([-1, 0, 1, 2, -1, -4]));
console.log(tresSoma([0, 0, 0, 0]));
```

```output
[ 1, 2 ]
[ [ -1, -1, 2 ], [ -1, 0, 1 ] ]
[ [ 0, 0, 0 ] ]
```

```notes
8 = "Cada passo descarta um índice para sempre."
14 = "`toSorted` devolve uma cópia ordenada: o array de quem chamou não muda."
17 = "Mesmo primeiro número, mesmos trios."
26 = "Depois do acerto, os dois while passam por cima dos repetidos."
```

```kotlin name=tres_soma.kt
fun doisOrdenado(a: IntArray, alvo: Int): IntArray {
    var esq = 0
    var dir = a.lastIndex
    while (esq < dir) {
        val soma = a[esq] + a[dir]
        if (soma == alvo)
            return intArrayOf(esq + 1, dir + 1)
        if (soma < alvo) esq++ else dir--
    }
    return intArrayOf()
}

fun tresSoma(nums: IntArray): List<List<Int>> {
    val a = nums.sortedArray() // cópia ordenada
    val out = mutableListOf<List<Int>>()
    for (i in 0..a.size - 3) {
        if (i > 0 && a[i] == a[i - 1]) continue
        var esq = i + 1
        var dir = a.lastIndex
        while (esq < dir) {
            val s = a[i] + a[esq] + a[dir]
            if (s < 0) esq++
            else if (s > 0) dir--
            else {
                out.add(listOf(a[i], a[esq], a[dir]))
                while (esq < dir &&
                    a[esq] == a[esq + 1]) esq++
                while (esq < dir &&
                    a[dir] == a[dir - 1]) dir--
                esq++
                dir--
            }
        }
    }
    return out
}

fun main() {
    val par = intArrayOf(2, 7, 11, 15)
    println(doisOrdenado(par, 9).contentToString())
    println(tresSoma(intArrayOf(-1, 0, 1, 2, -1, -4)))
    println(tresSoma(IntArray(4)))
}
```

```output
[1, 2]
[[-1, -1, 2], [-1, 0, 1]]
[[0, 0, 0]]
```

```notes
8 = "Cada passo descarta um índice para sempre."
14 = "sortedArray() devolve uma cópia ordenada: sort() reordenaria o array de quem chamou."
17 = "Mesmo primeiro número, mesmos trios."
26 = "Depois do acerto, os dois while passam por cima dos repetidos."
```

```ruby name=tres_soma.rb
def dois_ordenado(nums, alvo)
  esq = 0
  dir = nums.size - 1
  while esq < dir
    soma = nums[esq] + nums[dir]
    return [esq + 1, dir + 1] if soma == alvo

    soma < alvo ? esq += 1 : dir -= 1
  end
  []
end

def tres_soma(nums)
  ordem = nums.sort
  (0..(ordem.size - 3)).each_with_object([]) do |i, saida|
    next if i.positive? && ordem[i] == ordem[i - 1]

    pares_de(ordem, i, saida)
  end
end

def pares_de(ordem, primeiro, saida)
  esq = primeiro + 1
  dir = ordem.size - 1
  while esq < dir
    trinca = ordem.values_at(primeiro, esq, dir)
    soma = trinca.sum
    saida << trinca if soma.zero?
    esq = pular(ordem, esq, 1) if soma <= 0
    dir = pular(ordem, dir, -1) if soma >= 0
  end
end

def pular(ordem, pos, passo)
  valor = ordem[pos]
  pos += passo while pos.between?(0, ordem.size - 1) && ordem[pos] == valor
  pos
end

p dois_ordenado([2, 7, 11, 15], 9)
p tres_soma([-1, 0, 1, 2, -1, -4])
p tres_soma([0, 0, 0, 0])
```

```output
[1, 2]
[[-1, -1, 2], [-1, 0, 1]]
[[0, 0, 0]]
```

```notes
8 = "Cada passo descarta um índice de vez."
14 = "sort devolve um array novo: o array de quem chamou fica como estava."
16 = "Mesmo primeiro número, mesmas trincas."
29 = "pular salta os valores iguais: depois de um acerto, nenhuma trinca se repete."
```

```csharp name=TresSoma.cs
int[] par = [2, 7, 11, 15];
Console.WriteLine(Texto(DoisOrdenado(par, 9)));
Mostrar([-1, 0, 1, 2, -1, -4]);
Mostrar([0, 0, 0, 0]);

static void Mostrar(int[] nums) =>
    Console.WriteLine($"[{string.Join(", ",
        TresSoma(nums).Select(Texto))}]");

static string Texto(int[] t) =>
    $"[{string.Join(", ", t)}]";

static int[] DoisOrdenado(int[] a, int alvo)
{
    int esq = 0, dir = a.Length - 1;
    while (esq < dir)
    {
        var soma = a[esq] + a[dir];
        if (soma == alvo)
            return [esq + 1, dir + 1];
        if (soma < alvo) esq++; else dir--;
    }
    return [];
}

static List<int[]> TresSoma(int[] nums)
{
    int[] a = [.. nums];
    Array.Sort(a);
    var saida = new List<int[]>();
    for (var i = 0; i < a.Length - 2; i++)
    {
        if (i > 0 && a[i] == a[i - 1]) continue;
        int esq = i + 1, dir = a.Length - 1;
        while (esq < dir)
        {
            var s = a[i] + a[esq] + a[dir];
            if (s < 0) esq++;
            else if (s > 0) dir--;
            else
            {
                saida.Add([a[i], a[esq], a[dir]]);
                while (esq < dir
                    && a[esq] == a[esq + 1]) esq++;
                while (esq < dir
                    && a[dir] == a[dir - 1]) dir--;
                esq++;
                dir--;
            }
        }
    }
    return saida;
}
```

```output
[1, 2]
[[-1, -1, 2], [-1, 0, 1]]
[[0, 0, 0]]
```

```notes
21 = "Cada passo descarta um índice de vez."
28 = "Copie antes de ordenar: Array.Sort reordena o próprio array que recebe."
33 = "Mesmo primeiro número, mesmos trios."
44 = "Depois de um acerto, os dois while pulam os repetidos."
```

# Mais fundo: o que o entrevistador cava

- Maior trecho com soma k: o mapa guarda a primeira posição (no Java, putIfAbsent) e começa em {0: -1}.
- Soma divisível por k: conto restos e os mantenho não negativos, porque em várias linguagens (Java, Go) -3 % 5 dá -3.
- O 3Sum não tem algoritmo prático abaixo de O(n²): otimizo com cortes.

## ideia.md

```md
# Variações do prefixo
- **"Quantos"**: o mapa conta. **"Maior"**: guarda a primeira posição e mede `i − p`.
- **"Divisível por k"**: a chave é o resto do prefixo, mantido não negativo (no Java, `Math.floorMod`).
- Anagramas numa janela fixa: um `int[26]` de falta e um contador de letras que não batem, O(1) por passo.
- 3Sum fica em O(n²): pela **conjectura do 3SUM**, não há algoritmo prático abaixo disso. Otimizo com cortes: pulo repetidos e paro quando `a[i] > 0`.
```

```notes
2 = "O mesmo prefixo mais adiante daria um trecho mais curto."
```

```panel
kind = "table"
title = "O que o mapa guarda"
header = ["Pergunta", "Guarda", "Começa em"]
rows = [
  ["quantos", "contagem", "{0: 1}"],
  ["maior", "primeira posição", "{0: -1}"],
  ["divisível por k", "contagem de restos", "{0: 1}"],
]
```

## Variacoes.java

```java
import java.util.*;

public class Variacoes {
    static int maiorTrecho(int[] nums, int k) {
        var primeira = new HashMap<Long, Integer>();
        primeira.put(0L, -1);
        long p = 0;
        int melhor = 0;
        for (int i = 0; i < nums.length; i++) {
            p += nums[i];
            Integer ini = primeira.get(p - k);
            if (ini != null)
                melhor = Math.max(melhor, i - ini);
            primeira.putIfAbsent(p, i);
        }
        return melhor;
    }

    static int divisiveis(int[] nums, int k, boolean fm) {
        var restos = new HashMap<Integer, Integer>();
        restos.put(0, 1);
        int p = 0, total = 0;
        for (int x : nums) {
            p = fm ? Math.floorMod(p + x, k)
                : (p + x) % k;
            total += restos.getOrDefault(p, 0);
            restos.merge(p, 1, Integer::sum);
        }
        return total;
    }

    public static void main(String[] args) {
        System.out.println("maior trecho: " + maiorTrecho(
            new int[] {1, -1, 5, -2, 3}, 3));
        int[] a = {4, 5, 0, -2, -3, 1};
        System.out.println("floorMod: "
            + divisiveis(a, 5, true));
        System.out.println("%:        "
            + divisiveis(a, 5, false));
    }
}
```

```output
maior trecho: 4
floorMod: 7
%:        4
```

```notes
6 = "O prefixo vazio fica \"antes\" do índice 0."
24 = "Em Java, % segue o sinal do dividendo: -3 % 5 dá -3, não 2. O resto negativo vira outra chave: 4 em vez de 7."
```

```rust name=variacoes.rs
use std::collections::HashMap;

fn maior_subarray(nums: &[i32], k: i64) -> isize {
    let mut primeiro: HashMap<i64, isize> = HashMap::new();
    primeiro.insert(0, -1);
    let (mut p, mut melhor) = (0i64, 0);
    for (i, &x) in nums.iter().enumerate() {
        p += x as i64;
        if let Some(&ini) = primeiro.get(&(p - k)) {
            melhor = melhor.max(i as isize - ini);
        }
        primeiro.entry(p).or_insert(i as isize);
    }
    melhor
}

fn divisiveis(nums: &[i32], k: i32, euclid: bool) -> i32 {
    let mut restos: HashMap<i32, i32> = HashMap::new();
    restos.insert(0, 1);
    let (mut p, mut total) = (0, 0);
    for &x in nums {
        p = if euclid { (p + x).rem_euclid(k) } else { (p + x) % k };
        total += restos.get(&p).copied().unwrap_or(0);
        *restos.entry(p).or_insert(0) += 1;
    }
    total
}

fn main() {
    println!("maior: {}", maior_subarray(&[1, -1, 5, -2, 3], 3));
    let a = [4, 5, 0, -2, -3, 1];
    println!("rem_euclid: {}", divisiveis(&a, 5, true));
    println!("%:          {}", divisiveis(&a, 5, false));
}
```

```output
maior: 4
rem_euclid: 7
%:          4
```

```notes
5 = "O prefixo vazio fica \"antes\" do índice 0."
12 = "`or_insert` é o putIfAbsent da API de entry: a primeira posição vale."
22 = "Em Rust, `%` é o resto e segue o sinal do dividendo: -3 % 5 dá -3. O resto negativo vira outra chave: 4 em vez de 7."
```

```python name=variacoes.py
import math
from collections import Counter


def maior_trecho(nums, k):
    primeira = {0: -1}
    p = melhor = 0
    for i, x in enumerate(nums):
        p += x
        if p - k in primeira:
            melhor = max(melhor, i - primeira[p - k])
        primeira.setdefault(p, i)
    return melhor


def divisiveis(nums, k, piso):
    restos = Counter({0: 1})
    p = total = 0
    for x in nums:
        p = (p + x) % k if piso else math.fmod(p + x, k)
        total += restos[p]
        restos[p] += 1
    return total


print("maior trecho:", maior_trecho([1, -1, 5, -2, 3], 3))
a = [4, 5, 0, -2, -3, 1]
print("%:        ", divisiveis(a, 5, True))
print("math.fmod:", divisiveis(a, 5, False))
```

```output
maior trecho: 4
%:         7
math.fmod: 4
```

```notes
6 = "O prefixo vazio fica \"antes\" do índice 0."
12 = "O `setdefault` só grava se a chave é nova: a primeira posição vale."
20 = "O `%` do Python segue o divisor: -3 % 5 dá 2. O `math.fmod` segue o dividendo, como o `%` do Java: conta 4, não 7."
```

```go name=variacoes.go
package main

import "fmt"

func maiorTrecho(nums []int, k int) int {
	primeira := map[int]int{0: -1}
	p, melhor := 0, 0
	for i, x := range nums {
		p += x
		if ini, ok := primeira[p-k]; ok {
			melhor = max(melhor, i-ini)
		}
		if _, ok := primeira[p]; !ok {
			primeira[p] = i
		}
	}
	return melhor
}

func divisiveis(nums []int, k int, ajustar bool) int {
	restos := map[int]int{0: 1}
	p, total := 0, 0
	for _, x := range nums {
		p = (p + x) % k
		if ajustar && p < 0 {
			p += k
		}
		total += restos[p]
		restos[p]++
	}
	return total
}

func main() {
	nums := []int{1, -1, 5, -2, 3}
	fmt.Println("maior:", maiorTrecho(nums, 3))
	a := []int{4, 5, 0, -2, -3, 1}
	fmt.Println("ajustado:", divisiveis(a, 5, true))
	fmt.Println("%:       ", divisiveis(a, 5, false))
}
```

```output
maior: 4
ajustado: 7
%:        4
```

```notes
6 = "O prefixo vazio fica \"antes\" do índice 0."
13 = "Grava só se a chave é nova: a primeira posição vence."
24 = "`%` segue o sinal do dividendo: -3 % 5 dá -3. Sem o ajuste, vira outra chave: 4 em vez de 7."
```

```typescript name=variacoes.ts
function maiorTrecho(nums: number[], k: number): number {
  const primeira = new Map<number, number>([[0, -1]]);
  let p = 0;
  let melhor = 0;
  for (let i = 0; i < nums.length; i++) {
    p += nums[i];
    const ini = primeira.get(p - k);
    if (ini !== undefined) melhor = Math.max(melhor, i - ini);
    if (!primeira.has(p)) primeira.set(p, i);
  }
  return melhor;
}

function divisiveis(nums: number[], k: number, ajusta: boolean): number {
  const restos = new Map<number, number>([[0, 1]]);
  let p = 0;
  let total = 0;
  for (const x of nums) {
    p = (p + x) % k;
    if (ajusta && p < 0) p += k;
    total += restos.get(p) ?? 0;
    restos.set(p, (restos.get(p) ?? 0) + 1);
  }
  return total;
}

console.log("maior trecho:", maiorTrecho([1, -1, 5, -2, 3], 3));
const a = [4, 5, 0, -2, -3, 1];
console.log("ajustado:", divisiveis(a, 5, true));
console.log("%:       ", divisiveis(a, 5, false));
```

```output
maior trecho: 4
ajustado: 7
%:        4
```

```notes
2 = "O prefixo vazio fica \"antes\" do índice 0."
9 = "Só grava se a chave é nova: a primeira posição vale."
19 = "`%` segue o sinal do dividendo: -3 % 5 dá -3. Sem ajuste vira outra chave: 4 em vez de 7."
```

```kotlin name=variacoes.kt
fun maiorTrecho(nums: IntArray, k: Long): Int {
    val primeira = hashMapOf(0L to -1)
    var p = 0L
    var melhor = 0
    for ((i, x) in nums.withIndex()) {
        p += x
        primeira[p - k]?.let { melhor = maxOf(melhor, i - it) }
        primeira.putIfAbsent(p, i)
    }
    return melhor
}

fun divisiveis(nums: IntArray, k: Int, mod: Boolean): Int {
    val restos = hashMapOf(0 to 1)
    var p = 0
    var total = 0
    for (x in nums) {
        p = if (mod) (p + x).mod(k) else (p + x) % k
        val antes = restos.getOrDefault(p, 0)
        total += antes
        restos[p] = antes + 1
    }
    return total
}

fun main() {
    val nums = intArrayOf(1, -1, 5, -2, 3)
    println("maior trecho: ${maiorTrecho(nums, 3)}")
    val a = intArrayOf(4, 5, 0, -2, -3, 1)
    println("mod: ${divisiveis(a, 5, true)}")
    println("%:   ${divisiveis(a, 5, false)}")
}
```

```output
maior trecho: 4
mod: 7
%:   4
```

```notes
2 = "O prefixo vazio fica \"antes\" do índice 0."
18 = "% segue o sinal do dividendo: -3 % 5 dá -3; mod() dá 2. Com %, o resto negativo vira outra chave: 4 em vez de 7."
```

```ruby name=variacoes.rb
def maior_trecho(nums, alvo)
  primeiro = { 0 => -1 }
  soma = melhor = 0
  nums.each_with_index do |x, i|
    soma += x
    ini = primeiro[soma - alvo]
    melhor = [melhor, i - ini].max if ini
    primeiro[soma] ||= i
  end
  melhor
end

def divisiveis(nums, divisor)
  restos = Hash.new(0)
  restos[0] = 1
  resto = total = 0
  nums.each do |x|
    resto = yield(resto + x, divisor)
    total += restos[resto]
    restos[resto] += 1
  end
  total
end

puts "maior trecho: #{maior_trecho([1, -1, 5, -2, 3], 3)}"
a = [4, 5, 0, -2, -3, 1]
puts "%:         #{divisiveis(a, 5) { |x, k| x % k }}"
puts "remainder: #{divisiveis(a, 5) { |x, k| x.remainder(k) }}"
```

```output
maior trecho: 4
%:         7
remainder: 4
```

```notes
2 = "O prefixo vazio fica \"antes\" do índice 0."
8 = "O mesmo prefixo mais adiante daria um trecho menor."
18 = "Em Ruby, % segue o sinal do divisor: -3 % 5 dá 2. remainder segue o dividendo: dá -3, outra chave, e a contagem cai de 7 para 4."
```

```csharp name=Variacoes.cs
Console.WriteLine("maior trecho: "
    + MaiorTrecho([1, -1, 5, -2, 3], 3));
int[] a = [4, 5, 0, -2, -3, 1];
Console.WriteLine($"resto >= 0: {Divisiveis(a, 5, true)}");
Console.WriteLine($"%:          {Divisiveis(a, 5, false)}");

static int MaiorTrecho(int[] nums, int k)
{
    var primeira = new Dictionary<long, int> { [0] = -1 };
    long p = 0;
    var melhor = 0;
    for (var i = 0; i < nums.Length; i++)
    {
        p += nums[i];
        if (primeira.TryGetValue(p - k, out var ini))
            melhor = Math.Max(melhor, i - ini);
        primeira.TryAdd(p, i);
    }
    return melhor;
}

static int Divisiveis(int[] nums, int k, bool positivo)
{
    var restos = new Dictionary<int, int> { [0] = 1 };
    int p = 0, total = 0;
    foreach (var x in nums)
    {
        p = (p + x) % k;
        if (positivo && p < 0) p += k;
        total += restos.GetValueOrDefault(p);
        restos[p] = restos.GetValueOrDefault(p) + 1;
    }
    return total;
}
```

```output
maior trecho: 4
resto >= 0: 7
%:          4
```

```notes
9 = "O prefixo vazio fica \"antes\" do índice 0."
17 = "TryAdd não troca uma chave já gravada: fica a primeira posição."
28 = "Em C#, % segue o sinal do dividendo: -3 % 5 dá -3, não 2. O resto negativo vira outra chave: 4 em vez de 7."
```
