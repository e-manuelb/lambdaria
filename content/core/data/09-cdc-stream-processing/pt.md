+++
title = "Logs, CDC e processamento de streams"
npc = "Cronometrista Zacarias Maré"
hello = [
  "Tudo o que acontece aqui é anotado em ordem, e nada é arrancado do livro.",
  "Diga o que você faz quando a página de que precisa foi jogada fora, ou chega depois de o dia fechar.",
]
after = "Anote o que aconteceu, em ordem. Derive o resto, e faça de uma repetição algo inofensivo."

[techniques.compact-by-key]
name = "Compactar por chave"
desc = "Um log que guarda o último registro de cada chave, com uma tumba para o delete, deixa o leitor novo reconstruir o estado atual. Só retenção deixa a ele apenas o passado recente."

[techniques.capture-from-the-log]
name = "Capturar do log"
desc = "Leia as mudanças do próprio log do banco, depois do commit: toda versão e todo delete aparecem, e o caminho da escrita não faz trabalho extra. O polling não vê nenhum dos dois."

[techniques.join-as-of-event-time]
name = "Join no tempo do evento"
desc = "Enriqueça o evento com a versão da tabela válida no tempo do evento, ou leve o que precisa dentro dele. Consultar a linha atual dá uma resposta diferente a cada replay."

[techniques.watermark-and-lateness]
name = "Watermark e atraso permitido"
desc = "Faça a janela pelo tempo do evento. A janela fecha quando o watermark passa do seu fim; os eventos que chegam depois são contados e descartados, ou aceitos por um tempo e corrigidos."

[techniques.deterministic-effect-key]
name = "Chave do efeito vinda da entrada"
desc = "Derive a chave do efeito da entrada (origem, partição, offset), nunca de um id aleatório ou do relógio. Uma repetição cai na mesma chave e não muda nada."

[techniques.outbox-through-the-log]
name = "Outbox pelo log"
desc = "Insira o evento numa tabela outbox na transação do negócio e deixe o CDC publicá-lo: o tipo escolhe o tópico, o id do agregado a chave, e o id do evento deixa o consumidor descartar repetições."

[[further_reading]]
title = "Designing Data-Intensive Applications"
author = "Martin Kleppmann"
chapter = "capítulo 11"
+++

# O log guarda o estado

- Isto vai além de Fila apaga, log guarda: o que um log consegue guardar, e o que um leitor novo recebe.
- A retenção guarda o passado recente; a compactação guarda o último valor de cada chave.
- A tumba (tombstone) é como um delete viaja.

## idea.md

```md
# O log guarda o estado
- Uma **partição** é uma sequência ordenada, só de acréscimo, e cada registro tem um **offset**. A ordem só existe dentro de uma partição: a chave escolhe qual.
- A **retenção** apaga os registros mais velhos por idade ou tamanho. Um leitor novo vê o que sobrou: o passado recente, não o estado.
- A **compactação** guarda o último registro de cada chave. Um leitor novo que relê desde o início termina com o valor atual de cada chave.
- A **tumba** (tombstone) é um registro com chave e sem valor: "esta chave acabou". Ela fica um tempo para os leitores lentos a verem, depois é descartada.
- A compactação não renumera: depois dela os offsets têm buracos.
- Com um log compactado, o log é a fonte da verdade. Um cache, um índice de busca ou um modelo de leitura é uma **visão derivada**, refeita relendo desde o offset 0.
- A compactação serve ao último valor por chave (perfil, preço, configuração). Não serve a eventos cujo histórico importa, como pagamentos.
```

```notes
6 = "Um leitor pode pedir qualquer offset; um que falta só significa que o registro foi compactado."
```

```panel
kind = "table"
title = "Duas formas de esquecer"
header = ["", "Retenção", "Compactação"]
rows = [
  ["Apaga", "os registros mais antigos", "os registros antigos da mesma chave"],
  ["O leitor novo recebe", "o passado recente", "o último valor de cada chave"],
  ["Serve a", "eventos, telemetria", "perfis, preços, configurações"],
]
```

## CompactedLog.java

```java
import java.util.*;

public class CompactedLog {
    record Entry(long offset, String key, String value) {}

    static Map<String, String> replay(List<Entry> log) {
        Map<String, String> state = new TreeMap<>();
        for (Entry e : log) {
            if (e.value() == null) state.remove(e.key());
            else state.put(e.key(), e.value());
        }
        return state;
    }

    public static void main(String[] args) {
        String[][] writes = {
            {"user-1", "ana@old.example"},
            {"user-2", "bia@example"},
            {"user-1", "ana@new.example"},
            {"user-3", "caio@example"},
            {"user-2", null},
        };
        List<Entry> log = new ArrayList<>();
        for (String[] w : writes) log.add(new Entry(log.size(), w[0], w[1]));
        System.out.println("full log   -> " + replay(log));

        // retention: keep only the newest records
        List<Entry> kept = log.subList(3, log.size());
        System.out.println("retention  -> " + replay(kept));

        // compaction: keep the last record of each key
        Map<String, Entry> last = new HashMap<>();
        for (Entry e : log) last.put(e.key(), e);
        List<Entry> compacted = new ArrayList<>(last.values());
        compacted.sort(Comparator.comparingLong(Entry::offset));
        System.out.println("compaction -> " + replay(compacted));
        for (Entry e : compacted)
            System.out.println("  offset " + e.offset() + " " + e.key() + " = " + e.value());
    }
}
```

```output
full log   -> {user-1=ana@new.example, user-3=caio@example}
retention  -> {user-3=caio@example}
compaction -> {user-1=ana@new.example, user-3=caio@example}
  offset 2 user-1 = ana@new.example
  offset 3 user-3 = caio@example
  offset 4 user-2 = null
```

```notes
28 = "Retenção: só sobram os dois registros mais novos, e o user-1 se perde."
33 = "Compactação: o último registro de cada chave vence. A tumba fica até acabar a retenção do delete."
```

```kotlin name=log_compactado.kt
data class Registro(val offset: Int, val chave: String, val valor: String?)

fun refazer(log: List<Registro>): Map<String, String> {
    val estado = sortedMapOf<String, String>()
    for (r in log) {
        if (r.valor == null) estado.remove(r.chave)
        else estado[r.chave] = r.valor
    }
    return estado
}

fun main() {
    val escritas = listOf(
        "user-1" to "ana@antigo.exemplo",
        "user-2" to "bia@exemplo",
        "user-1" to "ana@novo.exemplo",
        "user-3" to "caio@exemplo",
        "user-2" to null,
    )
    val log = escritas.mapIndexed { i, (c, v) -> Registro(i, c, v) }
    println("log inteiro -> ${refazer(log)}")

    // retenção: ficam só os registros mais novos
    val mantidos = log.drop(3)
    println("retenção    -> ${refazer(mantidos)}")

    // compactação: fica o último registro de cada chave
    val ultimos = log.associateBy { it.chave }.values
    val compactado = ultimos.sortedBy { it.offset }
    println("compactação -> ${refazer(compactado)}")
    for (r in compactado)
        println("  offset ${r.offset} ${r.chave} = ${r.valor}")
}
```

```output
log inteiro -> {user-1=ana@novo.exemplo, user-3=caio@exemplo}
retenção    -> {user-3=caio@exemplo}
compactação -> {user-1=ana@novo.exemplo, user-3=caio@exemplo}
  offset 2 user-1 = ana@novo.exemplo
  offset 3 user-3 = caio@exemplo
  offset 4 user-2 = null
```

```notes
24 = "Retenção: só sobram os dois registros mais novos, e o user-1 se perde."
28 = "Compactação: o último registro de cada chave vence. A tumba fica até acabar a retenção do delete."
```

```python name=log_compactado.py
from typing import NamedTuple


class Registro(NamedTuple):
    offset: int
    chave: str
    valor: str | None


def reler(log: list[Registro]) -> dict[str, str]:
    estado: dict[str, str] = {}
    for r in log:
        if r.valor is None:
            estado.pop(r.chave, None)
        else:
            estado[r.chave] = r.valor
    return dict(sorted(estado.items()))


escritas = [
    ("user-1", "ana@old.example"),
    ("user-2", "bia@example"),
    ("user-1", "ana@new.example"),
    ("user-3", "caio@example"),
    ("user-2", None),
]
log = [Registro(offset, c, v) for offset, (c, v) in enumerate(escritas)]
print("log inteiro  ->", reler(log))

# retenção: ficam só os registros mais novos
mantidos = log[3:]
print("retenção     ->", reler(mantidos))

# compactação: fica o último registro de cada chave
ultimos = {r.chave: r for r in log}
compactado = sorted(ultimos.values(), key=lambda r: r.offset)
print("compactação  ->", reler(compactado))
for r in compactado:
    print(f"  offset {r.offset} {r.chave} = {r.valor}")
```

```output
log inteiro  -> {'user-1': 'ana@new.example', 'user-3': 'caio@example'}
retenção     -> {'user-3': 'caio@example'}
compactação  -> {'user-1': 'ana@new.example', 'user-3': 'caio@example'}
  offset 2 user-1 = ana@new.example
  offset 3 user-3 = caio@example
  offset 4 user-2 = None
```

```notes
31 = "Retenção: só sobram os dois registros mais novos, e o user-1 se perde."
35 = "Compactação: o último registro de cada chave vence. A tumba fica até acabar a retenção do delete."
```

```typescript name=log-compactado.ts
type Registro = { offset: number; chave: string; valor: string | null };

function reler(log: Registro[]): Map<string, string> {
  const estado = new Map<string, string>();
  for (const r of log) {
    if (r.valor === null) estado.delete(r.chave);
    else estado.set(r.chave, r.valor);
  }
  return estado;
}

const escritas: [string, string | null][] = [
  ["user-1", "ana@old.example"],
  ["user-2", "bia@example"],
  ["user-1", "ana@new.example"],
  ["user-3", "caio@example"],
  ["user-2", null],
];
const log: Registro[] = [];
for (const [chave, valor] of escritas) log.push({ offset: log.length, chave, valor });
console.log("log inteiro  ->", reler(log));

// retenção: ficam só os registros mais novos
const mantidos = log.slice(3);
console.log("retenção     ->", reler(mantidos));

// compactação: fica o último registro de cada chave
const ultimos = new Map<string, Registro>();
for (const r of log) ultimos.set(r.chave, r);
const compactado = [...ultimos.values()].sort((a, b) => a.offset - b.offset);
console.log("compactação  ->", reler(compactado));
for (const r of compactado)
  console.log(`  offset ${r.offset} ${r.chave} = ${r.valor}`);
```

```output
log inteiro  -> Map(2) { 'user-1' => 'ana@new.example', 'user-3' => 'caio@example' }
retenção     -> Map(1) { 'user-3' => 'caio@example' }
compactação  -> Map(2) { 'user-1' => 'ana@new.example', 'user-3' => 'caio@example' }
  offset 2 user-1 = ana@new.example
  offset 3 user-3 = caio@example
  offset 4 user-2 = null
```

```notes
24 = "Retenção: só sobram os dois registros mais novos, e o user-1 se perde."
29 = "Compactação: o último registro de cada chave vence. A tumba fica até acabar a retenção do delete."
```

```go name=log_compactado.go
package main

import (
	"cmp"
	"fmt"
	"maps"
	"slices"
)

type Registro struct {
	Offset       int
	Chave, Valor string
	Tombstone    bool // "esta chave acabou"
}

func reler(log []Registro) map[string]string {
	estado := map[string]string{}
	for _, r := range log {
		if r.Tombstone {
			delete(estado, r.Chave)
		} else {
			estado[r.Chave] = r.Valor
		}
	}
	return estado
}

func main() {
	log := []Registro{
		{0, "user-1", "ana@old.example", false},
		{1, "user-2", "bia@example", false},
		{2, "user-1", "ana@new.example", false},
		{3, "user-3", "caio@example", false},
		{4, "user-2", "", true},
	}
	fmt.Println("log inteiro  ->", reler(log))

	// retenção: ficam só os registros mais novos
	mantidos := log[3:]
	fmt.Println("retenção     ->", reler(mantidos))

	// compactação: fica o último registro de cada chave
	ultimos := map[string]Registro{}
	for _, r := range log {
		ultimos[r.Chave] = r
	}
	compactado := slices.SortedFunc(maps.Values(ultimos), func(a, b Registro) int {
		return cmp.Compare(a.Offset, b.Offset)
	})
	fmt.Println("compactação  ->", reler(compactado))
	for _, r := range compactado {
		valor := r.Valor
		if r.Tombstone {
			valor = "(tombstone)"
		}
		fmt.Println("  offset", r.Offset, r.Chave, "=", valor)
	}
}
```

```output
log inteiro  -> map[user-1:ana@new.example user-3:caio@example]
retenção     -> map[user-3:caio@example]
compactação  -> map[user-1:ana@new.example user-3:caio@example]
  offset 2 user-1 = ana@new.example
  offset 3 user-3 = caio@example
  offset 4 user-2 = (tombstone)
```

```notes
39 = "Retenção: sobram só os dois registros mais novos, e user-1 se perde."
45 = "Compactação: vence o último registro de cada chave. A tumba fica até acabar o prazo de retenção de remoções."
```

```ruby name=log_compactado.rb
Registro = Data.define(:offset, :chave, :valor)

def refazer(log)
  estado = log.each_with_object({}) do |r, vivos|
    if r.valor.nil?
      vivos.delete(r.chave)
    else
      vivos[r.chave] = r.valor
    end
  end
  estado.sort.to_h
end

escritas = [
  ["user-1", "ana@antigo.exemplo"],
  ["user-2", "bia@exemplo"],
  ["user-1", "ana@novo.exemplo"],
  ["user-3", "caio@exemplo"],
  ["user-2", nil]
]
log = escritas.map.with_index { |(chave, valor), i| Registro.new(i, chave, valor) }
puts "log inteiro -> #{refazer(log)}"

# retenção: ficam só os registros mais novos
mantidos = log.drop(3)
puts "retenção    -> #{refazer(mantidos)}"

# compactação: fica o último registro de cada chave
compactado = log.to_h { [it.chave, it] }.values.sort_by(&:offset)
puts "compactação -> #{refazer(compactado)}"
compactado.each { puts "  offset #{it.offset} #{it.chave} = #{it.valor.inspect}" }
```

```output
log inteiro -> {"user-1" => "ana@novo.exemplo", "user-3" => "caio@exemplo"}
retenção    -> {"user-3" => "caio@exemplo"}
compactação -> {"user-1" => "ana@novo.exemplo", "user-3" => "caio@exemplo"}
  offset 2 user-1 = "ana@novo.exemplo"
  offset 3 user-3 = "caio@exemplo"
  offset 4 user-2 = nil
```

```notes
26 = "Retenção: só sobram os dois registros mais novos, e o user-1 se perde."
30 = "Compactação: o último registro de cada chave vence. A tumba fica até acabar a retenção do delete."
```

## trap-tombstone.txt

{{quiz:c1-trap-1}}

# Change data capture

- Isto vai além de Quem confirma o COMMIT: uma ferramenta que lê o log e o transforma em eventos.
- O polling perde o que o log vê.
- Um conector novo tira um snapshot numa posição do log e depois segue o stream a partir dela.

## idea.md

```md
# Change data capture
- **Polling**: `updated_at > último`. Nunca vê um delete, vê só a última versão de uma linha mudada duas vezes, e pula a linha commitada tarde com carimbo velho.
- **Trigger**: copia cada mudança para uma tabela, dentro da transação de escrita. Vê tudo e deixa toda escrita mais lenta.
- **CDC baseado em log**: lê o próprio WAL do banco depois do commit. Sem trabalho no caminho da escrita, toda versão, todo delete, na ordem do commit.
- Um **evento de mudança** leva a chave, a operação (create, update, delete), a linha `before` e `after`, e a **posição** no log.
- Um conector novo começa com um **snapshot**: uma leitura consistente das tabelas, amarrada a uma posição do log. Depois segue o stream a partir dessa mesma posição, sem buraco.
- Ele guarda a posição depois de publicar: um restart repete alguns eventos.
```

```panel
kind = "table"
title = "Três formas de capturar"
header = ["", "Polling", "Trigger", "Baseado em log"]
rows = [
  ["Vê deletes", "não", "sim", "sim"],
  ["Vê toda versão", "não", "sim", "sim"],
  ["Custo na escrita", "nenhum", "dentro da transação", "nenhum"],
]
```

## PollVsLog.java

```java
import java.util.*;

public class PollVsLog {
    record Row(String name, String plan, long updatedAt) {}
    record Change(long pos, String op, String id, String before, String after) {}

    static Map<String, Row> table = new TreeMap<>();
    static List<Change> wal = new ArrayList<>();
    static long clock = 0;

    static void write(String id, String plan) {
        Row old = table.get(id);
        table.put(id, new Row(id, plan, ++clock));
        wal.add(new Change(wal.size() + 1, old == null ? "c" : "u", id,
                old == null ? null : old.plan(), plan));
    }

    static void delete(String id) {
        Row old = table.remove(id);
        clock++;
        wal.add(new Change(wal.size() + 1, "d", id, old.plan(), null));
    }

    public static void main(String[] args) {
        write("acme", "free");
        write("zeta", "free");
        long lastPoll = clock;
        int lastPos = wal.size();

        write("acme", "pro");       // the same row changes twice
        write("acme", "team");
        delete("zeta");             // and a row disappears

        System.out.println("polling updated_at > " + lastPoll + ":");
        for (Row r : table.values())
            if (r.updatedAt() > lastPoll)
                System.out.println("  " + r.name() + " -> " + r.plan());

        System.out.println("reading the log after position " + lastPos + ":");
        for (Change c : wal.subList(lastPos, wal.size()))
            System.out.println("  #" + c.pos() + " " + c.op() + " " + c.id()
                    + " " + c.before() + " -> " + c.after());
    }
}
```

```output
polling updated_at > 2:
  acme -> team
reading the log after position 2:
  #3 u acme free -> pro
  #4 u acme pro -> team
  #5 d zeta free -> null
```

```notes
35 = "O polling lê a tabela como ela está agora: uma linha, a última versão, e nenhum sinal do delete."
40 = "O log guarda as três mudanças, com before e after, na ordem do commit."
```

```kotlin name=consulta_vs_log.kt
data class Linha(val nome: String, val plano: String, val alteradoEm: Long)

data class Mudanca(
    val pos: Int, val op: String, val id: String,
    val antes: String?, val depois: String?,
)

val tabela = sortedMapOf<String, Linha>()
val wal = mutableListOf<Mudanca>()
var relogio = 0L

fun gravar(id: String, plano: String) {
    val velha = tabela[id]
    tabela[id] = Linha(id, plano, ++relogio)
    val op = if (velha == null) "c" else "u"
    wal += Mudanca(wal.size + 1, op, id, velha?.plano, plano)
}

fun apagar(id: String) {
    val velha = tabela.remove(id)!!
    relogio++
    wal += Mudanca(wal.size + 1, "d", id, velha.plano, null)
}

fun main() {
    gravar("acme", "free")
    gravar("zeta", "free")
    val ultimaConsulta = relogio
    val ultimaPos = wal.size

    gravar("acme", "pro")       // a mesma linha muda duas vezes
    gravar("acme", "team")
    apagar("zeta")              // e uma linha some

    println("polling alteradoEm > $ultimaConsulta:")
    for (l in tabela.values)
        if (l.alteradoEm > ultimaConsulta)
            println("  ${l.nome} -> ${l.plano}")

    println("lendo o log depois da posição $ultimaPos:")
    for (m in wal.drop(ultimaPos))
        println("  #${m.pos} ${m.op} ${m.id} ${m.antes} -> ${m.depois}")
}
```

```output
polling alteradoEm > 2:
  acme -> team
lendo o log depois da posição 2:
  #3 u acme free -> pro
  #4 u acme pro -> team
  #5 d zeta free -> null
```

```notes
36 = "O polling lê a tabela como ela está agora: uma linha, a última versão, e nenhum sinal do delete."
41 = "O log guarda as três mudanças, com before e after, na ordem do commit."
```

```python name=consulta_vs_log.py
from dataclasses import dataclass


@dataclass
class Linha:
    nome: str
    plano: str
    atualizado_em: int


@dataclass
class Mudanca:
    pos: int
    op: str
    id: str
    antes: str | None
    depois: str | None


tabela: dict[str, Linha] = {}
wal: list[Mudanca] = []
relogio = 0


def gravar(id: str, plano: str) -> None:
    global relogio
    antiga = tabela.get(id)
    relogio += 1
    tabela[id] = Linha(id, plano, relogio)
    op, antes = ("u", antiga.plano) if antiga else ("c", None)
    wal.append(Mudanca(len(wal) + 1, op, id, antes, plano))


def apagar(id: str) -> None:
    global relogio
    antiga = tabela.pop(id)
    relogio += 1
    wal.append(Mudanca(len(wal) + 1, "d", id, antiga.plano, None))


gravar("acme", "free")
gravar("zeta", "free")
ultima_consulta, ultima_pos = relogio, len(wal)

gravar("acme", "pro")                   # a mesma linha muda duas vezes
gravar("acme", "team")
apagar("zeta")                          # e uma linha some

print(f"consulta atualizado_em > {ultima_consulta}:")
for li in tabela.values():
    if li.atualizado_em > ultima_consulta:
        print(f"  {li.nome} -> {li.plano}")

print(f"lendo o log depois da posição {ultima_pos}:")
for m in wal[ultima_pos:]:
    print(f"  #{m.pos} {m.op} {m.id} {m.antes} -> {m.depois}")
```

```output
consulta atualizado_em > 2:
  acme -> team
lendo o log depois da posição 2:
  #3 u acme free -> pro
  #4 u acme pro -> team
  #5 d zeta free -> None
```

```notes
50 = "O polling lê a tabela como ela está agora: uma linha, a última versão, e nenhum sinal do delete."
55 = "O log guarda as três mudanças, com before e after, na ordem do commit."
```

```typescript name=consulta-vs-log.ts
type Linha = { nome: string; plano: string; atualizadoEm: number };
type Mudanca = {
  pos: number; op: string; id: string;
  antes: string | null; depois: string | null;
};

const tabela = new Map<string, Linha>();
const wal: Mudanca[] = [];
let relogio = 0;

function gravar(id: string, plano: string) {
  const antiga = tabela.get(id);
  tabela.set(id, { nome: id, plano, atualizadoEm: ++relogio });
  wal.push({ pos: wal.length + 1, op: antiga ? "u" : "c", id,
    antes: antiga?.plano ?? null, depois: plano });
}

function apagar(id: string) {
  const antiga = tabela.get(id)!;
  tabela.delete(id);
  relogio++;
  wal.push({ pos: wal.length + 1, op: "d", id, antes: antiga.plano, depois: null });
}

gravar("acme", "free");
gravar("zeta", "free");
const ultimaConsulta = relogio;
const ultimaPos = wal.length;

gravar("acme", "pro");       // a mesma linha muda duas vezes
gravar("acme", "team");
apagar("zeta");              // e uma linha some

console.log(`consulta atualizadoEm > ${ultimaConsulta}:`);
for (const l of tabela.values())
  if (l.atualizadoEm > ultimaConsulta)
    console.log(`  ${l.nome} -> ${l.plano}`);

console.log(`lendo o log depois da posição ${ultimaPos}:`);
for (const m of wal.slice(ultimaPos))
  console.log(`  #${m.pos} ${m.op} ${m.id} ${m.antes} -> ${m.depois}`);
```

```output
consulta atualizadoEm > 2:
  acme -> team
lendo o log depois da posição 2:
  #3 u acme free -> pro
  #4 u acme pro -> team
  #5 d zeta free -> null
```

```notes
35 = "O polling lê a tabela como ela está agora: uma linha, a última versão, e nenhum sinal do delete."
40 = "O log guarda as três mudanças, com before e after, na ordem do commit."
```

```go name=consulta_vs_log.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

type Linha struct {
	Plano        string
	AtualizadoEm int
}

type Mudanca struct {
	Pos           int
	Op, ID        string
	Antes, Depois string
}

var (
	tabela  = map[string]Linha{}
	wal     []Mudanca
	relogio int
)

func gravar(id, plano string) {
	antiga, existe := tabela[id]
	relogio++
	tabela[id] = Linha{plano, relogio}
	op, antes := "c", "(nada)"
	if existe {
		op, antes = "u", antiga.Plano
	}
	wal = append(wal, Mudanca{len(wal) + 1, op, id, antes, plano})
}

func apagar(id string) {
	antiga := tabela[id]
	delete(tabela, id)
	relogio++
	wal = append(wal, Mudanca{len(wal) + 1, "d", id, antiga.Plano, "(nada)"})
}

func main() {
	gravar("acme", "free")
	gravar("zeta", "free")
	ultimaConsulta, ultimaPos := relogio, len(wal)

	gravar("acme", "pro") // a mesma linha muda duas vezes
	gravar("acme", "team")
	apagar("zeta") // e uma linha some

	fmt.Println("consulta atualizadoEm >", ultimaConsulta)
	for _, id := range slices.Sorted(maps.Keys(tabela)) {
		if linha := tabela[id]; linha.AtualizadoEm > ultimaConsulta {
			fmt.Println(" ", id, "->", linha.Plano)
		}
	}

	fmt.Println("lendo o log depois da posição", ultimaPos)
	for _, m := range wal[ultimaPos:] {
		fmt.Printf("  #%d %s %s %s -> %s\n", m.Pos, m.Op, m.ID, m.Antes, m.Depois)
	}
}
```

```output
consulta atualizadoEm > 2
  acme -> team
lendo o log depois da posição 2
  #3 u acme free -> pro
  #4 u acme pro -> team
  #5 d zeta free -> (nada)
```

```notes
55 = "A consulta lê a tabela como está agora: uma linha, a última versão, e nenhum sinal da remoção."
61 = "O log guarda as três mudanças, com antes e depois, na ordem dos commits."
```

```ruby name=consulta_vs_log.rb
Linha = Data.define(:nome, :plano, :alterado_em)
Mudanca = Data.define(:pos, :op, :id, :antes, :depois)

class Banco
  attr_reader :linhas, :wal, :relogio

  def initialize
    @linhas = {}
    @wal = []
    @relogio = 0
  end

  def gravar(nome, plano)
    velha = @linhas[nome]
    @linhas[nome] = Linha.new(nome, plano, @relogio += 1)
    registrar(velha ? "u" : "c", nome, velha&.plano, plano)
  end

  def apagar(nome)
    velha = @linhas.delete(nome)
    @relogio += 1
    registrar("d", nome, velha.plano, nil)
  end

  private

  def registrar(tipo, nome, antes, depois)
    @wal << Mudanca.new(@wal.size + 1, tipo, nome, antes, depois)
  end
end

banco = Banco.new
banco.gravar("acme", "free")
banco.gravar("zeta", "free")
ultima_consulta = banco.relogio
ultima_pos = banco.wal.size

banco.gravar("acme", "pro") # a mesma linha muda duas vezes
banco.gravar("acme", "team")
banco.apagar("zeta") # e uma linha some

puts "polling alterado_em > #{ultima_consulta}:"
banco.linhas.values.select { it.alterado_em > ultima_consulta }
     .each { puts "  #{it.nome} -> #{it.plano}" }

puts "lendo o log depois da posição #{ultima_pos}:"
banco.wal.drop(ultima_pos).each do |m|
  puts "  ##{m.pos} #{m.op} #{m.id} #{m.antes} -> #{m.depois || "(nenhum)"}"
end
```

```output
polling alterado_em > 2:
  acme -> team
lendo o log depois da posição 2:
  #3 u acme free -> pro
  #4 u acme pro -> team
  #5 d zeta free -> (nenhum)
```

```notes
43 = "O polling lê a tabela como ela está agora: uma linha, a última versão, e nenhum sinal do delete."
47 = "O log guarda as três mudanças, com before e after, na ordem do commit."
```

## incident-warehouse.txt

{{quiz:c2-incident-1}}

# Stream e tabela, dois rostos

- Uma tabela é um stream dobrado; um stream são as mudanças de uma tabela.
- O processador guarda o estado localmente e um changelog o traz de volta.
- Um join com uma tabela dá outra resposta num replay, a menos que consulte a versão daquele tempo.

## idea.md

```md
# Stream e tabela, dois rostos
- Um **stream** é a sequência de mudanças. Uma **tabela** é o estado depois de todas elas: dobre o stream, o último valor de cada chave vence, uma tumba apaga.
- No sentido inverso, cada mudança de uma tabela é um evento. Esse stream é o seu **changelog**; o CDC é o changelog de um banco.
- Uma **visão materializada** é um resultado mantido em dia aplicando cada evento, sem recalcular: um total por cliente, uma contagem por página.
- O processador guarda esse estado na memória ou no disco local e escreve cada mudança dele num tópico de changelog. Depois de uma queda, uma instância nova relê o changelog e tem o estado de volta. Uma cópia em standby encurta a espera.
- Um **join stream-tabela** enriquece um evento com uma linha de uma tabela. A resposta depende de qual versão da linha foi lida.
- Consultar a linha "como ela está agora" dá outra resposta quando os mesmos eventos são reprocessados. Consulte a versão válida no tempo do evento, ou leve o que precisa dentro do evento.
```

```panel
kind = "flow"
title = "Ida e volta"
steps = [
  "mudanças (stream)",
  "dobrar por chave",
  "tabela",
  "cada atualização",
  "changelog (stream)",
]
```

## Duality.java

```java
import java.util.*;

public class Duality {
    record Change(long time, String key, String value) {}
    record Click(long time, String user) {}

    static List<Change> changelog = List.of(
        new Change(1, "u1", "free"), new Change(1, "u2", "free"),
        new Change(5, "u1", "pro"), new Change(7, "u2", null));
    static List<Click> clicks = List.of(new Click(2, "u1"), new Click(6, "u1"));

    // a table is the changelog folded: the last value of each key wins
    static Map<String, String> table(long upTo) {
        Map<String, String> state = new TreeMap<>();
        for (Change c : changelog) {
            if (c.time() > upTo) break;
            if (c.value() == null) state.remove(c.key());
            else state.put(c.key(), c.value());
        }
        return state;
    }

    public static void main(String[] args) {
        System.out.println("table at the end: " + table(Long.MAX_VALUE));
        System.out.println("live, table as of the click:");
        for (Click k : clicks)
            System.out.println("  t=" + k.time() + " " + k.user() + " " + table(k.time()).get(k.user()));
        System.out.println("replay, table as it is now:");
        for (Click k : clicks)
            System.out.println("  t=" + k.time() + " " + k.user() + " " + table(Long.MAX_VALUE).get(k.user()));
    }
}
```

```output
table at the end: {u1=pro}
live, table as of the click:
  t=2 u1 free
  t=6 u1 pro
replay, table as it is now:
  t=2 u1 pro
  t=6 u1 pro
```

```notes
13 = "A tabela em qualquer momento é o changelog dobrado até aquele momento."
30 = "Um replay que lê a tabela como ela está agora dá ao clique de t=2 um plano que ele não tinha."
```

```kotlin name=dualidade.kt
data class Mudanca(val tempo: Long, val chave: String, val valor: String?)
data class Clique(val tempo: Long, val usuario: String)

val changelog = listOf(
    Mudanca(1, "u1", "free"), Mudanca(1, "u2", "free"),
    Mudanca(5, "u1", "pro"), Mudanca(7, "u2", null),
)
val cliques = listOf(Clique(2, "u1"), Clique(6, "u1"))

// a tabela é o changelog dobrado: o último valor de cada chave vence
fun tabela(ate: Long): Map<String, String> {
    val estado = sortedMapOf<String, String>()
    for (m in changelog) {
        if (m.tempo > ate) break
        if (m.valor == null) estado.remove(m.chave)
        else estado[m.chave] = m.valor
    }
    return estado
}

fun main() {
    println("tabela no fim: ${tabela(Long.MAX_VALUE)}")
    println("ao vivo, tabela na hora do clique:")
    for (c in cliques)
        println("  t=${c.tempo} ${c.usuario} ${tabela(c.tempo)[c.usuario]}")
    println("replay, tabela como está agora:")
    for (c in cliques)
        println("  t=${c.tempo} ${c.usuario} ${tabela(Long.MAX_VALUE)[c.usuario]}")
}
```

```output
tabela no fim: {u1=pro}
ao vivo, tabela na hora do clique:
  t=2 u1 free
  t=6 u1 pro
replay, tabela como está agora:
  t=2 u1 pro
  t=6 u1 pro
```

```notes
11 = "A tabela em qualquer momento é o changelog dobrado até aquele momento."
28 = "Um replay que lê a tabela como ela está agora dá ao clique de t=2 um plano que ele não tinha."
```

```python name=dualidade.py
import math
from typing import NamedTuple


class Mudanca(NamedTuple):
    instante: int
    chave: str
    valor: str | None


class Clique(NamedTuple):
    instante: int
    usuario: str


changelog = [
    Mudanca(1, "u1", "free"), Mudanca(1, "u2", "free"),
    Mudanca(5, "u1", "pro"), Mudanca(7, "u2", None),
]
cliques = [Clique(2, "u1"), Clique(6, "u1")]


# uma tabela é o changelog dobrado: o último valor de cada chave vence
def tabela(ate: float) -> dict[str, str]:
    estado: dict[str, str] = {}
    for m in changelog:
        if m.instante > ate:
            break
        if m.valor is None:
            estado.pop(m.chave, None)
        else:
            estado[m.chave] = m.valor
    return estado


print("tabela no fim:", tabela(math.inf))
print("ao vivo, tabela no momento do clique:")
for c in cliques:
    print(f"  t={c.instante} {c.usuario} {tabela(c.instante)[c.usuario]}")
print("releitura, tabela como está agora:")
for c in cliques:
    print(f"  t={c.instante} {c.usuario} {tabela(math.inf)[c.usuario]}")
```

```output
tabela no fim: {'u1': 'pro'}
ao vivo, tabela no momento do clique:
  t=2 u1 free
  t=6 u1 pro
releitura, tabela como está agora:
  t=2 u1 pro
  t=6 u1 pro
```

```notes
24 = "A tabela em qualquer momento é o changelog dobrado até aquele momento."
42 = "Um replay que lê a tabela como ela está agora dá ao clique de t=2 um plano que ele não tinha."
```

```typescript name=dualidade.ts
type Mudanca = { instante: number; chave: string; valor: string | null };
type Clique = { instante: number; usuario: string };

const changelog: Mudanca[] = [
  { instante: 1, chave: "u1", valor: "free" }, { instante: 1, chave: "u2", valor: "free" },
  { instante: 5, chave: "u1", valor: "pro" }, { instante: 7, chave: "u2", valor: null },
];
const cliques: Clique[] = [{ instante: 2, usuario: "u1" }, { instante: 6, usuario: "u1" }];

// uma tabela é o changelog dobrado: o último valor de cada chave vence
function tabela(ate: number): Map<string, string> {
  const estado = new Map<string, string>();
  for (const m of changelog) {
    if (m.instante > ate) break;
    if (m.valor === null) estado.delete(m.chave);
    else estado.set(m.chave, m.valor);
  }
  return estado;
}

console.log("tabela no fim:", tabela(Infinity));
console.log("ao vivo, tabela no momento do clique:");
for (const c of cliques)
  console.log(`  t=${c.instante} ${c.usuario} ${tabela(c.instante).get(c.usuario)}`);
console.log("releitura, tabela como está agora:");
for (const c of cliques)
  console.log(`  t=${c.instante} ${c.usuario} ${tabela(Infinity).get(c.usuario)}`);
```

```output
tabela no fim: Map(1) { 'u1' => 'pro' }
ao vivo, tabela no momento do clique:
  t=2 u1 free
  t=6 u1 pro
releitura, tabela como está agora:
  t=2 u1 pro
  t=6 u1 pro
```

```notes
11 = "A tabela em qualquer momento é o changelog dobrado até aquele momento."
27 = "Um replay que lê a tabela como ela está agora dá ao clique de t=2 um plano que ele não tinha."
```

```go name=dualidade.go
package main

import (
	"fmt"
	"math"
)

type Mudanca struct {
	Instante     int
	Chave, Valor string
	Apagada      bool
}

type Clique struct {
	Instante int
	Usuario  string
}

var changelog = []Mudanca{
	{1, "u1", "free", false}, {1, "u2", "free", false},
	{5, "u1", "pro", false}, {7, "u2", "", true},
}

var cliques = []Clique{{2, "u1"}, {6, "u1"}}

// uma tabela é o changelog dobrado: o último valor de cada chave vence
func tabela(ate int) map[string]string {
	estado := map[string]string{}
	for _, m := range changelog {
		if m.Instante > ate {
			break
		}
		if m.Apagada {
			delete(estado, m.Chave)
		} else {
			estado[m.Chave] = m.Valor
		}
	}
	return estado
}

func main() {
	fmt.Println("tabela no fim:", tabela(math.MaxInt))
	fmt.Println("ao vivo, tabela no momento do clique:")
	for _, c := range cliques {
		fmt.Println("  t =", c.Instante, c.Usuario, tabela(c.Instante)[c.Usuario])
	}
	fmt.Println("releitura, tabela como está agora:")
	for _, c := range cliques {
		fmt.Println("  t =", c.Instante, c.Usuario, tabela(math.MaxInt)[c.Usuario])
	}
}
```

```output
tabela no fim: map[u1:pro]
ao vivo, tabela no momento do clique:
  t = 2 u1 free
  t = 6 u1 pro
releitura, tabela como está agora:
  t = 2 u1 pro
  t = 6 u1 pro
```

```notes
27 = "A tabela em qualquer momento é o changelog dobrado até ali."
50 = "Uma releitura que lê a tabela como está agora dá ao clique em t=2 um plano que ele não tinha."
```

```ruby name=dualidade.rb
Mudanca = Data.define(:tempo, :chave, :valor)
Clique = Data.define(:tempo, :usuario)

CHANGELOG = [
  Mudanca.new(1, "u1", "free"), Mudanca.new(1, "u2", "free"),
  Mudanca.new(5, "u1", "pro"), Mudanca.new(7, "u2", nil)
].freeze
CLIQUES = [Clique.new(2, "u1"), Clique.new(6, "u1")].freeze

# a tabela é o changelog dobrado: o último valor de cada chave vence
def tabela(ate)
  CHANGELOG.take_while { it.tempo <= ate }.each_with_object({}) do |m, estado|
    m.valor ? estado[m.chave] = m.valor : estado.delete(m.chave)
  end
end

puts "tabela no fim: #{tabela(Float::INFINITY)}"
puts "ao vivo, tabela na hora do clique:"
CLIQUES.each { puts "  t=#{it.tempo} #{it.usuario} #{tabela(it.tempo)[it.usuario]}" }
puts "replay, tabela como está agora:"
CLIQUES.each do |clique|
  puts "  t=#{clique.tempo} #{clique.usuario} #{tabela(Float::INFINITY)[clique.usuario]}"
end
```

```output
tabela no fim: {"u1" => "pro"}
ao vivo, tabela na hora do clique:
  t=2 u1 free
  t=6 u1 pro
replay, tabela como está agora:
  t=2 u1 pro
  t=6 u1 pro
```

```notes
12 = "A tabela em qualquer momento é o changelog dobrado até aquele momento."
21 = "Um replay que lê a tabela como ela está agora dá ao clique de t=2 um plano que ele não tinha."
```

## trap-join.txt

{{quiz:c3-trap-1}}

# Janelas sobre o tempo

- Tempo do evento é quando aconteceu; tempo de processamento é quando o processador o vê.
- A janela fecha quando o watermark passa do seu fim.
- Um evento atrasado é descartado, corrigido ou separado.

## idea.md

```md
# Janelas sobre o tempo
- O **tempo do evento** está no registro: quando aconteceu. O **tempo de processamento** é quando o processador o vê. Celulares lentos, retries e replays os afastam.
- Faça a janela pelo tempo de processamento e um replay da semana passada cai numa janela só. Faça pelo tempo do evento.
- **Tumbling**: tamanho fixo, sem sobreposição. **Hopping**: tamanho fixo, andando por um passo menor, então um evento cai em várias. **Session**: fecha depois de um intervalo sem evento daquela chave, então o tamanho varia.
- Os eventos chegam fora de ordem. Um **watermark** diz: nada mais velho que isto é esperado. Um comum é o maior tempo de evento visto, menos um atraso permitido.
- A janela emite quando o watermark passa do seu fim.
- Um evento **atrasado** vem depois disso: descarte e conte os descartes, aceite por um **atraso permitido** e emita uma correção, ou mande para uma saída lateral.
- Um atraso maior dá resultados mais completos e respostas mais tardias.
```

```panel
kind = "table"
title = "Qual janela"
header = ["Janela", "Tamanho", "Sobreposição", "Serve a"]
rows = [
  ["Tumbling", "fixo", "nenhuma", "contagem por minuto"],
  ["Hopping", "fixo", "sim", "média móvel"],
  ["Session", "varia", "nenhuma", "uma visita"],
]
```

## Windows.java

```java
import java.util.*;

public class Windows {
    static final long SIZE = 10;
    static final long DELAY = 5;

    public static void main(String[] args) {
        long[] arrivals = {3, 12, 8, 17, 21, 5, 26};
        Map<Long, Integer> counts = new TreeMap<>();
        Set<Long> closed = new HashSet<>();
        long maxTime = Long.MIN_VALUE;

        for (long t : arrivals) {
            long start = t - t % SIZE;
            if (closed.contains(start)) {
                System.out.println("t=" + t + " is late, window [" + start + "," + (start + SIZE) + ") is closed: dropped");
                continue;
            }
            counts.merge(start, 1, Integer::sum);
            maxTime = Math.max(maxTime, t);
            long watermark = maxTime - DELAY;
            for (long s : new ArrayList<>(counts.keySet())) {
                if (s + SIZE <= watermark && closed.add(s))
                    System.out.println("watermark " + watermark + ": emit [" + s + "," + (s + SIZE) + ") count=" + counts.get(s));
            }
        }
        for (long s : counts.keySet())
            if (!closed.contains(s))
                System.out.println("still open: [" + s + "," + (s + SIZE) + ") count=" + counts.get(s));
    }
}
```

```output
watermark 12: emit [0,10) count=2
t=5 is late, window [0,10) is closed: dropped
watermark 21: emit [10,20) count=2
still open: [20,30) count=2
```

```notes
16 = "O t=5 pertence a uma janela que já emitiu. Aqui ele é descartado e avisado."
21 = "O watermark fica atrás do maior tempo de evento pelo atraso permitido."
```

```kotlin name=janelas.kt
const val TAMANHO = 10L
const val ATRASO = 5L

fun main() {
    val chegadas = longArrayOf(3, 12, 8, 17, 21, 5, 26)
    val contagem = sortedMapOf<Long, Int>()
    val fechadas = mutableSetOf<Long>()
    var maiorTempo = Long.MIN_VALUE

    for (t in chegadas) {
        val inicio = t - t % TAMANHO
        if (inicio in fechadas) {
            println("t=$t chegou tarde, janela [$inicio,${inicio + TAMANHO}) fechada: descartado")
            continue
        }
        contagem.merge(inicio, 1, Int::plus)
        maiorTempo = maxOf(maiorTempo, t)
        val watermark = maiorTempo - ATRASO
        for ((s, n) in contagem) {
            if (s + TAMANHO <= watermark && fechadas.add(s))
                println("watermark $watermark: emite [$s,${s + TAMANHO}) total=$n")
        }
    }
    for ((s, n) in contagem)
        if (s !in fechadas)
            println("ainda aberta: [$s,${s + TAMANHO}) total=$n")
}
```

```output
watermark 12: emite [0,10) total=2
t=5 chegou tarde, janela [0,10) fechada: descartado
watermark 21: emite [10,20) total=2
ainda aberta: [20,30) total=2
```

```notes
12 = "O t=5 pertence a uma janela que já emitiu. Aqui ele é descartado e avisado."
18 = "O watermark fica atrás do maior tempo de evento pelo atraso permitido."
```

```python name=janelas.py
TAMANHO = 10
ATRASO = 5

chegadas = [3, 12, 8, 17, 21, 5, 26]
contagens: dict[int, int] = {}
fechadas: set[int] = set()
maior_instante = 0

for t in chegadas:
    inicio = t - t % TAMANHO
    if inicio in fechadas:
        print(f"t={t} atrasado, janela [{inicio},{inicio + TAMANHO}) "
              "já fechada: descartado")
        continue
    contagens[inicio] = contagens.get(inicio, 0) + 1
    maior_instante = max(maior_instante, t)
    watermark = maior_instante - ATRASO
    for j, total in sorted(contagens.items()):
        if j + TAMANHO <= watermark and j not in fechadas:
            fechadas.add(j)
            print(f"watermark {watermark}: emite [{j},{j + TAMANHO}) "
                  f"total={total}")
for j, total in sorted(contagens.items()):
    if j not in fechadas:
        print(f"ainda aberta: [{j},{j + TAMANHO}) total={total}")
```

```output
watermark 12: emite [0,10) total=2
t=5 atrasado, janela [0,10) já fechada: descartado
watermark 21: emite [10,20) total=2
ainda aberta: [20,30) total=2
```

```notes
11 = "O t=5 pertence a uma janela que já emitiu. Aqui ele é descartado e avisado."
17 = "O watermark fica atrás do maior tempo de evento pelo atraso permitido."
```

```typescript name=janelas.ts
const TAMANHO = 10;
const ATRASO = 5;

const chegadas = [3, 12, 8, 17, 21, 5, 26];
const contagens = new Map<number, number>();
const fechadas = new Set<number>();
let maiorInstante = -Infinity;

for (const t of chegadas) {
  const inicio = t - (t % TAMANHO);
  if (fechadas.has(inicio)) {
    console.log(`t=${t} atrasado, janela [${inicio},${inicio + TAMANHO}) já fechada: descartado`);
    continue;
  }
  contagens.set(inicio, (contagens.get(inicio) ?? 0) + 1);
  maiorInstante = Math.max(maiorInstante, t);
  const watermark = maiorInstante - ATRASO;
  for (const [j, total] of contagens) {
    if (j + TAMANHO <= watermark && !fechadas.has(j)) {
      fechadas.add(j);
      console.log(`watermark ${watermark}: emite [${j},${j + TAMANHO}) total=${total}`);
    }
  }
}
for (const [j, total] of contagens)
  if (!fechadas.has(j))
    console.log(`ainda aberta: [${j},${j + TAMANHO}) total=${total}`);
```

```output
watermark 12: emite [0,10) total=2
t=5 atrasado, janela [0,10) já fechada: descartado
watermark 21: emite [10,20) total=2
ainda aberta: [20,30) total=2
```

```notes
12 = "O t=5 pertence a uma janela que já emitiu. Aqui ele é descartado e avisado."
17 = "O watermark fica atrás do maior tempo de evento pelo atraso permitido."
```

```go name=janelas.go
package main

import (
	"fmt"
	"maps"
	"math"
	"slices"
)

const (
	tamanho = 10
	atraso  = 5
)

func main() {
	chegadas := []int{3, 12, 8, 17, 21, 5, 26}
	contagens := map[int]int{}
	fechadas := map[int]bool{}
	maiorInstante := math.MinInt

	for _, t := range chegadas {
		inicio := t - t%tamanho
		if fechadas[inicio] {
			fmt.Printf("t=%d atrasado, janela [%d,%d) já fechada: descartado\n", t, inicio, inicio+tamanho)
			continue
		}
		contagens[inicio]++
		maiorInstante = max(maiorInstante, t)
		watermark := maiorInstante - atraso
		for _, j := range slices.Sorted(maps.Keys(contagens)) {
			if j+tamanho <= watermark && !fechadas[j] {
				fechadas[j] = true
				fmt.Printf("watermark %d: emite [%d,%d) total=%d\n", watermark, j, j+tamanho, contagens[j])
			}
		}
	}
	for _, j := range slices.Sorted(maps.Keys(contagens)) {
		if !fechadas[j] {
			fmt.Printf("ainda aberta: [%d,%d) total=%d\n", j, j+tamanho, contagens[j])
		}
	}
}
```

```output
watermark 12: emite [0,10) total=2
t=5 atrasado, janela [0,10) já fechada: descartado
watermark 21: emite [10,20) total=2
ainda aberta: [20,30) total=2
```

```notes
24 = "t=5 é de uma janela que já saiu. Aqui ele é descartado e avisado."
29 = "O watermark fica atrás do tempo de evento mais novo pelo atraso tolerado."
```

```ruby name=janelas.rb
TAMANHO = 10
ATRASO = 5

contagem = Hash.new(0)
fechadas = Set.new
maior_tempo = 0

[3, 12, 8, 17, 21, 5, 26].each do |t|
  inicio = t - (t % TAMANHO)
  if fechadas.include?(inicio)
    puts "t=#{t} chegou tarde, janela [#{inicio},#{inicio + TAMANHO}) fechada: descartado"
    next
  end
  contagem[inicio] += 1
  maior_tempo = [maior_tempo, t].max
  watermark = maior_tempo - ATRASO
  contagem.sort.each do |s, n|
    next unless s + TAMANHO <= watermark && fechadas.add?(s)

    puts "watermark #{watermark}: emite [#{s},#{s + TAMANHO}) total=#{n}"
  end
end

contagem.except(*fechadas).sort.each do |s, n|
  puts "ainda aberta: [#{s},#{s + TAMANHO}) total=#{n}"
end
```

```output
watermark 12: emite [0,10) total=2
t=5 chegou tarde, janela [0,10) fechada: descartado
watermark 21: emite [10,20) total=2
ainda aberta: [20,30) total=2
```

```notes
10 = "O t=5 pertence a uma janela que já emitiu. Aqui ele é descartado e avisado."
16 = "O watermark fica atrás do maior tempo de evento pelo atraso permitido."
```

## incident-late.txt

{{quiz:c4-incident-1}}

# Uma vez, na prática

- Isto vai além de Exactly-once: até onde o Kafka vai: o que um pipeline faz para o efeito, e não a entrega, acontecer uma vez.
- Uma queda entre a escrita e a posição salva repete trabalho.
- Commitar junto, escrever por chave ou deduplicar; a chave vem da entrada.

## idea.md

```md
# Uma vez, na prática
- Um processador lê, calcula, escreve e salva sua posição. Uma queda entre a escrita e o salvamento repete tudo desde a última posição salva.
- Três formas de tornar a repetição inofensiva:
- **Commitar junto**: a saída e a nova posição num só passo atômico, ou um checkpoint de estado e posições, com a saída liberada quando o checkpoint termina.
- **Destino idempotente**: escreva por uma chave, e a repetição sobrescreve com o mesmo valor.
- **Deduplicar**: lembre os ids já aplicados.
- A chave é **determinística**: feita da entrada (origem, partição, offset), não de um id aleatório, do relógio ou de um contador de tentativas. Senão cada tentativa é um efeito novo.
- O cálculo também é determinístico: a mesma entrada dá a mesma saída, ou a repetição escreve outro valor sob a mesma chave.
- Um efeito fora do seu controle, como um pagamento, precisa de uma chave que o provedor respeite.
```

```panel
kind = "flow"
title = "De onde vem a repetição"
steps = [
  "ler offsets 3 a 4",
  "escrever os efeitos",
  "queda",
  "restart na posição salva 3",
  "ler offsets 3 a 4 de novo",
]
```

## Replay.java

```java
import java.util.*;

public class Replay {
    static int committed = 0;                       // the saved input position
    static int attempt = 0;                         // counts every effect made
    static List<String> appendSink = new ArrayList<>();
    static Map<String, Integer> upsertSink = new TreeMap<>();
    static Map<String, Integer> randomKeySink = new TreeMap<>();

    static void run(int[] amounts, int crashAfter) {
        for (int offset = committed; offset < amounts.length; offset++) {
            appendSink.add("credit " + amounts[offset]);
            upsertSink.put("p0:" + offset, amounts[offset]);
            randomKeySink.put("effect-" + (++attempt), amounts[offset]);
            if (offset == crashAfter) return;       // dies before the next checkpoint
            if ((offset + 1) % 3 == 0) committed = offset + 1;
        }
    }

    public static void main(String[] args) {
        int[] amounts = {10, 20, 30, 40, 50, 60};
        run(amounts, 4);                            // crash after offset 4
        System.out.println("restart from position " + committed);
        run(amounts, -1);
        System.out.println("append sink    : " + appendSink.size() + " credits");
        System.out.println("offset key     : " + upsertSink.size() + " credits");
        System.out.println("per-attempt key: " + randomKeySink.size() + " credits");
    }
}
```

```output
restart from position 3
append sink    : 8 credits
offset key     : 6 credits
per-attempt key: 8 credits
```

```notes
13 = "A chave é montada com a posição da entrada: a repetição cai na mesma entrada."
14 = "Uma chave vinda de um contador muda a cada tentativa, então a repetição é um efeito novo."
```

```kotlin name=releitura.kt
var confirmado = 0                          // a posição de entrada salva
var tentativa = 0                           // conta cada efeito feito
val saidaAnexada = mutableListOf<String>()
val saidaPorOffset = sortedMapOf<String, Int>()
val saidaPorTentativa = sortedMapOf<String, Int>()

fun rodar(valores: IntArray, quedaApos: Int) {
    for (offset in confirmado until valores.size) {
        saidaAnexada += "crédito ${valores[offset]}"
        saidaPorOffset["p0:$offset"] = valores[offset]
        saidaPorTentativa["efeito-${++tentativa}"] = valores[offset]
        if (offset == quedaApos) return     // morre antes do próximo checkpoint
        if ((offset + 1) % 3 == 0) confirmado = offset + 1
    }
}

fun main() {
    val valores = intArrayOf(10, 20, 30, 40, 50, 60)
    rodar(valores, 4)                       // cai depois do offset 4
    println("recomeça da posição $confirmado")
    rodar(valores, -1)
    println("saída anexando    : ${saidaAnexada.size} créditos")
    println("chave pelo offset : ${saidaPorOffset.size} créditos")
    println("chave por tentativa: ${saidaPorTentativa.size} créditos")
}
```

```output
recomeça da posição 3
saída anexando    : 8 créditos
chave pelo offset : 6 créditos
chave por tentativa: 8 créditos
```

```notes
10 = "A chave é montada com a posição da entrada: a repetição cai na mesma entrada."
11 = "Uma chave vinda de um contador muda a cada tentativa, então a repetição é um efeito novo."
```

```python name=releitura.py
confirmada = 0                          # a posição de entrada salva
tentativa = 0                           # conta cada efeito feito
destino_anexo: list[str] = []
destino_upsert: dict[str, int] = {}
destino_aleatorio: dict[str, int] = {}


def rodar(valores: list[int], queda_apos: int) -> None:
    global confirmada, tentativa
    for offset in range(confirmada, len(valores)):
        destino_anexo.append(f"crédito {valores[offset]}")
        destino_upsert[f"p0:{offset}"] = valores[offset]
        tentativa += 1
        destino_aleatorio[f"efeito-{tentativa}"] = valores[offset]
        if offset == queda_apos:
            return                      # cai antes do próximo checkpoint
        if (offset + 1) % 3 == 0:
            confirmada = offset + 1


valores = [10, 20, 30, 40, 50, 60]
rodar(valores, 4)                       # queda depois do offset 4
print("recomeça da posição", confirmada)
rodar(valores, -1)
print(f"só acrescenta      : {len(destino_anexo)} créditos")
print(f"chave do offset    : {len(destino_upsert)} créditos")
print(f"chave por tentativa: {len(destino_aleatorio)} créditos")
```

```output
recomeça da posição 3
só acrescenta      : 8 créditos
chave do offset    : 6 créditos
chave por tentativa: 8 créditos
```

```notes
12 = "A chave é montada com a posição da entrada: a repetição cai na mesma entrada."
14 = "Uma chave vinda de um contador muda a cada tentativa, então a repetição é um efeito novo."
```

```typescript name=releitura.ts
let confirmada = 0;                      // a posição de entrada salva
let tentativa = 0;                       // conta cada efeito feito
const destinoAnexo: string[] = [];
const destinoUpsert = new Map<string, number>();
const destinoAleatorio = new Map<string, number>();

function rodar(valores: number[], quedaApos: number) {
  for (let offset = confirmada; offset < valores.length; offset++) {
    destinoAnexo.push(`crédito ${valores[offset]}`);
    destinoUpsert.set(`p0:${offset}`, valores[offset]);
    destinoAleatorio.set(`efeito-${++tentativa}`, valores[offset]);
    if (offset === quedaApos) return;        // cai antes do próximo checkpoint
    if ((offset + 1) % 3 === 0) confirmada = offset + 1;
  }
}

const valores = [10, 20, 30, 40, 50, 60];
rodar(valores, 4);                           // queda depois do offset 4
console.log(`recomeça da posição ${confirmada}`);
rodar(valores, -1);
console.log(`só acrescenta      : ${destinoAnexo.length} créditos`);
console.log(`chave do offset    : ${destinoUpsert.size} créditos`);
console.log(`chave por tentativa: ${destinoAleatorio.size} créditos`);
```

```output
recomeça da posição 3
só acrescenta      : 8 créditos
chave do offset    : 6 créditos
chave por tentativa: 8 créditos
```

```notes
10 = "A chave é montada com a posição da entrada: a repetição cai na mesma entrada."
11 = "Uma chave vinda de um contador muda a cada tentativa, então a repetição é um efeito novo."
```

```go name=releitura.go
package main

import "fmt"

var (
	confirmada       int // a posição de entrada salva
	tentativa        int // conta cada efeito feito
	destinoAnexo     []string
	destinoUpsert    = map[string]int{}
	destinoAleatorio = map[string]int{}
)

func rodar(valores []int, quedaApos int) {
	for offset := confirmada; offset < len(valores); offset++ {
		destinoAnexo = append(destinoAnexo, fmt.Sprint("crédito ", valores[offset]))
		destinoUpsert[fmt.Sprint("p0:", offset)] = valores[offset]
		tentativa++
		destinoAleatorio[fmt.Sprint("efeito-", tentativa)] = valores[offset]
		if offset == quedaApos {
			return // cai antes do próximo checkpoint
		}
		if (offset+1)%3 == 0 {
			confirmada = offset + 1
		}
	}
}

func main() {
	valores := []int{10, 20, 30, 40, 50, 60}
	rodar(valores, 4) // queda depois do offset 4
	fmt.Println("recomeça da posição", confirmada)
	rodar(valores, -1)
	fmt.Println("só acrescenta      :", len(destinoAnexo), "créditos")
	fmt.Println("chave do offset    :", len(destinoUpsert), "créditos")
	fmt.Println("chave por tentativa:", len(destinoAleatorio), "créditos")
}
```

```output
recomeça da posição 3
só acrescenta      : 8 créditos
chave do offset    : 6 créditos
chave por tentativa: 8 créditos
```

```notes
16 = "A chave nasce da posição da entrada: a repetição cai no mesmo registro."
18 = "Uma chave de contador muda a cada tentativa, e a repetição vira um efeito novo."
```

```ruby name=releitura.rb
class Tarefa
  attr_reader :confirmado, :saida_anexada, :por_offset, :por_tentativa

  def initialize
    @confirmado = 0 # a posição de entrada salva
    @tentativa = 0 # conta cada efeito feito
    @saida_anexada = []
    @por_offset = {}
    @por_tentativa = {}
  end

  def rodar(valores, queda_apos = nil)
    (confirmado...valores.size).each do |offset|
      @saida_anexada << "crédito #{valores[offset]}"
      @por_offset["p0:#{offset}"] = valores[offset]
      @por_tentativa["efeito-#{@tentativa += 1}"] = valores[offset]
      break if offset == queda_apos # morre antes do próximo checkpoint

      @confirmado = offset + 1 if ((offset + 1) % 3).zero?
    end
  end
end

valores = [10, 20, 30, 40, 50, 60]
tarefa = Tarefa.new
tarefa.rodar(valores, 4) # cai depois do offset 4
puts "recomeça da posição #{tarefa.confirmado}"
tarefa.rodar(valores)
puts "saída anexando     : #{tarefa.saida_anexada.size} créditos"
puts "chave pelo offset  : #{tarefa.por_offset.size} créditos"
puts "chave por tentativa: #{tarefa.por_tentativa.size} créditos"
```

```output
recomeça da posição 3
saída anexando     : 8 créditos
chave pelo offset  : 6 créditos
chave por tentativa: 8 créditos
```

```notes
15 = "A chave é montada com a posição da entrada: a repetição cai na mesma entrada."
16 = "Uma chave vinda de um contador muda a cada tentativa, então a repetição é um efeito novo."
```

## trap-effect-key.txt

{{quiz:c5-trap-1}}

# A outbox, lida pelo CDC

- Isto vai além de Gravar e avisar: o que muda quando o log faz o papel do relay.
- O evento da outbox é um contrato; uma tabela crua não é.
- O tipo escolhe o tópico, o id do agregado a chave, o id do evento a deduplicação.

## idea.md

```md
# A outbox, lida pelo CDC
- O dual write, a outbox e o relay por polling foram fundo em Gravar e avisar. Aqui, só o que muda quando o CDC é o relay.
- A aplicação insere o evento em `outbox` na mesma transação da linha de negócio. O conector lê esse insert do WAL e publica. Sem query de polling, sem `published_at` para atualizar.
- A linha pode ser apagada na mesma transação: o insert já está no log, e a tabela fica pequena.
- Colunas: `id` (id único do evento), `aggregate_type`, `aggregate_id`, `type`, `payload`. O tipo escolhe o tópico, `aggregate_id` é a chave da mensagem, e o payload sai como está.
- Capturar direto as tabelas de negócio não é a mesma coisa. Os consumidores passam a depender das suas colunas, e um rename os quebra. O evento da outbox é um contrato que você desenha e versiona.
- A ordem é a ordem de commit no log, não a ordem dos valores de `id`.
- O conector guarda sua posição depois de publicar, então um restart repete alguns eventos. O consumidor descarta repetições pelo `id` do evento.
- Operar o conector e o seu replication slot está em Mais fundo: o que o entrevistador cava, naquele master.
```

```panel
kind = "table"
title = "Duas formas de publicar"
header = ["", "CDC da tabela crua", "Outbox pelo CDC"]
rows = [
  ["Os consumidores veem", "suas colunas", "um evento desenhado"],
  ["Renomear uma coluna", "quebra eles", "fica por dentro"],
  ["Chave da mensagem", "a chave da linha", "id do agregado"],
]
```

## outbox.sql

```sql
-- Uma transação: a linha de negócio e o evento
BEGIN;
INSERT INTO orders (id, customer_id, total)
VALUES (812, 7, 120.00);
INSERT INTO outbox (id, aggregate_type, aggregate_id, type, payload)
VALUES ('evt-0001', 'order', '812', 'OrderPlaced',
        '{"orderId": 812, "total": 120.00}');
-- o insert já está no WAL: a linha pode sair
DELETE FROM outbox WHERE id = 'evt-0001';
COMMIT;
```

```notes
5 = "O conector transforma este insert num evento: o type escolhe o tópico e o aggregate_id a chave."
9 = "Apagar aqui não perde o evento: o log registrou o insert antes do delete."
```

## incident-schema.txt

{{quiz:c6-incident-1}}
