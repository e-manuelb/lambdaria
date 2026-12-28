+++
title = "Busca e índice invertido"
npc = "Mestre Bartolomeu Remissivo"
hello = [
  "Shhh. Ninguém aqui folheia as trezentas estantes.",
  "A gente vai ao índice remissivo. Mas a palavra tem de estar escrita do jeito do índice.",
]
after = "Padronize na entrada e na pergunta. E não se impressione com quem repete a palavra."

[techniques.same-analyzer]
name = "Mesmo analyzer nos dois lados"
desc = "Texto indexado e texto buscado passam pelo mesmo analyzer, senão \"Café\" nunca casa com \"cafe\"."

[techniques.bm25-saturation]
name = "BM25 com saturação"
desc = "Termo raro vale mais, repetir a palavra satura e documento longo é normalizado pelo tamanho."
+++

# Do LIKE ao índice invertido

- LIKE com curinga no início não usa B-tree: lê a tabela inteira a cada busca, sem tratar acento e sem relevância.
- O índice invertido guarda termo → lista ordenada de ids, a posting list, como o índice remissivo de um livro.
- AND é cruzar listas ordenadas com dois ponteiros, em O(n + m), sem abrir nenhum texto.
- Antes de subir um cluster, o PostgreSQL resolve muito: pg_trgm para trecho, tsvector para busca textual moderada.

## ideia.md

```md
# Do LIKE ao índice invertido
- No SQL (Structured Query Language, Linguagem de Consulta Estruturada), `LIKE '%cafe%'` com curinga no início lê a tabela inteira, a cada busca.
- O B-tree só ajuda no prefixo, `LIKE 'cafe%'`. E o LIKE não trata acento nem ordena por relevância.
- O **índice invertido** troca documento → palavras por **palavra → documentos**, como o índice remissivo do livro.
- Cada termo tem uma **posting list**: os ids dos documentos que o contêm, **em ordem**.
- Buscar vira ler poucas listas. AND é cruzá-las, sem abrir nenhum texto.
```

```notes
5 = "A lista também guarda posições: é o que permite a phrase query \"café coado\", juntos e em ordem."
```

```panel
kind = "table"
title = "Banco ou motor?"
caption = "A primeira pergunta é se o banco que você já tem resolve."
header = ["Opção", "Serve para"]
rows = [
  ["`pg_trgm` + índice GIN (Generalized Inverted Index, Índice Invertido Generalizado)", "busca por trecho: LIKE rápido, sem ranking"],
  ["`tsvector` + GIN", "índice invertido no banco, dicionário `portuguese`, ranking com `ts_rank`"],
  ["Elasticsearch", "volume grande, relevância ajustável, facetas"],
]
```

## IndiceInvertido.java

```java
import java.util.*;

public class IndiceInvertido {
    static Set<String> STOP = Set.of("de", "da",
        "do", "e", "em", "para", "com", "o", "a");
    // termo -> ids dos documentos, em ordem
    static Map<String, List<Integer>> indice =
        new TreeMap<>();

    // analyzer mínimo: só minúsculas (cap. 2)
    static List<String> analisar(String txt) {
        String s = txt.toLowerCase(Locale.ROOT);
        List<String> out = new ArrayList<>();
        for (String t : s.split("[^\\p{L}\\p{N}]+"))
            if (!t.isEmpty() && !STOP.contains(t))
                out.add(t);
        return out;
    }

    static void indexar(int id, String texto) {
        var termos = analisar(texto);
        for (String t : new HashSet<>(termos))
            indice.computeIfAbsent(t,
                k -> new ArrayList<>()).add(id);
    }

    static List<Integer> intersecao(
            List<Integer> a, List<Integer> b) {
        List<Integer> out = new ArrayList<>();
        int i = 0, j = 0;
        while (i < a.size() && j < b.size()) {
            int da = a.get(i), db = b.get(j);
            if (da == db) { out.add(da); i++; j++; }
            else if (da < db) i++;
            else j++;
        }
        return out;
    }

    public static void main(String[] args) {
        String[] docs = {
            "Café torrado em grãos 1kg",
            "Cafeteira elétrica para café coado",
            "Café solúvel tradicional",
            "Filtro de papel para café coado",
            "Chá verde orgânico",
            "Caneca térmica para café e chá",
            "Café café café: kit degustação"
                + " com três cafés especiais",
        };
        for (int i = 0; i < docs.length; i++)
            indexar(i + 1, docs[i]);
        var cafe = indice.get("café");
        var coado = indice.get("coado");
        System.out.println("café → " + cafe);
        System.out.println("coado → " + coado);
        System.out.println("café AND coado → "
            + intersecao(cafe, coado));
        System.out.println("coado: LIKE lê "
            + docs.length + " docs; o índice, "
            + coado.size() + " postings");
    }
}
```

```output
café → [1, 2, 3, 4, 6, 7]
coado → [2, 4]
café AND coado → [2, 4]
coado: LIKE lê 7 docs; o índice, 2 postings
```

```notes
24 = "Os ids chegam em ordem crescente: acrescentar no fim mantém a lista ordenada."
34 = "Avança quem está atrás: cada lista é lida uma vez, O(n + m)."
```

```kotlin name=indice_invertido.kt
val STOP = setOf("de", "da",
    "do", "e", "em", "para", "com", "o", "a")
// termo -> ids dos documentos, em ordem
val indice = sortedMapOf<String, MutableList<Int>>()

// analyzer mínimo: só minúsculas (cap. 2)
fun analisar(txt: String): List<String> =
    txt.lowercase()
        .split(Regex("[^\\p{L}\\p{N}]+"))
        .filter { it.isNotEmpty() && it !in STOP }

fun indexar(id: Int, texto: String) {
    for (t in analisar(texto).toSet())
        indice.getOrPut(t) { mutableListOf() }.add(id)
}

fun intersecao(a: List<Int>, b: List<Int>): List<Int> {
    val saida = mutableListOf<Int>()
    var i = 0
    var j = 0
    while (i < a.size && j < b.size) {
        when {
            a[i] < b[j] -> i++
            a[i] > b[j] -> j++
            else -> { saida += a[i]; i++; j++ }
        }
    }
    return saida
}

fun main() {
    val docs = listOf(
        "Café torrado em grãos 1kg",
        "Cafeteira elétrica para café coado",
        "Café solúvel tradicional",
        "Filtro de papel para café coado",
        "Chá verde orgânico",
        "Caneca térmica para café e chá",
        "Café café café: kit degustação" +
            " com três cafés especiais",
    )
    docs.forEachIndexed { i, d -> indexar(i + 1, d) }
    val cafe = indice.getValue("café")
    val coado = indice.getValue("coado")
    println("café → $cafe")
    println("coado → $coado")
    val ambos = intersecao(cafe, coado)
    println("café AND coado → $ambos")
    println("coado: LIKE lê ${docs.size} docs; " +
        "o índice, ${coado.size} postings")
}
```

```output
café → [1, 2, 3, 4, 6, 7]
coado → [2, 4]
café AND coado → [2, 4]
coado: LIKE lê 7 docs; o índice, 2 postings
```

```notes
14 = "Os ids chegam em ordem crescente: acrescentar no fim mantém a lista ordenada."
23 = "Avança quem está atrás: cada lista é lida uma vez, O(n + m)."
```

```python name=indice_invertido.py
import re
from collections import defaultdict

STOP = {"de", "da", "do", "e", "em", "para", "com", "o", "a"}
indice: defaultdict[str, list[int]] = defaultdict(list)

# só minúsculas (cap. 2)
def analisar(texto: str) -> list[str]:
    palavras = re.findall(r"[^\W_]+", texto.lower())
    return [w for w in palavras if w not in STOP]

def indexar(doc_id: int, texto: str) -> None:
    for termo in set(analisar(texto)):
        indice[termo].append(doc_id)

def cruzar(a: list[int], b: list[int]) -> list[int]:
    saida: list[int] = []
    i = j = 0
    while i < len(a) and j < len(b):
        if a[i] == b[j]:
            saida.append(a[i])
            i += 1
            j += 1
        elif a[i] < b[j]:
            i += 1
        else:
            j += 1
    return saida

docs = [
    "Café torrado em grãos 1kg",
    "Cafeteira elétrica para café coado",
    "Café solúvel tradicional",
    "Filtro de papel para café coado",
    "Chá verde orgânico",
    "Caneca térmica para café e chá",
    "Café café café: kit degustação"
    " com três cafés especiais",
]
for doc_id, texto in enumerate(docs, start=1):
    indexar(doc_id, texto)
cafe = indice["café"]
coado = indice["coado"]
print("café →", cafe)
print("coado →", coado)
print("café AND coado →", cruzar(cafe, coado))
print(f"coado: LIKE lê {len(docs)} docs; "
      f"o índice, {len(coado)} postings")
```

```output
café → [1, 2, 3, 4, 6, 7]
coado → [2, 4]
café AND coado → [2, 4]
coado: LIKE lê 7 docs; o índice, 2 postings
```

```notes
14 = "Os ids chegam em ordem: acrescentar mantém a lista ordenada."
24 = "Cada lista é lida uma vez: O(n + m)."
```

```typescript name=indice-invertido.ts
const STOP = new Set(["de", "da", "do", "e", "em",
  "para", "com", "o", "a"]);
// termo -> ids dos documentos, em ordem
const indice = new Map<string, number[]>();

// analyzer mínimo: só minúsculas (cap. 2)
const analisar = (txt: string) =>
  txt.toLowerCase()
    .split(/[^\p{L}\p{N}]+/u)
    .filter(t => t && !STOP.has(t));

function indexar(id: number, texto: string) {
  for (const t of new Set(analisar(texto))) {
    const lista = indice.get(t) ?? [];
    lista.push(id);
    indice.set(t, lista);
  }
}

function intersecao(a: number[], b: number[]) {
  const out: number[] = [];
  let i = 0, j = 0;
  while (i < a.length && j < b.length) {
    const da = a[i], db = b[j];
    if (da === db) { out.push(da); i++; j++; }
    else if (da < db) i++;
    else j++;
  }
  return out;
}

const docs = [
  "Café torrado em grãos 1kg",
  "Cafeteira elétrica para café coado",
  "Café solúvel tradicional",
  "Filtro de papel para café coado",
  "Chá verde orgânico",
  "Caneca térmica para café e chá",
  "Café café café: kit degustação"
    + " com três cafés especiais",
];
docs.forEach((d, i) => indexar(i + 1, d));
const cafe = indice.get("café")!;
const coado = indice.get("coado")!;
const lista = (ids: number[]) => `[${ids.join(", ")}]`;
console.log(`café → ${lista(cafe)}`);
console.log(`coado → ${lista(coado)}`);
console.log(
  `café AND coado → ${lista(intersecao(cafe, coado))}`);
console.log(`coado: LIKE lê ${docs.length} docs; `
  + `o índice, ${coado.length} postings`);
```

```output
café → [1, 2, 3, 4, 6, 7]
coado → [2, 4]
café AND coado → [2, 4]
coado: LIKE lê 7 docs; o índice, 2 postings
```

```notes
15 = "Os ids chegam em ordem crescente: acrescentar no fim mantém a lista ordenada."
26 = "Avança quem está atrás: cada lista é lida uma vez, O(n + m)."
```

```go name=indice_invertido.go
package main

import (
	"fmt"
	"slices"
	"strings"
	"unicode"
)

var STOP = []string{"de", "da", "do", "e", "em",
	"para", "com", "o", "a"}

// termo -> ids dos documentos, em ordem
var indice = map[string][]int{}

// analyzer mínimo: só minúsculas (cap. 2)
func analisar(texto string) []string {
	words := strings.FieldsFunc(strings.ToLower(texto),
		func(r rune) bool {
			return !unicode.IsLetter(r) && !unicode.IsNumber(r)
		})
	return slices.DeleteFunc(words, func(w string) bool {
		return slices.Contains(STOP, w)
	})
}

func indexar(id int, texto string) {
	termos := analisar(texto)
	slices.Sort(termos)
	for _, t := range slices.Compact(termos) {
		indice[t] = append(indice[t], id)
	}
}

func intersecao(a, b []int) []int {
	var out []int
	i, j := 0, 0
	for i < len(a) && j < len(b) {
		switch {
		case a[i] == b[j]:
			out = append(out, a[i])
			i++
			j++
		case a[i] < b[j]:
			i++
		default:
			j++
		}
	}
	return out
}

func main() {
	docs := []string{
		"Café torrado em grãos 1kg",
		"Cafeteira elétrica para café coado",
		"Café solúvel tradicional",
		"Filtro de papel para café coado",
		"Chá verde orgânico",
		"Caneca térmica para café e chá",
		"Café café café: kit degustação" +
			" com três cafés especiais",
	}
	for i, d := range docs {
		indexar(i+1, d)
	}
	cafe := indice["café"]
	coado := indice["coado"]
	fmt.Println("café →", cafe)
	fmt.Println("coado →", coado)
	fmt.Println("café AND coado →",
		intersecao(cafe, coado))
	fmt.Printf("coado: LIKE lê %d docs; o índice, "+
		"%d postings\n", len(docs), len(coado))
}
```

```output
café → [1 2 3 4 6 7]
coado → [2 4]
café AND coado → [2 4]
coado: LIKE lê 7 docs; o índice, 2 postings
```

```notes
31 = "Os ids chegam em ordem crescente: acrescentar no fim mantém a lista ordenada."
44 = "Avança quem está atrás: cada lista é lida uma vez, O(n + m)."
```

```ruby name=indice_invertido.rb
STOP = Set["de", "da", "do", "e", "em", "para", "com", "o", "a"]

# analyzer mínimo: só minúsculas (cap. 2)
def analisar(texto)
  palavras = texto.downcase.split(/[^\p{L}\p{N}]+/)
  palavras.reject { it.empty? || STOP.include?(it) }
end

def intersecao(esquerda, direita)
  saida = []
  j = 0
  esquerda.each do |id|
    j += 1 while j < direita.size && direita[j] < id
    saida << id if direita[j] == id
  end
  saida
end

docs = [
  "Café torrado em grãos 1kg",
  "Cafeteira elétrica para café coado",
  "Café solúvel tradicional",
  "Filtro de papel para café coado",
  "Chá verde orgânico",
  "Caneca térmica para café e chá",
  "Café café café: kit degustação com três cafés especiais"
]

# termo -> ids dos documentos
indice = Hash.new { |hash, termo| hash[termo] = [] }
docs.each.with_index(1) do |texto, id|
  analisar(texto).uniq.each { indice[it] << id }
end

cafe = indice["café"]
coado = indice["coado"]
puts "café → #{cafe}"
puts "coado → #{coado}"
puts "café AND coado → #{intersecao(cafe, coado)}"
puts "coado: LIKE lê #{docs.size} docs; " \
     "o índice, #{coado.size} postings"
```

```output
café → [1, 2, 3, 4, 6, 7]
coado → [2, 4]
café AND coado → [2, 4]
coado: LIKE lê 7 docs; o índice, 2 postings
```

```notes
32 = "Os ids chegam em ordem crescente: acrescentar no fim mantém a lista ordenada."
13 = "Avança quem está atrás: cada lista é lida uma vez, O(n + m)."
```

## incidente-campanha.log

{{quiz:c1-incident-1}}

# O analyzer decide o que casa

- O analyzer tokeniza, põe em minúsculas, tira acento e stopwords e, se quiser, faz stemming.
- O mesmo analyzer roda na indexação e na consulta; senão "Café" nunca acha "cafe".
- text é analisado para busca; keyword guarda o valor inteiro para filtro, ordenação e agregação.
- match passa a consulta pelo analyzer; term procura o literal, então term só em keyword.

## ideia.md

```md
# O analyzer decide o que casa
Na indexação, o **analyzer** padroniza cada texto:
- quebra em palavras (tokeniza) e põe em minúsculas;
- tira acento (`asciifolding`) e stopwords como "de" e "para";
- se quiser, **stemming**: plural e singular viram o mesmo termo.
**Regra de ouro**: o mesmo analyzer roda na consulta.
Campo **text** é analisado e vira termos. **keyword** guarda o valor inteiro: filtro, ordenação, agregação.
**match** passa a consulta pelo analyzer; **term** procura o literal. Use term só em keyword.
```

```notes
5 = "Sem stemming, \"cafe\" e \"cafes\" são termos diferentes."
```

```panel
kind = "table"
title = "Português na busca"
caption = "No Spring: `@Field(type = FieldType.Text, analyzer = \"pt_busca\")` no nome; `FieldType.Keyword` no sku."
header = ["Usuário digita", "Ferramenta"]
rows = [
  ["\"cafe\" sem acento", "`asciifolding`, na indexação e na consulta"],
  ["\"pagamentos\" no plural", "analyzer `brazilian` ou stemmer leve"],
  ["\"bolto\" com erro", "`match` com `fuzziness: AUTO`"],
  ["\"bloqueto\" por \"boleto\"", "`synonym_graph` no analyzer de busca"],
]
```

## Analisador.java

```java
import java.text.Normalizer;
import java.util.*;

public class Analisador {
    static Set<String> STOP = Set.of("de", "para");

    static List<String> analisar(String txt) {
        String s = Normalizer
            .normalize(txt, Normalizer.Form.NFD)
            .replaceAll("\\p{M}", "")
            .toLowerCase(Locale.ROOT);
        List<String> out = new ArrayList<>();
        for (String t : s.split("[^\\p{L}\\p{N}]+"))
            if (!t.isEmpty() && !STOP.contains(t))
                out.add(t);
        return out;
    }

    public static void main(String[] args) {
        var q = analisar("Café").get(0);
        System.out.println("Café → " + q);
        for (String txt : List.of(
                "Filtro de Papel para CAFÉ",
                "cafés", "cafeteira")) {
            var t = analisar(txt);
            String casa = t.contains(q)
                ? "casa" : "não casa";
            System.out.println(txt + " → " + t
                + " " + casa);
        }
    }
}
```

```output
Café → cafe
Filtro de Papel para CAFÉ → [filtro, papel, cafe] casa
cafés → [cafes] não casa
cafeteira → [cafeteira] não casa
```

```notes
9 = "NFD (Normalization Form Decomposed, Forma de Normalização Decomposta) separa \"é\" em \"e\" + acento."
10 = "Remove só as marcas: o acento que ficou solto."
24 = "\"cafe\" não casa com pedaço de palavra, ao contrário do LIKE. Para plural, stemming."
```

```kotlin name=analisador.kt
import java.text.Normalizer

val STOP = setOf("de", "para")

fun analisar(txt: String): List<String> =
    Normalizer.normalize(txt, Normalizer.Form.NFD)
        .replace(Regex("\\p{M}"), "")
        .lowercase()
        .split(Regex("[^\\p{L}\\p{N}]+"))
        .filter { it.isNotEmpty() && it !in STOP }

fun main() {
    val q = analisar("Café").first()
    println("Café → $q")
    for (txt in listOf(
            "Filtro de Papel para CAFÉ",
            "cafés", "cafeteira")) {
        val t = analisar(txt)
        val casa = if (q in t) "casa" else "não casa"
        println("$txt → $t $casa")
    }
}
```

```output
Café → cafe
Filtro de Papel para CAFÉ → [filtro, papel, cafe] casa
cafés → [cafes] não casa
cafeteira → [cafeteira] não casa
```

```notes
6 = "NFD (Normalization Form Decomposed, Forma de Normalização Decomposta) separa \"é\" em \"e\" + acento."
7 = "Remove só as marcas: o acento que ficou solto."
19 = "\"cafe\" não casa com pedaço de palavra, ao contrário do LIKE. Para plural, stemming."
```

```python name=analisador.py
import re
import unicodedata

STOP = {"de", "para"}

def analisar(texto: str) -> list[str]:
    nfd = unicodedata.normalize("NFD", texto)
    simples = "".join(
        c for c in nfd if not unicodedata.combining(c)
    )
    palavras = re.findall(r"[^\W_]+", simples.lower())
    return [w for w in palavras if w not in STOP]

q = analisar("Café")[0]
print(f"Café → {q}")
for texto in ("Filtro de Papel para CAFÉ", "cafés", "cafeteira"):
    termos = analisar(texto)
    achou = q in termos
    veredito = "casa" if achou else "não casa"
    print(f"{texto} → {termos} {veredito}")
```

```output
Café → cafe
Filtro de Papel para CAFÉ → ['filtro', 'papel', 'cafe'] casa
cafés → ['cafes'] não casa
cafeteira → ['cafeteira'] não casa
```

```notes
7 = "NFD (Normalization Form Decomposed, forma decomposta) separa \"é\" em \"e\" + acento."
9 = "`combining` é diferente de zero nas marcas: tira só o acento que ficou solto."
18 = "\"cafe\" não casa com pedaço de palavra, ao contrário do LIKE. Para plural, stemming."
```

```typescript name=analisador.ts
const STOP = new Set(["de", "para"]);

const analisar = (txt: string) =>
  txt
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .split(/[^\p{L}\p{N}]+/u)
    .filter(t => t && !STOP.has(t));

const q = analisar("Café")[0];
console.log(`Café → ${q}`);
for (const txt of [
  "Filtro de Papel para CAFÉ",
  "cafés", "cafeteira",
]) {
  const t = analisar(txt);
  const casa = t.includes(q) ? "casa" : "não casa";
  console.log(`${txt} → [${t.join(", ")}] ${casa}`);
}
```

```output
Café → cafe
Filtro de Papel para CAFÉ → [filtro, papel, cafe] casa
cafés → [cafes] não casa
cafeteira → [cafeteira] não casa
```

```notes
5 = "NFD (Normalization Form Decomposed, Forma de Normalização Decomposta) separa \"é\" em \"e\" + acento."
6 = "Remove só as marcas: o acento que ficou solto."
18 = "\"cafe\" não casa com pedaço de palavra, ao contrário do LIKE. Para plural, stemming."
```

```go name=analisador.go
package main

import (
	"fmt"
	"slices"
	"strings"
	"unicode"
)

var STOP = []string{"de", "para"}

// sem NFD na biblioteca padrão: uma tabela dos
// acentos do português, e depois as marcas soltas
var acentos = strings.NewReplacer(
	"á", "a", "à", "a", "â", "a", "ã", "a",
	"é", "e", "ê", "e", "í", "i",
	"ó", "o", "ô", "o", "õ", "o",
	"ú", "u", "ç", "c")

func dobrar(texto string) string {
	s := acentos.Replace(strings.ToLower(texto))
	return strings.Map(func(r rune) rune {
		if unicode.Is(unicode.Mn, r) {
			return -1
		}
		return r
	}, s)
}

func analisar(texto string) []string {
	words := strings.FieldsFunc(dobrar(texto),
		func(r rune) bool {
			return !unicode.IsLetter(r) && !unicode.IsNumber(r)
		})
	return slices.DeleteFunc(words, func(w string) bool {
		return slices.Contains(STOP, w)
	})
}

func main() {
	q := analisar("Café")[0]
	fmt.Println("Café →", q)
	for _, texto := range []string{
		"Filtro de Papel para CAFÉ",
		"cafés", "cafeteira",
	} {
		termos := analisar(texto)
		casa := "não casa"
		if slices.Contains(termos, q) {
			casa = "casa"
		}
		fmt.Println(texto, "→", termos, casa)
	}
}
```

```output
Café → cafe
Filtro de Papel para CAFÉ → [filtro papel cafe] casa
cafés → [cafes] não casa
cafeteira → [cafeteira] não casa
```

```notes
12 = "`golang.org/x/text/unicode/norm` faz NFD; no **go-elasticsearch**, o `pt_search` vai no JSON do mapeamento."
14 = "Cada par troca a letra acentuada, já composta, pela letra pura."
23 = "Mn é a categoria das marcas soltas, como o acento de um texto em NFD (Normalization Form Decomposed, forma decomposta)."
45 = "\"cafe\" não casa com pedaço de palavra, ao contrário do LIKE. Para plural, stemming."
```

```ruby name=analisador.rb
STOP = Set["de", "para"]

def analisar(texto)
  limpo = texto.unicode_normalize(:nfd).gsub(/\p{M}/, "")
  palavras = limpo.downcase.split(/[^\p{L}\p{N}]+/)
  palavras.reject { it.empty? || STOP.include?(it) }
end

q = analisar("Café").first
puts "Café → #{q}"
["Filtro de Papel para CAFÉ", "cafés", "cafeteira"].each do |texto|
  termos = analisar(texto)
  veredito = termos.include?(q) ? "casa" : "não casa"
  puts "#{texto} → [#{termos.join(", ")}] #{veredito}"
end
```

```output
Café → cafe
Filtro de Papel para CAFÉ → [filtro, papel, cafe] casa
cafés → [cafes] não casa
cafeteira → [cafeteira] não casa
```

```notes
4 = "NFD (Normalization Form Decomposed, Forma de Normalização Decomposta) separa \"é\" em \"e\" + acento; o `gsub` remove só a marca solta."
13 = "\"cafe\" não casa com pedaço de palavra, ao contrário do LIKE. Para plural, stemming."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Relevância: termo raro vale mais

- TF diz quanto o documento fala do termo; IDF diz quão raro ele é na coleção.
- O TF-IDF puro premia repetir a palavra sem limite e favorece texto longo.
- O BM25 satura a repetição com k1 e normaliza pelo tamanho com b; é o padrão do Lucene, logo do Elasticsearch.
- Em produção, combino o score de texto com sinais de negócio e confiro a conta com explain.

## ideia.md

```md
# Relevância: termo raro vale mais
Pista "usa sapato" não separa ninguém; "tatuagem de âncora" separa um em mil.
- **TF** (term frequency, frequência do termo): quanto o documento fala do termo.
- **IDF** (inverse document frequency, frequência inversa nos documentos): quão raro o termo é na coleção.
- O **TF-IDF** multiplica os dois: repetir sobe sem limite, e texto longo ganha.
- O **BM25** (Best Matching 25, Melhor Correspondência 25) **satura** a repetição (k1 = 1,2) e **normaliza** pelo tamanho (b = 0,75).
- É o padrão do Lucene, logo do Elasticsearch.
BM25 só mede texto. Estoque, vendas e recência entram somados ao score, com `function_score` ou `rank_feature`.
```

```panel
kind = "bars"
title = "Score de \"cafe\" no Busca.java"
caption = "3 ocorrências, só 13% a mais."
items = [
  { label = "doc 1 (tf 1, 2 termos)", value = 0.255, color = "tipo", text = "0,255" },
  { label = "doc 3 (tf 3, 6 termos)", value = 0.287, color = "acento", text = "0,287" },
]
```

## Busca.java

```java
import java.text.Normalizer;
import java.util.*;

public class Busca {
    static Set<String> STOP = Set.of("de", "com");

    // o MESMO analyzer indexa e consulta
    static List<String> analisar(String txt) {
        String s = Normalizer
            .normalize(txt, Normalizer.Form.NFD)
            .replaceAll("\\p{M}", "")
            .toLowerCase(Locale.ROOT);
        List<String> out = new ArrayList<>();
        for (String t : s.split("[^\\p{L}\\p{N}]+"))
            if (!t.isEmpty() && !STOP.contains(t))
                out.add(t);
        return out;
    }

    public static void main(String[] args) {
        String[] docs = { "Café coado", "Chá verde",
            "Café café café: kit com três cafés" };
        String q = analisar("CAFÉ").get(0);
        System.out.println("\"CAFÉ\" vira " + q);
        var ts = new ArrayList<List<String>>();
        double N = docs.length, n = 0, soma = 0;
        for (String d : docs) {
            var t = analisar(d);
            ts.add(t);
            soma += t.size();
            if (t.contains(q)) n++;
        }
        double avg = soma / N, k1 = 1.2, b = 0.75;
        double idf = Math.log(
            1 + (N - n + 0.5) / (n + 0.5));
        for (int i = 0; i < ts.size(); i++) {
            var t = ts.get(i);
            int f = Collections.frequency(t, q);
            double s = idf * f / (f + k1
                * (1 - b + b * t.size() / avg));
            System.out.printf(Locale.ROOT,
                "doc %d tf=%d dl=%d bm25=%.3f%n",
                i + 1, f, t.size(), s);
        }
    }
}
```

```output
"CAFÉ" vira cafe
doc 1 tf=1 dl=2 bm25=0.255
doc 2 tf=0 dl=2 bm25=0.000
doc 3 tf=3 dl=6 bm25=0.287
```

```notes
35 = "Termo em quase todo documento tem idf perto de zero: não separa ninguém."
40 = "Documento maior que a média aumenta o denominador: cada ocorrência vale menos."
```

```kotlin name=busca.kt
import java.text.Normalizer
import java.util.Locale
import kotlin.math.ln

val STOP = setOf("de", "com")

// o MESMO analyzer indexa e consulta
fun analisar(txt: String): List<String> =
    Normalizer.normalize(txt, Normalizer.Form.NFD)
        .replace(Regex("\\p{M}"), "")
        .lowercase()
        .split(Regex("[^\\p{L}\\p{N}]+"))
        .filter { it.isNotEmpty() && it !in STOP }

fun main() {
    val docs = listOf("Café coado", "Chá verde",
        "Café café café: kit com três cafés")
    val q = analisar("CAFÉ").first()
    println("\"CAFÉ\" vira $q")
    val ts = docs.map(::analisar)
    val total = docs.size.toDouble()
    val n = ts.count { q in it }
    val media = ts.map { it.size }.average()
    val k1 = 1.2
    val b = 0.75
    val idf = ln(1 + (total - n + 0.5) / (n + 0.5))
    ts.forEachIndexed { i, t ->
        val f = t.count { it == q }
        val s = idf * f /
            (f + k1 * (1 - b + b * t.size / media))
        println("doc ${i + 1} tf=$f dl=${t.size} " +
            "bm25=%.3f".format(Locale.ROOT, s))
    }
}
```

```output
"CAFÉ" vira cafe
doc 1 tf=1 dl=2 bm25=0.255
doc 2 tf=0 dl=2 bm25=0.000
doc 3 tf=3 dl=6 bm25=0.287
```

```notes
26 = "Termo em quase todo documento tem idf perto de zero: não separa ninguém."
30 = "Documento maior que a média aumenta o denominador: cada ocorrência vale menos."
```

```python name=busca.py
import math
import re
import unicodedata

STOP = {"de", "com"}

# o MESMO analyzer indexa e consulta
def analisar(texto: str) -> list[str]:
    nfd = unicodedata.normalize("NFD", texto)
    simples = "".join(
        c for c in nfd if not unicodedata.combining(c)
    )
    palavras = re.findall(r"[^\W_]+", simples.lower())
    return [w for w in palavras if w not in STOP]

docs = [
    "Café coado",
    "Chá verde",
    "Café café café: kit com três cafés",
]
q = analisar("CAFÉ")[0]
print(f'"CAFÉ" vira {q}')
analisados = [analisar(d) for d in docs]
total = len(docs)
n = sum(q in termos for termos in analisados)
media = sum(map(len, analisados)) / total
k1, b = 1.2, 0.75
idf = math.log(1 + (total - n + 0.5) / (n + 0.5))
for doc_id, termos in enumerate(analisados, start=1):
    f = termos.count(q)
    norm = 1 - b + b * len(termos) / media
    nota = idf * f / (f + k1 * norm)
    print(f"doc {doc_id} tf={f} dl={len(termos)} bm25={nota:.3f}")
```

```output
"CAFÉ" vira cafe
doc 1 tf=1 dl=2 bm25=0.255
doc 2 tf=0 dl=2 bm25=0.000
doc 3 tf=3 dl=6 bm25=0.287
```

```notes
28 = "Termo em quase todo documento tem idf perto de zero: não separa ninguém."
31 = "Documento maior que a média aumenta o denominador: cada ocorrência vale menos."
```

```typescript name=busca.ts
const STOP = new Set(["de", "com"]);

// o MESMO analyzer indexa e consulta
const analisar = (txt: string) =>
  txt
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .split(/[^\p{L}\p{N}]+/u)
    .filter(t => t && !STOP.has(t));

const docs = ["Café coado", "Chá verde",
  "Café café café: kit com três cafés"];
const q = analisar("CAFÉ")[0];
console.log(`"CAFÉ" vira ${q}`);
const ts = docs.map(analisar);
const N = docs.length;
const n = ts.filter(t => t.includes(q)).length;
const avg = ts.reduce((s, t) => s + t.length, 0) / N;
const k1 = 1.2, b = 0.75;
const idf = Math.log(1 + (N - n + 0.5) / (n + 0.5));
ts.forEach((t, i) => {
  const f = t.filter(termo => termo === q).length;
  const s = idf * f / (f + k1
    * (1 - b + b * t.length / avg));
  console.log(`doc ${i + 1} tf=${f} dl=${t.length} `
    + `bm25=${s.toFixed(3)}`);
});
```

```output
"CAFÉ" vira cafe
doc 1 tf=1 dl=2 bm25=0.255
doc 2 tf=0 dl=2 bm25=0.000
doc 3 tf=3 dl=6 bm25=0.287
```

```notes
21 = "Termo em quase todo documento tem idf perto de zero: não separa ninguém."
25 = "Documento maior que a média aumenta o denominador: cada ocorrência vale menos."
```

```go name=busca.go
package main

import (
	"fmt"
	"math"
	"slices"
	"strings"
	"unicode"
)

var STOP = []string{"de", "com"}

// sem NFD na biblioteca padrão: uma tabela dos
// acentos do português, e depois as marcas soltas
var acentos = strings.NewReplacer(
	"á", "a", "à", "a", "â", "a", "ã", "a",
	"é", "e", "ê", "e", "í", "i",
	"ó", "o", "ô", "o", "õ", "o",
	"ú", "u", "ç", "c")

func dobrar(texto string) string {
	s := acentos.Replace(strings.ToLower(texto))
	return strings.Map(func(r rune) rune {
		if unicode.Is(unicode.Mn, r) {
			return -1
		}
		return r
	}, s)
}

// o MESMO analyzer indexa e consulta
func analisar(texto string) []string {
	words := strings.FieldsFunc(dobrar(texto),
		func(r rune) bool {
			return !unicode.IsLetter(r) && !unicode.IsNumber(r)
		})
	return slices.DeleteFunc(words, func(w string) bool {
		return slices.Contains(STOP, w)
	})
}

func main() {
	docs := []string{"Café coado", "Chá verde",
		"Café café café: kit com três cafés"}
	q := analisar("CAFÉ")[0]
	fmt.Println(`"CAFÉ" vira`, q)
	var ts [][]string
	var n, soma float64
	for _, d := range docs {
		t := analisar(d)
		ts = append(ts, t)
		soma += float64(len(t))
		if slices.Contains(t, q) {
			n++
		}
	}
	total := float64(len(docs))
	avg, k1, b := soma/total, 1.2, 0.75
	idf := math.Log(1 + (total-n+0.5)/(n+0.5))
	for i, t := range ts {
		f := 0.0
		for _, w := range t {
			if w == q {
				f++
			}
		}
		norm := 1 - b + b*float64(len(t))/avg
		score := idf * f / (f + k1*norm)
		fmt.Printf("doc %d tf=%.0f dl=%d bm25=%.3f\n",
			i+1, f, len(t), score)
	}
}
```

```output
"CAFÉ" vira cafe
doc 1 tf=1 dl=2 bm25=0.255
doc 2 tf=0 dl=2 bm25=0.000
doc 3 tf=3 dl=6 bm25=0.287
```

```notes
59 = "Termo em quase todo documento tem idf perto de zero: não separa ninguém."
67 = "Documento maior que a média aumenta o denominador: cada ocorrência vale menos."
```

```ruby name=busca.rb
STOP = Set["de", "com"]

# o MESMO analyzer indexa e consulta
def analisar(texto)
  limpo = texto.unicode_normalize(:nfd).gsub(/\p{M}/, "")
  palavras = limpo.downcase.split(/[^\p{L}\p{N}]+/)
  palavras.reject { it.empty? || STOP.include?(it) }
end

docs = ["Café coado", "Chá verde",
        "Café café café: kit com três cafés"]
q = analisar("CAFÉ").first
puts "\"CAFÉ\" vira #{q}"

tokens = docs.map { analisar(it) }
total = docs.size
com_termo = tokens.count { it.include?(q) }
media = tokens.sum(&:size).fdiv(total)
k1 = 1.2
b = 0.75
idf = Math.log(1 + ((total - com_termo + 0.5) / (com_termo + 0.5)))

tokens.each.with_index(1) do |termos, id|
  tf = termos.count(q)
  norma = 1 - b + (b * termos.size / media)
  score = idf * tf / (tf + (k1 * norma))
  bm25 = format("%.3f", score)
  puts "doc #{id} tf=#{tf} dl=#{termos.size} bm25=#{bm25}"
end
```

```output
"CAFÉ" vira cafe
doc 1 tf=1 dl=2 bm25=0.255
doc 2 tf=0 dl=2 bm25=0.000
doc 3 tf=3 dl=6 bm25=0.287
```

```notes
21 = "Termo em quase todo documento tem idf perto de zero: não separa ninguém."
25 = "Documento maior que a média aumenta o denominador: cada ocorrência vale menos."
```

## incidente-ranking.txt

{{quiz:c3-incident-1}}

# Elasticsearch: shards, refresh e quem manda

- Documento vai para hash(_id) % primários: mudar o número move tudo, por isso é fixo.
- Réplica em outro nó cobre queda; amarelo é réplica faltando, vermelho é primário sem cópia.
- Busca é near real-time: vê o documento após o refresh de 1 s; GET por id não espera.
- Banco é a fonte da verdade: sincronizo por outbox ou CDC, nunca dual write.

## ideia.md

```md
# Shards, réplicas e refresh
- Um índice se divide em **shards primários**, cada um um índice Lucene completo.
- O documento vai para `hash(_id) % primários`: o nº de primários é **fixo** na criação.
- **Réplica** é cópia em outro nó: cobre queda e divide leitura. Muda a qualquer hora.
- A busca consulta uma cópia de cada shard e junta tudo (scatter/gather).
- **Near real-time**: a busca só vê o documento após o **refresh** (1 s). O **translog** já garante a durabilidade.
```

```notes
2 = "Padrão: 1 primário, 1 réplica. Shard demais (oversharding) gasta memória e threads à toa."
```

```panel
kind = "flow"
title = "Da escrita à busca"
steps = [
  "escrita",
  "buffer + translog",
  "refresh (1 s)",
  "pesquisável",
]
```

```panel
kind = "list"
title = "Status do cluster"
items = [
  "**green**: tudo alocado",
  "**yellow**: alguma réplica sem nó",
  "**red**: algum primário sem cópia viva",
]
```

## Roteamento.java

```java
public class Roteamento {
    // shard = hash(_id) % primários
    static int shard(String id, int primarios) {
        return Math.floorMod(id.hashCode(),
            primarios);
    }

    public static void main(String[] args) {
        int n = 1000, para5 = 0, fora6 = 0;
        for (int i = 1; i <= n; i++) {
            String id = "pedido-" + i;
            int s3 = shard(id, 3);
            if (shard(id, 5) != s3) para5++;
            int s6 = shard(id, 6);
            if (s6 != s3 && s6 != s3 + 3) fora6++;
        }
        var out = System.out;
        out.println("3 → 5 primários: " + para5
            + " de " + n + " mudam de shard");
        out.println("3 → 6 primários: " + fora6
            + " fora de s ou s + 3");
        out.println("réplicas: não entram na conta");
    }
}
```

```output
3 → 5 primários: 818 de 1000 mudam de shard
3 → 6 primários: 0 fora de s ou s + 3
réplicas: não entram na conta
```

```notes
4 = "O Elasticsearch usa murmur3 sobre o _routing (por padrão, o _id)."
15 = "Com múltiplos, o documento fica ou vai para um shard filho: é o que o _split exige."
```

```kotlin name=roteamento.kt
// shard = hash(_id) % primários
fun shard(id: String, primarios: Int) =
    id.hashCode().mod(primarios)

fun main() {
    val ids = (1..1000).map { "pedido-$it" }
    val para5 = ids.count { shard(it, 5) != shard(it, 3) }
    val fora6 = ids.count {
        val s3 = shard(it, 3)
        shard(it, 6) !in setOf(s3, s3 + 3)
    }
    println("3 → 5 primários: $para5" +
        " de ${ids.size} mudam de shard")
    println("3 → 6 primários: $fora6 fora de s ou s + 3")
    println("réplicas: não entram na conta")
}
```

```output
3 → 5 primários: 818 de 1000 mudam de shard
3 → 6 primários: 0 fora de s ou s + 3
réplicas: não entram na conta
```

```notes
3 = "O Elasticsearch usa murmur3 sobre o _routing (por padrão, o _id)."
10 = "Com múltiplos, o documento fica ou vai para um shard filho: é o que o _split exige."
```

```python name=roteamento.py
from zlib import crc32

def shard(doc_id: str, primarios: int) -> int:
    return crc32(doc_id.encode()) % primarios

n = 1000
para5 = fora6 = 0
for i in range(1, n + 1):
    doc_id = f"id-{i}"
    s3 = shard(doc_id, 3)
    if shard(doc_id, 5) != s3:
        para5 += 1
    if shard(doc_id, 6) not in (s3, s3 + 3):
        fora6 += 1
print(f"3 → 5 primários: {para5} "
      f"de {n} mudam de shard")
print(f"3 → 6 primários: {fora6} "
      "fora de s ou s + 3")
print("réplicas: não entram na conta")
```

```output
3 → 5 primários: 775 de 1000 mudam de shard
3 → 6 primários: 0 fora de s ou s + 3
réplicas: não entram na conta
```

```notes
4 = "O Elasticsearch usa murmur3; o `hash()` do Python muda a cada execução."
13 = "Com múltiplos, o documento fica ou vai para um shard filho: é o que o _split exige."
```

```typescript name=roteamento.ts
import { crc32 } from "node:zlib";

// shard = hash(_id) % primários
const shard = (id: string, primarios: number) =>
  crc32(id) % primarios;

const n = 1000;
let para5 = 0, fora6 = 0;
for (let i = 1; i <= n; i++) {
  const id = `pedido-${i}`;
  const s3 = shard(id, 3);
  if (shard(id, 5) !== s3) para5++;
  const s6 = shard(id, 6);
  if (s6 !== s3 && s6 !== s3 + 3) fora6++;
}
console.log(`3 → 5 primários: ${para5} `
  + `de ${n} mudam de shard`);
console.log(`3 → 6 primários: ${fora6} `
  + "fora de s ou s + 3");
console.log("réplicas: não entram na conta");
```

```output
3 → 5 primários: 799 de 1000 mudam de shard
3 → 6 primários: 0 fora de s ou s + 3
réplicas: não entram na conta
```

```notes
5 = "O Elasticsearch usa murmur3 sobre o `_routing` (por padrão, o `_id`)."
14 = "Com múltiplos, o documento fica ou vai para um shard filho: é o que o _split exige."
```

```go name=roteamento.go
package main

import (
	"fmt"
	"hash/crc32"
)

// shard = hash(_id) % primários
func shard(id string, primarios int) int {
	sum := crc32.ChecksumIEEE([]byte(id))
	return int(sum % uint32(primarios))
}

func main() {
	n, para5, fora6 := 1000, 0, 0
	for i := 1; i <= n; i++ {
		id := fmt.Sprintf("pedido-%d", i)
		s3 := shard(id, 3)
		if shard(id, 5) != s3 {
			para5++
		}
		s6 := shard(id, 6)
		if s6 != s3 && s6 != s3+3 {
			fora6++
		}
	}
	fmt.Printf("3 → 5 primários: %d de %d mudam de shard\n",
		para5, n)
	fmt.Printf("3 → 6 primários: %d fora de s ou s + 3\n",
		fora6)
	fmt.Println("réplicas: não entram na conta")
}
```

```output
3 → 5 primários: 799 de 1000 mudam de shard
3 → 6 primários: 0 fora de s ou s + 3
réplicas: não entram na conta
```

```notes
10 = "O Elasticsearch usa murmur3 sobre o _routing (por padrão, o _id); o crc32 só faz as vezes aqui."
23 = "Com múltiplos, o documento fica ou vai para um shard filho: é o que o _split exige."
```

```ruby name=roteamento.rb
require "zlib"

# shard = hash(_id) % primários
def shard(id, primarios) = Zlib.crc32(id) % primarios

n = 1_000
ids = (1..n).map { "pedido-#{it}" }
para5 = ids.count { shard(it, 5) != shard(it, 3) }
fora6 = ids.count do |id|
  s3 = shard(id, 3)
  ![s3, s3 + 3].include?(shard(id, 6))
end

puts "3 → 5 primários: #{para5} de #{n} mudam de shard"
puts "3 → 6 primários: #{fora6} fora de s ou s + 3"
puts "réplicas: não entram na conta"
```

```output
3 → 5 primários: 799 de 1000 mudam de shard
3 → 6 primários: 0 fora de s ou s + 3
réplicas: não entram na conta
```

```notes
4 = "CRC32 porque `String#hash` muda a cada execução. O Elasticsearch usa murmur3 sobre o _routing (por padrão, o _id)."
11 = "Com múltiplos, o documento fica ou vai para um shard filho: é o que o _split exige."
```

## incidente-teste.log

{{quiz:c4-incident-1}}

## incidente-dessincronia.log

{{quiz:c4-incident-2}}

# Mais fundo: o que o entrevistador cava

- Segmento do Lucene é imutável: update é delete + insert, e o merge limpa os apagados depois.
- Refresh dá visibilidade, flush dá durabilidade no disco, merge controla segmentos e espaço.
- Analyzer de campo existente não muda: índice novo, _reindex e troca atômica do alias, cobrindo as escritas do meio.
- Carga em massa: refresh_interval -1, réplicas 0, _bulk em lotes paralelos, e restauro no fim.
- No AND real, começo pela lista mais curta e salto na longa: termo raro deixa a busca barata.

## segmentos.md

```md
# Segmentos imutáveis
- Cada shard é feito de **segmentos**: pequenos índices invertidos que nunca mudam.
- **Update é delete + insert**: a versão antiga é marcada em live docs, e o documento inteiro é indexado de novo.
- Apagados ocupam espaço até o **merge** reescrever os segmentos sem eles.
- Por isso um contador atualizado o tempo todo é caro num motor de busca.
```

```panel
kind = "table"
title = "Três operações"
header = ["Operação", "O que faz", "Serve para"]
rows = [
  ["refresh", "abre um segmento novo para busca (1 s)", "visibilidade"],
  ["flush", "commit do Lucene: fsync dos segmentos; o translog pode ser aparado", "durabilidade e recuperação"],
  ["merge", "junta segmentos pequenos e descarta apagados", "controlar segmentos e espaço"],
]
```

```panel
kind = "list"
title = "Também cai"
items = [
  "**Saltos** (skip lists): atalhos guardados na posting list a cada tantos ids. Dá para pular direto à vizinhança de um id, sem ler o meio.",
  "**Edge n-gram** na indexação guarda os prefixos de cada palavra como termos: café vira c, ca, caf, cafe. O índice cresce.",
  "**from + size** acima de 10.000 (`index.max_result_window`) é recusado: cada shard teria de ordenar e devolver tudo até ali. **search_after** continua do último resultado, com um campo de desempate.",
]
```

## incidente-analyzer.log

{{quiz:c5-incident-1}}

## incidente-carga.log

{{quiz:c5-incident-2}}
