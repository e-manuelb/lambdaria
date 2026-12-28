+++
title = "Transações distribuídas: saga, 2PC, event sourcing e CQRS"
npc = "Piloto Lauro Cabotagem"
hello = [
  "Cada porto tem o seu livro, e nenhum apaga o do vizinho.",
  "Se a viagem dá errado, eu volto porto por porto.",
]
after = "Desfazer é navegar de volta, do último porto ao primeiro."

[techniques.compensate-in-reverse]
name = "Compensar ao contrário"
desc = "Se um passo da saga falha, as compensações rodam do último passo feito para o primeiro."

[techniques.irreversible-last]
name = "Irreversível por último"
desc = "Passos que podem falhar por regra de negócio vêm antes; e-mail e nota fiscal só depois do ponto sem volta."

[techniques.query-before-compensating]
name = "Consultar antes de compensar"
desc = "Prazo vencido é falha ambígua: pergunte o status ao participante antes de seguir ou compensar."
+++

# Não existe rollback pela rede

- O @Transactional cobre uma conexão com um banco só. HTTP, Kafka e e-mail ficam de fora e não voltam no rollback.
- Escrita dupla erra dos dois jeitos: publicar antes do commit espalha evento falso; depois, perde o evento se o processo cair no meio.
- Outbox: o evento vai para uma tabela no mesmo commit do dado, e um relay publica pelo menos uma vez. Por isso o consumidor é idempotente.
- O AFTER_COMMIT evita o evento falso, mas ainda perde o envio se o processo cair. A outbox resolve os dois.

## ideia.md

```md
# Sem borracha para dois livros
O cartório recusou depois que o banco liberou o financiamento: o banco faz um lançamento novo, não apaga o antigo.
O `@Transactional` abre uma transação **ACID** (Atomicity, Consistency, Isolation, Durability, Atomicidade, Consistência, Isolamento, Durabilidade) numa conexão, presa à thread, com um banco só.
Chamada **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto), mensagem no Kafka e e-mail ficam fora: o rollback não os desfaz.
**Escrita dupla** (gravar e publicar) erra dos dois jeitos: antes do commit, espalha evento falso; depois, perde o evento se o processo cair no meio.
**Outbox**: o evento vai para uma tabela no mesmo commit do dado, e um relay publica depois, pelo menos uma vez.
```

```notes
5 = "O COMMIT pode falhar no fim, por deadlock, timeout ou constraint no flush."
6 = "Como o relay busca o pendente é assunto da Entrega garantida."
```

```python name=ideia.md
# Sem borracha para dois livros
O cartório recusou depois que o banco liberou o financiamento: o banco faz um lançamento novo, não apaga o antigo.
O `with session.begin():` do SQLAlchemy abre uma transação **ACID** (Atomicity, Consistency, Isolation, Durability, Atomicidade, Consistência, Isolamento, Durabilidade) numa conexão, com um banco só.
Chamada **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto), mensagem no Kafka e e-mail ficam fora: o rollback não os desfaz.
**Escrita dupla** (gravar e publicar) erra dos dois jeitos: antes do commit, espalha evento falso; depois, perde o evento se o processo cair no meio.
**Outbox**: o evento vai para uma tabela no mesmo commit do dado, e um relay publica depois, pelo menos uma vez.
```

```notes
5 = "O COMMIT pode falhar no fim, por deadlock, timeout ou constraint no flush."
6 = "Como o relay busca o pendente é assunto da Entrega garantida."
```

```go name=ideia.md
# Sem borracha para dois livros
O cartório recusou depois que o banco liberou o financiamento: o banco faz um lançamento novo, não apaga o antigo.
`db.BeginTx` abre uma transação **ACID** (Atomicity, Consistency, Isolation, Durability) numa conexão, presa ao `*sql.Tx` até o `Commit` ou o `Rollback`, com um banco só.
Chamada **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto), mensagem no Kafka e e-mail ficam fora: o rollback não os desfaz.
**Escrita dupla** (gravar e publicar) erra dos dois jeitos: antes do commit, espalha evento falso; depois, perde o evento se o processo cair no meio.
**Outbox**: o evento vai para uma tabela no mesmo commit do dado, e um relay publica depois, pelo menos uma vez.
```

```notes
5 = "O `Commit` pode falhar no fim, por conflito de serialização, conexão perdida ou constraint adiada: confira o erro."
6 = "Como o relay busca o pendente é assunto da Entrega garantida."
```

```php name=ideia.md
# Sem borracha para dois livros
O cartório recusou depois que o banco liberou o financiamento: o banco faz um lançamento novo, não apaga o antigo.
O `$pdo->beginTransaction()` abre uma transação **ACID** (Atomicity, Consistency, Isolation, Durability, Atomicidade, Consistência, Isolamento, Durabilidade) numa conexão, com um banco só.
Chamada **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto), mensagem no Kafka e e-mail ficam fora: o rollback não os desfaz.
**Escrita dupla** (gravar e publicar) erra dos dois jeitos: antes do commit, espalha evento falso; depois, perde o evento se o processo cair no meio.
**Outbox**: o evento vai para uma tabela no mesmo commit do dado, e um relay publica depois, pelo menos uma vez.
```

```notes
5 = "O `commit()` pode falhar no fim, por deadlock ou constraint adiada, e o PDO lança PDOException."
6 = "Como o relay busca o pendente é assunto da Entrega garantida."
```

```panel
kind = "table"
title = "Onde publicar o evento"
header = ["Momento", "Se der errado"]
rows = [
  ["antes do commit", "evento de um pedido que não existe"],
  ["depois do commit, direto", "some se o processo cair entre os dois"],
  ["`@TransactionalEventListener(AFTER_COMMIT)`", "idem"],
  ["outbox", "pode sair 2 vezes: o consumidor é idempotente"],
]
```

## incidente-email.log

{{quiz:c1-incident-1}}

## EscritaDupla.java

```java
import java.util.*;

public class EscritaDupla {
    static List<String> banco = new ArrayList<>();
    static List<String> outbox = new ArrayList<>();
    static List<String> broker = new ArrayList<>();

    // a transação: no fim, COMMIT ou ROLLBACK
    static void tx(boolean commitOk, Runnable r) {
        var b = new ArrayList<>(banco);
        var o = new ArrayList<>(outbox);
        r.run();
        if (!commitOk) { // constraint no flush
            banco = b;
            outbox = o;
        }
    }

    public static void main(String[] a) {
        // A: publica antes do commit
        tx(false, () -> {
            banco.add("Pedido 42");
            broker.add("PedidoFechado 42");
        });
        System.out.println("A broker: " + broker
            + " | banco: " + banco);

        broker.clear();
        // B: evento na outbox, mesma transação
        tx(false, () -> {
            banco.add("Pedido 42");
            outbox.add("PedidoFechado 42");
        });
        System.out.println("B outbox: " + outbox
            + " | banco: " + banco);

        // C: o commit passa; o relay publica depois
        tx(true, () -> {
            banco.add("Pedido 42");
            outbox.add("PedidoFechado 42");
        });
        broker.addAll(outbox); // relay
        outbox.clear();
        System.out.println("C broker: " + broker
            + " | banco: " + banco);
    }
}
```

```output
A broker: [PedidoFechado 42] | banco: []
B outbox: [] | banco: []
C broker: [PedidoFechado 42] | banco: [Pedido 42]
```

```notes
23 = "Publicado antes do commit: o mundo já ouviu, e o rollback não alcança o broker."
32 = "Mesmo commit: os dois ou nenhum."
```

```kotlin name=escrita_dupla.kt
data class Estado(
    val banco: List<String> = emptyList(),
    val outbox: List<String> = emptyList(),
)

var estado = Estado()
val broker = mutableListOf<String>()

// a transação: o estado novo só vale no COMMIT
fun tx(commitOk: Boolean, bloco: (Estado) -> Estado) {
    val novo = bloco(estado)
    if (commitOk) estado = novo // senão, ROLLBACK
}

fun main() {
    val pedido = "Pedido 42"
    val evento = "PedidoFechado 42"

    // A: publica antes do commit
    tx(commitOk = false) {
        broker += evento
        it.copy(banco = it.banco + pedido)
    }
    println("A broker: $broker | banco: ${estado.banco}")

    broker.clear()
    // B: evento na outbox, mesma transação
    tx(commitOk = false) {
        it.copy(
            banco = it.banco + pedido,
            outbox = it.outbox + evento,
        )
    }
    println("B outbox: ${estado.outbox}" +
        " | banco: ${estado.banco}")

    // C: o commit passa; o relay publica depois
    tx(commitOk = true) {
        it.copy(
            banco = it.banco + pedido,
            outbox = it.outbox + evento,
        )
    }
    broker += estado.outbox // relay
    estado = estado.copy(outbox = emptyList())
    println("C broker: $broker | banco: ${estado.banco}")
}
```

```output
A broker: [PedidoFechado 42] | banco: []
B outbox: [] | banco: []
C broker: [PedidoFechado 42] | banco: [Pedido 42]
```

```notes
21 = "Publicado antes do commit: o mundo já ouviu, e o rollback não alcança o broker."
31 = "Mesmo commit: os dois ou nenhum."
```

```python name=escrita_dupla.py
from collections.abc import Callable

banco: list[str] = []
outbox: list[str] = []
broker: list[str] = []


# a transação: no fim, COMMIT ou ROLLBACK
def tx(
    commit_ok: bool, trabalho: Callable[[], None]
) -> None:
    banco_antes, out_antes = banco[:], outbox[:]
    trabalho()
    if not commit_ok:  # constraint no flush
        banco[:] = banco_antes
        outbox[:] = out_antes


# A: publica antes do commit
def publica_antes() -> None:
    banco.append("Pedido 42")
    broker.append("PedidoFechado 42")


tx(False, publica_antes)
print(f"A broker: {broker} | banco: {banco}")

broker.clear()


# B: evento na outbox, mesma transação
def grava_outbox() -> None:
    banco.append("Pedido 42")
    outbox.append("PedidoFechado 42")


tx(False, grava_outbox)
print(f"B outbox: {outbox} | banco: {banco}")

# C: o commit passa; o relay publica depois
tx(True, grava_outbox)
broker.extend(outbox)  # relay
outbox.clear()
print(f"C broker: {broker} | banco: {banco}")
```

```output
A broker: ['PedidoFechado 42'] | banco: []
B outbox: [] | banco: []
C broker: ['PedidoFechado 42'] | banco: ['Pedido 42']
```

```notes
22 = "Publicado antes do commit: o mundo já ouviu, e o rollback não alcança o broker."
34 = "Mesmo commit: ou os dois, ou nenhum."
```


```go name=escrita_dupla.go
package main

import (
	"fmt"
	"slices"
)

var banco, outbox, broker []string

// a transação: no fim, COMMIT ou ROLLBACK
func tx(commitOK bool, fn func()) {
	b := slices.Clone(banco)
	o := slices.Clone(outbox)
	fn()
	if !commitOK { // o commit falhou
		banco = b
		outbox = o
	}
}

func main() {
	// A: publica antes do commit
	tx(false, func() {
		banco = append(banco, "Pedido 42")
		broker = append(broker, "PedidoFechado 42")
	})
	fmt.Println("A broker:", broker, "| banco:", banco)

	broker = nil
	// B: evento na outbox, mesma transação
	tx(false, func() {
		banco = append(banco, "Pedido 42")
		outbox = append(outbox, "PedidoFechado 42")
	})
	fmt.Println("B outbox:", outbox, "| banco:", banco)

	// C: o commit passa; o relay publica depois
	tx(true, func() {
		banco = append(banco, "Pedido 42")
		outbox = append(outbox, "PedidoFechado 42")
	})
	broker = append(broker, outbox...) // relay
	outbox = nil
	fmt.Println("C broker:", broker, "| banco:", banco)
}
```

```output
A broker: [PedidoFechado 42] | banco: []
B outbox: [] | banco: []
C broker: [PedidoFechado 42] | banco: [Pedido 42]
```

```notes
25 = "Publicou antes do commit: o mundo já soube, e o rollback não alcança o broker."
```

```typescript name=escrita-dupla.ts
type Banco = { pedidos: string[]; outbox: string[] };

let banco: Banco = { pedidos: [], outbox: [] };
const broker: string[] = [];

// a transação: no fim, COMMIT ou ROLLBACK
async function tx(commitOk: boolean,
    acao: () => Promise<void>) {
  const antes = structuredClone(banco);
  await acao();
  if (!commitOk) banco = antes; // constraint no COMMIT
}

const lista = (xs: string[]) => `[${xs.join(", ")}]`;
const mostrar = (rotulo: string, xs: string[]) =>
  console.log(`${rotulo}: ${lista(xs)}`
    + ` | banco: ${lista(banco.pedidos)}`);

// A: publica antes do commit
await tx(false, async () => {
  banco.pedidos.push("Pedido 42");
  broker.push("PedidoFechado 42");
});
mostrar("A broker", broker);

broker.length = 0;
// B: evento na outbox, mesma transação
await tx(false, async () => {
  banco.pedidos.push("Pedido 42");
  banco.outbox.push("PedidoFechado 42");
});
mostrar("B outbox", banco.outbox);

// C: o commit passa; o relay publica depois
await tx(true, async () => {
  banco.pedidos.push("Pedido 42");
  banco.outbox.push("PedidoFechado 42");
});
broker.push(...banco.outbox); // relay
banco.outbox = [];
mostrar("C broker", broker);
```

```output
A broker: [PedidoFechado 42] | banco: []
B outbox: [] | banco: []
C broker: [PedidoFechado 42] | banco: [Pedido 42]
```

```notes
22 = "Publicado antes do commit: o mundo já ouviu, e o rollback não alcança o broker."
30 = "Mesmo commit: os dois ou nenhum."
```

```php name=escrita_dupla.php
<?php

declare(strict_types=1);

final class Banco
{
    /** @var list<string> */
    public array $pedidos = [];
    /** @var list<string> */
    public array $outbox = [];
}

final class Broker
{
    /** @var list<string> */
    public array $enviados = [];
}

// a transação: no fim, COMMIT ou ROLLBACK
function tx(Banco $db, bool $commitOk, Closure $work): void
{
    $antes = clone $db; // o clone copia os arrays
    $work();
    if (!$commitOk) { // constraint no COMMIT
        $db->pedidos = $antes->pedidos;
        $db->outbox = $antes->outbox;
    }
}

/** @param list<string> $itens */
function mostra(array $itens): string
{
    return '[' . implode(', ', $itens) . ']';
}

$db = new Banco();
$broker = new Broker();

// A: publica antes do commit
tx($db, false, function () use ($db, $broker): void {
    $db->pedidos[] = 'Pedido 42';
    $broker->enviados[] = 'PedidoFechado 42';
});
echo 'A broker: ', mostra($broker->enviados),
    ' | banco: ', mostra($db->pedidos), PHP_EOL;

$broker->enviados = [];
// B: evento na outbox, mesma transação
$fechar = function () use ($db): void {
    $db->pedidos[] = 'Pedido 42';
    $db->outbox[] = 'PedidoFechado 42';
};
tx($db, false, $fechar);
echo 'B outbox: ', mostra($db->outbox),
    ' | banco: ', mostra($db->pedidos), PHP_EOL;

// C: o commit passa; o relay publica depois
tx($db, true, $fechar);
$broker->enviados = $db->outbox; // relay
$db->outbox = [];
echo 'C broker: ', mostra($broker->enviados),
    ' | banco: ', mostra($db->pedidos), PHP_EOL;
```

```output
A broker: [PedidoFechado 42] | banco: []
B outbox: [] | banco: []
C broker: [PedidoFechado 42] | banco: [Pedido 42]
```

```notes
42 = "Publicado antes do commit: o mundo já ouviu, e o rollback não alcança o broker."
58 = "Mesmo commit: os dois ou nenhum."
```

# 2PC: atômico, mas trava

- No 2PC, o coordenador pede prepare. Quem vota SIM grava, segura os locks e não decide mais sozinho.
- O coordenador grava a decisão no log antes de enviá-la. Se cai entre as fases, os participantes ficam em dúvida, com os locks presos.
- Entre microsserviços quase não se usa: todos precisam falar XA, e Kafka e APIs REST não falam; e todos ficam presos ao coordenador.

## ideia.md

```md
# Todos dizem sim, depois alguém decide
Num casamento, o juiz desmaia entre o último "sim" e a declaração: ninguém sabe se casou.
**2PC** (two-phase commit, confirmação em duas fases). Fase 1: o coordenador pede **prepare**. Quem vota SIM grava, segura os locks e não decide mais sozinho.
Fase 2: o coordenador grava a decisão no log e só então a envia. Se ele cai no meio, o participante fica **em dúvida**.
Todos precisam falar **XA** (eXtended Architecture, Arquitetura Estendida). Kafka e as **APIs** (Application Programming Interface, Interface de Programação de Aplicações) **REST** (Representational State Transfer, Transferência de Estado Representacional) não falam.
Em Java, o XA vem pela **JTA** (Jakarta Transactions API, API de Transações Jakarta). E a disponibilidade de todos fica amarrada à do coordenador.
```

```python name=ideia.md
# Todos dizem sim, depois alguém decide
Num casamento, o juiz desmaia entre o último "sim" e a declaração: ninguém sabe se casou.
**2PC** (two-phase commit, confirmação em duas fases). Fase 1: o coordenador pede **prepare**. Quem vota SIM grava, segura os locks e não decide mais sozinho.
Fase 2: o coordenador grava a decisão no log e só então a envia. Se ele cai no meio, o participante fica **em dúvida**.
Todos precisam falar **XA** (eXtended Architecture, Arquitetura Estendida). Kafka e as **APIs** (Application Programming Interface, Interface de Programação de Aplicações) **REST** (Representational State Transfer, Transferência de Estado Representacional) não falam.
Em Python, alguns drivers expõem `tpc_prepare` e `tpc_commit` (DB-API); o coordenador e o log dele ficam por sua conta. E a disponibilidade de todos fica amarrada à do coordenador.
```

```go name=ideia.md
# Todos dizem sim, depois alguém decide
Num casamento, o juiz desmaia entre o último "sim" e a declaração: ninguém sabe se casou.
**2PC** (two-phase commit, confirmação em duas fases). Fase 1: o coordenador pede **prepare**. Quem vota SIM grava, segura os locks e não decide mais sozinho.
Fase 2: o coordenador grava a decisão no log e só então a envia. Se ele cai no meio, o participante fica **em dúvida**.
Todos precisam falar **XA** (eXtended Architecture, Arquitetura Estendida). Kafka e as **APIs** (Application Programming Interface, Interface de Programação de Aplicações) **REST** (Representational State Transfer, Transferência de Estado Representacional) não falam.
Em Go, o `database/sql` não tem API de XA nem de duas fases: o `PREPARE TRANSACTION` vai por sua conta. E a disponibilidade de todos fica presa à do coordenador.
```

```php name=ideia.md
# Todos dizem sim, depois alguém decide
Num casamento, o juiz desmaia entre o último "sim" e a declaração: ninguém sabe se casou.
**2PC** (two-phase commit, confirmação em duas fases). Fase 1: o coordenador pede **prepare**. Quem vota SIM grava, segura os locks e não decide mais sozinho.
Fase 2: o coordenador grava a decisão no log e só então a envia. Se ele cai no meio, o participante fica **em dúvida**.
Todos precisam falar **XA** (eXtended Architecture, Arquitetura Estendida). Kafka e as **APIs** (Application Programming Interface, Interface de Programação de Aplicações) **REST** (Representational State Transfer, Transferência de Estado Representacional) não falam.
Em PHP, o `PDO` não tem API de duas fases (o `prepare()` dele é de statements): você mesmo envia `PREPARE TRANSACTION`. E a disponibilidade de todos fica amarrada à do coordenador.
```

```panel
kind = "flow"
title = "Tudo certo, e mesmo assim trava"
steps = [
  "coordenador: PREPARE",
  "estoque: SIM",
  "pagamentos: SIM",
  "log: COMMIT",
  "fase 2: COMMIT",
]
```

## DoisPCBloqueado.java

```java
import java.util.*;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.locks.ReentrantLock;

public class DoisPCBloqueado {
    static class Participante {
        final String nome;
        final ReentrantLock lockDaLinha =
            new ReentrantLock();
        String estado = "ATIVO";
        Participante(String n) { nome = n; }

        boolean preparar() { // fase 1
            lockDaLinha.lock();
            estado = "PREPARADO";
            diz(nome + ": PREPARADO, vota SIM"
                + " e segura o lock da linha");
            return true;
        }

        void decidir(boolean commit) { // fase 2
            estado = commit ? "CONFIRMADO" : "DESFEITO";
            lockDaLinha.unlock();
            diz(nome + ": " + estado + ", lock liberado");
        }
    }

    static void diz(String s) {
        System.out.println("  " + s);
    }

    // outra transação quer a mesma linha
    static void outraTenta(Participante p)
            throws InterruptedException {
        var t = new Thread(() -> {
            boolean pegou = false;
            try {
                pegou = p.lockDaLinha.tryLock(
                    300, TimeUnit.MILLISECONDS);
            } catch (InterruptedException e) {}
            diz("outra transação em " + p.nome + ": "
                + (pegou ? "conseguiu o lock"
                : "esperou 300 ms e desistiu (linha"
                + " travada, estado " + p.estado + ")"));
            if (pegou) p.lockDaLinha.unlock();
        });
        t.start();
        t.join();
    }

    public static void main(String[] a)
            throws InterruptedException {
        var estoque = new Participante("estoque-db");
        var pagto = new Participante("pagamentos-db");
        List<String> logDuravel = new ArrayList<>();
        System.out.println("Fase 1 (prepare):");
        boolean sim = estoque.preparar()
            & pagto.preparar();
        logDuravel.add(sim ? "COMMIT" : "ABORT");
        diz("coordenador grava a decisão no log: "
            + logDuravel);
        System.out.println(
            "Coordenador CAI antes de mandar a fase 2.");
        outraTenta(estoque);
        outraTenta(pagto);
        diz("os participantes não podem desfazer "
            + "sozinhos: o coordenador pode ter "
            + "decidido COMMIT");
        String d = logDuravel.get(0);
        System.out.println("Coordenador volta, lê o "
            + "log e termina a fase 2: " + d);
        estoque.decidir(d.equals("COMMIT"));
        pagto.decidir(d.equals("COMMIT"));
        outraTenta(estoque);
    }
}
```

```output
Fase 1 (prepare):
  estoque-db: PREPARADO, vota SIM e segura o lock da linha
  pagamentos-db: PREPARADO, vota SIM e segura o lock da linha
  coordenador grava a decisão no log: [COMMIT]
Coordenador CAI antes de mandar a fase 2.
  outra transação em estoque-db: esperou 300 ms e desistiu (linha travada, estado PREPARADO)
  outra transação em pagamentos-db: esperou 300 ms e desistiu (linha travada, estado PREPARADO)
  os participantes não podem desfazer sozinhos: o coordenador pode ter decidido COMMIT
Coordenador volta, lê o log e termina a fase 2: COMMIT
  estoque-db: CONFIRMADO, lock liberado
  pagamentos-db: CONFIRMADO, lock liberado
  outra transação em estoque-db: conseguiu o lock
```

```notes
14 = "É o lock de linha do banco, preso até a fase 2."
38 = "Outro pedido da mesma camiseta desiste. Na vida real é timeout para o cliente."
59 = "Gravada antes de enviar: ao voltar, o coordenador relê e termina."
```

```kotlin name=dois_pc_bloqueado.kt
import java.util.concurrent.TimeUnit.MILLISECONDS
import java.util.concurrent.locks.ReentrantLock
import kotlin.concurrent.thread

enum class Estado { ATIVO, PREPARADO, CONFIRMADO, DESFEITO }

class Participante(val nome: String) {
    val lockDaLinha = ReentrantLock()
    var estado = Estado.ATIVO
        private set

    fun preparar(): Boolean { // fase 1
        lockDaLinha.lock()
        estado = Estado.PREPARADO
        diz("$nome: $estado, vota SIM" +
            " e segura o lock da linha")
        return true
    }

    fun decidir(commit: Boolean) { // fase 2
        estado = if (commit) Estado.CONFIRMADO
            else Estado.DESFEITO
        lockDaLinha.unlock()
        diz("$nome: $estado, lock liberado")
    }
}

fun diz(s: String) = println("  $s")

// outra transação quer a mesma linha
fun outraTenta(p: Participante) {
    thread {
        val lock = p.lockDaLinha
        val pegou = lock.tryLock(300, MILLISECONDS)
        val fim = if (pegou) "conseguiu o lock"
            else "esperou 300 ms e desistiu" +
                " (linha travada, estado ${p.estado})"
        diz("outra transação em ${p.nome}: $fim")
        if (pegou) lock.unlock()
    }.join()
}

fun main() {
    val estoque = Participante("estoque-db")
    val pagto = Participante("pagamentos-db")
    val participantes = listOf(estoque, pagto)
    val logDuravel = mutableListOf<String>()
    println("Fase 1 (prepare):")
    val votos = participantes.map { it.preparar() }
    logDuravel +=
        if (votos.all { it }) "COMMIT" else "ABORT"
    diz("coordenador grava a decisão no log: " +
        "$logDuravel")
    println("Coordenador CAI antes de mandar a fase 2.")
    participantes.forEach(::outraTenta)
    diz("os participantes não podem desfazer " +
        "sozinhos: o coordenador pode ter " +
        "decidido COMMIT")
    val d = logDuravel.first()
    println("Coordenador volta, lê o " +
        "log e termina a fase 2: $d")
    participantes.forEach { it.decidir(d == "COMMIT") }
    outraTenta(estoque)
}
```

```output
Fase 1 (prepare):
  estoque-db: PREPARADO, vota SIM e segura o lock da linha
  pagamentos-db: PREPARADO, vota SIM e segura o lock da linha
  coordenador grava a decisão no log: [COMMIT]
Coordenador CAI antes de mandar a fase 2.
  outra transação em estoque-db: esperou 300 ms e desistiu (linha travada, estado PREPARADO)
  outra transação em pagamentos-db: esperou 300 ms e desistiu (linha travada, estado PREPARADO)
  os participantes não podem desfazer sozinhos: o coordenador pode ter decidido COMMIT
Coordenador volta, lê o log e termina a fase 2: COMMIT
  estoque-db: CONFIRMADO, lock liberado
  pagamentos-db: CONFIRMADO, lock liberado
  outra transação em estoque-db: conseguiu o lock
```

```notes
8 = "É o lock de linha do banco, preso até a fase 2."
34 = "Outro pedido da mesma camiseta desiste. Na vida real é timeout para o cliente."
50 = "Gravada antes de enviar: ao voltar, o coordenador relê e termina."
```

```python name=dois_pc_bloqueado.py
import threading


class Participante:
    def __init__(self, nome: str) -> None:
        self.nome = nome
        self.trava_linha = threading.Lock()
        self.estado = "ATIVO"

    def prepare(self) -> bool:  # fase 1
        self.trava_linha.acquire()
        self.estado = "PREPARED"
        diga(
            f"{self.nome}: PREPARED, vota SIM"
            " e segura o lock da linha"
        )
        return True

    def decidir(self, commit: bool) -> None:  # fase 2
        self.estado = (
            "COMMITTED" if commit else "ROLLED_BACK"
        )
        self.trava_linha.release()
        diga(f"{self.nome}: {self.estado}, lock liberado")


def diga(s: str) -> None:
    print("  " + s)


# outra transação quer a mesma linha
def outra_tenta(p: Participante) -> None:
    def tentativa() -> None:
        pegou = p.trava_linha.acquire(timeout=0.3)
        diga(
            f"outra transação em {p.nome}: "
            + (
                "pegou o lock"
                if pegou
                else "esperou 300 ms e desistiu (linha"
                f" travada, estado {p.estado})"
            )
        )
        if pegou:
            p.trava_linha.release()

    t = threading.Thread(target=tentativa)
    t.start()
    t.join()


estoque = Participante("estoque-db")
pagamentos = Participante("pagamentos-db")
log_duravel: list[str] = []
print("Fase 1 (prepare):")
sim = all([estoque.prepare(), pagamentos.prepare()])
log_duravel.append("COMMIT" if sim else "ABORT")
diga(
    f"coordenador grava a decisão no log: {log_duravel}"
)
print("Coordenador MORRE antes de enviar a fase 2.")
outra_tenta(estoque)
outra_tenta(pagamentos)
diga(
    "participantes não podem dar rollback sozinhos: "
    "o coordenador pode ter decidido COMMIT"
)
d = log_duravel[0]
print(
    "Coordenador volta, lê o log e termina a fase 2: "
    + d
)
estoque.decidir(d == "COMMIT")
pagamentos.decidir(d == "COMMIT")
outra_tenta(estoque)
```

```output
Fase 1 (prepare):
  estoque-db: PREPARED, vota SIM e segura o lock da linha
  pagamentos-db: PREPARED, vota SIM e segura o lock da linha
  coordenador grava a decisão no log: ['COMMIT']
Coordenador MORRE antes de enviar a fase 2.
  outra transação em estoque-db: esperou 300 ms e desistiu (linha travada, estado PREPARED)
  outra transação em pagamentos-db: esperou 300 ms e desistiu (linha travada, estado PREPARED)
  participantes não podem dar rollback sozinhos: o coordenador pode ter decidido COMMIT
Coordenador volta, lê o log e termina a fase 2: COMMIT
  estoque-db: COMMITTED, lock liberado
  pagamentos-db: COMMITTED, lock liberado
  outra transação em estoque-db: pegou o lock
```

```notes
11 = "É o lock de linha do banco, preso até a fase 2."
34 = "Outra transação na mesma linha desiste. Na vida real é timeout para o cliente."
57 = "Gravada antes de enviar: ao voltar, o coordenador relê e termina."
```

```go name=dois_pc_bloqueado.go
package main

import (
	"fmt"
	"time"
)

type participante struct {
	nome        string
	lockDaLinha chan struct{} // cabe um dono só
	estado      string
}

func novoParticipante(nome string) *participante {
	return &participante{nome, make(chan struct{}, 1), "ATIVO"}
}

func (p *participante) preparar() bool { // fase 1
	p.lockDaLinha <- struct{}{}
	p.estado = "PREPARADO"
	diz(p.nome + ": PREPARADO, vota SIM e segura o lock da linha")
	return true
}

func (p *participante) decidir(commit bool) { // fase 2
	p.estado = "DESFEITO"
	if commit {
		p.estado = "CONFIRMADO"
	}
	<-p.lockDaLinha
	diz(p.nome + ": " + p.estado + ", lock liberado")
}

func diz(s string) { fmt.Println("  " + s) }

// outra transação quer a mesma linha
func outraTenta(p *participante) {
	select {
	case p.lockDaLinha <- struct{}{}:
		diz("outra transação em " + p.nome + ": conseguiu o lock")
		<-p.lockDaLinha
	case <-time.After(300 * time.Millisecond):
		diz("outra transação em " + p.nome + ": esperou 300 ms" +
			" e desistiu (linha travada, estado " + p.estado + ")")
	}
}

func main() {
	estoque := novoParticipante("estoque-db")
	pagto := novoParticipante("pagamentos-db")
	var logDuravel []string
	fmt.Println("Fase 1 (prepare):")
	simEstoque := estoque.preparar()
	simPagto := pagto.preparar()
	decisao := "ABORT"
	if simEstoque && simPagto {
		decisao = "COMMIT"
	}
	logDuravel = append(logDuravel, decisao)
	diz(fmt.Sprint("coordenador grava a decisão no log: ",
		logDuravel))
	fmt.Println("Coordenador CAI antes de mandar a fase 2.")
	outraTenta(estoque)
	outraTenta(pagto)
	diz("os participantes não podem desfazer sozinhos:" +
		" o coordenador pode ter decidido COMMIT")
	d := logDuravel[0]
	fmt.Println("Coordenador volta, lê o log" +
		" e termina a fase 2: " + d)
	estoque.decidir(d == "COMMIT")
	pagto.decidir(d == "COMMIT")
	outraTenta(estoque)
}
```

```output
Fase 1 (prepare):
  estoque-db: PREPARADO, vota SIM e segura o lock da linha
  pagamentos-db: PREPARADO, vota SIM e segura o lock da linha
  coordenador grava a decisão no log: [COMMIT]
Coordenador CAI antes de mandar a fase 2.
  outra transação em estoque-db: esperou 300 ms e desistiu (linha travada, estado PREPARADO)
  outra transação em pagamentos-db: esperou 300 ms e desistiu (linha travada, estado PREPARADO)
  os participantes não podem desfazer sozinhos: o coordenador pode ter decidido COMMIT
Coordenador volta, lê o log e termina a fase 2: COMMIT
  estoque-db: CONFIRMADO, lock liberado
  pagamentos-db: CONFIRMADO, lock liberado
  outra transação em estoque-db: conseguiu o lock
```

```notes
10 = "Faz o papel do lock de linha do banco, segurado até a fase 2."
42 = "Outro pedido da mesma camiseta desiste. Na vida real, é timeout para o cliente."
59 = "Gravado antes de enviar: ao voltar, o coordenador relê e termina."
```

```typescript name=dois-pc-bloqueado.ts
import { setTimeout as sleep } from "node:timers/promises";

// trava de linha: quem a segura faz os outros esperarem
class TravaDeLinha {
  #fim: Promise<void> = Promise.resolve();

  async pegar(ms: number): Promise<(() => void) | null> {
    const anterior = this.#fim;
    const { promise, resolve } =
      Promise.withResolvers<void>();
    this.#fim = anterior.then(() => promise);
    const pegou = await Promise.race([
      anterior.then(() => true),
      sleep(ms, false),
    ]);
    if (pegou) return resolve;
    resolve(); // desistiu: sai da fila
    return null;
  }
}

class Participante {
  readonly nome: string;
  readonly trava = new TravaDeLinha();
  estado = "ATIVO";
  #soltar: (() => void) | null = null;

  constructor(nome: string) { this.nome = nome; }

  async preparar(): Promise<boolean> { // fase 1
    this.#soltar = await this.trava.pegar(300);
    this.estado = "PREPARADO";
    dizer(`${this.nome}: PREPARADO, vota SIM`
      + " e segura o lock da linha");
    return true;
  }

  decidir(commit: boolean) { // fase 2
    this.estado = commit ? "CONFIRMADO" : "DESFEITO";
    this.#soltar?.();
    dizer(`${this.nome}: ${this.estado}, lock liberado`);
  }
}

const dizer = (s: string) => console.log("  " + s);

// outra transação quer a mesma linha
async function outraTenta(p: Participante) {
  const soltar = await p.trava.pegar(300);
  dizer(`outra transação em ${p.nome}: ` + (soltar
    ? "conseguiu o lock"
    : "esperou 300 ms e desistiu (linha"
      + ` travada, estado ${p.estado})`));
  soltar?.();
}

const estoque = new Participante("estoque-db");
const pagamentos = new Participante("pagamentos-db");
const logDuravel: string[] = [];
console.log("Fase 1 (prepare):");
const votos = [await estoque.preparar(),
  await pagamentos.preparar()];
logDuravel.push(votos.every(Boolean) ? "COMMIT" : "ABORT");
dizer("coordenador grava a decisão no log: "
  + `[${logDuravel}]`);
console.log("Coordenador CAI antes de mandar a fase 2.");
await outraTenta(estoque);
await outraTenta(pagamentos);
dizer("os participantes não podem desfazer "
  + "sozinhos: o coordenador pode ter decidido COMMIT");
const d = logDuravel[0];
console.log("Coordenador volta, lê o log e termina "
  + `a fase 2: ${d}`);
estoque.decidir(d === "COMMIT");
pagamentos.decidir(d === "COMMIT");
await outraTenta(estoque);
```

```output
Fase 1 (prepare):
  estoque-db: PREPARADO, vota SIM e segura o lock da linha
  pagamentos-db: PREPARADO, vota SIM e segura o lock da linha
  coordenador grava a decisão no log: [COMMIT]
Coordenador CAI antes de mandar a fase 2.
  outra transação em estoque-db: esperou 300 ms e desistiu (linha travada, estado PREPARADO)
  outra transação em pagamentos-db: esperou 300 ms e desistiu (linha travada, estado PREPARADO)
  os participantes não podem desfazer sozinhos: o coordenador pode ter decidido COMMIT
Coordenador volta, lê o log e termina a fase 2: COMMIT
  estoque-db: CONFIRMADO, lock liberado
  pagamentos-db: CONFIRMADO, lock liberado
  outra transação em estoque-db: conseguiu o lock
```

```notes
31 = "Faz o papel do lock de linha do banco, preso até a fase 2."
63 = "Gravada antes de enviar: ao voltar, o coordenador relê e termina."
67 = "Outro pedido da mesma camiseta desiste. Na vida real é timeout para o cliente."
```

```php name=dois_pc_bloqueado.php
<?php

declare(strict_types=1);

enum Estado
{
    case ATIVO;
    case PREPARADO;
    case CONFIRMADO;
    case ABORTADO;
}

// faz o papel do lock de linha: flock() num arquivo
final class LockDeLinha
{
    private string $arquivo;

    public function __construct()
    {
        $this->arquivo = (string) tempnam(sys_get_temp_dir(), 'row');
    }

    /** @return resource|null o handle que segura o lock */
    public function tentarLock(int $ms)
    {
        $handle = fopen($this->arquivo, 'r')
            ?: throw new RuntimeException('não abriu');
        $prazo = hrtime(true) + $ms * 1_000_000;
        do {
            if (flock($handle, LOCK_EX | LOCK_NB)) {
                return $handle;
            }
            usleep(10_000);
        } while (hrtime(true) < $prazo);
        fclose($handle);
        return null;
    }
}

final class Participante
{
    public readonly LockDeLinha $lockDaLinha;
    private Estado $estado = Estado::ATIVO;
    /** @var resource|null */
    private $preso = null;

    public function __construct(public readonly string $nome)
    {
        $this->lockDaLinha = new LockDeLinha();
    }

    public function estado(): string
    {
        return $this->estado->name;
    }

    public function preparar(): bool // fase 1
    {
        $this->preso = $this->lockDaLinha->tentarLock(300);
        $this->estado = Estado::PREPARADO;
        diz("{$this->nome}: PREPARADO, vota SIM"
            . ' e segura o lock da linha');
        return true;
    }

    public function decidir(bool $commit): void // fase 2
    {
        $this->estado = $commit ? Estado::CONFIRMADO : Estado::ABORTADO;
        if ($this->preso !== null) {
            fclose($this->preso); // fechar libera o lock
            $this->preso = null;
        }
        diz("{$this->nome}: {$this->estado()}, lock liberado");
    }
}

function diz(string $linha): void
{
    echo '  ', $linha, PHP_EOL;
}

// outra transação quer a mesma linha
function outraTenta(Participante $p): void
{
    $handle = $p->lockDaLinha->tentarLock(300);
    diz("outra transação em {$p->nome}: " . ($handle !== null
        ? 'conseguiu o lock'
        : 'esperou 300 ms e desistiu (linha'
            . " travada, estado {$p->estado()})"));
    if ($handle !== null) {
        fclose($handle);
    }
}

$estoque = new Participante('estoque-db');
$pagto = new Participante('pagamentos-db');
$logDuravel = [];
echo 'Fase 1 (prepare):', PHP_EOL;
$votos = [$estoque->preparar(), $pagto->preparar()];
$logDuravel[] = in_array(false, $votos, true) ? 'ABORT' : 'COMMIT';
diz('coordenador grava a decisão no log: ['
    . implode(', ', $logDuravel) . ']');
echo 'Coordenador CAI antes de mandar a fase 2.', PHP_EOL;
outraTenta($estoque);
outraTenta($pagto);
diz("os participantes não podem desfazer sozinhos: "
    . 'o coordenador pode ter decidido COMMIT');
$d = $logDuravel[0];
echo 'Coordenador volta, lê o log'
    . " e termina a fase 2: $d", PHP_EOL;
$estoque->decidir($d === 'COMMIT');
$pagto->decidir($d === 'COMMIT');
outraTenta($estoque);
```

```output
Fase 1 (prepare):
  estoque-db: PREPARADO, vota SIM e segura o lock da linha
  pagamentos-db: PREPARADO, vota SIM e segura o lock da linha
  coordenador grava a decisão no log: [COMMIT]
Coordenador CAI antes de mandar a fase 2.
  outra transação em estoque-db: esperou 300 ms e desistiu (linha travada, estado PREPARADO)
  outra transação em pagamentos-db: esperou 300 ms e desistiu (linha travada, estado PREPARADO)
  os participantes não podem desfazer sozinhos: o coordenador pode ter decidido COMMIT
Coordenador volta, lê o log e termina a fase 2: COMMIT
  estoque-db: CONFIRMADO, lock liberado
  pagamentos-db: CONFIRMADO, lock liberado
  outra transação em estoque-db: conseguiu o lock
```

```notes
59 = "Faz o papel do lock de linha do banco, preso até a fase 2."
86 = "Outro pedido da mesma camiseta desiste. Na vida real é timeout para o cliente."
100 = "Gravada antes de enviar: ao voltar, o coordenador relê e termina."
```

```panel
kind = "list"
title = "No PostgreSQL"
items = [
  "`PREPARE TRANSACTION` sobrevive ao fim da sessão, com o lock.",
  "`pg_prepared_xacts` lista as transações presas.",
  "`max_prepared_transactions = 0` se você não tem gerenciador de transações.",
]
```

# Saga: desfazer andando para trás

- Saga é uma sequência de transações locais, uma por serviço. Cada uma tem uma compensação: uma ação de negócio nova, não um rollback.
- Se um passo falha, as compensações rodam do último passo feito para o primeiro.
- Não há isolamento: estados como PENDENTE avisam que o dado ainda pode voltar, e o sistema fica consistente no fim.
- O que pode falhar por regra vem antes; o irreversível, como e-mail e nota fiscal, fica depois do ponto sem volta.

## ideia.md

```md
# Desfazer andando para trás
Saga: cada passo confirma no seu banco e tem uma compensação.
Compensar é fato novo: o estorno fica no histórico, ao lado da cobrança.
Como numa viagem: o carro falhou? Cancela passagem e hotel.
Compensa do último passo feito para o primeiro.
O que não tem volta (e-mail, nota fiscal) fica para o fim.
Enquanto roda, o pedido fica PENDENTE: ninguém trata como definitivo. No fim, fica consistente: **consistência eventual**.
```

```notes
6 = "O ponto sem volta é a transação pivô. Os passos depois dele são repetidos até dar certo."
7 = "Chama-se semantic lock."
```

```panel
kind = "flow"
title = "O pedido quando a entrega falha"
steps = [
  "PENDENTE",
  "reserva",
  "cobra",
  "entrega falha",
  "estorna",
  "libera",
  "CANCELADO",
]
```

## Saga.java

```java
import java.util.*;

public class Saga {
    record Etapa(String faz, String desfaz) {}

    public static void main(String[] args) {
        var etapas = List.of(
            new Etapa("cria pedido PENDENTE",
                "cancela o pedido"),
            new Etapa("reserva 2 unidades",
                "libera a reserva"),
            new Etapa("cobra R$ 180,00",
                "estorna R$ 180,00"),
            new Etapa("agenda a entrega",
                "cancela a coleta"));
        Deque<Etapa> feitas = new ArrayDeque<>();
        boolean falhou = false;
        for (Etapa e : etapas) {
            if (e.faz().startsWith("agenda")) {
                System.out.println("FALHOU: "
                    + "endereço sem transportadora");
                falhou = true;
                break;
            }
            System.out.println("ok: " + e.faz());
            feitas.push(e); // a última fica no topo
        }
        // da última feita para a primeira
        while (falhou && !feitas.isEmpty())
            System.out.println("desfaz: "
                + feitas.pop().desfaz());
    }
}
```

```output
ok: cria pedido PENDENTE
ok: reserva 2 unidades
ok: cobra R$ 180,00
FALHOU: endereço sem transportadora
desfaz: estorna R$ 180,00
desfaz: libera a reserva
desfaz: cancela o pedido
```

```notes
26 = "Pilha: a última feita fica no topo, e o pop devolve na ordem inversa."
```

```kotlin name=saga.kt
data class Etapa(val faz: String, val desfaz: String)

fun main() {
    val etapas = listOf(
        Etapa("cria pedido PENDENTE", "cancela o pedido"),
        Etapa("reserva 2 unidades", "libera a reserva"),
        Etapa("cobra R$ 180,00", "estorna R$ 180,00"),
        Etapa("agenda a entrega", "cancela a coleta"),
    )
    val feitas = ArrayDeque<Etapa>()
    var falhou = false
    for (etapa in etapas) {
        if (etapa.faz.startsWith("agenda")) {
            println("FALHOU: endereço sem transportadora")
            falhou = true
            break
        }
        println("ok: ${etapa.faz}")
        feitas.addLast(etapa)
    }
    // da última feita para a primeira
    if (falhou) feitas.asReversed().forEach {
        println("desfaz: ${it.desfaz}")
    }
}
```

```output
ok: cria pedido PENDENTE
ok: reserva 2 unidades
ok: cobra R$ 180,00
FALHOU: endereço sem transportadora
desfaz: estorna R$ 180,00
desfaz: libera a reserva
desfaz: cancela o pedido
```

```notes
22 = "Do fim para o começo: desfaz primeiro a etapa mais recente."
```

```python name=saga.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Passo:
    faz: str
    desfaz: str


passos = [
    Passo("criar pedido PENDENTE", "cancelar o pedido"),
    Passo("reservar 2 unidades", "liberar a reserva"),
    Passo("cobrar R$ 180,00", "estornar R$ 180,00"),
    Passo("agendar a entrega", "cancelar a coleta"),
]
feitos: list[Passo] = []
falhou = False
for s in passos:
    if s.faz.startswith("agendar"):
        print("FALHOU: endereço sem transportadora")
        falhou = True
        break
    print("ok: " + s.faz)
    feitos.append(s)  # o último fica no fim
# do último feito até o primeiro
while falhou and feitos:
    print("desfaz: " + feitos.pop().desfaz)
```

```output
ok: criar pedido PENDENTE
ok: reservar 2 unidades
ok: cobrar R$ 180,00
FALHOU: endereço sem transportadora
desfaz: estornar R$ 180,00
desfaz: liberar a reserva
desfaz: cancelar o pedido
```

```notes
24 = "Uma lista usada como pilha: o `pop()` tira primeiro o último feito, e o desfazer anda em ordem inversa."
```


```go name=saga.go
package main

import (
	"fmt"
	"slices"
	"strings"
)

type etapa struct{ faz, desfaz string }

func main() {
	etapas := []etapa{
		{"cria pedido PENDENTE", "cancela o pedido"},
		{"reserva 2 unidades", "libera a reserva"},
		{"cobra R$ 180,00", "estorna R$ 180,00"},
		{"agenda a entrega", "cancela a coleta"},
	}
	var feitas []etapa
	falhou := false
	for _, e := range etapas {
		if strings.HasPrefix(e.faz, "agenda") {
			fmt.Println("FALHOU: endereço sem transportadora")
			falhou = true
			break
		}
		fmt.Println("ok:", e.faz)
		feitas = append(feitas, e)
	}
	if !falhou {
		return
	}
	// da última feita para a primeira
	for _, e := range slices.Backward(feitas) {
		fmt.Println("desfaz:", e.desfaz)
	}
}
```

```output
ok: cria pedido PENDENTE
ok: reserva 2 unidades
ok: cobra R$ 180,00
FALHOU: endereço sem transportadora
desfaz: estorna R$ 180,00
desfaz: libera a reserva
desfaz: cancela o pedido
```

```notes
33 = "Percorre o slice do fim para o começo: a última etapa feita é a primeira desfeita."
```

```typescript name=saga.ts
type Passo = { faz: string; desfaz: string };

const passos: Passo[] = [
  { faz: "cria pedido PENDENTE",
    desfaz: "cancela o pedido" },
  { faz: "reserva 2 unidades",
    desfaz: "libera a reserva" },
  { faz: "cobra R$ 180,00",
    desfaz: "estorna R$ 180,00" },
  { faz: "agenda a entrega",
    desfaz: "cancela a coleta" },
];

const feitos: Passo[] = [];
let falhou = false;
for (const passo of passos) {
  if (passo.faz.startsWith("agenda")) {
    console.log("FALHOU: endereço sem transportadora");
    falhou = true;
    break;
  }
  console.log(`ok: ${passo.faz}`);
  feitos.push(passo); // o último fica no topo
}
// do último feito de volta ao primeiro
while (falhou && feitos.length > 0)
  console.log(`desfaz: ${feitos.pop()!.desfaz}`);
```

```output
ok: cria pedido PENDENTE
ok: reserva 2 unidades
ok: cobra R$ 180,00
FALHOU: endereço sem transportadora
desfaz: estorna R$ 180,00
desfaz: libera a reserva
desfaz: cancela o pedido
```

```notes
27 = "Pilha: a última feita fica no topo, e o pop devolve na ordem inversa."
```

```php name=saga.php
<?php

declare(strict_types=1);

final readonly class Etapa
{
    public function __construct(
        public string $faz,
        public string $desfaz,
    ) {}
}

$etapas = [
    new Etapa('cria pedido PENDENTE', 'cancela o pedido'),
    new Etapa('reserva 2 unidades', 'libera a reserva'),
    new Etapa('cobra R$ 180,00', 'estorna R$ 180,00'),
    new Etapa('agenda a entrega', 'cancela a coleta'),
];

$feitas = [];
$falhou = false;
foreach ($etapas as $etapa) {
    if (str_starts_with($etapa->faz, 'agenda')) {
        echo 'FALHOU: endereço sem transportadora', PHP_EOL;
        $falhou = true;
        break;
    }
    echo 'ok: ', $etapa->faz, PHP_EOL;
    $feitas[] = $etapa; // a última fica no fim
}
// da última feita para a primeira
while ($falhou && $feitas !== []) {
    echo 'desfaz: ', array_pop($feitas)->desfaz, PHP_EOL;
}
```

```output
ok: cria pedido PENDENTE
ok: reserva 2 unidades
ok: cobra R$ 180,00
FALHOU: endereço sem transportadora
desfaz: estorna R$ 180,00
desfaz: libera a reserva
desfaz: cancela o pedido
```

```notes
33 = "Um array usado como pilha: array_pop() tira primeiro a última feita, então o desfazer roda na ordem inversa."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Saga em produção: repetição, prazo e quem coordena

- A compensação pode chegar duas vezes: gravo a chave (id da saga + passo) na mesma transação do efeito e mando uma idempotency key ao provedor.
- Prazo vencido não é falha: o passo pode ter dado certo e só a resposta se perdeu. Pergunto o status antes de seguir ou compensar.
- Orquestração põe fluxo e estado num lugar só. Coreografia não tem centro e serve para 2 ou 3 passos.

## ideia.md

```md
# Quem coordena a saga
**Orquestração**: um orquestrador manda comandos ("reserve", "cobre") e grava o passo atual numa tabela.
**Coreografia**: cada serviço ouve um evento e publica o próximo. Não há centro.
O estado persistido sobrevive a restart: o orquestrador retoma de onde parou.
Cada passo tem um prazo, gravado como deadline na tabela. Timer em memória morre no restart.
Prazo vencido é ambíguo: o passo pode ter dado certo e só a resposta se perdeu.
Comandos e compensações chegam **pelo menos uma vez**: num rebalance, o que não teve offset confirmado volta. Cada passo grava uma chave (id da saga + passo) na mesma transação do efeito e ignora a repetida.
```

```panel
kind = "table"
title = "Orquestração ou coreografia"
caption = "Temporal e Camunda são orquestradores prontos, com estado, timers e retries."
header = ["Critério", "Orquestração", "Coreografia"]
rows = [
  ["passos", "muitos, com regras", "2 ou 3"],
  ["onde a saga está", "uma consulta", "juntar logs de vários serviços"],
  ["acoplamento", "o orquestrador conhece todos", "sem centro, mas com risco de ciclo A→B→C→A"],
]
```

## incidente-estorno.log

{{quiz:c4-incident-1}}

# Event sourcing e CQRS: guardar o extrato

- Event sourcing guarda os fatos só acrescentando. O estado é a soma dos eventos, e "como estava no dia 4" sai relendo até ali.
- O comando valida contra o estado atual e só acrescenta um evento. O estorno é um evento novo; o Pix continua lá.
- CQRS separa o lado que valida comandos do lado de leitura, montado por projeções e eventualmente consistente.
- Um não exige o outro. Uso event sourcing quando o histórico é o negócio, como conta e ledger, não num CRUD.

## ideia.md

```md
# O extrato, não o saldo
O extrato guarda cada depósito, Pix e estorno. O saldo é a conta feita em cima.
**Event sourcing**: guarda os eventos (PixEnviado, PixEstornado), imutáveis, e só acrescenta.
O estado é o **fold** dos eventos: aplicados em ordem. "Como estava no dia 4" sai relendo até o dia 4.
Ganha auditoria, consulta no tempo e visões novas. Paga com esquema de evento, snapshots e consultas difíceis.
**CQRS** (Command Query Responsibility Segregation, Separação de Responsabilidade entre Comando e Consulta): o lado que valida comandos fica separado do lado de leitura, feito de projeções e eventualmente consistente.
```

```notes
5 = "Para só auditar, uma tabela de histórico (ou o Hibernate Envers, que versiona as entidades) basta. Event sourcing compensa quando o histórico é o negócio: conta, ledger, rastreio."
```

```python name=ideia.md
# O extrato, não o saldo
O extrato guarda cada depósito, Pix e estorno. O saldo é a conta feita em cima.
**Event sourcing**: guarda os eventos (PixEnviado, PixEstornado), imutáveis, e só acrescenta.
O estado é o **fold** dos eventos: aplicados em ordem. "Como estava no dia 4" sai relendo até o dia 4.
Ganha auditoria, consulta no tempo e visões novas. Paga com esquema de evento, snapshots e consultas difíceis.
**CQRS** (Command Query Responsibility Segregation, Separação de Responsabilidade entre Comando e Consulta): o lado que valida comandos fica separado do lado de leitura, feito de projeções e eventualmente consistente.
```

```notes
5 = "Para só auditar, uma tabela de histórico (o SQLAlchemy traz um exemplo de histórico versionado) basta. Event sourcing compensa quando o histórico é o negócio: conta, ledger, rastreio."
```

```go name=ideia.md
# O extrato, não o saldo
O extrato guarda cada depósito, Pix e estorno. O saldo é a conta feita em cima.
**Event sourcing**: guarda os eventos (PixEnviado, PixEstornado), imutáveis, e só acrescenta.
O estado é o **fold** dos eventos: aplicados em ordem. "Como estava no dia 4" sai relendo até o dia 4.
Ganha auditoria, consulta no tempo e visões novas. Paga com esquema de evento, snapshots e consultas difíceis.
**CQRS** (Command Query Responsibility Segregation, Separação de Responsabilidade entre Comando e Consulta): o lado que valida comandos fica separado do lado de leitura, feito de projeções e eventualmente consistente.
```

```notes
5 = "Para só auditar, uma tabela de histórico basta. Event sourcing compensa quando o histórico é o negócio: conta, ledger, rastreio."
```

```php name=ideia.md
# O extrato, não o saldo
O extrato guarda cada depósito, Pix e estorno. O saldo é a conta feita em cima.
**Event sourcing**: guarda os eventos (PixEnviado, PixEstornado), imutáveis, e só acrescenta.
O estado é o **fold** dos eventos: aplicados em ordem. "Como estava no dia 4" sai relendo até o dia 4.
Ganha auditoria, consulta no tempo e visões novas. Paga com esquema de evento, snapshots e consultas difíceis.
**CQRS** (Command Query Responsibility Segregation, Separação de Responsabilidade entre Comando e Consulta): o lado que valida comandos fica separado do lado de leitura, feito de projeções e eventualmente consistente.
```

```notes
5 = "Para só auditar, uma tabela de histórico basta. Event sourcing compensa quando o histórico é o negócio: conta, ledger, rastreio."
```

```panel
kind = "table"
title = "São coisas diferentes"
header = ["", "Event sourcing", "CQRS"]
rows = [
  ["o que faz", "guarda os fatos como fonte da verdade", "separa escrita de leitura"],
  ["precisa do outro?", "não: projeção simples basta", "não: tabela desnormalizada alimentada por eventos comuns"],
]
```

## EventSourcingConta.java

```java
import static java.math.BigDecimal.ZERO;
import java.math.BigDecimal;
import java.time.LocalDate;
import java.util.*;

public class EventSourcingConta {
    sealed interface Evento permits ContaAberta,
            Depositado, PixEnviado, PixEstornado {
        String conta();
        LocalDate data();
    }
    record ContaAberta(String conta, LocalDate data)
        implements Evento {}
    record Depositado(String conta, LocalDate data,
        BigDecimal valor) implements Evento {}
    record PixEnviado(String conta, LocalDate data,
        BigDecimal valor) implements Evento {}
    record PixEstornado(String conta, LocalDate data,
        BigDecimal valor) implements Evento {}

    record Conta(BigDecimal saldo) {
        Conta aplicar(Evento e) {
            return switch (e) {
                case ContaAberta c -> new Conta(ZERO);
                case Depositado d -> mais(d.valor());
                case PixEnviado p -> menos(p.valor());
                case PixEstornado r -> mais(r.valor());
            };
        }
        Conta mais(BigDecimal v) {
            return new Conta(saldo.add(v));
        }
        Conta menos(BigDecimal v) {
            return new Conta(saldo.subtract(v));
        }
    }

    static final List<Evento> eventStore =
        new ArrayList<>();

    static Conta carregar(String id, LocalDate ate) {
        var c = new Conta(ZERO);
        for (Evento e : eventStore)
            if (e.conta().equals(id)
                    && !e.data().isAfter(ate))
                c = c.aplicar(e);
        return c;
    }

    static void enviarPix(String id, LocalDate dia,
                          String valor) {
        var c = carregar(id, LocalDate.MAX);
        var v = new BigDecimal(valor);
        if (c.saldo().compareTo(v) < 0) {
            System.out.println("recusado: Pix de "
                + valor + " com saldo " + c.saldo());
            return;
        }
        eventStore.add(new PixEnviado(id, dia, v));
    }

    public static void main(String[] a) {
        var d1 = LocalDate.of(2026, 10, 1);
        eventStore.add(new ContaAberta("c-77", d1));
        eventStore.add(new Depositado("c-77", d1,
            new BigDecimal("500.00")));
        enviarPix("c-77", d1.plusDays(2), "120.00");
        enviarPix("c-77", d1.plusDays(4), "900.00");
        eventStore.add(new PixEstornado("c-77",
            d1.plusDays(5), new BigDecimal("120.00")));
        System.out.println("saldo atual: "
            + carregar("c-77", LocalDate.MAX).saldo());
        var dia4 = d1.plusDays(3);
        System.out.println("em " + dia4 + ": "
            + carregar("c-77", dia4).saldo());
    }
}
```

```output
recusado: Pix de 900.00 com saldo 380.00
saldo atual: 500.00
em 2026-10-04: 380.00
```

```notes
23 = "Isto é o fold: estado = eventos aplicados em ordem."
52 = "O comando valida contra o estado ATUAL. A data passada é só para leitura."
59 = "Só acrescenta. Nada se edita nem se apaga."
```

```kotlin name=event_sourcing_conta.kt
import java.math.BigDecimal
import java.time.LocalDate

sealed interface Evento {
    val conta: String
    val data: LocalDate
}
data class ContaAberta(
    override val conta: String,
    override val data: LocalDate,
) : Evento
data class Depositado(
    override val conta: String,
    override val data: LocalDate,
    val valor: BigDecimal,
) : Evento
data class PixEnviado(
    override val conta: String,
    override val data: LocalDate,
    val valor: BigDecimal,
) : Evento
data class PixEstornado(
    override val conta: String,
    override val data: LocalDate,
    val valor: BigDecimal,
) : Evento

data class Conta(val saldo: BigDecimal = BigDecimal.ZERO) {
    fun aplicar(e: Evento): Conta = when (e) {
        is ContaAberta -> Conta()
        is Depositado -> Conta(saldo + e.valor)
        is PixEnviado -> Conta(saldo - e.valor)
        is PixEstornado -> Conta(saldo + e.valor)
    }
}

val eventStore = mutableListOf<Evento>()

fun carregar(id: String, ate: LocalDate = LocalDate.MAX) =
    eventStore
        .filter { it.conta == id && it.data <= ate }
        .fold(Conta(), Conta::aplicar)

fun enviarPix(id: String, dia: LocalDate, valor: String) {
    val conta = carregar(id)
    val v = valor.toBigDecimal()
    if (conta.saldo < v) {
        println("recusado: Pix de $valor" +
            " com saldo ${conta.saldo}")
        return
    }
    eventStore += PixEnviado(id, dia, v)
}

fun main() {
    val d1 = LocalDate.of(2026, 10, 1)
    eventStore += ContaAberta("c-77", d1)
    eventStore +=
        Depositado("c-77", d1, "500.00".toBigDecimal())
    enviarPix("c-77", d1.plusDays(2), "120.00")
    enviarPix("c-77", d1.plusDays(4), "900.00")
    eventStore += PixEstornado(
        "c-77", d1.plusDays(5), "120.00".toBigDecimal())
    println("saldo atual: ${carregar("c-77").saldo}")
    val dia4 = d1.plusDays(3)
    println("em $dia4: ${carregar("c-77", dia4).saldo}")
}
```

```output
recusado: Pix de 900.00 com saldo 380.00
saldo atual: 500.00
em 2026-10-04: 380.00
```

```notes
42 = "Isto é o fold: estado = eventos aplicados em ordem."
45 = "O comando valida contra o estado ATUAL. A data passada é só para leitura."
52 = "Só acrescenta. Nada se edita nem se apaga."
```

```python name=event_sourcing_conta.py
from dataclasses import dataclass
from datetime import date, timedelta
from decimal import Decimal


@dataclass(frozen=True)
class Evento:
    conta: str
    data: date


@dataclass(frozen=True)
class ContaAberta(Evento): ...


@dataclass(frozen=True)
class Depositado(Evento):
    valor: Decimal


@dataclass(frozen=True)
class PixEnviado(Evento):
    valor: Decimal


@dataclass(frozen=True)
class PixEstornado(Evento):
    valor: Decimal


@dataclass(frozen=True)
class Conta:
    saldo: Decimal = Decimal(0)

    def aplicar(self, e: Evento) -> "Conta":
        match e:
            case ContaAberta():
                return Conta()
            case (
                Depositado(valor=v) | PixEstornado(valor=v)
            ):
                return Conta(self.saldo + v)
            case PixEnviado(valor=v):
                return Conta(self.saldo - v)
            case _:
                raise ValueError(
                    f"evento desconhecido: {e}"
                )


event_store: list[Evento] = []


def carregar(
    id_conta: str, ate: date = date.max
) -> Conta:
    c = Conta()
    for e in event_store:
        if e.conta == id_conta and e.data <= ate:
            c = c.aplicar(e)
    return c


def enviar_pix(
    id_conta: str, dia: date, valor: str
) -> None:
    c = carregar(id_conta)
    v = Decimal(valor)
    if c.saldo < v:
        print(
            f"recusado: Pix de {valor} "
            f"com saldo {c.saldo}"
        )
        return
    event_store.append(PixEnviado(id_conta, dia, v))


d1 = date(2026, 10, 1)
event_store.append(ContaAberta("c-77", d1))
event_store.append(
    Depositado("c-77", d1, Decimal("500.00"))
)
enviar_pix("c-77", d1 + timedelta(days=2), "120.00")
enviar_pix("c-77", d1 + timedelta(days=4), "900.00")
event_store.append(
    PixEstornado(
        "c-77", d1 + timedelta(days=5), Decimal("120.00")
    )
)
print(f"saldo atual: {carregar('c-77').saldo}")
dia4 = d1 + timedelta(days=3)
print(f"em {dia4}: {carregar('c-77', dia4).saldo}")
```

```output
recusado: Pix de 900.00 com saldo 380.00
saldo atual: 500.00
em 2026-10-04: 380.00
```

```notes
60 = "Isto é o fold: estado = eventos aplicados em ordem."
67 = "O comando valida contra o estado ATUAL. A data passada é só para leitura."
75 = "Só acrescenta. Nada se edita nem se apaga."
```


```go name=event_sourcing_conta.go
package main

import (
	"fmt"
	"time"
)

// dinheiro em centavos, nunca float
type evento struct {
	tipo, conta string
	data        time.Time
	centavos    int64
}

type conta struct{ saldo int64 }

func (c conta) aplicar(e evento) conta {
	switch e.tipo {
	case "Depositado", "PixEstornado":
		c.saldo += e.centavos
	case "PixEnviado":
		c.saldo -= e.centavos
	}
	return c
}

var eventStore []evento

func carregar(id string, ate time.Time) conta {
	var c conta
	for _, e := range eventStore {
		if e.conta == id && !e.data.After(ate) {
			c = c.aplicar(e)
		}
	}
	return c
}

var sempre = dia(9999, 12, 31)

func dia(a int, m time.Month, d int) time.Time {
	return time.Date(a, m, d, 0, 0, 0, 0, time.UTC)
}

func brl(c int64) string {
	return fmt.Sprintf("%d.%02d", c/100, c%100)
}

func enviarPix(id string, data time.Time, centavos int64) {
	c := carregar(id, sempre)
	if c.saldo < centavos {
		fmt.Println("recusado: Pix de", brl(centavos),
			"com saldo", brl(c.saldo))
		return
	}
	eventStore = append(eventStore,
		evento{"PixEnviado", id, data, centavos})
}

func main() {
	d1 := dia(2026, 10, 1)
	eventStore = append(eventStore,
		evento{"ContaAberta", "c-77", d1, 0},
		evento{"Depositado", "c-77", d1, 500_00})
	enviarPix("c-77", d1.AddDate(0, 0, 2), 120_00)
	enviarPix("c-77", d1.AddDate(0, 0, 4), 900_00)
	eventStore = append(eventStore,
		evento{"PixEstornado", "c-77", d1.AddDate(0, 0, 5), 120_00})
	fmt.Println("saldo atual:", brl(carregar("c-77", sempre).saldo))
	dia4 := d1.AddDate(0, 0, 3)
	fmt.Println("em "+dia4.Format(time.DateOnly)+":",
		brl(carregar("c-77", dia4).saldo))
}
```

```output
recusado: Pix de 900.00 com saldo 380.00
saldo atual: 500.00
em 2026-10-04: 380.00
```

```notes
33 = "Este é o fold: estado = eventos aplicados em ordem."
50 = "O comando valida no estado ATUAL. A data passada é só para leitura."
57 = "Só se acrescenta. Nada é editado nem apagado."
```

```typescript name=event-sourcing-conta.ts
// dinheiro em centavos inteiros, datas em ISO 8601
type EventoConta =
  | { tipo: "aberta"; conta: string; data: string }
  | { tipo: "deposito" | "pix-enviado" | "pix-estornado";
      conta: string; data: string; centavos: number };

function aplicar(saldo: number, e: EventoConta): number {
  switch (e.tipo) {
    case "aberta": return 0;
    case "deposito": return saldo + e.centavos;
    case "pix-enviado": return saldo - e.centavos;
    case "pix-estornado": return saldo + e.centavos;
  }
}

const eventos: EventoConta[] = [];
const reais = (centavos: number) => (centavos / 100).toFixed(2);

function carregar(conta: string, ate = "9999-12-31") {
  return eventos
    .filter((e) => e.conta === conta && e.data <= ate)
    .reduce(aplicar, 0);
}

function enviarPix(conta: string, data: string,
    centavos: number) {
  const saldo = carregar(conta);
  if (saldo < centavos) {
    console.log(`recusado: Pix de ${reais(centavos)}`
      + ` com saldo ${reais(saldo)}`);
    return;
  }
  eventos.push(
    { tipo: "pix-enviado", conta, data, centavos });
}

const conta = "c-77";
eventos.push(
  { tipo: "aberta", conta, data: "2026-10-01" },
  { tipo: "deposito", conta, data: "2026-10-01",
    centavos: 50_000 });
enviarPix(conta, "2026-10-03", 12_000);
enviarPix(conta, "2026-10-05", 90_000);
eventos.push({ tipo: "pix-estornado", conta,
  data: "2026-10-06", centavos: 12_000 });
console.log(`saldo atual: ${reais(carregar(conta))}`);
const dia4 = "2026-10-04";
console.log(`em ${dia4}: `
  + reais(carregar(conta, dia4)));
```

```output
recusado: Pix de 900.00 com saldo 380.00
saldo atual: 500.00
em 2026-10-04: 380.00
```

```notes
22 = "Isto é o fold: estado = eventos aplicados em ordem."
28 = "O comando valida contra o estado ATUAL. A data passada é só para leitura."
33 = "Só acrescenta. Nada se edita nem se apaga."
```

```php name=event_sourcing_conta.php
<?php

declare(strict_types=1);

abstract readonly class Evento
{
    public function __construct(
        public string $conta,
        public DateTimeImmutable $data,
    ) {}
}

// dinheiro em centavos inteiros, nunca float
abstract readonly class EventoComValor extends Evento
{
    public function __construct(
        string $conta,
        DateTimeImmutable $data,
        public int $centavos,
    ) {
        parent::__construct($conta, $data);
    }
}

final readonly class ContaAberta extends Evento {}
final readonly class Depositado extends EventoComValor {}
final readonly class PixEnviado extends EventoComValor {}
final readonly class PixEstornado extends EventoComValor {}

final readonly class Conta
{
    public function __construct(public int $saldo = 0) {}

    public function aplicar(Evento $e): self
    {
        return match (true) {
            $e instanceof ContaAberta => new self(),
            $e instanceof Depositado, $e instanceof PixEstornado
                => new self($this->saldo + $e->centavos),
            $e instanceof PixEnviado
                => new self($this->saldo - $e->centavos),
            default => throw new LogicException('evento desconhecido'),
        };
    }
}

function reais(int $centavos): string
{
    return number_format($centavos / 100, 2, '.', '');
}

final class EventStore
{
    /** @var list<Evento> */
    private array $events = [];

    public function append(Evento $e): void
    {
        $this->events[] = $e;
    }

    public function carregar(
        string $id,
        ?DateTimeImmutable $ate = null,
    ): Conta {
        $conta = new Conta();
        foreach ($this->events as $e) {
            if ($e->conta === $id
                && ($ate === null || $e->data <= $ate)) {
                $conta = $conta->aplicar($e);
            }
        }
        return $conta;
    }
}

function enviarPix(
    EventStore $store,
    string $id,
    DateTimeImmutable $dia,
    int $centavos,
): void {
    $saldo = $store->carregar($id)->saldo;
    if ($saldo < $centavos) {
        echo 'recusado: Pix de ', reais($centavos),
            ' com saldo ', reais($saldo), PHP_EOL;
        return;
    }
    $store->append(new PixEnviado($id, $dia, $centavos));
}

$store = new EventStore();
$d1 = new DateTimeImmutable('2026-10-01');
$store->append(new ContaAberta('c-77', $d1));
$store->append(new Depositado('c-77', $d1, 500_00));
enviarPix($store, 'c-77', $d1->modify('+2 days'), 120_00);
enviarPix($store, 'c-77', $d1->modify('+4 days'), 900_00);
$store->append(
    new PixEstornado('c-77', $d1->modify('+5 days'), 120_00),
);
echo 'saldo atual: ',
    reais($store->carregar('c-77')->saldo), PHP_EOL;
$dia4 = $d1->modify('+3 days');
echo 'em ', $dia4->format('Y-m-d'), ': ',
    reais($store->carregar('c-77', $dia4)->saldo), PHP_EOL;
```

```output
recusado: Pix de 900.00 com saldo 380.00
saldo atual: 500.00
em 2026-10-04: 380.00
```

```notes
70 = "Isto é o fold: estado = eventos aplicados em ordem."
83 = "O comando valida contra o estado ATUAL. A data passada é só para leitura."
89 = "Só acrescenta. Nada se edita nem se apaga."
```

## incidente-review.txt

{{quiz:c5-incident-1}}

# Desenhar a saga: três escolhas

- A saga tem três escolhas: como os passos conversam (síncrono ou assíncrono), o que o usuário vê (atômico ou eventual) e quem conduz (orquestração ou coreografia).
- O síncrono amarra a disponibilidade de todos os passos; o assíncrono troca isso por atraso e mensagens repetidas.
- Consistência com cara de atômica custa compensações e estados escondidos, e é mais difícil sem quem conduza.

## ideia.md

```md
# Três chaves, oito formas
- **Conversa**: chamada que espera (síncrona) ou mensagem deixada numa fila (assíncrona).
- **Consistência**: "tudo ou nada" para o usuário (atômica) ou "já já acerta" (eventual).
- **Quem conduz**: um orquestrador, ou cada serviço reagindo.
- Meus nomes: **mesa telefônica** (síncrona, atômica, orquestrada): fácil de seguir, todos precisam estar de pé.
- **Revezamento** (assíncrona, eventual, coreografada): bem solta, difícil de enxergar.
- **Cabo de guerra às cegas** (assíncrona, atômica, coreografada): evite; ninguém sabe quando o "tudo" aconteceu.
```

```panel
kind = "table"
title = "O que cada escolha custa"
header = ["Escolha", "Ganha", "Paga"]
rows = [
  ["Síncrona", "resposta na hora", "disponibilidade se multiplica para baixo"],
  ["Atômica", "promessa simples", "compensação e estados escondidos"],
  ["Coreografia", "sem centro", "fluxo espalhado"],
]
```

## FormasDaSaga.java

```java
public class FormasDaSaga {
    public static void main(String[] args) {
        double no_ar = 0.999; // cada serviço
        int passos = 4;

        // síncrono: todos respondem na mesma chamada
        double sinc = Math.pow(no_ar, passos);
        System.out.println("cadeia síncrona:    "
            + Math.round(sinc * 10000) / 100.0 + "%");

        // assíncrono: só a entrada e a fila
        double assinc = no_ar * 0.9999;
        System.out.println("entrada assíncrona: "
            + Math.round(assinc * 10000) / 100.0 + "%");

        // três escolhas de dois lados
        System.out.println("formas: " + 2 * 2 * 2);
    }
}
```

```output
cadeia síncrona:    99.6%
entrada assíncrona: 99.89%
formas: 8
```

```notes
3 = "Os mesmos 99,9% por serviço: o que importa é como se somam."
12 = "A fila é mais uma peça que precisa estar de pé."
```

```kotlin name=formas_da_saga.kt
import kotlin.math.pow
import kotlin.math.roundToInt

fun porcento(x: Double) = (x * 10000).roundToInt() / 100.0

fun main() {
    val noAr = 0.999 // cada serviço
    val passos = 4

    // síncrono: todos respondem na mesma chamada
    val sinc = noAr.pow(passos)
    println("cadeia síncrona:    ${porcento(sinc)}%")

    // assíncrono: só a entrada e a fila
    val assinc = noAr * 0.9999
    println("entrada assíncrona: ${porcento(assinc)}%")

    // três escolhas de dois lados
    println("formas: ${2 * 2 * 2}")
}
```

```output
cadeia síncrona:    99.6%
entrada assíncrona: 99.89%
formas: 8
```

```notes
7 = "Os mesmos 99,9% por serviço: o que importa é como se somam."
15 = "A fila é mais uma peça que precisa estar de pé."
```

```python name=formas_da_saga.py
import math

no_ar = 0.999  # cada serviço
passos = 4

# síncrono: todos precisam responder na mesma chamada
sincrono = math.pow(no_ar, passos)
print(
    f"cadeia síncrona:   {round(sincrono * 10000) / 100}%"
)

# assíncrono: só a entrada e a fila
assincrono = no_ar * 0.9999
print(
    f"entrada assíncrona: {round(assincrono * 10000) / 100}%"
)

# três escolhas de sim ou não
print(f"formas: {2 * 2 * 2}")
```

```output
cadeia síncrona:   99.6%
entrada assíncrona: 99.89%
formas: 8
```

```notes
3 = "Os mesmos 99,9% por serviço: o que importa é como se somam."
13 = "A fila é mais uma peça que precisa estar de pé."
```


```go name=formas_da_saga.go
package main

import (
	"fmt"
	"math"
)

func porcento(p float64) string {
	return fmt.Sprint(math.Round(p*10000)/100, "%")
}

func main() {
	noAr := 0.999 // cada serviço
	passos := 4.0

	// síncrono: todos respondem na mesma chamada
	fmt.Println("cadeia síncrona:   ", porcento(math.Pow(noAr, passos)))

	// assíncrono: só a entrada e a fila
	fmt.Println("entrada assíncrona:", porcento(noAr*0.9999))

	// três escolhas de dois lados
	fmt.Println("formas:", 2*2*2)
}
```

```output
cadeia síncrona:    99.6%
entrada assíncrona: 99.89%
formas: 8
```

```notes
13 = "O mesmo 99,9% para cada serviço: o que importa é como eles se somam."
20 = "A fila é mais uma peça que precisa estar no ar."
```

```typescript name=formas-da-saga.ts
const noAr = 0.999; // cada serviço
const passos = 4;
const porcento = (p: number) => `${Math.round(p * 10000) / 100}%`;

// síncrono: todos respondem na mesma chamada
console.log(`cadeia síncrona:    ${porcento(noAr ** passos)}`);

// assíncrono: só a entrada e a fila
console.log(`entrada assíncrona: ${porcento(noAr * 0.9999)}`);

// três escolhas de sim ou não
const escolhas = ["conversa", "consistencia", "condutor"];
console.log(`formatos: ${2 ** escolhas.length}`);
```

```output
cadeia síncrona:    99.6%
entrada assíncrona: 99.89%
formatos: 8
```

```notes
1 = "Os mesmos 99,9% por serviço: o que importa é como se somam."
9 = "A fila é mais uma peça que precisa estar de pé."
```

```php name=formas_da_saga.php
<?php

declare(strict_types=1);

function porcento(float $p): string
{
    return round($p * 10000) / 100 . '%';
}

$noAr = 0.999; // cada serviço
$passos = 4;

// síncrono: todos respondem na mesma chamada
echo 'cadeia síncrona:    ', porcento($noAr ** $passos), PHP_EOL;

// assíncrono: só a entrada e a fila
echo 'entrada assíncrona: ', porcento($noAr * 0.9999), PHP_EOL;

// três escolhas de sim ou não
echo 'formas: ', 2 * 2 * 2, PHP_EOL;
```

```output
cadeia síncrona:    99.6%
entrada assíncrona: 99.89%
formas: 8
```

```notes
10 = "Os mesmos 99,9% por serviço: o que importa é como se somam."
17 = "A fila é mais uma peça que precisa estar de pé."
```

# Mais fundo: o que o entrevistador cava

- Só acrescentar não evita o gasto em dobro: o append leva a versão esperada, e o store recusa se o stream andou. Quem perde recarrega e valida de novo.
- Snapshot é cache com versão; evento antigo se lê com upcaster; a LGPD se cumpre destruindo a chave do cliente.
- Compensação não pode falhar: idempotente, retry com backoff, estado persistido e, no fim, DLQ com alerta e runbook.
- Spanner e CockroachDB fazem 2PC sem o bloqueio do coordenador caído: cada participante é um grupo replicado por consenso e a decisão vai para um log replicado. Entre serviços, saga e outbox.

## AppendOtimista.java

```java
import java.util.*;

public class AppendOtimista {
    record Evento(String tipo, int valor) {}
    static class ConflitoDeVersao
        extends RuntimeException {}

    static Map<String, List<Evento>> store =
        new HashMap<>();

    static void append(String stream,
            int versaoEsperada, Evento ev) {
        var evs = store.computeIfAbsent(stream,
            k -> new ArrayList<>());
        if (evs.size() != versaoEsperada)
            throw new ConflitoDeVersao();
        evs.add(ev);
    }

    static int saldo(List<Evento> evs) {
        return evs.stream()
            .mapToInt(Evento::valor).sum();
    }

    // o comando lembra a versão que leu
    static String pix(String id, int versao,
                      int saldo, int valor) {
        if (saldo < valor)
            return "recusado, saldo " + saldo;
        try {
            append(id, versao,
                new Evento("PixEnviado", -valor));
            return "gravou a v" + (versao + 1);
        } catch (ConflitoDeVersao e) {
            var evs = store.get(id); // recarrega
            System.out.println("  conflito: o stream"
                + " já está na v" + evs.size());
            return pix(id, evs.size(), saldo(evs),
                valor);
        }
    }

    public static void main(String[] a) {
        append("c-77", 0, new Evento("Aberta", 0));
        append("c-77", 1, new Evento("Deposito", 500));
        // os dois comandos leram v2, saldo 500
        var evs = store.get("c-77");
        int v = evs.size(), s = saldo(evs);
        System.out.println("1º Pix de 400: "
            + pix("c-77", v, s, 400));
        System.out.println("2º Pix de 400: "
            + pix("c-77", v, s, 400));
    }
}
```

```output
1º Pix de 400: gravou a v3
  conflito: o stream já está na v3
2º Pix de 400: recusado, saldo 100
```

```notes
15 = "Mesma ideia do @Version do JPA (Jakarta Persistence API, API de Persistência Jakarta)."
```

```kotlin name=append_otimista.kt
data class Evento(val tipo: String, val valor: Int)
class ConflitoDeVersao : RuntimeException()

val store = mutableMapOf<String, MutableList<Evento>>()

fun append(stream: String, versaoEsperada: Int, ev: Evento) {
    val evs = store.getOrPut(stream) { mutableListOf() }
    if (evs.size != versaoEsperada) throw ConflitoDeVersao()
    evs += ev
}

fun saldo(evs: List<Evento>) = evs.sumOf { it.valor }

// o comando lembra a versão que leu
fun pix(
    id: String, versao: Int, saldo: Int, valor: Int,
): String {
    if (saldo < valor) return "recusado, saldo $saldo"
    return try {
        append(id, versao, Evento("PixEnviado", -valor))
        "gravou a v${versao + 1}"
    } catch (e: ConflitoDeVersao) {
        val evs = store.getValue(id) // recarrega
        println("  conflito: o stream" +
            " já está na v${evs.size}")
        pix(id, evs.size, saldo(evs), valor)
    }
}

fun main() {
    append("c-77", 0, Evento("Aberta", 0))
    append("c-77", 1, Evento("Deposito", 500))
    // os dois comandos leram v2, saldo 500
    val evs = store.getValue("c-77")
    val v = evs.size
    val s = saldo(evs)
    println("1º Pix de 400: ${pix("c-77", v, s, 400)}")
    println("2º Pix de 400: ${pix("c-77", v, s, 400)}")
}
```

```output
1º Pix de 400: gravou a v3
  conflito: o stream já está na v3
2º Pix de 400: recusado, saldo 100
```

```notes
8 = "Mesma ideia do @Version do JPA (Jakarta Persistence API, API de Persistência Jakarta)."
```

```python name=append_otimista.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Evento:
    tipo: str
    valor: int


class ConflitoDeVersao(Exception):
    pass


store: dict[str, list[Evento]] = {}


def append(
    stream: str, versao_esperada: int, ev: Evento
) -> None:
    evs = store.setdefault(stream, [])
    if len(evs) != versao_esperada:
        raise ConflitoDeVersao()
    evs.append(ev)


def saldo_de(evs: list[Evento]) -> int:
    return sum(e.valor for e in evs)


# o comando lembra a versão que leu
def pix(
    stream: str, versao: int, saldo: int, valor: int
) -> str:
    if saldo < valor:
        return f"recusado, saldo {saldo}"
    try:
        append(stream, versao, Evento("PixEnviado", -valor))
        return f"gravou v{versao + 1}"
    except ConflitoDeVersao:
        evs = store[stream]  # recarrega
        print(
            f"  conflito: o stream já está na v{len(evs)}"
        )
        return pix(
            stream, len(evs), saldo_de(evs), valor
        )


append("c-77", 0, Evento("Aberta", 0))
append("c-77", 1, Evento("Deposito", 500))
# os dois comandos leem v2, saldo 500
evs = store["c-77"]
v, s = len(evs), saldo_de(evs)
print("1º Pix de 400: " + pix("c-77", v, s, 400))
print("2º Pix de 400: " + pix("c-77", v, s, 400))
```

```output
1º Pix de 400: gravou v3
  conflito: o stream já está na v3
2º Pix de 400: recusado, saldo 100
```

```notes
21 = "Mesma ideia do `version_id_col` do SQLAlchemy: a gravação só passa se a versão não mudou."
```

```go name=append_otimista.go
package main

import (
	"errors"
	"fmt"
)

type evento struct {
	tipo  string
	valor int
}

var errConflitoDeVersao = errors.New("conflito de versao")

var store = map[string][]evento{}

func gravarEm(stream string, esperada int, ev evento) error {
	if len(store[stream]) != esperada {
		return errConflitoDeVersao
	}
	store[stream] = append(store[stream], ev)
	return nil
}

func saldo(evs []evento) (total int) {
	for _, e := range evs {
		total += e.valor
	}
	return total
}

// o comando lembra a versão que leu
func pix(id string, versao, sal, valor int) string {
	if sal < valor {
		return fmt.Sprint("recusado, saldo ", sal)
	}
	err := gravarEm(id, versao, evento{"PixEnviado", -valor})
	if errors.Is(err, errConflitoDeVersao) {
		evs := store[id] // recarrega
		fmt.Printf("  conflito: o stream já está na v%d\n",
			len(evs))
		return pix(id, len(evs), saldo(evs), valor)
	}
	return fmt.Sprintf("gravou a v%d", versao+1)
}

func main() {
	gravarEm("c-77", 0, evento{"Aberta", 0})
	gravarEm("c-77", 1, evento{"Deposito", 500})
	// os dois comandos leram v2, saldo 500
	v, s := len(store["c-77"]), saldo(store["c-77"])
	fmt.Println("1º Pix de 400:", pix("c-77", v, s, 400))
	fmt.Println("2º Pix de 400:", pix("c-77", v, s, 400))
}
```

```output
1º Pix de 400: gravou a v3
  conflito: o stream já está na v3
2º Pix de 400: recusado, saldo 100
```

```notes
18 = "A versão esperada é a guarda: o evento só entra se o stream não andou."
```

```typescript name=append-otimista.ts
type EventoSalvo = { tipo: string; valor: number };
class ConflitoDeVersao extends Error {}

const loja = new Map<string, EventoSalvo[]>();

function anexar(fluxo: string, versaoEsperada: number,
    evento: EventoSalvo) {
  const eventos = loja.get(fluxo) ?? [];
  if (eventos.length !== versaoEsperada)
    throw new ConflitoDeVersao();
  loja.set(fluxo, [...eventos, evento]);
}

const saldoDe = (eventos: EventoSalvo[]) =>
  eventos.reduce((total, e) => total + e.valor, 0);

// o comando lembra a versão que leu
function pix(id: string, versao: number,
    saldo: number, valor: number): string {
  if (saldo < valor)
    return `recusado, saldo ${saldo}`;
  try {
    anexar(id, versao,
      { tipo: "PixEnviado", valor: -valor });
    return `gravou a v${versao + 1}`;
  } catch (erro) {
    if (!(erro instanceof ConflitoDeVersao)) throw erro;
    const eventos = loja.get(id)!; // recarrega
    console.log("  conflito: o stream já está na "
      + `v${eventos.length}`);
    return pix(id, eventos.length, saldoDe(eventos),
      valor);
  }
}

anexar("c-77", 0, { tipo: "Aberta", valor: 0 });
anexar("c-77", 1, { tipo: "Deposito", valor: 500 });
// os dois comandos leem v2, saldo 500
const eventos = loja.get("c-77")!;
const versao = eventos.length;
const saldo = saldoDe(eventos);
console.log("1º Pix de 400: "
  + pix("c-77", versao, saldo, 400));
console.log("2º Pix de 400: "
  + pix("c-77", versao, saldo, 400));
```

```output
1º Pix de 400: gravou a v3
  conflito: o stream já está na v3
2º Pix de 400: recusado, saldo 100
```

```notes
9 = "Mesma ideia de uma coluna de versão no SQL: só grava se ninguém mexeu."
```

```php name=append_otimista.php
<?php

declare(strict_types=1);

final readonly class Evento
{
    public function __construct(
        public string $tipo,
        public int $valor,
    ) {}
}

final class ConflitoDeVersao extends RuntimeException {}

final class EventStore
{
    /** @var array<string, list<Evento>> */
    private array $streams = [];

    public function append(
        string $stream,
        int $versaoEsperada,
        Evento $evento,
    ): void {
        if (count($this->ler($stream)) !== $versaoEsperada) {
            throw new ConflitoDeVersao();
        }
        $this->streams[$stream][] = $evento;
    }

    /** @return list<Evento> */
    public function ler(string $stream): array
    {
        return $this->streams[$stream] ?? [];
    }
}

/** @param list<Evento> $eventos */
function saldo(array $eventos): int
{
    return array_sum(array_map(
        fn (Evento $e): int => $e->valor,
        $eventos,
    ));
}

// o comando lembra a versão que leu
function pix(
    EventStore $store,
    string $id,
    int $versao,
    int $saldo,
    int $valor,
): string {
    if ($saldo < $valor) {
        return "recusado, saldo $saldo";
    }
    try {
        $store->append($id, $versao, new Evento('PixEnviado', -$valor));
        return 'gravou a v' . ($versao + 1);
    } catch (ConflitoDeVersao) {
        $eventos = $store->ler($id); // recarrega
        $agora = count($eventos);
        echo "  conflito: o stream já está na v$agora", PHP_EOL;
        return pix($store, $id, $agora, saldo($eventos), $valor);
    }
}

$store = new EventStore();
$store->append('c-77', 0, new Evento('Aberta', 0));
$store->append('c-77', 1, new Evento('Deposito', 500));
// os dois comandos leram v2, saldo 500
$eventos = $store->ler('c-77');
$v = count($eventos);
$s = saldo($eventos);
echo '1º Pix de 400: ' . pix($store, 'c-77', $v, $s, 400), PHP_EOL;
echo '2º Pix de 400: ' . pix($store, 'c-77', $v, $s, 400), PHP_EOL;
```

```output
1º Pix de 400: gravou a v3
  conflito: o stream já está na v3
2º Pix de 400: recusado, saldo 100
```

```notes
25 = "Mesma ideia do `#[ORM\\Version]` do Doctrine: a gravação só passa se a versão não mudou."
```

```panel
kind = "text"
title = "No PostgreSQL"
lines = [
  "`PRIMARY KEY (stream_id, versao)` na tabela de eventos: o segundo INSERT com a mesma versão falha.",
  "Basta uma restrição do **SQL** (Structured Query Language, Linguagem de Consulta Estruturada).",
]
```

## com-o-tempo.md

```md
# Event sourcing com o tempo
**Snapshot** a cada N eventos, com a versão que ele representa. É cache: pode ser refeito.
Muitas vezes é melhor um stream mais curto: fechar o período e abrir outro com o saldo de abertura.
**Upcasting**: cada evento tem versão de esquema, e o upcaster converte v1 em v2 na leitura. Para mudar o gravado, copia-se o stream.
**Crypto-shredding**: uma chave por cliente, num store separado. Apagar é destruir a chave; as projeções que copiaram os dados são refeitas.
É assim que se atende a **LGPD** (Lei Geral de Proteção de Dados) e a **GDPR** (General Data Protection Regulation, Regulamento Geral de Proteção de Dados).
```

```notes
4 = "Aqui é o store lendo o próprio passado. O contrato entre serviços é o campo com padrão, de outro mestre."
```

```panel
kind = "text"
title = "2PC que não trava: Spanner e CockroachDB"
lines = [
  "Cada participante não é uma máquina, e sim um grupo replicado por consenso (Paxos no Spanner, Raft no CockroachDB). A decisão do coordenador vai para um log replicado: caiu um nó, outra réplica assume.",
  "Só funciona dentro de um banco que controla locks e réplicas. Brokers e APIs de outros serviços não participam.",
]
```

## incidente-compensacao.log

{{quiz:c6-incident-1}}
