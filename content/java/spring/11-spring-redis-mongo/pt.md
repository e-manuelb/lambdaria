+++
title = "Spring Data Redis e MongoDB"
npc = "Sorveteira Dulce"
hello = [
  "Calor, hein? Sorvete bom derrete na hora certa.",
  "Cache é igual: sem prazo, um dia você serve coisa azeda.",
]
after = "E o freezer da trava só abre com a sua ficha. Combinado?"

[techniques.lock-token]
name = "Liberar trava com token"
desc = "Só apague a trava do Redis se o valor ainda for o seu token, num script Lua atômico."

[techniques.typed-json-prefix]
name = "JSON tipado e prefixo v2"
desc = "Troque a serialização Java por JSON tipado por cache e mude o prefixo quando a classe mudar."

[techniques.explicit-index]
name = "Criar o índice de verdade"
desc = "@Indexed é só metadado: crie o índice do Mongo na subida ou numa migração e confira com getIndexes()."
+++

# O @Cacheable só diz o quê

- O @Cacheable põe um proxy na frente do método: monta a chave, pede o cache ao CacheManager e só chama o método no miss.
- Onde guardar e por quanto tempo é do CacheManager: não existe TTL na anotação, e no Boot com Redis o padrão é nunca expirar.
- Todo parâmetro que muda o resultado entra na chave; condition decide antes, unless decide depois.

## ideia.md

```md
# A anotação diz o quê
- O **proxy**, ligado por `@EnableCaching`, monta a chave, pede o cache pelo nome ao `CacheManager` e só chama o método no miss.
- Onde guardar e por quanto tempo é do **CacheManager**. Não existe TTL (Time To Live, Tempo de Vida) no `@Cacheable`.
- Chave padrão: o parâmetro, se há um só; vários viram um `SimpleKey`. No Redis fica `precos::42`.
- Chave própria em **SpEL** (Spring Expression Language, Linguagem de Expressões do Spring): `key = "#cep + ':' + #peso"`. Parâmetro que muda o resultado e fica fora da chave faz o cache devolver a resposta de outra pessoa.
- `condition` decide antes e pode pular o cache. `unless` decide depois, olhando `#result`, e só impede a gravação.
- Padrões do Boot com Redis: sem TTL, null guardado, serialização Java.
```

```notes
2 = "Chamar `this.preco()` de dentro da própria classe não passa pelo proxy: essa chamada fica sem cache."
```

```panel
kind = "flow"
title = "O que o proxy faz"
steps = [
  "chamada",
  "proxy",
  "CacheManager.getCache(\"precos\")",
  "hit: devolve | miss: método + put",
]
```

## armadilha.java

{{quiz:c1-trap-1}}

## PrazoDoCache.java

```java
import java.util.*;

public class PrazoDoCache {
    record Entrada(String valor, long expira) {}
    static Map<String, Entrada> redis = new HashMap<>();
    static long agora = 0;          // segundos
    static String banco = "19.90";

    // o que o proxy do @Cacheable faz em volta
    static String preco(int id, long ttl) {
        String chave = "precos::" + id;
        Entrada e = redis.get(chave);
        if (e != null && e.expira() > agora)
            return e.valor();                // hit
        String v = banco;                    // SELECT
        redis.put(chave, new Entrada(v,
            ttl == 0 ? Long.MAX_VALUE : agora + ttl));
        return v;
    }

    static void roteiro(String nome, long ttl,
                        long tarde) {
        redis.clear(); agora = 0; banco = "19.90";
        preco(42, ttl);
        banco = "22.90";     // UPDATE, sem @CacheEvict
        agora = 9;
        String cedo = preco(42, ttl);
        agora = tarde;
        System.out.println(nome + " t=9 " + cedo
            + " | t=" + tarde + " " + preco(42, ttl));
    }

    public static void main(String[] args) {
        roteiro("com TTL:", 10, 12);
        roteiro("sem TTL:", 0, 600);
    }
}
```

```output
com TTL: t=9 19.90 | t=12 22.90
sem TTL: t=9 19.90 | t=600 19.90
```

```notes
13 = "Hit: a entrada ainda vale, e o método nem roda."
17 = "TTL 0 vira \"nunca expira\", o padrão do Boot com Redis."
```

```panel
kind = "list"
title = "application.yaml do Boot"
items = [
  "`spring.cache.type: redis`",
  "`spring.cache.redis.time-to-live: 10m` vale para todos os caches (sem isto, nunca expira)",
  "TTL de um cache só: `RedisCacheConfiguration.defaultCacheConfig().entryTtl(...)`, entregue ao `RedisCacheManager`",
  "`spring.cache.redis.cache-null-values: true` (o padrão)",
  "`spring.cache.redis.enable-statistics: true` liga a métrica `cache.gets`",
]
```

# Os bytes que o deploy não lê

- O serializador padrão do cache no Redis é o do Java: bytes ilegíveis, amarrados à classe. Mudou a classe, o pod novo não lê o que o velho gravou.
- Sem TTL a chave quebrada não expira: uso JSON tipado por cache, TTL em todo cache e prefixo com versão.
- Sem spring.data.redis.timeout o Lettuce espera 60 s por comando; com timeout e error handler, o cache fora vira só um banco mais carregado.

## Serializacao.java

```java
import java.io.*;
import java.nio.ByteBuffer;
import static java.nio.charset.StandardCharsets.*;

public class Serializacao {
    // sem serialVersionUID: a JVM calcula um
    static class Produto implements Serializable {
        String sku = "CAF-500";
    }

    public static void main(String[] args)
            throws Exception {
        var bos = new ByteArrayOutputStream();
        try (var o = new ObjectOutputStream(bos)) {
            o.writeObject(new Produto());
        }
        byte[] b = bos.toByteArray();
        System.out.printf("%d bytes, começam com"
            + " %02x %02x%n", b.length, b[0], b[1]);

        // simula a versão anterior: UID diferente
        String nome = Produto.class.getName();
        int pos = new String(b, ISO_8859_1).indexOf(nome)
            + nome.length();
        var buf = ByteBuffer.wrap(b, pos, 8);
        buf.putLong(pos, buf.getLong() + 1);

        try (var i = new ObjectInputStream(
                new ByteArrayInputStream(b))) {
            i.readObject();
        } catch (InvalidClassException e) {
            System.out.println("GET: " + e.getClass()
                .getSimpleName() + ": local class "
                + "incompatible");
        }
    }
}
```

```output
78 bytes, começam com ac ed
GET: InvalidClassException: local class incompatible
```

```notes
7 = "Sem serialVersionUID fixo, o Java calcula o número de versão pela estrutura da classe: campo novo, número novo."
26 = "Troca os 8 bytes do serialVersionUID gravado: simula a versão anterior da classe."
```

## ideia.md

```md
# Caixa com etiqueta
- **JDK** (Java Development Kit, Kit de Desenvolvimento Java): bytes `ac ed`, ilegíveis no `redis-cli` e amarrados à classe. É o padrão do Boot.
- **JSON tipado** por cache: legível, sem nome de classe dentro. Tolera campo novo se o mapper ignorar propriedades desconhecidas.
- **JSON genérico** grava `@class` e amarra o valor ao nome da classe de novo.
- Mudança incompatível: prefixo novo, como `v2:`. As chaves velhas ficam órfãs e o TTL as limpa.
- `LoggingCacheErrorHandler`: erro de leitura vira miss, não 500.
- `spring.data.redis.timeout`: sem ele, o Lettuce espera 60 s por comando e um Redis lento prende todas as threads.
```

```panel
kind = "table"
title = "Os serializadores"
caption = "No Boot 3 os nomes são `Jackson2JsonRedisSerializer` e `GenericJackson2JsonRedisSerializer`."
header = ["Serializador", "Lê no redis-cli?", "Amarrado à classe?"]
rows = [
  ["`JdkSerializationRedisSerializer`", "não", "sim"],
  ["`JacksonJsonRedisSerializer<T>`", "sim", "não"],
  ["`GenericJacksonJsonRedisSerializer`", "sim", "sim: grava `@class`"],
]
```

## incidente-deploy.log

{{quiz:c2-incident-1}}

# Quem coordena as instâncias

- O sync = true é uma dica: quem sincroniza é o provedor, e o RedisCacheManager padrão do Boot não sincroniza nada.
- Caffeine dá uma carga por chave em cada JVM; o writer com trava dá uma no cluster, mas trava o cache inteiro.
- Trava no Redis leva token e libera por script Lua, mas só economiza trabalho: a correção vem do banco.

## ideia.md

```md
# O caminho do sync = true
- Sem sync: `get`, método e `put`, três passos. Com sync: uma chamada só, `Cache.get(chave, loader)`.
- **Redis padrão**: o `RedisCache` delega ao `RedisCacheWriter`, que não tem trava. É GET, carga, SET.
- **Writer com trava**: uma carga no cluster, mas a trava é do cache inteiro (`precos~lock`).
- **Caffeine**: uma carga por chave dentro de cada JVM (Java Virtual Machine, Máquina Virtual Java).
```

```notes
3 = "Até a 3.3 havia um ReentrantLock local por cache. O upgrade mudou o comportamento sem mudar uma linha."
```

```panel
kind = "bars"
title = "SELECTs para 6 threads em 2 pods"
caption = "Com trava, até a leitura de outra chave esperou."
unit = "SELECTs"
items = [
  { label = "sem sync", value = 6.0, color = "erro" },
  { label = "sync + Redis padrão", value = 6.0, color = "erro" },
  { label = "writer com trava", value = 1.0, color = "ok" },
  { label = "Caffeine", value = 2.0, color = "tipo" },
]
```

## Estampida.java

```java
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;

public class Estampida {
    enum Modo {
        SEM_SYNC, SYNC_REDIS, REDIS_TRAVA, CAFFEINE
    }

    static AtomicInteger selects = new AtomicInteger();

    static void dormir(long ms) {
        try { Thread.sleep(ms); }
        catch (InterruptedException e) { }
    }

    static String select() {
        selects.incrementAndGet();
        dormir(200);
        return "19.90";
    }

    static class Jvm {
        Map<String, String> redis;
        Modo modo;
        Map<String, CompletableFuture<String>> carga =
            new ConcurrentHashMap<>();

        Jvm(Map<String, String> r, Modo m) {
            redis = r; modo = m;
        }

        String get(String chave) {
            if (modo == Modo.REDIS_TRAVA)
                esperarTrava();
            String v = redis.get(chave);
            if (v != null) return v;
            return switch (modo) {
                case SEM_SYNC, SYNC_REDIS ->
                    carregar(chave);
                case REDIS_TRAVA -> comTrava(chave);
                case CAFFEINE -> porChave(chave);
            };
        }

        String carregar(String chave) {
            String v = select();
            redis.put(chave, v);
            return v;
        }

        void esperarTrava() {
            while (redis.containsKey("precos~lock"))
                dormir(50);
        }

        String comTrava(String chave) {
            while (redis.putIfAbsent("precos~lock", "x")
                    != null)
                esperarTrava();
            try {
                String v = redis.get(chave);
                return v != null ? v : carregar(chave);
            } finally {
                redis.remove("precos~lock");
            }
        }

        String porChave(String chave) {
            var minha = new CompletableFuture<String>();
            var outra = carga.putIfAbsent(chave, minha);
            if (outra != null) return outra.join();
            String v = carregar(chave);
            minha.complete(v);
            carga.remove(chave);
            return v;
        }
    }

    static void rodar(Modo modo)
            throws Exception {
        selects.set(0);
        var a = new ConcurrentHashMap<String, String>();
        var b = modo == Modo.CAFFEINE
            ? new ConcurrentHashMap<String, String>()
            : a;
        a.put("precos::7", "8.50");
        b.put("precos::7", "8.50");
        var pods = List.of(
            new Jvm(a, modo), new Jvm(b, modo));
        var largada = new CountDownLatch(1);
        var ts = new ArrayList<Thread>();
        for (var pod : pods)
            for (int k = 0; k < 3; k++)
                ts.add(Thread.ofVirtual().start(() -> {
                    espera(largada);
                    pod.get("precos::42");
                }));
        long[] ms = {0};
        ts.add(Thread.ofVirtual().start(() -> {
            espera(largada);
            dormir(30);
            long t0 = System.nanoTime();
            pods.get(0).get("precos::7");
            ms[0] = (System.nanoTime() - t0) / 1_000_000;
        }));
        largada.countDown();
        for (var t : ts) t.join();
        System.out.printf("%-11s SELECTs: %d"
            + " | outra chave esperou: %s%n", modo,
            selects.get(), ms[0] > 100 ? "sim" : "não");
    }

    static void espera(CountDownLatch l) {
        try { l.await(); }
        catch (InterruptedException e) { }
    }

    public static void main(String[] args)
            throws Exception {
        for (Modo m : Modo.values()) rodar(m);
    }
}
```

```output
SEM_SYNC    SELECTs: 6 | outra chave esperou: não
SYNC_REDIS  SELECTs: 6 | outra chave esperou: não
REDIS_TRAVA SELECTs: 1 | outra chave esperou: sim
CAFFEINE    SELECTs: 2 | outra chave esperou: não
```

```notes
52 = "Toda operação do cache espera a trava, até a de outra chave."
58 = "A trava é do cache, não da entrada."
71 = "Por chave, como o Caffeine: quem chega depois espera o mesmo futuro."
```

## incidente-upgrade.log

{{quiz:c3-incident-1}}

## TravaRedis.java

```java
import java.util.*;

public class TravaRedis {
    record Trava(String dono, long expira) {}
    static Map<String, Trava> redis =
        new HashMap<>();
    static long agora = 0;   // segundos

    // SET lock token NX PX 30000
    static boolean pegar(String token) {
        Trava t = redis.get("lock");
        if (t != null && t.expira() > agora)
            return false;
        redis.put("lock",
            new Trava(token, agora + 30));
        return true;
    }

    static void liberar(String token,
                        boolean cego) {
        Trava t = redis.get("lock");
        if (cego || t != null
                && t.dono().equals(token))
            redis.remove("lock");
    }

    public static void main(String[] args) {
        for (boolean cego : List.of(true, false)) {
            redis.clear(); agora = 0;
            pegar("A");
            agora = 40;   // A parou 40 s num GC
            pegar("B");   // a de A expirou
            liberar("A", cego);
            System.out.println(
                (cego ? "DEL cego:  " : "com token: ")
                + "C entra junto com B? "
                + (pegar("C") ? "sim" : "não"));
        }
    }
}
```

```output
DEL cego:  C entra junto com B? sim
com token: C entra junto com B? não
```

```notes
9 = "No Spring: `opsForValue().setIfAbsent(chave, token, Duration)`."
22 = "No Redis de verdade, GET e DEL vão num script Lua, atômico no servidor."
```

```panel
kind = "list"
title = "Limites que não são de código"
items = [
  "Pausa de GC (Garbage Collector, Coletor de Lixo) maior que o TTL da trava.",
  "Replicação assíncrona: o failover pode perder a trava. A correção vem do banco (UNIQUE, versão) ou de um fencing token.",
  "Use `StringRedisTemplate`: o `RedisTemplate<Object, Object>` grava até a chave em bytes Java, e o `redis-cli` não acha `pedido:1`.",
]
```

# MongoDB: o que o Spring não faz por você

- @Indexed, @CompoundIndex e unique são só metadado: a criação automática vem desligada, então crio o índice explicitamente e limpo as duplicatas antes.
- Escrita que depende do estado atual vai por MongoTemplate.updateFirst; ler, mudar e save() troca o documento inteiro, a não ser com @Version.
- @Transactional no Mongo precisa de MongoTransactionManager e replica set; sem o bean, cada save vale sozinho.

## ideia.md

```md
# Repositório, template, índice, transação
- **CRUD** (Create, Read, Update, Delete; Criar, Ler, Atualizar, Apagar) e consulta simples: `MongoRepository`.
- Escrita que depende do estado atual: `MongoTemplate.updateFirst` com a condição no filtro (`$push`, `$inc`). É atômica no documento, e `getModifiedCount` diz se a condição valia.
- `save()` troca o documento inteiro e perde a escrita de quem salvou no meio. Com `@Version`, o save velho falha com `OptimisticLockingFailureException`.
- `@Indexed` é só metadado, e a criação automática vem desligada. Índice é migração: criado de forma explícita. Para índice único, limpe as duplicatas antes, porque o MongoDB recusa.
- Transação multi-documento: `MongoTransactionManager` (o Boot não cria) e replica set (conjunto de réplicas). Antes disso, mantenha junto no mesmo documento o que muda junto.
```

```panel
kind = "table"
title = "O que o Spring não faz"
caption = "No teste, o Testcontainers 2 sobe o MongoDB avulso: use `withReplicaSet()`. Com JPA junto há dois gerenciadores: diga qual cada método usa."
header = ["Você escreve", "O Spring faz", "Falta você"]
rows = [
  ["`@Indexed(unique = true)`", "guarda metadado", "criar o índice"],
  ["`save(p)`", "troca o documento inteiro", "`@Version` ou `updateFirst` com condição"],
  ["`@Transactional`", "nada no Mongo sem o bean", "`MongoTransactionManager` + replica set"],
]
```

## incidente-duplicados.log

{{quiz:c4-incident-1}}

## IndiceEtiqueta.java

```java
import java.lang.annotation.*;
import java.util.*;

public class IndiceEtiqueta {
    @Retention(RetentionPolicy.RUNTIME)
    @interface Indexed {
        boolean unique() default false;
    }

    record Pedido(
        @Indexed(unique = true) String numero,
        String cliente) {}

    static List<Pedido> colecao = new ArrayList<>();
    static boolean indice = false;

    static boolean repete(Pedido p) {
        return colecao.stream()
            .anyMatch(x ->
                x.numero().equals(p.numero()));
    }

    static void inserir(Pedido p) {
        if (indice && repete(p))
            throw new IllegalStateException(
                "E11000 duplicate key: " + p.numero());
        colecao.add(p);
    }

    // o que auto-index-creation faria na subida
    static void criarIndices() {
        for (var c : Pedido.class
                .getRecordComponents()) {
            var i = c.getAnnotation(Indexed.class);
            if (i == null || !i.unique()) continue;
            var vistos = new HashSet<String>();
            for (var p : colecao)
                if (!vistos.add(p.numero()))
                    throw new IllegalStateException(
                        "duplicata: " + p.numero());
            indice = true;
        }
    }

    public static void main(String[] args) {
        inserir(new Pedido("1001", "ana"));
        inserir(new Pedido("1001", "rui"));
        System.out.println("sem índice: "
            + colecao.size() + " pedidos 1001");
        try { criarIndices(); }
        catch (IllegalStateException e) {
            System.out.println(
                "criar: " + e.getMessage());
        }
        colecao.remove(1);   // limpa a duplicata
        criarIndices();
        try { inserir(new Pedido("1001", "rui")); }
        catch (IllegalStateException e) {
            System.out.println(
                "inserir: " + e.getMessage());
        }
    }
}
```

```output
sem índice: 2 pedidos 1001
criar: duplicata: 1001
inserir: E11000 duplicate key: 1001
```

```notes
26 = "E11000 é o erro de chave duplicada do MongoDB."
34 = "É isto que o auto-index-creation faria na subida de cada pod: ler a anotação e criar o índice."
```

# Mais fundo: o que o entrevistador cava

- Sem transactionAware(), o evict pode rodar antes do commit e um leitor regrava o valor velho por um TTL inteiro; mesmo com ele sobra a corrida do cache-aside.
- Valor ilegível com sync: o usuário recebe a resposta certa, mas o valor quebrado fica e toda leitura vai ao banco até expirar. O prefixo versionado é a correção de fundo.
- Índice se cria como migração, e OptimisticLockingFailureException pede refazer a operação inteira, não repetir o save.

## incidente-evict.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# Quando o cache falha por dentro
- Com `LoggingCacheErrorHandler`, o valor ilegível vira miss e o método roda. O que sobra depende de ter `sync` ou não.
- O serializador genérico, com validador permissivo, deixa desserializar tipos que você não esperava.
- `auto-index-creation` ligado cria índices na subida de cada pod, contra produção: build pesado em coleção grande, e conflito de nome derruba a subida. Índice é migração, conferido com `explain()` e `getIndexes()`.
- `OptimisticLockingFailureException`: repetir o `save` não adianta, o objeto tem a versão velha. Releia e refaça a operação inteira, fora da transação.
- `TransientTransactionError` em transação multi-documento: repita a transação inteira. Mantenha-a curta, com `w: majority`.
```

```panel
kind = "table"
title = "Valor ilegível: com e sem sync"
caption = "O comportamento do sync é do Spring Framework 6.2 em diante. A correção de fundo é o prefixo versionado, `v2:`."
header = ["Fluxo", "O que falha", "Depois"]
rows = [
  ["sem sync (get, método, put)", "só o get", "O erro vira miss e o put regrava por cima: o cache se cura."],
  ["com sync (get com loader)", "a operação inteira", "O usuário recebe a resposta certa, mas não há put: o valor quebrado fica e toda leitura vai ao banco até expirar."],
]
```
