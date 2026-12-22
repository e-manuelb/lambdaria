+++
title = "Database"
npc = "Mestre Rita"
hello = ["Vamos compilar."]
after = "Agora roda."
+++

# Exemplos

- Cada arquivo é um exemplo.

## store.c

```c
#include <libpq-fe.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    PGconn* connection = PQconnectdb(getenv("DATABASE_URL"));
    if (PQstatus(connection) != CONNECTION_OK) {
        fprintf(stderr, "%s", PQerrorMessage(connection));
        return 1;
    }
    PQclear(PQexec(connection, "CREATE TABLE item (name text)"));
    PQclear(PQexec(connection, "INSERT INTO item VALUES ('lamp')"));
    PGresult* result = PQexec(connection, "SELECT name FROM item");
    printf("%d row: %s\n", PQntuples(result), PQgetvalue(result, 0, 0));
    PQclear(result);
    PQfinish(connection);
}
```

```output
1 row: lamp
```
