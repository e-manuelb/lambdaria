+++
title = "Filas e logs: RabbitMQ e Kafka"
npc = "Mestre-de-Cais Anacleto"
hello = [
  "No meu cais tem dois jeitos de cuidar de recado.",
  "Na fila, o estivador pega o caixote e ele sai do cais. No livro de bordo, tudo fica anotado, e cada ilha lê no seu ritmo.",
]
after = "Mesmo pedido, mesma chave, mesmo barco. Assim nada chega antes da hora."

[techniques.partition-key]
name = "Chave de partição pelo id"
desc = "Publique com a chave = id da entidade: mesma chave, mesma partição, e os eventos daquele pedido chegam na ordem."

[techniques.partitions-cap-parallelism]
name = "Partições ditam o paralelismo"
desc = "Num consumer group cada partição tem um consumidor só: consumidor além do número de partições fica parado, e vazão maior pede mais partições."

[techniques.log-replay]
name = "Log para reler a história"
desc = "Quem precisa ler o passado usa um log (Kafka) com grupo próprio e auto.offset.reset=earliest; numa fila, o que foi confirmado já sumiu."
+++

# Fila apaga, log guarda

- Na fila, cada mensagem vai para um consumidor só e some no ack; sem ack, é reentregue. Dois serviços recebendo tudo pedem uma fila cada.
- No log, ler não apaga: cada consumer group guarda o seu offset, e um grupo novo pode reler o que a retenção ainda guarda.
- Grupo novo sem offset salvo começa em latest, o padrão, e só vê o que chega depois. Para reler a história, earliest.
- Escolho pela necessidade principal: tarefas e roteamento por regra, RabbitMQ; vários leitores independentes e replay, Kafka.

## ideia.md

```md
# Fila apaga, log guarda
Um **message broker** desacopla quem produz de quem consome.
- **Fila** (RabbitMQ) é a senha do cartório: chamada, atendida, some do painel.
- O broker entrega e espera o **ack**. Com ack, apaga. Sem ack, porque o consumidor caiu, reentrega.
- Consumidores da mesma fila **competem**: cada mensagem vai para um só.
- **Log** (Kafka) é o livro de ocorrências do condomínio: cada registro ganha um **offset** e fica até a retenção vencer (7 dias por padrão), lido ou não.
- Quem lê é um **consumer group**, com o seu offset. Voltar no tempo é mudar o offset.
```

```notes
4 = "Nos dois modelos, quem processa precisa aguentar duplicata. A Dona Hildegarda, a próxima do cais, ensina como."
```

```panel
kind = "table"
title = "Os dois modelos"
header = ["", "Fila", "Log"]
rows = [
  ["ler apaga?", "sim, no ack", "não; só a retenção apaga"],
  ["dois serviços recebem tudo", "uma fila para cada", "um grupo para cada"],
  ["serviço que chega depois", "fila nova: só as próximas", "grupo novo: relê o retido"],
  ["voltar no tempo", "não dá: já apagou", "mudar o offset"],
]
```

## FilaELog.java

```java
import java.util.*;

public class FilaELog {
    public static void main(String[] args) {
        var msgs = List.of("p1", "p2", "p3", "p4");

        // fila: consumidores competem
        Deque<String> fila = new ArrayDeque<>(msgs);
        String[] cons = {"cobranca", "nota"};
        int i = 0;
        while (!fila.isEmpty()) {
            String m = fila.poll(); // ack: apaga
            System.out.println("fila " + m + " -> "
                + cons[i++ % 2]);
        }
        System.out.println("fila depois: " + fila);

        // log: ler não apaga; offset por grupo
        Map<String, Integer> offset = new TreeMap<>();
        offset.put("cobranca", 4);
        offset.put("nota", 1);
        offset.put("antifraude", 0); // grupo novo
        for (var g : offset.entrySet()) {
            var falta = msgs.subList(g.getValue(),
                msgs.size());
            System.out.println("log " + g.getKey()
                + " ainda lê " + falta);
        }
    }
}
```

```output
fila p1 -> cobranca
fila p2 -> nota
fila p3 -> cobranca
fila p4 -> nota
fila depois: []
log antifraude ainda lê [p1, p2, p3, p4]
log cobranca ainda lê []
log nota ainda lê [p2, p3, p4]
```

```notes
12 = "Aqui o poll entrega e dá ack de uma vez. No broker são dois passos."
22 = "Grupo novo começando do offset 0 é o earliest. O padrão faria ele começar no fim."
```

```kotlin name=fila_e_log.kt
fun main() {
    val msgs = listOf("p1", "p2", "p3", "p4")

    // fila: consumidores competem
    val fila = ArrayDeque(msgs)
    val consumidores = listOf("cobranca", "nota")
    var vez = 0
    while (fila.isNotEmpty()) {
        val msg = fila.removeFirst() // ack: apaga
        println("fila $msg -> ${consumidores[vez++ % 2]}")
    }
    println("fila depois: $fila")

    // log: ler não apaga; offset por grupo
    val offsets = sortedMapOf(
        "cobranca" to 4, "nota" to 1)
    offsets["antifraude"] = 0 // grupo novo
    for ((grupo, offset) in offsets) {
        println("log $grupo ainda lê " +
            "${msgs.drop(offset)}")
    }
}
```

```output
fila p1 -> cobranca
fila p2 -> nota
fila p3 -> cobranca
fila p4 -> nota
fila depois: []
log antifraude ainda lê [p1, p2, p3, p4]
log cobranca ainda lê []
log nota ainda lê [p2, p3, p4]
```

```notes
9 = "Aqui o `removeFirst` entrega e dá ack de uma vez. No broker são dois passos."
17 = "Grupo novo começando do offset 0 é o earliest. O padrão faria ele começar no fim."
```

```python name=fila_e_log.py
from collections import deque
from itertools import cycle

mensagens = ["p1", "p2", "p3", "p4"]

# fila: consumidores competem
fila = deque(mensagens)
consumidores = cycle(["cobranca", "nota"])
while fila:
    msg = fila.popleft()  # ack: apaga
    print(f"fila {msg} -> {next(consumidores)}")
print(f"fila depois: {list(fila)}")

# log: ler não apaga; offset por grupo
offsets = {"cobranca": 4, "nota": 1}
offsets["antifraude"] = 0  # grupo novo
for grupo, offset in sorted(offsets.items()):
    print(f"log {grupo} ainda lê {mensagens[offset:]}")
```

```output
fila p1 -> cobranca
fila p2 -> nota
fila p3 -> cobranca
fila p4 -> nota
fila depois: []
log antifraude ainda lê ['p1', 'p2', 'p3', 'p4']
log cobranca ainda lê []
log nota ainda lê ['p2', 'p3', 'p4']
```

```notes
10 = "Aqui o popleft entrega e dá ack de uma vez. No broker são dois passos."
16 = "Grupo novo começando do offset 0 é o earliest. O padrão faria ele começar no fim."
```

```go name=fila_e_log.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

func main() {
	msgs := []string{"p1", "p2", "p3", "p4"}

	// fila: consumidores competem
	fila := make(chan string, len(msgs))
	for _, m := range msgs {
		fila <- m
	}
	close(fila)
	cons := []string{"cobranca", "nota"}
	i := 0
	for m := range fila { // ack: apaga
		fmt.Println("fila", m, "->", cons[i%2])
		i++
	}
	fmt.Println("fila depois:", len(fila))

	// log: ler não apaga; offset por grupo
	offset := map[string]int{
		"cobranca":   4,
		"nota":       1,
		"antifraude": 0, // grupo novo
	}
	for _, g := range slices.Sorted(maps.Keys(offset)) {
		fmt.Println("log", g, "ainda lê",
			msgs[offset[g]:])
	}
}
```

```output
fila p1 -> cobranca
fila p2 -> nota
fila p3 -> cobranca
fila p4 -> nota
fila depois: 0
log antifraude ainda lê [p1 p2 p3 p4]
log cobranca ainda lê []
log nota ainda lê [p2 p3 p4]
```

```notes
20 = "O range entrega e remove juntos. O broker separa entrega e ack."
30 = "Grupo novo começando do offset 0 é o earliest. O padrão faria ele começar no fim."
```

```typescript name=fila-e-log.ts
const msgs = ["p1", "p2", "p3", "p4"];

// fila: consumidores competem
const fila = [...msgs];
const cons = ["cobranca", "nota"];
let i = 0;
while (fila.length > 0) {
  const m = fila.shift(); // ack: apaga
  console.log(`fila ${m} -> ${cons[i++ % 2]}`);
}
console.log(`fila depois: [${fila.join(", ")}]`);

// log: ler não apaga; offset por grupo
const offset = new Map<string, number>();
offset.set("cobranca", 4);
offset.set("nota", 1);
offset.set("antifraude", 0); // grupo novo
for (const g of [...offset.keys()].sort()) {
  const falta = msgs.slice(offset.get(g));
  console.log(`log ${g} ainda lê [${falta.join(", ")}]`);
}
```

```output
fila p1 -> cobranca
fila p2 -> nota
fila p3 -> cobranca
fila p4 -> nota
fila depois: []
log antifraude ainda lê [p1, p2, p3, p4]
log cobranca ainda lê []
log nota ainda lê [p2, p3, p4]
```

```notes
8 = "Aqui o shift entrega e dá ack de uma vez. No broker são dois passos."
17 = "Grupo novo começando do offset 0 é o earliest. O padrão faria ele começar no fim."
```

```panel
kind = "list"
title = "Voltar no tempo de verdade"
items = [
  "`kafka-consumer-groups --reset-offsets --to-earliest`",
  "Reposiciona o offset do grupo no início do que ainda está retido.",
]
```

## incidente-antifraude.log

{{quiz:c1-incident-1}}

# RabbitMQ: o exchange roteia, o prefetch reparte

- O produtor publica num exchange com uma routing key; os bindings copiam para cada fila que casa, e o que não casa é descartado sem aviso.
- direct compara a chave inteira; topic casa padrões com * (uma palavra) e # (zero ou mais); fanout copia para todas as filas ligadas.
- Prefetch é quantas mensagens sem ack um consumidor segura: alto dá vazão, baixo (1 a 10) reparte tarefa lenta. O Spring usa 250.
- Para não perder: quorum queue, replicada por Raft, e publisher confirms no produtor.

## ideia.md

```md
# O exchange roteia, o prefetch reparte
O RabbitMQ fala **AMQP** (Advanced Message Queuing Protocol, Protocolo Avançado de Enfileiramento de Mensagens). É como nos Correios: balcão, triagem, malote.
- O produtor publica num **exchange** com uma **routing key**. O exchange não guarda nada.
- Os **bindings** ("a fila X quer tal chave") copiam a mensagem para cada fila que casar. Nenhuma casou: **descartada sem aviso**.
- **direct**: chave igual. **topic**: padrão com `*` (uma palavra) e `#` (zero ou mais). **fanout**: todas as filas ligadas.
- **Prefetch**: quantas mensagens sem ack um consumidor pode segurar. O cliente AMQP puro não tem limite; o Spring AMQP usa 250.
- Não perder: **quorum queue**, replicada com Raft (as filas espelhadas saíram no 4.0), e **publisher confirms** no produtor.
```

```notes
4 = "mandatory=true devolve ao produtor; um alternate exchange recolhe. O returns do Spring está no Vale."
```

```python name=ideia.md
# O exchange roteia, o prefetch reparte
O RabbitMQ fala **AMQP** (Advanced Message Queuing Protocol, Protocolo Avançado de Enfileiramento de Mensagens). É como nos Correios: balcão, triagem, malote.
- O produtor publica num **exchange** com uma **routing key**. O exchange não guarda nada.
- Os **bindings** ("a fila X quer tal chave") copiam a mensagem para cada fila que casar. Nenhuma casou: **descartada sem aviso**.
- **direct**: chave igual. **topic**: padrão com `*` (uma palavra) e `#` (zero ou mais). **fanout**: todas as filas ligadas.
- **Prefetch**: quantas mensagens sem ack um consumidor pode segurar. pika e aio-pika não têm limite até você chamar `basic_qos` ou `set_qos`.
- Não perder: **quorum queue**, replicada com Raft (as filas espelhadas saíram no 4.0), e **publisher confirms** no produtor.
```

```notes
4 = "mandatory=True devolve ao produtor; um alternate exchange recolhe."
```

```panel
kind = "table"
title = "Topic exchange do laboratório 2"
header = ["binding", "pedido.criado.sp", "pedido.criado"]
rows = [
  ["`pedido.criado.*`", "recebe", "não: falta uma palavra"],
  ["`*.*.sp`", "recebe", "não"],
  ["`pagamento.#`", "não", "não"],
  ["`#`", "recebe", "recebe"],
]
```

## Topico.java

```java
import java.util.*;

public class Topico {
    // * = exatamente uma palavra; # = zero ou mais
    static boolean casa(String[] p, int i,
            String[] k, int j) {
        if (i == p.length) return j == k.length;
        if (p[i].equals("#")) {
            for (int t = j; t <= k.length; t++)
                if (casa(p, i + 1, k, t)) return true;
            return false;
        }
        return j < k.length
            && (p[i].equals("*") || p[i].equals(k[j]))
            && casa(p, i + 1, k, j + 1);
    }

    public static void main(String[] a) {
        Map<String, String> binds =
            new LinkedHashMap<>();
        binds.put("pedido.criado.*", "q.faturamento");
        binds.put("*.*.sp", "q.sp");
        binds.put("pagamento.#", "q.conciliacao");
        binds.put("pedido.#", "q.auditoria");
        var chaves = List.of("pedido.criado.sp",
            "pedido.criado", "estoque.baixo.mg");
        for (var rk : chaves) {
            var filas = new ArrayList<String>();
            binds.forEach((b, q) -> {
                if (casa(b.split("\\."), 0,
                    rk.split("\\."), 0)) filas.add(q);
            });
            System.out.println(rk + " -> " + (filas
                .isEmpty() ? "descartada" : filas));
        }
    }
}
```

```output
pedido.criado.sp -> [q.faturamento, q.sp, q.auditoria]
pedido.criado -> [q.auditoria]
estoque.baixo.mg -> descartada
```

```notes
24 = "O # aceita zero ou mais palavras. Sozinho, como na tabela, pegaria tudo."
34 = "Nenhum binding casou: o exchange descarta, e o produtor nem fica sabendo."
```

```kotlin name=topico.kt
// * = exatamente uma palavra; # = zero ou mais
fun casa(p: List<String>, k: List<String>): Boolean =
    when (p.firstOrNull()) {
        null -> k.isEmpty()
        "#" -> (0..k.size).any {
            casa(p.drop(1), k.drop(it))
        }
        else -> k.isNotEmpty() &&
            (p[0] == "*" || p[0] == k[0]) &&
            casa(p.drop(1), k.drop(1))
    }

fun main() {
    val ligacoes = mapOf(
        "pedido.criado.*" to "q.faturamento",
        "*.*.sp" to "q.sp",
        "pagamento.#" to "q.conciliacao",
        "pedido.#" to "q.auditoria")
    val chaves = listOf("pedido.criado.sp",
        "pedido.criado", "estoque.baixo.mg")
    for (rk in chaves) {
        val filas = ligacoes.filterKeys {
            casa(it.split("."), rk.split("."))
        }.values
        println("$rk -> " + if (filas.isEmpty())
            "descartada" else "$filas")
    }
}
```

```output
pedido.criado.sp -> [q.faturamento, q.sp, q.auditoria]
pedido.criado -> [q.auditoria]
estoque.baixo.mg -> descartada
```

```notes
5 = "O # aceita zero ou mais palavras. Sozinho, como na tabela, pegaria tudo."
26 = "Nenhum binding casou: o exchange descarta, e o produtor nem fica sabendo."
```

```python name=topico.py
# * = exatamente uma palavra; # = zero ou mais
def casa(padrao: list[str], chave: list[str]) -> bool:
    match padrao:
        case []:
            return not chave
        case ["#", *resto]:
            return any(casa(resto, chave[i:])
                       for i in range(len(chave) + 1))
        case [palavra, *resto]:
            return (bool(chave) and palavra in ("*", chave[0])
                    and casa(resto, chave[1:]))


BINDINGS = {
    "pedido.criado.*": "q.faturamento",
    "*.*.sp": "q.sp",
    "pagamento.#": "q.conciliacao",
    "pedido.#": "q.auditoria",
}

for rk in ["pedido.criado.sp", "pedido.criado",
           "estoque.baixo.mg"]:
    filas = [fila for binding, fila in BINDINGS.items()
             if casa(binding.split("."), rk.split("."))]
    print(f"{rk} -> {filas or 'descartada'}")
```

```output
pedido.criado.sp -> ['q.faturamento', 'q.sp', 'q.auditoria']
pedido.criado -> ['q.auditoria']
estoque.baixo.mg -> descartada
```

```notes
7 = "O # aceita zero ou mais palavras. Sozinho, como na tabela, pegaria tudo."
25 = "Nenhum binding casou: o exchange descarta, e o produtor não fica sabendo."
```

```go name=topico.go
package main

import (
	"fmt"
	"strings"
)

// * = exatamente uma palavra; # = zero ou mais
func casa(p, k []string) bool {
	if len(p) == 0 {
		return len(k) == 0
	}
	if p[0] == "#" {
		for t := range len(k) + 1 {
			if casa(p[1:], k[t:]) {
				return true
			}
		}
		return false
	}
	return len(k) > 0 &&
		(p[0] == "*" || p[0] == k[0]) &&
		casa(p[1:], k[1:])
}

type ligacao struct{ padrao, fila string }

func main() {
	ligacoes := []ligacao{
		{"pedido.criado.*", "q.faturamento"},
		{"*.*.sp", "q.sp"},
		{"pagamento.#", "q.conciliacao"},
		{"pedido.#", "q.auditoria"},
	}
	chaves := []string{"pedido.criado.sp",
		"pedido.criado", "estoque.baixo.mg"}
	for _, rk := range chaves {
		var filas []string
		for _, l := range ligacoes {
			if casa(strings.Split(l.padrao, "."),
				strings.Split(rk, ".")) {
				filas = append(filas, l.fila)
			}
		}
		if len(filas) == 0 {
			fmt.Println(rk, "-> descartada")
			continue
		}
		fmt.Println(rk, "->", filas)
	}
}
```

```output
pedido.criado.sp -> [q.faturamento q.sp q.auditoria]
pedido.criado -> [q.auditoria]
estoque.baixo.mg -> descartada
```

```notes
14 = "O # aceita zero ou mais palavras. Sozinho, como na tabela, pegaria tudo."
46 = "Nenhum binding casou: o exchange descarta, e o produtor nem fica sabendo."
```

```typescript name=topico.ts
// * = exatamente uma palavra; # = zero ou mais
function casa(p: string[], i: number,
    k: string[], j: number): boolean {
  if (i === p.length) return j === k.length;
  if (p[i] === "#") {
    for (let t = j; t <= k.length; t++)
      if (casa(p, i + 1, k, t)) return true;
    return false;
  }
  return j < k.length
    && (p[i] === "*" || p[i] === k[j])
    && casa(p, i + 1, k, j + 1);
}

const binds = new Map<string, string>();
binds.set("pedido.criado.*", "q.faturamento");
binds.set("*.*.sp", "q.sp");
binds.set("pagamento.#", "q.conciliacao");
binds.set("pedido.#", "q.auditoria");
const chaves = ["pedido.criado.sp",
  "pedido.criado", "estoque.baixo.mg"];
for (const rk of chaves) {
  const filas: string[] = [];
  binds.forEach((q, b) => {
    if (casa(b.split("."), 0,
      rk.split("."), 0)) filas.push(q);
  });
  console.log(rk + " -> " + (filas.length === 0
    ? "descartada" : `[${filas.join(", ")}]`));
}
```

```output
pedido.criado.sp -> [q.faturamento, q.sp, q.auditoria]
pedido.criado -> [q.auditoria]
estoque.baixo.mg -> descartada
```

```notes
19 = "O # aceita zero ou mais palavras. Sozinho, como na tabela, pegaria tudo."
29 = "Nenhum binding casou: o exchange descarta, e o produtor nem fica sabendo."
```

```panel
kind = "text"
track = "java"
title = "No Spring"
caption = "Publica no exchange, nunca direto na fila."
lines = [
  "`rabbit.convertAndSend(\"pedidos\",`",
  "`    \"pedido.pago.sp\", ev);`",
]
```

## incidente-pdf.log

{{quiz:c2-incident-1}}

# Kafka: a chave dá a ordem, a partição dá o teto

- Um tópico se divide em partições, cada uma um log separado, e a ordem só existe dentro de cada partição.
- A chave escolhe a partição pelo hash: mesmo id de pedido, mesma partição, mesma ordem. Sem chave, não há ordem entre os eventos.
- No consumer group, cada partição tem um consumidor só: os que passam do número de partições ficam ociosos. Mais vazão pede mais partições.
- Aumentar partições muda o divisor: parte das chaves troca de partição e perde a ordem na transição.

## ideia.md

```md
# A chave dá a ordem, a partição dá o teto
Num restaurante, a mesa 12 passa sempre no mesmo caixa, e cada bobina tem um cozinheiro só.
- Um tópico tem **partições**, cada uma um log separado. A ordem só vale **dentro** da partição.
- Com chave: partição = murmur2(chave) % N. Mesma chave, mesma partição, mesma ordem.
- Sem chave: o **sticky partitioner** espalha por lote, sem ordem entre eles.
- No grupo, cada partição tem **um consumidor só**. Entrou ou saiu alguém, o **rebalance** redistribui.
- Mais partições depois **mudam o divisor**: parte das chaves troca de partição.
```

```python name=ideia.md
# A chave dá a ordem, a partição dá o teto
Num restaurante, a mesa 12 passa sempre no mesmo caixa, e cada bobina tem um cozinheiro só.
- Um tópico tem **partições**, cada uma um log separado. A ordem só vale **dentro** da partição.
- Com chave: partição = murmur2(chave) % N. Mesma chave, mesma partição, mesma ordem.
- Sem chave: o aiokafka sorteia uma partição para cada registro, sem ordem entre eles.
- No grupo, cada partição tem **um consumidor só**. Entrou ou saiu alguém, o **rebalance** redistribui.
- Mais partições depois **mudam o divisor**: parte das chaves troca de partição.
```

```panel
kind = "flow"
title = "O caminho de um evento"
caption = "Criado, pago e enviado do pedido-1001 seguem o mesmo caminho, em ordem."
steps = [
  "`pedido-1001`",
  "murmur2 % 3",
  "P0",
  "C1",
]
```

## Particoes.java

```java
import java.util.*;

public class Particoes {
    static int particao(String chave, int n) {
        return Math.floorMod(chave.hashCode(), n);
    }

    // Range: P / C partições seguidas por
    // consumidor; os primeiros levam uma a mais
    static Map<String, List<Integer>> range(
            int parts, int cons) {
        Map<String, List<Integer>> out =
            new LinkedHashMap<>();
        int base = parts / cons;
        int extra = parts % cons, p = 0;
        for (int i = 0; i < cons; i++) {
            var ps = new ArrayList<Integer>();
            int n = base + (i < extra ? 1 : 0);
            for (int j = 0; j < n; j++) ps.add(p++);
            out.put("C" + (i + 1), ps);
        }
        return out;
    }

    public static void main(String[] a) {
        String k1 = "pedido-1001";
        for (var ev : List.of("criado", "pago",
                "enviado"))
            System.out.println(k1 + " " + ev
                + " -> P" + particao(k1, 3));

        int mudaram = 0;
        for (int i = 1001; i <= 1010; i++) {
            String k = "pedido-" + i;
            if (particao(k, 3) != particao(k, 6))
                mudaram++;
        }
        System.out.println("de 3 para 6 partições: "
            + mudaram + " de 10 chaves mudaram");

        for (int c = 1; c <= 4; c++)
            System.out.println(c + " consumidor(es): "
                + range(3, c));
    }
}
```

```output
pedido-1001 criado -> P1
pedido-1001 pago -> P1
pedido-1001 enviado -> P1
de 3 para 6 partições: 6 de 10 chaves mudaram
1 consumidor(es): {C1=[0, 1, 2]}
2 consumidor(es): {C1=[0, 1], C2=[2]}
3 consumidor(es): {C1=[0], C2=[1], C3=[2]}
4 consumidor(es): {C1=[0], C2=[1], C3=[2], C4=[]}
```

```notes
5 = "O produtor real usa murmur2 nos bytes da chave, e ali o pedido-1001 cai na P0. A ideia é a mesma."
42 = "Com 4 consumidores e 3 partições, o C4 recebe [] e fica ocioso no grupo."
```

```kotlin name=particoes.kt
fun particao(chave: String, n: Int) =
    chave.hashCode().mod(n)

// Range: P / C partições seguidas por
// consumidor; os primeiros levam uma a mais
fun range(partes: Int,
          consumidores: Int): Map<String, List<Int>> {
    var proxima = 0
    return (0..<consumidores).associate { i ->
        val extra = if (i < partes % consumidores) 1 else 0
        val tamanho = partes / consumidores + extra
        "C${i + 1}" to List(tamanho) { proxima++ }
    }
}

fun main() {
    val pedido = "pedido-1001"
    for (ev in listOf("criado", "pago", "enviado"))
        println("$pedido $ev -> P${particao(pedido, 3)}")

    val mudaram = (1001..1010).count {
        val k = "pedido-$it"
        particao(k, 3) != particao(k, 6)
    }
    println("de 3 para 6 partições: " +
        "$mudaram de 10 chaves mudaram")

    for (c in 1..4)
        println("$c consumidor(es): ${range(3, c)}")
}
```

```output
pedido-1001 criado -> P1
pedido-1001 pago -> P1
pedido-1001 enviado -> P1
de 3 para 6 partições: 6 de 10 chaves mudaram
1 consumidor(es): {C1=[0, 1, 2]}
2 consumidor(es): {C1=[0, 1], C2=[2]}
3 consumidor(es): {C1=[0], C2=[1], C3=[2]}
4 consumidor(es): {C1=[0], C2=[1], C3=[2], C4=[]}
```

```notes
2 = "O produtor real usa murmur2 nos bytes da chave: ali o pedido-1001 cai na P0. A mesma ideia, com o `mod` dando de 0 a n-1."
28 = "Com 4 consumidores e 3 partições, o C4 recebe [] e fica ocioso no grupo."
```

```python name=particoes.py
from zlib import crc32


def particao(chave: str, n: int) -> int:
    return crc32(chave.encode()) % n


# Range: P / C partições seguidas por
# consumidor; os primeiros levam uma a mais
def atribuir(particoes: int, consumidores: int):
    base, sobra = divmod(particoes, consumidores)
    saida, inicio = {}, 0
    for i in range(consumidores):
        tamanho = base + (i < sobra)
        saida[f"C{i + 1}"] = list(range(inicio, inicio + tamanho))
        inicio += tamanho
    return saida


for evento in ("criado", "pago", "enviado"):
    print(f"pedido-1001 {evento} -> P{particao('pedido-1001', 3)}")

chaves = [f"pedido-{i}" for i in range(1001, 1011)]
mudaram = sum(particao(k, 3) != particao(k, 6) for k in chaves)
print(f"de 3 para 6 partições: {mudaram} de 10 chaves mudaram")

for c in range(1, 5):
    print(f"{c} consumidor(es): {atribuir(3, c)}")
```

```output
pedido-1001 criado -> P1
pedido-1001 pago -> P1
pedido-1001 enviado -> P1
de 3 para 6 partições: 4 de 10 chaves mudaram
1 consumidor(es): {'C1': [0, 1, 2]}
2 consumidor(es): {'C1': [0, 1], 'C2': [2]}
3 consumidor(es): {'C1': [0], 'C2': [1], 'C3': [2]}
4 consumidor(es): {'C1': [0], 'C2': [1], 'C3': [2], 'C4': []}
```

```notes
5 = "Não use o hash embutido: para str ele muda a cada execução. O aiokafka usa murmur2, como o Java; o confluent-kafka usa CRC32 por padrão."
27 = "Com 4 consumidores e 3 partições, C4 recebe [] e fica ocioso no grupo."
```

```go name=particoes.go
package main

import (
	"fmt"
	"hash/fnv"
)

func particao(chave string, n int) int {
	h := fnv.New32a()
	h.Write([]byte(chave))
	return int(h.Sum32() % uint32(n))
}

// Range: P / C partições seguidas por
// consumidor; os primeiros levam uma a mais
func distribuir(partes, cons int) [][]int {
	base, extra := partes/cons, partes%cons
	saida := make([][]int, cons)
	p := 0
	for i := range cons {
		n := base
		if i < extra {
			n++
		}
		for range n {
			saida[i] = append(saida[i], p)
			p++
		}
	}
	return saida
}

func main() {
	k1 := "pedido-1001"
	for _, ev := range []string{"criado", "pago",
		"enviado"} {
		fmt.Printf("%s %s -> P%d\n", k1, ev,
			particao(k1, 3))
	}

	mudaram := 0
	for i := 1001; i <= 1010; i++ {
		k := fmt.Sprintf("pedido-%d", i)
		if particao(k, 3) != particao(k, 6) {
			mudaram++
		}
	}
	fmt.Printf("de 3 para 6 partições: "+
		"%d de 10 chaves mudaram\n", mudaram)

	for c := 1; c <= 4; c++ {
		fmt.Println(c, "consumidor(es):", distribuir(3, c))
	}
}
```

```output
pedido-1001 criado -> P1
pedido-1001 pago -> P1
pedido-1001 enviado -> P1
de 3 para 6 partições: 6 de 10 chaves mudaram
1 consumidor(es): [[0 1 2]]
2 consumidor(es): [[0 1] [2]]
3 consumidor(es): [[0] [1] [2]]
4 consumidor(es): [[0] [1] [2] []]
```

```notes
11 = "Aqui o hash é FNV. O produtor de referência usa murmur2 nos bytes da chave, e cada cliente tem o seu padrão: confira antes de misturar produtores."
52 = "Com 4 consumidores e 3 partições, o quarto recebe [] e fica ocioso no grupo."
```

```typescript name=particoes.ts
function particao(chave: string, n: number): number {
  let h = 0; // um hash simples de texto
  for (let i = 0; i < chave.length; i++)
    h = (Math.imul(31, h) + chave.charCodeAt(i)) | 0;
  return ((h % n) + n) % n;
}

// Range: P / C partições seguidas por
// consumidor; os primeiros levam uma a mais
function range(parts: number, cons: number): string {
  const out: string[] = [];
  const base = Math.floor(parts / cons);
  const extra = parts % cons;
  let p = 0;
  for (let i = 0; i < cons; i++) {
    const ps: number[] = [];
    const n = base + (i < extra ? 1 : 0);
    for (let j = 0; j < n; j++) ps.push(p++);
    out.push(`C${i + 1}=[${ps.join(", ")}]`);
  }
  return `{${out.join(", ")}}`;
}

const k1 = "pedido-1001";
for (const ev of ["criado", "pago", "enviado"])
  console.log(`${k1} ${ev} -> P${particao(k1, 3)}`);

let mudaram = 0;
for (let i = 1001; i <= 1010; i++) {
  const k = `pedido-${i}`;
  if (particao(k, 3) !== particao(k, 6)) mudaram++;
}
console.log(`de 3 para 6 partições: ${mudaram} de 10 chaves mudaram`);

for (let c = 1; c <= 4; c++)
  console.log(`${c} consumidor(es): ${range(3, c)}`);
```

```output
pedido-1001 criado -> P1
pedido-1001 pago -> P1
pedido-1001 enviado -> P1
de 3 para 6 partições: 6 de 10 chaves mudaram
1 consumidor(es): {C1=[0, 1, 2]}
2 consumidor(es): {C1=[0, 1], C2=[2]}
3 consumidor(es): {C1=[0], C2=[1], C3=[2]}
4 consumidor(es): {C1=[0], C2=[1], C3=[2], C4=[]}
```

```notes
5 = "O produtor Java do Kafka usa murmur2 nos bytes da chave, e ali o pedido-1001 cai na P0. A ideia é a mesma."
36 = "Com 4 consumidores e 3 partições, o C4 recebe [] e fica ocioso no grupo."
```

```panel
kind = "text"
track = "java"
title = "No Spring"
caption = "`partitions` é o teto de paralelismo do grupo."
lines = [
  "`kafka.send(\"pedidos\", \"pedido-\" + id, ev);`",
  "`TopicBuilder.name(\"pedidos\").partitions(6).replicas(3)`",
]
```

```panel
kind = "text"
track = "python"
title = "No Python"
caption = "`num_partitions` é o teto de paralelismo do grupo."
lines = [
  "`NewTopic(\"pedidos\", num_partitions=6,`",
  "`    replication_factor=3)`",
  "O aiokafka recebe a chave e o valor como `bytes`, a menos que você configure um serializer.",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

# Não perder, não travar

- Com acks=all, o líder só confirma quando as réplicas em sincronia gravaram. Com fator 3 e min.insync.replicas=2, perder dois brokers faz o tópico recusar escrita em vez de arriscar perda.
- Dois detectores: o heartbeat pega o processo morto (session.timeout.ms, 45 s); max.poll.interval.ms (5 min) pega o vivo que demora entre dois poll().
- Lote lento expulsa o consumidor, o commit falha e o lote volta do zero, em loop. Correção: lote menor, timeout na chamada externa e handler idempotente.
- O atraso se mede em lag por partição, e o alerta é para lag que só cresce.

## ideia.md

```md
# Não perder, não travar
- Cada partição tem um **líder** e seguidoras. As que estão em dia formam a **ISR** (In-Sync Replicas, Réplicas em Sincronia).
- **acks=all**: o líder só confirma quando a ISR gravou. **min.insync.replicas** é o mínimo para aceitar a escrita.
- Desde o Kafka 3.0, o produtor já vem com acks=all e **idempotência** ligada.
- Processo morto para o **heartbeat** e sai em session.timeout.ms (45 s). Processo vivo e lento sai em **max.poll.interval.ms** (5 min entre dois poll()).
- **Lag** = log end offset menos o offset que o grupo confirmou, por partição.
```

```notes
4 = "Ela só deduplica os retries da mesma sessão do produtor. Exactly-once fica com a Dona Hildegarda."
6 = "Lag em registros não diz o atraso em tempo: depende da vazão. O alarme é o lag que só cresce."
```

```python name=ideia.md
# Não perder, não travar
- Cada partição tem um **líder** e seguidoras. As que estão em dia formam a **ISR** (In-Sync Replicas, Réplicas em Sincronia).
- **acks=all**: o líder só confirma quando a ISR gravou. **min.insync.replicas** é o mínimo para aceitar a escrita.
- No aiokafka o produtor começa com acks=1 e sem idempotência (o cliente Java liga os dois): passe `enable_idempotence=True`.
- Processo morto para o **heartbeat** e sai em session_timeout_ms (10 s no aiokafka). Processo vivo e lento sai em **max.poll.interval.ms** (5 min entre dois poll()).
- **Lag** = log end offset menos o offset que o grupo confirmou, por partição.
```

```notes
4 = "Ela só deduplica os retries da mesma sessão do produtor. Exactly-once fica com a Dona Hildegarda."
6 = "Lag em registros não diz o atraso em tempo: depende da vazão. O alarme é o lag que só cresce."
```

```panel
kind = "table"
title = "O que eu configuro"
header = ["config", "padrão", "o que eu ponho"]
rows = [
  ["`acks`", "all", "all"],
  ["`min.insync.replicas`", "1", "2, com fator 3"],
  ["`max.poll.records`", "500", "menor, se o handler chama rede"],
  ["`max.poll.interval.ms`", "5 min", "manter"],
  ["`auto.offset.reset`", "latest", "earliest em grupo novo que precisa do passado"],
]
```

```panel
kind = "table"
track = "python"
title = "No aiokafka"
header = ["config", "padrão"]
rows = [
  ["`acks`", "1"],
  ["`max_poll_records`", "None"],
  ["`enable_auto_commit`", "True"],
]
```

## Lote.java

```java
public class Lote {
    static final long LIMITE_S = 300; // 5 min

    static void lote(String nome, int registros,
            long msPorRegistro) {
        long s = registros * msPorRegistro / 1000;
        System.out.println(nome + ": " + registros
            + " x " + msPorRegistro + " ms = " + s
            + " s -> "
            + (s > LIMITE_S ? "EXPULSO" : "ok"));
    }

    public static void main(String[] a) {
        lote("padrão", 500, 700);
        lote("lote menor", 50, 700);
        // read timeout de 1 s: o pior caso
        lote("só timeout", 500, 1000);
    }
}
```

```output
padrão: 500 x 700 ms = 350 s -> EXPULSO
lote menor: 50 x 700 ms = 35 s -> ok
só timeout: 500 x 1000 ms = 500 s -> EXPULSO
```

```notes
2 = "É o max.poll.interval.ms padrão: o tempo máximo entre dois poll()."
17 = "O timeout sozinho não basta. Mas sem read timeout, um registro pode prender o loop para sempre."
```

```kotlin name=lote.kt
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.minutes

val LIMITE = 5.minutes

fun lote(nome: String, registros: Int,
         porRegistro: Duration) {
    val total = porRegistro * registros
    val veredito =
        if (total > LIMITE) "EXPULSO" else "ok"
    println("$nome: $registros x " +
        "${porRegistro.inWholeMilliseconds} ms = " +
        "${total.inWholeSeconds} s -> $veredito")
}

fun main() {
    lote("padrão", 500, 700.milliseconds)
    lote("lote menor", 50, 700.milliseconds)
    // timeout de leitura de 1 s: o pior caso
    lote("só timeout", 500, 1000.milliseconds)
}
```

```output
padrão: 500 x 700 ms = 350 s -> EXPULSO
lote menor: 50 x 700 ms = 35 s -> ok
só timeout: 500 x 1000 ms = 500 s -> EXPULSO
```

```notes
5 = "É o max.poll.interval.ms padrão: o tempo máximo entre dois poll()."
21 = "O timeout sozinho não basta. Mas sem read timeout, um registro pode prender o loop para sempre."
```

```python name=lote.py
LIMITE_S = 300  # 5 min


def lote(nome: str, registros: int, ms_por_registro: int) -> None:
    segundos = registros * ms_por_registro // 1000
    veredito = "EXPULSO" if segundos > LIMITE_S else "ok"
    print(f"{nome}: {registros} x {ms_por_registro} ms"
          f" = {segundos} s -> {veredito}")


lote("padrão", 500, 700)
lote("lote menor", 50, 700)
# timeout de leitura de 1 s: o pior caso
lote("só timeout", 500, 1000)
```

```output
padrão: 500 x 700 ms = 350 s -> EXPULSO
lote menor: 50 x 700 ms = 35 s -> ok
só timeout: 500 x 1000 ms = 500 s -> EXPULSO
```

```notes
1 = "No aiokafka, max_poll_interval_ms: o limite entre dois getmany()."
14 = "O timeout sozinho não basta."
```

```go name=lote.go
package main

import (
	"fmt"
	"time"
)

const limite = 5 * time.Minute

func lote(nome string, registros int,
	porRegistro time.Duration) {
	total := time.Duration(registros) * porRegistro
	veredito := "ok"
	if total > limite {
		veredito = "EXPULSO"
	}
	fmt.Printf("%s: %d x %v = %v -> %s\n", nome,
		registros, porRegistro, total, veredito)
}

func main() {
	lote("padrão", 500, 700*time.Millisecond)
	lote("lote menor", 50, 700*time.Millisecond)
	// timeout de leitura de 1 s: o pior caso
	lote("só o timeout", 500, time.Second)
}
```

```output
padrão: 500 x 700ms = 5m50s -> EXPULSO
lote menor: 50 x 700ms = 35s -> ok
só o timeout: 500 x 1s = 8m20s -> EXPULSO
```

```notes
8 = "5 min é o padrão do cliente Java. Confira o da sua biblioteca Go."
25 = "O timeout sozinho não basta. Mas sem read timeout, um registro pode prender o loop para sempre."
```

```typescript name=lote.ts
const LIMITE_S = 300; // 5 min

function lote(nome: string, registros: number,
    msPorRegistro: number) {
  const s = Math.floor((registros * msPorRegistro) / 1000);
  console.log(`${nome}: ${registros} x ${msPorRegistro}`
    + ` ms = ${s} s -> `
    + (s > LIMITE_S ? "EXPULSO" : "ok"));
}

lote("padrão", 500, 700);
lote("lote menor", 50, 700);
// read timeout de 1 s: o pior caso
lote("só timeout", 500, 1000);
```

```output
padrão: 500 x 700 ms = 350 s -> EXPULSO
lote menor: 50 x 700 ms = 35 s -> ok
só timeout: 500 x 1000 ms = 500 s -> EXPULSO
```

```notes
1 = "max.poll.interval.ms padrão do Java e do librdkafka: o máximo entre dois polls."
14 = "Sozinho não basta, mas sem AbortSignal.timeout uma chamada lenta prende o consumidor por minutos."
```

## incidente-rebalance.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Com Range (eager), todo rebalance para o grupo. O CooperativeStickyAssignor move só o que muda de dono, e o static membership deixa o pod reiniciar sem rebalance.
- No Kafka 4.0, o KIP-848 põe o broker para calcular a divisão sem parar o grupo, mas o cliente opta com group.protocol=consumer, e max.poll.interval.ms segue valendo.
- A retenção não espera ninguém: offset antes do início do log, latest pula para o fim e descarta o meio. Estado por chave pede cleanup.policy=compact.
- Mais workers que partições: mais partições, paralelo dentro do consumidor ou fila (RabbitMQ ou share group), que perde a ordem por chave.

## rebalance.md

```md
# O que para no deploy
- Protocolo clássico com **Range** (eager): todos largam as partições e esperam a nova divisão.
- O **CooperativeStickyAssignor** só revoga as partições que mudam de dono.
- **Static membership**: `group.instance.id` fixo, como o nome do pod num StatefulSet. Voltou antes do session.timeout.ms, recebe as mesmas partições, sem rebalance.
- **KIP-848** (KIP: Kafka Improvement Proposal, Proposta de Melhoria do Kafka), pronto no Kafka 4.0: o broker calcula a divisão, e cada membro só larga ou ganha o que mudou.
- O cliente precisa optar com `group.protocol=consumer`. Session timeout e heartbeat viram config do broker.
```

```notes
6 = "Migra sem parar o grupo, num rolling restart com a config nova. O max.poll.interval.ms segue no cliente."
```

```python name=rebalance.md
# O que para no deploy
- Protocolo clássico, eager: todos largam as partições e esperam a nova divisão. O assignor padrão do aiokafka é o **RoundRobin** (o do Java começa no Range).
- O aiokafka não tem o **CooperativeStickyAssignor**: o `StickyPartitionAssignor` dele mantém a divisão parecida, mas antes todos ainda largam tudo.
- **Static membership**: `group_instance_id` fixo, como o nome do pod num StatefulSet. Voltou antes do session_timeout_ms, recebe as mesmas partições, sem rebalance.
- **KIP-848** (KIP: Kafka Improvement Proposal, Proposta de Melhoria do Kafka), pronto no Kafka 4.0: o broker calcula a divisão, e cada membro só larga ou ganha o que mudou.
- `group.protocol=consumer` é uma configuração do confluent-kafka.
```

```panel
kind = "table"
title = "Num rolling deploy"
header = ["mecanismo", "o que para"]
rows = [
  ["Range (eager)", "o grupo inteiro, duas vezes por pod"],
  ["CooperativeSticky", "só as partições que mudam de dono"],
  ["static membership", "nada, se o pod volta dentro do session.timeout.ms"],
  ["KIP-848", "só o que muda, sem parar o grupo"],
]
```

## incidente-retencao.log

{{quiz:c5-incident-1}}

## share-groups.md

```md
# 6 partições, 50 workers
Num consumer group, 44 ficariam ociosos. Três saídas:
- **Mais partições**: remapeia chaves e custa recursos no broker.
- **Paralelo dentro do consumidor**: um pool interno; você mantém a ordem por chave e só faz commit do que terminou.
- **Fila**: RabbitMQ, ou **share group** no Kafka 4.2+. Cada registro fica travado 30 s para um consumidor e é confirmado um a um; passou de 5 entregas, é arquivado.
- O preço da share group é a **ordem**: a mesma chave pode rodar em dois consumidores ao mesmo tempo.
```

```panel
kind = "list"
title = "Quando ainda escolho RabbitMQ"
items = [
  "headers exchange: roteia por cabeçalho",
  "TTL (Time To Live, Tempo de Vida) e prioridade por mensagem",
  "request-reply nativo, com reply_to",
  "single active consumer: ordem com failover",
  "streams: log com replay dentro do RabbitMQ",
]
```
