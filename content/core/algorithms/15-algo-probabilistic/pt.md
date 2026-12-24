+++
title = "Estruturas probabilísticas de fluxo"
npc = "Vidente Bruma"
hello = [
  "Não conto cada grão que cai na ampulheta da torre. São bilhões.",
  "Eu estimo. E sei exatamente para que lado e quanto posso errar.",
]
after = "Se o exato cabe na memória, use o exato. A névoa é só para o que não cabe."

[techniques.count-min]
name = "Count-Min Sketch"
desc = "Conta frequências com d linhas de w contadores e fica com o menor: erra só para mais, com memória fixa."

[techniques.bloom-filter]
name = "Filtro de Bloom"
desc = "Responde \"já vi?\" com poucos bits por item: o \"não\" é certo, o \"sim\" é talvez e vai ao banco confirmar."

[techniques.hyperloglog]
name = "HyperLogLog"
desc = "Estima quantos distintos com cerca de 12 KB; para juntar dias, une os registradores pelo máximo em vez de somar contagens."
+++

# Contar com memória fixa: Count-Min Sketch

- Count-Min Sketch: d linhas de w contadores, uma função hash por linha. Somar põe +1 numa célula de cada linha; estimar pega a menor das d.
- Colisões só somam, então ele erra só para mais, nunca para menos.
- w = ⌈e/ε⌉ diminui o tamanho do erro (ε·N); d = ⌈ln(1/δ)⌉ diminui a chance de passar dele. ε = 0,1% e δ = 1% dão 5 × 2.719 contadores, uns 100 KB, para mil ou um bilhão de chaves.
- O erro é absoluto: some nos itens pesados e pode dobrar os raros. Serve para achar os pesados, não para medir os leves.

## ideia.md

```md
# Quantas vezes isso apareceu? Sem guardar as chaves
- Uma tabela de **d linhas × w colunas** de contadores, uma função hash por linha.
- **Somar**: +1 na célula do item em cada linha. **Estimar**: a menor das d células.
- Como urnas de gavetas compartilhadas: as gavetas podem ter intrusos; a menor é a mais honesta.
- Colisão só soma: erra **para mais, nunca para menos**.
- **w = ⌈e/ε⌉** e **d = ⌈ln(1/δ)⌉**: passa de ε·N (N = total de eventos) com chance de no máximo δ.
```

```notes
6 = "e ≈ 2,718; ln(1/0,01) ≈ 4,6, então 5 linhas."
```

```panel
kind = "table"
title = "O que cada dimensão faz"
caption = "Na página: 5 × 2.719 = 13.595 contadores contra 47.496 chaves de um mapa exato."
header = ["Dimensão", "Efeito"]
rows = [
  ["w (colunas)", "tamanho do erro: ε·N"],
  ["d (linhas)", "chance δ de passar dele"],
  ["memória", "w × d contadores"],
]
```

## CountMin.java

```java
import java.util.*;

public class CountMin {
    static final int D = 3, W = 8; // 3 x 8
    static final int[] SEM = {11, 23, 47};
    static final long[][] t = new long[D][W];

    static int pos(int l, String k) {
        int h = (k.hashCode() ^ SEM[l]) * 0x9E3779B1;
        return Math.floorMod(h ^ (h >>> 15), W);
    }
    static void somar(String k) {
        for (int l = 0; l < D; l++) t[l][pos(l, k)]++;
    }
    static long estimar(String k) {
        long m = Long.MAX_VALUE;
        for (int l = 0; l < D; l++)
            m = Math.min(m, t[l][pos(l, k)]);
        return m;
    }

    public static void main(String[] a) {
        String fluxo = "get get post get put get post"
            + " del get patch get post head opt";
        var real = new TreeMap<String, Integer>();
        for (String k : fluxo.split(" ")) {
            somar(k);
            real.merge(k, 1, Integer::sum);
        }
        real.forEach((k, v) -> System.out.printf(
            "%-6s real %d  estimado %d%n",
            k, v, estimar(k)));
    }
}
```

```output
del    real 1  estimado 1
get    real 6  estimado 6
head   real 1  estimado 4
opt    real 1  estimado 2
patch  real 1  estimado 1
post   real 3  estimado 4
put    real 1  estimado 1
```

```notes
4 = "8 colunas é pouco de propósito: assim as colisões aparecem."
18 = "Toda célula do item tem o real mais os intrusos. A menor é a que teve menos intrusos."
30 = "head: real 1, estimado 4. O raro é quem mais sofre."
```

```rust name=contagem_min.rs
use std::collections::BTreeMap;

const D: usize = 3;
const W: usize = 8; // 3 x 8
const SEM: [u32; D] = [11, 23, 47];

fn pos(l: usize, k: &str) -> usize {
    let mut h: u32 = 0x811c9dc5 ^ SEM[l];
    for b in k.bytes() {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    h = h.wrapping_mul(0x9E3779B1);
    ((h ^ (h >> 15)) % W as u32) as usize
}

fn somar(t: &mut [[u64; W]; D], k: &str) {
    for l in 0..D {
        t[l][pos(l, k)] += 1;
    }
}

fn estimar(t: &[[u64; W]; D], k: &str) -> u64 {
    let mut m = u64::MAX;
    for l in 0..D {
        m = m.min(t[l][pos(l, k)]);
    }
    m
}

fn main() {
    let fluxo = "get get post get put get post del get patch get post head opt";
    let mut t = [[0u64; W]; D];
    let mut real = BTreeMap::new();
    for k in fluxo.split(' ') {
        somar(&mut t, k);
        *real.entry(k).or_insert(0) += 1;
    }
    for (k, v) in &real {
        println!("{:<6} real {}  estimado {}", k, v, estimar(&t, k));
    }
}
```

```output
del    real 1  estimado 2
get    real 6  estimado 7
head   real 1  estimado 1
opt    real 1  estimado 1
patch  real 1  estimado 2
post   real 3  estimado 3
put    real 1  estimado 1
```

```notes
4 = "8 colunas é pouco de propósito: assim as colisões aparecem."
25 = "Toda célula do item tem o real mais os intrusos. A menor é a que teve menos intrusos."
39 = "del: real 1, estimado 2. O raro é quem mais sofre: +1 dobra a contagem dele."
```

```python name=contagem_min.py
from collections import Counter
from hashlib import blake2b

D, W = 3, 8  # 3 x 8
SEM = [19, 20, 21]  # uma por linha
tabela = [[0] * W for _ in range(D)]


def celula(linha, k):
    # hash() de str muda a cada execução; blake2b não
    digest = blake2b(k.encode(), salt=bytes([SEM[linha]])).digest()
    return int.from_bytes(digest[:4]) % W


def somar(k):
    for linha, contadores in enumerate(tabela):
        contadores[celula(linha, k)] += 1


def estimar(k):
    return min(contadores[celula(linha, k)]
               for linha, contadores in enumerate(tabela))


fluxo = ("get get post get put get post"
          " del get patch get post head opt").split()
for k in fluxo:
    somar(k)
for k, n in sorted(Counter(fluxo).items()):
    print(f"{k:<6} real {n}  estimado {estimar(k)}")
```

```output
del    real 1  estimado 1
get    real 6  estimado 6
head   real 1  estimado 1
opt    real 1  estimado 1
patch  real 1  estimado 1
post   real 3  estimado 3
put    real 1  estimado 4
```

```notes
4 = "Só 8 colunas, para haver colisão."
21 = "A menor célula tem menos intrusos."
30 = "put: o raro é quem sofre."
```

```go name=contagem_min.go
package main

import (
	"crypto/sha256"
	"encoding/binary"
	"fmt"
	"maps"
	"slices"
	"strings"
)

const d, w = 3, 8 // 3 x 8

var sem = [d]byte{5, 17, 41}
var t [d][w]uint64

func pos(l int, k string) int {
	// o hash do maphash muda a cada execucao; o do sha256 nao
	soma := sha256.Sum256(append([]byte{sem[l]}, k...))
	return int(binary.BigEndian.Uint32(soma[:]) % w)
}

func somar(k string) {
	for l := range d {
		t[l][pos(l, k)]++
	}
}

func estimar(k string) uint64 {
	m := t[0][pos(0, k)]
	for l := 1; l < d; l++ {
		m = min(m, t[l][pos(l, k)])
	}
	return m
}

func main() {
	fluxo := "get get post get put get post" +
		" del get patch get post head opt"
	reais := map[string]uint64{}
	for k := range strings.FieldsSeq(fluxo) {
		somar(k)
		reais[k]++
	}
	for _, k := range slices.Sorted(maps.Keys(reais)) {
		fmt.Printf("%-6s real %d  estimado %d\n",
			k, reais[k], estimar(k))
	}
}
```

```output
del    real 1  estimado 1
get    real 6  estimado 6
head   real 1  estimado 2
opt    real 1  estimado 1
patch  real 1  estimado 2
post   real 3  estimado 3
put    real 1  estimado 1
```

```notes
12 = "Só 8 colunas, para haver colisão."
32 = "A menor célula tem menos intrusos."
46 = "head: real 1, estimado 2."
```

```typescript name=contagem-min.ts
import { createHash } from "node:crypto";

const PROFUNDIDADE = 3, LARGURA = 8; // 3 x 8
const linhas = Array.from(
  { length: PROFUNDIDADE }, () => new Uint32Array(LARGURA));

// uma função hash por linha: o número da linha entra no digest
const coluna = (linha: number, chave: string): number =>
  createHash("sha256").update(`${linha}:${chave}`)
    .digest().readUInt32BE(0) % LARGURA;

function somar(chave: string): void {
  linhas.forEach((contadores, linha) =>
    contadores[coluna(linha, chave)]++);
}

const estimar = (chave: string): number =>
  Math.min(...linhas.map(
    (contadores, linha) => contadores[coluna(linha, chave)]));

const fluxo = ("get get post get put get post" +
  " del get patch get post head opt").split(" ");
const reais = new Map<string, number>();
for (const chave of fluxo) {
  somar(chave);
  reais.set(chave, (reais.get(chave) ?? 0) + 1);
}
for (const [chave, n] of [...reais].sort()) {
  console.log(`${chave.padEnd(6)} real ${n}  estimado ${estimar(chave)}`);
}
```

```output
del    real 1  estimado 3
get    real 6  estimado 6
head   real 1  estimado 1
opt    real 1  estimado 1
patch  real 1  estimado 1
post   real 3  estimado 3
put    real 1  estimado 1
```

```notes
3 = "Só 8 colunas, para haver colisão."
19 = "A menor célula tem menos intrusos."
29 = "del: real 1, estimado 3."
```

```kotlin name=contagem_min.kt
const val D = 3
const val W = 8 // 3 x 8
val SEMENTES = intArrayOf(11, 23, 47)
val tabela = Array(D) { LongArray(W) }

fun pos(linha: Int, chave: String): Int {
    val h = (chave.hashCode() xor SEMENTES[linha]) * 0x9E3779B1.toInt()
    return (h xor (h ushr 15)).mod(W)
}

fun somar(chave: String) {
    for (linha in 0 until D) tabela[linha][pos(linha, chave)]++
}

fun estimar(chave: String): Long =
    (0 until D).minOf { tabela[it][pos(it, chave)] }

fun main() {
    val fluxo = "get get post get put get post" +
        " del get patch get post head opt"
    val chaves = fluxo.split(" ")
    chaves.forEach(::somar)
    val reais = chaves.groupingBy { it }.eachCount()
    for ((chave, n) in reais.toSortedMap())
        println("%-6s real %d  estimado %d"
            .format(chave, n, estimar(chave)))
}
```

```output
del    real 1  estimado 1
get    real 6  estimado 6
head   real 1  estimado 4
opt    real 1  estimado 2
patch  real 1  estimado 1
post   real 3  estimado 4
put    real 1  estimado 1
```

```notes
2 = "8 colunas é pouco de propósito: assim as colisões aparecem."
16 = "Toda célula do item tem o real mais os intrusos. A menor é a que teve menos intrusos."
25 = "head: real 1, estimado 4. O raro é quem mais sofre."
```

```panel
kind = "bars"
title = "Erro na página (1 milhão de acessos)"
caption = "O mesmo erro absoluto, uns 100 a mais. Pesos opostos."
unit = "%"
items = [
  { label = "rota-0", value = 0.1, color = "ok", text = "87.342 → 87.445 (+0,1%)" },
  { label = "rota-1000", value = 98.0, color = "erro", text = "103 → 204 (+98%)" },
]
```

## incidente-ratelimit.log

{{quiz:c1-incident-1}}

# Os mais frequentes num fluxo sem fim

- Com uma lista finita, o top-k é exato: o HashMap conta e um heap de mínimo de tamanho k guarda os k maiores, em O(n log k).
- Num fluxo sem fim o HashMap cresce sem limite: limito o tempo com janelas e o espaço com Space-Saving, ou com Count-Min e um heap.
- Space-Saving: k contadores. Item novo sem vaga tira o menor (m) e entra com m + 1, anotando m como erro. contagem − erro ≤ real ≤ contagem.
- Todo item acima de N/k está no mural. Para mostrar um top 10, uso centenas de contadores.
- Top-k locais não se somam: a rota que é a 11ª em todas as máquinas pode ser a 1ª no total. Mesclo os resumos inteiros e só no fim tiro o top.

## ideia.md

```md
# Top-k: do exato ao fluxo
- **Lista finita**: HashMap conta, heap de mínimo de tamanho k guarda os k maiores. O(n log k).
- **Fluxo sem fim**: o HashMap cresce sem limite. Janela limita o tempo; **Space-Saving**, o espaço.
- É um mural com k vagas: quem está nele ganha um risquinho a cada pedido.
- Novo e sem vaga: sai o de menor contagem m, e o novo entra com **m + 1**, erro anotado m.
- **Garantia**: todo item acima de N/k está no mural. Abaixo disso, a cauda longa engana.
```

```notes
2 = "Com várias máquinas, um nó central junta os resumos. O corte do top vale só no fim: quem é 11º em todas some das listas locais."
5 = "Herdar m + 1 é pessimista de propósito: o item pesado que chega tarde não fica preso atrás dos antigos."
```

```panel
kind = "bars"
title = "Top 10 certos em 1 milhão de acessos (página)"
caption = "Com 20, itens de passagem herdaram contagens e subiram ao topo."
items = [
  { label = "20 contadores", value = 5.0, color = "erro", text = "5 de 10 · N/k = 50.000" },
  { label = "200 contadores", value = 10.0, color = "ok", text = "10 de 10 · N/k = 5.000" },
]
```

## SpaceSaving.java

```java
import java.util.*;

public class SpaceSaving {
    static final int K = 3; // vagas no mural
    // item -> {contagem, erro}
    static Map<String, long[]> c = new HashMap<>();

    static void add(String x) {
        long[] v = c.get(x);
        if (v != null) { v[0]++; return; }
        if (c.size() < K) {
            c.put(x, new long[]{1, 0});
            return;
        }
        String menor = null;
        long min = Long.MAX_VALUE;
        for (var e : c.entrySet())
            if (e.getValue()[0] < min) {
                min = e.getValue()[0];
                menor = e.getKey();
            }
        c.remove(menor);
        c.put(x, new long[]{min + 1, min});
    }

    public static void main(String[] a) {
        String fluxo = "cafe pao cafe suco cafe pao"
            + " cafe suco cafe pao cafe"
            + " bolo torta cha";
        var real = new HashMap<String, Integer>();
        for (String x : fluxo.split(" ")) {
            add(x);
            real.merge(x, 1, Integer::sum);
        }
        c.forEach((x, v) -> System.out.printf(
            "%-5s %d (erro ≤ %d) · real %d%n",
            x, v[0], v[1], real.get(x)));
    }
}
```

```output
torta 4 (erro ≤ 3) · real 1
cafe  6 (erro ≤ 0) · real 6
cha   4 (erro ≤ 3) · real 1
```

```notes
23 = "torta entrou com 4 e erro 3: o real fica entre 4 − 3 = 1 e 4."
```

```rust name=espaco_poupado.rs
use std::collections::BTreeMap;

const K: usize = 3; // vagas no mural

// item -> (contagem, erro)
fn add(c: &mut BTreeMap<String, (u64, u64)>, x: &str) {
    if let Some(v) = c.get_mut(x) {
        v.0 += 1;
        return;
    }
    if c.len() < K {
        c.insert(x.to_string(), (1, 0));
        return;
    }
    let mut menor = String::new();
    let mut min = u64::MAX;
    for (k, v) in c.iter() {
        if v.0 < min {
            min = v.0;
            menor = k.clone();
        }
    }
    c.remove(&menor);
    c.insert(x.to_string(), (min + 1, min));
}

fn main() {
    let fluxo = "cafe pao cafe suco cafe pao cafe suco cafe pao cafe bolo torta cha";
    let mut c = BTreeMap::new();
    let mut real: BTreeMap<&str, u64> = BTreeMap::new();
    for x in fluxo.split(' ') {
        add(&mut c, x);
        *real.entry(x).or_insert(0) += 1;
    }
    for (x, v) in &c {
        println!("{:<5} {} (erro <= {}) - real {}", x, v.0, v.1, real[x.as_str()]);
    }
}
```

```output
cafe  6 (erro <= 0) - real 6
cha   4 (erro <= 3) - real 1
torta 4 (erro <= 3) - real 1
```

```notes
24 = "torta entrou com 4 e erro 3: o real fica entre 4 − 3 = 1 e 4."
```

```python name=espaco_poupado.py
from collections import Counter

K = 3  # vagas no mural
mural = {}  # item -> (contagem, erro)


def somar(x):
    if x in mural:
        contagem, erro = mural[x]
        mural[x] = (contagem + 1, erro)
    elif len(mural) < K:
        mural[x] = (1, 0)
    else:
        menor = min(mural, key=lambda x: mural[x][0])
        baixo, _ = mural.pop(menor)
        mural[x] = (baixo + 1, baixo)


fluxo = ("cafe pao cafe suco cafe pao"
          " cafe suco cafe pao cafe"
          " bolo torta cha").split()
for x in fluxo:
    somar(x)
real = Counter(fluxo)
for x, (contagem, erro) in sorted(mural.items()):
    print(f"{x:<5} {contagem} (erro <= {erro})"
          f" - real {real[x]}")
```

```output
cafe  6 (erro <= 0) - real 6
cha   4 (erro <= 3) - real 1
torta 4 (erro <= 3) - real 1
```

```notes
16 = "torta entrou com 4 e erro 3: o real fica entre 4 − 3 = 1 e 4."
```

```go name=espaco_poupado.go
package main

import (
	"cmp"
	"fmt"
	"slices"
	"strings"
)

const k = 3 // vagas no mural

type vaga struct {
	item        string
	conta, erro int
}

// slice, e nao map: empates saem iguais a cada execucao
var mural []vaga

func somar(x string) {
	for i := range mural {
		if mural[i].item == x {
			mural[i].conta++
			return
		}
	}
	if len(mural) < k {
		mural = append(mural, vaga{item: x, conta: 1})
		return
	}
	menor := 0
	for i, s := range mural {
		if s.conta < mural[menor].conta {
			menor = i
		}
	}
	m := mural[menor].conta
	mural[menor] = vaga{item: x, conta: m + 1, erro: m}
}

func main() {
	fluxo := "cafe pao cafe suco cafe pao" +
		" cafe suco cafe pao cafe" +
		" bolo torta cha"
	reais := map[string]int{}
	for x := range strings.FieldsSeq(fluxo) {
		somar(x)
		reais[x]++
	}
	slices.SortFunc(mural, func(a, b vaga) int {
		return cmp.Compare(a.item, b.item)
	})
	for _, s := range mural {
		fmt.Printf("%-6s %d (erro <= %d) - real %d\n",
			s.item, s.conta, s.erro, reais[s.item])
	}
}
```

```output
cafe   6 (erro <= 0) - real 6
cha    4 (erro <= 3) - real 1
torta  4 (erro <= 3) - real 1
```

```notes
38 = "torta entrou com 4 e erro 3: o real fica entre 4 − 3 = 1 e 4."
```

```typescript name=espaco-poupado.ts
const VAGAS = 3; // vagas no mural

type Marca = { contagem: number; erro: number };
const mural = new Map<string, Marca>();

function somar(item: string): void {
  const marca = mural.get(item);
  if (marca) {
    marca.contagem++;
  } else if (mural.size < VAGAS) {
    mural.set(item, { contagem: 1, erro: 0 });
  } else {
    // sai o menor; a contagem dele vira o erro de quem chega
    const [menor, { contagem }] = [...mural]
      .reduce((baixo, outro) =>
        outro[1].contagem < baixo[1].contagem ? outro : baixo);
    mural.delete(menor);
    mural.set(item, { contagem: contagem + 1, erro: contagem });
  }
}

const fluxo = ("cafe pao cafe suco cafe pao" +
  " cafe suco cafe pao cafe" +
  " bolo torta cha").split(" ");
fluxo.forEach(somar);
const reais = Map.groupBy(fluxo, (item) => item);
for (const [item, { contagem, erro }] of [...mural].sort()) {
  console.log(`${item.padEnd(5)} ${contagem} (erro ≤ ${erro})` +
    ` · real ${reais.get(item)?.length}`);
}
```

```output
cafe  6 (erro ≤ 0) · real 6
cha   4 (erro ≤ 3) · real 1
torta 4 (erro ≤ 3) · real 1
```

```notes
18 = "torta entrou com 4 e erro 3: o real fica entre 4 − 3 = 1 e 4."
```

```kotlin name=espaco_poupado.kt
const val VAGAS = 3 // vagas no mural

class Marca(var contagem: Long, val erro: Long = 0)

val mural = HashMap<String, Marca>()

fun somar(item: String) {
    val marca = mural[item]
    when {
        marca != null -> marca.contagem++
        mural.size < VAGAS -> mural[item] = Marca(1)
        else -> {
            // sai o menor; a contagem dele vira o erro
            val (menor, baixo) = mural.entries
                .minBy { it.value.contagem }
            mural.remove(menor)
            mural[item] = Marca(baixo.contagem + 1, baixo.contagem)
        }
    }
}

fun main() {
    val fluxo = ("café pão café suco café pão" +
        " café suco café pão café" +
        " bolo torta chá").split(" ")
    fluxo.forEach(::somar)
    val reais = fluxo.groupingBy { it }.eachCount()
    for ((item, marca) in mural)
        println("%-6s %d (erro ≤ %d) · real %d".format(
            item, marca.contagem, marca.erro, reais[item]))
}
```

```output
torta  4 (erro ≤ 3) · real 1
chá    4 (erro ≤ 3) · real 1
café   6 (erro ≤ 0) · real 6
```

```notes
17 = "torta entrou com 4 e erro 3: o real fica entre 4 − 3 = 1 e 4."
```

```panel
kind = "list"
title = "Quem tem garantia"
items = [
  "N = 14 e k = 3: N/k ≈ 4,7.",
  "`cafe` (6) passa de 4,7: garantido, e certo.",
  "`pao` (3) não passa: saiu, e itens de passagem ocuparam o mural.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Uma amostra justa sem saber o tamanho

- Amostragem de reservatório (algoritmo R): guardo os k primeiros; o i-ésimo item, contando de 1, entra com chance k/i no lugar de um sorteado.
- No fim, cada item está na amostra com chance exata k/n, sem conhecer n, numa passada e com memória O(k).
- Prova: entra com k/i, sobrevive a cada item j seguinte com (j−1)/j, e o produto dá k/n.
- Uso em amostras de logs, traces e linhas para análise. Amostra não conta nada: não substitui um resumo.

## ideia.md

```md
# 10 fotos de uma viagem sem data para acabar
- Guarde as k primeiras. Na foto i, jogue um dado de i faces: saiu de 1 a k, ela troca a foto daquela posição.
- O i-ésimo item entra com chance **k/i**: no começo quase todos, no fim é raro.
- No fim, cada um tem chance **k/n**, sem saber n. Uma passada, memória **O(k)**.
- Uso: amostras de logs, traces e linhas para análise.
```

```panel
kind = "flow"
title = "A prova"
steps = [
  "entra: k/i",
  "sobrevive ao i+1: i/(i+1)",
  "... ao n: (n−1)/n",
  "produto: k/n",
]
```

## Reservatorio.java

```java
import java.util.*;

public class Reservatorio {
    // k itens uniformes de um fluxo de n itens
    static int[] reservatorio(int n, int k,
                              Random r) {
        int[] res = new int[k];
        for (int i = 0; i < n; i++) {
            if (i < k) res[i] = i;
            else {
                int j = r.nextInt(i + 1);
                if (j < k) res[j] = i;
            }
        }
        return res;
    }

    public static void main(String[] a) {
        var r = new Random(2026);
        long[] vezes = new long[100];
        for (int i = 0; i < 200_000; i++)
            for (int x : reservatorio(100, 10, r))
                vezes[x]++;
        System.out.println("esperado: 20000 cada");
        System.out.println("menor: " + Arrays
            .stream(vezes).min().getAsLong());
        System.out.println("maior: " + Arrays
            .stream(vezes).max().getAsLong());
        System.out.println("1º item: " + vezes[0]
            + " · último: " + vezes[99]);
    }
}
```

```output
esperado: 20000 cada
menor: 19652
maior: 20297
1º item: 19893 · último: 20032
```

```notes
11 = "i começa em 0: sortear entre i + 1 posições é o mesmo k/i contando de 1."
29 = "O 1º e o último têm a mesma chance: é isso que \"uniforme\" quer dizer."
```

```rust name=reservatorio.rs
// gerador pseudoaleatorio com semente fixa (xorshift64)
struct Gerador(u64);

impl Gerador {
    fn proximo(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    // inteiro em 0..n
    fn ate(&mut self, n: usize) -> usize {
        (self.proximo() % n as u64) as usize
    }
}

// k itens uniformes de um fluxo de n itens
fn reservatorio(n: usize, k: usize, r: &mut Gerador) -> Vec<usize> {
    let mut res = vec![0; k];
    for i in 0..n {
        if i < k {
            res[i] = i;
        } else {
            let j = r.ate(i + 1);
            if j < k {
                res[j] = i;
            }
        }
    }
    res
}

fn main() {
    let mut r = Gerador(2026);
    let mut vezes = [0u64; 100];
    for _ in 0..200_000 {
        for x in reservatorio(100, 10, &mut r) {
            vezes[x] += 1;
        }
    }
    println!("esperado: 20000 cada");
    println!("menor: {}", vezes.iter().min().unwrap());
    println!("maior: {}", vezes.iter().max().unwrap());
    println!("1o item: {} - ultimo: {}", vezes[0], vezes[99]);
}
```

```output
esperado: 20000 cada
menor: 19705
maior: 20327
1o item: 20186 - ultimo: 20095
```

```notes
24 = "i começa em 0: sortear entre i + 1 posições é o mesmo k/i contando de 1."
44 = "O 1º e o último têm a mesma chance: é isso que \"uniforme\" quer dizer."
```

```python name=reservatorio.py
import random
from collections import Counter
from itertools import islice


def reservatorio(fluxo, k, rng):
    """k itens uniformes de um fluxo de tamanho desconhecido"""
    itens = iter(fluxo)
    amostra = list(islice(itens, k))
    for i, item in enumerate(itens, start=k):
        j = rng.randrange(i + 1)
        if j < k:
            amostra[j] = item
    return amostra


rng = random.Random(2026)
vezes = Counter()
for _ in range(20_000):
    vezes.update(reservatorio(range(100), 10, rng))
print("esperado: 2000 cada")
print("menor:", min(vezes.values()))
print("maior:", max(vezes.values()))
print(f"1o item: {vezes[0]} - ultimo: {vezes[99]}")
```

```output
esperado: 2000 cada
menor: 1904
maior: 2116
1o item: 1947 - ultimo: 2003
```

```notes
11 = "i começa em 0: sortear entre i + 1 posições é o mesmo k/i contando de 1."
24 = "O 1º e o último têm a mesma chance: é isso que \"uniforme\" quer dizer."
```

```go name=reservatorio.go
package main

import (
	"fmt"
	"math/rand/v2"
	"slices"
)

// k itens uniformes de um fluxo de n itens
func reservatorio(n, k int, r *rand.Rand) []int {
	res := make([]int, k)
	for i := range n {
		if i < k {
			res[i] = i
		} else if j := r.IntN(i + 1); j < k {
			res[j] = i
		}
	}
	return res
}

func main() {
	r := rand.New(rand.NewPCG(2026, 0))
	var vezes [100]int
	for range 200_000 {
		for _, x := range reservatorio(100, 10, r) {
			vezes[x]++
		}
	}
	fmt.Println("esperado: 20000 cada")
	fmt.Println("menor:", slices.Min(vezes[:]))
	fmt.Println("maior:", slices.Max(vezes[:]))
	fmt.Println("1o item:", vezes[0], "- ultimo:", vezes[99])
}
```

```output
esperado: 20000 cada
menor: 19604
maior: 20250
1o item: 20250 - ultimo: 19847
```

```notes
15 = "i começa em 0: sortear entre i + 1 posições é o mesmo k/i contando de 1."
33 = "O 1º e o último têm a mesma chance: é isso que \"uniforme\" quer dizer."
```

```typescript name=reservatorio.ts
// não há Math.random com semente: um gerador curto (mulberry32)
function gerador(semente: number) {
  return (limite: number): number => { // inteiro em 0..limite-1
    semente = (semente + 0x6d2b79f5) | 0;
    let x = Math.imul(semente ^ (semente >>> 15), semente | 1);
    x ^= x + Math.imul(x ^ (x >>> 7), x | 61);
    return Math.floor((((x ^ (x >>> 14)) >>> 0) / 2 ** 32) * limite);
  };
}

// k itens uniformes de um fluxo, sem saber o tamanho
function reservatorio<T>(fluxo: Iterable<T>, k: number,
                         ate: (limite: number) => number): T[] {
  const amostra: T[] = [];
  let vistos = 0;
  for (const item of fluxo) {
    if (vistos < k) amostra.push(item);
    else {
      const j = ate(vistos + 1);
      if (j < k) amostra[j] = item;
    }
    vistos++;
  }
  return amostra;
}

const ate = gerador(2026);
const ids = Array.from({ length: 100 }, (_, i) => i);
const vezes = ids.map(() => 0);
for (let rodada = 0; rodada < 200_000; rodada++) {
  for (const id of reservatorio(ids, 10, ate)) vezes[id]++;
}
console.log("esperado: 20000 cada");
console.log("menor:", Math.min(...vezes));
console.log("maior:", Math.max(...vezes));
console.log(`1º item: ${vezes[0]} · último: ${vezes[99]}`);
```

```output
esperado: 20000 cada
menor: 19750
maior: 20325
1º item: 19750 · último: 20013
```

```notes
19 = "Sortear entre vistos + 1 é o k/i de 1."
36 = "O 1º e o último têm a mesma chance: é isso que \"uniforme\" quer dizer."
```

```kotlin name=reservatorio.kt
import java.util.Random

// k itens uniformes de um fluxo de n itens
fun reservatorio(n: Int, k: Int, r: Random): IntArray {
    val amostra = IntArray(k) { it } // os k primeiros entram
    for (i in k until n) {
        val j = r.nextInt(i + 1)
        if (j < k) amostra[j] = i
    }
    return amostra
}

fun main() {
    val r = Random(2026)
    val vezes = LongArray(100)
    repeat(200_000) {
        for (x in reservatorio(100, 10, r)) vezes[x]++
    }
    println("esperado: 20000 cada")
    println("menor: ${vezes.min()}")
    println("maior: ${vezes.max()}")
    println("1º item: ${vezes.first()} · último: ${vezes.last()}")
}
```

```output
esperado: 20000 cada
menor: 19652
maior: 20297
1º item: 19893 · último: 20032
```

```notes
7 = "i começa em k: sortear entre i + 1 posições é o mesmo k/i contando de 1."
22 = "O 1º e o último têm a mesma chance: é isso que \"uniforme\" quer dizer."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Qual estrutura, e se o exato cabe

- Escolho pela pergunta: "já vi?" é Bloom; "quantos distintos?", HyperLogLog; "quantas vezes?", Count-Min; "quais os mais frequentes?", Space-Saving; "uma amostra", reservatório.
- Filtro de Bloom: o "não" é certo; o "sim" é talvez e vai ao banco. Num filtro padrão não dá para remover: reconstruo a partir do banco.
- HyperLogLog: uns 12 KB por chave no Redis, erro de ~0,8%. Junto dias pelo máximo de cada registrador (PFMERGE), nunca somando contagens.
- Decido pela conta: se o exato cabe (2 milhões de contadores são dezenas de MB), uso o exato, que não tem erro para explicar.

## ideia.md

```md
# Escolha pela pergunta, decida pela conta
- A pergunta escolhe a estrutura (tabela ao lado).
- **Bloom**: o "não" é certo; o "sim" é talvez, e vai ao banco confirmar.
- **HyperLogLog**: ~12 KB por chave, qualquer volume. Une pelo máximo de cada registrador.
- A conta de memória decide: estrutura probabilística é para quando o exato **não cabe**.
```

```notes
3 = "~10 bits por item para 1% de falso positivo. Zerar um bit apagaria outros nomes, então reconstrua."
4 = "No Redis: PFADD, PFCOUNT, PFMERGE."
```

```panel
kind = "table"
title = "Escolha pela pergunta"
header = ["Pergunta", "Estrutura", "Memória", "Como erra"]
rows = [
  ["\"Já vi?\"", "Bloom", "~10 bits por item", "falso positivo; nunca falso negativo"],
  ["\"Quantas vezes?\"", "Count-Min", "d × w contadores", "só para mais, até ε·N"],
  ["\"Os mais frequentes?\"", "Space-Saving", "k contadores", "infla; acima de N/k é garantido"],
  ["\"Quantos distintos?\"", "HyperLogLog", "~12 KB", "~0,8%, para os dois lados"],
  ["\"Uma amostra\"", "reservatório", "k itens", "é amostra, não resumo"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## incidente-repasse.txt

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Top 10 URLs a 1 milhão de eventos/s: por janela, Space-Saving com centenas de contadores ou Count-Min com heap; um resumo por nó, mesclado no centro; erro ~N/k, conferido em lote, offline.
- Mesclar: Count-Min soma célula a célula (mesmos d, w e sementes), Space-Saving soma contagens e erros, HyperLogLog fica com o máximo, Bloom faz OU bit a bit.
- Se contagem − erro de um item passa a contagem do 11º, ele está garantido no top 10; o resto é incerto. A conferência empírica é a contagem exata de uma janela, offline.
- O W-TinyLFU do Caffeine decide quem entra no cache com um Count-Min de 4 bits, dividido ao meio de tempos em tempos. O Redis Stack traz CMS, TOPK e BF prontos.

## Mesclar.java

```java
import java.util.*;

public class Mesclar {
    static final int D = 3, W = 8;

    static class CountMin {
        final long[][] t = new long[D][W];
        final int[] sem = new int[D];
        CountMin(long semente) {
            var r = new Random(semente);
            for (int l = 0; l < D; l++)
                sem[l] = r.nextInt() | 1;
        }
        int pos(int l, String k) {
            int h = k.hashCode() * sem[l];
            h ^= h >>> 16; h *= 0x45d9f3b;
            return Math.floorMod(h ^ (h >>> 16), W);
        }
        void add(String k) {
            for (int l = 0; l < D; l++)
                t[l][pos(l, k)]++;
        }
        long estimar(String k) {
            long m = Long.MAX_VALUE;
            for (int l = 0; l < D; l++)
                m = Math.min(m, t[l][pos(l, k)]);
            return m;
        }
        void mesclar(CountMin o) {
            for (int l = 0; l < D; l++)
                for (int c = 0; c < W; c++)
                    t[l][c] += o.t[l][c];
        }
    }

    public static void main(String[] a) {
        String[] fluxo = ("home busca home pagar"
            + " home login busca home carrinho"
            + " home busca pagar home ajuda")
            .split(" ");
        var unico = new CountMin(1);
        var m1 = new CountMin(1); // máquina 1
        var m2 = new CountMin(1); // máquina 2
        var m2x = new CountMin(2); // outra semente
        for (int i = 0; i < fluxo.length; i++) {
            unico.add(fluxo[i]);
            if (i % 2 == 0) m1.add(fluxo[i]);
            else {
                m2.add(fluxo[i]);
                m2x.add(fluxo[i]);
            }
        }
        var igual = new CountMin(1);
        igual.mesclar(m1); igual.mesclar(m2);
        var torto = new CountMin(1);
        torto.mesclar(m1); torto.mesclar(m2x);
        System.out.println(
            "rota   único mesmas outras");
        for (String k : List.of("home", "busca",
                "pagar", "ajuda"))
            System.out.printf("%-6s %5d %6d %6d%n", k,
                unico.estimar(k), igual.estimar(k),
                torto.estimar(k));
    }
}
```

```output
rota   único mesmas outras
home       6      6      4
busca      3      3      2
pagar      2      2      0
ajuda      1      1      0
```

```notes
32 = "Só vale com o mesmo d, o mesmo w e as mesmas funções hash."
44 = "Semente 2, outras funções hash: a soma junta células que não se correspondem, e pagar cai de 2 para 0."
```

```rust name=mesclar.rs
const D: usize = 3;
const W: usize = 8;

struct CountMin {
    t: [[u64; W]; D],
    sem: [u32; D],
}

impl CountMin {
    fn new(semente: u64) -> Self {
        let mut s = semente;
        let mut sem = [0u32; D];
        for x in sem.iter_mut() {
            // LCG: cada semente gera outras funcoes hash
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *x = (s >> 32) as u32 | 1;
        }
        CountMin { t: [[0; W]; D], sem }
    }
    fn pos(&self, l: usize, k: &str) -> usize {
        let mut h: u32 = 0;
        for b in k.bytes() {
            h = h.wrapping_mul(31).wrapping_add(b as u32);
        }
        h = h.wrapping_mul(self.sem[l]);
        h ^= h >> 16;
        h = h.wrapping_mul(0x45d9f3b);
        ((h ^ (h >> 16)) % W as u32) as usize
    }
    fn add(&mut self, k: &str) {
        for l in 0..D {
            let p = self.pos(l, k);
            self.t[l][p] += 1;
        }
    }
    fn estimar(&self, k: &str) -> u64 {
        let mut m = u64::MAX;
        for l in 0..D {
            m = m.min(self.t[l][self.pos(l, k)]);
        }
        m
    }
    fn mesclar(&mut self, o: &CountMin) {
        for l in 0..D {
            for c in 0..W {
                self.t[l][c] += o.t[l][c];
            }
        }
    }
}

fn main() {
    let fluxo: Vec<&str> = "home busca home pagar home login busca home carrinho home busca pagar home ajuda"
        .split(' ')
        .collect();
    let mut unico = CountMin::new(1);
    let mut m1 = CountMin::new(1); // maquina 1
    let mut m2 = CountMin::new(1); // maquina 2
    let mut m2x = CountMin::new(2); // outra semente
    for (i, k) in fluxo.iter().enumerate() {
        unico.add(k);
        if i % 2 == 0 {
            m1.add(k);
        } else {
            m2.add(k);
            m2x.add(k);
        }
    }
    let mut igual = CountMin::new(1);
    igual.mesclar(&m1);
    igual.mesclar(&m2);
    let mut torto = CountMin::new(1);
    torto.mesclar(&m1);
    torto.mesclar(&m2x);
    println!("rota   unico mesmas outras");
    for k in ["home", "busca", "pagar", "ajuda"] {
        println!(
            "{:<6} {:>5} {:>6} {:>6}",
            k,
            unico.estimar(k),
            igual.estimar(k),
            torto.estimar(k)
        );
    }
}
```

```output
rota   unico mesmas outras
home       6      6      4
busca      3      3      2
pagar      2      2      0
ajuda      1      1      1
```

```notes
46 = "Só vale com o mesmo d, o mesmo w e as mesmas funções hash."
74 = "Semente 2, outras funções hash: a soma junta células que não se correspondem, e pagar cai de 2 para 0."
```

```python name=mesclar.py
from hashlib import blake2b

D, W = 3, 8


class CountMin:
    def __init__(self, semente):
        self.semente = semente  # escolhe as funções hash
        self.tabela = [[0] * W for _ in range(D)]

    def celula(self, linha, k):
        salt = bytes([self.semente, linha])
        digest = blake2b(k.encode(), salt=salt).digest()
        return int.from_bytes(digest[:4]) % W

    def somar(self, k):
        for linha, contadores in enumerate(self.tabela):
            contadores[self.celula(linha, k)] += 1

    def estimar(self, k):
        return min(contadores[self.celula(linha, k)]
                   for linha, contadores in enumerate(self.tabela))

    def mesclar(self, outro):
        for meu, dele in zip(self.tabela, outro.tabela):
            meu[:] = [a + b for a, b in zip(meu, dele)]


fluxo = ("home busca home pagar home login busca"
          " home carrinho home busca pagar home ajuda").split()
unico = CountMin(1)
m1, m2 = CountMin(1), CountMin(1)  # duas máquinas
m2x = CountMin(2)  # outra semente
for k in fluxo:
    unico.somar(k)
for k in fluxo[::2]:
    m1.somar(k)
for k in fluxo[1::2]:
    m2.somar(k)
    m2x.somar(k)

igual, torto = CountMin(1), CountMin(1)
igual.mesclar(m1)
igual.mesclar(m2)
torto.mesclar(m1)
torto.mesclar(m2x)
print("rota   unico mesmas outras")
for k in ["home", "busca", "pagar", "ajuda"]:
    print(f"{k:<6} {unico.estimar(k):>5}"
          f" {igual.estimar(k):>6} {torto.estimar(k):>6}")
```

```output
rota   unico mesmas outras
home       6      6      4
busca      3      3      3
pagar      2      2      1
ajuda      1      1      0
```

```notes
26 = "Só vale com o mesmo d, o mesmo w e as mesmas funções hash."
33 = "Semente 2, outras funções hash: a soma junta células que não se correspondem, e pagar cai de 2 para 1."
```

```go name=mesclar.go
package main

import (
	"crypto/sha256"
	"encoding/binary"
	"fmt"
	"strings"
)

const d, w = 3, 8

type countMin struct {
	sem byte // escolhe as funcoes hash
	t   [d][w]uint64
}

func (c *countMin) pos(l int, k string) int {
	chave := append([]byte{c.sem, byte(l)}, k...)
	soma := sha256.Sum256(chave)
	return int(binary.BigEndian.Uint32(soma[:]) % w)
}

func (c *countMin) somar(k string) {
	for l := range d {
		c.t[l][c.pos(l, k)]++
	}
}

func (c *countMin) estimar(k string) uint64 {
	m := c.t[0][c.pos(0, k)]
	for l := 1; l < d; l++ {
		m = min(m, c.t[l][c.pos(l, k)])
	}
	return m
}

func (c *countMin) mesclar(o *countMin) {
	for l := range d {
		for i := range w {
			c.t[l][i] += o.t[l][i]
		}
	}
}

func main() {
	fluxo := strings.Fields("home busca home pagar" +
		" home login busca home carrinho" +
		" home busca pagar home ajuda")
	unico := &countMin{sem: 3}
	m1 := &countMin{sem: 3}  // maquina 1
	m2 := &countMin{sem: 3}  // maquina 2
	m2x := &countMin{sem: 6} // outra semente
	for i, k := range fluxo {
		unico.somar(k)
		if i%2 == 0 {
			m1.somar(k)
		} else {
			m2.somar(k)
			m2x.somar(k)
		}
	}
	iguais := &countMin{sem: 3}
	iguais.mesclar(m1)
	iguais.mesclar(m2)
	torto := &countMin{sem: 3}
	torto.mesclar(m1)
	torto.mesclar(m2x)
	fmt.Println("rota   unico mesmas outras")
	for _, k := range []string{"home", "busca", "pagar", "ajuda"} {
		fmt.Printf("%-6s %5d %6d %6d\n", k,
			unico.estimar(k), iguais.estimar(k),
			torto.estimar(k))
	}
}
```

```output
rota   unico mesmas outras
home       6      6      4
busca      3      3      2
pagar      2      2      0
ajuda      1      1      0
```

```notes
37 = "Só vale com o mesmo d, o mesmo w e as mesmas funções hash."
52 = "Semente 6, outras funções hash: a soma junta células que não se correspondem, e pagar cai de 2 para 0."
```

```typescript name=mesclar.ts
import { createHash } from "node:crypto";

const PROFUNDIDADE = 3, LARGURA = 8;

class CountMin {
  readonly linhas = Array.from({ length: PROFUNDIDADE },
    () => new Array<number>(LARGURA).fill(0));
  readonly semente: number; // escolhe as funções hash
  constructor(semente: number) { this.semente = semente; }

  #coluna(linha: number, chave: string): number {
    return createHash("sha256").update(`${this.semente}:${linha}:${chave}`)
      .digest().readUInt32BE(0) % LARGURA;
  }
  somar(chave: string): void {
    this.linhas.forEach((celulas, linha) =>
      celulas[this.#coluna(linha, chave)]++);
  }
  estimar(chave: string): number {
    return Math.min(...this.linhas.map(
      (c, linha) => c[this.#coluna(linha, chave)]));
  }
  mesclar(...outros: CountMin[]): this {
    for (const outro of outros) {
      this.linhas.forEach((celulas, linha) =>
        outro.linhas[linha].forEach((n, i) => celulas[i] += n));
    }
    return this;
  }
}

const fluxo = ("home busca home pagar home login busca" +
  " home carrinho home busca pagar home ajuda").split(" ");
const unico = new CountMin(3);
const m1 = new CountMin(3), m2 = new CountMin(3); // duas máquinas
const m2x = new CountMin(9); // outra semente
fluxo.forEach((rota, i) => {
  unico.somar(rota);
  if (i % 2 === 0) m1.somar(rota);
  else [m2, m2x].forEach((resumo) => resumo.somar(rota));
});

const igual = new CountMin(3).mesclar(m1, m2);
const torto = new CountMin(3).mesclar(m1, m2x);
console.log("rota   único mesmas outras");
for (const rota of ["home", "busca", "pagar", "ajuda"]) {
  const [a, b, c] = [unico, igual, torto]
    .map((resumo, i) => String(resumo.estimar(rota)).padStart(i ? 6 : 5));
  console.log(rota.padEnd(6), a, b, c);
}
```

```output
rota   único mesmas outras
home       6      6      4
busca      3      3      2
pagar      2      2      0
ajuda      1      1      0
```

```notes
23 = "Só vale com o mesmo d, o mesmo w e as mesmas funções hash."
44 = "Semente 9, outras funções hash: a soma junta células que não se correspondem, e pagar cai de 2 para 0."
```

```kotlin name=mesclar.kt
import java.util.Random

const val D = 3
const val W = 8

class CountMin(semente: Long) {
    private val tabela = Array(D) { LongArray(W) }
    private val sementes = Random(semente)
        .let { r -> IntArray(D) { r.nextInt() or 1 } }

    private fun pos(linha: Int, chave: String): Int {
        var h = chave.hashCode() * sementes[linha]
        h = (h xor (h ushr 16)) * 0x45d9f3b
        return (h xor (h ushr 16)).mod(W)
    }

    fun somar(chave: String) {
        for (linha in 0 until D) tabela[linha][pos(linha, chave)]++
    }

    fun estimar(chave: String): Long =
        (0 until D).minOf { tabela[it][pos(it, chave)] }

    fun mesclar(outro: CountMin) {
        for (linha in 0 until D)
            for (coluna in 0 until W)
                tabela[linha][coluna] += outro.tabela[linha][coluna]
    }
}

fun main() {
    val fluxo = ("home busca home pagar" +
        " home login busca home carrinho" +
        " home busca pagar home ajuda").split(" ")
    val unico = CountMin(1)
    val m1 = CountMin(1) // máquina 1
    val m2 = CountMin(1) // máquina 2
    val m2x = CountMin(2) // outra semente
    fluxo.forEachIndexed { i, rota ->
        unico.somar(rota)
        if (i % 2 == 0) {
            m1.somar(rota)
        } else {
            m2.somar(rota)
            m2x.somar(rota)
        }
    }
    val igual = CountMin(1).apply { mesclar(m1); mesclar(m2) }
    val torto = CountMin(1).apply { mesclar(m1); mesclar(m2x) }
    println("rota   único mesmas outras")
    for (rota in listOf("home", "busca", "pagar", "ajuda"))
        println("%-6s %5d %6d %6d".format(rota,
            unico.estimar(rota), igual.estimar(rota),
            torto.estimar(rota)))
}
```

```output
rota   único mesmas outras
home       6      6      4
busca      3      3      2
pagar      2      2      0
ajuda      1      1      0
```

```notes
24 = "Só vale com o mesmo d, o mesmo w e as mesmas funções hash."
49 = "Semente 2, outras funções hash: a soma junta células que não se correspondem, e pagar cai de 2 para 0."
```

```panel
kind = "table"
title = "Como cada resumo se mescla"
header = ["Estrutura", "Como mescla", "Exige"]
rows = [
  ["Count-Min", "soma célula a célula", "mesmos d, w e funções hash"],
  ["Space-Saving", "combina contadores e erros", "erro final é a soma dos erros"],
  ["HyperLogLog", "máximo por registrador", "mesma precisão"],
  ["Bloom", "OU bit a bit", "mesmo tamanho e funções hash"],
  ["top-k locais", "não mescla", "perde o item mediano em todo lugar"],
]
```

## incidente-validar.log

{{quiz:c5-incident-1}}

## producao.md

```md
# Em produção
- **Caffeine**: o W-TinyLFU (LFU: Least Frequently Used, Menos Frequentemente Usado) decide quem entra no cache com um Count-Min de contadores de 4 bits.
- De tempos em tempos, ele divide todos os contadores ao meio.
- **Redis Stack**: `CMS.INCRBY` (CMS: Count-Min Sketch), `TOPK.ADD` e `BF.ADD` (BF: Bloom filter), prontos.
- **Rate limiting** por janela: o Count-Min aponta candidatos a bloqueio.
- **Tail sampling** em traces: primo da amostragem, que prioriza os lentos e com erro.
```

```notes
3 = "Dividir ao meio dá peso ao recente: o que foi popular ontem não segura a vaga hoje."
```
