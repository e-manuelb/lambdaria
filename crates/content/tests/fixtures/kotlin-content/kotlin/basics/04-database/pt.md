+++
title = "Um banco"
npc = "Mestra Kotlina"
hello = ["Cada exemplo ganha um banco novo."]
after = "Agora você usa o PostgreSQL."
+++

# Banco de dados

- O exemplo lê o endereço de `JDBC_DATABASE_URL`.

## banco.kt

```kotlin
import java.sql.DriverManager

fun main() {
    val url = System.getenv("JDBC_DATABASE_URL")
    DriverManager.getConnection(url).use { conexao ->
        conexao.createStatement().use { sql ->
            sql.execute("CREATE TABLE herois (nome TEXT NOT NULL, nivel INT NOT NULL)")
            sql.execute("INSERT INTO herois VALUES ('Ana', 3), ('Bruno', 5)")
            val linhas = sql.executeQuery("SELECT nome, nivel FROM herois ORDER BY nivel DESC")
            while (linhas.next()) {
                println("${linhas.getString(1)} ${linhas.getInt(2)}")
            }
        }
    }
}
```

```output
Bruno 5
Ana 3
```
