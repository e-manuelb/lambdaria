+++
title = "Search and the inverted index"
npc = "Master Bartolomeu Remissivo"
hello = [
  "Shhh. Nobody here leafs through the three hundred shelves.",
  "We go to the back-of-book index. But the word has to be written the way the index writes it.",
]
after = "Standardize at write time and at query time. And don't be impressed by whoever repeats the word."

[techniques.same-analyzer]
name = "Same analyzer on both sides"
desc = "Indexed text and searched text go through the same analyzer, or \"Café\" never matches \"cafe\"."

[techniques.bm25-saturation]
name = "BM25 with saturation"
desc = "A rare term counts more, repeating the word saturates, and a long document is normalized by its length."
+++

# From LIKE to the inverted index

- LIKE with a leading wildcard doesn't use a B-tree: it reads the whole table on every search, with no accent handling and no relevance.
- The inverted index stores term → sorted list of ids, the posting list, like a book's back-of-book index.
- AND is crossing sorted lists with two pointers, in O(n + m), without opening any text.
- Before spinning up a cluster, PostgreSQL does a lot: pg_trgm for a chunk of text, tsvector for moderate full-text search.

## ideia.md

```md
# From LIKE to the inverted index
- In SQL (Structured Query Language), `LIKE '%cafe%'` with a leading wildcard reads the whole table, on every search.
- The B-tree only helps with a prefix, `LIKE 'cafe%'`. And LIKE neither handles accents nor sorts by relevance.
- The **inverted index** swaps document → words for **word → documents**, like a book's back-of-book index.
- Each term has a **posting list**: the ids of the documents that contain it, **in order**.
- Searching becomes reading a few lists. AND is crossing them, without opening any text.
```

```notes
5 = "The list also stores positions: that is what allows the phrase query \"café coado\" (filtered coffee), together and in order."
```

```panel
kind = "table"
title = "Database or engine?"
caption = "The first question is whether the database you already have is enough."
header = ["Option", "Good for"]
rows = [
  ["`pg_trgm` + GIN index (Generalized Inverted Index)", "chunk search: fast LIKE, no ranking"],
  ["`tsvector` + GIN", "inverted index in the database, `portuguese` dictionary, ranking with `ts_rank`"],
  ["Elasticsearch", "large volume, tunable relevance, facets"],
]
```

## InvertedIndex.java

```java
import java.util.*;

public class InvertedIndex {
    static Set<String> STOP = Set.of("de", "da",
        "do", "e", "em", "para", "com", "o", "a");
    // term -> document ids, in order
    static Map<String, List<Integer>> index =
        new TreeMap<>();

    // minimal analyzer: lowercase only (ch. 2)
    static List<String> analyze(String txt) {
        String s = txt.toLowerCase(Locale.ROOT);
        List<String> out = new ArrayList<>();
        for (String t : s.split("[^\\p{L}\\p{N}]+"))
            if (!t.isEmpty() && !STOP.contains(t))
                out.add(t);
        return out;
    }

    static void indexDoc(int id, String text) {
        var terms = analyze(text);
        for (String t : new HashSet<>(terms))
            index.computeIfAbsent(t,
                k -> new ArrayList<>()).add(id);
    }

    static List<Integer> intersect(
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
            indexDoc(i + 1, docs[i]);
        var coffee = index.get("café");
        var filtered = index.get("coado");
        System.out.println("café → " + coffee);
        System.out.println("coado → " + filtered);
        System.out.println("café AND coado → "
            + intersect(coffee, filtered));
        System.out.println("coado: LIKE reads "
            + docs.length + " docs; the index, "
            + filtered.size() + " postings");
    }
}
```

```output
café → [1, 2, 3, 4, 6, 7]
coado → [2, 4]
café AND coado → [2, 4]
coado: LIKE reads 7 docs; the index, 2 postings
```

```notes
24 = "Ids arrive in ascending order: appending at the end keeps the list sorted."
34 = "Whoever is behind advances: each list is read once, O(n + m)."
```

```kotlin name=inverted_index.kt
val STOP = setOf("de", "da",
    "do", "e", "em", "para", "com", "o", "a")
// term -> document ids, in order
val index = sortedMapOf<String, MutableList<Int>>()

// minimal analyzer: lowercase only (ch. 2)
fun analyze(txt: String): List<String> =
    txt.lowercase()
        .split(Regex("[^\\p{L}\\p{N}]+"))
        .filter { it.isNotEmpty() && it !in STOP }

fun indexDoc(id: Int, text: String) {
    for (t in analyze(text).toSet())
        index.getOrPut(t) { mutableListOf() }.add(id)
}

fun intersect(a: List<Int>, b: List<Int>): List<Int> {
    val out = mutableListOf<Int>()
    var i = 0
    var j = 0
    while (i < a.size && j < b.size) {
        when {
            a[i] < b[j] -> i++
            a[i] > b[j] -> j++
            else -> { out += a[i]; i++; j++ }
        }
    }
    return out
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
    docs.forEachIndexed { i, d -> indexDoc(i + 1, d) }
    val coffee = index.getValue("café")
    val filtered = index.getValue("coado")
    println("café → $coffee")
    println("coado → $filtered")
    val both = intersect(coffee, filtered)
    println("café AND coado → $both")
    println("coado: LIKE reads ${docs.size} docs; " +
        "the index, ${filtered.size} postings")
}
```

```output
café → [1, 2, 3, 4, 6, 7]
coado → [2, 4]
café AND coado → [2, 4]
coado: LIKE reads 7 docs; the index, 2 postings
```

```notes
14 = "Ids arrive in ascending order: appending at the end keeps the list sorted."
23 = "Whoever is behind advances: each list is read once, O(n + m)."
```

```python name=inverted_index.py
import re
from collections import defaultdict

STOP = {"de", "da", "do", "e", "em", "para", "com", "o", "a"}
index: defaultdict[str, list[int]] = defaultdict(list)

# lowercase only (ch. 2)
def analyze(text: str) -> list[str]:
    words = re.findall(r"[^\W_]+", text.lower())
    return [w for w in words if w not in STOP]

def index_doc(doc_id: int, text: str) -> None:
    for term in set(analyze(text)):
        index[term].append(doc_id)

def intersect(a: list[int], b: list[int]) -> list[int]:
    out: list[int] = []
    i = j = 0
    while i < len(a) and j < len(b):
        if a[i] == b[j]:
            out.append(a[i])
            i += 1
            j += 1
        elif a[i] < b[j]:
            i += 1
        else:
            j += 1
    return out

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
for doc_id, text in enumerate(docs, start=1):
    index_doc(doc_id, text)
coffee = index["café"]
filtered = index["coado"]
print("café →", coffee)
print("coado →", filtered)
print("café AND coado →", intersect(coffee, filtered))
print(f"coado: LIKE reads {len(docs)} docs; "
      f"the index, {len(filtered)} postings")
```

```output
café → [1, 2, 3, 4, 6, 7]
coado → [2, 4]
café AND coado → [2, 4]
coado: LIKE reads 7 docs; the index, 2 postings
```

```notes
14 = "Ids arrive in order: appending keeps the list sorted."
24 = "Each list is read once: O(n + m)."
```

```typescript name=inverted-index.ts
const STOP = new Set(["de", "da", "do", "e", "em",
  "para", "com", "o", "a"]);
// term -> document ids, in order
const index = new Map<string, number[]>();

// minimal analyzer: lowercase only (ch. 2)
const analyze = (txt: string) =>
  txt.toLowerCase()
    .split(/[^\p{L}\p{N}]+/u)
    .filter(t => t && !STOP.has(t));

function indexDoc(id: number, text: string) {
  for (const t of new Set(analyze(text))) {
    const list = index.get(t) ?? [];
    list.push(id);
    index.set(t, list);
  }
}

function intersection(a: number[], b: number[]) {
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
docs.forEach((d, i) => indexDoc(i + 1, d));
const cafe = index.get("café")!;
const coado = index.get("coado")!;
const list = (ids: number[]) => `[${ids.join(", ")}]`;
console.log(`café → ${list(cafe)}`);
console.log(`coado → ${list(coado)}`);
console.log(
  `café AND coado → ${list(intersection(cafe, coado))}`);
console.log(`coado: LIKE reads ${docs.length} docs; `
  + `the index, ${coado.length} postings`);
```

```output
café → [1, 2, 3, 4, 6, 7]
coado → [2, 4]
café AND coado → [2, 4]
coado: LIKE reads 7 docs; the index, 2 postings
```

```notes
15 = "Ids arrive in increasing order: appending at the end keeps the list sorted."
26 = "Advance whoever is behind: each list is read once, O(n + m)."
```

```go name=inverted_index.go
package main

import (
	"fmt"
	"slices"
	"strings"
	"unicode"
)

var STOP = []string{"de", "da", "do", "e", "em",
	"para", "com", "o", "a"}

// term -> document ids, in order
var index = map[string][]int{}

// minimal analyzer: lowercase only (ch. 2)
func analyze(text string) []string {
	words := strings.FieldsFunc(strings.ToLower(text),
		func(r rune) bool {
			return !unicode.IsLetter(r) && !unicode.IsNumber(r)
		})
	return slices.DeleteFunc(words, func(w string) bool {
		return slices.Contains(STOP, w)
	})
}

func indexDoc(id int, text string) {
	terms := analyze(text)
	slices.Sort(terms)
	for _, t := range slices.Compact(terms) {
		index[t] = append(index[t], id)
	}
}

func intersect(a, b []int) []int {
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
		indexDoc(i+1, d)
	}
	coffee := index["café"]
	filtered := index["coado"]
	fmt.Println("café →", coffee)
	fmt.Println("coado →", filtered)
	fmt.Println("café AND coado →",
		intersect(coffee, filtered))
	fmt.Printf("coado: LIKE reads %d docs; the index, "+
		"%d postings\n", len(docs), len(filtered))
}
```

```output
café → [1 2 3 4 6 7]
coado → [2 4]
café AND coado → [2 4]
coado: LIKE reads 7 docs; the index, 2 postings
```

```notes
31 = "Ids arrive in ascending order: appending at the end keeps the list sorted."
44 = "Whoever is behind advances: each list is read once, O(n + m)."
```

```ruby name=inverted_index.rb
STOP = Set["de", "da", "do", "e", "em", "para", "com", "o", "a"]

# minimal analyzer: lowercase only (ch. 2)
def analyze(text)
  words = text.downcase.split(/[^\p{L}\p{N}]+/)
  words.reject { it.empty? || STOP.include?(it) }
end

def intersect(left, right)
  out = []
  j = 0
  left.each do |id|
    j += 1 while j < right.size && right[j] < id
    out << id if right[j] == id
  end
  out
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

# term -> document ids
index = Hash.new { |hash, term| hash[term] = [] }
docs.each.with_index(1) do |text, id|
  analyze(text).uniq.each { index[it] << id }
end

coffee = index["café"]
filtered = index["coado"]
puts "café → #{coffee}"
puts "coado → #{filtered}"
puts "café AND coado → #{intersect(coffee, filtered)}"
puts "coado: LIKE reads #{docs.size} docs; " \
     "the index, #{filtered.size} postings"
```

```output
café → [1, 2, 3, 4, 6, 7]
coado → [2, 4]
café AND coado → [2, 4]
coado: LIKE reads 7 docs; the index, 2 postings
```

```notes
32 = "Ids arrive in ascending order: appending at the end keeps the list sorted."
13 = "Whoever is behind advances: each list is read once, O(n + m)."
```

## incidente-campanha.log

{{quiz:c1-incident-1}}

# The analyzer decides what matches

- The analyzer tokenizes, lowercases, strips accents and stopwords and, if you want, does stemming.
- The same analyzer runs at indexing and at query time; otherwise "Café" never finds "cafe".
- text is analyzed for search; keyword stores the whole value for filtering, sorting and aggregation.
- match runs the query through the analyzer; term looks for the literal, so term only on keyword.

## ideia.md

```md
# The analyzer decides what matches
At indexing, the **analyzer** standardizes each text:
- splits it into words (tokenizes) and lowercases them;
- strips accents (`asciifolding`) and stopwords like "de" and "para";
- if you want, **stemming**: plural and singular become the same term.
**Golden rule**: the same analyzer runs on the query.
A **text** field is analyzed and becomes terms. **keyword** stores the whole value: filtering, sorting, aggregation.
**match** runs the query through the analyzer; **term** looks for the literal. Use term only on keyword.
```

```notes
5 = "Without stemming, \"cafe\" and \"cafes\" are different terms."
```

```panel
kind = "table"
title = "Portuguese in search"
caption = "The sample documents stay in Portuguese on purpose: accents and Portuguese stopwords are the lesson. In Spring: `@Field(type = FieldType.Text, analyzer = \"pt_search\")` on the name; `FieldType.Keyword` on the sku."
header = ["User types", "Tool"]
rows = [
  ["\"cafe\" without the accent", "`asciifolding`, at indexing and at query time"],
  ["\"pagamentos\" in the plural", "`brazilian` analyzer or a light stemmer"],
  ["\"bolto\", a typo for \"boleto\" (a Brazilian payment slip)", "`match` with `fuzziness: AUTO`"],
  ["\"bloqueto\" for \"boleto\"", "`synonym_graph` in the search analyzer"],
]
```

## Analyzer.java

```java
import java.text.Normalizer;
import java.util.*;

public class Analyzer {
    static Set<String> STOP = Set.of("de", "para");

    static List<String> analyze(String txt) {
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
        var q = analyze("Café").get(0);
        System.out.println("Café → " + q);
        for (String txt : List.of(
                "Filtro de Papel para CAFÉ",
                "cafés", "cafeteira")) {
            var t = analyze(txt);
            String verdict = t.contains(q)
                ? "match" : "no match";
            System.out.println(txt + " → " + t
                + " " + verdict);
        }
    }
}
```

```output
Café → cafe
Filtro de Papel para CAFÉ → [filtro, papel, cafe] match
cafés → [cafes] no match
cafeteira → [cafeteira] no match
```

```notes
9 = "NFD (Normalization Form Decomposed) splits \"é\" into \"e\" + accent."
10 = "Removes only the marks: the accent left loose."
24 = "\"cafe\" doesn't match a piece of a word, unlike LIKE. For plurals, stemming."
```

```kotlin name=analyzer.kt
import java.text.Normalizer

val STOP = setOf("de", "para")

fun analyze(txt: String): List<String> =
    Normalizer.normalize(txt, Normalizer.Form.NFD)
        .replace(Regex("\\p{M}"), "")
        .lowercase()
        .split(Regex("[^\\p{L}\\p{N}]+"))
        .filter { it.isNotEmpty() && it !in STOP }

fun main() {
    val q = analyze("Café").first()
    println("Café → $q")
    for (txt in listOf(
            "Filtro de Papel para CAFÉ",
            "cafés", "cafeteira")) {
        val t = analyze(txt)
        val verdict = if (q in t) "match" else "no match"
        println("$txt → $t $verdict")
    }
}
```

```output
Café → cafe
Filtro de Papel para CAFÉ → [filtro, papel, cafe] match
cafés → [cafes] no match
cafeteira → [cafeteira] no match
```

```notes
6 = "NFD (Normalization Form Decomposed) splits \"é\" into \"e\" + accent."
7 = "Removes only the marks: the accent left loose."
19 = "\"cafe\" doesn't match a piece of a word, unlike LIKE. For plurals, stemming."
```

```python name=analyzer.py
import re
import unicodedata

STOP = {"de", "para"}

def analyze(text: str) -> list[str]:
    nfd = unicodedata.normalize("NFD", text)
    plain = "".join(
        c for c in nfd if not unicodedata.combining(c)
    )
    words = re.findall(r"[^\W_]+", plain.lower())
    return [w for w in words if w not in STOP]

q = analyze("Café")[0]
print(f"Café → {q}")
for text in ("Filtro de Papel para CAFÉ", "cafés", "cafeteira"):
    terms = analyze(text)
    found = q in terms
    verdict = "match" if found else "no match"
    print(f"{text} → {terms} {verdict}")
```

```output
Café → cafe
Filtro de Papel para CAFÉ → ['filtro', 'papel', 'cafe'] match
cafés → ['cafes'] no match
cafeteira → ['cafeteira'] no match
```

```notes
7 = "NFD (Normalization Form Decomposed) splits \"é\" into \"e\" + accent."
9 = "`combining` is non-zero for marks: it removes only the accent left loose."
18 = "\"cafe\" doesn't match a piece of a word, unlike LIKE. For plurals, stemming."
```

```typescript name=analyzer.ts
const STOP = new Set(["de", "para"]);

const analyze = (txt: string) =>
  txt
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .split(/[^\p{L}\p{N}]+/u)
    .filter(t => t && !STOP.has(t));

const q = analyze("Café")[0];
console.log(`Café → ${q}`);
for (const txt of [
  "Filtro de Papel para CAFÉ",
  "cafés", "cafeteira",
]) {
  const t = analyze(txt);
  const match = t.includes(q) ? "match" : "no match";
  console.log(`${txt} → [${t.join(", ")}] ${match}`);
}
```

```output
Café → cafe
Filtro de Papel para CAFÉ → [filtro, papel, cafe] match
cafés → [cafes] no match
cafeteira → [cafeteira] no match
```

```notes
5 = "NFD (Normalization Form Decomposed) splits \"é\" into \"e\" + accent."
6 = "Removes only the marks: the accent that came loose."
18 = "\"cafe\" does not match a piece of a word, unlike LIKE. For plurals, stemming."
```

```go name=analyzer.go
package main

import (
	"fmt"
	"slices"
	"strings"
	"unicode"
)

var STOP = []string{"de", "para"}

// no NFD in the standard library: a table of the
// Portuguese accents, then drop combining marks
var accents = strings.NewReplacer(
	"á", "a", "à", "a", "â", "a", "ã", "a",
	"é", "e", "ê", "e", "í", "i",
	"ó", "o", "ô", "o", "õ", "o",
	"ú", "u", "ç", "c")

func fold(text string) string {
	s := accents.Replace(strings.ToLower(text))
	return strings.Map(func(r rune) rune {
		if unicode.Is(unicode.Mn, r) {
			return -1
		}
		return r
	}, s)
}

func analyze(text string) []string {
	words := strings.FieldsFunc(fold(text),
		func(r rune) bool {
			return !unicode.IsLetter(r) && !unicode.IsNumber(r)
		})
	return slices.DeleteFunc(words, func(w string) bool {
		return slices.Contains(STOP, w)
	})
}

func main() {
	q := analyze("Café")[0]
	fmt.Println("Café →", q)
	for _, text := range []string{
		"Filtro de Papel para CAFÉ",
		"cafés", "cafeteira",
	} {
		terms := analyze(text)
		verdict := "no match"
		if slices.Contains(terms, q) {
			verdict = "match"
		}
		fmt.Println(text, "→", terms, verdict)
	}
}
```

```output
Café → cafe
Filtro de Papel para CAFÉ → [filtro papel cafe] match
cafés → [cafes] no match
cafeteira → [cafeteira] no match
```

```notes
12 = "`golang.org/x/text/unicode/norm` does NFD; with **go-elasticsearch**, `pt_search` goes in the mapping JSON."
14 = "Each pair swaps a precomposed accented letter for the plain one."
23 = "Mn is the category of loose marks, like the accent in text in NFD (Normalization Form Decomposed)."
45 = "\"cafe\" doesn't match a piece of a word, unlike LIKE. For plurals, stemming."
```

```ruby name=analyzer.rb
STOP = Set["de", "para"]

def analyze(text)
  folded = text.unicode_normalize(:nfd).gsub(/\p{M}/, "")
  words = folded.downcase.split(/[^\p{L}\p{N}]+/)
  words.reject { it.empty? || STOP.include?(it) }
end

q = analyze("Café").first
puts "Café → #{q}"
["Filtro de Papel para CAFÉ", "cafés", "cafeteira"].each do |text|
  terms = analyze(text)
  verdict = terms.include?(q) ? "match" : "no match"
  puts "#{text} → [#{terms.join(", ")}] #{verdict}"
end
```

```output
Café → cafe
Filtro de Papel para CAFÉ → [filtro, papel, cafe] match
cafés → [cafes] no match
cafeteira → [cafeteira] no match
```

```notes
4 = "NFD (Normalization Form Decomposed) splits \"é\" into \"e\" + accent; `gsub` removes only the loose mark."
13 = "\"cafe\" doesn't match a piece of a word, unlike LIKE. For plurals, stemming."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Relevance: a rare term counts more

- TF says how much the document talks about the term; IDF says how rare it is in the collection.
- Pure TF-IDF rewards repeating the word without limit and favors long text.
- BM25 saturates repetition with k1 and normalizes by length with b; it is the Lucene default, hence Elasticsearch's.
- In production, I combine the text score with business signals and check the math with explain.

## ideia.md

```md
# Relevance: a rare term counts more
The clue "wears shoes" separates no one; "anchor tattoo" separates one in a thousand.
- **TF** (term frequency): how much the document talks about the term.
- **IDF** (inverse document frequency): how rare the term is in the collection.
- **TF-IDF** multiplies the two: repeating climbs without limit, and long text wins.
- **BM25** (Best Matching 25) **saturates** repetition (k1 = 1.2) and **normalizes** by length (b = 0.75).
- It is the Lucene default, hence Elasticsearch's.
BM25 only measures text. Stock, sales and recency are added to the score, with `function_score` or `rank_feature`.
```

```panel
kind = "bars"
title = "Score of \"cafe\" in Search.java"
caption = "3 occurrences, only 13% more."
items = [
  { label = "doc 1 (tf 1, 2 terms)", value = 0.255, color = "tipo", text = "0.255" },
  { label = "doc 3 (tf 3, 6 terms)", value = 0.287, color = "acento", text = "0.287" },
]
```

## Search.java

```java
import java.text.Normalizer;
import java.util.*;

public class Search {
    static Set<String> STOP = Set.of("de", "com");

    // the SAME analyzer indexes and queries
    static List<String> analyze(String txt) {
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
        String q = analyze("CAFÉ").get(0);
        System.out.println("\"CAFÉ\" becomes " + q);
        var ts = new ArrayList<List<String>>();
        double N = docs.length, n = 0, sum = 0;
        for (String d : docs) {
            var t = analyze(d);
            ts.add(t);
            sum += t.size();
            if (t.contains(q)) n++;
        }
        double avg = sum / N, k1 = 1.2, b = 0.75;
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
"CAFÉ" becomes cafe
doc 1 tf=1 dl=2 bm25=0.255
doc 2 tf=0 dl=2 bm25=0.000
doc 3 tf=3 dl=6 bm25=0.287
```

```notes
35 = "A term in almost every document has an idf near zero: it separates no one."
40 = "A document larger than the average increases the denominator: each occurrence counts less."
```

```kotlin name=search.kt
import java.text.Normalizer
import java.util.Locale
import kotlin.math.ln

val STOP = setOf("de", "com")

// the SAME analyzer indexes and queries
fun analyze(txt: String): List<String> =
    Normalizer.normalize(txt, Normalizer.Form.NFD)
        .replace(Regex("\\p{M}"), "")
        .lowercase()
        .split(Regex("[^\\p{L}\\p{N}]+"))
        .filter { it.isNotEmpty() && it !in STOP }

fun main() {
    val docs = listOf("Café coado", "Chá verde",
        "Café café café: kit com três cafés")
    val q = analyze("CAFÉ").first()
    println("\"CAFÉ\" becomes $q")
    val ts = docs.map(::analyze)
    val total = docs.size.toDouble()
    val n = ts.count { q in it }
    val avg = ts.map { it.size }.average()
    val k1 = 1.2
    val b = 0.75
    val idf = ln(1 + (total - n + 0.5) / (n + 0.5))
    ts.forEachIndexed { i, t ->
        val f = t.count { it == q }
        val s = idf * f /
            (f + k1 * (1 - b + b * t.size / avg))
        println("doc ${i + 1} tf=$f dl=${t.size} " +
            "bm25=%.3f".format(Locale.ROOT, s))
    }
}
```

```output
"CAFÉ" becomes cafe
doc 1 tf=1 dl=2 bm25=0.255
doc 2 tf=0 dl=2 bm25=0.000
doc 3 tf=3 dl=6 bm25=0.287
```

```notes
26 = "A term in almost every document has an idf near zero: it separates no one."
30 = "A document larger than the average increases the denominator: each occurrence counts less."
```

```python name=search.py
import math
import re
import unicodedata

STOP = {"de", "com"}

# the SAME analyzer on both sides
def analyze(text: str) -> list[str]:
    nfd = unicodedata.normalize("NFD", text)
    plain = "".join(
        c for c in nfd if not unicodedata.combining(c)
    )
    words = re.findall(r"[^\W_]+", plain.lower())
    return [w for w in words if w not in STOP]

docs = [
    "Café coado",
    "Chá verde",
    "Café café café: kit com três cafés",
]
q = analyze("CAFÉ")[0]
print(f'"CAFÉ" becomes {q}')
analyzed = [analyze(d) for d in docs]
total = len(docs)
n = sum(q in terms for terms in analyzed)
avg = sum(map(len, analyzed)) / total
k1, b = 1.2, 0.75
idf = math.log(1 + (total - n + 0.5) / (n + 0.5))
for doc_id, terms in enumerate(analyzed, start=1):
    f = terms.count(q)
    norm = 1 - b + b * len(terms) / avg
    score = idf * f / (f + k1 * norm)
    print(f"doc {doc_id} tf={f} dl={len(terms)} bm25={score:.3f}")
```

```output
"CAFÉ" becomes cafe
doc 1 tf=1 dl=2 bm25=0.255
doc 2 tf=0 dl=2 bm25=0.000
doc 3 tf=3 dl=6 bm25=0.287
```

```notes
28 = "A term in almost every document has an idf near zero: it separates no one."
31 = "A document larger than the average increases the denominator: each occurrence counts less."
```

```typescript name=search.ts
const STOP = new Set(["de", "com"]);

// the SAME analyzer indexes and queries
const analyze = (txt: string) =>
  txt
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .split(/[^\p{L}\p{N}]+/u)
    .filter(t => t && !STOP.has(t));

const docs = ["Café coado", "Chá verde",
  "Café café café: kit com três cafés"];
const q = analyze("CAFÉ")[0];
console.log(`"CAFÉ" becomes ${q}`);
const ts = docs.map(analyze);
const N = docs.length;
const n = ts.filter(t => t.includes(q)).length;
const avg = ts.reduce((s, t) => s + t.length, 0) / N;
const k1 = 1.2, b = 0.75;
const idf = Math.log(1 + (N - n + 0.5) / (n + 0.5));
ts.forEach((t, i) => {
  const f = t.filter(term => term === q).length;
  const s = idf * f / (f + k1
    * (1 - b + b * t.length / avg));
  console.log(`doc ${i + 1} tf=${f} dl=${t.length} `
    + `bm25=${s.toFixed(3)}`);
});
```

```output
"CAFÉ" becomes cafe
doc 1 tf=1 dl=2 bm25=0.255
doc 2 tf=0 dl=2 bm25=0.000
doc 3 tf=3 dl=6 bm25=0.287
```

```notes
21 = "A term in almost every document has an idf near zero: it separates nobody."
25 = "A document longer than average raises the denominator: each occurrence is worth less."
```

```go name=search.go
package main

import (
	"fmt"
	"math"
	"slices"
	"strings"
	"unicode"
)

var STOP = []string{"de", "com"}

// no NFD in the standard library: a table of the
// Portuguese accents, then drop combining marks
var accents = strings.NewReplacer(
	"á", "a", "à", "a", "â", "a", "ã", "a",
	"é", "e", "ê", "e", "í", "i",
	"ó", "o", "ô", "o", "õ", "o",
	"ú", "u", "ç", "c")

func fold(text string) string {
	s := accents.Replace(strings.ToLower(text))
	return strings.Map(func(r rune) rune {
		if unicode.Is(unicode.Mn, r) {
			return -1
		}
		return r
	}, s)
}

// the SAME analyzer indexes and queries
func analyze(text string) []string {
	words := strings.FieldsFunc(fold(text),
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
	q := analyze("CAFÉ")[0]
	fmt.Println(`"CAFÉ" becomes`, q)
	var ts [][]string
	var n, sum float64
	for _, d := range docs {
		t := analyze(d)
		ts = append(ts, t)
		sum += float64(len(t))
		if slices.Contains(t, q) {
			n++
		}
	}
	total := float64(len(docs))
	avg, k1, b := sum/total, 1.2, 0.75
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
"CAFÉ" becomes cafe
doc 1 tf=1 dl=2 bm25=0.255
doc 2 tf=0 dl=2 bm25=0.000
doc 3 tf=3 dl=6 bm25=0.287
```

```notes
59 = "A term in almost every document has an idf near zero: it separates no one."
67 = "A document larger than the average increases the denominator: each occurrence counts less."
```

```ruby name=search.rb
STOP = Set["de", "com"]

# the SAME analyzer indexes and queries
def analyze(text)
  folded = text.unicode_normalize(:nfd).gsub(/\p{M}/, "")
  words = folded.downcase.split(/[^\p{L}\p{N}]+/)
  words.reject { it.empty? || STOP.include?(it) }
end

docs = ["Café coado", "Chá verde",
        "Café café café: kit com três cafés"]
q = analyze("CAFÉ").first
puts "\"CAFÉ\" becomes #{q}"

tokens = docs.map { analyze(it) }
total = docs.size
with_term = tokens.count { it.include?(q) }
average = tokens.sum(&:size).fdiv(total)
k1 = 1.2
b = 0.75
idf = Math.log(1 + ((total - with_term + 0.5) / (with_term + 0.5)))

tokens.each.with_index(1) do |terms, id|
  tf = terms.count(q)
  norm = 1 - b + (b * terms.size / average)
  score = idf * tf / (tf + (k1 * norm))
  bm25 = format("%.3f", score)
  puts "doc #{id} tf=#{tf} dl=#{terms.size} bm25=#{bm25}"
end
```

```output
"CAFÉ" becomes cafe
doc 1 tf=1 dl=2 bm25=0.255
doc 2 tf=0 dl=2 bm25=0.000
doc 3 tf=3 dl=6 bm25=0.287
```

```notes
21 = "A term in almost every document has an idf near zero: it separates no one."
25 = "A document larger than the average increases the denominator: each occurrence counts less."
```

## incidente-ranking.txt

{{quiz:c3-incident-1}}

# Elasticsearch: shards, refresh and who is in charge

- A document goes to hash(_id) % primaries: changing the number moves everything, so it is fixed.
- A replica on another node covers a failure; yellow is a missing replica, red a primary with no copy.
- Search is near real-time: it sees a document after the 1 s refresh; GET by id doesn't wait.
- The database is the source of truth: I sync by outbox or CDC, never dual write.

## ideia.md

```md
# Shards, replicas and refresh
- An index splits into **primary shards**, each a complete Lucene index.
- The document goes to `hash(_id) % primaries`: the number of primaries is **fixed** at creation.
- A **replica** is a copy on another node: it covers a failure and shares reads. It can change any time.
- Search queries one copy of each shard and merges (scatter/gather).
- **Near real-time**: search only sees the document after the **refresh** (1 s). The **translog** already ensures durability.
```

```notes
2 = "Default: 1 primary, 1 replica. Oversharding wastes memory and threads."
```

```panel
kind = "flow"
title = "From write to search"
steps = [
  "write",
  "buffer + translog",
  "refresh (1 s)",
  "searchable",
]
```

```panel
kind = "list"
title = "Cluster status"
items = [
  "**green**: everything allocated",
  "**yellow**: a replica without a node",
  "**red**: a primary without a live copy",
]
```

## Routing.java

```java
public class Routing {
    // shard = hash(_id) % primaries
    static int shard(String id, int primaries) {
        return Math.floorMod(id.hashCode(),
            primaries);
    }

    public static void main(String[] args) {
        int n = 1000, to5 = 0, outside6 = 0;
        for (int i = 1; i <= n; i++) {
            String id = "order-" + i;
            int s3 = shard(id, 3);
            if (shard(id, 5) != s3) to5++;
            int s6 = shard(id, 6);
            if (s6 != s3 && s6 != s3 + 3) outside6++;
        }
        var out = System.out;
        out.println("3 → 5 primaries: " + to5
            + " of " + n + " change shard");
        out.println("3 → 6 primaries: " + outside6
            + " outside s or s + 3");
        out.println("replicas: not part of the math");
    }
}
```

```output
3 → 5 primaries: 771 of 1000 change shard
3 → 6 primaries: 0 outside s or s + 3
replicas: not part of the math
```

```notes
4 = "Elasticsearch uses murmur3 over the _routing (by default, the _id)."
15 = "With multiples, the document stays or moves to a child shard: _split requires it."
```

```kotlin name=routing.kt
// shard = hash(_id) % primaries
fun shard(id: String, primaries: Int) =
    id.hashCode().mod(primaries)

fun main() {
    val ids = (1..1000).map { "order-$it" }
    val to5 = ids.count { shard(it, 5) != shard(it, 3) }
    val outside6 = ids.count {
        val s3 = shard(it, 3)
        shard(it, 6) !in setOf(s3, s3 + 3)
    }
    println("3 → 5 primaries: $to5" +
        " of ${ids.size} change shard")
    println("3 → 6 primaries: $outside6 outside s or s + 3")
    println("replicas: not part of the math")
}
```

```output
3 → 5 primaries: 771 of 1000 change shard
3 → 6 primaries: 0 outside s or s + 3
replicas: not part of the math
```

```notes
3 = "Elasticsearch uses murmur3 over the _routing (by default, the _id)."
10 = "With multiples, the document stays or moves to a child shard: _split requires it."
```

```python name=routing.py
from zlib import crc32

def shard(doc_id: str, primaries: int) -> int:
    return crc32(doc_id.encode()) % primaries

n = 1000
to5 = outside6 = 0
for i in range(1, n + 1):
    doc_id = f"id-{i}"
    s3 = shard(doc_id, 3)
    if shard(doc_id, 5) != s3:
        to5 += 1
    if shard(doc_id, 6) not in (s3, s3 + 3):
        outside6 += 1
print(f"3 → 5 primaries: {to5} "
      f"of {n} change shard")
print(f"3 → 6 primaries: {outside6} "
      "outside s or s + 3")
print("replicas: not part of the math")
```

```output
3 → 5 primaries: 775 of 1000 change shard
3 → 6 primaries: 0 outside s or s + 3
replicas: not part of the math
```

```notes
4 = "Elasticsearch uses murmur3; Python's `hash()` changes on each run."
13 = "With multiples, the document stays or moves to a child shard: _split requires it."
```

```typescript name=routing.ts
import { crc32 } from "node:zlib";

// shard = hash(_id) % primaries
const shard = (id: string, primaries: number) =>
  crc32(id) % primaries;

const n = 1000;
let to5 = 0, out6 = 0;
for (let i = 1; i <= n; i++) {
  const id = `order-${i}`;
  const s3 = shard(id, 3);
  if (shard(id, 5) !== s3) to5++;
  const s6 = shard(id, 6);
  if (s6 !== s3 && s6 !== s3 + 3) out6++;
}
console.log(`3 → 5 primaries: ${to5} `
  + `of ${n} change shard`);
console.log(`3 → 6 primaries: ${out6} `
  + "outside s or s + 3");
console.log("replicas: not part of the math");
```

```output
3 → 5 primaries: 797 of 1000 change shard
3 → 6 primaries: 0 outside s or s + 3
replicas: not part of the math
```

```notes
5 = "Elasticsearch uses murmur3 over `_routing` (by default, the `_id`)."
14 = "With multiples, the document stays or goes to a child shard: that is what _split requires."
```

```go name=routing.go
package main

import (
	"fmt"
	"hash/crc32"
)

// shard = hash(_id) % primaries
func shard(id string, primaries int) int {
	sum := crc32.ChecksumIEEE([]byte(id))
	return int(sum % uint32(primaries))
}

func main() {
	n, to5, outside6 := 1000, 0, 0
	for i := 1; i <= n; i++ {
		id := fmt.Sprintf("order-%d", i)
		s3 := shard(id, 3)
		if shard(id, 5) != s3 {
			to5++
		}
		s6 := shard(id, 6)
		if s6 != s3 && s6 != s3+3 {
			outside6++
		}
	}
	fmt.Printf("3 → 5 primaries: %d of %d change shard\n",
		to5, n)
	fmt.Printf("3 → 6 primaries: %d outside s or s + 3\n",
		outside6)
	fmt.Println("replicas: not part of the math")
}
```

```output
3 → 5 primaries: 797 of 1000 change shard
3 → 6 primaries: 0 outside s or s + 3
replicas: not part of the math
```

```notes
10 = "Elasticsearch uses murmur3 over the _routing (by default, the _id); crc32 just stands in here."
23 = "With multiples, the document stays or moves to a child shard: _split requires it."
```

```ruby name=routing.rb
require "zlib"

# shard = hash(_id) % primaries
def shard(id, primaries) = Zlib.crc32(id) % primaries

n = 1_000
ids = (1..n).map { "order-#{it}" }
to5 = ids.count { shard(it, 5) != shard(it, 3) }
outside6 = ids.count do |id|
  s3 = shard(id, 3)
  ![s3, s3 + 3].include?(shard(id, 6))
end

puts "3 → 5 primaries: #{to5} of #{n} change shard"
puts "3 → 6 primaries: #{outside6} outside s or s + 3"
puts "replicas: not part of the math"
```

```output
3 → 5 primaries: 797 of 1000 change shard
3 → 6 primaries: 0 outside s or s + 3
replicas: not part of the math
```

```notes
4 = "CRC32 because `String#hash` changes on every run. Elasticsearch uses murmur3 over the _routing (by default, the _id)."
11 = "With multiples, the document stays or moves to a child shard: _split requires it."
```

## incidente-teste.log

{{quiz:c4-incident-1}}

## incidente-dessincronia.log

{{quiz:c4-incident-2}}

# Going deeper: what the interviewer digs into

- A Lucene segment is immutable: update is delete + insert, and the merge cleans out the deleted ones later.
- Refresh gives visibility, flush gives durability on disk, merge controls segments and space.
- The analyzer of an existing field doesn't change: new index, _reindex and an atomic alias swap, covering the writes in between.
- Bulk load: refresh_interval -1, replicas 0, _bulk in parallel batches, and restore at the end.
- On a real AND, I start from the shortest list and skip along the long one: a rare term makes the search cheap.

## segmentos.md

```md
# Immutable segments
- Each shard is made of **segments**: small inverted indexes that never change.
- **Update is delete + insert**: the old version is marked in live docs, and the whole document is indexed again.
- Deleted ones take space until the **merge** rewrites the segments without them.
- That is why a counter updated all the time is expensive in a search engine.
```

```panel
kind = "table"
title = "Three operations"
header = ["Operation", "What it does", "Good for"]
rows = [
  ["refresh", "opens a new segment for search (1 s)", "visibility"],
  ["flush", "Lucene commit: fsync of the segments; the translog can be trimmed", "durability and recovery"],
  ["merge", "joins small segments and discards deleted ones", "controlling segments and space"],
]
```

```panel
kind = "list"
title = "Also comes up"
items = [
  "**Skips** (skip lists): shortcuts stored in the posting list every so many ids. You can jump straight to the neighborhood of an id, without reading the middle.",
  "**Edge n-gram** at indexing stores the prefixes of each word as terms: café becomes c, ca, caf, cafe. The index grows.",
  "**from + size** above 10,000 (`index.max_result_window`) is refused: each shard would have to sort and return everything up to there. **search_after** continues from the last result, with a tiebreaker field.",
]
```

## incidente-analyzer.log

{{quiz:c5-incident-1}}

## incidente-carga.log

{{quiz:c5-incident-2}}
