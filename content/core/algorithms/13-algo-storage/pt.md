+++
title = "B-tree, LSM-tree e skip list"
npc = "Coveiro Tombo"
hello = [
  "No porão da torre nada se apaga de verdade: anota-se uma tumba.",
  "Arquivo de aço ou caderno? Depende de quanto você escreve.",
]
after = "Tumba só sai na compactação certa. Senão, o morto volta."

[techniques.lsm-tombstone]
name = "Tumba em vez de apagar"
desc = "Na LSM, apagar é gravar uma tumba, que só some na compactação que inclui o arquivo mais velho."

[techniques.uuid-v7]
name = "Chave UUIDv7 ordenada"
desc = "Id ordenado por tempo: inserts quase sequenciais no índice B-tree, e o id segue único e imprevisível."

[techniques.skip-list]
name = "Skip list com vias expressas"
desc = "Lista ordenada com níveis sorteados: O(log n) esperado sem rotações, como no sorted set do Redis."
+++

# Atualizar no lugar ou só acrescentar

- A B-tree atualiza no lugar: grava no WAL, desce até a folha e regrava a página inteira.
- A LSM só acrescenta: WAL e memtable; a memtable cheia vira um SSTable ordenado e imutável.
- Ler na LSM é memtable e SSTables do mais novo ao mais velho; o primeiro que tem a chave decide.
- A B-tree favorece leitura e latência estável; a LSM troca escrita aleatória por sequencial e empurra o custo para a compactação e a leitura.

## ideia.md

```md
# Atualizar no lugar ou só acrescentar
- **B-tree** é o arquivo de aço: acha a pasta certa, corrige e guarda.
- Cada nó é uma página de disco. Mudar 100 bytes regrava a página inteira: **escrita aleatória**.
- Antes, a mudança vai para o **WAL** (Write-Ahead Log, Log de Escrita Antecipada), para sobreviver a uma queda.
- **LSM-tree** (Log-Structured Merge, Mesclagem Estruturada em Log) é o caderno: só acrescenta no fim do WAL e na **memtable**, ordenada em memória.
- Memtable cheia vira **SSTable** (Sorted String Table, Tabela Ordenada de Strings): arquivo ordenado e **imutável**.
```

```notes
3 = "8 KB no PostgreSQL, 16 KB no InnoDB, centenas de chaves por página. Ler ou escrever desce 3 a 4 níveis."
5 = "Acrescentar no fim é **escrita sequencial**: nenhuma página é procurada nem regravada."
```

```panel
kind = "table"
title = "Arquivo de aço ou caderno"
caption = "PostgreSQL e InnoDB são B-tree (na verdade B+tree). Cassandra, ScyllaDB e RocksDB são LSM."
header = ["", "B-tree", "LSM-tree"]
rows = [
  ["escrita", "aleatória: regrava a página", "sequencial: log + memória"],
  ["leitura por chave", "uma descida de 3 a 4 níveis", "memtable + vários SSTables"],
  ["amplificação de escrita", "página inteira + WAL", "regrava a cada compactação"],
  ["use quando", "leitura forte, transações", "escrita muito alta, séries temporais"],
]
```

## MiniLsm.java

```java
import java.util.*;

public class MiniLsm {
    static final String TUMBA = "<tumba>";
    static TreeMap<String, String> memtable =
        new TreeMap<>();
    // primeiro da fila = SSTable mais novo
    static Deque<Map<String, String>> sstables =
        new ArrayDeque<>();

    static void put(String k, String v) {
        memtable.put(k, v);
        if (memtable.size() == 2) { // cheia: flush
            sstables.addFirst(Map.copyOf(memtable));
            memtable = new TreeMap<>();
        }
    }

    static String get(String k) {
        String v = memtable.get(k);
        for (var t : sstables) { // do mais novo
            if (v != null) break;
            v = t.get(k);
        }
        return TUMBA.equals(v) ? null : v;
    }

    public static void main(String[] args) {
        put("a", "1"); put("b", "1");
        put("b", "2"); put("c", "1");
        put("a", TUMBA); put("d", "1"); // apagar a
        System.out.println("SSTables: "
            + sstables.size());
        for (String k : List.of("a", "b", "c"))
            System.out.println(k + " = " + get(k));
        System.out.println("b velho ainda no disco: "
            + sstables.getLast().get("b"));
        // compactação: do mais velho ao mais novo
        var junto = new TreeMap<String, String>();
        var it = sstables.descendingIterator();
        while (it.hasNext()) junto.putAll(it.next());
        junto.values().removeIf(TUMBA::equals);
        System.out.println("compactado: " + junto);
    }
}
```

```output
SSTables: 3
a = null
b = 2
c = 1
b velho ainda no disco: 1
compactado: {b=2, c=1, d=1}
```

```notes
14 = "**Flush**: `Map.copyOf` devolve um mapa imutável. Daqui em diante, ninguém altera este SSTable."
21 = "Do mais novo ao mais velho; o primeiro que tem a chave decide. Um filtro de Bloom por arquivo pula os que certamente não a têm."
31 = "Apagar não remove nada: grava uma tumba. O próximo capítulo explica por quê."
```

```rust name=mini_lsm.rs
use std::collections::{BTreeMap, VecDeque};

const TUMBA: &str = "<tumba>";

struct Lsm {
    memtable: BTreeMap<String, String>,
    // primeiro da fila = SSTable mais novo
    sstables: VecDeque<BTreeMap<String, String>>,
}

impl Lsm {
    fn put(&mut self, k: &str, v: &str) {
        self.memtable.insert(k.to_string(), v.to_string());
        if self.memtable.len() == 2 { // cheia: flush
            let cheia = std::mem::take(&mut self.memtable);
            self.sstables.push_front(cheia);
        }
    }

    fn get(&self, k: &str) -> Option<&str> {
        let mut v = self.memtable.get(k);
        for t in &self.sstables { // do mais novo
            if v.is_some() {
                break;
            }
            v = t.get(k);
        }
        v.map(|s| s.as_str()).filter(|s| *s != TUMBA)
    }
}

fn main() {
    let mut lsm = Lsm {
        memtable: BTreeMap::new(),
        sstables: VecDeque::new(),
    };
    lsm.put("a", "1"); lsm.put("b", "1");
    lsm.put("b", "2"); lsm.put("c", "1");
    lsm.put("a", TUMBA); lsm.put("d", "1"); // apagar a
    println!("SSTables: {}", lsm.sstables.len());
    for k in ["a", "b", "c"] {
        println!("{} = {:?}", k, lsm.get(k));
    }
    println!("b velho ainda no disco: {:?}",
        lsm.sstables.back().unwrap().get("b"));
    // compactacao: do mais velho ao mais novo
    let mut junto = BTreeMap::new();
    for t in lsm.sstables.iter().rev() {
        junto.extend(t.clone());
    }
    junto.retain(|_, v| v != TUMBA);
    println!("compactado: {:?}", junto);
}
```

```output
SSTables: 3
a = None
b = Some("2")
c = Some("1")
b velho ainda no disco: Some("1")
compactado: {"b": "2", "c": "1", "d": "1"}
```

```notes
15 = "**Flush**: `mem::take` move a memtable para a fila e deixa uma vazia no lugar. Daqui em diante, ninguém altera este SSTable."
22 = "Do mais novo ao mais velho; o primeiro que tem a chave decide. Um filtro de Bloom por arquivo pula os que certamente não a têm."
39 = "Apagar não remove nada: grava uma tumba. O próximo capítulo explica por quê."
```

```python name=mini_lsm.py
from collections import deque
from types import MappingProxyType

TUMBA = "<tumba>"


class Lsm:
    def __init__(self):
        self.memtable = {}
        # frente = SSTable mais nova
        self.sstables = deque()

    def put(self, k, v):
        self.memtable[k] = v
        if len(self.memtable) == 2:  # cheia: descarrega
            cheia = dict(sorted(self.memtable.items()))
            self.sstables.appendleft(MappingProxyType(cheia))
            self.memtable = {}

    def get(self, k):
        v = self.memtable.get(k)
        for tabela in self.sstables:  # da mais nova
            if v is not None:
                break
            v = tabela.get(k)
        return None if v == TUMBA else v


lsm = Lsm()
lsm.put("a", "1"); lsm.put("b", "1")
lsm.put("b", "2"); lsm.put("c", "1")
lsm.put("a", TUMBA); lsm.put("d", "1")  # apaga a
print("SSTables:", len(lsm.sstables))
for k in ["a", "b", "c"]:
    print(f"{k} = {lsm.get(k)}")
print("b antigo ainda no disco:", lsm.sstables[-1].get("b"))
# compactação: da mais velha para a mais nova
junto = {}
for tabela in reversed(lsm.sstables):
    junto |= tabela
junto = {k: v for k, v in sorted(junto.items()) if v != TUMBA}
print("compactado:", junto)
```

```output
SSTables: 3
a = None
b = 2
c = 1
b antigo ainda no disco: 1
compactado: {'b': '2', 'c': '1', 'd': '1'}
```

```notes
17 = "**Flush**: `MappingProxyType` é uma visão somente leitura de uma cópia que só ela tem. Daqui em diante, ninguém altera essa SSTable."
22 = "Da mais nova para a mais velha; a primeira que tiver a chave decide. Um Bloom filter por arquivo pula as que com certeza não a têm."
32 = "Apagar não remove nada: grava uma tumba. O próximo capítulo explica por quê."
```

```go name=mini_lsm.go
package main

import (
	"cmp"
	"fmt"
	"maps"
	"slices"
)

const tumba = "<tumba>"

type registro struct{ chave, valor string }

type lsm struct {
	memtable map[string]string
	// primeiro da fila = SSTable mais novo
	sstables [][]registro
}

func (l *lsm) gravar(k, v string) {
	l.memtable[k] = v
	if len(l.memtable) == 2 { // cheia: flush
		var sst []registro
		for _, k := range slices.Sorted(maps.Keys(l.memtable)) {
			sst = append(sst, registro{k, l.memtable[k]})
		}
		l.sstables = slices.Insert(l.sstables, 0, sst)
		l.memtable = map[string]string{}
	}
}

func procurar(t []registro, k string) (string, bool) {
	i, ok := slices.BinarySearchFunc(t, k,
		func(e registro, k string) int {
			return cmp.Compare(e.chave, k)
		})
	if !ok {
		return "", false
	}
	return t[i].valor, true
}

func (l *lsm) ler(k string) (string, bool) {
	v, ok := l.memtable[k]
	for _, t := range l.sstables { // do mais novo
		if ok {
			break
		}
		v, ok = procurar(t, k)
	}
	if v == tumba {
		return "", false
	}
	return v, ok
}

func main() {
	db := &lsm{memtable: map[string]string{}}
	operacoes := []registro{
		{"a", "1"}, {"b", "1"}, {"b", "2"}, {"c", "1"},
		{"a", tumba}, {"d", "1"}, // apagar a
	}
	for _, op := range operacoes {
		db.gravar(op.chave, op.valor)
	}
	fmt.Println("SSTables:", len(db.sstables))
	for _, k := range []string{"a", "b", "c"} {
		v, ok := db.ler(k)
		fmt.Printf("%s = %q %t\n", k, v, ok)
	}
	v, _ := procurar(db.sstables[len(db.sstables)-1], "b")
	fmt.Println("b velho ainda no disco:", v)
	// compactação: do mais velho ao mais novo
	junto := map[string]string{}
	for _, t := range slices.Backward(db.sstables) {
		for _, e := range t {
			junto[e.chave] = e.valor
		}
	}
	maps.DeleteFunc(junto, func(_, v string) bool {
		return v == tumba
	})
	fmt.Println("compactado:", junto)
}
```

```output
SSTables: 3
a = "" false
b = "2" true
c = "1" true
b velho ainda no disco: 1
compactado: map[b:2 c:1 d:1]
```

```notes
27 = "**Flush**: a memtable vai, em ordem de chave, para uma fatia nova no início da lista. Daqui em diante, ninguém altera este SSTable."
45 = "Do mais novo ao mais velho; o primeiro que tem a chave decide. Um filtro de Bloom por arquivo pula os que certamente não a têm."
61 = "Apagar não remove nada: grava uma tumba. O próximo capítulo explica por quê."
```

```typescript name=mini-lsm.ts
// um valor que ninguem grava por engano
const TUMBA = Symbol("tumba");
type Celula = string | typeof TUMBA;

let memtable = new Map<string, Celula>();
// primeiro da fila = SSTable mais novo
const sstables: ReadonlyMap<string, Celula>[] = [];

const porChave = ([a]: [string, Celula], [b]: [string, Celula]) =>
  a < b ? -1 : 1;

function gravar(chave: string, valor: Celula): void {
  memtable.set(chave, valor);
  if (memtable.size < 2) return;
  // cheia: flush, em ordem de chave
  sstables.unshift(new Map([...memtable].sort(porChave)));
  memtable = new Map();
}

function ler(chave: string): string | undefined {
  let celula = memtable.get(chave);
  for (const tabela of sstables) { // do mais novo
    if (celula !== undefined) break;
    celula = tabela.get(chave);
  }
  return celula === TUMBA ? undefined : celula;
}

gravar("a", "1"); gravar("b", "1");
gravar("b", "2"); gravar("c", "1");
gravar("a", TUMBA); gravar("d", "1"); // apagar a
console.log("SSTables:", sstables.length);
for (const chave of ["a", "b", "c"]) {
  console.log(`${chave} = ${ler(chave)}`);
}
console.log("b velho ainda no disco:", sstables.at(-1)?.get("b"));
// compactacao: do mais velho ao mais novo
const junto = new Map<string, Celula>();
for (const tabela of sstables.toReversed()) {
  for (const [chave, celula] of tabela) junto.set(chave, celula);
}
const vivos = [...junto].sort(porChave)
  .filter(([, celula]) => celula !== TUMBA);
console.log("compactado:", Object.fromEntries(vivos));
```

```output
SSTables: 3
a = undefined
b = 2
c = 1
b velho ainda no disco: 1
compactado: { b: '2', c: '1', d: '1' }
```

```notes
16 = "**Flush**: um mapa ordenado vai para a frente. `ReadonlyMap` é só um tipo: o `tsc` recusa escritas."
22 = "Do mais novo ao mais velho; o primeiro que tem a chave decide. Um filtro de Bloom pula arquivos sem ela."
31 = "Apagar não remove nada: grava uma tumba. O próximo capítulo explica por quê."
```

```kotlin name=mini_lsm.kt
const val TUMBA = "<tumba>"

class Lsm {
    private var memtable = sortedMapOf<String, String>()
    // primeiro da fila = SSTable mais novo
    val sstables = ArrayDeque<Map<String, String>>()

    fun gravar(k: String, v: String) {
        memtable[k] = v
        if (memtable.size == 2) { // cheia: flush
            sstables.addFirst(memtable.toMap())
            memtable = sortedMapOf()
        }
    }

    fun ler(k: String): String? {
        val v = memtable[k] ?: sstables
            .firstNotNullOfOrNull { it[k] } // do mais novo
        return v.takeIf { it != TUMBA }
    }
}

fun main() {
    val db = Lsm()
    listOf(
        "a" to "1", "b" to "1", "b" to "2", "c" to "1",
        "a" to TUMBA, "d" to "1", // apagar a
    ).forEach { (k, v) -> db.gravar(k, v) }
    println("SSTables: ${db.sstables.size}")
    for (k in listOf("a", "b", "c"))
        println("$k = ${db.ler(k)}")
    println("b velho ainda no disco: ${db.sstables.last()["b"]}")
    // compactação: do mais velho ao mais novo
    val junto = sortedMapOf<String, String>()
    db.sstables.asReversed().forEach { junto.putAll(it) }
    junto.values.removeIf { it == TUMBA }
    println("compactado: $junto")
}
```

```output
SSTables: 3
a = null
b = 2
c = 1
b velho ainda no disco: 1
compactado: {b=2, c=1, d=1}
```

```notes
11 = "**Flush**: `toMap()` entrega uma cópia somente de leitura. Daqui em diante, ninguém altera este SSTable."
18 = "Memtable antes, depois do mais novo ao mais velho: `firstNotNullOfOrNull` para no primeiro SSTable com a chave. Um filtro de Bloom por arquivo pula os que certamente não a têm."
27 = "Apagar não remove nada: grava uma tumba. O próximo capítulo explica por quê."
```

# Apagar é escrever uma tumba

- SSTable não muda: atualizar grava a versão nova, apagar grava uma tumba.
- A compactação junta SSTables como o merge do merge sort e fica com a versão mais nova de cada chave.
- A tumba só some quando o merge inclui o arquivo mais velho que pode ter a chave; antes disso, o valor velho voltaria.
- Regravar é a amplificação de escrita: entre escrita, leitura e espaço, nenhuma estrutura ganha nas três.

## ideia.md

```md
# Apagar é escrever uma tumba
- **Atualizar** grava a versão nova. A velha fica no SSTable antigo.
- **Apagar** grava uma **tumba** (tombstone). Quem a acha responde "não existe".
- A **compactação** junta SSTables como o merge do merge sort: fica a versão mais nova de cada chave.
- A tumba só sai quando o merge inclui o arquivo mais velho que pode ter a chave. Antes disso, o valor velho **ressuscita**.
- Gravar o mesmo dado várias vezes é a **amplificação de escrita**: 10x a 30x é comum.
```

```notes
3 = "Até a compactação, a tumba ocupa espaço e toda leitura daquela chave passa por ela."
6 = "Na bancada da página, 139.952 escritas do app viraram 1.490.082 registros gravados: 10,6x."
```

```panel
kind = "flow"
title = "Onde o mesmo dado é gravado"
steps = [
  "WAL",
  "memtable",
  "SSTable",
  "SSTable maior",
]
```

```panel
kind = "text"
title = "O triângulo"
lines = [
  "Escrita, leitura e espaço. A B-tree favorece leitura, a LSM favorece escrita; nenhuma ganha nas três.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-tumbas.log

{{quiz:c2-incident-1}}

# A chave primária numa B-tree

- O índice da PK fica ordenado: chave crescente sempre cai na folha mais à direita, quente na memória.
- UUID v4 cai numa folha qualquer: páginas sujas espalhadas, folhas meio vazias e cache ruim.
- Id imprevisível gerado no cliente: UUIDv7, com o tempo na frente, ou bigint interno e um id aleatório só na API.
- Para provar, comparo as duas chaves: vazão de insert, tamanho do índice, acerto do cache e WAL por insert.

## ideia.md

```md
# A chave primária numa B-tree
- O índice da **PK** (Primary Key, Chave Primária) fica ordenado pela chave.
- Chave crescente (bigint de sequence): todo insert cai na **folha mais à direita**, quente na memória.
- **UUID** (Universally Unique Identifier, Identificador Universalmente Único) v4 é aleatório: cada insert cai numa **folha qualquer**.
- Em Java, `UUID.randomUUID()` é v4. O `GenerationType.UUID` do Hibernate 6 gera v4 por padrão.
- Id difícil de adivinhar, gerado no cliente: **UUIDv7**, ou bigint interno e um id aleatório só na API.
```

```notes
6 = "UUIDv7: 48 bits de tempo em ms na frente, o resto aleatório. Insere quase em ordem e segue imprevisível."
```

```panel
kind = "table"
title = "Onde cada insert cai"
header = ["", "crescente", "UUID v4"]
rows = [
  ["folha", "a mais à direita", "qualquer uma"],
  ["split", "só na ponta", "espalhado, folhas meio vazias"],
]
```

## Folhas.java

```java
import java.util.*;

public class Folhas {
    static final int CAP = 100; // chaves/folha

    static void inserir(String nome, long[] ks) {
        // menor chave da folha -> a folha
        var folhas =
            new TreeMap<Long, TreeSet<Long>>();
        folhas.put(Long.MIN_VALUE, new TreeSet<>());
        var tocadas = new HashSet<Long>();
        int n = ks.length;
        for (int i = 0; i < n; i++) {
            long k = ks[i];
            var e = folhas.floorEntry(k);
            var f = e.getValue();
            f.add(k);
            if (i >= n - 1000)
                tocadas.add(e.getKey());
            if (f.size() <= CAP) continue;
            boolean ponta = k == f.last()
                && f == folhas.lastEntry().getValue();
            long meio = ponta ? k
                : f.stream().skip(CAP / 2)
                    .findFirst().get();
            var nova = new TreeSet<>(f.tailSet(meio));
            f.tailSet(meio).clear();
            folhas.put(meio, nova);
        }
        long ocup = Math.round(100.0 * n
            / (folhas.size() * CAP));
        System.out.printf(
            "%-9s %4d folhas, %3d%% cheias,"
            + " %3d tocadas%n", nome,
            folhas.size(), ocup, tocadas.size());
    }

    public static void main(String[] a) {
        int n = 100_000;
        var rnd = new Random(42);
        long[] cresce = new long[n];
        long[] sorteio = new long[n];
        for (int i = 0; i < n; i++) {
            cresce[i] = i;              // bigint, v7
            sorteio[i] = rnd.nextLong(); // UUID v4
        }
        inserir("crescente", cresce);
        inserir("aleatória", sorteio);
    }
}
```

```output
crescente 1000 folhas, 100% cheias,  11 tocadas
aleatória 1462 folhas,  68% cheias, 723 tocadas
```

```notes
18 = "Folhas tocadas no fim: as páginas que precisam estar na memória."
21 = "Split na ponta direita: a folha cheia fica cheia e a nova começa só com a chave nova. Sequência não deixa folha meio vazia."
24 = "Split no meio: duas folhas pela metade, no índice todo."
45 = "Semente fixa para repetir a saída; faz o papel do `UUID.randomUUID()`."
```

```rust name=folhas.rs
use std::collections::{BTreeMap, BTreeSet, HashSet};

const CAP: usize = 100; // chaves/folha

// gerador fixo
struct Rng(u64);

impl Rng {
    fn next(&mut self, bits: u32) -> i32 {
        self.0 = (self.0.wrapping_mul(0x5DEECE66D) + 0xB) & ((1 << 48) - 1);
        (self.0 >> (48 - bits)) as i32
    }

    fn next_long(&mut self) -> i64 {
        let hi = self.next(32) as i64;
        (hi << 32).wrapping_add(self.next(32) as i64)
    }
}

fn inserir(nome: &str, ks: &[i64]) {
    // menor chave da folha -> a folha
    let mut folhas: BTreeMap<i64, BTreeSet<i64>> = BTreeMap::new();
    folhas.insert(i64::MIN, BTreeSet::new());
    let mut tocadas = HashSet::new();
    let n = ks.len();
    for (i, &k) in ks.iter().enumerate() {
        let inicio = *folhas.range(..=k).next_back().unwrap().0;
        let ultima = *folhas.keys().next_back().unwrap();
        let f = folhas.get_mut(&inicio).unwrap();
        f.insert(k);
        if i >= n - 1000 {
            tocadas.insert(inicio);
        }
        if f.len() <= CAP {
            continue;
        }
        let ponta = Some(&k) == f.iter().next_back() && inicio == ultima;
        let meio = if ponta { k } else { *f.iter().nth(CAP / 2).unwrap() };
        let nova = f.split_off(&meio);
        folhas.insert(meio, nova);
    }
    let ocup = (100.0 * n as f64 / (folhas.len() * CAP) as f64).round();
    println!("{:<9} {:4} folhas, {:3}% cheias, {:3} tocadas",
        nome, folhas.len(), ocup, tocadas.len());
}

fn main() {
    let n = 100_000;
    let mut rnd = Rng((42 ^ 0x5DEECE66D) & ((1 << 48) - 1));
    let cresce: Vec<i64> = (0..n).collect(); // bigint, v7
    let sorteio: Vec<i64> = (0..n).map(|_| rnd.next_long()).collect(); // UUID v4
    inserir("crescente", &cresce);
    inserir("aleatoria", &sorteio);
}
```

```output
crescente 1000 folhas, 100% cheias,  11 tocadas
aleatoria 1462 folhas,  68% cheias, 723 tocadas
```

```notes
32 = "Folhas tocadas no fim: as páginas que precisam estar na memória."
37 = "Split na ponta: a folha cheia fica cheia e a nova começa só com a chave nova. Sem folha meio vazia."
38 = "Split no meio: duas folhas pela metade, no índice todo."
51 = "Semente fixa, para repetir a saída; faz o papel de um UUID v4."
```

```python name=folhas.py
from bisect import bisect_right, insort

CAP = 100  # chaves/folha


# gerador fixo, para a saída repetir
def longos_aleatorios(semente, n):
    estado = semente ^ 0x5DEECE66D
    for _ in range(n):
        partes = []
        for _ in range(2):
            estado = (estado * 0x5DEECE66D + 0xB) % 2**48
            parte = estado >> 16
            partes.append(parte - 2**32 if parte >= 2**31 else parte)
        valor = (partes[0] << 32) + partes[1]
        yield (valor + 2**63) % 2**64 - 2**63


def inserir(nome, chaves):
    # menor chave de cada folha, e as folhas
    inicios, folhas = [-(2**63)], [[]]
    tocadas = set()
    n = len(chaves)
    for i, k in enumerate(chaves):
        pos = bisect_right(inicios, k) - 1
        folha = folhas[pos]
        insort(folha, k)
        if i >= n - 1000:
            tocadas.add(inicios[pos])
        if len(folha) <= CAP:
            continue
        ponta = k == folha[-1] and pos == len(folhas) - 1
        corte = CAP if ponta else CAP // 2
        inicios.insert(pos + 1, folha[corte])
        folhas.insert(pos + 1, folha[corte:])
        del folha[corte:]
    cheio = 100 * n / (len(folhas) * CAP)
    print(f"{nome:<9} {len(folhas):4} folhas, {cheio:3.0f}% cheias,"
          f" {len(tocadas):3} tocadas")


n = 100_000
inserir("crescente", range(n))  # bigint, v7
inserir("aleatoria", list(longos_aleatorios(42, n)))  # UUID v4
```

```output
crescente 1000 folhas, 100% cheias,  11 tocadas
aleatoria 1462 folhas,  68% cheias, 723 tocadas
```

```notes
29 = "Folhas tocadas no fim."
33 = "Divisão na ponta: a folha cheia continua cheia e a nova começa só com a chave nova. Fora da ponta, a divisão no meio deixa duas metades."
44 = "Semente fixa, para repetir a saída; faz o papel de um UUID v4. `uuid.uuid7()` seria ordenado no tempo, como as chaves crescentes."
```

```go name=folhas.go
package main

import (
	"fmt"
	"math"
	"slices"
)

const CAP = 100 // chaves/folha

// gerador fixo
type gerador struct{ estado uint64 }

func (r *gerador) next() int32 {
	r.estado = (r.estado*0x5DEECE66D + 0xB) & (1<<48 - 1)
	return int32(r.estado >> 16)
}

func (r *gerador) proximoLongo() int64 {
	alto := int64(r.next())
	return alto<<32 + int64(r.next())
}

func inserir(nome string, chaves []int64) {
	// cada folha e sua menor chave
	inicios := []int64{math.MinInt64}
	folhas := [][]int64{nil}
	tocadas := map[int64]bool{}
	n := len(chaves)
	for i, k := range chaves {
		pos, found := slices.BinarySearch(inicios, k)
		if !found {
			pos--
		}
		j, _ := slices.BinarySearch(folhas[pos], k)
		folha := slices.Insert(folhas[pos], j, k)
		folhas[pos] = folha
		if i >= n-1000 {
			tocadas[inicios[pos]] = true
		}
		if len(folha) <= CAP {
			continue
		}
		ponta := k == folha[CAP] && pos == len(folhas)-1
		corte := CAP / 2
		if ponta {
			corte = CAP
		}
		nova := slices.Clone(folha[corte:])
		inicios = slices.Insert(inicios, pos+1, nova[0])
		folhas = slices.Insert(folhas, pos+1, nova)
		folhas[pos] = folha[:corte]
	}
	ocup := 100 * float64(n) / float64(len(folhas)*CAP)
	fmt.Printf("%-9s %4d folhas, %3.0f%% cheias, %3d tocadas\n",
		nome, len(folhas), ocup, len(tocadas))
}

func main() {
	n := 100_000
	rnd := &gerador{42 ^ 0x5DEECE66D}
	cresce := make([]int64, n)
	sorteio := make([]int64, n)
	for i := range n {
		cresce[i] = int64(i)            // bigint, v7
		sorteio[i] = rnd.proximoLongo() // UUID v4
	}
	inserir("crescente", cresce)
	inserir("aleatoria", sorteio)
}
```

```output
crescente 1000 folhas, 100% cheias,  11 tocadas
aleatoria 1462 folhas,  68% cheias, 723 tocadas
```

```notes
39 = "Folhas tocadas no fim."
44 = "Split na ponta: a folha cheia fica cheia."
45 = "Senão, duas metades."
61 = "Semente fixa; faz o papel do v4."
```

```typescript name=folhas.ts
const CAP = 100; // chaves/folha
const CHAVE_MINIMA = -(2n ** 63n);

// gerador fixo, para a saida repetir
function* sorteados(semente: bigint, n: number) {
  let estado = semente ^ 0x5deece66dn;
  const proximo = (): bigint => {
    estado = (estado * 0x5deece66dn + 0xbn) % 2n ** 48n;
    return BigInt.asIntN(32, estado >> 16n);
  };
  for (let i = 0; i < n; i++) {
    yield BigInt.asIntN(64, (proximo() << 32n) + proximo());
  }
}

// quantos itens sao <= chave (busca binaria)
function ate(itens: bigint[], chave: bigint): number {
  let baixo = 0;
  let alto = itens.length;
  while (baixo < alto) {
    const meio = (baixo + alto) >> 1;
    if (itens[meio] <= chave) baixo = meio + 1;
    else alto = meio;
  }
  return baixo;
}

function inserir(nome: string, chaves: bigint[]): void {
  // menor chave de cada folha, e as folhas
  const inicios = [CHAVE_MINIMA];
  const folhas: bigint[][] = [[]];
  const tocadas = new Set<bigint>();
  for (const [i, chave] of chaves.entries()) {
    const pos = ate(inicios, chave) - 1;
    const folha = folhas[pos];
    folha.splice(ate(folha, chave), 0, chave);
    if (i >= chaves.length - 1000) tocadas.add(inicios[pos]);
    if (folha.length <= CAP) continue;
    const ponta = chave === folha.at(-1) && pos === folhas.length - 1;
    const nova = folha.splice(ponta ? CAP : CAP / 2);
    inicios.splice(pos + 1, 0, nova[0]);
    folhas.splice(pos + 1, 0, nova);
  }
  const total = String(folhas.length).padStart(4);
  const uso = (100 * chaves.length) / (folhas.length * CAP);
  console.log(
    `${nome.padEnd(9)} ${total} folhas,`,
    `${uso.toFixed(0).padStart(3)}% cheias,`,
    `${String(tocadas.size).padStart(3)} tocadas`,
  );
}

const n = 100_000;
const crescente = Array.from({ length: n }, (_, i) => BigInt(i));
inserir("crescente", crescente); // bigint, v7
inserir("aleatoria", [...sorteados(42n, n)]); // UUID v4
```

```output
crescente 1000 folhas, 100% cheias,  11 tocadas
aleatoria 1462 folhas,  68% cheias, 723 tocadas
```

```notes
37 = "Páginas que precisam ficar na memória."
40 = "Split na ponta: a antiga fica cheia. Senão, duas metades."
56 = "Faz o papel de `crypto.randomUUID()` (v4). `crypto.randomUUIDv7()` é ordenado no tempo."
```

```kotlin name=folhas.kt
import java.util.Random
import java.util.TreeMap
import java.util.TreeSet
import kotlin.math.roundToInt

const val CAP = 100 // chaves/folha

fun inserir(nome: String, chaves: LongArray) {
    // menor chave da folha -> a folha
    val folhas = TreeMap<Long, TreeSet<Long>>()
    folhas[Long.MIN_VALUE] = TreeSet()
    val tocadas = mutableSetOf<Long>()
    for ((i, k) in chaves.withIndex()) {
        val (inicio, folha) = folhas.floorEntry(k)
        folha += k
        if (i >= chaves.size - 1000) tocadas += inicio
        if (folha.size <= CAP) continue
        val ponta = k == folha.last() &&
            folha === folhas.lastEntry().value
        val meio = if (ponta) k else folha.elementAt(CAP / 2)
        folhas[meio] = TreeSet(folha.tailSet(meio))
        folha.tailSet(meio).clear()
    }
    val ocup = (100.0 * chaves.size / (folhas.size * CAP))
        .roundToInt()
    println("%-9s %4d folhas, %3d%% cheias, %3d tocadas"
        .format(nome, folhas.size, ocup, tocadas.size))
}

fun main() {
    val n = 100_000
    val rnd = Random(42)
    inserir("crescente", LongArray(n) { it.toLong() }) // bigint, v7
    inserir("aleatória", LongArray(n) { rnd.nextLong() }) // UUID v4
}
```

```output
crescente 1000 folhas, 100% cheias,  11 tocadas
aleatória 1462 folhas,  68% cheias, 723 tocadas
```

```notes
16 = "Folhas tocadas no fim: as páginas que precisam estar na memória."
18 = "Split na ponta direita: a folha cheia fica cheia e a nova começa só com a chave nova. Sequência não deixa folha meio vazia."
20 = "Split no meio: duas folhas pela metade, no índice todo."
32 = "Semente fixa para repetir a saída; faz o papel do `UUID.randomUUID()`."
```

```panel
kind = "bars"
title = "Folhas tocadas nos últimos 1.000 inserts"
caption = "E o índice aleatório tem 46% mais folhas."
items = [
  { label = "crescente", value = 11.0, color = "ok" },
  { label = "aleatória", value = 723.0, color = "erro" },
]
```

## incidente-insert.log

{{quiz:c3-incident-1}}

# Skip list: a lista com vias expressas

- Skip list é uma lista ordenada com níveis sorteados no cara ou coroa: metade só no nível 1, um quarto sobe até o 2.
- A busca anda à direita no nível de cima e desce quando passaria da chave: O(log n) esperado, sem rotação.
- Inserir só mexe nos vizinhos do novo nó, por isso a versão concorrente é simples.
- Mapa ordenado com várias threads em Java é ConcurrentSkipListMap; no Redis, é o sorted set.

## ideia.md

```md
# Skip list: a lista com vias expressas
- Metrô: você vai na linha expressa até perto do destino e desce para a comum.
- Cada nó sobe de nível enquanto der cara: metade fica só no nível 1, um quarto sobe até o 2 e para, um oitavo até o 3.
- Busca: anda para a direita enquanto o próximo é menor; desce quando passaria da chave.
- Cerca de 2 × log₂ n passos: **O(log n) esperado**, sem rotação nem rebalanceamento.
- Inserir só mexe nos ponteiros vizinhos do novo nó: a versão concorrente fica simples.
- Está no sorted set do Redis (ZADD, ZRANGE) e na memtable do RocksDB e do Cassandra.
```

```notes
5 = "Na bancada da página: 95.129 chaves, 33,4 passos por busca em média. A teoria dá 33,1."
7 = "Faixa: acha o início e segue o nível 1, que liga todos em ordem. Rank: cada ponteiro guarda quantos nós pula (span); somar dá a posição."
```

```panel
kind = "flow"
title = "Buscar 50"
caption = "O sorteio decide em que níveis cada nó aparece; os passos quase não mudam com outra semente."
steps = [
  "nível 3: 10 → 40",
  "nível 2: 40 → 45",
  "nível 1: 45 → 50",
]
```

## Placar.java

```java
import java.util.*;
import java.util.concurrent.*;

public class Placar {
    public static void main(String[] a) {
        // pontos -> jogador, sempre em ordem
        var placar = new ConcurrentSkipListMap<
            Integer, String>();
        var jogadas = Map.of("ana", 870,
            "bia", 640, "caio", 910, "davi", 455,
            "eva", 780, "fabio", 720, "gil", 505);
        try (var ex = Executors
                .newVirtualThreadPerTaskExecutor()) {
            jogadas.forEach((nome, pts) -> ex.submit(
                () -> placar.put(pts, nome)));
        } // o close() espera todas as threads

        var top = placar.descendingMap()
            .entrySet().stream().limit(3).toList();
        System.out.println("top 3: " + top);
        System.out.println("de 600 a 800: "
            + placar.subMap(600, true, 800, true));
        System.out.println("abaixo de 600: "
            + placar.headMap(600));
        System.out.println("1º acima de 700: "
            + placar.ceilingKey(700));
    }
}
```

```output
top 3: [910=caio, 870=ana, 780=eva]
de 600 a 800: {640=bia, 720=fabio, 780=eva}
abaixo de 600: {455=davi, 505=gil}
1º acima de 700: 720
```

```notes
7 = "Uma skip list: ordenada e segura para várias threads. Inserir e buscar custam O(log n) esperado."
15 = "Sete threads gravam ao mesmo tempo, sem trava global. Cada put só mexe nos vizinhos do novo nó."
18 = "O mapa já está em ordem: o top 3 é andar de trás para a frente."
```

```rust name=placar.rs
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::thread;

fn main() {
    // pontos -> jogador, sempre em ordem
    let placar: Mutex<BTreeMap<u32, &str>> = Mutex::new(BTreeMap::new());
    let jogadas = [("ana", 870), ("bia", 640), ("caio", 910),
        ("davi", 455), ("eva", 780), ("fabio", 720), ("gil", 505)];
    thread::scope(|s| {
        for (nome, pts) in jogadas {
            let placar = &placar;
            s.spawn(move || {
                placar.lock().unwrap().insert(pts, nome);
            });
        }
    }); // o scope espera todas as threads

    let placar = placar.into_inner().unwrap();
    let top: Vec<_> = placar.iter().rev().take(3).collect();
    println!("top 3: {:?}", top);
    println!("de 600 a 800: {:?}",
        placar.range(600..=800).collect::<Vec<_>>());
    println!("abaixo de 600: {:?}",
        placar.range(..600).collect::<Vec<_>>());
    println!("1o acima de 700: {:?}",
        placar.range(700..).next().map(|(k, _)| k));
}
```

```output
top 3: [(910, "caio"), (870, "ana"), (780, "eva")]
de 600 a 800: [(640, "bia"), (720, "fabio"), (780, "eva")]
abaixo de 600: [(455, "davi"), (505, "gil")]
1o acima de 700: Some(720)
```

```notes
7 = "Um `BTreeMap` atrás de um `Mutex`: a std do Rust não tem skip list concorrente (ela vem em crates como a crossbeam-skiplist). Inserir e buscar custam O(log n)."
13 = "Sete threads gravam, mas o `Mutex` faz um `insert` de cada vez: aqui a trava é global, ao contrário da skip list."
20 = "O mapa já está em ordem: o top 3 é andar de trás para a frente."
```

```python name=placar.py
from bisect import bisect_left, bisect_right, insort
from concurrent.futures import ThreadPoolExecutor
from threading import Lock

# pontos -> jogador, e os pontos em ordem
placar = {}
ordem = []
trava = Lock()


def jogar(nome, pontos):
    with trava:
        placar[pontos] = nome
        insort(ordem, pontos)


jogadas = [("ana", 870), ("bia", 640), ("caio", 910),
         ("davi", 455), ("eva", 780), ("fabio", 720), ("gil", 505)]
with ThreadPoolExecutor(max_workers=7) as pool:
    for nome, pontos in jogadas:
        pool.submit(jogar, nome, pontos)
# sair do bloco espera todas as threads


def mostrar(pontos):
    return [(p, placar[p]) for p in pontos]


print("top 3:", mostrar(ordem[:-4:-1]))
baixo, alto = bisect_left(ordem, 600), bisect_right(ordem, 800)
print("600 a 800:", mostrar(ordem[baixo:alto]))
print("abaixo de 600:", mostrar(ordem[:baixo]))
print("1º acima de 700:", ordem[bisect_left(ordem, 700)])
```

```output
top 3: [(910, 'caio'), (870, 'ana'), (780, 'eva')]
600 a 800: [(640, 'bia'), (720, 'fabio'), (780, 'eva')]
abaixo de 600: [(455, 'davi'), (505, 'gil')]
1º acima de 700: 720
```

```notes
14 = "A stdlib do Python não tem skip list: a lista ordenada com `insort` acha o lugar em O(log n), mas deslocar os itens custa O(n)."
12 = "Uma trava global: um `jogar` roda de cada vez, diferente da skip list."
29 = "As chaves já estão em ordem: o top 3 é andar de trás para a frente."
```

```go name=placar.go
package main

import (
	"fmt"
	"slices"
	"sync"
)

type placar struct {
	mu sync.Mutex
	// pontos sempre em ordem
	pontos []int
	nomes  map[int]string
}

func (b *placar) registrar(nome string, pts int) {
	b.mu.Lock()
	defer b.mu.Unlock()
	i, _ := slices.BinarySearch(b.pontos, pts)
	b.pontos = slices.Insert(b.pontos, i, pts)
	b.nomes[pts] = nome
}

func (b *placar) mostrar(pontos []int) []string {
	var out []string
	for _, p := range pontos {
		out = append(out, fmt.Sprintf("%d=%s", p, b.nomes[p]))
	}
	return out
}

func main() {
	quadro := &placar{nomes: map[int]string{}}
	jogadas := map[string]int{"ana": 870,
		"bia": 640, "caio": 910, "davi": 455,
		"eva": 780, "fabio": 720, "gil": 505}
	var wg sync.WaitGroup
	for nome, pts := range jogadas {
		wg.Go(func() { quadro.registrar(nome, pts) })
	}
	wg.Wait() // espera todas as goroutines

	p := quadro.pontos
	top := slices.Clone(p[len(p)-3:])
	slices.Reverse(top)
	fmt.Println("top 3:", quadro.mostrar(top))
	baixo, _ := slices.BinarySearch(p, 600)
	alto, _ := slices.BinarySearch(p, 801)
	fmt.Println("de 600 a 800:", quadro.mostrar(p[baixo:alto]))
	fmt.Println("abaixo de 600:", quadro.mostrar(p[:baixo]))
	i, _ := slices.BinarySearch(p, 700)
	fmt.Println("1º acima de 700:", p[i])
}
```

```output
top 3: [910=caio 870=ana 780=eva]
de 600 a 800: [640=bia 720=fabio 780=eva]
abaixo de 600: [455=davi 505=gil]
1º acima de 700: 720
```

```notes
10 = "A stdlib do Go não tem skip list nem mapa ordenado: uma fatia ordenada mais um map. Achar o lugar é O(log n), mas `slices.Insert` desloca itens: O(n)."
39 = "Sete goroutines gravam, mas o `Mutex` deixa um `registrar` rodar de cada vez: aqui a trava é global, ao contrário da skip list."
44 = "Os pontos já estão em ordem: o top 3 são os três últimos, invertidos."
```

```typescript name=placar.ts
import { setImmediate } from "node:timers/promises";

// pontos em ordem, e pontos -> jogador
const ordem: number[] = [];
const nomes = new Map<number, string>();

// primeira posicao com `pontos` ou mais
function posicao(pontos: number): number {
  let baixo = 0;
  let alto = ordem.length;
  while (baixo < alto) {
    const meio = (baixo + alto) >> 1;
    if (ordem[meio] < pontos) baixo = meio + 1;
    else alto = meio;
  }
  return baixo;
}

async function jogar(nome: string, pontos: number) {
  await setImmediate(); // a pontuacao chega depois
  ordem.splice(posicao(pontos), 0, pontos);
  nomes.set(pontos, nome);
}

const jogadas = Object.entries({ ana: 870, bia: 640, caio: 910,
  davi: 455, eva: 780, fabio: 720, gil: 505 });
await Promise.all(jogadas.map(([nome, pts]) => jogar(nome, pts)));

const mostrar = (lista: number[]) =>
  lista.map((p) => `${p}=${nomes.get(p)}`).join(" ");

console.log("top 3:", mostrar(ordem.slice(-3).reverse()));
console.log("600 a 800:",
  mostrar(ordem.slice(posicao(600), posicao(801))));
console.log("abaixo de 600:", mostrar(ordem.slice(0, posicao(600))));
console.log("1o acima de 700:", ordem[posicao(700)]);
```

```output
top 3: 910=caio 870=ana 780=eva
600 a 800: 640=bia 720=fabio 780=eva
abaixo de 600: 455=davi 505=gil
1o acima de 700: 720
```

```notes
4 = "Sem skip list embutida: array ordenado. `splice` desloca itens, O(n)."
27 = "Uma thread: corrida exige `await` entre os passos. Aqui não há, sem lock."
32 = "Top 3: os três últimos, invertidos."
```

```kotlin name=placar.kt
import java.util.concurrent.ConcurrentSkipListMap
import java.util.concurrent.Executors

fun main() {
    // pontos -> jogador, sempre em ordem
    val placar = ConcurrentSkipListMap<Int, String>()
    val jogadas = mapOf(
        "ana" to 870, "bia" to 640, "caio" to 910,
        "davi" to 455, "eva" to 780, "fabio" to 720,
        "gil" to 505,
    )
    Executors.newVirtualThreadPerTaskExecutor().use { pool ->
        for ((nome, pts) in jogadas) {
            pool.submit { placar[pts] = nome }
        }
    } // o close() espera todas as threads

    println("top 3: ${placar.descendingMap().entries.take(3)}")
    println("de 600 a 800: ${placar.subMap(600, true, 800, true)}")
    println("abaixo de 600: ${placar.headMap(600)}")
    println("1º acima de 700: ${placar.ceilingKey(700)}")
}
```

```output
top 3: [910=caio, 870=ana, 780=eva]
de 600 a 800: {640=bia, 720=fabio, 780=eva}
abaixo de 600: {455=davi, 505=gil}
1º acima de 700: 720
```

```notes
6 = "A skip list do JDK, usada como está: ordenada e segura para várias threads. Inserir e buscar custam O(log n) esperado."
14 = "Sete threads virtuais gravam ao mesmo tempo, sem trava global. Cada put só mexe nos vizinhos do novo nó."
18 = "O mapa já está em ordem: o top 3 é andar de trás para a frente."
```

```panel
kind = "list"
track = "java"
title = "Qual mapa ordenado em Java"
items = [
  "Uma thread: `TreeMap`, árvore rubro-negra.",
  "Várias threads: `ConcurrentSkipListMap`.",
  "`Collections.synchronizedSortedMap(new TreeMap<>())` trava o mapa inteiro a cada chamada.",
  "O JDK (Java Development Kit, Kit de Desenvolvimento Java) não tem árvore rubro-negra concorrente.",
]
```

# Mais fundo: o que o entrevistador cava

- Série temporal numa LSM: partição por sensor e balde de tempo, para nenhuma partição crescer sem limite.
- Se a compactação fica atrás da escrita, os SSTables se acumulam e o p99 de leitura sobe; vigio compactações pendentes e SSTables por leitura.
- Size-tiered economiza escrita; leveled economiza leitura e espaço.
- Apagar dado velho é TTL com compactação por janela de tempo, ou partição por tempo, nunca DELETE linha a linha.

## incidente-p99.log

{{quiz:c5-incident-1}}

## compactacao.md

```md
# Compactação: a conta que a LSM adiou
- **Size-tiered**: junta arquivos de tamanho parecido num maior.
- **Leveled**: níveis sem chaves repetidas entre arquivos, cada um ~10x maior que o anterior.
- A compactação disputa disco e CPU (Central Processing Unit, Unidade Central de Processamento): daí picos de latência.
- Apagar o que venceu: **TTL** (Time To Live, Tempo de Vida) na escrita + compactação por **janela de tempo**.
- Série temporal: partição = sensor + dia, para nenhuma partição crescer sem limite.
- Rank no Redis: cada ponteiro guarda o **span**, quantos nós pula. Somando os spans da descida, o ZRANK sai em O(log n).
```

```notes
5 = "Quando tudo num arquivo venceu, o arquivo inteiro sai, sem regravar. Outra saída: partição por tempo e drop da partição."
```

```panel
kind = "table"
title = "Tiered economiza escrita; leveled, leitura e espaço"
header = ["", "Size-tiered", "Leveled"]
rows = [
  ["amplificação de escrita", "menor", "maior"],
  ["arquivos por leitura", "vários", "cerca de um por nível"],
  ["espaço", "folga temporária grande", "pouco lixo"],
  ["bom para", "escrita pesada", "leitura e espaço"],
]
```
