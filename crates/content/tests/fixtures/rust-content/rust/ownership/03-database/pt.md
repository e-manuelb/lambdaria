+++
title = "Banco de dados"
npc = "Mestra Tabela"
hello = ["Cada exemplo ganha um banco novo."]
after = "Agora você sabe consultar o PostgreSQL."
+++

# Consultar

- `sqlx::query` envia SQL ao PostgreSQL.

## store.rs

```rust
#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let banco = sqlx::PgPool::connect(&url).await?;
    let tabelas: i64 =
        sqlx::query_scalar("SELECT count(*) FROM pg_tables WHERE schemaname = 'public'")
            .fetch_one(&banco)
            .await?;
    println!("tabelas no inicio: {tabelas}");
    sqlx::query("CREATE TABLE notas (valor INT)")
        .execute(&banco)
        .await?;
    sqlx::query("INSERT INTO notas VALUES ($1), ($2)")
        .bind(7)
        .bind(9)
        .execute(&banco)
        .await?;
    let soma: i64 = sqlx::query_scalar("SELECT sum(valor) FROM notas")
        .fetch_one(&banco)
        .await?;
    println!("soma = {soma}");
    Ok(())
}
```

```output
tabelas no inicio: 0
soma = 16
```
