+++
title = "sqlx e PostgreSQL"
npc = "Mestra Helena Comporta"
hello = [
  "Bem-vindo à Eclusa. Aqui poucas comportas deixam passar muitos barcos, cada barco volta por onde veio, e uma travessia só vale quando chega do outro lado.",
  "Hoje você aprende a abrir o pool, a passar valores sem colá-los no SQL, a ler linhas em structs, a tratar `NULL` e a mudar várias coisas numa transação só.",
]
after = "Boa travessia. Cada valor foi amarrado, cada mudança passou inteira ou voltou inteira, e nenhuma comporta ficou presa."

[techniques.bind-never-paste]
name = "Amarre o valor, nunca cole"
desc = "Entrada de fora vai para a consulta por `.bind` e `$1`, nunca por `format!` dentro do texto SQL. O valor amarrado é só dado, e o texto da consulta não muda com ele."

[techniques.null-column-is-option]
name = "Coluna com `NULL` é `Option`"
desc = "Se a coluna aceita `NULL`, o campo do struct é `Option<T>`. Com um `T` puro, a leitura falha em tempo de execução, quando a linha com `NULL` chega."

[techniques.one-transaction-per-change]
name = "Uma transação por mudança"
desc = "Uma mudança que usa vários comandos roda dentro de uma transação, com `commit` no fim. Um retorno antecipado ou um pânico larga a transação, e o rollback desfaz tudo."

[techniques.pool-is-a-budget]
name = "O pool é um orçamento"
desc = "O pool tem um número fixo de conexões, e `acquire_timeout` limita a espera. Devolva a conexão logo, sem segurá-la durante trabalho lento, para o pedido seguinte não estourar o prazo."
+++

# Pool, `query` e buscas

- O pool abre poucas conexões e as empresta a cada consulta.
- `execute` roda um comando, e `fetch_*` traz linhas.
- Cada busca diz "nenhuma linha" a seu modo.

## ideia.md

```md
# Pool, `query` e buscas
- Abrir uma conexão custa tempo, então o `PgPool` mantém algumas abertas e as empresta a cada consulta. `max_connections` limita quantas existem.
- Com todas em uso, quem pede espera. `acquire_timeout` diz por quanto tempo, e depois dele o pedido falha com um erro de pool.
- `sqlx::query("...")` só monta o comando. Nada roda até o `.await` de um método final, como `execute`.
- `fetch_all` devolve todas as linhas num `Vec`. `fetch_one` devolve exatamente uma e dá `RowNotFound` se não há. `fetch_optional` devolve um `Option`, e zero linhas é resposta normal.
- Veja no Lambdaria: `connect` em `crates/server/src/db.rs` limita o pool a 10 conexões e a espera a 5 segundos.
- Veja o Rust Book, cap. 9 e 17.
```

## pool_e_linhas.rs

```rust
use std::time::Duration;

use sqlx::Row;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new()
        .max_connections(3)
        .acquire_timeout(Duration::from_secs(2))
        .connect(&url)
        .await?;
    sqlx::query("CREATE TABLE lampioes (id BIGINT PRIMARY KEY, nome TEXT NOT NULL, oleo_ml INT NOT NULL)")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO lampioes VALUES (1, 'cais norte', 400), (2, 'recife', 250)")
        .execute(&pool)
        .await?;
    let linha = sqlx::query("SELECT count(*) AS total FROM lampioes")
        .fetch_one(&pool)
        .await?;
    let total: i64 = linha.get("total");
    println!("lampioes: {total}");
    Ok(())
}
```

```output
lampioes: 2
```

```notes
10 = "O pool nunca abre mais de 3 conexões ao mesmo tempo."
11 = "Quem acha as 3 ocupadas espera no máximo 2 segundos e depois recebe um erro."
17 = "`execute` roda um comando que não traz linhas."
21 = "`fetch_one` espera exatamente uma linha. `count(*)` sempre dá uma."
23 = "`get` nomeia a coluna e o tipo Rust. Um erro aí dá pânico, e `try_get` devolve um `Result`."
```

## formas_de_busca.rs

```rust
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    sqlx::query("CREATE TABLE lampioes (id BIGINT PRIMARY KEY, nome TEXT NOT NULL)")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO lampioes VALUES (1, 'cais norte'), (2, 'recife'), (3, 'moinho velho')")
        .execute(&pool)
        .await?;

    let todas = sqlx::query("SELECT nome FROM lampioes ORDER BY id")
        .fetch_all(&pool)
        .await?;
    println!("todas: {} linhas", todas.len());

    let talvez = sqlx::query("SELECT nome FROM lampioes WHERE id = 99")
        .fetch_optional(&pool)
        .await?;
    println!("opcional tem linha: {}", talvez.is_some());

    let estrita = sqlx::query("SELECT nome FROM lampioes WHERE id = 99")
        .fetch_one(&pool)
        .await;
    if let Err(erro) = estrita {
        println!("fetch_one: {erro}");
    }
    Ok(())
}
```

```output
todas: 3 linhas
opcional tem linha: false
fetch_one: no rows returned by a query that expected to return at least one row
```

```notes
15 = "`fetch_all` traz todas as linhas, na ordem que a consulta pediu."
20 = "`fetch_optional` transforma \"nenhuma linha\" em `None`. Sem erro."
24 = "A mesma consulta com `fetch_one` falha, porque prometeu pelo menos uma linha."
```

## incidente-fila-do-pool.log

{{quiz:c1-incident-1}}

# Binds e injeção de SQL

- Um valor colado no texto SQL pode virar parte do comando.
- Um bind manda o valor por fora, e o texto só tem `$1`, `$2`.
- Desde o sqlx 0.9, `query` só aceita texto literal sem um aval explícito.

## ideia.md

```md
# Binds e injeção de SQL
- Quando `format!` põe um valor no texto da consulta, o banco recebe tudo como SQL e não distingue o que o programador escreveu do que veio de fora. Uma aspa ou um `OR` na entrada muda o comando. Isso é injeção de SQL.
- Um bind separa os dois: o texto traz `$1`, `$2`, e `.bind(valor)` manda o valor por outro caminho. Ele chega como dado, seja qual for o conteúdo.
- Os buracos são numerados, e a ordem dos `.bind` segue a numeração. Bind vale para valores, não para nome de tabela ou de coluna.
- O sqlx 0.9 só aceita um `&'static str` em `query`. Para passar um `String` montado na hora é preciso embrulhá-lo em `AssertSqlSafe`, que diz "eu conferi este texto". Num código que você lê, esse nome é o sinal para olhar com atenção.
- Para filtros que mudam de forma, o `QueryBuilder` junta texto e binds sem colar valores.
- Veja no Lambdaria: as consultas de `crates/server/src/db.rs` são literais, menos a de `SET LOCAL statement_timeout`, montada com um número e passada com `AssertSqlSafe`, e o ADR 022 fala de como o servidor usa o sqlx.
- Veja o Rust Book, cap. 9.
```

## valor_amarrado.rs

```rust
use sqlx::Row;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    sqlx::query("CREATE TABLE lampioes (id BIGINT PRIMARY KEY, nome TEXT NOT NULL, oleo_ml INT NOT NULL)")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO lampioes (id, nome, oleo_ml) VALUES ($1, $2, $3)")
        .bind(7_i64)
        .bind("Enseada d'Mara")
        .bind(300_i32)
        .execute(&pool)
        .await?;
    let linha = sqlx::query("SELECT oleo_ml FROM lampioes WHERE nome = $1")
        .bind("Enseada d'Mara")
        .fetch_one(&pool)
        .await?;
    println!("oleo: {}", linha.get::<i32, _>("oleo_ml"));
    Ok(())
}
```

```output
oleo: 300
```

```notes
11 = "O texto só tem buracos, de `$1` a `$3`. Os valores viajam à parte."
13 = "O apóstrofo no nome não pede cuidado: um valor amarrado é dado, nunca SQL."
17 = "O mesmo buraco serve num filtro."
```

## filtro_colado.rs

```rust
use sqlx::AssertSqlSafe;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    sqlx::query("CREATE TABLE lampioes (id BIGINT PRIMARY KEY, nome TEXT NOT NULL)")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO lampioes VALUES (1, 'cais norte'), (2, 'recife'), (3, 'moinho velho')")
        .execute(&pool)
        .await?;

    let procurado = "nenhum' OR 'a' = 'a";
    let colado = format!("SELECT nome FROM lampioes WHERE nome = '{procurado}'");
    println!("{colado}");
    let vazou = sqlx::query(AssertSqlSafe(colado)).fetch_all(&pool).await?;
    println!("colado: {} linhas", vazou.len());

    let amarrado = sqlx::query("SELECT nome FROM lampioes WHERE nome = $1")
        .bind(procurado)
        .fetch_all(&pool)
        .await?;
    println!("amarrado: {} linhas", amarrado.len());
    Ok(())
}
```

```output
SELECT nome FROM lampioes WHERE nome = 'nenhum' OR 'a' = 'a'
colado: 3 linhas
amarrado: 0 linhas
```

```notes
16 = "`format!` põe a entrada dentro do texto SQL, então a aspa dela fecha a string e o `OR` vira parte do comando."
18 = "`AssertSqlSafe` diz ao sqlx \"eu conferi este texto\". Aqui serve só para mostrar o estrago."
21 = "Com bind, a mesma entrada é só um nome que não casa com nada."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# `query_as`, `FromRow` e `NULL`

- `query_as` converte cada linha num struct com `FromRow`.
- O tipo do campo tem de combinar com a coluna.
- Coluna que aceita `NULL` pede `Option<T>`.

## ideia.md

```md
# `query_as`, `FromRow` e `NULL`
- `query_as::<_, T>("...")` roda a consulta e converte cada linha num `T`. Com `#[derive(sqlx::FromRow)]`, cada campo do struct é ligado à coluna de mesmo nome.
- O tipo do campo combina com o da coluna: `BIGINT` é `i64`, `INT` é `i32`, `TEXT` é `String`, `BOOLEAN` é `bool`.
- Uma coluna que aceita `NULL`, como o cupom que nem todo pedido tem, vira `Option<T>`. Um `String` num campo cuja linha tem `NULL` compila e a consulta roda, mas a leitura falha no instante em que essa linha chega.
- A conferência é feita na execução, então um nome de coluna errado ou um tipo diferente só aparece quando a consulta roda. Cada consulta precisa de um teste que a rode.
- Liste as colunas em vez de `SELECT *`: o struct deixa de depender de colunas que alguém acrescente à tabela depois.
- Veja o Rust Book, cap. 9.
```

## linha_para_struct.rs

```rust
use sqlx::FromRow;
use sqlx::postgres::PgPoolOptions;

#[derive(Debug, FromRow)]
struct Lampiao {
    id: i64,
    nome: String,
    guardiao: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    sqlx::query("CREATE TABLE lampioes (id BIGINT PRIMARY KEY, nome TEXT NOT NULL, guardiao TEXT)")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO lampioes VALUES (1, 'cais norte', 'Ines'), (2, 'recife', NULL)")
        .execute(&pool)
        .await?;

    let linhas: Vec<Lampiao> = sqlx::query_as("SELECT id, nome, guardiao FROM lampioes ORDER BY id")
        .fetch_all(&pool)
        .await?;
    for lampiao in &linhas {
        println!("{lampiao:?}");
    }
    let sem_guardiao = linhas.iter().filter(|lampiao| lampiao.guardiao.is_none()).count();
    println!("sem guardiao: {sem_guardiao}");
    Ok(())
}
```

```output
Lampiao { id: 1, nome: "cais norte", guardiao: Some("Ines") }
Lampiao { id: 2, nome: "recife", guardiao: None }
sem guardiao: 1
```

```notes
4 = "`FromRow` liga cada campo à coluna de mesmo nome."
8 = "A coluna aceita `NULL`, então o campo é um `Option`."
22 = "`query_as` monta um `Lampiao` por linha. As colunas vêm listadas por nome, sem `*`."
28 = "O `NULL` voltou como `None`, um valor comum para testar."
```

## nulo_inesperado.rs

```rust
use sqlx::FromRow;
use sqlx::postgres::PgPoolOptions;

#[derive(Debug, FromRow)]
struct Lampiao {
    id: i64,
    guardiao: String,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    sqlx::query("CREATE TABLE lampioes (id BIGINT PRIMARY KEY, guardiao TEXT)")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO lampioes VALUES (1, 'Ines'), (2, NULL)")
        .execute(&pool)
        .await?;

    let resultado: Result<Vec<Lampiao>, sqlx::Error> =
        sqlx::query_as("SELECT id, guardiao FROM lampioes ORDER BY id")
            .fetch_all(&pool)
            .await;
    match resultado {
        Ok(linhas) => println!("{} linhas", linhas.len()),
        Err(erro) => println!("falhou: {erro}"),
    }
    Ok(())
}
```

```output
falhou: error occurred while decoding column "guardiao": unexpected null; try decoding as an `Option`
```

```notes
7 = "O campo diz que o valor sempre existe, mas a coluna não garante isso."
17 = "A segunda linha não tem guardião."
27 = "Compilou e a consulta rodou. O descompasso só aparece ao ler as linhas."
```

## incidente-lista-de-marujos.log

{{quiz:c3-incident-1}}

# Transações: `begin`, `commit` e rollback

- Sem transação, cada comando é confirmado sozinho.
- `begin` abre a transação, e `commit` a confirma de uma vez.
- Uma transação largada sem `commit` é desfeita.

## ideia.md

```md
# Transações: `begin`, `commit` e rollback
- Sem transação, cada comando é confirmado assim que roda. Dois `UPDATE` seguidos são duas mudanças independentes, e uma falha no segundo deixa o primeiro gravado.
- `pool.begin().await?` pega uma conexão e abre a transação. Cada comando passa `&mut *tx` no lugar do pool, para todos irem pela mesma conexão.
- `tx.commit().await?` confirma tudo de uma vez. Se `tx` sai de escopo sem commit, por um `?` que retorna cedo ou por um pânico, o `Drop` faz o rollback e nada do feito ali permanece. `tx.rollback()` desfaz de propósito.
- A transação segura uma conexão do pool enquanto vive, então trabalho lento, como uma chamada de rede, não fica aberto lá dentro.
- Veja o Rust Book, cap. 17.
```

## commit_ou_queda.rs

```rust
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

async fn oleo(pool: &PgPool) -> Result<i32, sqlx::Error> {
    sqlx::query_scalar("SELECT oleo_ml FROM lampioes WHERE id = 1")
        .fetch_one(pool)
        .await
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    sqlx::query("CREATE TABLE lampioes (id BIGINT PRIMARY KEY, oleo_ml INT NOT NULL)")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO lampioes VALUES (1, 400)")
        .execute(&pool)
        .await?;

    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE lampioes SET oleo_ml = oleo_ml - 100 WHERE id = 1")
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    println!("depois do commit: {}", oleo(&pool).await?);

    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE lampioes SET oleo_ml = oleo_ml - 150 WHERE id = 1")
        .execute(&mut *tx)
        .await?;
    drop(tx);
    println!("depois da queda: {}", oleo(&pool).await?);
    Ok(())
}
```

```output
depois do commit: 300
depois da queda: 300
```

```notes
21 = "`begin` pega uma conexão do pool e abre uma transação."
23 = "O comando passa pela transação, não pelo pool."
25 = "`commit` torna a mudança permanente."
32 = "Largar sem `commit` desfaz. Os 150 ml nunca aconteceram."
```

## pela_metade.rs

```rust
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

async fn passar_solta(pool: &PgPool, ml: i32) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE lampioes SET oleo_ml = oleo_ml - $1 WHERE id = 1")
        .bind(ml)
        .execute(pool)
        .await?;
    sqlx::query("UPDATE lampioes SET oleo_ml = oleo_ml + $1 WHERE id = 2")
        .bind(ml)
        .execute(pool)
        .await?;
    Ok(())
}

async fn passar_segura(pool: &PgPool, ml: i32) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE lampioes SET oleo_ml = oleo_ml - $1 WHERE id = 1")
        .bind(ml)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE lampioes SET oleo_ml = oleo_ml + $1 WHERE id = 2")
        .bind(ml)
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}

async fn niveis(pool: &PgPool) -> Result<Vec<i32>, sqlx::Error> {
    sqlx::query_scalar("SELECT oleo_ml FROM lampioes ORDER BY id")
        .fetch_all(pool)
        .await
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    sqlx::query("CREATE TABLE lampioes (id BIGINT PRIMARY KEY, oleo_ml INT NOT NULL CHECK (oleo_ml BETWEEN 0 AND 500))")
        .execute(&pool)
        .await?;
    sqlx::query("INSERT INTO lampioes VALUES (1, 300), (2, 450)")
        .execute(&pool)
        .await?;

    let solta = passar_solta(&pool, 100).await;
    println!("solta: {} {:?}", solta.is_err(), niveis(&pool).await?);
    let segura = passar_segura(&pool, 100).await;
    println!("segura: {} {:?}", segura.is_err(), niveis(&pool).await?);
    Ok(())
}
```

```output
solta: true [200, 450]
segura: true [200, 450]
```

```notes
4 = "Cada `execute` no pool confirma sozinho."
9 = "O lampião 2 passaria de 500, então o `CHECK` recusa e o `?` retorna. O lampião 1 já perdeu o óleo."
26 = "O retorno antecipado pula o `commit`, e o primeiro update é desfeito."
```

## incidente-mudanca-pela-metade.log

{{quiz:c4-incident-1}}

# Mais fundo: migrações e macros checadas

- Uma migração é um arquivo SQL numerado, aplicado uma única vez.
- `sqlx::migrate!` embute os arquivos no binário.
- `query!` confere o SQL na compilação, e o modo offline guarda a resposta do banco.

## ideia.md

```md
# Mais fundo: migrações e macros checadas
- Uma migração é um arquivo SQL com um número de versão que muda o esquema. O sqlx guarda na tabela `_sqlx_migrations` a versão de cada migração aplicada e um checksum do seu texto.
- `Migrator::run` aplica só o que falta, em ordem de versão, cada migração na sua transação. Rodar de novo não faz nada. Os exemplos montam as migrações no código para não precisarem de arquivos.
- `sqlx::migrate!("./migrations")` lê a pasta durante a compilação e embute arquivos e checksums no binário, que não precisa de SQL ao lado. Não rodamos essa macro aqui, porque ela lê uma pasta do projeto.
- Editar um arquivo já aplicado muda o checksum, e o `run` recusa com `VersionMismatch`. Uma mudança nova vai num arquivo novo. `set_ignore_missing(true)` aceita migrações que o banco tem e o binário desconhece, o que permite voltar uma versão do servidor.
- As macros `query!` e `query_as!` conectam ao banco durante a compilação, pela `DATABASE_URL`, e conferem o SQL, os binds e os tipos das colunas. Um erro vira erro de compilação. Também não as rodamos: a compilação dos exemplos não tem um banco com o seu esquema.
- No modo offline, `cargo sqlx prepare` (da `sqlx-cli`, fora do pin dos exemplos) grava as respostas do banco em arquivos `.sqlx/`, e `SQLX_OFFLINE=true` faz a compilação usar esses arquivos. O custo é mantê-los em dia com o esquema.
- Veja no Lambdaria: o ADR 022 escolheu consultas em texto, sem as macros, para o build não precisar de banco. As migrações ficam em `crates/server/migrations/`, e `migrate` em `crates/server/src/db.rs` as embute.
```

## migrar_duas_vezes.rs

```rust
use std::borrow::Cow;

use sqlx::SqlSafeStr;
use sqlx::migrate::{Migration, MigrationType, Migrator};
use sqlx::postgres::PgPoolOptions;

fn migrador() -> Migrator {
    let criar = Migration::new(
        1,
        Cow::Borrowed("criar lampioes"),
        MigrationType::Simple,
        "CREATE TABLE lampioes (id BIGINT PRIMARY KEY, nome TEXT NOT NULL)".into_sql_str(),
        false,
    );
    let somar_guardiao = Migration::new(
        2,
        Cow::Borrowed("somar guardiao"),
        MigrationType::Simple,
        "ALTER TABLE lampioes ADD COLUMN guardiao TEXT".into_sql_str(),
        false,
    );
    Migrator {
        migrations: Cow::Owned(vec![criar, somar_guardiao]),
        ..Migrator::DEFAULT
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("DATABASE_URL")?;
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    for rodada in 1..=2 {
        migrador().run(&pool).await?;
        let total: i64 = sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations")
            .fetch_one(&pool)
            .await?;
        println!("rodada {rodada}: {total} aplicadas");
    }
    let aplicadas: Vec<(i64, String)> =
        sqlx::query_as("SELECT version, description FROM _sqlx_migrations ORDER BY version")
            .fetch_all(&pool)
            .await?;
    println!("{aplicadas:?}");
    Ok(())
}
```

```output
rodada 1: 2 aplicadas
rodada 2: 2 aplicadas
[(1, "criar lampioes"), (2, "somar guardiao")]
```

```notes
8 = "A versão 1 e o texto SQL. O checksum do texto é calculado aqui."
24 = "O projeto de verdade lê arquivos `.sql` numerados. Aqui as migrações nascem no código, e o exemplo não precisa de arquivos."
33 = "`run` aplica o que falta, na ordem das versões. A segunda rodada não encontra nada a fazer."
34 = "O sqlx guarda uma tabela própria com a versão e o checksum de cada migração aplicada."
```

## migracao_editada.rs

```rust
use std::borrow::Cow;

use sqlx::SqlSafeStr;
use sqlx::migrate::{Migration, MigrationType, Migrator};
use sqlx::postgres::PgPoolOptions;

fn migrador(sql: &'static str) -> Migrator {
    let primeira = Migration::new(
        1,
        Cow::Borrowed("criar lampioes"),
        MigrationType::Simple,
        sql.into_sql_str(),
        false,
    );
    Migrator {
        migrations: Cow::Owned(vec![primeira]),
        ..Migrator::DEFAULT
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("DATABASE_URL")?;
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;

    let original = "CREATE TABLE lampioes (id BIGINT PRIMARY KEY)";
    migrador(original).run(&pool).await?;
    println!("original aplicada");

    let editada = "CREATE TABLE lampioes (id BIGINT PRIMARY KEY, nome TEXT)";
    match migrador(editada).run(&pool).await {
        Ok(()) => println!("editada aplicada"),
        Err(erro) => println!("recusada: {erro}"),
    }
    Ok(())
}
```

```output
original aplicada
recusada: migration 1 was previously applied but has been modified
```

```notes
27 = "A primeira rodada registra a versão 1 com o checksum deste texto."
30 = "Mesma versão, texto diferente."
33 = "O checksum não bate mais, então o `run` recusa. Uma mudança vai numa migração nova."
```
