+++
title = "A database"
npc = "Master Kotlina"
hello = ["Each example gets a new database."]
after = "Now you use PostgreSQL."
+++

# Database

- The example reads the address from `JDBC_DATABASE_URL`.

## db.kt

```kotlin
import java.sql.DriverManager

fun main() {
    val url = System.getenv("JDBC_DATABASE_URL")
    DriverManager.getConnection(url).use { connection ->
        connection.createStatement().use { sql ->
            sql.execute("CREATE TABLE heroes (name TEXT NOT NULL, level INT NOT NULL)")
            sql.execute("INSERT INTO heroes VALUES ('Ana', 3), ('Bruno', 5)")
            val rows = sql.executeQuery("SELECT name, level FROM heroes ORDER BY level DESC")
            while (rows.next()) {
                println("${rows.getString(1)} ${rows.getInt(2)}")
            }
        }
    }
}
```

```output
Bruno 5
Ana 3
```
