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
name = "Versão no WHERE (@Version)"
desc = "O UPDATE só passa se a versão ainda for a lida; 0 linhas vira exceção, e a aplicação relê e decide de novo."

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

{{quiz:c4-incident-2}}

## armadilha.go

{{quiz:c4-trap-2}}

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

```panel
kind = "list"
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
