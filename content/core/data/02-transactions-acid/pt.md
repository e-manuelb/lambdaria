+++
title = "Transações, ACID e isolamento"
npc = "Escrivão Tibúrcio"
hello = [
  "Tudo o que se registra aqui vai primeiro ao meu livro de protocolo, a pena. Se a vela apagar, o livro me salva.",
  "Agora, dois escreventes mexendo no mesmo saldo ao mesmo tempo... aí só o isolamento certo segura.",
]
after = "Ler, decidir e gravar em mãos separadas perde depósito. Ponha a regra no próprio UPDATE."

[techniques.atomic-update]
name = "Regra dentro do UPDATE"
desc = "No UPDATE do SQL, saldo = saldo + x ou WHERE saldo >= :valor faz o banco decidir na versão mais nova, em READ COMMITTED; confira as linhas afetadas."

[techniques.optimistic-lock]
name = "Versão no WHERE"
desc = "O UPDATE só passa se a versão ainda for a lida; 0 linhas é conflito, e a aplicação relê e decide de novo (em JPA, @Version)."

[techniques.serializable-retry]
name = "SERIALIZABLE com retentativa"
desc = "Regra que depende de várias linhas (write skew) só é barrada no SERIALIZABLE; o erro 40001 pede repetir a transação inteira."
+++

# Tudo ou nada: o log salva

- A e D vêm do log gravado antes dos dados: o COMMIT só responde depois do fsync do WAL.
- O C é o que eu declarei no esquema; regra de negócio sem constraint é minha.
- Sem transação, cada comando confirma sozinho, e uma queda no meio parte o dinheiro.

## ideia.md

```md
# Tudo ou nada: o log salva
Cartório: tudo vai a caneta no livro de protocolo antes de passar às fichas.
**ACID** (Atomicity, Consistency, Isolation, Durability; Atomicidade, Consistência, Isolamento, Durabilidade) são quatro promessas.
**A e D** saem do **WAL** (Write-Ahead Log, Log de Escrita Antecipada): a mudança vai ao log antes das páginas de dados.
**I** é configurável: assunto do cap. 2.
**C** é só o que você declarou: chave primária, chave estrangeira, UNIQUE, CHECK, NOT NULL.
Sem transação (autocommit), cada UPDATE é uma transação.
```

```notes
4 = "O COMMIT espera o fsync do log, não das páginas. Numa queda, o banco reaplica o log e ignora o que não tem COMMIT."
6 = "CHECK (saldo >= 0) vira regra do banco. Sem isso, \"saldo nunca negativo\" é só do seu código, e depende do isolamento."
```

```panel
kind = "flow"
title = "O caminho de um COMMIT"
steps = [
  "UPDATE",
  "COMMIT",
  "fsync do log",
  "OK ao cliente",
  "páginas de dados",
]
```

## WalAtomicidade.java

```java
import java.util.*;

public class WalAtomicidade {
    // tipo: UPDATE (conta = valor) ou COMMIT
    record Registro(int tx, String tipo,
                    String conta, int valor) {}

    static class Banco {
        Map<String, Integer> disco =
            new TreeMap<>(Map.of("ana", 100,
                                 "bia", 100));
        Map<String, Integer> memoria =
            new TreeMap<>(disco);
        List<Registro> logMem = new ArrayList<>();
        List<Registro> logNoDisco = new ArrayList<>();

        void update(int tx, String c, int v) {
            logMem.add(new Registro(tx, "UPDATE", c, v));
            memoria.put(c, v); // a página vem depois
        }
        void commit(int tx) {
            logMem.add(new Registro(tx, "COMMIT", "", 0));
            logNoDisco.addAll(logMem); // fsync do log
            logMem.clear();
        }
        void cair() { memoria.clear(); logMem.clear(); }
        void recuperar() {
            var ok = new HashSet<Integer>();
            for (var r : logNoDisco)
                if (r.tipo().equals("COMMIT"))
                    ok.add(r.tx());
            memoria.putAll(disco);
            for (var r : logNoDisco)
                if (r.tipo().equals("UPDATE")
                        && ok.contains(r.tx()))
                    memoria.put(r.conta(), r.valor());
        }
    }

    public static void main(String[] args) {
        var b1 = new Banco();
        b1.update(1, "ana", 70);
        b1.cair(); b1.recuperar();
        System.out.println("antes do COMMIT: "
            + b1.memoria);

        var b2 = new Banco();
        b2.update(2, "ana", 70);
        b2.update(2, "bia", 130);
        b2.commit(2);
        System.out.println("disco na queda: "
            + b2.disco);
        b2.cair(); b2.recuperar();
        System.out.println("depois do COMMIT: "
            + b2.memoria);

        var b3 = new Banco(); // autocommit
        b3.update(3, "ana", 70); b3.commit(3);
        b3.cair(); b3.recuperar(); // bia nunca rodou
        int total = b3.memoria.get("ana")
            + b3.memoria.get("bia");
        System.out.println("autocommit: " + b3.memoria
            + " total " + total);
    }
}
```

```output
antes do COMMIT: {ana=100, bia=100}
disco na queda: {ana=100, bia=100}
depois do COMMIT: {ana=70, bia=130}
autocommit: {ana=70, bia=100} total 170
```

```notes
23 = "Durabilidade: o OK do COMMIT só sai depois disto."
27 = "Atomicidade: só reaplica transação com COMMIT no log. O resto some inteiro."
```

```python name=wal_atomicidade.py
from typing import NamedTuple

class Registro(NamedTuple):
    tx: int
    tipo: str  # UPDATE (conta = valor) ou COMMIT
    conta: str = ""
    valor: int = 0

class Banco:
    def __init__(self):
        self.disco = {"ana": 100, "bia": 100}
        self.memoria = dict(self.disco)
        self.log_mem, self.log_no_disco = [], []

    def update(self, tx, conta, valor):
        self.log_mem.append(
            Registro(tx, "UPDATE", conta, valor))
        self.memoria[conta] = valor  # página vem depois

    def commit(self, tx):
        self.log_mem.append(Registro(tx, "COMMIT"))
        self.log_no_disco += self.log_mem  # fsync do log
        self.log_mem.clear()

    def cair(self):
        self.memoria.clear()
        self.log_mem.clear()

    def recuperar(self):
        ok = {r.tx for r in self.log_no_disco
              if r.tipo == "COMMIT"}
        self.memoria = dict(self.disco)
        for r in self.log_no_disco:
            if r.tipo == "UPDATE" and r.tx in ok:
                self.memoria[r.conta] = r.valor

b1 = Banco()
b1.update(1, "ana", 70)
b1.cair()
b1.recuperar()
print(f"antes do COMMIT: {b1.memoria}")

b2 = Banco()
b2.update(2, "ana", 70)
b2.update(2, "bia", 130)
b2.commit(2)
print(f"disco na queda: {b2.disco}")
b2.cair()
b2.recuperar()
print(f"depois do COMMIT: {b2.memoria}")

b3 = Banco()  # autocommit
b3.update(3, "ana", 70)
b3.commit(3)
b3.cair()
b3.recuperar()  # o da bia nem rodou
total = sum(b3.memoria.values())
print(f"autocommit: {b3.memoria} soma {total}")
```

```output
antes do COMMIT: {'ana': 100, 'bia': 100}
disco na queda: {'ana': 100, 'bia': 100}
depois do COMMIT: {'ana': 70, 'bia': 130}
autocommit: {'ana': 70, 'bia': 100} soma 170
```

```notes
24 = "Durabilidade: o OK do COMMIT só sai depois disto."
32 = "Atomicidade: só reaplica quem tem COMMIT no log. O resto some inteiro."
```

```go name=wal_atomicidade.go
package main

import (
	"fmt"
	"maps"
)

// Tipo: UPDATE (conta = valor) ou COMMIT
type Registro struct {
	Tx    int
	Tipo  string
	Conta string
	Valor int
}

type Banco struct {
	disco, memoria   map[string]int
	logMem, logDisco []Registro
}

func novoBanco() *Banco {
	disco := map[string]int{"ana": 100, "bia": 100}
	return &Banco{disco: disco, memoria: maps.Clone(disco)}
}

func (b *Banco) update(tx int, conta string, v int) {
	b.logMem = append(b.logMem, Registro{tx, "UPDATE", conta, v})
	b.memoria[conta] = v // a página vem depois
}

func (b *Banco) commit(tx int) {
	b.logMem = append(b.logMem, Registro{Tx: tx, Tipo: "COMMIT"})
	b.logDisco = append(b.logDisco, b.logMem...) // fsync do log
	b.logMem = nil
}

func (b *Banco) cair() {
	clear(b.memoria)
	b.logMem = nil
}

func (b *Banco) recuperar() {
	ok := map[int]bool{}
	for _, r := range b.logDisco {
		if r.Tipo == "COMMIT" {
			ok[r.Tx] = true
		}
	}
	maps.Copy(b.memoria, b.disco)
	for _, r := range b.logDisco {
		if r.Tipo == "UPDATE" && ok[r.Tx] {
			b.memoria[r.Conta] = r.Valor
		}
	}
}

func main() {
	b1 := novoBanco()
	b1.update(1, "ana", 70)
	b1.cair()
	b1.recuperar()
	fmt.Println("antes do COMMIT:", b1.memoria)

	b2 := novoBanco()
	b2.update(2, "ana", 70)
	b2.update(2, "bia", 130)
	b2.commit(2)
	fmt.Println("disco na queda:", b2.disco)
	b2.cair()
	b2.recuperar()
	fmt.Println("depois do COMMIT:", b2.memoria)

	b3 := novoBanco() // autocommit
	b3.update(3, "ana", 70)
	b3.commit(3)
	b3.cair()
	b3.recuperar() // bia nunca rodou
	total := b3.memoria["ana"] + b3.memoria["bia"]
	fmt.Println("autocommit:", b3.memoria, "total", total)
}
```

```output
antes do COMMIT: map[ana:100 bia:100]
disco na queda: map[ana:100 bia:100]
depois do COMMIT: map[ana:70 bia:130]
autocommit: map[ana:70 bia:100] total 170
```

```notes
33 = "Durabilidade: o OK do COMMIT só sai depois disto."
42 = "Atomicidade: só reaplica transação com COMMIT no log. O resto some inteiro."
```

```typescript name=wal-atomicidade.ts
// tipo: UPDATE (conta = valor) ou COMMIT
type Registro =
  | { tx: number; tipo: "UPDATE"; conta: string; valor: number }
  | { tx: number; tipo: "COMMIT" };

class Banco {
  disco = new Map([["ana", 100], ["bia", 100]]);
  memoria = new Map(this.disco);
  logMem: Registro[] = [];
  logNoDisco: Registro[] = [];

  update(tx: number, c: string, v: number): void {
    this.logMem.push(
      { tx, tipo: "UPDATE", conta: c, valor: v });
    this.memoria.set(c, v); // a página vem depois
  }
  commit(tx: number): void {
    this.logMem.push({ tx, tipo: "COMMIT" });
    this.logNoDisco.push(...this.logMem); // fsync do log
    this.logMem = [];
  }
  cair(): void {
    this.memoria.clear();
    this.logMem = [];
  }
  recuperar(): void {
    const ok = new Set<number>();
    for (const r of this.logNoDisco)
      if (r.tipo === "COMMIT") ok.add(r.tx);
    this.memoria = new Map(this.disco);
    for (const r of this.logNoDisco)
      if (r.tipo === "UPDATE" && ok.has(r.tx))
        this.memoria.set(r.conta, r.valor);
  }
}

const ver = (m: Map<string, number>): string =>
  JSON.stringify(Object.fromEntries(m));

const b1 = new Banco();
b1.update(1, "ana", 70);
b1.cair();
b1.recuperar();
console.log(`antes do COMMIT: ${ver(b1.memoria)}`);

const b2 = new Banco();
b2.update(2, "ana", 70);
b2.update(2, "bia", 130);
b2.commit(2);
console.log(`disco na queda: ${ver(b2.disco)}`);
b2.cair();
b2.recuperar();
console.log(`depois do COMMIT: ${ver(b2.memoria)}`);

const b3 = new Banco(); // autocommit
b3.update(3, "ana", 70);
b3.commit(3);
b3.cair();
b3.recuperar(); // bia nunca rodou
const total = [...b3.memoria.values()]
  .reduce((s, v) => s + v, 0);
console.log(`autocommit: ${ver(b3.memoria)} total ${total}`);
```

```output
antes do COMMIT: {"ana":100,"bia":100}
disco na queda: {"ana":100,"bia":100}
depois do COMMIT: {"ana":70,"bia":130}
autocommit: {"ana":70,"bia":100} total 170
```

```notes
19 = "Durabilidade: o OK do COMMIT só sai depois disto."
29 = "Atomicidade: só reaplica transação com COMMIT no log. O resto some inteiro."
```

```kotlin name=wal_atomicidade.kt
sealed interface Registro {
    val tx: Int
}
data class Atualizacao(
    override val tx: Int, val conta: String, val valor: Int,
) : Registro
data class Confirmacao(override val tx: Int) : Registro

class Banco {
    val disco = sortedMapOf("ana" to 100, "bia" to 100)
    val memoria = disco.toSortedMap()
    private val logMemoria = mutableListOf<Registro>()
    private val logDisco = mutableListOf<Registro>()

    fun update(tx: Int, conta: String, valor: Int) {
        logMemoria += Atualizacao(tx, conta, valor)
        memoria[conta] = valor // a página vem depois
    }

    fun commit(tx: Int) {
        logMemoria += Confirmacao(tx)
        logDisco += logMemoria // fsync do log
        logMemoria.clear()
    }

    fun cair() {
        memoria.clear()
        logMemoria.clear()
    }

    fun recuperar() {
        val confirmadas = logDisco.filterIsInstance<Confirmacao>()
            .map { it.tx }.toSet()
        memoria.putAll(disco)
        logDisco.filterIsInstance<Atualizacao>()
            .filter { it.tx in confirmadas }
            .forEach { memoria[it.conta] = it.valor }
    }
}

fun main() {
    val primeiro = Banco()
    primeiro.update(1, "ana", 70)
    primeiro.cair()
    primeiro.recuperar()
    println("antes do COMMIT: ${primeiro.memoria}")

    val segundo = Banco()
    segundo.update(2, "ana", 70)
    segundo.update(2, "bia", 130)
    segundo.commit(2)
    println("disco na queda: ${segundo.disco}")
    segundo.cair()
    segundo.recuperar()
    println("depois do COMMIT: ${segundo.memoria}")

    val terceiro = Banco() // autocommit
    terceiro.update(3, "ana", 70)
    terceiro.commit(3)
    terceiro.cair()
    terceiro.recuperar() // bia nunca rodou
    val total = terceiro.memoria.values.sum()
    println("autocommit: ${terceiro.memoria} total $total")
}
```

```output
antes do COMMIT: {ana=100, bia=100}
disco na queda: {ana=100, bia=100}
depois do COMMIT: {ana=70, bia=130}
autocommit: {ana=70, bia=100} total 170
```

```notes
22 = "O `COMMIT` só volta depois que o log está no disco; a página de dados pode esperar."
```

```php name=atomicidade_wal.php
<?php

declare(strict_types=1);

final readonly class Registro
{
    public function __construct(public int $tx,
        public string $tipo, public string $conta = "",
        public int $valor = 0) {}
}

final class Banco
{
    /** @var array<string, int> */
    public array $disco = ["ana" => 100, "bia" => 100];
    /** @var array<string, int> */
    public array $memoria = ["ana" => 100, "bia" => 100];
    /** @var list<Registro> */
    private array $logNaMemoria = [];
    /** @var list<Registro> */
    private array $logNoDisco = [];

    public function atualizar(int $tx, string $conta, int $v): void
    {
        $this->logNaMemoria[] =
            new Registro($tx, "UPDATE", $conta, $v);
        $this->memoria[$conta] = $v; // a página vem depois
    }

    public function commit(int $tx): void
    {
        $this->logNaMemoria[] = new Registro($tx, "COMMIT");
        array_push($this->logNoDisco, ...$this->logNaMemoria);
        $this->logNaMemoria = []; // fsync do log feito
    }

    public function cairERecuperar(): void
    {
        $this->logNaMemoria = [];
        $this->memoria = $this->disco; // o array é copiado
        $confirmadas = [];
        foreach ($this->logNoDisco as $r) {
            if ($r->tipo === "COMMIT") {
                $confirmadas[$r->tx] = true;
            }
        }
        foreach ($this->logNoDisco as $r) {
            if ($r->tipo === "UPDATE" && isset($confirmadas[$r->tx])) {
                $this->memoria[$r->conta] = $r->valor;
            }
        }
    }
}

$primeiro = new Banco();
$primeiro->atualizar(1, "ana", 70);
$primeiro->cairERecuperar();
echo "antes do COMMIT: ", json_encode($primeiro->memoria), "\n";

$segundo = new Banco();
$segundo->atualizar(2, "ana", 70);
$segundo->atualizar(2, "bia", 130);
$segundo->commit(2);
echo "disco na queda: ", json_encode($segundo->disco), "\n";
$segundo->cairERecuperar();
echo "depois do COMMIT: ", json_encode($segundo->memoria), "\n";

$terceiro = new Banco(); // autocommit
$terceiro->atualizar(3, "ana", 70);
$terceiro->commit(3);
$terceiro->cairERecuperar(); // bia nunca rodou
echo "autocommit: ", json_encode($terceiro->memoria),
    " soma ", array_sum($terceiro->memoria), "\n";
```

```output
antes do COMMIT: {"ana":100,"bia":100}
disco na queda: {"ana":100,"bia":100}
depois do COMMIT: {"ana":70,"bia":130}
autocommit: {"ana":70,"bia":100} soma 170
```

```notes
33 = "Durabilidade: o OK do COMMIT só sai depois disso."
40 = "Array em PHP é um valor: aqui nasce uma cópia do disco, e escrever na memória não mexe no disco."
```

## incidente-autocommit.log

{{quiz:c1-incident-1}}

# O que cada nível deixa passar

- Com MVCC cada transação lê pela sua foto, e leitor não bloqueia escritor.
- READ COMMITTED tira a foto a cada comando; REPEATABLE READ, uma vez, no 1º comando.
- Lost update passa em READ COMMITTED e vira 40001 em REPEATABLE READ; write skew só o SERIALIZABLE barra.
- Em READ COMMITTED, SET saldo = saldo + x é seguro: o UPDATE que esperou reavalia na versão nova.

## ideia.md

```md
# O que cada nível deixa passar
Isolamento perfeito seria rodar em fila. Os níveis mais fracos trocam segurança por velocidade.
**MVCC** (Multiversion Concurrency Control, Controle de Concorrência Multiversão): o UPDATE cria uma versão nova da linha.
Cada transação lê pela sua **foto** (snapshot), como a cópia da escala tirada de manhã. Leitor não bloqueia escritor.
**READ COMMITTED**: foto nova a cada comando. **REPEATABLE READ**: uma foto por transação.
O padrão do PostgreSQL é READ COMMITTED. O padrão quase nunca é o mais seguro.
**SERIALIZABLE** é o **SSI** (Serializable Snapshot Isolation, Isolamento de Snapshot Serializável): aborta uma com 40001.
```

```notes
5 = "Por isso duas leituras na mesma transação em READ COMMITTED podem dar valores diferentes."
6 = "O Spring não muda isso: @Transactional sem isolation usa o padrão do banco."
7 = "Write skew: cada transação lê várias linhas, decide e altera uma linha diferente. Sem linha disputada, só o SSI percebe."
```

```panel
kind = "table"
title = "Anomalia x nível, no PostgreSQL 16"
caption = "READ UNCOMMITTED roda como READ COMMITTED. MySQL e Oracle se comportam diferente com o mesmo nome."
header = ["Anomalia", "READ COMMITTED", "REPEATABLE READ", "SERIALIZABLE"]
rows = [
  ["leitura suja", "não", "não", "não"],
  ["leitura não repetível", "sim", "não", "não"],
  ["lost update", "sim", "40001", "40001"],
  ["write skew", "sim", "sim", "40001"],
]
```

## DoisDepositos.java

```java
public class DoisDepositos {
    static int saldo, versao;

    static void reset() { saldo = 100; versao = 1; }

    // REPEATABLE READ: a linha mudou depois
    // da minha foto? O banco aborta com 40001.
    static String gravarRR(int foto, int novo) {
        if (versao != foto) return "ERROR 40001";
        saldo = novo;
        versao++;
        return "UPDATE 1";
    }

    public static void main(String[] args) {
        reset(); // READ COMMITTED, ler e gravar
        int a = saldo, b = saldo; // os dois leem 100
        saldo = a + 30;  // depósito de A
        saldo = b + 50;  // B grava sobre o 100
        System.out.println("RC ler e gravar: " + saldo);

        reset(); // UPDATE ... SET saldo = saldo + x
        saldo = saldo + 30;
        saldo = saldo + 50; // reavalia a versão nova
        System.out.println("RC saldo + x:    " + saldo);

        reset(); // REPEATABLE READ, ler e gravar
        int fotoA = versao, fotoB = versao;
        a = saldo;
        b = saldo;
        String ra = gravarRR(fotoA, a + 30);
        String rb = gravarRR(fotoB, b + 50);
        System.out.println("RR A: " + ra + ", B: " + rb);
        System.out.println("RR saldo: " + saldo
            + " (B repete a transação inteira)");
    }
}
```

```output
RC ler e gravar: 150
RC saldo + x:    180
RR A: UPDATE 1, B: ERROR 40001
RR saldo: 130 (B repete a transação inteira)
```

```notes
19 = "B calculou com o 100 velho: o lock da linha só fez B esperar. O depósito de 30 some sem erro."
24 = "Em READ COMMITTED o banco reavalia sobre a versão nova. Em REPEATABLE READ, esta mesma linha também daria 40001."
```

```python name=dois_depositos.py
saldo, versao = 100, 1

def reset():
    global saldo, versao
    saldo, versao = 100, 1

# REPEATABLE READ: a linha mudou depois do
# meu retrato? O banco aborta com 40001.
def gravar_rr(retrato, novo):
    global saldo, versao
    if versao != retrato:
        return "ERROR 40001"
    saldo, versao = novo, versao + 1
    return "UPDATE 1"

reset()  # READ COMMITTED, ler e gravar
a = b = saldo  # os dois leem 100
saldo = a + 30  # depósito de A
saldo = b + 50  # B grava em cima do 100
print(f"RC ler e gravar:   {saldo}")

reset()  # UPDATE ... SET saldo = saldo + x
saldo = saldo + 30
saldo = saldo + 50  # reavalia a versão nova
print(f"RC saldo + x:      {saldo}")

reset()  # REPEATABLE READ, ler e gravar
retrato_a = retrato_b = versao
a = b = saldo
ra = gravar_rr(retrato_a, a + 30)
rb = gravar_rr(retrato_b, b + 50)
print(f"RR A: {ra}, B: {rb}")
print(f"RR saldo: {saldo}"
      " (B repete a transação inteira)")
```

```output
RC ler e gravar:   150
RC saldo + x:      180
RR A: UPDATE 1, B: ERROR 40001
RR saldo: 130 (B repete a transação inteira)
```

```notes
22 = "B calculou com o 100 velho: o lock da linha só faz B esperar. O depósito de 30 de A some sem erro."
27 = "Em READ COMMITTED o banco reavalia na versão nova. Em REPEATABLE READ, esta mesma linha também daria 40001."
```

```go name=dois_depositos.go
package main

import "fmt"

var saldo, versao int

func reset() { saldo, versao = 100, 1 }

// REPEATABLE READ: a linha mudou depois
// da minha foto? O banco aborta com 40001.
func gravarRR(foto, novo int) string {
	if versao != foto {
		return "ERROR 40001"
	}
	saldo = novo
	versao++
	return "UPDATE 1"
}

func main() {
	reset()              // READ COMMITTED, ler e gravar
	a, b := saldo, saldo // os dois leem 100
	saldo = a + 30       // depósito de A
	saldo = b + 50       // B grava sobre o 100
	fmt.Println("RC ler e gravar:", saldo)

	reset() // UPDATE ... SET saldo = saldo + x
	saldo = saldo + 30
	saldo = saldo + 50 // reavalia a versão nova
	fmt.Println("RC saldo + x:   ", saldo)

	reset() // REPEATABLE READ, ler e gravar
	fotoA, fotoB := versao, versao
	a = saldo
	b = saldo
	ra := gravarRR(fotoA, a+30)
	rb := gravarRR(fotoB, b+50)
	fmt.Println("RR A: " + ra + ", B: " + rb)
	fmt.Println("RR saldo:", saldo,
		"(B repete a transação inteira)")
}
```

```output
RC ler e gravar: 150
RC saldo + x:    180
RR A: UPDATE 1, B: ERROR 40001
RR saldo: 130 (B repete a transação inteira)
```

```notes
24 = "B calculou com o 100 velho: o lock da linha só fez B esperar. O depósito de 30 some sem erro."
29 = "Em READ COMMITTED o banco reavalia sobre a versão nova. Em REPEATABLE READ, esta mesma linha também daria 40001."
```

```typescript name=dois-depositos.ts
let saldo = 100;
let versao = 1;

function reset(): void {
  saldo = 100;
  versao = 1;
}

// REPEATABLE READ: a linha mudou depois
// da minha foto? O banco aborta com 40001.
function gravarRR(foto: number, novo: number): string {
  if (versao !== foto) return "ERROR 40001";
  saldo = novo;
  versao++;
  return "UPDATE 1";
}

reset(); // READ COMMITTED, ler e gravar
let a = saldo;
let b = saldo; // os dois leem 100
saldo = a + 30; // depósito de A
saldo = b + 50; // B grava sobre o 100
console.log(`RC ler e gravar: ${saldo}`);

reset(); // UPDATE ... SET saldo = saldo + x
saldo = saldo + 30;
saldo = saldo + 50; // reavalia a versão nova
console.log(`RC saldo + x:    ${saldo}`);

reset(); // REPEATABLE READ, ler e gravar
const fotoA = versao;
const fotoB = versao;
a = saldo;
b = saldo;
const ra = gravarRR(fotoA, a + 30);
const rb = gravarRR(fotoB, b + 50);
console.log(`RR A: ${ra}, B: ${rb}`);
console.log(`RR saldo: ${saldo}`
  + " (B repete a transação inteira)");
```

```output
RC ler e gravar: 150
RC saldo + x:    180
RR A: UPDATE 1, B: ERROR 40001
RR saldo: 130 (B repete a transação inteira)
```

```notes
22 = "B calculou com o 100 velho: o lock da linha só fez B esperar. O depósito de 30 some sem erro."
27 = "Em READ COMMITTED o banco reavalia sobre a versão nova. Em REPEATABLE READ, esta mesma linha também daria 40001."
```

```kotlin name=dois_depositos.kt
class Conta {
    var saldo = 100
    var versao = 1
        private set

    // REPEATABLE READ: a linha mudou depois
    // da minha foto? O banco aborta com 40001.
    fun gravarRR(foto: Int, novoSaldo: Int): String {
        if (versao != foto) return "ERROR 40001"
        saldo = novoSaldo
        versao++
        return "UPDATE 1"
    }
}

fun main() {
    var conta = Conta() // READ COMMITTED, ler e gravar
    var a = conta.saldo
    var b = conta.saldo // os dois leem 100
    conta.saldo = a + 30 // depósito de A
    conta.saldo = b + 50 // B grava sobre o 100
    println("RC ler e gravar: ${conta.saldo}")

    conta = Conta() // UPDATE ... SET saldo = saldo + x
    conta.saldo += 30
    conta.saldo += 50 // reavalia a versão nova
    println("RC saldo + x:    ${conta.saldo}")

    conta = Conta() // REPEATABLE READ, ler e gravar
    val fotoA = conta.versao
    val fotoB = conta.versao
    a = conta.saldo
    b = conta.saldo
    val resultadoA = conta.gravarRR(fotoA, a + 30)
    val resultadoB = conta.gravarRR(fotoB, b + 50)
    println("RR A: $resultadoA, B: $resultadoB")
    println("RR saldo: ${conta.saldo}" +
        " (B repete a transação inteira)")
}
```

```output
RC ler e gravar: 150
RC saldo + x:    180
RR A: UPDATE 1, B: ERROR 40001
RR saldo: 130 (B repete a transação inteira)
```

```notes
9 = "REPEATABLE READ se recusa a gravar por cima de uma mudança que a foto não viu."
21 = "B grava um valor calculado de uma leitura velha: o depósito de A some."
```

```php name=dois_depositos.php
<?php

declare(strict_types=1);

final class Conta
{
    public int $saldo = 100;
    public int $versao = 1;

    // REPEATABLE READ: a linha mudou depois
    // da minha foto? O banco aborta com 40001.
    public function gravarRR(int $foto, int $valor): string
    {
        if ($this->versao !== $foto) {
            return "ERROR 40001";
        }
        $this->saldo = $valor;
        $this->versao++;
        return "UPDATE 1";
    }
}

$conta = new Conta(); // READ COMMITTED, ler e gravar
$a = $conta->saldo;
$b = $conta->saldo; // os dois leem 100
$conta->saldo = $a + 30; // depósito de A
$conta->saldo = $b + 50; // B grava por cima
echo "RC ler e gravar:   ", $conta->saldo, "\n";

$conta = new Conta(); // SET saldo = saldo + x
$conta->saldo += 30;
$conta->saldo += 50; // reavalia a versão nova
echo "RC saldo + x:      ", $conta->saldo, "\n";

$conta = new Conta(); // REPEATABLE READ
$fotoA = $conta->versao;
$fotoB = $conta->versao;
$a = $conta->saldo;
$b = $conta->saldo;
$resultadoA = $conta->gravarRR($fotoA, $a + 30);
$resultadoB = $conta->gravarRR($fotoB, $b + 50);
echo "RR A: ", $resultadoA, ", B: ", $resultadoB, "\n";
echo "RR saldo: ", $conta->saldo,
    " (B repete a transação inteira)\n";
```

```output
RC ler e gravar:   150
RC saldo + x:      180
RR A: UPDATE 1, B: ERROR 40001
RR saldo: 130 (B repete a transação inteira)
```

```notes
27 = "B calculou sobre o 100 velho: o lock da linha só fez B esperar. O depósito de 30 de A some sem erro."
32 = "Em READ COMMITTED o banco reavalia na versão nova. Em REPEATABLE READ, essa mesma linha também daria 40001."
```

## armadilha.sql

{{quiz:c2-trap-1}}

# Ler, decidir, gravar: as quatro saídas

- @Transactional em READ COMMITTED não protege ler, decidir, gravar: dois pods aprovam o mesmo saldo.
- Primeiro, a regra no WHERE do UPDATE, conferindo as linhas afetadas.
- FOR UPDATE se o conflito é frequente; @Version se é raro ou atravessa requisições; SERIALIZABLE para regra de várias linhas.
- Lock otimista não espera: 0 linhas vira exceção. Quem espera é o pessimista.

## ideia.md

```md
# Quatro saídas, em ordem de preferência
Banheiro do avião: trancar a porta, ou um papel "versão 7" que quem chega confere.
1. **UPDATE condicional**: a regra no WHERE; 0 linhas afetadas = negado.
2. **FOR UPDATE** (pessimista): trava a linha na leitura, e o segundo espera.
3. **@Version** (otimista): o UPDATE só passa se a versão ainda for a lida.
4. **SERIALIZABLE** com retry: o banco detecta e aborta com 40001.
No **JPA** (Jakarta Persistence API, API de Persistência Jakarta), @Lock(PESSIMISTIC_WRITE) gera o FOR UPDATE.
```

```notes
4 = "Travando várias linhas, trave em ordem fixa, por id, para não dar deadlock."
5 = "O Hibernate soma 1 a cada UPDATE e confere no WHERE. 0 linhas vira ObjectOptimisticLockingFailureException."
```

```panel
kind = "table"
title = "Quando usar cada uma"
header = ["Estratégia", "Quando", "Custo"]
rows = [
  ["UPDATE condicional", "a regra cabe num comando", "conferir as linhas afetadas"],
  ["FOR UPDATE", "conflito frequente, lógica longa", "fila; deadlock fora de ordem"],
  ["@Version", "conflito raro, ou formulário e If-Match", "retry vira tempestade sob contenção"],
  ["SERIALIZABLE", "regra de várias linhas (write skew)", "retry em todo lugar"],
]
```

## incidente-saque-duplo.log

{{quiz:c3-incident-1}}

## Saques.java

```java
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.locks.ReentrantLock;

public class Saques {
    static class Conta {
        int saldo = 100, versao = 1;
        // o lock da linha, que o FOR UPDATE pega
        final ReentrantLock linha = new ReentrantLock();
        // UPDATE conta SET saldo = ?, versao = versao + 1
        //  WHERE id = 1 AND versao = ?
        synchronized int gravar(int novo, int lida) {
            if (versao != lida) return 0;
            saldo = novo;
            versao++;
            return 1;
        }
    }

    public static void main(String[] x)
            throws Exception {
        // 1) sem proteção: os dois leem, depois gravam
        var c = new Conta();
        int lidoA = c.saldo, lidoB = c.saldo;
        if (lidoA >= 100) c.saldo = lidoA - 100;
        if (lidoB >= 100) c.saldo = lidoB - 100;
        System.out.println("sem proteção: saldo "
            + c.saldo + ", saíram R$ 200");

        // 2) pessimista: SELECT ... FOR UPDATE
        var p = new Conta();
        var aTravou = new CountDownLatch(1);
        var a = new Thread(() -> {
            p.linha.lock();
            try {
                aTravou.countDown();
                while (!p.linha.hasQueuedThreads())
                    Thread.onSpinWait(); // B na fila
                if (p.saldo >= 100) p.saldo -= 100;
                System.out.println("pessimista: A sacou,"
                    + " COMMIT solta o lock");
            } finally { p.linha.unlock(); }
        });
        var b = new Thread(() -> {
            try { aTravou.await(); }
            catch (InterruptedException e) { return; }
            System.out.println("pessimista: B espera");
            p.linha.lock();
            try {
                System.out.println("pessimista: B lê "
                    + p.saldo + ", saque "
                    + (p.saldo >= 100 ? "ok" : "negado"));
            } finally { p.linha.unlock(); }
        });
        a.start(); b.start(); a.join(); b.join();

        // 3) otimista: os dois leem versao 1
        var o = new Conta();
        int sA = o.saldo, vA = o.versao;
        int sB = o.saldo, vB = o.versao;
        System.out.println("otimista: A grava versao="
            + vA + " → " + o.gravar(sA - 100, vA)
            + " linha");
        int n = o.gravar(sB - 100, vB);
        System.out.println("otimista: B grava versao="
            + vB + " → " + n + " linhas");
        if (n == 0) System.out.println(
            "otimista: B relê " + o.saldo + ", saque "
            + (o.saldo >= 100 ? "ok" : "negado"));
    }
}
```

```output
sem proteção: saldo 0, saíram R$ 200
pessimista: B espera
pessimista: A sacou, COMMIT solta o lock
pessimista: B lê 0, saque negado
otimista: A grava versao=1 → 1 linha
otimista: B grava versao=1 → 0 linhas
otimista: B relê 0, saque negado
```

```notes
47 = "B fica parado aqui até o COMMIT de A, e então lê a versão nova da linha."
63 = "0 linhas: o JPA lança a exceção, e a aplicação relê e decide. Ninguém esperou."
```

```python name=saques.py
from threading import Event, Lock, Thread

class Conta:
    def __init__(self):
        self.saldo, self.versao = 100, 1
        self.linha = Lock()  # o lock de linha do FOR UPDATE
        self._escrita = Lock()

    # UPDATE conta SET saldo = ?,
    #  versao = versao + 1 WHERE id = 1 AND versao = ?
    def gravar(self, novo, lida):
        with self._escrita:
            if self.versao != lida:
                return 0
            self.saldo = novo
            self.versao += 1
            return 1

# 1) sem proteção: os dois leem, depois gravam
c = Conta()
lido_a = lido_b = c.saldo
if lido_a >= 100:
    c.saldo = lido_a - 100
if lido_b >= 100:
    c.saldo = lido_b - 100
print(f"sem proteção: saldo {c.saldo}, saíram R$ 200")

# 2) pessimista: SELECT ... FOR UPDATE
p = Conta()
a_travou, b_espera = Event(), Event()

def cliente_a():
    with p.linha:
        a_travou.set()
        b_espera.wait()  # B vai entrar na fila
        if p.saldo >= 100:
            p.saldo -= 100
        print("pessimista: A sacou,"
              " COMMIT solta o lock")

def cliente_b():
    a_travou.wait()
    print("pessimista: B espera")
    b_espera.set()
    with p.linha:
        ok = "ok" if p.saldo >= 100 else "negado"
        print(f"pessimista: B lê {p.saldo},"
              f" saque {ok}")

threads = [Thread(target=cliente_a), Thread(target=cliente_b)]
for t in threads:
    t.start()
for t in threads:
    t.join()

# 3) otimista: os dois leem versão 1
o = Conta()
saldo_a, v_a = o.saldo, o.versao
saldo_b, v_b = o.saldo, o.versao
print(f"otimista: A grava versao={v_a} →"
      f" {o.gravar(saldo_a - 100, v_a)} linha")
n = o.gravar(saldo_b - 100, v_b)
print(f"otimista: B grava versao={v_b} → {n} linhas")
if n == 0:
    ok = "ok" if o.saldo >= 100 else "negado"
    print(f"otimista: B relê {o.saldo},"
          f" saque {ok}")
```

```output
sem proteção: saldo 0, saíram R$ 200
pessimista: B espera
pessimista: A sacou, COMMIT solta o lock
pessimista: B lê 0, saque negado
otimista: A grava versao=1 → 1 linha
otimista: B grava versao=1 → 0 linhas
otimista: B relê 0, saque negado
```

```notes
47 = "B para no `with p.linha` até o COMMIT de A, e então lê a versão nova da linha."
64 = "0 linhas: com `version_id_col`, o SQLAlchemy lança `StaleDataError`, e a aplicação relê e decide. Ninguém esperou."
```

```go name=saques.go
package main

import (
	"fmt"
	"sync"
)

type Conta struct {
	saldo, versao int
	// o lock da linha, que o FOR UPDATE pega
	linha sync.Mutex
}

// UPDATE conta SET saldo = ?, versao = versao + 1
//
//	WHERE id = 1 AND versao = ?
func (c *Conta) gravar(novo, lida int) int {
	if c.versao != lida {
		return 0
	}
	c.saldo = novo
	c.versao++
	return 1
}

func novaConta() *Conta { return &Conta{saldo: 100, versao: 1} }

func resultado(saldo int) string {
	if saldo >= 100 {
		return "ok"
	}
	return "negado"
}

func main() {
	// 1) sem proteção: os dois leem, depois gravam
	c := novaConta()
	lidoA, lidoB := c.saldo, c.saldo
	if lidoA >= 100 {
		c.saldo = lidoA - 100
	}
	if lidoB >= 100 {
		c.saldo = lidoB - 100
	}
	fmt.Printf("sem proteção: saldo %d, saíram R$ 200\n", c.saldo)

	// 2) pessimista: SELECT ... FOR UPDATE
	p := novaConta()
	aTravou, bEspera := make(chan struct{}), make(chan struct{})
	var wg sync.WaitGroup
	wg.Go(func() {
		p.linha.Lock()
		defer p.linha.Unlock()
		close(aTravou)
		<-bEspera // B está a caminho do lock
		if p.saldo >= 100 {
			p.saldo -= 100
		}
		fmt.Println("pessimista: A sacou, COMMIT solta o lock")
	})
	wg.Go(func() {
		<-aTravou
		fmt.Println("pessimista: B espera")
		close(bEspera)
		p.linha.Lock()
		defer p.linha.Unlock()
		fmt.Printf("pessimista: B lê %d, saque %s\n",
			p.saldo, resultado(p.saldo))
	})
	wg.Wait()

	// 3) otimista: os dois leem versao 1
	o := novaConta()
	sA, vA := o.saldo, o.versao
	sB, vB := o.saldo, o.versao
	fmt.Printf("otimista: A grava versao=%d → %d linha\n",
		vA, o.gravar(sA-100, vA))
	n := o.gravar(sB-100, vB)
	fmt.Printf("otimista: B grava versao=%d → %d linhas\n", vB, n)
	if n == 0 {
		fmt.Printf("otimista: B relê %d, saque %s\n",
			o.saldo, resultado(o.saldo))
	}
}
```

```output
sem proteção: saldo 0, saíram R$ 200
pessimista: B espera
pessimista: A sacou, COMMIT solta o lock
pessimista: B lê 0, saque negado
otimista: A grava versao=1 → 1 linha
otimista: B grava versao=1 → 0 linhas
otimista: B relê 0, saque negado
```

```notes
65 = "B fica parado aqui até o COMMIT de A, e então lê a versão nova da linha."
78 = "0 linhas não é erro: confira a contagem e releia."
```

```typescript name=saques.ts
// o lock da linha, que o FOR UPDATE pega
class Lock {
  #fim: Promise<void> = Promise.resolve();

  async travar(): Promise<() => void> {
    const anterior = this.#fim;
    const { promise, resolve } = Promise.withResolvers<void>();
    this.#fim = promise;
    await anterior;
    return resolve;
  }
}

class Conta {
  saldo = 100;
  versao = 1;
  linha = new Lock();
  // UPDATE conta SET saldo = ?, versao = versao + 1
  //  WHERE id = 1 AND versao = ?
  gravar(novo: number, lida: number): number {
    if (this.versao !== lida) return 0;
    this.saldo = novo;
    this.versao++;
    return 1;
  }
}

const rede = () => new Promise((ok) => setImmediate(ok));
const saque = (s: number) => (s >= 100 ? "ok" : "negado");

// 1) sem proteção: os dois leem, depois gravam
const c = new Conta();
async function semProtecao(): Promise<void> {
  const lido = c.saldo;
  await rede();
  if (lido >= 100) c.saldo = lido - 100;
}
await Promise.all([semProtecao(), semProtecao()]);
console.log(`sem proteção: saldo ${c.saldo},`
  + " saíram R$ 200");

// 2) pessimista: SELECT ... FOR UPDATE
const p = new Conta();
async function sacaA(): Promise<void> {
  const soltar = await p.linha.travar();
  await rede();
  if (p.saldo >= 100) p.saldo -= 100;
  console.log("pessimista: A sacou,"
    + " COMMIT solta o lock");
  soltar();
}
async function sacaB(): Promise<void> {
  console.log("pessimista: B espera");
  const soltar = await p.linha.travar();
  console.log(`pessimista: B lê ${p.saldo}, `
    + `saque ${saque(p.saldo)}`);
  soltar();
}
await Promise.all([sacaA(), sacaB()]);

// 3) otimista: os dois leem versao 1
const o = new Conta();
const sA = o.saldo, vA = o.versao;
const sB = o.saldo, vB = o.versao;
console.log(`otimista: A grava versao=${vA} → `
  + `${o.gravar(sA - 100, vA)} linha`);
const n = o.gravar(sB - 100, vB);
console.log(`otimista: B grava versao=${vB} → `
  + `${n} linhas`);
if (n === 0)
  console.log(`otimista: B relê ${o.saldo}, `
    + `saque ${saque(o.saldo)}`);
```

```output
sem proteção: saldo 0, saíram R$ 200
pessimista: B espera
pessimista: A sacou, COMMIT solta o lock
pessimista: B lê 0, saque negado
otimista: A grava versao=1 → 1 linha
otimista: B grava versao=1 → 0 linhas
otimista: B relê 0, saque negado
```

```notes
54 = "B fica neste `await` até o COMMIT de A, e então lê a versão nova da linha."
67 = "0 linhas: a aplicação precisa conferir a contagem, reler e decidir. Ninguém esperou."
```

```kotlin name=saques.kt
import java.util.concurrent.CountDownLatch
import java.util.concurrent.locks.ReentrantLock
import kotlin.concurrent.thread
import kotlin.concurrent.withLock

class Conta {
    var saldo = 100
    var versao = 1
        private set
    // o lock da linha, que o FOR UPDATE pega
    val linha = ReentrantLock()

    @Synchronized
    fun gravar(novoSaldo: Int, lida: Int): Int {
        if (versao != lida) return 0
        saldo = novoSaldo
        versao++
        return 1
    }
}

fun veredito(saldo: Int) = if (saldo >= 100) "ok" else "negado"

fun main() {
    // 1) sem proteção: os dois leem, depois gravam
    val simples = Conta()
    val lidoA = simples.saldo
    val lidoB = simples.saldo
    if (lidoA >= 100) simples.saldo = lidoA - 100
    if (lidoB >= 100) simples.saldo = lidoB - 100
    println("sem proteção: saldo ${simples.saldo}, saíram R$ 200")

    // 2) pessimista: SELECT ... FOR UPDATE
    val travada = Conta()
    val aTravou = CountDownLatch(1)
    val a = thread {
        travada.linha.withLock {
            aTravou.countDown()
            while (!travada.linha.hasQueuedThreads())
                Thread.onSpinWait() // B na fila
            if (travada.saldo >= 100) travada.saldo -= 100
            println("pessimista: A sacou," +
                " COMMIT solta o lock")
        }
    }
    val b = thread {
        aTravou.await()
        println("pessimista: B espera")
        travada.linha.withLock {
            println("pessimista: B lê ${travada.saldo}," +
                " saque ${veredito(travada.saldo)}")
        }
    }
    a.join()
    b.join()

    // 3) otimista: os dois leem versao 1
    val versionada = Conta()
    val saldoA = versionada.saldo
    val versaoA = versionada.versao
    val saldoB = versionada.saldo
    val versaoB = versionada.versao
    val primeira = versionada.gravar(saldoA - 100, versaoA)
    println("otimista: A grava versao=$versaoA → $primeira linha")
    val segunda = versionada.gravar(saldoB - 100, versaoB)
    println("otimista: B grava versao=$versaoB → $segunda linhas")
    if (segunda == 0) println(
        "otimista: B relê ${versionada.saldo}," +
            " saque ${veredito(versionada.saldo)}")
}
```

```output
sem proteção: saldo 0, saíram R$ 200
pessimista: B espera
pessimista: A sacou, COMMIT solta o lock
pessimista: B lê 0, saque negado
otimista: A grava versao=1 → 1 linha
otimista: B grava versao=1 → 0 linhas
otimista: B relê 0, saque negado
```

```notes
15 = "Zero linhas: alguém mudou antes."
30 = "Mesmo saldo antigo: a primeira gravação se perde."
```

```php name=saques.php
<?php

declare(strict_types=1);

final class Conta
{
    public int $saldo = 100;
    public int $versao = 1;
    private bool $travada = false;
    /** @var list<Fiber<mixed, mixed, mixed, mixed>> */
    private array $fila = [];

    // o lock da linha, que o FOR UPDATE pega
    public function travar(): void
    {
        if ($this->travada) {
            $this->fila[] = Fiber::getCurrent()
                ?? throw new LogicException("sem fiber");
            Fiber::suspend();
        }
        $this->travada = true;
    }

    public function commit(): void
    {
        $this->travada = false;
        array_shift($this->fila)?->resume();
    }

    // UPDATE conta SET saldo = ?, versao = versao + 1
    //  WHERE id = 1 AND versao = ?
    public function gravar(int $valor, int $lida): int
    {
        if ($this->versao !== $lida) {
            return 0;
        }
        $this->saldo = $valor;
        $this->versao++;
        return 1;
    }
}

// 1) sem proteção: os dois leem, depois gravam
$c = new Conta();
$leuA = $c->saldo;
$leuB = $c->saldo;
if ($leuA >= 100) {
    $c->saldo = $leuA - 100;
}
if ($leuB >= 100) {
    $c->saldo = $leuB - 100;
}
echo "sem proteção: saldo ", $c->saldo, ", saíram R$ 200\n";

// 2) pessimista: SELECT ... FOR UPDATE
$p = new Conta();
$a = new Fiber(function () use ($p): void {
    $p->travar();
    Fiber::suspend(); // B chega agora
    if ($p->saldo >= 100) {
        $p->saldo -= 100;
    }
    echo "pessimista: A sacou, COMMIT solta o lock\n";
    $p->commit();
});
$b = new Fiber(function () use ($p): void {
    echo "pessimista: B espera\n";
    $p->travar();
    echo "pessimista: B lê ", $p->saldo, ", saque ",
        $p->saldo >= 100 ? "ok" : "negado", "\n";
    $p->commit();
});
$a->start();
$b->start();
$a->resume();

// 3) otimista: os dois leem versao 1
$o = new Conta();
[$saldoA, $versaoA] = [$o->saldo, $o->versao];
[$saldoB, $versaoB] = [$o->saldo, $o->versao];
echo "otimista: A grava versao=", $versaoA, " → ",
    $o->gravar($saldoA - 100, $versaoA), " linha\n";
$linhas = $o->gravar($saldoB - 100, $versaoB);
echo "otimista: B grava versao=", $versaoB, " → ",
    $linhas, " linhas\n";
if ($linhas === 0) {
    echo "otimista: B relê ", $o->saldo, ", saque ",
        $o->saldo >= 100 ? "ok" : "negado", "\n";
}
```

```output
sem proteção: saldo 0, saíram R$ 200
pessimista: B espera
pessimista: A sacou, COMMIT solta o lock
pessimista: B lê 0, saque negado
otimista: A grava versao=1 → 1 linha
otimista: B grava versao=1 → 0 linhas
otimista: B relê 0, saque negado
```

```notes
59 = "Uma Fiber só pausa onde o código manda: mesma intercalação sempre."
83 = "0 linhas: a aplicação relê e decide. Ninguém ficou esperando."
```

# @Transactional sem surpresas

- @Transactional é um proxy: pega conexão, desliga o autocommit, chama o método e faz COMMIT ou ROLLBACK.
- Rollback só em RuntimeException e Error; checked confirma, a menos que eu declare rollbackFor.
- REQUIRED entra na transação e cai junto com ela; REQUIRES_NEW abre outra, em outra conexão, e confirma sozinha.
- Transação curta: nada de HTTP, e-mail ou fila lá dentro, ou o pool esgota.

## ideia.md

```md
# @Transactional sem surpresas
Reunião: **REQUIRED** chama a pessoa para dentro; **REQUIRES_NEW** decide na sala ao lado e assina na hora.
O proxy pega uma conexão do pool, faz setAutoCommit(false), chama o método e faz COMMIT ou ROLLBACK.
ROLLBACK por padrão só em RuntimeException e Error. Exceção checked confirma.
A transação segura conexão e locks até o fim: mantenha curta.
isolation só vale onde a transação física começa.
```

```notes
2 = "Se a exceção sai de um método REQUIRED, a transação comum fica marcada rollback-only, mesmo que o chamador dê catch."
3 = "this.metodo() não passa pelo proxy: veja o Mestre de Spring por dentro."
4 = "rollbackFor = Exception.class se a regra for desfazer."
5 = "No REQUIRES_NEW, a externa fica suspensa com a conexão e os locks dela; a nova pega outra conexão do pool."
```

```panel
kind = "table"
title = "As duas propagações que dão bug"
header = ["Propagação", "Já existe", "Não existe", "Uso típico"]
rows = [
  ["REQUIRED (padrão)", "entra nela", "abre uma", "quase tudo"],
  ["REQUIRES_NEW", "suspende e abre outra, em outra conexão", "abre uma", "auditoria, log de tentativa"],
]
```

## incidente-rollback-only.log

{{quiz:c4-incident-1}}

## armadilha.java

{{quiz:c4-trap-1}}

# Session e transação sem surpresa {track=python}

- A Session abre a transação no primeiro uso; `with session.begin():` faz COMMIT no fim do bloco e ROLLBACK se qualquer exceção sair dele.
- Uma função que recebe a sessão trabalha na transação de quem chamou; um `Session(engine)` novo pega outra conexão e commita sozinho.
- `begin_nested()` é um SAVEPOINT: dá para desfazer um passo e manter o resto.
- Transação curta: sem HTTP, e-mail ou fila dentro, senão o pool seca.

## ideia.md

```md
# Session e transação sem surpresa
No SQLAlchemy 2.1 a transação pertence à **Session**: não há anotação no método.
`session.add` só marca o objeto. `flush()` manda o SQL pendente, e a transação continua.
`with Session(engine) as session, session.begin():` COMMIT no fim, ROLLBACK com exceção. Python não tem exceção checada.
`session.begin_nested()` abre um **SAVEPOINT**: uma exceção que sai do bloco desfaz só o que foi feito dentro dele.
A transação segura uma conexão do pool e os locks de linha até acabar: mantenha curta.
Por padrão o pool guarda 5 conexões e abre 10 extras; depois disso, o pedido espera até 30 s.
```

```notes
2 = "A Session começa a transação sozinha no primeiro uso (autobegin); chamar `begin()` depois disso lança `InvalidRequestError`."
6 = "`create_engine` aceita `pool_size`, `max_overflow` e `pool_timeout`."
```

```panel
kind = "table"
title = "Três jeitos de chamar um passo"
header = ["Chamada", "Onde roda"]
rows = [
  ["passar a `session`", "a mesma transação"],
  ["`session.begin_nested()`", "um savepoint dentro dela"],
  ["um `Session(engine)` novo", "outra conexão e outra transação"],
]
```

## incidente-rollback-only.log

{{quiz:c4-incident-2}}

## armadilha.py

{{quiz:c4-trap-2}}

# Transações no pgx sem surpresas {track=go}

- O pool abre uma transação com Begin, ou com BeginTx e pgx.TxOptions para escolher o nível.
- Só o que passa pela tx devolvida faz parte dela.
- BeginFunc confirma no nil e desfaz no erro ou no panic.
- À mão: defer tx.Rollback, e confira o que o Commit devolve.

## ideia.md

```md
# Um movimento, uma alça
pool.Begin, pool.BeginTx -> uma pgx.Tx
pgx.BeginFunc: nil confirma, erro desfaz
tx.Exec: dentro da transação
pool.Exec: talvez outra conexão
Comando que falha aborta a tx inteira (25P02).
tx.Begin dentro de uma tx cria um savepoint.
Quem segura a tx assina o movimento todo.
```

```notes
7 = "Desfazer o savepoint descarta só o que veio depois dele."
```

## incidente-reserva.log

{{quiz:c4-incident-3}}

## armadilha.go

{{quiz:c4-trap-3}}

# Transações com pg sem surpresas {track=js-ts}

- BEGIN, COMMIT e ROLLBACK são consultas comuns: todas passam pelo mesmo cliente, pego com pool.connect().
- pool.query usa qualquer conexão livre: não faz parte da minha transação.
- Um comando que falha aborta a transação: até o ROLLBACK, o resto falha.
- Transação curta: sem HTTP, e-mail ou fila dentro; release no finally.

## ideia.md

```md
# A transação mora na conexão
pool.connect() -> um cliente, só meu
BEGIN ... COMMIT / ROLLBACK: consultas comuns
client.query: dentro da transação
pool.query: a conexão que estiver livre
Comando que falha aborta a tx (25P02).
SAVEPOINT s / ROLLBACK TO s: desfaz um passo
Um segundo BEGIN não abre nada: só um aviso.
finally: client.release()
```

```notes
6 = "COMMIT numa transação abortada não lança erro: a resposta traz `command` igual a `ROLLBACK`."
7 = "Voltar ao savepoint tira a transação do estado abortado."
```

```panel
kind = "table"
title = "Onde a consulta roda"
header = ["Chamada", "Onde roda"]
rows = [
  ["`client.query`", "na transação aberta nesse cliente"],
  ["`pool.query`", "em outra conexão, com commit próprio"],
]
```

## incidente-bonus.log

{{quiz:c4-incident-4}}

## armadilha.ts

{{quiz:c4-trap-4}}

# Transações no Exposed sem surpresa {track=kotlin}

- `transaction { }` faz COMMIT quando o bloco termina normalmente e ROLLBACK se uma exceção sair dele. Kotlin não tem exceção checada: nada obriga a um `catch`.
- Uma `transaction` dentro de outra entra na de fora por padrão; `inTopLevelTransaction` abre uma separada, que faz commit sozinha.
- Uma falha do banco (`SQLException`) faz o Exposed rodar o bloco inteiro de novo, até 3 tentativas por padrão.
- Transação curta: nada de HTTP, e-mail ou fila dentro.

## ideia.md

```md
# Transações no Exposed sem surpresa
No Exposed 1.6 a transação é o **bloco**: não há anotação nem proxy.
O bloco é BEGIN e o fim normal dele é COMMIT; uma exceção que sai dele é ROLLBACK.
Uma `transaction { }` aninhada usa a conexão da de fora: o COMMIT só vem no fim do bloco de fora.
Com `useNestedTransactions = true`, o bloco aninhado vira um **SAVEPOINT** e pode ser desfeito sozinho.
`inTopLevelTransaction { }` pega outra conexão: o que ela grava fica mesmo se o bloco de fora falhar.
`maxAttempts` define quantas vezes o bloco pode rodar; 1 desliga a repetição.
A transação segura a conexão e os locks de linha até terminar: mantenha curta.
```

```notes
4 = "Você define em `DatabaseConfig`, ao chamar `Database.connect`."
6 = "O padrão para o banco todo é `defaultMaxAttempts`, em `DatabaseConfig`."
```

```panel
kind = "table"
title = "Três jeitos de escrever um passo"
header = ["Chamada", "Onde roda"]
rows = [
  ["`transaction { }` dentro de outra", "na mesma transação"],
  ["o mesmo, com `useNestedTransactions`", "num savepoint dentro dela"],
  ["`inTopLevelTransaction { }`", "em outra conexão e transação"],
]
```

## incidente-fatura.log

{{quiz:c4-incident-5}}

## armadilha.kt

{{quiz:c4-trap-5}}

# Transações com PDO sem surpresa {track=php}

- Depois de `beginTransaction()`, a transação é do objeto PDO, não do código que a abriu: só `commit()` ou `rollBack()` a encerra.
- O PDO não tem transação aninhada: um segundo `beginTransaction()` lança erro. No Laravel, um `DB::transaction` dentro de outro vira um savepoint.
- `DB::transaction` faz commit quando a closure retorna e rollback quando ela lança; `attempts` a roda de novo depois de um deadlock.
- Transação curta: nada de HTTP, e-mail ou fila dentro.

## ideia.md

```md
# Transações com PDO sem surpresa
No PDO, encerrar a transação é com você: não há anotação nem proxy.
`beginTransaction()` desliga o autocommit; `commit()` guarda o que foi escrito e `rollBack()` joga fora.
Até um dos dois rodar, todo comando enviado por esse objeto faz parte da mesma transação.
Um segundo `beginTransaction()` no mesmo objeto lança uma PDOException.
`DB::transaction`, no Laravel, faz commit quando a closure retorna e rollback quando ela lança.
Aninhado, por `DB::transaction` ou `beginTransaction()`, o Laravel cria um **SAVEPOINT**.
O segundo argumento, `attempts`, roda a closure de novo após um deadlock ou uma falha de serialização.
A transação segura a conexão e os locks de linha até acabar: mantenha-a curta.
```

```notes
3 = "Com o autocommit ligado, que é o padrão, cada comando faz commit sozinho."
8 = "O padrão é 1: sem repetição. A closure pode rodar mais de uma vez, então não deve mandar e-mail."
```

```panel
kind = "table"
title = "Duas transações seguidas"
header = ["Chamada", "O que acontece"]
rows = [
  ["`beginTransaction()` duas vezes num PDO", "PDOException"],
  ["`DB::transaction` dentro de outro", "um savepoint dentro dele"],
  ["`DB::transaction($trabalho, attempts: 3)`", "roda de novo após um deadlock"],
]
```

## incidente-cobranca.log

{{quiz:c4-incident-6}}

## armadilha.php

{{quiz:c4-trap-6}}

# Mais fundo: o que o entrevistador cava

- FOR UPDATE não trava linha que não existe: materializo o conflito com UNIQUE, EXCLUDE ou travando a sala.
- O retry do 40001 fica fora do proxy e repete a transação inteira; efeito colateral vai depois do commit.
- Transação longa segura o xmin horizon: o VACUUM para e as tabelas incham.

## incidente-reserva-dupla.log

{{quiz:c5-incident-1}}

## Retentativa.java

```java
import java.util.function.Supplier;

public class Retentativa {
    static class Erro40001 extends RuntimeException {}

    static int commits, emails;

    // o "banco": os 2 primeiros COMMITs dão 40001
    static void commit() {
        if (++commits <= 2) throw new Erro40001();
    }

    // a transação inteira: grava, avisa, confirma
    static String reservar(boolean noCommit) {
        // ... insert into reserva ...
        if (!noCommit) emails++; // já saiu
        commit();
        if (noCommit) emails++;  // só se confirmou
        return "  tentativa " + commits + ": COMMIT";
    }

    static <T> T executar(Supplier<T> tx) {
        for (int i = 1; ; i++) {
            try { return tx.get(); }
            catch (Erro40001 e) {
                System.out.println("  tentativa " + i
                    + ": 40001, ROLLBACK");
                if (i == 3) throw e;
            }
        }
    }

    public static void main(String[] a) {
        for (boolean nc : new boolean[] {false, true}) {
            commits = 0;
            emails = 0;
            System.out.println(nc
                ? "e-mail depois do commit:"
                : "e-mail dentro da transação:");
            System.out.println(
                executar(() -> reservar(nc)));
            System.out.println("  e-mails: " + emails);
        }
    }
}
```

```output
e-mail dentro da transação:
  tentativa 1: 40001, ROLLBACK
  tentativa 2: 40001, ROLLBACK
  tentativa 3: COMMIT
  e-mails: 3
e-mail depois do commit:
  tentativa 1: 40001, ROLLBACK
  tentativa 2: 40001, ROLLBACK
  tentativa 3: COMMIT
  e-mails: 1
```

```notes
18 = "É o que @TransactionalEventListener(phase = AFTER_COMMIT) faz. Outbox é a versão robusta: veja entrega garantida."
23 = "A unidade de retry é a transação inteira, chamada de fora do proxy. Depois do erro, o PostgreSQL só aceita ROLLBACK."
```

```python name=retentativa.py
class FalhaDeSerializacao(Exception):
    pass  # SQLSTATE 40001

commits = emails = 0

# o "banco": os 2 primeiros COMMITs dão 40001
def commit():
    global commits
    commits += 1
    if commits <= 2:
        raise FalhaDeSerializacao

# a transação inteira: grava, avisa, commita
def reservar(apos_commit):
    global emails
    # ... insert na reserva ...
    if not apos_commit:
        emails += 1  # já foi
    commit()
    if apos_commit:
        emails += 1  # só se commitou
    return f"  tentativa {commits}: COMMIT"

def executar(tx):
    for i in (1, 2, 3):
        try:
            return tx()
        except FalhaDeSerializacao:
            print(f"  tentativa {i}: 40001, ROLLBACK")
            if i == 3:
                raise

for apos in (False, True):
    commits = emails = 0
    print("e-mail depois do commit:" if apos
          else "e-mail dentro da transação:")
    print(executar(lambda: reservar(apos)))
    print(f"  e-mails: {emails}")
```

```output
e-mail dentro da transação:
  tentativa 1: 40001, ROLLBACK
  tentativa 2: 40001, ROLLBACK
  tentativa 3: COMMIT
  e-mails: 3
e-mail depois do commit:
  tentativa 1: 40001, ROLLBACK
  tentativa 2: 40001, ROLLBACK
  tentativa 3: COMMIT
  e-mails: 1
```

```notes
24 = "Com SQLAlchemy, o evento `after_commit` da sessão roda só depois de um COMMIT de verdade. Outbox é a versão robusta."
31 = "A unidade do retry é a transação inteira. Depois do erro, o PostgreSQL só aceita ROLLBACK. Para subir o nível de uma só transação: `session.connection(execution_options={\"isolation_level\": \"SERIALIZABLE\"})`."
```

```go name=retentativa.go
package main

import (
	"errors"
	"fmt"
)

var erro40001 = errors.New("40001")

var commits, emails int

// o "banco": os 2 primeiros COMMITs dão 40001
func commit() error {
	commits++
	if commits <= 2 {
		return erro40001
	}
	return nil
}

// a transação inteira: grava, avisa, confirma
func reservar(aposCommit bool) (string, error) {
	// ... insert into reserva ...
	if !aposCommit {
		emails++ // já saiu
	}
	if err := commit(); err != nil {
		return "", err
	}
	if aposCommit {
		emails++ // só se confirmou
	}
	return fmt.Sprintf("  tentativa %d: COMMIT", commits), nil
}

func executar(tx func() (string, error)) (resultado string, err error) {
	for i := 1; i <= 3; i++ {
		resultado, err = tx()
		if !errors.Is(err, erro40001) {
			break
		}
		fmt.Printf("  tentativa %d: 40001, ROLLBACK\n", i)
	}
	return resultado, err
}

func main() {
	for _, aposCommit := range []bool{false, true} {
		commits, emails = 0, 0
		if aposCommit {
			fmt.Println("e-mail depois do commit:")
		} else {
			fmt.Println("e-mail dentro da transação:")
		}
		resultado, err := executar(func() (string, error) {
			return reservar(aposCommit)
		})
		if err != nil {
			fmt.Println(err)
		}
		fmt.Println(resultado)
		fmt.Println("  e-mails:", emails)
	}
}
```

```output
e-mail dentro da transação:
  tentativa 1: 40001, ROLLBACK
  tentativa 2: 40001, ROLLBACK
  tentativa 3: COMMIT
  e-mails: 3
e-mail depois do commit:
  tentativa 1: 40001, ROLLBACK
  tentativa 2: 40001, ROLLBACK
  tentativa 3: COMMIT
  e-mails: 1
```

```notes
37 = "A unidade de retry é a transação inteira, recomeçando do BEGIN. Depois do erro, a antiga só aceita rollback."
30 = "Só sai depois que o COMMIT deu certo, então o retry não reenvia. Outbox é a versão robusta: veja entrega garantida."
```

```typescript name=retentativa.ts
class Erro40001 extends Error {}

let commits = 0;
let emails = 0;

// o "banco": os 2 primeiros COMMITs dão 40001
function commit(): void {
  if (++commits <= 2) throw new Erro40001();
}

// a transação inteira: grava, avisa, confirma
function reservar(aposCommit: boolean): string {
  // ... insert into reserva ...
  if (!aposCommit) emails++; // já saiu
  commit();
  if (aposCommit) emails++; // só se confirmou
  return `  tentativa ${commits}: COMMIT`;
}

function executar<T>(tx: () => T): T {
  for (let i = 1; ; i++) {
    try {
      return tx();
    } catch (e) {
      if (!(e instanceof Erro40001)) throw e;
      console.log(`  tentativa ${i}: 40001, ROLLBACK`);
      if (i === 3) throw e;
    }
  }
}

for (const nc of [false, true]) {
  commits = 0;
  emails = 0;
  console.log(nc
    ? "e-mail depois do commit:"
    : "e-mail dentro da transação:");
  console.log(executar(() => reservar(nc)));
  console.log(`  e-mails: ${emails}`);
}
```

```output
e-mail dentro da transação:
  tentativa 1: 40001, ROLLBACK
  tentativa 2: 40001, ROLLBACK
  tentativa 3: COMMIT
  e-mails: 3
e-mail depois do commit:
  tentativa 1: 40001, ROLLBACK
  tentativa 2: 40001, ROLLBACK
  tentativa 3: COMMIT
  e-mails: 1
```

```notes
16 = "Envie só depois que o COMMIT voltar. Outbox é a versão robusta: veja entrega garantida."
21 = "A unidade de retry é a transação inteira, com o BEGIN. Depois do erro, o PostgreSQL só aceita ROLLBACK."
```

```kotlin name=retentativa.kt
class Erro40001 : RuntimeException() // SQLSTATE 40001

var commits = 0
var emails = 0

// o "banco": os 2 primeiros COMMITs dão 40001
fun commit() {
    if (++commits <= 2) throw Erro40001()
}

// a transação inteira: grava, avisa, confirma
fun reservar(noCommit: Boolean): String {
    // ... insert into reserva ...
    if (!noCommit) emails++ // já saiu
    commit()
    if (noCommit) emails++ // só se confirmou
    return "  tentativa $commits: COMMIT"
}

fun <T> executar(transacao: () -> T): T {
    var tentativa = 1
    while (true) {
        try {
            return transacao()
        } catch (e: Erro40001) {
            println("  tentativa $tentativa: 40001, ROLLBACK")
            if (tentativa++ == 3) throw e
        }
    }
}

fun main() {
    for (noCommit in listOf(false, true)) {
        commits = 0
        emails = 0
        println(
            if (noCommit) "e-mail depois do commit:"
            else "e-mail dentro da transação:")
        println(executar { reservar(noCommit) })
        println("  e-mails: $emails")
    }
}
```

```output
e-mail dentro da transação:
  tentativa 1: 40001, ROLLBACK
  tentativa 2: 40001, ROLLBACK
  tentativa 3: COMMIT
  e-mails: 3
e-mail depois do commit:
  tentativa 1: 40001, ROLLBACK
  tentativa 2: 40001, ROLLBACK
  tentativa 3: COMMIT
  e-mails: 1
```

```notes
14 = "O rollback não traz o e-mail de volta."
24 = "O que roda de novo é a transação inteira, nunca só o `COMMIT`."
```

```php name=retentativa.php
<?php

declare(strict_types=1);

// SQLSTATE 40001: a transação tem de rodar de novo
final class FalhaDeSerializacao extends RuntimeException {}

final class BancoDeDados
{
    public int $commits = 0;
    public int $emails = 0;

    // os 2 primeiros COMMITs dão 40001
    public function commit(): void
    {
        if (++$this->commits <= 2) {
            throw new FalhaDeSerializacao();
        }
    }
}

// a transação inteira: grava, avisa, confirma
function reservar(BancoDeDados $db, bool $depoisDoCommit): string
{
    // ... insert into reserva ...
    if (!$depoisDoCommit) {
        $db->emails++; // já saiu
    }
    $db->commit();
    if ($depoisDoCommit) {
        $db->emails++; // só se confirmou
    }
    return "  tentativa {$db->commits}: COMMIT";
}

/** @param Closure(): string $transacao */
function repetirSeFalhar(Closure $transacao): string
{
    for ($i = 1; ; $i++) {
        try {
            return $transacao();
        } catch (FalhaDeSerializacao $e) {
            echo "  tentativa $i: 40001, ROLLBACK\n";
            if ($i === 3) {
                throw $e;
            }
        }
    }
}

foreach ([false, true] as $depoisDoCommit) {
    $db = new BancoDeDados();
    echo $depoisDoCommit
        ? "e-mail depois do commit:\n"
        : "e-mail dentro da transação:\n";
    echo repetirSeFalhar(fn () => reservar($db, $depoisDoCommit)), "\n";
    echo "  e-mails: {$db->emails}\n";
}
```

```output
e-mail dentro da transação:
  tentativa 1: 40001, ROLLBACK
  tentativa 2: 40001, ROLLBACK
  tentativa 3: COMMIT
  e-mails: 3
e-mail depois do commit:
  tentativa 1: 40001, ROLLBACK
  tentativa 2: 40001, ROLLBACK
  tentativa 3: COMMIT
  e-mails: 1
```

```notes
5 = "Com PDO, o SQLSTATE chega em `$e->errorInfo[0]` da `PDOException`; o MySQL InnoDB também manda `40001` em deadlock."
27 = "E-mail não tem ROLLBACK: este sai em toda tentativa."
```

```panel
kind = "list"
track = "java"
title = "No Spring"
items = [
  "`@Retryable(includes = ConcurrencyFailureException.class, maxRetries = 3)` num bean fachada, que chama o bean `@Transactional`.",
  "É do Spring Framework 7, ligado com `@EnableResilientMethods`. Antes, a biblioteca Spring Retry.",
]
```

## banco-segurado.md

```md
# A transação que segura o banco
Uma foto aberta impede o banco de apagar versões que ela ainda enxerga: é o **xmin horizon**.
Transação longa segura o horizonte, o VACUUM para de limpar e as tabelas incham (**bloat**).
**idle in transaction**: transação aberta sem comando. Quase sempre, chamada remota dentro de @Transactional.
```

```panel
kind = "table"
title = "Sintoma, onde olhar, defesa"
header = ["Sintoma", "Onde olhar", "Defesa"]
rows = [
  ["total errado por uma transferência", "consultas separadas em READ COMMITTED", "uma foto só"],
  ["bloat, VACUUM sem efeito", "`pg_stat_activity`: `xact_start`, `backend_xmin`", "transações curtas"],
  ["sessão parada com transação aberta", "estado `idle in transaction`", "`idle_in_transaction_session_timeout`"],
]
```
