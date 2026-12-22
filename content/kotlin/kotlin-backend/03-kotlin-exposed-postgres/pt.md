+++
title = "Bancos de dados com Exposed e PostgreSQL"
npc = "Mestre Benício Tabela"
hello = [
  "Seja bem-vindo, viajante. Todo serviço desta terra guarda a memória num banco de dados, e uma consulta descuidada pode esvaziar o cofre.",
  "Vou lhe ensinar a abrir conexões com orçamento, a ler e escrever tabelas com o Exposed e a mudar dados de uma vez só ou não mudar nada.",
]
after = "Muito bem. Seu serviço agora pega conexões com cuidado, nunca cola entrada numa consulta e não deixa mudança pela metade."

[techniques.pool-size-is-a-budget]
name = "O pool é um orçamento"
desc = "Um pool tem um número fixo de conexões, e `connectionTimeout` limita a espera. Devolva cada conexão logo, para o próximo pedido não estourar o prazo."

[techniques.query-with-the-exposed-dsl]
name = "Consulte com a DSL do Exposed"
desc = "Um objeto `Table` dá nome às colunas, e `insert`, `selectAll().where { ... }` e `update` montam comandos tipados. Coluna ou tipo errado não compila."

[techniques.bind-values-never-paste]
name = "Passe valores como binds, nunca colados"
desc = "Um valor colado numa string SQL pode mudar a consulta, e isso é injeção de SQL. Envie os valores como binds, com `?` no JDBC ou pela DSL do Exposed, e o texto continua sendo só valor."

[techniques.one-transaction-one-change]
name = "Uma transação por mudança"
desc = "Uma mudança com vários comandos vai numa só `transaction { }`. Uma exceção desfaz tudo, e uma coluna anulável é um `T?` em Kotlin."
+++

# Conexões e o pool

- Abrir uma conexão custa tempo, então um pool mantém algumas abertas e as empresta.
- O pool tem um máximo, e `connectionTimeout` diz quanto um chamador espera.
- `Database.connect` entrega o pool ao Exposed.

## ideia.md

```md
# Conexões e o pool
- JDBC é como a JVM fala com um banco, por um driver.
- Abrir uma conexão leva tempo, então o `HikariCP` mantém algumas abertas num pool e as empresta. `maximumPoolSize` limita quantas existem.
- Com todas emprestadas, o próximo chamador espera. `connectionTimeout` diz por quanto tempo, e depois dele a chamada falha.
- Uma conexão volta ao pool com `close()`, ou quando o `use { }` termina.
- `Database.connect(pool)` diz ao Exposed qual pool usar.
- Compare com o Rust do Lambdaria: `crates/server/src/db.rs` abre um pool de no máximo 10 conexões e deixa quem pede esperar 5 segundos por uma (ADR 022).
- Veja a documentação do Exposed, "Get started with Exposed".
```

```notes
3 = "O tamanho do pool é um orçamento, não uma sugestão."
4 = "A espera tem limite, e depois dele a chamada falha."
5 = "Uma conexão que não é devolvida é uma que ninguém mais pode usar."
```

## piscina.kt

```kotlin
import com.zaxxer.hikari.HikariConfig
import com.zaxxer.hikari.HikariDataSource
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

fun main() {
    val config = HikariConfig().apply {
        jdbcUrl = System.getenv("JDBC_DATABASE_URL")
        maximumPoolSize = 3
    }
    HikariDataSource(config).use { piscina ->
        Database.connect(piscina)
        val resposta = transaction {
            exec("SELECT 41 + 1") { linhas ->
                linhas.next()
                linhas.getInt(1)
            }
        }
        println("resposta: $resposta")
        println("maximo do pool: ${piscina.maximumPoolSize}")
    }
}
```

```output
resposta: 42
maximo do pool: 3
```

```notes
9 = "O pool nunca guarda mais conexões que isto."
12 = "O Exposed agora pega suas conexões do pool."
13 = "Uma transação pega uma conexão e a devolve no fim."
```

## esgotada.kt

```kotlin
import com.zaxxer.hikari.HikariConfig
import com.zaxxer.hikari.HikariDataSource
import java.sql.SQLTransientConnectionException

fun main() {
    val config = HikariConfig().apply {
        jdbcUrl = System.getenv("JDBC_DATABASE_URL")
        maximumPoolSize = 2
        connectionTimeout = 250
    }
    HikariDataSource(config).use { piscina ->
        val primeira = piscina.connection
        val segunda = piscina.connection
        try {
            piscina.connection
        } catch (e: SQLTransientConnectionException) {
            println("terceira chamada falhou: ${e.message?.substringAfter("ms ")}")
        }
        primeira.close()
        piscina.connection.use { println("depois de devolver: ok") }
        segunda.close()
    }
}
```

```output
terceira chamada falhou: (total=2, active=2, idle=0, waiting=0)
depois de devolver: ok
```

```notes
13 = "As duas conexões do pool estão emprestadas agora."
15 = "O pool está vazio, então esta chamada espera e depois falha."
19 = "Devolver uma deixa o próximo chamador entrar."
```

## incidente-piscina.log

{{quiz:c1-incident-1}}

# Tabelas e a DSL do Exposed

- Um objeto `Table` descreve uma tabela, e cada `val` é uma coluna.
- `insert`, `selectAll().where { }` e `update` montam o SQL a partir de código tipado.
- Um nome de coluna ou um tipo errado não compila.

## ideia.md

```md
# Tabelas e a DSL do Exposed
- Um `object` que estende `Table` dá nome à tabela e às colunas: `integer`, `varchar`, `text`. `primaryKey` diz qual coluna identifica a linha.
- `SchemaUtils.create(Table)` cria a tabela se ela não existir. Serviços de verdade usam migrações para isso, como o capítulo 5 mostra.
- `Table.insert { it[coluna] = valor }` acrescenta uma linha. A coluna fixa o tipo, então uma `String` numa coluna `integer` não compila.
- `Table.selectAll().where { condição }` lê linhas. As condições usam nomes infixos como `eq`, `less` e `greaterEq`, e `and` as une.
- `linha[Table.coluna]` lê um valor com o tipo da própria coluna.
- `Table.update({ condição }) { it[coluna] = valor }` muda linhas e devolve quantas mudou. `deleteWhere` as remove.
- Toda chamada roda dentro de uma `transaction { }`, que os próximos capítulos explicam.
- Veja a documentação do Exposed, "Get started with Exposed".
```

```notes
2 = "A tabela é um objeto Kotlin, e as colunas são propriedades tipadas."
5 = "A condição é código tipado, não uma string."
7 = "Um update diz quantas linhas mudou."
```

## loja.kt

```kotlin
import org.jetbrains.exposed.v1.core.Table
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.SchemaUtils
import org.jetbrains.exposed.v1.jdbc.insert
import org.jetbrains.exposed.v1.jdbc.selectAll
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

object Pocoes : Table("pocoes") {
    val id = integer("id").autoIncrement()
    val nome = varchar("nome", 40)
    val preco = integer("preco")
    override val primaryKey = PrimaryKey(id)
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"), driver = "org.postgresql.Driver")
    transaction {
        SchemaUtils.create(Pocoes)
        for ((pocao, valor) in listOf("cura" to 12, "pressa" to 45, "mana" to 30)) {
            Pocoes.insert {
                it[nome] = pocao
                it[preco] = valor
            }
        }
        for (linha in Pocoes.selectAll().orderBy(Pocoes.preco)) {
            println("${linha[Pocoes.id]} ${linha[Pocoes.nome]} ${linha[Pocoes.preco]}")
        }
    }
}
```

```output
1 cura 12
3 mana 30
2 pressa 45
```

```notes
8 = "A tabela é um objeto Kotlin, e cada coluna é tipada."
20 = "Cada insert acrescenta uma linha."
25 = "As linhas voltam ordenadas por preço, não pela ordem de inserção."
```

## muda.kt

```kotlin
import org.jetbrains.exposed.v1.core.Table
import org.jetbrains.exposed.v1.core.eq
import org.jetbrains.exposed.v1.core.greaterEq
import org.jetbrains.exposed.v1.core.less
import org.jetbrains.exposed.v1.core.plus
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.SchemaUtils
import org.jetbrains.exposed.v1.jdbc.batchInsert
import org.jetbrains.exposed.v1.jdbc.deleteWhere
import org.jetbrains.exposed.v1.jdbc.selectAll
import org.jetbrains.exposed.v1.jdbc.transactions.transaction
import org.jetbrains.exposed.v1.jdbc.update

object Pocoes : Table("pocoes") {
    val id = integer("id").autoIncrement()
    val nome = varchar("nome", 40)
    val preco = integer("preco")
    override val primaryKey = PrimaryKey(id)
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"), driver = "org.postgresql.Driver")
    transaction {
        SchemaUtils.create(Pocoes)
        Pocoes.batchInsert(listOf("cura" to 12, "pressa" to 45, "mana" to 30)) { (pocao, custo) ->
            this[Pocoes.nome] = pocao
            this[Pocoes.preco] = custo
        }
        val subiu = Pocoes.update({ Pocoes.preco greaterEq 30 }) { it[preco] = preco + 5 }
        println("subiram: $subiu")
        val baratas = Pocoes.selectAll().where { Pocoes.preco less 20 }.map { it[Pocoes.nome] }
        println("baratas: $baratas")
        val removidas = Pocoes.deleteWhere { nome eq "mana" }
        println("removidas: $removidas")
    }
}
```

```output
subiram: 2
baratas: [cura]
removidas: 1
```

```notes
29 = "`update` devolve o número de linhas que mudou."
31 = "A condição é código tipado, então uma coluna errada não compila."
33 = "`deleteWhere` também diz quantas linhas removeu."
```

# Binds e injeção de SQL

- Uma string SQL montada com a entrada deixa a entrada mudar a consulta.
- Um bind envia o valor separado do texto, então ele é sempre só um valor.
- A DSL do Exposed sempre usa binds.

## ideia.md

```md
# Binds e injeção de SQL
- Se você cola a entrada numa string SQL com um template, o banco não distingue o seu texto do texto de quem digitou. As aspas da entrada viram parte da consulta.
- Isso é injeção de SQL. Uma entrada como `' OR '1'='1` transforma um filtro numa condição sempre verdadeira, e a consulta devolve linhas que deveria esconder.
- Um bind mantém os dois separados: o texto da consulta tem um `?`, e o valor viaja à parte. O banco nunca o lê como SQL.
- No JDBC puro, um `PreparedStatement` com `setString` faz o bind. Um `Statement` com template não faz.
- A DSL do Exposed faz o bind de todo valor que você dá a ela: `where { Pocoes.nome eq entrada }` é seguro por construção.
- Escapar aspas à mão não resolve. Faça o bind, sempre.
- Veja a documentação do Exposed, "Get started with Exposed".
```

```notes
3 = "A aspa da entrada encerra o texto cedo, e o resto roda como SQL."
4 = "O valor nunca vira parte do texto da consulta."
```

## colado.kt

```kotlin
import java.sql.DriverManager

fun main() {
    DriverManager.getConnection(System.getenv("JDBC_DATABASE_URL")).use { conexao ->
        conexao.createStatement().use { comando ->
            comando.execute("CREATE TABLE pocoes (nome TEXT, segredo BOOLEAN)")
            comando.execute("INSERT INTO pocoes VALUES ('cura', false), ('elixir', true)")
            val entrada = "' OR '1'='1"
            val sql = "SELECT nome FROM pocoes WHERE segredo = false AND nome = '$entrada'"
            println(sql)
            val linhas = comando.executeQuery(sql)
            while (linhas.next()) {
                println("achou: ${linhas.getString(1)}")
            }
        }
    }
}
```

```output
SELECT nome FROM pocoes WHERE segredo = false AND nome = '' OR '1'='1'
achou: cura
achou: elixir
```

```notes
9 = "A entrada é colada no texto da consulta."
11 = "O banco roda o texto inteiro, inclusive o que a entrada acrescentou."
```

## ligado.kt

```kotlin
import org.jetbrains.exposed.v1.core.Table
import org.jetbrains.exposed.v1.core.and
import org.jetbrains.exposed.v1.core.eq
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.SchemaUtils
import org.jetbrains.exposed.v1.jdbc.insert
import org.jetbrains.exposed.v1.jdbc.selectAll
import org.jetbrains.exposed.v1.jdbc.transactions.transaction
import java.sql.DriverManager

object Pocoes : Table("pocoes") {
    val nome = varchar("nome", 40)
    val segredo = bool("segredo")
}

fun main() {
    val url = System.getenv("JDBC_DATABASE_URL")
    val banco = Database.connect(url, driver = "org.postgresql.Driver")
    val entrada = "' OR '1'='1"
    transaction(banco) {
        SchemaUtils.create(Pocoes)
        Pocoes.insert { it[nome] = "cura"; it[segredo] = false }
        Pocoes.insert { it[nome] = "elixir"; it[segredo] = true }
        val achadas = Pocoes.selectAll().where { (Pocoes.segredo eq false) and (Pocoes.nome eq entrada) }
        println("dsl achou: ${achadas.map { it[Pocoes.nome] }}")
    }
    DriverManager.getConnection(url).use { conexao ->
        val sql = "SELECT nome FROM pocoes WHERE segredo = false AND nome = ?"
        conexao.prepareStatement(sql).use { comando ->
            comando.setString(1, entrada)
            val linhas = comando.executeQuery()
            println("jdbc achou: ${generateSequence { if (linhas.next()) linhas.getString(1) else null }.toList()}")
        }
    }
}
```

```output
dsl achou: []
jdbc achou: []
```

```notes
24 = "A DSL envia a entrada como um bind."
28 = "O `?` marca onde o valor entra."
30 = "O valor viaja separado do texto da consulta."
```

## armadilha-colado.kt

{{quiz:c3-trap-1}}

# Transações e colunas anuláveis

- Uma `transaction { }` faz commit quando termina e rollback quando lança.
- Sem uma, cada comando é uma mudança à parte.
- Uma coluna anulável é lida como um `T?`.

## ideia.md

```md
# Transações e colunas anuláveis
- Uma transação agrupa comandos numa só mudança: todos valem, ou nenhum.
- `transaction { }` no Exposed abre uma, faz commit quando o bloco termina e rollback se o bloco lança. A exceção segue então para quem chamou.
- O JDBC puro começa em modo auto-commit: cada comando é confirmado sozinho. Uma exceção entre dois comandos deixa o primeiro feito.
- Uma coluna anulável é declarada com `.nullable()`, e `linha[coluna]` é um `T?`. O compilador obriga você a tratar o `null`.
- Filtre por `null` com `isNull()`, nunca com `eq null`.
- Veja a documentação do Exposed, "Transactions".
```

```notes
3 = "Um throw dentro do bloco desfaz tudo o que o bloco escreveu."
4 = "Aqui cada comando já é uma mudança concluída."
5 = "O tipo de uma coluna anulável diz que o valor pode faltar."
```

## meia_escrita.kt

```kotlin
import java.sql.DriverManager

fun main() {
    val url = System.getenv("JDBC_DATABASE_URL")
    DriverManager.getConnection(url).use { conexao ->
        conexao.createStatement().use { comando ->
            comando.execute("CREATE TABLE contas (dono TEXT PRIMARY KEY, saldo INT)")
            comando.execute("INSERT INTO contas VALUES ('ana', 100), ('bruno', 100)")
            try {
                comando.executeUpdate("UPDATE contas SET saldo = saldo - 50 WHERE dono = 'ana'")
                throw IllegalStateException("banco fora do ar")
            } catch (e: IllegalStateException) {
                println("falhou: ${e.message}")
            }
            val linhas = comando.executeQuery("SELECT dono, saldo FROM contas ORDER BY dono")
            while (linhas.next()) {
                println("${linhas.getString(1)}=${linhas.getInt(2)}")
            }
        }
    }
}
```

```output
falhou: banco fora do ar
ana=50
bruno=100
```

```notes
10 = "Este update já foi confirmado sozinho."
11 = "A falha vem depois do débito e antes do crédito."
```

## atomica.kt

```kotlin
import org.jetbrains.exposed.v1.core.Table
import org.jetbrains.exposed.v1.core.eq
import org.jetbrains.exposed.v1.core.minus
import org.jetbrains.exposed.v1.core.plus
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.SchemaUtils
import org.jetbrains.exposed.v1.jdbc.insert
import org.jetbrains.exposed.v1.jdbc.selectAll
import org.jetbrains.exposed.v1.jdbc.transactions.transaction
import org.jetbrains.exposed.v1.jdbc.update

object Contas : Table("contas") {
    val dono = varchar("dono", 20)
    val saldo = integer("saldo")
    override val primaryKey = PrimaryKey(dono)
}

fun transferir(valor: Int, falhar: Boolean) = transaction {
    Contas.update({ Contas.dono eq "ana" }) { it[saldo] = saldo - valor }
    if (falhar) throw IllegalStateException("banco fora do ar")
    Contas.update({ Contas.dono eq "bruno" }) { it[saldo] = saldo + valor }
}

fun mostrar(rotulo: String) = transaction {
    val todas = Contas.selectAll().orderBy(Contas.dono).map { "${it[Contas.dono]}=${it[Contas.saldo]}" }
    println("$rotulo: $todas")
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"), driver = "org.postgresql.Driver")
    transaction {
        SchemaUtils.create(Contas)
        Contas.insert { it[dono] = "ana"; it[saldo] = 100 }
        Contas.insert { it[dono] = "bruno"; it[saldo] = 100 }
    }
    try {
        transferir(50, falhar = true)
    } catch (e: IllegalStateException) {
        println("falhou: ${e.message}")
    }
    mostrar("depois da falha")
    transferir(50, falhar = false)
    mostrar("depois do sucesso")
}
```

```output
falhou: banco fora do ar
depois da falha: [ana=100, bruno=100]
depois do sucesso: [ana=50, bruno=150]
```

```notes
18 = "Os dois updates pertencem a uma só transação."
20 = "Um throw aqui desfaz o débito acima."
```

## nulavel.kt

```kotlin
import org.jetbrains.exposed.v1.core.Table
import org.jetbrains.exposed.v1.core.isNull
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.SchemaUtils
import org.jetbrains.exposed.v1.jdbc.insert
import org.jetbrains.exposed.v1.jdbc.selectAll
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

object Pocoes : Table("pocoes") {
    val nome = varchar("nome", 40)
    val nota = text("nota").nullable()
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"), driver = "org.postgresql.Driver")
    transaction {
        SchemaUtils.create(Pocoes)
        Pocoes.insert { it[nome] = "cura"; it[nota] = "vermelha, doce" }
        Pocoes.insert { it[nome] = "mana" }
        for (linha in Pocoes.selectAll().orderBy(Pocoes.nome)) {
            val nota: String? = linha[Pocoes.nota]
            println("${linha[Pocoes.nome]}: ${nota ?: "(sem nota)"}")
        }
        val semNota = Pocoes.selectAll().where { Pocoes.nota.isNull() }.count()
        println("sem nota: $semNota")
    }
}
```

```output
cura: vermelha, doce
mana: (sem nota)
sem nota: 1
```

```notes
11 = "`nullable()` faz a coluna ser um `String?` em Kotlin."
21 = "O valor pode ser `null`, e o tipo diz isso."
24 = "`isNull()` é o filtro para um valor ausente."
```

## incidente-meia.log

{{quiz:c4-incident-1}}

# Extra: migrações e a consulta N+1

- Uma migração é um script SQL versionado, aplicado uma vez e em ordem.
- O problema N+1 é uma consulta para a lista e mais uma por item.
- Um join responde à mesma pergunta num só comando.

## ideia.md

```md
# Extra: migrações e a consulta N+1
- `SchemaUtils.create` serve para uma lição. Um serviço muda o esquema com o tempo, então guarda scripts SQL numerados e aplica cada um uma vez, em ordem.
- Uma tabela pequena, como `schema_version`, registra quais versões já rodaram. Uma nova execução aplica só as que faltam, então rodar duas vezes não muda nada.
- Nunca edite um script que já rodou em algum lugar. Acrescente uma versão nova.
- Compare com o Rust do Lambdaria: `crates/server/migrations/` tem arquivos numerados, e `db.rs` aplica os que o banco ainda não tem (ADR 022).
- A consulta N+1: você lê uma lista de lojas e depois faz mais uma consulta por loja para ler suas poções. Cem lojas fazem 101 comandos.
- Um join lê as lojas e suas poções num só comando. Conte os comandos, não as linhas de código.
- A camada DAO do Exposed tem a mesma armadilha quando uma propriedade carrega as linhas relacionadas uma entidade por vez. Essa camada não está no runner desta lição, mas a correção é a mesma: carregue as linhas relacionadas juntas.
- Veja a documentação do Exposed, "Get started with Exposed".
```

```notes
3 = "A tabela de versões é o que torna inofensiva a segunda execução."
6 = "O custo é o número de comandos, não o tamanho do laço."
```

## migracoes.kt

```kotlin
import java.sql.Connection
import java.sql.DriverManager

val migracoes = listOf(
    1 to "CREATE TABLE pocoes (id SERIAL PRIMARY KEY, nome TEXT NOT NULL)",
    2 to "ALTER TABLE pocoes ADD COLUMN preco INT NOT NULL DEFAULT 10",
    3 to "INSERT INTO pocoes (nome) VALUES ('cura'), ('mana')",
)

fun migrar(conexao: Connection): List<Int> {
    conexao.createStatement().use {
        it.execute("CREATE TABLE IF NOT EXISTS schema_version (versao INT PRIMARY KEY)")
    }
    val feitas = mutableSetOf<Int>()
    conexao.createStatement().use { comando ->
        val linhas = comando.executeQuery("SELECT versao FROM schema_version")
        while (linhas.next()) feitas += linhas.getInt(1)
    }
    val aplicadas = mutableListOf<Int>()
    for ((versao, script) in migracoes.sortedBy { it.first }) {
        if (versao in feitas) continue
        conexao.autoCommit = false
        conexao.createStatement().use { it.execute(script) }
        conexao.prepareStatement("INSERT INTO schema_version VALUES (?)").use {
            it.setInt(1, versao)
            it.executeUpdate()
        }
        conexao.commit()
        conexao.autoCommit = true
        aplicadas += versao
    }
    return aplicadas
}

fun main() {
    DriverManager.getConnection(System.getenv("JDBC_DATABASE_URL")).use { conexao ->
        println("primeira execucao aplicou: ${migrar(conexao)}")
        println("segunda execucao aplicou: ${migrar(conexao)}")
        conexao.createStatement().use { comando ->
            val linhas = comando.executeQuery("SELECT nome, preco FROM pocoes ORDER BY nome")
            while (linhas.next()) println("${linhas.getString(1)} ${linhas.getInt(2)}")
        }
    }
}
```

```output
primeira execucao aplicou: [1, 2, 3]
segunda execucao aplicou: []
cura 10
mana 10
```

```notes
4 = "Cada versão é um script que roda uma vez."
21 = "Uma versão que já rodou é pulada."
28 = "O script e o registro da versão são confirmados juntos."
```

## n_mais_um.kt

```kotlin
import org.jetbrains.exposed.v1.core.Table
import org.jetbrains.exposed.v1.core.eq
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.SchemaUtils
import org.jetbrains.exposed.v1.jdbc.insert
import org.jetbrains.exposed.v1.jdbc.selectAll
import org.jetbrains.exposed.v1.jdbc.transactions.transaction
import org.jetbrains.exposed.v1.jdbc.transactions.TransactionManager

object Lojas : Table("lojas") {
    val id = integer("id").autoIncrement()
    val nome = varchar("nome", 20)
    override val primaryKey = PrimaryKey(id)
}

object Pocoes : Table("pocoes") {
    val id = integer("id").autoIncrement()
    val lojaId = reference("loja_id", Lojas.id)
    val nome = varchar("nome", 20)
    override val primaryKey = PrimaryKey(id)
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"), driver = "org.postgresql.Driver")
    transaction {
        SchemaUtils.create(Lojas, Pocoes)
        for (nomeLoja in listOf("norte", "sul", "leste")) {
            val loja = Lojas.insert { it[nome] = nomeLoja }[Lojas.id]
            for (n in 1..2) Pocoes.insert { it[lojaId] = loja; it[nome] = "$nomeLoja-$n" }
        }
        val inicio = TransactionManager.current().statementCount
        var total = 0
        for (loja in Lojas.selectAll()) {
            total += Pocoes.selectAll().where { Pocoes.lojaId eq loja[Lojas.id] }.count().toInt()
        }
        println("um a um: $total pocoes, comandos: ${TransactionManager.current().statementCount - inicio}")
        val antes = TransactionManager.current().statementCount
        val juntas = (Lojas innerJoin Pocoes).selectAll().count()
        println("join: $juntas pocoes, comandos: ${TransactionManager.current().statementCount - antes}")
    }
}
```

```output
um a um: 6 pocoes, comandos: 4
join: 6 pocoes, comandos: 1
```

```notes
33 = "Uma consulta para as lojas e mais uma para cada uma delas."
38 = "Um join lê as duas tabelas num só comando."
```

## incidente-migracao.log

{{quiz:c5-incident-1}}
