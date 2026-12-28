+++
title = "Replicação, sharding e CAP"
npc = "Dona Iolanda Réplica"
hello = [
  "Eu copio os avisos do quadro oficial para cada corredor. Um por vez.",
  "Leia aqui logo depois de escrever lá, e você lê o aviso de ontem.",
]
after = "Acabou de escrever? Leia na fonte. A cópia chega, mas chega depois."

[techniques.read-your-writes]
name = "Ler o que escreveu"
desc = "Logo depois de gravar, leia do primário ou espere a réplica alcançar a posição da escrita."

[techniques.consistent-hash-ring]
name = "Anel de hashing consistente"
desc = "Shards em pontos de um anel: um shard novo pega só a sua fatia, em vez de mover quase tudo como hash % N."
+++

# A cópia chega depois

- Toda escrita vai ao primário, que grava no WAL e manda o log às réplicas; elas aplicam na mesma ordem e servem leitura.
- Na assíncrona o COMMIT não espera a réplica: logo depois de gravar, quem lê nela vê o valor velho. É o replication lag.
- Read-your-writes tem três saídas: ler do primário logo após escrever, esperar a réplica aplicar a posição da escrita ou devolver o dado na própria resposta.

## ideia.md

```md
# A cópia chega depois
- **Líder-seguidor**: toda escrita vai ao **primário**, que grava no **WAL** (Write-Ahead Log, Log de Escrita Antecipada).
- As **réplicas** recebem esse log, aplicam na mesma ordem e servem leitura.
- **Assíncrona**, o padrão do PostgreSQL: o COMMIT não espera a réplica. O atraso dela é o **replication lag**.
- Quem grava e logo lê da réplica vê o velho: quebrou o **read-your-writes**.
- Saída 1: ler do primário logo após escrever, só nos fluxos que pedem.
- Saída 2: esperar a réplica aplicar a posição da escrita no log.
- Saída 3: devolver o dado na resposta da própria escrita.
```

```notes
8 = "É a mais barata: o cliente nem relê."
```

```panel
kind = "flow"
title = "Uma escrita, uma réplica"
caption = "Leitura entre o ok e a aplicação vê o velho."
steps = [
  "cliente",
  "primário: COMMIT ok",
  "WAL",
  "réplica aplica",
]
```

## LerOQueEscreveu.java

```java
import java.util.ArrayDeque;

public class LerOQueEscreveu {
    static String primario = "Rua Velha, 5";
    static String replica = "Rua Velha, 5";
    static long posPrim = 0, posRepl = 0;
    static ArrayDeque<String> wal = new ArrayDeque<>();

    // o COMMIT confirma sem esperar a réplica
    static long gravar(String endereco) {
        primario = endereco;
        wal.add(endereco);
        return ++posPrim;
    }

    static void replicar() {
        replica = wal.remove();
        posRepl++;
    }

    // read-your-writes: a réplica só serve
    // se já aplicou a posição da minha escrita
    static String ler(long minhaPos) {
        if (posRepl >= minhaPos)
            return "réplica:  " + replica;
        return "primário: " + primario;
    }

    public static void main(String[] args) {
        long pos = gravar("Rua Nova, 10");
        System.out.println("COMMIT ok, posição " + pos);
        System.out.println("só réplica: " + replica);
        System.out.println("com RYW -> " + ler(pos));
        replicar();
        System.out.println("após lag -> " + ler(pos));
    }
}
```

```output
COMMIT ok, posição 1
só réplica: Rua Velha, 5
com RYW -> primário: Rua Nova, 10
após lag -> réplica:  Rua Nova, 10
```

```notes
24 = "No PostgreSQL, é comparar LSNs (Log Sequence Number, Número de Sequência no Log): a posição no WAL."
34 = "Até aqui, quem lê a réplica vê Rua Velha."
```

```kotlin name=ler_o_que_escreveu.kt
var primario = "Rua Velha, 5"
var replica = "Rua Velha, 5"
var posPrim = 0L
var posRepl = 0L
val wal = ArrayDeque<String>()

// o COMMIT confirma sem esperar a réplica
fun gravar(endereco: String): Long {
    primario = endereco
    wal.addLast(endereco)
    return ++posPrim
}

fun replicar() {
    replica = wal.removeFirst()
    posRepl++
}

// read-your-writes: a réplica só serve
// se já aplicou a posição da minha escrita
fun ler(minhaPos: Long): String =
    if (posRepl >= minhaPos) "réplica:  $replica"
    else "primário: $primario"

fun main() {
    val pos = gravar("Rua Nova, 10")
    println("COMMIT ok, posição $pos")
    println("só réplica: $replica")
    println("com RYW -> ${ler(pos)}")
    replicar()
    println("após lag -> ${ler(pos)}")
}
```

```output
COMMIT ok, posição 1
só réplica: Rua Velha, 5
com RYW -> primário: Rua Nova, 10
após lag -> réplica:  Rua Nova, 10
```

```notes
22 = "No PostgreSQL, é comparar LSNs (Log Sequence Number, Número de Sequência no Log): a posição no WAL."
28 = "Até aqui, quem lê a réplica vê Rua Velha."
```

```python name=ler_o_que_escreveu.py
from collections import deque

primario = replica = "Rua Velha, 5"
pos_prim = pos_repl = 0
wal = deque()

# o COMMIT confirma sem esperar a réplica
def gravar(endereco):
    global primario, pos_prim
    primario = endereco
    wal.append(endereco)
    pos_prim += 1
    return pos_prim

def replicar():
    global replica, pos_repl
    replica = wal.popleft()
    pos_repl += 1

# read-your-writes: a réplica só serve
# se já aplicou a posição da minha escrita
def ler(minha_pos):
    if pos_repl >= minha_pos:
        return "réplica:  " + replica
    return "primário: " + primario

pos = gravar("Rua Nova, 10")
print(f"COMMIT ok, posição {pos}")
print("só réplica:", replica)
print("com RYW ->", ler(pos))
replicar()
print("após lag ->", ler(pos))
```

```output
COMMIT ok, posição 1
só réplica: Rua Velha, 5
com RYW -> primário: Rua Nova, 10
após lag -> réplica:  Rua Nova, 10
```

```notes
23 = "No PostgreSQL, é comparar LSNs (Log Sequence Number, Número de Sequência no Log): a posição no WAL."
31 = "Até aqui, quem lê a réplica vê Rua Velha."
```

```typescript name=ler-o-que-escreveu.ts
let primario = "Rua Velha, 5";
let replica = "Rua Velha, 5";
let posPrim = 0;
let posRepl = 0;
const wal: string[] = [];

// o COMMIT confirma sem esperar a réplica
function gravar(endereco: string): number {
  primario = endereco;
  wal.push(endereco);
  return ++posPrim;
}

function replicar() {
  replica = wal.shift()!;
  posRepl++;
}

// read-your-writes: a réplica só serve
// se já aplicou a posição da minha escrita
function ler(minhaPos: number): string {
  if (posRepl >= minhaPos)
    return `réplica:  ${replica}`;
  return `primário: ${primario}`;
}

const pos = gravar("Rua Nova, 10");
console.log(`COMMIT ok, posição ${pos}`);
console.log(`só réplica: ${replica}`);
console.log(`com RYW -> ${ler(pos)}`);
replicar();
console.log(`após lag -> ${ler(pos)}`);
```

```output
COMMIT ok, posição 1
só réplica: Rua Velha, 5
com RYW -> primário: Rua Nova, 10
após lag -> réplica:  Rua Nova, 10
```

```notes
22 = "No PostgreSQL, é comparar LSNs (Log Sequence Number, Número de Sequência no Log): a posição no WAL."
29 = "Até aqui, quem lê a réplica vê Rua Velha."
```

```go name=ler_o_que_escreveu.go
package main

import "fmt"

var (
	primario         = "Rua Velha, 5"
	replica          = "Rua Velha, 5"
	posPrim, posRepl uint64
	wal              []string
)

// o COMMIT confirma sem esperar a réplica
func gravar(endereco string) uint64 {
	primario = endereco
	wal = append(wal, endereco)
	posPrim++
	return posPrim
}

func replicar() {
	replica, wal = wal[0], wal[1:]
	posRepl++
}

// read-your-writes: a réplica só serve
// se já aplicou a posição da minha escrita
func ler(minhaPos uint64) string {
	if posRepl >= minhaPos {
		return "réplica:  " + replica
	}
	return "primário: " + primario
}

func main() {
	pos := gravar("Rua Nova, 10")
	fmt.Println("COMMIT ok, posição", pos)
	fmt.Println("só réplica:", replica)
	fmt.Println("com RYW ->", ler(pos))
	replicar()
	fmt.Println("após lag ->", ler(pos))
}
```

```output
COMMIT ok, posição 1
só réplica: Rua Velha, 5
com RYW -> primário: Rua Nova, 10
após lag -> réplica:  Rua Nova, 10
```

```notes
28 = "No PostgreSQL, é comparar LSNs (Log Sequence Number, Número de Sequência no Log): a posição no WAL."
39 = "Até aqui, quem lê a réplica vê Rua Velha."
```

```ruby name=ler_o_que_escreveu.rb
# um primário, uma réplica atrasada e o log entre eles
class Banco
  attr_reader :replica

  def initialize(endereco)
    @primario = @replica = endereco
    @pos_prim = @pos_repl = 0
    @wal = []
  end

  # o COMMIT confirma sem esperar a réplica
  def gravar(endereco)
    @primario = endereco
    @wal << endereco
    @pos_prim += 1
  end

  def replicar
    @replica = @wal.shift
    @pos_repl += 1
  end

  # read-your-writes: a réplica só serve
  # se já aplicou a posição da minha escrita
  def ler(minha_pos)
    return "réplica:  #{@replica}" if @pos_repl >= minha_pos

    "primário: #{@primario}"
  end
end

banco = Banco.new("Rua Velha, 5")
pos = banco.gravar("Rua Nova, 10")
puts "COMMIT ok, posição #{pos}"
puts "só réplica: #{banco.replica}"
puts "com RYW -> #{banco.ler(pos)}"
banco.replicar
puts "após lag -> #{banco.ler(pos)}"
```

```output
COMMIT ok, posição 1
só réplica: Rua Velha, 5
com RYW -> primário: Rua Nova, 10
após lag -> réplica:  Rua Nova, 10
```

```notes
15 = "No PostgreSQL, é comparar LSNs (Log Sequence Number, Número de Sequência no Log): a posição no WAL."
35 = "Até aqui, quem lê a réplica vê Rua Velha."
```

## incidente-pedido-404.log

{{quiz:c1-incident-1}}

# Réplica no Spring: o readOnly que não roteia

- Em Spring, um AbstractRoutingDataSource escolhe primário ou réplica olhando se a transação é readOnly.
- Sem o LazyConnectionDataSourceProxy, a conexão sai antes de a transação virar readOnly, e tudo vai ao primário.
- readOnly vira rota: na réplica com read-only no pool, uma escrita marcada readOnly é recusada.
- Consulta longa na réplica pode ser cancelada pelo replay do WAL: relatório pesado vai para réplica própria.

## Roteamento.java

```java
import java.util.Map;
import javax.sql.DataSource;
import org.springframework.jdbc.core.JdbcTemplate;
import org.springframework.jdbc.datasource.*;
import org.springframework.jdbc.datasource.lookup.*;
import org.springframework.transaction.support.*;

public class Roteamento {
    static class RoteadorLeitura
            extends AbstractRoutingDataSource {
        @Override
        protected Object determineCurrentLookupKey() {
            return TransactionSynchronizationManager
                .isCurrentTransactionReadOnly()
                ? "replica" : "primario";
        }
    }

    static String quemResponde(DataSource ds,
            boolean readOnly) {
        var tx = new TransactionTemplate(
            new DataSourceTransactionManager(ds));
        tx.setReadOnly(readOnly);
        return tx.execute(s -> new JdbcTemplate(ds)
            .queryForObject("select nome from origem",
                String.class));
    }

    public static void main(String[] a) {
        var r = new RoteadorLeitura();
        r.setTargetDataSources(Map.of(
            "primario", banco("primario"),
            "replica", banco("replica")));
        r.afterPropertiesSet();
        var lazy =
            new LazyConnectionDataSourceProxy(r);

        System.out.println("sem proxy, readOnly: "
            + quemResponde(r, true));
        System.out.println("com proxy, readOnly: "
            + quemResponde(lazy, true));
        System.out.println("com proxy, escrita:  "
            + quemResponde(lazy, false));
    }

    // um H2 em memória fazendo papel de cada banco
    static Object banco(String nome) {
        var ds = new DriverManagerDataSource("jdbc:h2:"
            + "mem:" + nome + ";DB_CLOSE_DELAY=-1");
        new JdbcTemplate(ds).execute("create table "
            + "origem as select '" + nome + "' nome");
        return ds;
    }
}
```

```output
sem proxy, readOnly: primario
com proxy, readOnly: replica
com proxy, escrita:  primario
```

```notes
12 = "Decide na hora de abrir a conexão."
36 = "Adia a conexão até o 1º comando, quando o readOnly já está marcado."
```

```panel
kind = "list"
title = "No application.yml"
items = [
  "`read-only: true` na réplica: o banco recusa escrita por engano.",
  "Pool da réplica maior que o do primário (20 contra 10): ela leva as leituras.",
  "Se o WAL traz a limpeza do VACUUM de linhas que uma consulta longa lê, a réplica espera `max_standby_streaming_delay` (30 s) e a cancela.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-relatorio.log

{{quiz:c2-incident-1}}

# Réplica no SQLAlchemy: quem escolhe o engine {track=python}

- Sobrescrever Session.get_bind deixa a sessão escolher o engine de cada comando: primário ou réplica.
- A escolha vale o que a sessão sabe no instante em que o comando precisa do banco.
- Com postgresql_readonly no engine da réplica, uma escrita que caia nela é recusada.
- Consulta longa na réplica pode ser cancelada pelo replay do WAL: relatório pesado vai para réplica própria.

## ideia.md

```md
# A sessão escolhe o banco
- Dois **engines**, um para o primário e um para a réplica, cada um com seu pool.
- A **Session** pergunta a `get_bind()` qual usar quando um comando precisa do banco.
- A marca de "somente leitura" pode viajar em `session.info`, um dicionário da própria sessão.
- Quem não marcou vai ao primário: errar para esse lado é só carga a mais.
- Leitura que precisa do que acabou de ser gravado não vai para a réplica.
```

## roteamento.py

```python
from sqlalchemy import create_engine, text
from sqlalchemy.orm import Session

def banco(nome):
    # um SQLite em memória fazendo papel de cada banco
    engine = create_engine("sqlite://")
    with engine.begin() as conn:
        conn.execute(text("create table origem (nome text)"))
        conn.execute(
            text("insert into origem values (:n)"), {"n": nome})
    return engine

primario = banco("primario")
replica = banco("replica")

class SessaoRoteada(Session):
    # chamado a cada comando que precisa de um banco
    def get_bind(self, mapper=None, clause=None, **kw):
        if self.info.get("somente_leitura"):
            return replica
        return primario

def quem_responde(sessao):
    return sessao.scalar(text("select nome from origem"))

with SessaoRoteada() as s:
    print("sem marca:      ", quem_responde(s))

with SessaoRoteada(info={"somente_leitura": True}) as s:
    print("somente leitura:", quem_responde(s))
```

```output
sem marca:       primario
somente leitura: replica
```

```notes
18 = "Perguntado de novo a cada comando que precisa do banco."
19 = "`info` é um dicionário livre de cada Session."
```

```panel
kind = "list"
title = "Nos engines"
items = [
  "`create_engine(url, execution_options={\"postgresql_readonly\": True})` na réplica: o banco recusa escrita por engano.",
  "`pool_size` da réplica maior que o do primário: ela leva as leituras.",
  "Se o WAL traz a limpeza do VACUUM de linhas que uma consulta longa lê, a réplica espera `max_standby_streaming_delay` (30 s por padrão) e a cancela.",
]
```

## armadilha.py

{{quiz:c2-trap-2}}

## incidente-total.log

{{quiz:c2-incident-2}}

# Réplica no Node: quem escolhe o pool {track=js-ts}

- Com o pg, cada servidor tem seu Pool: o código escolhe, a cada consulta, o primário ou a réplica.
- AsyncLocalStorage leva uma marca de "somente leitura" pelas chamadas assíncronas de uma requisição, sem argumento a mais.
- Com default_transaction_read_only no pool da réplica, uma escrita que caia nela é recusada.
- Consulta longa na réplica pode ser cancelada pelo replay do WAL: relatório pesado vai para réplica própria.

## ideia.md

```md
# Dois pools, uma escolha
- Dois **pools**, um por servidor, cada um com suas conexões abertas.
- O **AsyncLocalStorage** guarda um valor para uma cadeia de chamadas assíncronas: `run(valor, fn)` define, `getStore()` lê.
- A marca de "somente leitura" é esse valor: quem escolhe o pool a lê.
- Leitura que precisa do que acabou de ser gravado não vai para a réplica.
```

## roteamento.ts

```typescript
import { AsyncLocalStorage } from "node:async_hooks";
import { DatabaseSync } from "node:sqlite";

// um SQLite em memória no papel de cada banco
function banco(nome: string) {
  const db = new DatabaseSync(":memory:");
  db.exec("create table origem (nome text)");
  db.prepare("insert into origem values (?)").run(nome);
  return db;
}

const primario = banco("primario");
const replica = banco("replica");
const somenteLeitura = new AsyncLocalStorage<boolean>();

// a marca decide qual banco
const escolhe = () =>
  somenteLeitura.getStore() ? replica : primario;

function quemResponde() {
  const sql = "select nome from origem";
  return escolhe().prepare(sql).get()!.nome;
}

console.log("sem marca:      ", quemResponde());
somenteLeitura.run(true, () =>
  console.log("somente leitura:", quemResponde()));
```

```output
sem marca:       primario
somente leitura: replica
```

```notes
14 = "Cada cadeia de chamadas assíncronas vê o seu valor: duas requisições não se misturam."
18 = "Sem marca, `getStore()` é undefined."
```

```panel
kind = "list"
title = "Nos pools"
items = [
  "`new Pool({ options: \"-c default_transaction_read_only=on\" })` na réplica: o banco recusa uma escrita por engano.",
  "Um `max` maior no pool da réplica que no do primário: ela leva as leituras.",
  "Se o WAL traz a limpeza do VACUUM de linhas que uma consulta longa lê, a réplica espera `max_standby_streaming_delay` (30 s por padrão) e a cancela.",
]
```

## armadilha.ts

{{quiz:c2-trap-4}}

## incidente-ranking.log

{{quiz:c2-incident-4}}

# Réplica em Go: a escolha vai no contexto {track=go}

- O pgx não escolhe servidor entre primário e réplica por comando: guardo um pool para cada um e escolho num lugar só.
- A marca de leitura viaja no context.Context, e quem escolhe a conexão a consulta.
- Com default_transaction_read_only na conexão da réplica, o servidor recusa uma escrita que caia nela.
- Consulta longa na réplica pode ser cancelada pelo replay do WAL: relatório pesado vai para réplica própria.

## ideia.md

```md
# Quem escolhe o banco é o meu código
- Sem proxy no meio, o **pgx** manda o SQL pela conexão que eu usar. Em produção, um `pgxpool.Pool` para cada banco.
- A marca "só leitura" vai no **context.Context**, com `context.WithValue` e uma chave de tipo próprio.
- `WithValue` devolve um contexto **novo**, derivado do primeiro.
- Quem não marcou vai ao primário: errar para esse lado só custa carga.
```

## roteamento.go

```go
package main

import (
	"context"
	"errors"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgconn"
)

type chaveLeitura struct{}

// SoLeitura deriva um contexto marcado
func SoLeitura(ctx context.Context) context.Context {
	return context.WithValue(ctx, chaveLeitura{}, true)
}

type Banco struct {
	nome string
	*pgx.Conn
}

type Bancos struct{ primario, replica Banco }

func (b Bancos) escolher(ctx context.Context) Banco {
	if so, _ := ctx.Value(chaveLeitura{}).(bool); so {
		return b.replica
	}
	return b.primario
}

// duas conexões ao mesmo banco fazem os dois papéis
func conectar(ctx context.Context, nome, ro string) Banco {
	cfg, err := pgx.ParseConfig(os.Getenv("DATABASE_URL"))
	check(err)
	cfg.RuntimeParams["default_transaction_read_only"] = ro
	conn, err := pgx.ConnectConfig(ctx, cfg)
	check(err)
	return Banco{nome, conn}
}

func main() {
	ctx := context.Background()
	b := Bancos{
		primario: conectar(ctx, "primário", "off"),
		replica:  conectar(ctx, "réplica", "on"),
	}
	_, err := b.primario.Exec(ctx, "CREATE TABLE pago (id int)")
	check(err)

	leitura := SoLeitura(ctx)
	fmt.Println("sem marca:", b.escolher(ctx).nome)
	fmt.Println("com marca:", b.escolher(leitura).nome)

	_, err = b.escolher(leitura).Exec(leitura,
		"UPDATE pago SET id = 1")
	var recusa *pgconn.PgError
	if errors.As(err, &recusa) {
		fmt.Println("UPDATE na réplica:", recusa.Message)
	}
}

func check(err error) {
	if err != nil {
		panic(err)
	}
}
```

```output
sem marca: primário
com marca: réplica
UPDATE na réplica: cannot execute UPDATE in a read-only transaction
```

```notes
28 = "A chave tem tipo próprio, não exportado: outro pacote não consegue usar a mesma."
38 = "Cada transação desta conexão já começa só leitura: o servidor recusa escritas."
```

```panel
kind = "list"
title = "Nos pools"
items = [
  "`default_transaction_read_only=on` nos parâmetros do pool da réplica: o banco recusa escrita por engano.",
  "`MaxConns` maior na réplica que no primário (20 contra 10): ela atende as leituras.",
  "Se o WAL traz a limpeza do VACUUM de linhas que uma consulta longa lê, a réplica espera `max_standby_streaming_delay` (30 s por padrão) e a cancela.",
]
```

## armadilha.go

{{quiz:c2-trap-3}}

## incidente-cadastro.log

{{quiz:c2-incident-3}}

# Réplica com Exposed: o banco vai na transaction {track=kotlin}

- Um Database por servidor: Database.connect uma vez para o primário e outra para a réplica.
- O argumento db de transaction diz onde o bloco roda; readOnly = true só marca o modo.
- O PostgreSQL recusa uma escrita numa transação somente leitura.
- Consulta longa na réplica pode ser cancelada pelo replay do WAL: relatório pesado vai para réplica própria.

## ideia.md

```md
# Dois Database, uma escolha
- O **Exposed** não escolhe o servidor por mim: guardo um `Database` para o **primário** e outro para a **réplica**.
- `transaction(db, ...)` diz em qual deles o bloco roda.
- `selectAll()` devolve um `Query`, que ainda aceita `where` e `orderBy`: não é a lista das linhas.
- Um `transaction` aninhado que não pede outro `db` reaproveita a conexão do de fora, como visto nas transações.
- `readOnly = true` pede ao **JDBC** (Java Database Connectivity) uma transação somente leitura; não escolhe servidor.
- Duas funções, `leitura` e `escrita`, deixam a escolha num lugar só.
- Quem não pediu leitura vai ao primário: errar para esse lado é só carga a mais.
- Leitura que precisa do que acabou de ser gravado não vai para a réplica.
```

## roteamento.kt

```kotlin
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.JdbcTransaction
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

// um PostgreSQL só faz os dois papéis: o
// application_name diz qual conexão respondeu
fun banco(nome: String): Database {
    val url = System.getenv("JDBC_DATABASE_URL")
    val sep = if ('?' in url) "&" else "?"
    val alvo = "$url${sep}ApplicationName=$nome"
    return Database.connect(alvo)
}

class Roteador(
    val primario: Database, val replica: Database,
) {
    fun <T> leitura(bloco: JdbcTransaction.() -> T): T =
        transaction(replica, readOnly = true) { bloco() }

    fun <T> escrita(bloco: JdbcTransaction.() -> T): T =
        transaction(primario) { bloco() }
}

fun JdbcTransaction.quemResponde() = exec(
    "SELECT current_setting('application_name')"
) { rs -> rs.next(); rs.getString(1) }

fun main() {
    val r = Roteador(banco("primario"), banco("replica"))
    println("leitura: " + r.leitura { quemResponde() })
    println("escrita: " + r.escrita { quemResponde() })

    r.escrita { exec("CREATE TABLE visita (n int)") }
    try {
        r.leitura {
            exec("INSERT INTO visita VALUES (1)")
        }
    } catch (e: Exception) {
        val msg = e.message!!.substringAfter("ERROR: ")
        println("recusado: " + msg.lines().first())
    }
}
```

```output
leitura: replica
escrita: primario
recusado: cannot execute INSERT in a read-only transaction
```

```notes
10 = "Só para o exemplo saber quem respondeu: cada conexão se apresenta com um nome."
18 = "O pgjdbc abre a transação como READ ONLY, e o banco recusa a escrita."
```

```panel
kind = "list"
title = "Nos pools"
items = [
  "`default_transaction_read_only=on` na réplica: o banco recusa escrita por engano.",
  "Pool da réplica maior que o do primário: ela leva as leituras.",
  "Se o WAL traz a limpeza do VACUUM de linhas que uma consulta longa lê, a réplica espera `max_standby_streaming_delay` (30 s por padrão) e a cancela.",
]
```

## armadilha.kt

{{quiz:c2-trap-5}}

## incidente-extrato.log

{{quiz:c2-incident-5}}

# Réplica no Rails: quem escolhe é o role {track=ruby}

- `connects_to` diz qual servidor atende a escrita e qual a leitura; `connected_to(role:)` troca durante um bloco.
- O middleware DatabaseSelector manda GET e HEAD à réplica, salvo logo depois de a sessão gravar.
- O papel de leitura recusa escrita com `ActiveRecord::ReadOnlyError`.
- Consulta longa na réplica pode ser cancelada pelo replay do WAL: relatório pesado vai para réplica própria.

## ideia.md

```md
# Dois papéis, uma escolha
- O `database.yml` descreve os dois servidores: `primary` e `replica`, esta com `replica: true`.
- `connects_to database: { writing: :primary, reading: :replica }` liga cada papel (**role**) a um servidor.
- `connected_to(role: :reading) { ... }` troca o papel enquanto o bloco roda.
- No papel de leitura, o Active Record recusa escritas.
- O **DatabaseSelector**, um middleware, escolhe por pedido HTTP (HyperText Transfer Protocol): GET e HEAD leem da réplica.
- A hora da última escrita fica na sessão: por 2 s depois dela, o GET lê do primário.
- Quem não pediu leitura vai ao primário: errar para esse lado é só carga a mais.
- `find_or_create_by!` procura uma linha e, se não achar, grava.
```

## roteamento.rb

```ruby
require "active_record"

# um banco só faz os dois papéis: o que muda é o nome da conexão
url = ENV.fetch("DATABASE_URL")
ENV["RAILS_ENV"] = "development"
ActiveRecord::Base.configurations = {
  "development" => {
    "primary" => { "url" => url, "application_name" => "primario" },
    "replica" => { "url" => url, "application_name" => "replica",
                   "replica" => true }
  }
}

class ApplicationRecord < ActiveRecord::Base
  self.abstract_class = true
  connects_to database: { writing: :primary, reading: :replica }
end

class Acesso < ApplicationRecord; end

def onde
  Acesso.with_connection do |conexao|
    conexao.select_value("SELECT current_setting('application_name')")
  end
end

Acesso.with_connection { it.create_table(:acessos) }

ActiveRecord::Base.connected_to(role: :reading) do
  puts "leitura: #{onde}"
end
puts "escrita: #{onde}"

begin
  ActiveRecord::Base.connected_to(role: :reading) { Acesso.create! }
rescue ActiveRecord::ReadOnlyError => e
  puts "recusado: #{e.class}"
end
```

```output
leitura: replica
escrita: primario
recusado: ActiveRecord::ReadOnlyError
```

```notes
8 = "Só para o exemplo saber quem respondeu: cada conexão se apresenta com um nome."
16 = "Liga os papéis aos servidores para esta classe e as que herdam dela."
35 = "Quem recusa é o próprio Active Record: o INSERT nem chega ao banco."
```

```panel
kind = "list"
title = "Nos pools"
items = [
  "`replica: true` tira a réplica das tarefas de esquema, como `db:migrate`.",
  "Pool da réplica maior que o do primário: ela leva as leituras.",
  "Cada `Thread.new` que consulta o banco pega a própria conexão do pool.",
  "Se o WAL traz a limpeza do VACUUM de linhas que uma consulta longa lê, a réplica espera `max_standby_streaming_delay` (30 s por padrão) e a cancela.",
]
```

## armadilha.rb

{{quiz:c2-trap-6}}

## incidente-recibo.log

{{quiz:c2-incident-6}}

# Quem confirma o COMMIT

- Assíncrona: COMMIT rápido, mas o failover pode promover uma réplica sem escritas que o cliente já viu confirmadas.
- Síncrona: nada se perde, mas toda escrita paga uma ida e volta, e se a réplica síncrona parar, as escritas param.
- Com ANY 1 de duas réplicas, uma lenta não trava o COMMIT; o atraso se mede no replay_lag do pg_stat_replication.

## ideia.md

```md
# Quando o líder diz "ok"
- **Assíncrona**: confirma sem esperar ninguém. Rápida, mas o failover perde o que não foi enviado.
- **Síncrona**: espera ao menos uma réplica. Nada se perde, mas toda escrita paga uma ida e volta.
- Se a réplica síncrona parar, as escritas param junto.
- `ANY 1 (replica_a, replica_b)`: qualquer uma das duas confirma.
- Réplicas de relatório seguem assíncronas.
```

```notes
3 = "Uma réplica síncrona lenta deixa todo COMMIT lento."
```

```panel
kind = "table"
title = "Modelos"
caption = "Multi-líder: escrita local por região, mas conflitos para resolver."
header = ["Modelo", "Ganha", "Paga"]
rows = [
  ["Líder-seguidor assíncrono", "escrita rápida; réplicas escalam leitura", "leitura velha; failover perde commits"],
  ["Líder-seguidor síncrono", "failover sem perda", "latência em toda escrita"],
  ["Sem líder (quórum)", "aguenta nós fora sem failover", "consistência ajustada; veremos no extra"],
]
```

## incidente-failover.log

{{quiz:c3-incident-1}}

## replicacao.sql

```sql
-- No primário: quanto cada réplica está atrás
SELECT application_name, state, sync_state,
       write_lag, flush_lag, replay_lag
FROM pg_stat_replication;

-- Na réplica: idade da última transação aplicada
SELECT now() - pg_last_xact_replay_timestamp()
       AS atraso;

-- Síncrona: o COMMIT espera uma das listadas
ALTER SYSTEM SET synchronous_standby_names =
  'ANY 1 (replica_a, replica_b)';
```

```notes
3 = "replay_lag: o número que um alerta deve olhar."
12 = "Uma das duas basta: uma réplica lenta não trava as escritas."
```

# A rede parte: CAP e PACELC

- Na partição, cada operação escolhe: consistência, agir como uma cópia só, ou disponibilidade, todo nó de pé responde.
- Partição não é opcional: a pergunta é o que o sistema faz durante ela. Consenso recusa no lado sem maioria.
- Last-write-wins converge o valor, mas não desfaz a venda dupla.
- PACELC: sem partição, consistência ainda custa latência. O rótulo é da operação, não do produto.

## ideia.md

```md
# CAP: quando a rede parte
- **CAP** (Consistency, Availability, Partition tolerance; Consistência, Disponibilidade, Tolerância a Partição): com a rede partida, cada operação escolhe C ou A.
- **C**: o sistema age como uma cópia só. Não é o C do ACID.
- **A**: todo nó de pé responde, mesmo sem falar com os outros.
- Partição não é opcional: cabos e zonas falham. A pergunta é o que o sistema faz durante ela.
- **Consenso** (Raft) escolhe C: o lado sem maioria recusa.
- **PACELC** (if Partition, Availability or Consistency, Else Latency or Consistency; com Partição, A ou C, senão Latência ou Consistência): fora da partição, consistência custa latência.
```

```notes
3 = "Linearizabilidade: toda leitura vê a última escrita confirmada."
```

```panel
kind = "text"
title = "Duas filiais, uma unidade"
caption = "PostgreSQL com réplica assíncrona e failover automático não é CP nem AP: o rótulo é da operação."
lines = [
  "A linha entre as filiais cai, e chega um cliente em cada uma.",
  "Vender sem confirmar arrisca vender duas vezes (A). Dizer \"volte depois\" perde a venda (C).",
]
```

## RedePartida.java

```java
import java.util.*;

public class RedePartida {
    static class No {
        final String nome;
        final char lado;
        int estoque = 1;
        long versao = 0;
        List<String> pedidos = new ArrayList<>();
        No(String nome, char lado) {
            this.nome = nome;
            this.lado = lado;
        }
    }

    final No n1 = new No("n1", 'A'),
        n2 = new No("n2", 'A'), n3 = new No("n3", 'B');
    final List<No> nos = List.of(n1, n2, n3);
    boolean partida = true;
    long relogio = 0;

    List<No> alcanca(char lado) {
        return nos.stream().filter(n ->
            !partida || n.lado == lado).toList();
    }

    // CP: toda escrita passa pelo líder (n1)
    String comprarCP(String cli, char lado) {
        if (partida && n1.lado != lado)
            return cli + ": ERRO, sem o líder";
        List<No> votos = alcanca(n1.lado);
        if (votos.size() < 2)
            return cli + ": ERRO, sem maioria";
        if (n1.estoque == 0)
            return cli + ": recusado, sem estoque";
        relogio++;
        for (No n : votos) {
            n.estoque--;
            n.versao = relogio;
            n.pedidos.add(cli);
        }
        return cli + ": OK, " + votos.size()
            + " de 3 réplicas";
    }

    // AP: a réplica local aceita sozinha
    String comprarAP(String cli, char lado) {
        No local = alcanca(lado).getFirst();
        if (local.estoque == 0)
            return cli + ": recusado, sem estoque";
        int novo = local.estoque - 1;
        relogio++;
        for (No n : alcanca(lado)) {
            n.estoque = novo;
            n.versao = relogio;
            n.pedidos.add(cli);
        }
        return cli + ": OK, só " + local.nome;
    }

    // religa: last-write-wins no valor,
    // união nos pedidos
    void religarAP() {
        partida = false;
        No maisNovo = nos.stream().max(Comparator
            .comparingLong(n -> n.versao)).get();
        var todos = new LinkedHashSet<String>();
        for (No n : nos) todos.addAll(n.pedidos);
        for (No n : nos) {
            n.estoque = maisNovo.estoque;
            n.versao = maisNovo.versao;
            n.pedidos = new ArrayList<>(todos);
        }
    }

    public static void main(String[] a) {
        System.out.println("== CP, rede partida");
        var cp = new RedePartida();
        System.out.println(cp.comprarCP("Ana", 'A'));
        System.out.println(cp.comprarCP("Bruno", 'B'));

        System.out.println("== AP, rede partida");
        var ap = new RedePartida();
        System.out.println(ap.comprarAP("Ana", 'A'));
        System.out.println(ap.comprarAP("Bruno", 'B'));
        ap.religarAP();
        for (No n : ap.nos)
            System.out.println(n.nome + ": estoque="
                + n.estoque + " v" + n.versao);
        System.out.println("vendidos: "
            + ap.n1.pedidos + " para 1 unidade");
    }
}
```

```output
== CP, rede partida
Ana: OK, 2 de 3 réplicas
Bruno: ERRO, sem o líder
== AP, rede partida
Ana: OK, só n1
Bruno: OK, só n3
n1: estoque=0 v2
n2: estoque=0 v2
n3: estoque=0 v2
vendidos: [Ana, Bruno] para 1 unidade
```

```notes
32 = "Maioria: 2 de 3. Sozinho, o n3 nunca a teria."
65 = "Last-write-wins escolhe um número; não conhece a regra do estoque."
90 = "As réplicas concordam, e o estrago está feito: 2 vendas confirmadas."
```

```kotlin name=rede_partida.kt
class No(val nome: String, val lado: Char) {
    var estoque = 1
    var versao = 0L
    var pedidos = mutableListOf<String>()
}

class RedePartida {
    val n1 = No("n1", 'A')
    val nos = listOf(n1, No("n2", 'A'), No("n3", 'B'))
    var partida = true
    var relogio = 0L

    fun alcanca(lado: Char) =
        nos.filter { !partida || it.lado == lado }

    // CP: toda escrita passa pelo líder (n1)
    fun comprarCP(cli: String, lado: Char): String {
        if (partida && n1.lado != lado)
            return "$cli: ERRO, sem o líder"
        val votos = alcanca(n1.lado)
        if (votos.size < 2)
            return "$cli: ERRO, sem maioria"
        if (n1.estoque == 0)
            return "$cli: recusado, sem estoque"
        relogio++
        for (n in votos) {
            n.estoque--
            n.versao = relogio
            n.pedidos += cli
        }
        return "$cli: OK, ${votos.size} de 3 réplicas"
    }

    // AP: a réplica local aceita sozinha
    fun comprarAP(cli: String, lado: Char): String {
        val local = alcanca(lado).first()
        if (local.estoque == 0)
            return "$cli: recusado, sem estoque"
        val novo = local.estoque - 1
        relogio++
        for (n in alcanca(lado)) {
            n.estoque = novo
            n.versao = relogio
            n.pedidos += cli
        }
        return "$cli: OK, só ${local.nome}"
    }

    // religa: last-write-wins no valor,
    // união nos pedidos
    fun religarAP() {
        partida = false
        val maisNovo = nos.maxBy { it.versao }
        val todos = nos.flatMap { it.pedidos }.distinct()
        for (n in nos) {
            n.estoque = maisNovo.estoque
            n.versao = maisNovo.versao
            n.pedidos = todos.toMutableList()
        }
    }
}

fun main() {
    println("== CP, rede partida")
    val cp = RedePartida()
    println(cp.comprarCP("Ana", 'A'))
    println(cp.comprarCP("Bruno", 'B'))

    println("== AP, rede partida")
    val ap = RedePartida()
    println(ap.comprarAP("Ana", 'A'))
    println(ap.comprarAP("Bruno", 'B'))
    ap.religarAP()
    for (n in ap.nos)
        println("${n.nome}: " +
            "estoque=${n.estoque} v${n.versao}")
    println("vendidos: ${ap.n1.pedidos} para 1 unidade")
}
```

```output
== CP, rede partida
Ana: OK, 2 de 3 réplicas
Bruno: ERRO, sem o líder
== AP, rede partida
Ana: OK, só n1
Bruno: OK, só n3
n1: estoque=0 v2
n2: estoque=0 v2
n3: estoque=0 v2
vendidos: [Ana, Bruno] para 1 unidade
```

```notes
21 = "Maioria: 2 de 3. Sozinho, o n3 nunca a teria."
53 = "Last-write-wins escolhe um número; não conhece a regra do estoque."
77 = "As réplicas concordam, e o estrago está feito: 2 vendas confirmadas."
```

```python name=rede_partida.py
class No:
    def __init__(self, nome, lado):
        self.nome, self.lado = nome, lado
        self.estoque, self.versao = 1, 0
        self.pedidos = []

class Rede:
    def __init__(self):
        self.nos = [No("n1", "A"),
                    No("n2", "A"), No("n3", "B")]
        self.partida = True
        self.relogio = 0

    def alcanca(self, lado):
        return [n for n in self.nos
                if not self.partida or n.lado == lado]

    # CP: toda escrita passa pelo líder (n1)
    def comprar_cp(self, cli, lado):
        lider = self.nos[0]
        if self.partida and lider.lado != lado:
            return cli + ": ERRO, sem o líder"
        votos = self.alcanca(lider.lado)
        if len(votos) < 2:
            return cli + ": ERRO, sem maioria"
        if lider.estoque == 0:
            return cli + ": recusado, sem estoque"
        self.relogio += 1
        for n in votos:
            n.estoque -= 1
            n.versao = self.relogio
            n.pedidos.append(cli)
        return f"{cli}: OK, {len(votos)} de 3 réplicas"

    # AP: a réplica local aceita sozinha
    def comprar_ap(self, cli, lado):
        local = self.alcanca(lado)[0]
        if local.estoque == 0:
            return cli + ": recusado, sem estoque"
        novo = local.estoque - 1
        self.relogio += 1
        for n in self.alcanca(lado):
            n.estoque, n.versao = novo, self.relogio
            n.pedidos.append(cli)
        return f"{cli}: OK, só {local.nome}"

    # religa: last-write-wins no valor,
    # união nos pedidos
    def religar_ap(self):
        self.partida = False
        recente = max(self.nos, key=lambda n: n.versao)
        todos = list(dict.fromkeys(
            p for n in self.nos for p in n.pedidos))
        for n in self.nos:
            n.estoque, n.versao = recente.estoque, recente.versao
            n.pedidos = list(todos)

print("== CP, rede partida")
cp = Rede()
print(cp.comprar_cp("Ana", "A"))
print(cp.comprar_cp("Bruno", "B"))

print("== AP, rede partida")
ap = Rede()
print(ap.comprar_ap("Ana", "A"))
print(ap.comprar_ap("Bruno", "B"))
ap.religar_ap()
for n in ap.nos:
    print(f"{n.nome}: estoque={n.estoque} v{n.versao}")
print("vendidos:", ap.nos[0].pedidos, "para 1 unidade")
```

```output
== CP, rede partida
Ana: OK, 2 de 3 réplicas
Bruno: ERRO, sem o líder
== AP, rede partida
Ana: OK, só n1
Bruno: OK, só n3
n1: estoque=0 v2
n2: estoque=0 v2
n3: estoque=0 v2
vendidos: ['Ana', 'Bruno'] para 1 unidade
```

```notes
24 = "Maioria: 2 de 3. Sozinho, o n3 nunca a teria."
51 = "Last-write-wins escolhe um número; não conhece a regra do estoque."
67 = "Depois de religar, as réplicas concordam, e o estrago está feito: 2 vendas confirmadas."
```

```typescript name=rede-partida.ts
type Lado = "A" | "B";

class No {
  estoque = 1;
  versao = 0;
  pedidos: string[] = [];
  nome: string;
  lado: Lado;
  constructor(nome: string, lado: Lado) {
    this.nome = nome;
    this.lado = lado;
  }
}

class Cluster {
  n1 = new No("n1", "A");
  n2 = new No("n2", "A");
  n3 = new No("n3", "B");
  nos = [this.n1, this.n2, this.n3];
  partida = true;
  relogio = 0;

  alcanca(lado: Lado) {
    return this.nos.filter(
      n => !this.partida || n.lado === lado);
  }

  // CP: toda escrita passa pelo líder (n1)
  comprarCP(cli: string, lado: Lado): string {
    if (this.partida && this.n1.lado !== lado)
      return `${cli}: ERRO, sem o líder`;
    const votos = this.alcanca(this.n1.lado);
    if (votos.length < 2)
      return `${cli}: ERRO, sem maioria`;
    if (this.n1.estoque === 0)
      return `${cli}: recusado, sem estoque`;
    this.relogio++;
    for (const n of votos) {
      n.estoque--;
      n.versao = this.relogio;
      n.pedidos.push(cli);
    }
    return `${cli}: OK, ${votos.length} de 3 réplicas`;
  }

  // AP: a réplica local aceita sozinha
  comprarAP(cli: string, lado: Lado): string {
    const local = this.alcanca(lado)[0];
    if (local.estoque === 0)
      return `${cli}: recusado, sem estoque`;
    const novo = local.estoque - 1;
    this.relogio++;
    for (const n of this.alcanca(lado)) {
      n.estoque = novo;
      n.versao = this.relogio;
      n.pedidos.push(cli);
    }
    return `${cli}: OK, só ${local.nome}`;
  }

  // religa: last-write-wins no valor,
  // união nos pedidos
  religarAP() {
    this.partida = false;
    const maisNovo = this.nos.reduce(
      (a, b) => (b.versao > a.versao ? b : a));
    const todos = new Set(
      this.nos.flatMap(n => n.pedidos));
    for (const n of this.nos) {
      n.estoque = maisNovo.estoque;
      n.versao = maisNovo.versao;
      n.pedidos = [...todos];
    }
  }
}

console.log("== CP, rede partida");
const cp = new Cluster();
console.log(cp.comprarCP("Ana", "A"));
console.log(cp.comprarCP("Bruno", "B"));

console.log("== AP, rede partida");
const ap = new Cluster();
console.log(ap.comprarAP("Ana", "A"));
console.log(ap.comprarAP("Bruno", "B"));
ap.religarAP();
for (const n of ap.nos)
  console.log(
    `${n.nome}: estoque=${n.estoque} v${n.versao}`);
console.log(
  `vendidos: [${ap.n1.pedidos.join(", ")}] para 1 unidade`);
```

```output
== CP, rede partida
Ana: OK, 2 de 3 réplicas
Bruno: ERRO, sem o líder
== AP, rede partida
Ana: OK, só n1
Bruno: OK, só n3
n1: estoque=0 v2
n2: estoque=0 v2
n3: estoque=0 v2
vendidos: [Ana, Bruno] para 1 unidade
```

```notes
33 = "Maioria: 2 de 3. Sozinho, o n3 nunca a teria."
65 = "Last-write-wins escolhe um número; não conhece a regra do estoque."
91 = "As réplicas concordam, e o estrago está feito: 2 vendas confirmadas."
```

```go name=rede_partida.go
package main

import (
	"cmp"
	"fmt"
	"slices"
)

type No struct {
	nome    string
	lado    byte
	estoque int
	versao  int
	pedidos []string
}

type Rede struct {
	nos     []*No
	partida bool
	relogio int
}

func nova() *Rede {
	r := &Rede{partida: true}
	for i, lado := range []byte("AAB") {
		r.nos = append(r.nos, &No{
			nome: fmt.Sprintf("n%d", i+1),
			lado: lado, estoque: 1,
		})
	}
	return r
}

func (r *Rede) alcanca(lado byte) []*No {
	var vistos []*No
	for _, n := range r.nos {
		if !r.partida || n.lado == lado {
			vistos = append(vistos, n)
		}
	}
	return vistos
}

// CP: toda escrita passa pelo líder (n1)
func (r *Rede) comprarCP(cli string, lado byte) string {
	lider := r.nos[0]
	if r.partida && lider.lado != lado {
		return cli + ": ERRO, sem o líder"
	}
	votos := r.alcanca(lider.lado)
	if len(votos) < 2 {
		return cli + ": ERRO, sem maioria"
	}
	if lider.estoque == 0 {
		return cli + ": recusado, sem estoque"
	}
	r.relogio++
	for _, n := range votos {
		n.estoque--
		n.versao = r.relogio
		n.pedidos = append(n.pedidos, cli)
	}
	return fmt.Sprintf("%s: OK, %d de 3 réplicas",
		cli, len(votos))
}

// AP: a réplica local aceita sozinha
func (r *Rede) comprarAP(cli string, lado byte) string {
	local := r.alcanca(lado)[0]
	if local.estoque == 0 {
		return cli + ": recusado, sem estoque"
	}
	novo := local.estoque - 1
	r.relogio++
	for _, n := range r.alcanca(lado) {
		n.estoque, n.versao = novo, r.relogio
		n.pedidos = append(n.pedidos, cli)
	}
	return cli + ": OK, só " + local.nome
}

// religa: last-write-wins no valor,
// união nos pedidos
func (r *Rede) religarAP() {
	r.partida = false
	maisNovo := *slices.MaxFunc(r.nos, func(a, b *No) int {
		return cmp.Compare(a.versao, b.versao)
	})
	var todos []string
	for _, n := range r.nos {
		for _, p := range n.pedidos {
			if !slices.Contains(todos, p) {
				todos = append(todos, p)
			}
		}
	}
	for _, n := range r.nos {
		n.estoque, n.versao = maisNovo.estoque, maisNovo.versao
		n.pedidos = slices.Clone(todos)
	}
}

func main() {
	fmt.Println("== CP, rede partida")
	cp := nova()
	fmt.Println(cp.comprarCP("Ana", 'A'))
	fmt.Println(cp.comprarCP("Bruno", 'B'))

	fmt.Println("== AP, rede partida")
	ap := nova()
	fmt.Println(ap.comprarAP("Ana", 'A'))
	fmt.Println(ap.comprarAP("Bruno", 'B'))
	ap.religarAP()
	for _, n := range ap.nos {
		fmt.Printf("%s: estoque=%d v%d\n",
			n.nome, n.estoque, n.versao)
	}
	fmt.Println("vendidos:", ap.nos[0].pedidos,
		"para 1 unidade")
}
```

```output
== CP, rede partida
Ana: OK, 2 de 3 réplicas
Bruno: ERRO, sem o líder
== AP, rede partida
Ana: OK, só n1
Bruno: OK, só n3
n1: estoque=0 v2
n2: estoque=0 v2
n3: estoque=0 v2
vendidos: [Ana Bruno] para 1 unidade
```

```notes
51 = "Maioria: 2 de 3. Sozinho, o n3 nunca a teria."
86 = "Last-write-wins escolhe um número; não conhece a regra do estoque."
118 = "As réplicas concordam, e o estrago está feito: 2 vendas confirmadas."
```

```ruby name=rede_partida.rb
No = Struct.new(:nome, :lado, :estoque, :versao, :pedidos)

class Cluster
  attr_reader :nos

  def initialize
    @nos = [["n1", :a], ["n2", :a], ["n3", :b]]
           .map { |nome, lado| No.new(nome, lado, 1, 0, []) }
    @partida = true
    @relogio = 0
  end

  # CP: toda escrita passa pelo líder (n1)
  def comprar_cp(cliente, lado)
    lider = nos.first
    return "#{cliente}: ERRO, sem o líder" if @partida && lider.lado != lado

    votos = alcanca(lider.lado)
    return "#{cliente}: ERRO, sem maioria" if votos.size < 2
    return "#{cliente}: recusado, sem estoque" if lider.estoque.zero?

    gravar(votos, lider.estoque - 1, cliente)
    "#{cliente}: OK, #{votos.size} de 3 réplicas"
  end

  # AP: a réplica local aceita sozinha
  def comprar_ap(cliente, lado)
    local = alcanca(lado).first
    return "#{cliente}: recusado, sem estoque" if local.estoque.zero?

    gravar(alcanca(lado), local.estoque - 1, cliente)
    "#{cliente}: OK, só #{local.nome}"
  end

  # religa: last-write-wins no valor, união nos pedidos
  def religar_ap
    @partida = false
    mais_novo = nos.max_by(&:versao)
    todos = nos.flat_map(&:pedidos).uniq
    nos.each do |no|
      no.estoque = mais_novo.estoque
      no.versao = mais_novo.versao
      no.pedidos = todos.dup
    end
  end

  private

  def alcanca(lado) = nos.select { !@partida || it.lado == lado }

  def gravar(replicas, estoque, cliente)
    @relogio += 1
    replicas.each do |no|
      no.estoque = estoque
      no.versao = @relogio
      no.pedidos << cliente
    end
  end
end

puts "== CP, rede partida"
cp = Cluster.new
puts cp.comprar_cp("Ana", :a)
puts cp.comprar_cp("Bruno", :b)

puts "== AP, rede partida"
ap = Cluster.new
puts ap.comprar_ap("Ana", :a)
puts ap.comprar_ap("Bruno", :b)
ap.religar_ap
ap.nos.each { puts "#{it.nome}: estoque=#{it.estoque} v#{it.versao}" }
puts "vendidos: [#{ap.nos.first.pedidos.join(", ")}] para 1 unidade"
```

```output
== CP, rede partida
Ana: OK, 2 de 3 réplicas
Bruno: ERRO, sem o líder
== AP, rede partida
Ana: OK, só n1
Bruno: OK, só n3
n1: estoque=0 v2
n2: estoque=0 v2
n3: estoque=0 v2
vendidos: [Ana, Bruno] para 1 unidade
```

```notes
19 = "Maioria de 3 réplicas são 2: com menos, o líder também recusa."
38 = "Last-write-wins escolhe um número: não conhece a regra do estoque."
72 = "As réplicas concordam, e o estrago já está feito."
```

## incidente-estoque.log

{{quiz:c4-incident-1}}

# Sharding: a chave que não se desfaz

- Réplica escala leitura; sharding divide as linhas quando o gargalo é escrita ou tamanho, e vem por último.
- A chave de shard é o campo da consulta mais frequente, para ela tocar um shard só.
- Hash % N move quase tudo quando N muda; o anel de hashing consistente move só a fatia do shard novo.

## ideia.md

```md
# Sharding: dividir as linhas
- Réplica escala leitura. Quando o gargalo é **escrita ou tamanho**, as linhas se dividem entre bancos: **sharding**.
- É o último recurso. Antes: índice, máquina maior, cache, réplicas, particionamento de tabela no mesmo banco.
- Com shards, JOIN entre shards, id único global e `@Transactional` que cruza shards deixam de ser de graça.
- A **chave de shard** é o campo da consulta mais frequente: em loja, `cliente_id`.
- **hash % N** espalha, mas mudar N move quase tudo: de 3 para 4, ~75%.
- **Hashing consistente**: o shard novo pega só a sua fatia do anel, ~1/N.
- Relatório que cruza shards sai de um banco analítico, alimentado por **CDC** (Change Data Capture, Captura de Mudanças de Dados).
```

```panel
kind = "table"
title = "Estratégias"
header = ["Estratégia", "Bom para", "Armadilha"]
rows = [
  ["Faixa", "varrer intervalos em ordem", "chave crescente põe toda escrita no último shard"],
  ["Hash", "espalhar a carga", "mudar N move quase tudo"],
  ["Hashing consistente", "adicionar shard movendo pouco", "precisa de nós virtuais para equilibrar"],
]
```

```panel
kind = "text"
track = "ruby"
title = "Rails"
lines = [
  "`transaction` vale para um banco só; shards: `connects_to` e `connected_to(shard:)`.",
]
```

## incidente-shard-mes.log

{{quiz:c5-incident-1}}

## HashRing.java

```java
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.*;

public class HashRing {
    final TreeMap<Long, String> anel = new TreeMap<>();
    final int virtuais;
    HashRing(int virtuais) { this.virtuais = virtuais; }

    void adicionar(String no) {
        for (int i = 0; i < virtuais; i++)
            anel.put(hash(no + "#" + i), no);
    }

    String noDa(String chave) {
        var cauda = anel.tailMap(hash(chave));
        return cauda.isEmpty()
            ? anel.firstEntry().getValue()
            : cauda.get(cauda.firstKey());
    }

    static long hash(String s) {
        try {
            byte[] b = s.getBytes(StandardCharsets.UTF_8);
            byte[] d = MessageDigest.getInstance("MD5")
                .digest(b);
            long h = 0;
            for (int i = 0; i < 8; i++)
                h = (h << 8) | (d[i] & 0xff);
            return h;
        } catch (Exception e) {
            throw new IllegalStateException(e);
        }
    }

    public static void main(String[] args) {
        int total = 100_000;
        String[] chaves = new String[total];
        for (int i = 0; i < total; i++)
            chaves[i] = codigo(i);
        var r = new HashRing(200);
        for (String n : List.of("shard-a",
                "shard-b", "shard-c")) r.adicionar(n);
        String[] antes = new String[total];
        for (int i = 0; i < total; i++)
            antes[i] = r.noDa(chaves[i]);

        r.adicionar("shard-d");
        int movidas = 0;
        for (int i = 0; i < total; i++)
            if (!r.noDa(chaves[i]).equals(antes[i]))
                movidas++;
        System.out.printf(Locale.ROOT,
            "anel (3 -> 4): %d mudaram (%.1f%%)%n",
            movidas, 100.0 * movidas / total);

        int mod = 0;
        for (String c : chaves) {
            long h = hash(c) & Long.MAX_VALUE;
            if (h % 3 != h % 4) mod++;
        }
        System.out.printf(Locale.ROOT,
            "hash %% N (3 -> 4): %d mudaram (%.1f%%)%n",
            mod, 100.0 * mod / total);
    }

    // chaves realistas: base62 de um contador
    static final String A = "0123456789abcdefghij"
        + "klmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    static String codigo(long n) {
        var sb = new StringBuilder();
        n += 1_000_000;
        while (n > 0) {
            sb.append(A.charAt((int) (n % 62)));
            n /= 62;
        }
        return sb.reverse().toString();
    }
}
```

```output
anel (3 -> 4): 21982 mudaram (22.0%)
hash % N (3 -> 4): 74768 mudaram (74.8%)
```

```notes
11 = "Cada nó ocupa vários pontos: a carga se equilibra."
16 = "Sentido horário: o 1º ponto ≥ h, o mesmo que `ceilingEntry(h)` (teto). `floorEntry` daria o anterior."
25 = "MD5 aqui só espalha, não é segurança."
60 = "Só fica quem tem h % 3 == h % 4: ~1 em 4."
```

```kotlin name=anel_hash.kt
import java.security.MessageDigest
import java.util.Locale

class AnelHash(private val virtuais: Int) {
    private val anel = sortedMapOf<Long, String>()

    fun adicionar(no: String) {
        repeat(virtuais) {
            anel[hash("$no#$it")] = no
        }
    }

    // sem ponto adiante, volta ao começo do anel
    fun noDa(chave: String): String =
        anel.tailMap(hash(chave)).values.firstOrNull()
            ?: anel.values.first()
}

fun hash(s: String): Long =
    MessageDigest.getInstance("MD5")
        .digest(s.toByteArray())
        .take(8)
        .fold(0L) { h, b ->
            (h shl 8) or (b.toLong() and 0xff)
        }

// chaves realistas: base62 de um contador
const val A = "0123456789abcdefghij" +
    "klmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"

fun codigo(n: Int): String =
    generateSequence(n + 1_000_000) { it / 62 }
        .takeWhile { it > 0 }
        .map { A[it % 62] }
        .joinToString("").reversed()

fun pct(n: Int, total: Int) =
    "%.1f".format(Locale.ROOT, 100.0 * n / total)

fun main() {
    val chaves = List(100_000, ::codigo)
    val r = AnelHash(virtuais = 200)
    listOf("shard-a", "shard-b", "shard-c")
        .forEach(r::adicionar)
    val antes = chaves.map(r::noDa)

    r.adicionar("shard-d")
    val movidas = chaves.indices
        .count { r.noDa(chaves[it]) != antes[it] }
    println("anel (3 -> 4): $movidas mudaram " +
        "(${pct(movidas, chaves.size)}%)")

    val mod = chaves.count {
        val h = hash(it) and Long.MAX_VALUE
        h % 3 != h % 4
    }
    println("hash % N (3 -> 4): $mod mudaram " +
        "(${pct(mod, chaves.size)}%)")
}
```

```output
anel (3 -> 4): 21982 mudaram (22.0%)
hash % N (3 -> 4): 74768 mudaram (74.8%)
```

```notes
8 = "Cada nó ocupa vários pontos: a carga se equilibra."
15 = "Sentido horário: o 1º ponto ≥ h. `tailMap` é a parte do mapa dali em diante."
20 = "MD5 aqui só espalha, não é segurança."
55 = "Só fica quem tem h % 3 == h % 4: ~1 em 4."
```

```python name=hash_ring.py
import hashlib
from bisect import bisect_left, insort

class Anel:
    def __init__(self, virtuais):
        self.virtuais = virtuais
        self.pontos, self.donos = [], {}

    def adicionar(self, no):
        for i in range(self.virtuais):
            h = hash_md5(f"{no}#{i}")
            insort(self.pontos, h)
            self.donos[h] = no

    def no_da(self, chave):
        i = bisect_left(self.pontos, hash_md5(chave))
        return self.donos[self.pontos[i % len(self.pontos)]]

# hash() muda a cada execução para str; o MD5 não
def hash_md5(s):
    return int.from_bytes(hashlib.md5(s.encode()).digest()[:8])

# chaves realistas: base62 de um contador
A = ("0123456789abcdefghij"
     "klmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ")

def codigo(n):
    n += 1_000_000
    letras = []
    while n > 0:
        n, resto = divmod(n, 62)
        letras.append(A[resto])
    return "".join(reversed(letras))

total = 100_000
chaves = [codigo(i) for i in range(total)]
r = Anel(200)
for no in ("shard-a", "shard-b", "shard-c"):
    r.adicionar(no)
antes = [r.no_da(c) for c in chaves]

r.adicionar("shard-d")
movidas = sum(r.no_da(c) != a for c, a in zip(chaves, antes))
print(f"anel (3 -> 4): {movidas} mudaram "
      f"({movidas / total:.1%})")

mod = sum(h % 3 != h % 4 for h in map(hash_md5, chaves))
print(f"hash % N (3 -> 4): {mod} mudaram ({mod / total:.1%})")
```

```output
anel (3 -> 4): 21982 mudaram (22.0%)
hash % N (3 -> 4): 75143 mudaram (75.1%)
```

```notes
16 = "Sentido horário: o 1º ponto maior ou igual ao hash."
47 = "Só fica quem tem h % 3 == h % 4: ~1 em 4."
```

```typescript name=hash-ring.ts
import { createHash } from "node:crypto";

// 8 primeiros bytes do MD5, como inteiro sem sinal
function hash(s: string): bigint {
  return createHash("md5").update(s).digest()
    .readBigUInt64BE(0);
}

class HashRing {
  // pontos ordenados pelo hash
  anel: [bigint, string][] = [];
  virtuais: number;
  constructor(virtuais: number) {
    this.virtuais = virtuais;
  }

  adicionar(no: string) {
    for (let i = 0; i < this.virtuais; i++)
      this.anel.push([hash(`${no}#${i}`), no]);
    this.anel.sort(([a], [b]) => (a < b ? -1 : 1));
  }

  noDa(chave: string): string {
    const h = hash(chave);
    let lo = 0, hi = this.anel.length;
    while (lo < hi) {
      const meio = (lo + hi) >> 1;
      if (this.anel[meio][0] < h) lo = meio + 1;
      else hi = meio;
    }
    return this.anel[lo % this.anel.length][1];
  }
}

// chaves realistas: base62 de um contador
const A = "0123456789abcdefghij"
  + "klmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
function codigo(n: number): string {
  let out = "";
  for (n += 1_000_000; n > 0; n = Math.floor(n / 62))
    out = A[n % 62] + out;
  return out;
}

const chaves = Array.from(
  { length: 100_000 }, (_, i) => codigo(i));
const r = new HashRing(200);
for (const n of ["shard-a", "shard-b", "shard-c"])
  r.adicionar(n);
const antes = chaves.map(c => r.noDa(c));

r.adicionar("shard-d");
const movidas = chaves.filter(
  (c, i) => r.noDa(c) !== antes[i]).length;
const pct = (n: number) =>
  (100 * n / chaves.length).toFixed(1);
console.log(
  `anel (3 -> 4): ${movidas} mudaram (${pct(movidas)}%)`);

const mod = chaves.filter(
  c => hash(c) % 3n !== hash(c) % 4n).length;
console.log(
  `hash % N (3 -> 4): ${mod} mudaram (${pct(mod)}%)`);
```

```output
anel (3 -> 4): 21982 mudaram (22.0%)
hash % N (3 -> 4): 75143 mudaram (75.1%)
```

```notes
19 = "Cada nó ocupa vários pontos: a carga se equilibra."
28 = "Busca binária do 1º ponto com hash igual ou depois de h, no sentido horário."
5 = "MD5 aqui só espalha, não é segurança."
61 = "Só fica quem tem h % 3 == h % 4: ~1 em 4."
```

```go name=anel_hash.go
package main

import (
	"crypto/md5"
	"encoding/binary"
	"fmt"
	"math"
	"slices"
)

type Anel struct {
	virtuais int
	pontos   []uint64
	donos    map[uint64]string
}

func (a *Anel) adicionar(no string) {
	for i := range a.virtuais {
		h := hash(fmt.Sprintf("%s#%d", no, i))
		a.pontos = append(a.pontos, h)
		a.donos[h] = no
	}
	slices.Sort(a.pontos)
}

func (a *Anel) noDe(chave string) string {
	i, _ := slices.BinarySearch(a.pontos, hash(chave))
	return a.donos[a.pontos[i%len(a.pontos)]]
}

func hash(s string) uint64 {
	d := md5.Sum([]byte(s))
	return binary.BigEndian.Uint64(d[:8])
}

func main() {
	const total = 100_000
	chaves := make([]string, total)
	for i := range chaves {
		chaves[i] = codigo(i)
	}
	a := &Anel{virtuais: 200, donos: map[uint64]string{}}
	for _, no := range []string{"shard-a",
		"shard-b", "shard-c"} {
		a.adicionar(no)
	}
	antes := make([]string, total)
	for i, c := range chaves {
		antes[i] = a.noDe(c)
	}

	a.adicionar("shard-d")
	mudou := 0
	for i, c := range chaves {
		if a.noDe(c) != antes[i] {
			mudou++
		}
	}
	fmt.Printf("anel (3 -> 4): %d mudaram (%.1f%%)\n",
		mudou, 100*float64(mudou)/total)

	mod := 0
	for _, c := range chaves {
		h := hash(c) & math.MaxInt64
		if h%3 != h%4 {
			mod++
		}
	}
	fmt.Printf("hash %% N (3 -> 4): %d mudaram (%.1f%%)\n",
		mod, 100*float64(mod)/total)
}

// chaves realistas: base62 de um contador
const alfabeto = "0123456789abcdefghij" +
	"klmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"

func codigo(n int) string {
	var b []byte
	for n += 1_000_000; n > 0; n /= 62 {
		b = append(b, alfabeto[n%62])
	}
	slices.Reverse(b)
	return string(b)
}
```

```output
anel (3 -> 4): 21982 mudaram (22.0%)
hash % N (3 -> 4): 74768 mudaram (74.8%)
```

```notes
18 = "Cada nó ocupa vários pontos: a carga se equilibra."
27 = "Sentido horário: o 1º ponto ≥ h. Depois do último, o `%` volta ao primeiro."
32 = "MD5 aqui só espalha, não é segurança."
65 = "Só fica h % 3 == h % 4: ~1 em 4."
```

```ruby name=anel_hash.rb
require "digest/md5"

class Anel
  def initialize(virtuais)
    @virtuais = virtuais
    @pontos = []
    @donos = {}
  end

  def adicionar(shard)
    @virtuais.times do |i|
      ponto = Anel.hash_de("#{shard}##{i}")
      @donos[ponto] = shard
    end
    @pontos = @donos.keys.sort
  end

  def no_da(chave)
    hash = Anel.hash_de(chave)
    indice = @pontos.bsearch_index { it >= hash } || 0
    @donos[@pontos[indice]]
  end

  # os 8 primeiros bytes do MD5, sem sinal
  def self.hash_de(texto) = Digest::MD5.digest(texto).unpack1("Q>")
end

# chaves realistas: base62 de um contador
ALFABETO = [*"0".."9", *"a".."z", *"A".."Z"].join.freeze

def codigo(numero)
  numero += 1_000_000
  letras = +""
  while numero.positive?
    numero, resto = numero.divmod(62)
    letras << ALFABETO[resto]
  end
  letras.reverse
end

total = 100_000
chaves = Array.new(total) { codigo(it) }
anel = Anel.new(200)
%w[shard-a shard-b shard-c].each { anel.adicionar(it) }
antes = chaves.map { anel.no_da(it) }

anel.adicionar("shard-d")
movidas = chaves.zip(antes).count { |chave, no| anel.no_da(chave) != no }
puts format("anel (3 -> 4): %<n>d mudaram (%<p>.1f%%)",
            n: movidas, p: 100.0 * movidas / total)

mod = chaves.count do |chave|
  hash = Anel.hash_de(chave)
  hash % 3 != hash % 4
end
puts format("hash %% N (3 -> 4): %<n>d mudaram (%<p>.1f%%)",
            n: mod, p: 100.0 * mod / total)
```

```output
anel (3 -> 4): 21982 mudaram (22.0%)
hash % N (3 -> 4): 75143 mudaram (75.1%)
```

```notes
20 = "O 1º ponto ≥ hash; sem nenhum, volta ao primeiro."
54 = "Só fica h % 3 == h % 4: ~1 em 4."
```

# Mais fundo: o que o entrevistador cava

- W + R > N faz a leitura cruzar a escrita, mas não é linearizável: leitura concorrente, relógio desalinhado e sloppy quorum quebram a conta.
- Split brain é o primário isolado que segue escrevendo; lease em consenso com TTL e fencing evitam.
- Monotonic reads: fixar o usuário numa réplica. Shards baratos de mudar: partições lógicas fixas. Ids: UUIDv7.

## quorum.md

```md
# Quórum: a conta e onde ela falha
- Sem líder, N=3, W=2, R=2: dois grupos de 2 em 3 sempre se cruzam.
- A leitura consulta ao menos uma réplica com a escrita; o cliente escolhe a versão mais nova.
- **W + R > N não é linearizável**:
- leitura concorrente com a escrita pode voltar no tempo;
- last-write-wins com relógio adiantado descarta em silêncio uma escrita mais nova;
- **sloppy quorum** grava fora dos N de sempre (hinted handoff) e desfaz a sobreposição.
```

```notes
3 = "O quórum não vota no valor certo: só garante que uma réplica com a escrita foi consultada."
```

```panel
kind = "table"
title = "Cassandra, 3 réplicas em cada um de 2 datacenters"
header = ["Nível", "Espera", "Consequência"]
rows = [
  ["LOCAL_QUORUM", "2 das 3 locais", "latência local; quem lê no outro datacenter pode não ver"],
  ["QUORUM", "4 de 6", "sobreposição entre regiões; paga a ida e volta"],
  ["EACH_QUORUM", "quórum em cada datacenter", "idem, mais estrito"],
]
```

```panel
kind = "table"
title = "PACELC com rótulos"
caption = "Banco configurável não tem rótulo fixo."
header = ["Banco", "Rótulo"]
rows = [
  ["Cassandra", "PA/EL"],
  ["Spanner", "PC/EC"],
  ["MongoDB", "depende: majority empurra a PC/EC; ler de secundários, a EL"],
]
```

## incidente-split-brain.log

{{quiz:c6-incident-1}}
