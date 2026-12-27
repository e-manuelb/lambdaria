+++
title = "Consistência e consenso"
npc = "Escrutinadora Zuleica"
hello = [
  "Nesta ilha, nada vale sem contar os votos.",
  "Três faróis concordaram? Então está decidido.",
]
after = "Quem perde a maioria para de escrever. É de propósito."

[techniques.odd-cluster]
name = "Cluster ímpar"
desc = "3 ou 5 nós, nunca 4: o quarto nó não aguenta uma queda a mais e ainda atrasa a replicação."

[techniques.fencing-token]
name = "Token de cerca"
desc = "Cada posse do lock ganha um número crescente, e o armazenamento recusa escrita com token menor que o maior já visto."

[techniques.vector-clock]
name = "Relógio vetorial"
desc = "Um contador por réplica mostra quando duas escritas foram concorrentes, em vez de perder uma em silêncio."
+++

# Que promessa o banco fez

- Modelo de consistência é a promessa sobre o que leio depois de gravar: do linearizável ao eventual.
- Username único, lock e saldo que autoriza pagamento pedem linearizável. Catálogo, likes e feed aguentam leitura velha.
- Read-your-writes: vejo o que gravei. Monotonic reads: não volto no tempo. A correção é rotear a sessão.
- O C do ACID é regra do banco; o C do CAP é linearizabilidade. Strict serializable é serializável respeitando o relógio.

## ideia.md

```md
# Que promessa o banco fez
Placar: no estádio, o gol na hora; na TV, segundos depois; no app do amigo, antes do cartão que veio antes.
- **Linearizável**: parece uma cópia só. A escrita terminou, todo mundo lê o valor novo.
- **Causal**: causa antes de efeito. Ninguém vê a resposta antes da pergunta.
- **Sessão**: um usuário só. **Read-your-writes**: vejo o que gravei. **Monotonic reads**: não volto no tempo.
- **Eventual**: se as escritas pararem, as réplicas ficam iguais.
Subir na escada custa: a escrita espera outras máquinas.
O C do **ACID** (Atomicity, Consistency, Isolation, Durability; Atomicidade, Consistência, Isolamento, Durabilidade) é a regra do banco, como uma constraint.
O C do **CAP** (Consistency, Availability, Partition tolerance; Consistência, Disponibilidade, Tolerância a Partição) é a linearizabilidade.
```

```notes
8 = "**Serializável**, o I do ACID no máximo: as transações equivalem a rodar uma por vez, em alguma ordem, não a do relógio. Mais linearizável: strict serializable."
```

```panel
kind = "table"
title = "Da promessa mais forte à mais fraca"
header = ["Modelo", "Promete", "Onde aparece", "Custo"]
rows = [
  ["Linearizável", "lê a última escrita concluída", "etcd, lock, nome único", "maioria em toda operação"],
  ["Causal", "efeito nunca antes da causa", "relógio vetorial, feed de comentários", "rastrear dependências"],
  ["Read-your-writes", "o usuário vê o que escreveu", "sessão presa a uma réplica", "rotear por sessão"],
  ["Eventual", "sem escrita nova, converge", "réplicas assíncronas, cache", "o app lida com dado velho"],
]
```

## SessaoReplicas.java

```java
import java.util.List;

public class SessaoReplicas {
    record Replica(String nome, int versao) {}

    // o primário já tem a v2 do endereço
    static List<Replica> reps = List.of(
        new Replica("A", 2),  // em dia
        new Replica("B", 1)); // atrasada
    static int vez = 0;

    // balanceador: cada leitura numa réplica
    static Replica roundRobin() {
        return reps.get(vez++ % reps.size());
    }

    // sessão presa: mesmo usuário, mesma réplica
    static Replica daSessao(String userId) {
        int i = Math.floorMod(userId.hashCode(),
            reps.size());
        return reps.get(i);
    }

    static int visto = 0;
    static void ler(String como, Replica r) {
        String aviso = r.versao() < visto
            ? "  <- voltou no tempo" : "";
        visto = r.versao();
        System.out.println(como + ": " + r.nome()
            + " v" + r.versao() + aviso);
    }

    public static void main(String[] args) {
        ler("round-robin", roundRobin());
        ler("round-robin", roundRobin());
        visto = 0;
        for (int i = 0; i < 2; i++)
            ler("sessão u-42", daSessao("u-42"));
    }
}
```

```output
round-robin: A v2
round-robin: B v1  <- voltou no tempo
sessão u-42: A v2
sessão u-42: A v2
```

```notes
14 = "O balanceador ignora o usuário: o 2º refresh cai na réplica atrasada."
19 = "Presa em B, leria v1 duas vezes: velho, mas sem voltar."
24 = "Outra saída: lembrar a última versão vista e ler só de réplica em dia. A Biblioteca fez isso com o **WAL** (Write-Ahead Log, Log de Escrita Antecipada)."
```

```kotlin name=sessao_replicas.kt
data class Replica(val nome: String, val versao: Int)

// o primário já tem a v2 do endereço
val reps = listOf(
    Replica("A", 2),  // em dia
    Replica("B", 1))  // atrasada
var vez = 0

// balanceador: cada leitura vai a uma réplica
fun roundRobin() =
    reps[vez++ % reps.size]

// sessão fixa: mesmo usuário, mesma réplica
fun daSessao(userId: String) =
    reps[userId.hashCode().mod(reps.size)]

var visto = 0
fun ler(como: String, r: Replica) {
    val aviso = if (r.versao < visto)
        "  <- voltou no tempo" else ""
    visto = r.versao
    println("$como: ${r.nome} v${r.versao}$aviso")
}

fun main() {
    repeat(2) { ler("round-robin", roundRobin()) }
    visto = 0
    repeat(2) { ler("sessão u-42", daSessao("u-42")) }
}
```

```output
round-robin: A v2
round-robin: B v1  <- voltou no tempo
sessão u-42: A v2
sessão u-42: A v2
```

```notes
11 = "O balanceador ignora o usuário: o 2º refresh cai na réplica atrasada."
15 = "Presa em B, leria v1 duas vezes: velho, mas sem voltar."
19 = "Outra saída: lembrar a última versão vista e ler só de réplica em dia. A Biblioteca fez isso com o **WAL** (Write-Ahead Log, Log de Escrita Antecipada)."
```

```python name=sessao_replicas.py
from itertools import cycle
from typing import NamedTuple
from zlib import crc32


class Replica(NamedTuple):
    nome: str
    versao: int


# o primário já tem a v2 do endereço
REPLICAS = [Replica("A", 2),  # em dia
            Replica("B", 1)]  # atrasada

# balanceador: cada leitura vai a uma réplica
rodizio = cycle(REPLICAS)


# sessão presa: mesmo usuário, mesma réplica
def da_sessao(usuario: str) -> Replica:
    return REPLICAS[crc32(usuario.encode()) % len(REPLICAS)]


visto = 0


def ler(como: str, r: Replica) -> None:
    global visto
    aviso = "  <- voltou no tempo" if r.versao < visto else ""
    visto = r.versao
    print(f"{como}: {r.nome} v{r.versao}{aviso}")


ler("round-robin", next(rodizio))
ler("round-robin", next(rodizio))
visto = 0
for _ in range(2):
    ler("sessão u-42", da_sessao("u-42"))
```

```output
round-robin: A v2
round-robin: B v1  <- voltou no tempo
sessão u-42: A v2
sessão u-42: A v2
```

```notes
16 = "O balanceador ignora o usuário: o 2º refresh cai na réplica atrasada."
21 = "Preso à B: velho, mas sem voltar. O crc32 é igual entre processos."
30 = "Ou guarde a última versão vista e só leia réplica em dia, como a Biblioteca fazia com o **WAL** (Write-Ahead Log)."
```

```go name=sessao_replicas.go
package main

import (
	"fmt"
	"hash/crc32"
)

type replica struct {
	nome   string
	versao int
}

// o primário já tem a v2 do endereço
var replicas = []replica{
	{"A", 2}, // em dia
	{"B", 1}, // atrasada
}

var vez, vista int

// balanceador: cada leitura vai a uma réplica
func rodizio() replica {
	r := replicas[vez%len(replicas)]
	vez++
	return r
}

// sessão fixa: mesmo usuário, mesma réplica
func daSessao(usuario string) replica {
	i := int(crc32.ChecksumIEEE([]byte(usuario)))
	return replicas[i%len(replicas)]
}

func ler(como string, r replica) {
	aviso := ""
	if r.versao < vista {
		aviso = "  <- voltou no tempo"
	}
	vista = r.versao
	fmt.Printf("%s: %s v%d%s\n",
		como, r.nome, r.versao, aviso)
}

func main() {
	ler("rodízio", rodizio())
	ler("rodízio", rodizio())
	vista = 0
	for range 2 {
		ler("sessão u-42", daSessao("u-42"))
	}
}
```

```output
rodízio: A v2
rodízio: B v1  <- voltou no tempo
sessão u-42: A v2
sessão u-42: A v2
```

```notes
23 = "O balanceador ignora o usuário: o 2º refresh cai na réplica atrasada."
31 = "Presa em B, leria v1 duas vezes: velho, mas sem voltar."
39 = "Outra saída: lembrar a última versão vista e ler só de réplica em dia. A Biblioteca fez isso com o **WAL** (Write-Ahead Log, Log de Escrita Antecipada)."
```

```typescript name=sessao-replicas.ts
type Replica = { nome: string; versao: number };

// o primário já tem a v2 do endereço
const reps: Replica[] = [
  { nome: "A", versao: 2 }, // em dia
  { nome: "B", versao: 1 }, // atrasada
];
let vez = 0;

// balanceador: cada leitura numa réplica
function roundRobin(): Replica {
  return reps[vez++ % reps.length];
}

// sessão presa: mesmo usuário, mesma réplica
function daSessao(userId: string): Replica {
  let h = 0; // um hash simples de texto
  for (let i = 0; i < userId.length; i++)
    h = (Math.imul(31, h) + userId.charCodeAt(i)) | 0;
  const n = reps.length;
  return reps[((h % n) + n) % n];
}

let visto = 0;
function ler(como: string, r: Replica) {
  const aviso = r.versao < visto
    ? "  <- voltou no tempo" : "";
  visto = r.versao;
  console.log(`${como}: ${r.nome} v${r.versao}${aviso}`);
}

ler("round-robin", roundRobin());
ler("round-robin", roundRobin());
visto = 0;
for (let i = 0; i < 2; i++)
  ler("sessão u-42", daSessao("u-42"));
```

```output
round-robin: A v2
round-robin: B v1  <- voltou no tempo
sessão u-42: A v2
sessão u-42: A v2
```

```notes
12 = "O balanceador ignora o usuário: o 2º refresh cai na réplica atrasada."
17 = "Presa em B, leria v1 duas vezes: velho, mas sem voltar."
24 = "Outra saída: lembrar a última versão vista e ler só de réplica em dia. A Biblioteca fez isso com o **WAL** (Write-Ahead Log, Log de Escrita Antecipada)."
```

## incidente-refresh.log

{{quiz:c1-incident-1}}

# Quórum e escritas concorrentes

- Com N réplicas, a escrita espera W confirmações e a leitura consulta R. Se R + W > N, os grupos se cruzam e quem lê fica com a maior versão.
- Quórum não é transação nem linearizável: escrita recusada pode já estar gravada em parte, e escritas concorrentes ainda colidem.
- Relógio de parede não ordena eventos entre máquinas. O LWW descarta uma escrita em silêncio; o relógio vetorial mostra a concorrência, e aí é conflito a resolver.

## ideia.md

```md
# Quórum: os grupos se cruzam
Assembleia de 9: com 5 votos, duas votações têm alguém em comum.
- N réplicas. A escrita espera **W** confirmações; a leitura consulta **R**.
- **R + W > N**: todo grupo de leitura cruza o de escrita, e quem lê fica com a maior versão.
- W alto: a escrita aguenta menos quedas. R alto: a leitura fica frágil.
```

```notes
4 = "É o modelo do Dynamo e do Cassandra com QUORUM na escrita e na leitura."
```

## QuorumReplicas.java

```java
import java.util.ArrayList;
import java.util.List;

public class QuorumReplicas {
    record V(int versao, String valor) {}
    static class Replica {
        boolean noAr = true;
        V dado = new V(1, "frete=R$ 20");
    }
    static List<Replica> rs = new ArrayList<>();

    // grava em ordem até W réplicas confirmarem
    static boolean escrever(int w) {
        int acks = 0;
        for (Replica r : rs) {
            if (acks == w) break;
            if (!r.noAr) continue;
            r.dado = new V(2, "frete=R$ 25");
            acks++;
        }
        return acks == w;
    }

    // pior caso: começa pelas atrasadas, no fim
    static V ler(int r) {
        V maior = null;
        int resp = 0;
        for (int i = rs.size() - 1;
                i >= 0 && resp < r; i--) {
            Replica rep = rs.get(i);
            if (!rep.noAr) continue;
            V d = rep.dado;
            if (maior == null
                    || d.versao() > maior.versao())
                maior = d;
            resp++;
        }
        return resp == r ? maior : null;
    }

    static void caso(int w, int r, boolean r3) {
        rs.clear();
        for (int i = 0; i < 3; i++)
            rs.add(new Replica());
        rs.get(2).noAr = r3; // r3 no ar?
        boolean ok = escrever(w);
        V lido = ler(r);
        String sinal = r + w > 3 ? " > " : " <= ";
        System.out.println("W=" + w + " R=" + r
            + " (R+W" + sinal + "N): "
            + (ok ? "" : "escrita RECUSADA, ")
            + lido.valor()
            + (lido.versao() == 2 ? " novo"
                                  : " VELHO"));
    }

    public static void main(String[] args) {
        System.out.println("N=3, grava v2, lê:");
        caso(1, 1, true);
        caso(2, 1, true);
        caso(2, 2, true);
        caso(1, 3, true);
        System.out.println("r3 fora do ar:");
        caso(2, 2, false);
        caso(3, 1, false);
    }
}
```

```output
N=3, grava v2, lê:
W=1 R=1 (R+W <= N): frete=R$ 20 VELHO
W=2 R=1 (R+W <= N): frete=R$ 20 VELHO
W=2 R=2 (R+W > N): frete=R$ 25 novo
W=1 R=3 (R+W > N): frete=R$ 25 novo
r3 fora do ar:
W=2 R=2 (R+W > N): frete=R$ 25 novo
W=3 R=1 (R+W > N): escrita RECUSADA, frete=R$ 25 novo
```

```notes
28 = "A leitura começa pelas réplicas atrasadas: é o pior caso. Com R + W > N, ainda assim alcança uma que tem a v2."
65 = "Escrita RECUSADA, mas r1 e r2 já gravaram a v2, e a leitura acha. Quórum não é transação."
```

```kotlin name=quorum_replicas.kt
data class Guardado(val versao: Int, val valor: String)

class Replica(var noAr: Boolean = true) {
    var dado = Guardado(1, "frete=R$ 20")
}

// grava em ordem até W réplicas confirmarem
fun escrever(rs: List<Replica>, w: Int): Boolean {
    val confirmadas = rs.filter { it.noAr }.take(w)
    confirmadas.forEach {
        it.dado = Guardado(2, "frete=R$ 25")
    }
    return confirmadas.size == w
}

// pior caso: começa pelas atrasadas, no fim
fun ler(rs: List<Replica>, r: Int): Guardado {
    val responderam = rs.asReversed()
        .filter { it.noAr }.take(r)
    check(responderam.size == r) { "sem quórum de leitura" }
    return responderam.map { it.dado }.maxBy { it.versao }
}

fun caso(w: Int, r: Int, r3NoAr: Boolean = true) {
    val rs = List(3) { Replica() }
    rs[2].noAr = r3NoAr // r3 está no ar?
    val ok = escrever(rs, w)
    val lido = ler(rs, r)
    val sinal = if (r + w > 3) ">" else "<="
    val recusa = if (ok) "" else "escrita RECUSADA, "
    val idade = if (lido.versao == 2) "novo" else "VELHO"
    println("W=$w R=$r (R+W $sinal N): " +
        "$recusa${lido.valor} $idade")
}

fun main() {
    println("N=3, grava v2, lê:")
    caso(1, 1)
    caso(2, 1)
    caso(2, 2)
    caso(1, 3)
    println("r3 fora do ar:")
    caso(2, 2, r3NoAr = false)
    caso(3, 1, r3NoAr = false)
}
```

```output
N=3, grava v2, lê:
W=1 R=1 (R+W <= N): frete=R$ 20 VELHO
W=2 R=1 (R+W <= N): frete=R$ 20 VELHO
W=2 R=2 (R+W > N): frete=R$ 25 novo
W=1 R=3 (R+W > N): frete=R$ 25 novo
r3 fora do ar:
W=2 R=2 (R+W > N): frete=R$ 25 novo
W=3 R=1 (R+W > N): escrita RECUSADA, frete=R$ 25 novo
```

```notes
18 = "A leitura começa pelas réplicas atrasadas: é o pior caso. Com R + W > N, ainda assim alcança uma que tem a v2."
30 = "Escrita RECUSADA, mas r1 e r2 já gravaram a v2, e a leitura acha. Quórum não é transação."
```

```python name=replicas_quorum.py
from dataclasses import dataclass


@dataclass
class Replica:
    no_ar: bool = True
    versao: int = 1
    valor: str = "frete=R$ 20"


# grava em ordem até W réplicas confirmarem
def gravar(replicas: list[Replica], w: int) -> bool:
    acks = 0
    for r in (r for r in replicas if r.no_ar):
        if acks == w:
            break
        r.versao, r.valor = 2, "frete=R$ 25"
        acks += 1
    return acks == w


# pior caso: começa pelas atrasadas, no fim
def ler(replicas: list[Replica], r: int) -> Replica:
    respostas = [x for x in reversed(replicas) if x.no_ar][:r]
    return max(respostas, key=lambda x: x.versao)


def cenario(w: int, r: int, r3_no_ar: bool = True) -> None:
    replicas = [Replica(), Replica(), Replica(no_ar=r3_no_ar)]
    recusa = "" if gravar(replicas, w) else "escrita RECUSADA, "
    lida = ler(replicas, r)
    sinal = " > " if r + w > 3 else " <= "
    idade = " novo" if lida.versao == 2 else " VELHO"
    print(f"W={w} R={r} (R+W{sinal}N): {recusa}{lida.valor}{idade}")


print("N=3, grava v2, lê:")
for w, r in [(1, 1), (2, 1), (2, 2), (1, 3)]:
    cenario(w, r)
print("r3 fora:")
cenario(2, 2, r3_no_ar=False)
cenario(3, 1, r3_no_ar=False)
```

```output
N=3, grava v2, lê:
W=1 R=1 (R+W <= N): frete=R$ 20 VELHO
W=2 R=1 (R+W <= N): frete=R$ 20 VELHO
W=2 R=2 (R+W > N): frete=R$ 25 novo
W=1 R=3 (R+W > N): frete=R$ 25 novo
r3 fora:
W=2 R=2 (R+W > N): frete=R$ 25 novo
W=3 R=1 (R+W > N): escrita RECUSADA, frete=R$ 25 novo
```

```notes
24 = "A leitura começa pelas atrasadas: é o pior caso. Com R + W > N, ainda assim ela alcança uma que tem a v2."
30 = "Escrita RECUSADA, mas r1 e r2 já gravaram a v2, e a leitura a acha. Quórum não é transação."
```

```go name=quorum_replicas.go
package main

import "fmt"

type valor struct {
	versao int
	texto  string
}

type replica struct {
	viva  bool
	dados valor
}

var rs []*replica

// grava em ordem até W réplicas confirmarem
func gravar(w int) bool {
	acks := 0
	for _, r := range rs {
		if acks == w {
			break
		}
		if !r.viva {
			continue
		}
		r.dados = valor{2, "frete=R$ 25"}
		acks++
	}
	return acks == w
}

// pior caso: começa pelas atrasadas, no fim
func ler(r int) valor {
	var maior valor
	respostas := 0
	for i := len(rs) - 1; i >= 0 && respostas < r; i-- {
		if !rs[i].viva {
			continue
		}
		if d := rs[i].dados; d.versao > maior.versao {
			maior = d
		}
		respostas++
	}
	return maior
}

func cenario(w, r int, r3Viva bool) {
	rs = nil
	for range 3 {
		velho := valor{1, "frete=R$ 20"}
		rs = append(rs, &replica{true, velho})
	}
	rs[2].viva = r3Viva // o r3 está vivo?
	ok := gravar(w)
	lido := ler(r)
	sinal, recusa, idade := " <= ", "", " VELHO"
	if r+w > 3 {
		sinal = " > "
	}
	if !ok {
		recusa = "escrita RECUSADA, "
	}
	if lido.versao == 2 {
		idade = " novo"
	}
	fmt.Printf("W=%d R=%d (R+W%sN): %s%s%s\n",
		w, r, sinal, recusa, lido.texto, idade)
}

func main() {
	fmt.Println("N=3, grava v2, leituras:")
	cenario(1, 1, true)
	cenario(2, 1, true)
	cenario(2, 2, true)
	cenario(1, 3, true)
	fmt.Println("r3 fora:")
	cenario(2, 2, false)
	cenario(3, 1, false)
}
```

```output
N=3, grava v2, leituras:
W=1 R=1 (R+W <= N): frete=R$ 20 VELHO
W=2 R=1 (R+W <= N): frete=R$ 20 VELHO
W=2 R=2 (R+W > N): frete=R$ 25 novo
W=1 R=3 (R+W > N): frete=R$ 25 novo
r3 fora:
W=2 R=2 (R+W > N): frete=R$ 25 novo
W=3 R=1 (R+W > N): escrita RECUSADA, frete=R$ 25 novo
```

```notes
37 = "A leitura começa pelas réplicas atrasadas: é o pior caso. Com R + W > N, ainda assim alcança uma que tem a v2."
63 = "Escrita RECUSADA, mas r1 e r2 já gravaram a v2, e a leitura acha. Quórum não é transação."
```

```typescript name=quorum-replicas.ts
type V = { versao: number; valor: string };
type Replica = { noAr: boolean; dado: V };
let rs: Replica[] = [];

// grava em ordem até W réplicas confirmarem
function escrever(w: number): boolean {
  let acks = 0;
  for (const r of rs) {
    if (acks === w) break;
    if (!r.noAr) continue;
    r.dado = { versao: 2, valor: "frete=R$ 25" };
    acks++;
  }
  return acks === w;
}

// pior caso: começa pelas atrasadas, no fim
function ler(r: number): V | null {
  let maior: V | null = null;
  let resp = 0;
  for (let i = rs.length - 1;
      i >= 0 && resp < r; i--) {
    const rep = rs[i];
    if (!rep.noAr) continue;
    const d = rep.dado;
    if (maior === null || d.versao > maior.versao)
      maior = d;
    resp++;
  }
  return resp === r ? maior : null;
}

function caso(w: number, r: number, r3: boolean) {
  rs = [];
  for (let i = 0; i < 3; i++)
    rs.push({ noAr: true,
      dado: { versao: 1, valor: "frete=R$ 20" } });
  rs[2].noAr = r3; // r3 no ar?
  const ok = escrever(w);
  const lido = ler(r)!;
  const sinal = r + w > 3 ? " > " : " <= ";
  console.log(`W=${w} R=${r} (R+W${sinal}N): `
    + (ok ? "" : "escrita RECUSADA, ")
    + lido.valor
    + (lido.versao === 2 ? " novo" : " VELHO"));
}

console.log("N=3, grava v2, lê:");
caso(1, 1, true);
caso(2, 1, true);
caso(2, 2, true);
caso(1, 3, true);
console.log("r3 fora do ar:");
caso(2, 2, false);
caso(3, 1, false);
```

```output
N=3, grava v2, lê:
W=1 R=1 (R+W <= N): frete=R$ 20 VELHO
W=2 R=1 (R+W <= N): frete=R$ 20 VELHO
W=2 R=2 (R+W > N): frete=R$ 25 novo
W=1 R=3 (R+W > N): frete=R$ 25 novo
r3 fora do ar:
W=2 R=2 (R+W > N): frete=R$ 25 novo
W=3 R=1 (R+W > N): escrita RECUSADA, frete=R$ 25 novo
```

```notes
21 = "A leitura começa pelas réplicas atrasadas: é o pior caso. Com R + W > N, ainda assim alcança uma que tem a v2."
55 = "Escrita RECUSADA, mas r1 e r2 já gravaram a v2, e a leitura acha. Quórum não é transação."
```

## RelogioVetorial.java

```java
import java.util.Arrays;

public class RelogioVetorial {
    // um contador por réplica
    record VC(int[] v) {
        VC tick(int i) {
            int[] x = v.clone();
            x[i]++;
            return new VC(x);
        }
        VC merge(VC o, int i) {
            int[] x = new int[v.length];
            for (int k = 0; k < x.length; k++)
                x[k] = Math.max(v[k], o.v[k]);
            x[i]++;
            return new VC(x);
        }
        // nenhuma posição maior e uma menor
        boolean antesDe(VC o) {
            boolean menor = false;
            for (int k = 0; k < v.length; k++) {
                if (v[k] > o.v[k]) return false;
                if (v[k] < o.v[k]) menor = true;
            }
            return menor;
        }
        public String toString() {
            return Arrays.toString(v);
        }
    }

    static void ver(String na, VC a,
                    String nb, VC b) {
        String r = "CONCORRENTES: conflito";
        if (a.antesDe(b)) r = na + " antes de " + nb;
        if (b.antesDe(a)) r = nb + " antes de " + na;
        System.out.println(na + " e " + nb
            + ": " + r);
    }

    public static void main(String[] args) {
        // réplica 0 grava "1 camiseta"
        VC base = new VC(new int[2]).tick(0);
        // réplica 1 recebe essa escrita
        VC r1 = base.merge(new VC(new int[2]), 1);
        VC a = base.tick(0); // 0: adiciona boné
        VC b = r1.tick(1);   // 1: remove camiseta
        System.out.println("a (boné)     = " + a);
        System.out.println("b (camiseta) = " + b);
        ver("a", a, "b", b);
        VC c = a.merge(b, 0); // junta os dois
        System.out.println("c (junta)    = " + c);
        ver("a", a, "c", c);
        ver("b", b, "c", c);
    }
}
```

```output
a (boné)     = [2, 0]
b (camiseta) = [1, 2]
a e b: CONCORRENTES: conflito
c (junta)    = [3, 2]
a e c: a antes de c
b e c: b antes de c
```

```notes
4 = "O relógio de Lamport é um contador só: se a causou b, L(a) < L(b). A recíproca não vale, então ele não acha concorrência."
50 = "Cada um tem uma posição maior: nenhum viu o outro. Pelo relógio de parede, um deles sumiria em silêncio."
```

```kotlin name=relogio_vetorial.kt
// um contador por réplica
data class VC(val v: List<Int>) {
    fun tick(i: Int) = VC(v.mapIndexed { k, n ->
        if (k == i) n + 1 else n
    })

    fun merge(o: VC, i: Int) =
        VC(v.zip(o.v) { x, y -> maxOf(x, y) }).tick(i)

    // nenhuma posição maior e uma menor
    fun antesDe(o: VC) =
        v.indices.none { v[it] > o.v[it] } &&
            v.indices.any { v[it] < o.v[it] }

    override fun toString() = "$v"
}

fun mostrar(na: String, a: VC, nb: String, b: VC) {
    val relacao = when {
        a.antesDe(b) -> "$na antes de $nb"
        b.antesDe(a) -> "$nb antes de $na"
        else -> "CONCORRENTES: conflito"
    }
    println("$na e $nb: $relacao")
}

fun main() {
    val zero = VC(listOf(0, 0))
    // réplica 0 grava "1 camiseta"
    val base = zero.tick(0)
    // réplica 1 recebe essa escrita
    val r1 = base.merge(zero, 1)
    val a = base.tick(0) // 0: põe um boné
    val b = r1.tick(1)   // 1: tira a camiseta
    println("a (boné)     = $a")
    println("b (camiseta) = $b")
    mostrar("a", a, "b", b)
    val c = a.merge(b, 0) // junta as duas
    println("c (junta)    = $c")
    mostrar("a", a, "c", c)
    mostrar("b", b, "c", c)
}
```

```output
a (boné)     = [2, 0]
b (camiseta) = [1, 2]
a e b: CONCORRENTES: conflito
c (junta)    = [3, 2]
a e c: a antes de c
b e c: b antes de c
```

```notes
2 = "O relógio de Lamport é um contador só: se a causou b, L(a) < L(b). A recíproca não vale, então ele não acha concorrência."
22 = "Cada um tem uma posição maior: nenhum viu o outro. Pelo relógio de parede, um deles sumiria em silêncio."
```

```python name=relogio_vetorial.py
# um contador por réplica, numa tupla
Relogio = tuple[int, ...]


def avancar(relogio: Relogio, i: int) -> Relogio:
    return tuple(c + (k == i) for k, c in enumerate(relogio))


def juntar(a: Relogio, b: Relogio, i: int) -> Relogio:
    return avancar(tuple(map(max, a, b)), i)


# nenhuma posição maior e alguma menor
def veio_antes(a: Relogio, b: Relogio) -> bool:
    return a != b and all(x <= y for x, y in zip(a, b))


def mostrar(na: str, a: Relogio, nb: str, b: Relogio) -> None:
    resultado = "CONCORRENTES: conflito"
    if veio_antes(a, b):
        resultado = f"{na} antes de {nb}"
    elif veio_antes(b, a):
        resultado = f"{nb} antes de {na}"
    print(f"{na} e {nb}: {resultado}")


base = avancar((0, 0), 0)  # réplica 0 grava "1 camiseta"
r1 = juntar(base, (0, 0), 1)  # réplica 1 recebe essa escrita
a = avancar(base, 0)  # 0: põe um boné
b = avancar(r1, 1)    # 1: tira a camiseta
print(f"a (boné)      = {a}")
print(f"b (camiseta)  = {b}")
mostrar("a", a, "b", b)
c = juntar(a, b, 0)  # junta as duas
print(f"c (junção)    = {c}")
mostrar("a", a, "c", c)
mostrar("b", b, "c", c)
```

```output
a (boné)      = (2, 0)
b (camiseta)  = (1, 2)
a e b: CONCORRENTES: conflito
c (junção)    = (3, 2)
a e c: a antes de c
b e c: b antes de c
```

```notes
6 = "Uma tupla não muda: cada passo cria um relógio novo. O relógio de Lamport é um contador só e não acha concorrência."
33 = "Cada um tem uma posição maior: nenhum viu o outro. Pelo relógio de parede, um deles sumiria calado."
```

```go name=relogio_vetorial.go
package main

import (
	"fmt"
	"slices"
)

// um contador por réplica
type rv []int

func (v rv) avancar(i int) rv {
	x := slices.Clone(v)
	x[i]++
	return x
}

func (v rv) mesclar(o rv, i int) rv {
	x := slices.Clone(v)
	for k := range x {
		x[k] = max(x[k], o[k])
	}
	x[i]++
	return x
}

// nenhuma posição maior e uma menor
func (v rv) antesDe(o rv) bool {
	menor := false
	for k := range v {
		if v[k] > o[k] {
			return false
		}
		if v[k] < o[k] {
			menor = true
		}
	}
	return menor
}

func mostrar(na string, a rv, nb string, b rv) {
	r := "CONCORRENTES: conflito"
	if a.antesDe(b) {
		r = na + " antes de " + nb
	}
	if b.antesDe(a) {
		r = nb + " antes de " + na
	}
	fmt.Printf("%s e %s: %s\n", na, nb, r)
}

func main() {
	// a réplica 0 grava "1 camiseta"
	base := rv{0, 0}.avancar(0)
	// a réplica 1 recebe essa escrita
	r1 := base.mesclar(rv{0, 0}, 1)
	a := base.avancar(0) // 0: põe um boné
	b := r1.avancar(1)   // 1: tira a camiseta
	fmt.Println("a (boné)     =", a)
	fmt.Println("b (camiseta) =", b)
	mostrar("a", a, "b", b)
	c := a.mesclar(b, 0) // mescla as duas
	fmt.Println("c (mescla)   =", c)
	mostrar("a", a, "c", c)
	mostrar("b", b, "c", c)
}
```

```output
a (boné)     = [2 0]
b (camiseta) = [1 2]
a e b: CONCORRENTES: conflito
c (mescla)   = [3 2]
a e c: a antes de c
b e c: b antes de c
```

```notes
9 = "O relógio de Lamport é um contador só: se a causou b, L(a) < L(b). A recíproca não vale, então ele não acha concorrência."
60 = "Cada um tem uma posição maior: nenhum viu o outro. Pelo relógio de parede, um deles sumiria em silêncio."
```

```typescript name=relogio-vetorial.ts
// um contador por réplica
type VC = number[];

function tick(v: VC, i: number): VC {
  const x = [...v];
  x[i]++;
  return x;
}

function junta(a: VC, b: VC, i: number): VC {
  return tick(a.map((n, k) => Math.max(n, b[k])), i);
}

// nenhuma posição maior e uma menor
function antesDe(a: VC, b: VC): boolean {
  let menor = false;
  for (let k = 0; k < a.length; k++) {
    if (a[k] > b[k]) return false;
    if (a[k] < b[k]) menor = true;
  }
  return menor;
}

const texto = (v: VC) => `[${v.join(", ")}]`;

function ver(na: string, a: VC, nb: string, b: VC) {
  let r = "CONCORRENTES: conflito";
  if (antesDe(a, b)) r = `${na} antes de ${nb}`;
  if (antesDe(b, a)) r = `${nb} antes de ${na}`;
  console.log(`${na} e ${nb}: ${r}`);
}

// réplica 0 grava "1 camiseta"
const base = tick([0, 0], 0);
// réplica 1 recebe essa escrita
const r1 = junta(base, [0, 0], 1);
const a = tick(base, 0); // 0: adiciona boné
const b = tick(r1, 1);   // 1: remove camiseta
console.log("a (boné)     = " + texto(a));
console.log("b (camiseta) = " + texto(b));
ver("a", a, "b", b);
const c = junta(a, b, 0); // junta os dois
console.log("c (junta)    = " + texto(c));
ver("a", a, "c", c);
ver("b", b, "c", c);
```

```output
a (boné)     = [2, 0]
b (camiseta) = [1, 2]
a e b: CONCORRENTES: conflito
c (junta)    = [3, 2]
a e c: a antes de c
b e c: b antes de c
```

```notes
1 = "O relógio de Lamport é um contador só: se a causou b, L(a) < L(b). A recíproca não vale, então ele não acha concorrência."
41 = "Cada um tem uma posição maior: nenhum viu o outro. Pelo relógio de parede, um deles sumiria em silêncio."
```

```panel
kind = "text"
title = "Last write wins"
lines = [
  "O **LWW** (Last Write Wins, a última escrita vence) fica com o maior timestamp. O Cassandra faz isso por coluna.",
  "Converge, mas descarta uma escrita em silêncio, e quem decide qual é o desvio entre os relógios.",
]
```

# Maioria, mandato e líder

- Consenso é concordar na mesma sequência de comandos com algumas máquinas caídas. O Raft usa um líder por mandato.
- Sem heartbeat, o seguidor vira candidato no mandato seguinte. Cada nó vota uma vez por mandato, só em log tão atualizado quanto o seu.
- Confirmada é a entrada na maioria dos logs. Maiorias se cruzam: um líder por mandato, e o novo tem tudo o que foi confirmado.
- Viu mandato maior, obedece. Sem maioria, para de escrever: 3 ou 5 nós, nunca 4, em zonas diferentes.

## ideia.md

```md
# Só vale o que a maioria copiou
Plantão: o coordenador sumiu? Quem notar primeiro pede votos.
- **Eleição**: o seguidor sem heartbeat vira candidato, soma 1 ao **mandato** (term) e pede votos.
- **Replicação**: o cliente fala só com o líder, que envia o comando aos seguidores.
- **Commit**: a entrada que está na maioria dos logs fica confirmada e nunca é desfeita.
- Viu mandato maior? Obedece e volta a seguidor.
```

```notes
3 = "Sorteado entre 150 e 300 ms no paper: dois candidatos juntos ficam raros."
5 = "Onde está: no etcd, que guarda o estado do Kubernetes; no KRaft, único modo do Kafka desde a 4.0; no Consul."
```

```panel
kind = "flow"
title = "Uma rodada do Raft"
steps = [
  "seguidor",
  "candidato",
  "líder",
  "AppendEntries",
  "commit",
]
```

## Votacao.java

```java
public class Votacao {
    static int maioria(int n) {
        return n / 2 + 1;
    }

    // fim do log: mandato e índice da última
    record No(String id, int mandato,
              int indice) {}

    // n1, o líder, caiu. A entrada 3 está em
    // n0, n1 e n2: maioria, então confirmada.
    static No[] vivos = {
        new No("n0", 1, 3), new No("n2", 1, 3),
        new No("n3", 1, 2), new No("n4", 1, 2)};

    // regra de eleição: o log do candidato está
    // pelo menos tão atualizado quanto o meu?
    static boolean emDia(No cand, No eu) {
        return cand.mandato() > eu.mandato()
            || (cand.mandato() == eu.mandato()
                && cand.indice() >= eu.indice());
    }

    static void eleicao(No cand, int mandato) {
        int votos = 1; // vota em si mesmo
        for (No eu : vivos) {
            if (eu == cand) continue;
            if (emDia(cand, eu)) votos++;
            else System.out.println("  " + eu.id()
                + " nega: log de " + cand.id()
                + " atrasado");
        }
        System.out.println("mandato " + mandato
            + ": " + cand.id() + " tem " + votos
            + " de 5 -> " + (votos >= maioria(5)
                ? "LÍDER" : "perde"));
    }

    public static void main(String[] args) {
        for (int n = 3; n <= 5; n++)
            System.out.println("N=" + n
                + ": maioria " + maioria(n)
                + ", aguenta " + (n - maioria(n))
                + " queda(s)");
        eleicao(vivos[3], 2); // n4, sem a 3
        eleicao(vivos[0], 3); // n0, em dia

        // n1 volta achando que lidera o mandato 1
        int meu = 1, daMensagem = 3;
        if (daMensagem > meu)
            System.out.println("n1 vê o mandato "
                + daMensagem + ": vira seguidor");
    }
}
```

```output
N=3: maioria 2, aguenta 1 queda(s)
N=4: maioria 3, aguenta 1 queda(s)
N=5: maioria 3, aguenta 2 queda(s)
  n0 nega: log de n4 atrasado
  n2 nega: log de n4 atrasado
mandato 2: n4 tem 2 de 5 -> perde
mandato 3: n0 tem 4 de 5 -> LÍDER
n1 vê o mandato 3: vira seguidor
```

```notes
28 = "No Raft, o voto também é um só por mandato; aqui ficou de fora. A simulação completa está na página."
43 = "N=4 aguenta 1 queda, igual a N=3: o quarto nó só soma latência."
50 = "Não discute: atualiza o mandato e vira seguidor."
```

```kotlin name=votacao.kt
fun maioria(n: Int) = n / 2 + 1

// fim do log: mandato e índice da última
data class No(val id: String, val mandato: Int,
              val indice: Int)

// n1, o líder, caiu. A entrada 3 está em
// n0, n1 e n2: maioria, logo confirmada.
val vivos = listOf(
    No("n0", 1, 3), No("n2", 1, 3),
    No("n3", 1, 2), No("n4", 1, 2))

// regra do voto: o log do candidato está
// pelo menos tão em dia quanto o meu?
fun emDia(cand: No, eu: No) = compareValuesBy(
    cand, eu, No::mandato, No::indice) >= 0

fun eleicao(cand: No, mandato: Int) {
    val (sim, nao) = (vivos - cand)
        .partition { emDia(cand, it) }
    for (eu in nao) println("  ${eu.id} nega: " +
        "log de ${cand.id} atrasado")
    val votos = sim.size + 1 // vota em si mesmo
    val resultado =
        if (votos >= maioria(5)) "LÍDER" else "perde"
    println("mandato $mandato: ${cand.id} tem $votos " +
        "de 5 -> $resultado")
}

fun main() {
    for (n in 3..5)
        println("N=$n: maioria ${maioria(n)}, " +
            "aguenta ${n - maioria(n)} queda(s)")
    eleicao(vivos[3], mandato = 2) // n4, sem a entrada 3
    eleicao(vivos[0], mandato = 3) // n0, em dia

    // n1 volta achando que lidera o mandato 1
    val meu = 1
    val daMensagem = 3
    if (daMensagem > meu)
        println("n1 vê o mandato $daMensagem: " +
            "vira seguidor")
}
```

```output
N=3: maioria 2, aguenta 1 queda(s)
N=4: maioria 3, aguenta 1 queda(s)
N=5: maioria 3, aguenta 2 queda(s)
  n0 nega: log de n4 atrasado
  n2 nega: log de n4 atrasado
mandato 2: n4 tem 2 de 5 -> perde
mandato 3: n0 tem 4 de 5 -> LÍDER
n1 vê o mandato 3: vira seguidor
```

```notes
19 = "No Raft, o voto também é um só por mandato; aqui ficou de fora. A simulação completa está na página."
33 = "N=4 aguenta 1 queda, igual a N=3: o quarto nó só soma latência."
40 = "Não discute: atualiza o mandato e vira seguidor."
```

```python name=votacao.py
from typing import NamedTuple


def maioria(n: int) -> int:
    return n // 2 + 1


# fim do log: termo e índice da última
class No(NamedTuple):
    id: str
    termo: int
    indice: int


# n1, o líder, caiu. A entrada 3 está em
# n0, n1 e n2: maioria, então commitada.
VIVOS = [No("n0", 1, 3), No("n2", 1, 3),
         No("n3", 1, 2), No("n4", 1, 2)]


# regra da eleição: o log do candidato está
# pelo menos tão em dia quanto o meu?
def em_dia(cand: No, eu: No) -> bool:
    return (cand.termo, cand.indice) >= (eu.termo, eu.indice)


def eleicao(cand: No, termo: int) -> None:
    votos = 1  # vota em si mesmo
    for eu in VIVOS:
        if eu == cand:
            continue
        if em_dia(cand, eu):
            votos += 1
        else:
            print(f"  {eu.id} nega: log de {cand.id} atrasado")
    resultado = "LÍDER" if votos >= maioria(5) else "perde"
    print(f"termo {termo}: {cand.id} tem {votos} de 5 -> {resultado}")


for n in range(3, 6):
    print(f"N={n}: maioria {maioria(n)},"
          f" aguenta {n - maioria(n)} falha(s)")
eleicao(VIVOS[3], 2)  # n4, sem a entrada 3
eleicao(VIVOS[0], 3)  # n0, em dia

# n1 volta achando que lidera o termo 1
meu, da_mensagem = 1, 3
if da_mensagem > meu:
    print(f"n1 vê o termo {da_mensagem}: vira seguidor")
```

```output
N=3: maioria 2, aguenta 1 falha(s)
N=4: maioria 3, aguenta 1 falha(s)
N=5: maioria 3, aguenta 2 falha(s)
  n0 nega: log de n4 atrasado
  n2 nega: log de n4 atrasado
termo 2: n4 tem 2 de 5 -> perde
termo 3: n0 tem 4 de 5 -> LÍDER
n1 vê o termo 3: vira seguidor
```

```notes
24 = "Tuplas comparam item a item: o termo decide, o índice desempata. No Raft, o voto também é um por termo; aqui omitido."
40 = "N=4 aguenta 1 falha, como N=3."
48 = "Atualiza o termo e segue."
```

```go name=votacao.go
package main

import "fmt"

func maioria(n int) int {
	return n/2 + 1
}

// fim do log: termo e índice do último
type no struct {
	id            string
	termo, indice int
}

// n1, o líder, caiu. A entrada 3 está no
// n0, n1 e n2: maioria, logo committed.
var vivos = []*no{
	{"n0", 1, 3}, {"n2", 1, 3},
	{"n3", 1, 2}, {"n4", 1, 2}}

// regra do voto: o log do candidato está
// pelo menos tão atual quanto o meu?
func emDia(cand, eu *no) bool {
	return cand.termo > eu.termo ||
		(cand.termo == eu.termo &&
			cand.indice >= eu.indice)
}

func eleicao(cand *no, termo int) {
	votos := 1 // vota em si mesmo
	for _, eu := range vivos {
		if eu == cand {
			continue
		}
		if emDia(cand, eu) {
			votos++
		} else {
			fmt.Println("  " + eu.id + " nega: log do " +
				cand.id + " está atrasado")
		}
	}
	resultado := "perde"
	if votos >= maioria(5) {
		resultado = "LÍDER"
	}
	fmt.Printf("termo %d: %s tem %d de 5 -> %s\n",
		termo, cand.id, votos, resultado)
}

func main() {
	for n := 3; n <= 5; n++ {
		fmt.Printf("N=%d: maioria %d, "+
			"tolera %d falha(s)\n",
			n, maioria(n), n-maioria(n))
	}
	eleicao(vivos[3], 2) // n4, sem a entrada 3
	eleicao(vivos[0], 3) // n0, em dia

	// n1 volta achando que lidera o termo 1
	meu, daMensagem := 1, 3
	if daMensagem > meu {
		fmt.Printf("n1 vê o termo %d: "+
			"vira seguidor\n", daMensagem)
	}
}
```

```output
N=3: maioria 2, tolera 1 falha(s)
N=4: maioria 3, tolera 1 falha(s)
N=5: maioria 3, tolera 2 falha(s)
  n0 nega: log do n4 está atrasado
  n2 nega: log do n4 está atrasado
termo 2: n4 tem 2 de 5 -> perde
termo 3: n0 tem 4 de 5 -> LÍDER
n1 vê o termo 3: vira seguidor
```

```notes
35 = "No Raft, o voto também é um só por mandato; aqui ficou de fora. A simulação completa está na página."
54 = "N=4 aguenta 1 queda, igual a N=3: o quarto nó só soma latência."
61 = "Não discute: atualiza o mandato e vira seguidor."
```

```typescript name=votacao.ts
function maioria(n: number): number {
  return Math.floor(n / 2) + 1;
}

// fim do log: mandato e índice da última
type No = { id: string; mandato: number; indice: number };

// n1, o líder, caiu. A entrada 3 está em
// n0, n1 e n2: maioria, então confirmada.
const vivos: No[] = [
  { id: "n0", mandato: 1, indice: 3 },
  { id: "n2", mandato: 1, indice: 3 },
  { id: "n3", mandato: 1, indice: 2 },
  { id: "n4", mandato: 1, indice: 2 },
];

// regra de eleição: o log do candidato está
// pelo menos tão atualizado quanto o meu?
function emDia(cand: No, eu: No): boolean {
  return cand.mandato > eu.mandato
    || (cand.mandato === eu.mandato
      && cand.indice >= eu.indice);
}

function eleicao(cand: No, mandato: number) {
  let votos = 1; // vota em si mesmo
  for (const eu of vivos) {
    if (eu === cand) continue;
    if (emDia(cand, eu)) votos++;
    else console.log(`  ${eu.id} nega: `
      + `log de ${cand.id} atrasado`);
  }
  const fim = votos >= maioria(5) ? "LÍDER" : "perde";
  console.log(`mandato ${mandato}: ${cand.id} tem ${votos}`
    + ` de 5 -> ${fim}`);
}

for (let n = 3; n <= 5; n++)
  console.log(`N=${n}: maioria ${maioria(n)}, `
    + `aguenta ${n - maioria(n)} queda(s)`);
eleicao(vivos[3], 2); // n4, sem a 3
eleicao(vivos[0], 3); // n0, em dia

// n1 volta achando que lidera o mandato 1
const meu = 1, daMensagem = 3;
if (daMensagem > meu)
  console.log(`n1 vê o mandato ${daMensagem}: vira seguidor`);
```

```output
N=3: maioria 2, aguenta 1 queda(s)
N=4: maioria 3, aguenta 1 queda(s)
N=5: maioria 3, aguenta 2 queda(s)
  n0 nega: log de n4 atrasado
  n2 nega: log de n4 atrasado
mandato 2: n4 tem 2 de 5 -> perde
mandato 3: n0 tem 4 de 5 -> LÍDER
n1 vê o mandato 3: vira seguidor
```

```notes
28 = "No Raft, o voto também é um só por mandato; aqui ficou de fora. A simulação completa está na página."
39 = "N=4 aguenta 1 queda, igual a N=3: o quarto nó só soma latência."
46 = "Não discute: atualiza o mandato e vira seguidor."
```

## incidente-zona.log

{{quiz:c3-incident-1}}

# Lock que expira e token de cerca

- Lock com TTL supõe que o dono termina antes de expirar. Pausa de GC, máquina virtual congelada ou rede lenta quebram isso sem o dono perceber.
- TTL maior ou Redlock só mudam o tamanho da pausa necessária para dar errado.
- A cerca mora no recurso: cada posse ganha um token crescente, que vai com a escrita, e o armazenamento recusa token menor que o maior já visto.
- No banco é um UPDATE com WHERE token_visto <= :token. Nenhuma linha mudou? Perdi a posse e paro.

## ideia.md

```md
# O lock é uma promessa no tempo
- Quem pausou não sabe que pausou: ao acordar, segue o código como se nada fosse.
- **Token de cerca** (fencing token): cada posse ganha um número crescente, como o mandato do Raft.
- O token vai junto com a escrita. O recurso recusa token menor que o maior já visto.
```

```panel
kind = "table"
title = "Tentativas que não bastam"
header = ["Tentativa", "Por que não basta"]
rows = [
  ["TTL (Time To Live, Tempo de Vida) maior", "só pede uma pausa maior"],
  ["Redlock", "protege o lock, não a escrita: a pausa continua"],
  ["checar o lock antes de gravar", "a pausa pode cair entre a checagem e a escrita"],
]
```

## incidente-cobranca.log

{{quiz:c4-incident-1}}

## armadilha.java

{{quiz:c4-trap-1}}

## TokenDeCerca.java

```java
public class TokenDeCerca {
    static class LockService {
        long proximo = 33;
        long conceder(String quem) {
            long token = proximo++; // cresce
            System.out.println("lock para " + quem
                + ", token " + token);
            return token;
        }
    }

    // a cerca mora no recurso, não no lock
    static class Armazem {
        long maiorVisto = 0;
        void gravar(String quem, long token) {
            if (token < maiorVisto) {
                System.out.println("RECUSADO: "
                    + quem + " veio com " + token
                    + ", já vi " + maiorVisto);
                return;
            }
            maiorVisto = token;
            System.out.println(quem
                + " gravou o lote com " + token);
        }
    }

    public static void main(String[] args) {
        var lock = new LockService();
        var banco = new Armazem();
        long a = lock.conceder("A");
        System.out.println("A pausa 41 s:"
            + " o lock expira");
        long b = lock.conceder("B");
        banco.gravar("B", b);
        banco.gravar("A", a); // A acorda e tenta
    }
}
```

```output
lock para A, token 33
A pausa 41 s: o lock expira
lock para B, token 34
B gravou o lote com 34
RECUSADO: A veio com 33, já vi 34
```

```notes
5 = "Na vida real, o etcd concede, e o revision da chave serve de token."
16 = "No banco: UPDATE ... SET token_visto = :token WHERE id = :id AND token_visto <= :token. Zero linhas afetadas: perdi a posse."
```

```kotlin name=token_de_cerca.kt
class ServicoDeLock {
    private var proximo = 33L

    fun conceder(quem: String): Long {
        val token = proximo++ // cresce
        println("lock para $quem, token $token")
        return token
    }
}

// a cerca mora no recurso, não no lock
class Armazem {
    private var maiorVisto = 0L

    fun gravar(quem: String, token: Long) {
        if (token >= maiorVisto) {
            maiorVisto = token
            println("$quem gravou o lote com $token")
        } else {
            println("RECUSADO: $quem veio com " +
                "$token, já vi $maiorVisto")
        }
    }
}

fun main() {
    val lock = ServicoDeLock()
    val armazem = Armazem()
    val a = lock.conceder("A")
    println("A pausa 41 s: o lock expira")
    val b = lock.conceder("B")
    armazem.gravar("B", b)
    armazem.gravar("A", a) // A acorda e tenta
}
```

```output
lock para A, token 33
A pausa 41 s: o lock expira
lock para B, token 34
B gravou o lote com 34
RECUSADO: A veio com 33, já vi 34
```

```notes
5 = "Na vida real, o etcd concede, e o revision da chave serve de token."
16 = "No banco: UPDATE ... SET token_visto = :token WHERE id = :id AND token_visto <= :token. Zero linhas afetadas: perdi a posse."
```

```python name=token_de_cerca.py
from itertools import count


class ServicoDeLock:
    def __init__(self) -> None:
        self._tokens = count(33)  # só cresce

    def conceder(self, quem: str) -> int:
        token = next(self._tokens)
        print(f"lock para {quem}, token {token}")
        return token


# a cerca fica no recurso, não no lock
class Armazenamento:
    maior_visto = 0

    def gravar(self, quem: str, token: int) -> None:
        if token < self.maior_visto:
            print(f"RECUSADO: {quem} veio com {token},"
                  f" já vi {self.maior_visto}")
            return
        self.maior_visto = token
        print(f"{quem} gravou o lote com {token}")


lock, banco = ServicoDeLock(), Armazenamento()
a = lock.conceder("A")
print("A pausa 41 s: o lock expira")
b = lock.conceder("B")
banco.gravar("B", b)
banco.gravar("A", a)  # A acorda e tenta
```

```output
lock para A, token 33
A pausa 41 s: o lock expira
lock para B, token 34
B gravou o lote com 34
RECUSADO: A veio com 33, já vi 34
```

```notes
6 = "Na vida real, quem concede é o etcd, e a revisão da chave serve de token."
19 = "No banco: UPDATE ... SET token_visto = :token WHERE id = :id AND token_visto <= :token. Zero linhas afetadas: perdi a posse."
```

```go name=token_de_cerca.go
package main

import "fmt"

type servicoTrava struct{ proximo int64 }

func (s *servicoTrava) conceder(quem string) int64 {
	token := s.proximo // cresce
	s.proximo++
	fmt.Printf("trava para %s, token %d\n", quem, token)
	return token
}

// a cerca mora no recurso, não na trava
type armazenamento struct{ maiorVisto int64 }

func (a *armazenamento) salvar(quem string, token int64) {
	if token < a.maiorVisto {
		fmt.Printf("RECUSADO: %s veio com %d, "+
			"já vi o %d\n",
			quem, token, a.maiorVisto)
		return
	}
	a.maiorVisto = token
	fmt.Printf("%s salvou o lote com %d\n",
		quem, token)
}

func main() {
	trava := &servicoTrava{proximo: 33}
	banco := &armazenamento{}
	a := trava.conceder("A")
	fmt.Println("A pausa 41 s: a trava expira")
	b := trava.conceder("B")
	banco.salvar("B", b)
	banco.salvar("A", a) // A acorda e tenta
}
```

```output
trava para A, token 33
A pausa 41 s: a trava expira
trava para B, token 34
B salvou o lote com 34
RECUSADO: A veio com 33, já vi o 34
```

```notes
8 = "Na vida real, o etcd concede."
18 = "No banco: UPDATE ... SET token_visto = :token WHERE id = :id AND token_visto <= :token. Zero linhas afetadas: perdi a posse."
```

```typescript name=token-de-cerca.ts
class LockService {
  proximo = 33;
  conceder(quem: string): number {
    const token = this.proximo++; // cresce
    console.log(`lock para ${quem}, token ${token}`);
    return token;
  }
}

// a cerca mora no recurso, não no lock
class Armazem {
  maiorVisto = 0;
  gravar(quem: string, token: number) {
    if (token < this.maiorVisto) {
      console.log(`RECUSADO: ${quem} veio com ${token}, `
        + `já vi ${this.maiorVisto}`);
      return;
    }
    this.maiorVisto = token;
    console.log(`${quem} gravou o lote com ${token}`);
  }
}

const lock = new LockService();
const banco = new Armazem();
const a = lock.conceder("A");
console.log("A pausa 41 s: o lock expira");
const b = lock.conceder("B");
banco.gravar("B", b);
banco.gravar("A", a); // A acorda e tenta
```

```output
lock para A, token 33
A pausa 41 s: o lock expira
lock para B, token 34
B gravou o lote com 34
RECUSADO: A veio com 33, já vi 34
```

```notes
4 = "Na vida real, o etcd concede, e o revision da chave serve de token."
14 = "No banco: UPDATE ... SET token_visto = :token WHERE id = :id AND token_visto <= :token. Zero linhas afetadas: perdi a posse."
```

# Mais fundo: o que o entrevistador cava

- Pre-Vote e CheckQuorum impedem que um nó de rede instável derrube um líder saudável subindo o mandato sem parar.
- Líder isolado ainda se acha líder. O ReadIndex confirma a liderança com a maioria antes de ler; no etcd, --consistency=s pede leitura local, que pode vir velha.
- Troca de membro é um por vez: o novo entra como learner sem voto, é promovido, e só então o velho sai.
- FLP: sem hipótese de tempo, ninguém garante que o consenso termina. O Raft mantém a safety sempre e depende de timeout só para a liveness.
- Com vários líderes, o LWW perde escrita em silêncio. O CRDT converge sem coordenação, mas não garante invariante global, como saldo >= 0 ou nome único.

## incidente-mandato.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# Leitura, membros e o limite teórico
- Líder isolado ainda se acha líder e pode responder leitura velha.
- **ReadIndex**: antes de ler, o líder troca um heartbeat com a maioria. O **lease** poupa a volta, mas depende de relógios com desvio limitado.
- Ao assumir, o líder grava um **no-op**: sem uma entrada confirmada do próprio mandato, não sabe até onde vai o commit.
- O etcd lê linearizável por padrão. `etcdctl get --consistency=s` lê local: rápido e talvez velho.
- Troca de membro, um por vez: o novo entra como **learner**, sem voto, é promovido, e só então o velho sai.
- **FLP** (Fischer, Lynch e Paterson): sem hipótese de tempo, ninguém garante que o consenso termina.
```

```notes
7 = "O Raft nunca decide errado (safety), com qualquer atraso. Só pode ficar sem líder um tempo (liveness), que depende de timeout."
```

```panel
kind = "list"
title = "Conflito com vários líderes"
items = [
  "**LWW**: fica o maior timestamp. Perde uma escrita em silêncio.",
  "Guardar as duas versões (irmãs) e a aplicação juntar na leitura.",
  "**CRDT** (Conflict-free Replicated Data Type, Tipo de Dado Replicado Livre de Conflito): contador, conjunto, texto colaborativo. Junta em qualquer ordem.",
  "Cada réplica aceita a escrita sozinha: nada impede duas réplicas de, juntas, furarem um limite.",
]
```

```panel
kind = "text"
title = "Consistent prefix"
lines = [
  "Quem lê vê as escritas na ordem em que aconteceram. Quebra quando escritas ligadas caem em partições diferentes, cada uma replicando no seu ritmo.",
  "Defesa: escritas relacionadas na mesma partição. Sem isso, metadados causais, como vetores de versão.",
]
```
