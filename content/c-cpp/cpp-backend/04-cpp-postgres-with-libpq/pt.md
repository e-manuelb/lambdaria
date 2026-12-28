+++
title = "PostgreSQL com libpq"
npc = "Mestre Bento Cofre"
hello = [
  "Atrás da minha porta os livros-caixa nunca mentem.",
  "Eles só fazem exatamente o que você escreveu, então escreva com cuidado.",
]
after = "Os valores viajam separados do comando, e cada recurso volta ao seu dono."

[techniques.cpp-use-placeholders]
name = "Parâmetros, nunca SQL concatenado"
desc = "Envie valores com `PQexecParams` como `$1`, `$2`, para a entrada nunca ser lida como parte do comando."

[techniques.cpp-own-every-libpq-handle]
name = "RAII para todo recurso da libpq"
desc = "Entregue cada `PGconn` e `PGresult` a um `std::unique_ptr` com o liberador certo."

[techniques.cpp-one-transaction-per-use-case]
name = "Uma transação por caso de uso, desfeita no erro"
desc = "Coloque as escritas de uma operação entre `BEGIN` e `COMMIT`, e faça `ROLLBACK` quando um passo falhar."

[techniques.cpp-set-a-statement-timeout]
name = "Tempo limite em toda consulta"
desc = "Defina `statement_timeout`, para o servidor cancelar uma consulta que demora demais."

+++

# Conectar

- `PQconnectdb` abre uma conexão.
- Confira o status antes.
- Libere o que recebeu.

## ideia.md

```md
# Conectar
- libpq é a biblioteca C do PostgreSQL; programas C++ a usam por `libpq-fe.h`.
- `PQconnectdb` recebe um texto de conexão, muitas vezes da variável `DATABASE_URL`, e devolve um `PGconn`.
- Ela devolve um objeto mesmo quando falha: compare `PQstatus` com `CONNECTION_OK` e leia `PQerrorMessage`.
- `PQexec` executa um comando e devolve um `PGresult`; `PQresultStatus` diz como terminou, com valores como `PGRES_COMMAND_OK` e `PGRES_TUPLES_OK`.
- `PQntuples` conta as linhas de um resultado, e `PQgetvalue` lê uma célula.
- Toda conexão termina com `PQfinish`, e todo resultado com `PQclear`.
- Veja no Lambdaria: compare as consultas sqlx com parâmetros ligados em `crates/server/src/auth/session.rs`.
- Veja a documentação do PostgreSQL, libpq, "Database Connection Control Functions" e "Command Execution Functions".
```

## conectar.cpp

```cpp
#include <cstdlib>
#include <libpq-fe.h>
#include <print>

int main() {
    const char* endereco = std::getenv("DATABASE_URL");
    PGconn* conexao = PQconnectdb(endereco != nullptr ? endereco : "");
    if (PQstatus(conexao) != CONNECTION_OK) {
        std::println("sem conexao: {}", PQerrorMessage(conexao));
        PQfinish(conexao);
        return 1;
    }
    PGresult* resultado = PQexec(conexao, "SELECT 40 + 2");
    if (PQresultStatus(resultado) == PGRES_TUPLES_OK) {
        std::println("resposta: {}", PQgetvalue(resultado, 0, 0));
    }
    PQclear(resultado);
    PQfinish(conexao);

    PGconn* errada = PQconnectdb("cor=azul");
    std::println("certa: {}", PQstatus(errada) == CONNECTION_OK);
    std::print("{}", PQerrorMessage(errada));
    PQfinish(errada);
    return 0;
}
```

```output
resposta: 42
certa: false
invalid connection option "cor"
```

# Valores separados do comando

- Texto colado pode mudar de sentido.
- `$1` mantém valor como valor.
- A entrada é dado, não SQL.

## ideia.md

```md
# Valores separados do comando
- Montar SQL somando textos deixa uma aspa na entrada fechar o texto e acrescentar mais SQL.
- `PQexecParams` envia o comando com `$1`, `$2` e os valores numa lista à parte.
- O servidor nunca lê um valor como parte do comando.
- Nomes de tabelas e colunas não podem ser parâmetros: escolha-os numa lista fixa do seu código.
```

## parametros.cpp

```cpp
#include <cstdlib>
#include <libpq-fe.h>
#include <print>
#include <string>

void contar_linhas(const char* rotulo, PGresult* resultado) {
    std::println("{}: {} linhas", rotulo, PQntuples(resultado));
    PQclear(resultado);
}

int main() {
    PGconn* conexao = PQconnectdb(std::getenv("DATABASE_URL"));
    PQclear(PQexec(conexao, "CREATE TABLE bichos (dono text, nome text)"));
    PQclear(PQexec(conexao, "INSERT INTO bichos VALUES ('ana','Bidu'), ('bia','Mel')"));

    const std::string entrada = "ninguem' OR '1'='1";
    const std::string colada = "SELECT nome FROM bichos WHERE dono = '" + entrada + "'";
    contar_linhas("colada", PQexec(conexao, colada.c_str()));

    const char* valores[] = {entrada.c_str()};
    contar_linhas("ligada", PQexecParams(conexao, "SELECT nome FROM bichos WHERE dono = $1", 1,
                                         nullptr, valores, nullptr, nullptr, 0));
    PQfinish(conexao);
    return 0;
}
```

```output
colada: 2 linhas
ligada: 0 linhas
```

## armadilha_sessoes.cpp

{{quiz:c2-trap-1}}

# Recursos com dono

- Cada recurso tem sua chamada de liberação.
- Um retorno antecipado pode pulá-la.
- Um ponteiro inteligente não esquece.

## ideia.md

```md
# Recursos com dono
- `std::unique_ptr` com um liberador próprio chama `PQclear` ou `PQfinish` quando o dono sai do escopo.
- Isso acontece em todo caminho: um `return`, uma exceção ou o fim do bloco.
- Um liberador é uma pequena struct com `operator()`.
- Um `PGresult` guarda memória própria até o `PQclear`.
```

## donos_de_recursos.cpp

```cpp
#include <cstdlib>
#include <libpq-fe.h>
#include <memory>
#include <print>

struct FecharConexao {
    void operator()(PGconn* conexao) const {
        std::println("PQfinish");
        PQfinish(conexao);
    }
};
struct LimparResultado {
    void operator()(PGresult* resultado) const {
        std::println("PQclear");
        PQclear(resultado);
    }
};
using Conexao = std::unique_ptr<PGconn, FecharConexao>;
using Resultado = std::unique_ptr<PGresult, LimparResultado>;

bool relatar(PGconn* conexao, const char* sql) {
    const Resultado resultado{PQexec(conexao, sql)};
    if (PQresultStatus(resultado.get()) != PGRES_TUPLES_OK) {
        std::println("consulta falhou");
        return false;
    }
    std::println("valor {}", PQgetvalue(resultado.get(), 0, 0));
    return true;
}

int main() {
    const Conexao conexao{PQconnectdb(std::getenv("DATABASE_URL"))};
    if (PQstatus(conexao.get()) != CONNECTION_OK) {
        return 1;
    }
    if (relatar(conexao.get(), "SELECT 7")) {
        relatar(conexao.get(), "SELECT * FROM tabela_ausente");
    }
    return 0;
}
```

```output
valor 7
PQclear
consulta falhou
PQclear
PQfinish
```

```notes
9 = "Imprime só para mostrar quando cada recurso é liberado."
```

## incidente_memoria.log

{{quiz:c3-incident-1}}

# Transações e tempo limite

- Todas as escritas, ou nenhuma.
- `ROLLBACK` em qualquer falha.
- Uma consulta lenta deve ser cortada.

## ideia.md

```md
# Transações e tempo limite
- `BEGIN` abre uma transação, `COMMIT` mantém as escritas e `ROLLBACK` as descarta.
- Depois de um erro dentro de uma transação, o servidor recusa novos comandos até ela terminar.
- Deixá-la aberta mantém travas, e outras sessões esperam.
- `SET statement_timeout` faz o servidor cancelar um comando que demora mais, com SQLSTATE `57014`.
- O Lambdaria define um dentro de uma transação com `SET LOCAL`: veja `limited_to` em `crates/server/src/db.rs`.
```

## mover_estrelas.cpp

```cpp
#include <cstdlib>
#include <libpq-fe.h>
#include <memory>
#include <print>
#include <string>

struct LimparResultado {
    void operator()(PGresult* resultado) const { PQclear(resultado); }
};
using Resultado = std::unique_ptr<PGresult, LimparResultado>;

bool executar(PGconn* conexao, const char* sql) {
    const Resultado resultado{PQexec(conexao, sql)};
    return PQresultStatus(resultado.get()) == PGRES_COMMAND_OK;
}

bool dar_estrelas(PGconn* conexao) {
    if (!executar(conexao, "BEGIN")) {
        return false;
    }
    if (!executar(conexao, "UPDATE jogadores SET estrelas = estrelas + 5 WHERE nome = 'bia'") ||
        !executar(conexao, "UPDATE jogadores SET estrelas = estrelas - 5 WHERE nome = 'ana'")) {
        executar(conexao, "ROLLBACK");
        return false;
    }
    return executar(conexao, "COMMIT");
}

int main() {
    PGconn* conexao = PQconnectdb(std::getenv("DATABASE_URL"));
    executar(conexao, "CREATE TABLE jogadores (nome text, estrelas int CHECK (estrelas >= 0))");
    executar(conexao, "INSERT INTO jogadores VALUES ('ana', 3), ('bia', 0)");
    std::println("movidas: {}", dar_estrelas(conexao));

    const Resultado todos{PQexec(conexao, "SELECT nome, estrelas FROM jogadores ORDER BY nome")};
    for (int i = 0; i < PQntuples(todos.get()); ++i) {
        std::println("{} {}", PQgetvalue(todos.get(), i, 0), PQgetvalue(todos.get(), i, 1));
    }
    PQfinish(conexao);
    return 0;
}
```

```output
movidas: false
ana 3
bia 0
```

```notes
22 = "A segunda escrita falha na restrição, e a primeira é desfeita."
```

## consulta_lenta.cpp

```cpp
#include <cstdlib>
#include <libpq-fe.h>
#include <print>

void mostrar(PGconn* conexao, const char* sql) {
    PGresult* resultado = PQexec(conexao, sql);
    const char* estado = PQresultErrorField(resultado, PG_DIAG_SQLSTATE);
    std::println("{} {}", PQresStatus(PQresultStatus(resultado)), estado != nullptr ? estado : "-");
    PQclear(resultado);
}

int main() {
    PGconn* conexao = PQconnectdb(std::getenv("DATABASE_URL"));
    mostrar(conexao, "SET statement_timeout = '100ms'");
    mostrar(conexao, "SELECT pg_sleep(5)");
    mostrar(conexao, "SELECT 1");
    PQfinish(conexao);
    return 0;
}
```

```output
PGRES_COMMAND_OK -
PGRES_FATAL_ERROR 57014
PGRES_TUPLES_OK -
```

## incidente_transacao.log

{{quiz:c4-incident-1}}

## incidente_fila.log

{{quiz:c4-incident-2}}

# Pools e comandos preparados

- Conexões custam caro.
- Um pool as reaproveita.
- Prepare uma vez, rode muitas.

## ideia.md

```md
# Pools e comandos preparados
- Abrir uma conexão exige uma ida e volta e um processo no servidor: um serviço mantém algumas abertas e as empresta aos pedidos.
- Um pool precisa de um máximo e de um limite de espera, e deve devolver uma conexão limpa, sem transação aberta.
- `PQprepare` envia o comando uma vez com um nome; `PQexecPrepared` o executa com valores novos.
- Uma conexão atende uma thread por vez.
```

## preparada.cpp

```cpp
#include <cstdlib>
#include <libpq-fe.h>
#include <print>

int main() {
    PGconn* conexao = PQconnectdb(std::getenv("DATABASE_URL"));
    PQclear(PQprepare(conexao, "dobrar", "SELECT $1::int * 2", 1, nullptr));
    for (const char* numero : {"4", "21", "quatro"}) {
        const char* valores[] = {numero};
        PGresult* resultado = PQexecPrepared(conexao, "dobrar", 1, valores, nullptr, nullptr, 0);
        if (PQresultStatus(resultado) == PGRES_TUPLES_OK) {
            std::println("{} -> {}", numero, PQgetvalue(resultado, 0, 0));
        } else {
            std::println("{} -> recusado", numero);
        }
        PQclear(resultado);
    }
    PQfinish(conexao);
    return 0;
}
```

```output
4 -> 8
21 -> 42
quatro -> recusado
```
