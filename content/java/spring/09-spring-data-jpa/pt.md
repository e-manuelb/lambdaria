+++
title = "Spring Data JPA a fundo"
npc = "Doceira Ernestina"
hello = [
  "Cada pote aqui tem rótulo, e o rótulo diz o que vai dentro.",
  "Você escreve o rótulo, a interface. O Spring cozinha a receita.",
  "Rótulo com ingrediente que não existe? A panela nem vai ao fogo.",
]
after = "Lembre: pote com UUID e sem Persistable abre a despensa duas vezes."

[techniques.persistable-new]
name = "Persistable no id atribuído"
desc = "Com UUID no construtor, implemente Persistable (ou @Version Long) para o save() inserir sem SELECT antes."

[techniques.slice-without-count]
name = "Slice no lugar de Page"
desc = "Tela de \"carregar mais\" usa Slice: busca uma linha a mais e não roda o count."

[techniques.clear-after-modifying]
name = "clearAutomatically no @Modifying"
desc = "Depois de um UPDATE em massa, limpe o contexto para não ler da memória a entidade velha."
+++

# O repositório é um proxy

- Eu escrevo só a interface; na subida o Spring Data cria um proxy por repositório, e é ele o bean injetado.
- Cada método declarado tem a consulta montada uma vez, na subida: propriedade inexistente derruba a subida.
- Até duas condições, derivação; mais que isso, @Query. Os métodos declarados não têm transação: ela começa no serviço.

## ideia.md

```md
# O repositório é um proxy
- Você escreve só a interface. Na subida, o Spring Data cria um **proxy** do JDK (Java Development Kit, Kit de Desenvolvimento Java) por repositório, e é ele o bean injetado.
- Os herdados (`save`, `findById`) vão para o `SimpleJpaRepository`. Cada método declarado tem a consulta montada **uma vez, na subida**: `@Query`, depois consulta nomeada, depois o nome.
- Propriedade inexistente derruba a subida (`PropertyReferenceException`): o erro de digitação aparece no 1º teste de contexto.
- Derivação tem limite: até duas condições, o nome. Mais que isso, `@Query` em JPQL (Jakarta Persistence Query Language, Linguagem de Consulta da Persistência Jakarta).
- Os herdados já vêm com `@Transactional`. **Os declarados não**: a transação começa no serviço.
```

```notes
3 = "Consulta nomeada (`@NamedQuery` na entidade) é legado, raro em código novo."
4 = "O Spring Data JPA (Jakarta Persistence API, API de Persistência Jakarta) valida os nomes ao subir o contexto: por isso o teste de contexto pega o erro."
```

```panel
kind = "flow"
title = "Da interface à chamada"
caption = "Na chamada: herdado vai ao SimpleJpaRepository; declarado executa a consulta montada na subida."
steps = [
  "interface PedidoRepository",
  "JpaRepositoryFactory",
  "proxy",
  "SimpleJpaRepository",
  "consulta montada",
]
```

## RepositorioDerivado.java

```java
import java.lang.reflect.*;
import java.util.*;

public class RepositorioDerivado {
    static final Set<String> PROPS =
        Set.of("status", "valor", "criadoEm");

    interface PedidoRepo {
        String findByStatus(String s);
        String countByStatus(String s);
        String findByStatusAndValor(String s, int v);
    }

    interface RepoComErro {
        String findByNomeCliente(String n);
    }

    static String derivar(Method m) {
        var nome = m.getName();
        var conds = new ArrayList<String>();
        var s = nome.replaceFirst("^(find|count)By", "");
        for (var c : s.split("And")) {
            var p = Character.toLowerCase(c.charAt(0))
                + c.substring(1);
            if (!PROPS.contains(p))
                throw new IllegalStateException(
                    "No property '" + p
                    + "' found for type 'Pedido'");
            int i = conds.size() + 1;
            conds.add("p." + p + " = ?" + i);
        }
        var sel = "p";
        if (nome.startsWith("count")) sel = "COUNT(p)";
        return "SELECT " + sel + " FROM Pedido p WHERE "
            + String.join(" AND ", conds);
    }

    static <T> T criar(Class<T> tipo) {
        var jpql = new HashMap<String, String>();
        // tudo é montado e validado na subida
        for (var m : tipo.getDeclaredMethods())
            jpql.put(m.getName(), derivar(m));
        return tipo.cast(Proxy.newProxyInstance(
            tipo.getClassLoader(),
            new Class<?>[] { tipo },
            (px, m, a) -> jpql.get(m.getName())));
    }

    public static void main(String[] args) {
        var r = criar(PedidoRepo.class);
        System.out.println("bean: " + r.getClass()
            .getSimpleName());
        var p = "PAGO";
        System.out.println(r.findByStatus(p));
        System.out.println(r.countByStatus(p));
        System.out.println(r.findByStatusAndValor(p, 9));
        try {
            criar(RepoComErro.class);
        } catch (IllegalStateException e) {
            System.out.println("subida falhou: "
                + e.getMessage());
        }
    }
}
```

```output
bean: $Proxy0
SELECT p FROM Pedido p WHERE p.status = ?1
SELECT COUNT(p) FROM Pedido p WHERE p.status = ?1
SELECT p FROM Pedido p WHERE p.status = ?1 AND p.valor = ?2
subida falhou: No property 'nomeCliente' found for type 'Pedido'
```

```notes
41 = "O laço roda ao criar o repositório: toda consulta é montada e validada na subida, antes da 1ª chamada."
43 = "`Proxy.newProxyInstance`: o bean injetado é um proxy do JDK, não uma classe sua."
```

```panel
kind = "table"
title = "O nome vira JPQL"
caption = "O `And` amarra antes do `Or`, e não há parênteses. Até duas condições, derive."
header = ["Método", "Vira"]
rows = [
  ["`findTop3ByClienteNomeOrderByCriadoEmDesc`", "`INNER JOIN` escondido, limite 3"],
  ["`existsByClienteId`", "sem `JOIN`, limite 1"],
  ["`findByStatusOrValorGreaterThanAndCriadoEmAfter`", "`status` OR (`valor` AND `data`)"],
  ["`findByCodigo(null)`", "`codigo IS NULL`"],
]
```

## incidente-codigo-null.log

{{quiz:c1-incident-1}}

# save() pergunta: é nova?

- save() faz uma pergunta só, isNew: Persistable, depois @Version wrapper nulo, depois id nulo.
- Nova vira persist (um INSERT); o resto vira merge, com SELECT antes.
- Id atribuído pela aplicação nunca é null: todo save vira SELECT + INSERT. Persistable ou @Version Long corrigem.

## ideia.md

```md
# save() faz uma pergunta só: é nova?
- Ordem do `isNew`: `Persistable` (o `isNew()` da entidade), depois `@Version` wrapper nulo, depois `id` nulo.
- Nova: `persist`, um INSERT. Não nova: `merge`, que faz **SELECT antes** e depois UPDATE ou INSERT.
- Com id atribuído (UUID (Universally Unique Identifier, Identificador Universalmente Único) no construtor) o id nunca é null: todo `save` vira SELECT + INSERT.
- Saídas: `Persistable`, ou um `@Version Long` que começa nulo. `saveAll` é `save` em laço: não muda nada.
- Entidade buscada na mesma transação nem precisa de `save`: o dirty checking grava no flush.
```

```notes
5 = "Id primitivo conta 0 como novo. `@Version` primitivo (`long`) não serve para o `isNew`."
```

```panel
kind = "flow"
title = "O que o save decide"
steps = [
  "save(e)",
  "isNew?",
  "sim: persist",
  "não: merge",
]
```

## SaveNovo.java

```java
import java.util.*;

public class SaveNovo {
    // a pergunta do SimpleJpaRepository.save()
    static List<String> save(Object id,
            Boolean isNew, Set<Object> banco) {
        boolean nova = isNew != null
            ? isNew : id == null;
        if (nova) return List.of("insert");
        // merge: procura a linha antes
        return banco.contains(id)
            ? List.of("select", "update")
            : List.of("select", "insert");
    }

    public static void main(String[] args) {
        Set<Object> banco = Set.of(7L);
        UUID u = UUID.fromString(
          "00000000-0000-0000-0000-000000000042");
        System.out.println("id gerado, null:   "
            + save(null, null, banco));
        System.out.println("id 7, já no banco: "
            + save(7L, null, banco));
        System.out.println("UUID no construtor: "
            + save(u, null, banco));
        System.out.println("UUID + Persistable: "
            + save(u, true, banco));
        int n = 1000;
        System.out.println(n + " UUIDs: "
            + n * save(u, null, banco).size()
            + " comandos; com Persistable: "
            + n * save(u, true, banco).size());
    }
}
```

```output
id gerado, null:   [insert]
id 7, já no banco: [select, update]
UUID no construtor: [select, insert]
UUID + Persistable: [insert]
1000 UUIDs: 2000 comandos; com Persistable: 1000
```

```notes
7 = "A mesma pergunta do `SimpleJpaRepository`, sem o passo do `@Version`: `isNew` informado, senão id nulo."
30 = "Numa importação de 1 milhão, é 1 milhão de SELECTs que não acham nada."
```

## incidente-importacao.log

{{quiz:c2-incident-1}}

# Paginar sem pagar o que não usa

- Page traz a página e o total, e o total custa um count; o count só é pulado quando a página vem incompleta.
- Slice pede tamanho + 1 linhas e nunca conta: serve para "carregar mais".
- Window com keyset continua depois da última linha vista: a página 500 custa o mesmo que a 1ª. Projeção traz só as colunas pedidas.

## ideia.md

```md
# Page, Slice e Window
- **Page**: a página mais o total. O total é uma 2ª consulta, o `count`, pulada só se a página vem incompleta.
- **Slice**: pede tamanho + 1 linhas e nunca conta. A sobra só responde `hasNext()`.
- **Window** (`ScrollPosition.keyset()`): começa depois dos valores da última linha vista, com o id de desempate.
- Numa listagem, projeção (interface fechada ou DTO (Data Transfer Object, Objeto de Transferência de Dados)) traz só as colunas pedidas e fica fora do contexto de persistência.
```

```notes
4 = "`@EntityGraph(attributePaths = \"itens\")` no método diz o que vem junto naquele caso de uso. O N+1 é assunto de outra página."
5 = "Fechada: só getters de propriedades, como `getStatus()`, e o SELECT traz só essas colunas. Aberta: com `@Value` e expressão, obriga a carregar a entidade inteira."
```

```panel
kind = "table"
title = "Qual usar"
header = ["Tipo", "Consultas", "Serve para"]
rows = [
  ["Page", "página + count (pulado se incompleta)", "tela com total e números de página"],
  ["Slice", "1, tamanho + 1", "\"carregar mais\""],
  ["Window keyset", "1, `WHERE` depois da última", "rolagem funda, exportação"],
]
```

## Paginas.java

```java
import java.util.List;
import java.util.stream.IntStream;

public class Paginas {
    static final int N = 57;   // pedidos PAGO, ids 1 a 57
    static int consultas;

    // select ... where id > :apos order by id limit :n
    static List<Integer> ler(int apos, int n) {
        consultas++;
        return IntStream.rangeClosed(apos + 1, N)
            .limit(n).boxed().toList();
    }

    static int count() {
        consultas++;
        return N;
    }

    static String page(int pagina, int tam) {
        var p = ler(pagina * tam, tam);
        boolean fim = p.size() < tam && !p.isEmpty();
        int total = fim
            ? pagina * tam + p.size() : count();
        return "total=" + total;
    }

    static String slice(int pagina, int tam) {
        var p = ler(pagina * tam, tam + 1);
        return "hasNext=" + (p.size() > tam);
    }

    static String window(int ultimoVisto, int tam) {
        var p = ler(ultimoVisto, tam);
        return "próxima começa em #" + p.get(0);
    }

    static void rodar(String nome, String resultado) {
        System.out.println(nome + " consultas="
            + consultas + ", " + resultado);
        consultas = 0;
    }

    public static void main(String[] args) {
        rodar("Page 0:   ", page(0, 20));
        rodar("Page 2:   ", page(2, 20));
        rodar("Slice 0:  ", slice(0, 20));
        rodar("Window #20:", window(20, 20));
    }
}
```

```output
Page 0:    consultas=2, total=57
Page 2:    consultas=1, total=57
Slice 0:   consultas=1, hasNext=true
Window #20: consultas=1, próxima começa em #21
```

```notes
22 = "Incompleta e não vazia: o total sai da conta, offset + tamanho. O count não roda."
29 = "Pede tamanho + 1: a linha extra só diz se existe próxima página."
```

```panel
kind = "list"
title = "Contar consultas de verdade"
items = [
  "`logging.level.org.hibernate.SQL=debug`",
  "`hibernate.generate_statistics=true`, em testes que contam consultas.",
]
```

## incidente-admin.log

{{quiz:c3-incident-1}}

# Comandos em massa e o readOnly

- @Modifying vai direto ao banco e não atualiza o que já está carregado: clearAutomatically limpa depois.
- Delete derivado carrega as entidades e remove uma a uma; para volume, @Modifying delete em lotes.
- readOnly = true é dica, não trava: flush manual e conexão marcada como somente leitura.

## ideia.md

```md
# @Modifying passa por fora do contexto
- Como a foto na parede: o banco mudou, a foto do contexto não. O `findById` seguinte devolve o objeto velho.
- `clearAutomatically` limpa o contexto depois; `flushAutomatically` grava o pendente antes.
- Método declarado não tem transação: `@Modifying` sem `@Transactional` no serviço falha com `InvalidDataAccessApiUsageException`.
- `deleteByX` não é um DELETE: carrega as entidades e chama `remove()` em cada uma. Para volume, `@Modifying` delete em lotes (sem callbacks, cascata nem auditoria).
- `readOnly = true` é dica: flush manual, entidades sem foto, conexão JDBC (Java Database Connectivity, Conectividade Java com Banco de Dados) somente leitura.
```

```notes
2 = "`@Modifying` passa por fora do `AuditingEntityListener`: `@LastModifiedDate` não muda."
3 = "`clearAutomatically` deixa desanexado tudo que estava gerenciado."
```

```panel
kind = "table"
title = "O que readOnly = true faz"
header = ["Faz", "Efeito"]
rows = [
  ["flush `MANUAL`", "sem dirty checking no commit"],
  ["sessão somente leitura", "sem foto, menos memória"],
  ["`Connection.setReadOnly`", "o driver pode recusar escrita"],
  ["**Não faz**", "impedir escrita; valer dentro de transação de escrita aberta antes"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## incidente-limpeza.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- IDENTITY desliga o batch de inserts; SEQUENCE com allocationSize ou id atribuído com Persistable libera.
- Carga em massa: batch_size com order_inserts e flush() + clear() a cada lote.
- OFFSET gera e descarta as linhas anteriores; keyset começa direto depois da última vista.

## incidente-identity.log

{{quiz:c5-incident-1}}

## IdsEmBloco.java

```java
public class IdsEmBloco {
    static final int N = 1000, LOTE = 50;

    static void carga(String nome, boolean idAntes,
                      boolean limpa) {
        int contexto = 0, maior = 0, comandos = 0;
        for (int i = 1; i <= N; i++) {
            contexto++;               // persist(e)
            maior = Math.max(maior, contexto);
            if (i % LOTE == 0) {      // flush() + clear()
                comandos += idAntes ? 1 : LOTE;
                if (limpa) contexto = 0;
            }
        }
        System.out.println(nome + ": comandos=" + comandos
            + ", contexto=" + maior);
    }

    public static void main(String[] args) {
        carga("IDENTITY, com clear", false, true);
        carga("SEQUENCE/UUID, com clear", true, true);
        carga("SEQUENCE/UUID, sem clear", true, false);
    }
}
```

```output
IDENTITY, com clear: comandos=1000, contexto=50
SEQUENCE/UUID, com clear: comandos=20, contexto=50
SEQUENCE/UUID, sem clear: comandos=20, contexto=1000
```

```notes
10 = "A cada lote: `flush()` manda o que esperou e `clear()` esvazia o contexto. Sem o `clear`, ele chega a 1.000 entidades."
11 = "Com o id antes do INSERT, um lote de 50 sai como 1 comando. Com IDENTITY, são 50."
```

```panel
kind = "table"
title = "Estratégias de id"
caption = "Batch sem JPA: JdbcClient e Spring Data JDBC."
header = ["Estratégia", "Quando o id existe", "Batch de inserts"]
rows = [
  ["IDENTITY", "depois do INSERT", "desligado"],
  ["SEQUENCE", "antes, em blocos (`allocationSize`)", "liga"],
  ["atribuído", "antes (UUID)", "liga"],
]
```

```panel
kind = "text"
title = "merge de uma linha que sumiu"
lines = [
  "Id gerado ou `@Version` wrapper preenchido dizem ao Hibernate que a entidade já existiu.",
  "Desde o 6.6, se o SELECT do merge não acha a linha, ele lança `OptimisticLockException` (no Spring, `ObjectOptimisticLockingFailureException`). Antes, inseria de novo em silêncio.",
]
```

## keyset.md

```md
# Por que o OFFSET cresce, e o keyset não
- `OFFSET` gera e descarta todas as linhas anteriores, mesmo com índice. A página 500 custa 500 páginas.
- O keyset vira um `WHERE` expandido, com o id de desempate, e precisa de índice em `(status, criado_em, id)`.
- Com open-in-view ligado, `readOnly` só põe o flush em `MANUAL`: o `EntityManager` já existia, e as entidades guardam foto.
```

```notes
4 = "O detalhe vem do `HibernateJpaDialect`: só marca a sessão somente leitura quando a transação criou o `EntityManager`."
```

```panel
kind = "text"
title = "A 2ª janela"
lines = [
  "`where status = ? and (criado_em < ? or (criado_em = ? and id < ?))`",
  "`order by criado_em desc, id desc limit 21`",
  "Índice: `(status, criado_em DESC, id DESC)`.",
]
```
