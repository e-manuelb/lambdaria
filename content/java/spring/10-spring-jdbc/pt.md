+++
title = "JdbcClient e Spring Data JDBC"
npc = "Oleiro Quirino"
hello = [
  "Bem-vindo à olaria. Aqui tudo é feito à mão, peça por peça.",
  "Você molda o SQL; o Spring só gira o torno.",
]
after = "Tijolo vai de carroça cheia, nunca um por viagem: batch."

[techniques.jdbc-optional]
name = "optional() no JdbcClient"
desc = "Busca que pode não achar usa .optional(), porque queryForObject lança EmptyResultDataAccessException."

[techniques.batch-update]
name = "batchUpdate dos templates"
desc = "Carga grande vai em lotes com batchUpdate do JdbcTemplate, porque o JdbcClient não tem batch."

[techniques.small-aggregate]
name = "Agregado pequeno no Data JDBC"
desc = "Coleção grande vira agregado próprio, porque cada save() apaga e reinsere todos os filhos."
+++

# Você escreve o SQL, o Spring gira o torno

- O template pega a conexão, liga os parâmetros, fecha tudo e traduz a SQLException em DataAccessException.
- O JdbcClient é uma fachada fluente sobre os templates; o terminal (list, single, optional) diz quantas linhas espero.
- Busca que pode não achar nada usa optional(): o queryForObject lança EmptyResultDataAccessException e vira erro 500.

## ideia.md

```md
# Você escreve o SQL, o Spring gira o torno
- Você escreve o SQL (Structured Query Language, Linguagem de Consulta Estruturada). O template, sobre o JDBC (Java Database Connectivity, Conectividade Java com Banco de Dados), pega a conexão, liga os parâmetros e fecha tudo.
- Ele traduz a `SQLException` em `DataAccessException`, que não depende do banco.
- O `JdbcClient` é uma fachada fluente: `sql`, `param`, `query(Tipo.class)` e um terminal.
- O terminal diz quantas linhas você espera: `list()` zero ou mais, `single()` exatamente uma, `optional()` zero ou uma.
- Busca que pode não achar nada: `optional()`. O `queryForObject` lança `EmptyResultDataAccessException`.
```

```notes
4 = "O Boot já registra os três beans: `JdbcClient`, `JdbcTemplate` e `NamedParameterJdbcTemplate`."
```

```panel
kind = "flow"
title = "O que o template faz por você"
steps = [
  "conexão (do pool ou da transação)",
  "PreparedStatement",
  "liga os parâmetros",
  "executa",
  "RowMapper",
  "fecha tudo",
  "traduz a exceção",
]
```

## Consultas.java

```java
import java.util.List;
import java.util.Optional;
import org.h2.jdbcx.JdbcDataSource;
import org.springframework.dao.DuplicateKeyException;
import org.springframework.jdbc.core.simple.JdbcClient;

public class Consultas {
    record Cliente(long id, String nome,
                   String cidadeNatal) { }

    static Optional<Cliente> um(JdbcClient j, long id) {
        return j.sql("select * from cliente"
                + " where id = :id")
            .param("id", id)
            .query(Cliente.class).optional();
    }

    public static void main(String[] args) {
        var ds = new JdbcDataSource();
        ds.setURL("jdbc:h2:mem:loja;DB_CLOSE_DELAY=-1");
        var j = JdbcClient.create(ds);  // no Boot: o bean
        j.sql("create table cliente(id int primary key,"
            + " nome varchar(30),"
            + " cidade_natal varchar(30))").update();
        j.sql("insert into cliente values"
            + " (7, 'Ana', 'Recife'),"
            + " (8, 'Bia', 'Natal')").update();

        System.out.println(um(j, 7));
        System.out.println(um(j, 9999));
        System.out.println(
            j.sql("select nome from cliente"
                    + " where id in (:ids)")
                .param("ids", List.of(7, 8))
                .query(String.class).list());
        try {
            j.sql("insert into cliente"
                + " values (7, 'X', 'Y')").update();
        } catch (DuplicateKeyException e) {
            System.out.println("duplicado: "
                + e.getClass().getSimpleName());
        }
    }
}
```

```output
Optional[Cliente[id=7, nome=Ana, cidadeNatal=Recife]]
Optional.empty
[Ana, Bia]
duplicado: DuplicateKeyException
```

```notes
15 = "O `Cliente` é montado pelo construtor, e `cidade_natal` casa com `cidadeNatal`."
21 = "Num app Boot, isto é o bean injetado, já ligado ao pool."
34 = "A coleção vira `in (?, ?)`, um parâmetro por elemento."
39 = "A exceção chega traduzida: o mesmo `catch` serve no PostgreSQL."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Carroça cheia: batch

- Numa carga, o que custa é o número de idas ao banco, não o INSERT: um update() por linha é uma ida por linha.
- batchUpdate dos templates prepara o comando uma vez e manda os parâmetros em lotes; o JdbcClient não tem batch.
- O commit vai por lote: por linha é lento, e numa transação gigante você segura locks e perde tudo se falhar no fim.

## Lote.java

```java
import java.lang.reflect.*;
import java.sql.*;
import java.util.*;
import javax.sql.DataSource;
import org.h2.jdbcx.JdbcDataSource;
import org.springframework.jdbc.core.JdbcTemplate;

public class Lote {
    static int idas;

    static Object chamar(Method m, Object o, Object[] a)
            throws Throwable {
        try { return m.invoke(o, a); }
        catch (InvocationTargetException e) {
            throw e.getCause();
        }
    }

    // proxy que só conta: cada execute* é uma ida
    static Object conta(Object alvo, Class<?> tipo) {
        InvocationHandler h = (p, m, a) -> {
            Object r = chamar(m, alvo, a);
            var n = m.getName();
            if (n.startsWith("execute")) idas++;
            if (n.equals("prepareStatement"))
                return conta(r, PreparedStatement.class);
            if (n.equals("getConnection"))
                return conta(r, Connection.class);
            return r;
        };
        return Proxy.newProxyInstance(
            tipo.getClassLoader(),
            new Class<?>[] { tipo }, h);
    }

    public static void main(String[] args) {
        var h2 = new JdbcDataSource();
        h2.setURL("jdbc:h2:mem:lote;DB_CLOSE_DELAY=-1");
        new JdbcTemplate(h2).execute(
            "create table item(id int, nome varchar(9))");
        var jdbc = new JdbcTemplate(
            (DataSource) conta(h2, DataSource.class));
        var sql = "insert into item values (?, ?)";
        var linhas = new ArrayList<Object[]>();
        for (int i = 0; i < 1000; i++)
            linhas.add(new Object[] { i, "n" + i });

        for (var l : linhas) jdbc.update(sql, l);
        System.out.println("update() num laço: "
            + idas + " idas");

        jdbc.update("delete from item");
        idas = 0;
        jdbc.batchUpdate(sql, linhas, 500, (ps, l) -> {
            ps.setInt(1, (Integer) l[0]);
            ps.setString(2, (String) l[1]);
        });
        System.out.println("batchUpdate, lote 500: "
            + idas + " idas");
    }
}
```

```output
update() num laço: 1000 idas
batchUpdate, lote 500: 2 idas
```

```notes
19 = "O proxy só conta: cada `execute*` do driver é uma ida ao banco. Nada muda no comportamento."
48 = "Mil `update()`, mil idas. Com a rede de verdade, cada uma espera a sua volta."
54 = "`batchUpdate(sql, lista, 500, setter)` corta em lotes de 500 e devolve um `int[][]`: duas idas. O `JdbcClient` não tem batch; o `JdbcTemplate` e o `NamedParameterJdbcTemplate` têm."
```

```panel
kind = "table"
title = "Onde fica o commit"
header = ["Commit", "Custo", "Se cair na metade"]
rows = [
  ["por linha", "o banco grava o WAL (Write-Ahead Log, Log de Escrita Antecipada) a cada linha", "o que já foi fica"],
  ["por lote", "um WAL por lote", "recomeça do último lote confirmado"],
  ["transação única", "locks segurados o tempo todo", "perde tudo"],
]
```

## incidente-carga.log

{{quiz:c2-incident-1}}

# O agregado vai inteiro

- O Spring Data JDBC carrega o agregado inteiro e só grava no save(): sem sessão, lazy loading, cache nem dirty checking.
- Sem foto do que leu, o save() de um agregado existente apaga todos os filhos e insere todos de novo: o agregado é pequeno.
- Outro agregado entra só pelo id, com AggregateReference, nunca como objeto.

## ideia.md

```md
# O agregado vai inteiro
- No **DDD** (Domain-Driven Design, Projeto Orientado ao Domínio), o agregado é a raiz e o que pertence a ela. Buscou, veio tudo.
- Diferente do JPA (Jakarta Persistence API, API de Persistência Jakarta), o Spring Data JDBC só grava no `save()`: sem sessão, lazy loading, cache nem dirty checking.
- Sem foto do que leu, o `save()` de um agregado existente atualiza a raiz, apaga **todos** os filhos e insere todos de novo. Por isso o agregado tem de ser pequeno.
- Outro agregado entra só pelo id: `AggregateReference`, nunca como objeto.
```

```panel
kind = "table"
title = "JPA contra Data JDBC"
header = ["", "JPA", "Data JDBC"]
rows = [
  ["Ao carregar", "raiz; filhos sob demanda", "o agregado inteiro"],
  ["Ao gravar", "só o que mudou, no flush", "regrava tudo, no `save()`"],
  ["Sabe o que mudou", "sim, pela foto", "não"],
  ["Outro agregado", "associação", "`AggregateReference` (só o id)"],
]
```

## Agregado.java

```java
import java.util.*;

public class Agregado {
    record Item(String produto, int qtd) {}

    // JPA: compara com a foto da leitura
    static int jpa(List<Item> foto,
                   List<Item> atual) {
        int updates = 0;
        for (int i = 0; i < atual.size(); i++)
            if (!atual.get(i).equals(foto.get(i)))
                updates++;
        return updates;
    }

    public static void main(String[] args) {
        for (int total : new int[] {3, 5000}) {
            List<Item> foto = new ArrayList<>();
            for (int i = 0; i < total; i++)
                foto.add(new Item("p" + i, 1));
            var atual = new ArrayList<>(foto);
            atual.set(1, new Item("p1", 3));
            System.out.println(total
                + " itens, muda a qtd de 1:");
            System.out.println("  JPA: "
                + jpa(foto, atual) + " UPDATE");
            // Data JDBC não tem foto: regrava
            System.out.println("  Data JDBC: "
                + "UPDATE raiz, DELETE itens, "
                + atual.size() + " INSERTs");
        }
    }
}
```

```output
3 itens, muda a qtd de 1:
  JPA: 1 UPDATE
  Data JDBC: UPDATE raiz, DELETE itens, 3 INSERTs
5000 itens, muda a qtd de 1:
  JPA: 1 UPDATE
  Data JDBC: UPDATE raiz, DELETE itens, 5000 INSERTs
```

```notes
11 = "A foto da leitura diz o que mudou: só o item alterado vira UPDATE."
28 = "Sem foto, o Data JDBC não sabe o que mudou: apaga os itens e insere todos de novo."
```

```panel
kind = "bars"
title = "Mudar 1 item do pedido 7 (3 itens)"
caption = "Do laboratório da página: JPA com findById + dirty checking; Data JDBC com findById + save."
unit = "comandos"
items = [
  { label = "JdbcClient", value = 1.0, color = "ok", text = "1" },
  { label = "JPA", value = 3.0, color = "tipo", text = "3" },
  { label = "Spring Data JDBC", value = 7.0, color = "erro", text = "7" },
]
```

## incidente-carrinho.log

{{quiz:c3-incident-1}}

# Escolher a ferramenta e dividir a transação

- Escolho por caso de uso, no mesmo serviço: JPA para agregado com regras, JdbcClient para relatório e carga, Data JDBC para agregado pequeno.
- Os três usam a mesma @Transactional: com JPA, o JdbcClient recebe a mesma conexão e a mesma transação.
- SQL direto não dispara flush: antes de ler pelo JdbcClient o que mudei pelo JPA, chamo em.flush().

## ideia.md

```md
# Uma ferramenta por caso de uso
- Os três cabem no mesmo serviço, cada um no seu caso.
- Todos usam a mesma `@Transactional`. Com JPA, o `JpaTransactionManager` entrega ao `JdbcClient` a mesma conexão e a mesma transação.
- SQL direto **não dispara flush**: antes de ler pelo `JdbcClient` o que mudou pelo JPA, chame `em.flush()`.
```

```notes
3 = "Só com JDBC, o Boot configura um `JdbcTransactionManager`; com JPA, um `JpaTransactionManager`, que expõe a conexão."
```

```panel
kind = "table"
title = "Escolha por caso de uso"
header = ["Ferramenta", "Escolha quando", "Evite quando"]
rows = [
  ["JPA", "agregado com regras e associações", "relatório e carga em massa"],
  ["JdbcClient", "relatório, SQL do banco, carga", "muita regra de domínio e associações"],
  ["Data JDBC", "agregado pequeno, sem sessão", "agregado com milhares de filhos"],
]
```

## incidente-fechamento.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Pool esgotado com o banco ocioso quer dizer conexões presas sem trabalho: isole o job e mantenha transações curtas.
- No PostgreSQL, além do batch: reWriteBatchedInserts=true e o COPY.
- No Data JDBC, save() com id atribuído e sem @Version vira um UPDATE de 0 linhas, que lança IncorrectUpdateSemanticsDataAccessException.

## incidente-pool.log

{{quiz:c5-incident-1}}

## carga.md

```md
# Carga rápida no PostgreSQL e no JPA
- `reWriteBatchedInserts=true` (desligado por padrão) reescreve o lote num INSERT de várias linhas. A documentação do driver fala em 2 a 3 vezes: meça no seu caso.
- Para carga grande, o `COPY ... FROM STDIN`, pelo `CopyManager` do driver.
- No JPA, `IDENTITY` desliga o batch de INSERT: use sequence, `hibernate.jdbc.batch_size` e `flush()` + `clear()` a cada lote.
- No Data JDBC, `save()` com id atribuído e sem `@Version` vira um UPDATE de 0 linhas, que lança `IncorrectUpdateSemanticsDataAccessException`. Saídas: `Persistable`, `@Version` ou `JdbcAggregateTemplate.insert()`.
```

```notes
5 = "Ao carregar, o Data JDBC faz uma consulta para as raízes e mais uma por coleção de cada agregado. O Single Query Loading, que junta tudo, é experimental e restrito."
```

```panel
kind = "text"
title = "COPY pelo driver"
lines = [
  "`CopyManager cm = con.unwrap(PGConnection.class).getCopyAPI();`",
  "`cm.copyIn(\"COPY item FROM STDIN (FORMAT csv)\", leitor);`",
]
```
