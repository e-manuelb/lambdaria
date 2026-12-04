+++
title = "Árvores, índices e segredos"
npc = "Astrônomo Ramagem"
hello = [
  "Daqui já se vê boa parte da torre, aprendiz.",
  "Árvores, índices, senhas e segredos: cada porta leva a um assunto maior.",
]
after = "Senha com sal e lentidão, árvore sempre equilibrada. Agora você vê longe."

[techniques.balanced-bst]
name = "Árvore que se balanceia"
desc = "Chaves inseridas em ordem entortam a árvore simples em O(n); AVL ou rubro-negra gira nós e mantém a altura em O(log n)."

[techniques.inverted-index]
name = "Índice invertido"
desc = "Palavra para conjunto de páginas numa tabela hash; buscar várias palavras é a interseção."

[techniques.slow-password-hash]
name = "Hash lento com sal"
desc = "Senha se guarda com bcrypt ou Argon2, lentos de propósito e com sal; SHA-256 é para integridade."
+++

# A altura é o custo

- Numa BST, buscar e inserir custam a altura: O(log n) se está equilibrada, O(n) se as chaves chegam em ordem.
- TreeMap e TreeSet são rubro-negras: giram nós a cada inserção e garantem O(log n). Também dão o próximo, o anterior e intervalos, o que o HashMap não faz.
- Banco usa B-tree porque o custo é ler página: centenas de chaves por nó, 3 ou 4 níveis para bilhões de linhas, e os níveis de cima ficam no cache.

## ideia.md

```md
# A altura é o custo
- **BST** (Binary Search Tree, Árvore Binária de Busca): menores à esquerda, maiores à direita.
- Buscar e inserir descem um nível por pergunta: custam **O(altura)**.
- Equilibrada, a altura é ~log₂ n. Chaves em ordem vão sempre para o mesmo lado: a árvore vira lista, **O(n)**.
- **AVL** (de Adelson-Velsky e Landis, os autores) e **rubro-negra** giram nós a cada inserção e mantêm O(log n).
- `TreeMap` e `TreeSet` são rubro-negras prontas.
- **B-tree**: nó largo, do tamanho de uma página de disco, com centenas de chaves.
```

```notes
4 = "Quando a quantidade dobra, a árvore equilibrada ganha só 1 nível."
6 = "Use TreeMap quando precisar do próximo a partir de x ou de um intervalo. O resto fica no HashMap."
```

```panel
kind = "table"
title = "Altura com 1 bilhão de chaves"
caption = "No disco, cada nível pode custar uma leitura de página."
header = ["Árvore", "Níveis"]
rows = [
  ["BST torta (chaves em ordem)", "10⁹"],
  ["BST perfeita", "~30"],
  ["rubro-negra", "até ~60"],
  ["B-tree, 500 chaves por nó", "4"],
]
```

## Arvore.java

```java
import java.util.List;
import java.util.TreeSet;

public class Arvore {
    static class No {
        int chave;
        No esq, dir; // menores, maiores
        No(int c) { chave = c; }
    }

    // "maior ou menor?" até achar um galho vazio
    static No inserir(No no, int c) {
        if (no == null) return new No(c);
        if (c < no.chave) no.esq = inserir(no.esq, c);
        else if (c > no.chave)
            no.dir = inserir(no.dir, c);
        return no;
    }

    // altura = máximo de perguntas numa busca
    static int altura(No no) {
        if (no == null) return 0;
        return 1 + Math.max(altura(no.esq),
                            altura(no.dir));
    }

    public static void main(String[] args) {
        var ordens = List.of(
            List.of(1, 2, 3, 4, 5, 6, 7),
            List.of(4, 2, 6, 1, 3, 5, 7));
        for (List<Integer> ordem : ordens) {
            No raiz = null;
            for (int c : ordem)
                raiz = inserir(raiz, c);
            System.out.println(ordem + " -> altura "
                + altura(raiz));
        }
        // TreeSet: rubro-negra, se balanceia sozinha
        var set = new TreeSet<>(ordens.get(0));
        System.out.println("TreeSet, primeiro > 5: "
            + set.higher(5));
    }
}
```

```output
[1, 2, 3, 4, 5, 6, 7] -> altura 7
[4, 2, 6, 1, 3, 5, 7] -> altura 3
TreeSet, primeiro > 5: 6
```

```notes
30 = "Mesmos 7 números, só muda a ordem."
39 = "Rubro-negra: recebeu 1..7 em ordem e continua rasa."
```

## incidente-pilha.log

{{quiz:c1-incident-1}}

# Índice invertido: do LIKE ao buscador

- Índice invertido é palavra → documentos numa tabela hash. Busca E é a interseção dos conjuntos (retainAll); busca OU é a união.
- A B-tree só ajuda no começo do texto: LIKE '%x%' varre a tabela. Texto livre pede índice invertido: GIN no PostgreSQL, Lucene, Elasticsearch.
- MapReduce tem map, agrupar e reduce. O agrupamento usa o hash da chave, então a mesma palavra vai sempre ao mesmo redutor, como a partição do Kafka.

## ideia.md

```md
# Palavra → páginas
- A **B-tree** ordena o texto pelo começo, como um dicionário: desce até "fura…", mas não acha "…fura…" no meio.
- É o índice remissivo do livro. Em Java, um `Map<String, Set<String>>`.
- Montar custa O(total de palavras). Cada palavra custa uma consulta O(1).
- Busca **E**: interseção dos conjuntos. Busca **OU**: união.
- É o que existe por dentro do Lucene, do Elasticsearch e do GIN.
- Para montar com muitas máquinas: **MapReduce**, em três fases.
```

```notes
6 = "GIN (Generalized Inverted Index, Índice Invertido Generalizado) é o do PostgreSQL. Com a extensão pg_trgm, ele indexa pedaços de 3 letras e acelera LIKE com %."
```

```panel
kind = "table"
title = "O índice de três páginas"
caption = "A: \"oi, tudo bem por lá\". B: \"oi, aqui é o adit\". C: \"lá vamos nós\"."
header = ["Palavra", "Páginas"]
rows = [
  ["oi", "A, B"],
  ["lá", "A, C"],
  ["adit", "B"],
]
```

```panel
kind = "flow"
title = "MapReduce em 3 fases"
caption = "Mesma chave, mesmo destino: é como o Kafka escolhe a partição e garante a ordem por chave."
steps = [
  "Map",
  "Agrupar",
  "Reduce",
]
```

## incidente-like.log

{{quiz:c2-incident-1}}

## Indice.java

```java
import java.util.*;

public class Indice {
    // palavra → páginas onde ela aparece
    static Map<String, Set<String>> indice =
        new HashMap<>();

    static void indexar(String pag, String txt) {
        for (String p : txt.split(" "))
            indice.computeIfAbsent(p,
                k -> new TreeSet<>()).add(pag);
    }

    // busca E: só páginas com todas as palavras
    static Set<String> buscar(String consulta) {
        Set<String> res = null;
        for (String p : consulta.split(" ")) {
            var pags = indice.getOrDefault(
                p, Set.of());
            if (res == null) res = new TreeSet<>(pags);
            else res.retainAll(pags);
        }
        return res;
    }

    public static void main(String[] args) {
        indexar("A", "oi tudo bem por lá");
        indexar("B", "oi aqui é o adit");
        indexar("C", "lá vamos nós");
        var buscas = List.of("oi", "oi adit", "oi nós");
        for (String c : buscas) {
            var r = buscar(c);
            System.out.println(c + ": "
                + (r.isEmpty() ? "nenhuma" : r));
        }
    }
}
```

```output
oi: [A, B]
oi adit: [B]
oi nós: nenhuma
```

```notes
11 = "Só para a saída sair em ordem. O HashSet também serve."
21 = "Fica só com o que está nos dois conjuntos: é o E da busca."
```

# Certeza ou memória: filtro de Bloom

- O Bloom acende k bits com k funções hash. Um apagado: com certeza não. Todos acesos: provavelmente sim. Falso negativo nunca acontece.
- Uso para pular uma busca cara por item quase sempre ausente, como o Cassandra antes de abrir cada arquivo. O falso positivo custa só a busca que eu já faria.
- A memória é fixa, ~10 bits por item para 1% de erro. Remover não dá: zerar bits compartilhados cria falso negativo.
- Antes de uma estrutura aproximada, pergunto "precisa ser exato?". HyperLogLog serve para painel; para cobrança, conto os distintos de verdade.

## ideia.md

```md
# Já vi isto antes?
- Um painel de m lâmpadas apagadas: em Java, um `BitSet`.
- Guardar: k funções hash apontam k lâmpadas, e você as acende. O item em si não fica guardado.
- Perguntar: alguma das k apagada, **com certeza não**. Todas acesas, **provavelmente sim**.
- Uso: pular a busca cara por item quase sempre ausente. Cassandra e RocksDB consultam o filtro antes de abrir cada arquivo.
- Memória fixa: ~10 bits por item para 1% de erro, contra o item inteiro no `HashSet`.
- Primo dele, o **HyperLogLog** responde "quantos distintos?" com poucos KB e um erro pequeno.
```

```notes
4 = "O alarme que toca sem ladrão é o falso positivo. O ladrão que entra sem alarme nunca acontece."
```

```panel
kind = "bars"
title = "Guardar 1 bilhão de endereços"
caption = "Endereços de ~60 letras. O Bloom gasta 9,6 bits por endereço, tenha ele 10 ou 100 letras."
unit = "GB"
items = [
  { label = "HashSet", value = 92.0, color = "erro", text = "~92 GB" },
  { label = "Bloom a 1%", value = 1.2, color = "ok", text = "~1,2 GB" },
]
```

## Bloom.java

```java
import java.util.*;

public class Bloom {
    static final int M = 128; // lâmpadas (bits)
    static final int K = 3;   // funções hash
    static BitSet lampadas = new BitSet(M);

    static int hash(String s, int h) { // FNV-1a
        for (char c : s.toCharArray()) {
            h ^= c;
            h *= 0x01000193;
        }
        h ^= h >>> 16; h *= 0x85ebca6b; // mistura
        h ^= h >>> 13; h *= 0xc2b2ae35;
        return h ^ (h >>> 16);
    }

    static int[] posicoes(String s) {
        int h1 = hash(s, 0x811c9dc5);
        int h2 = hash(s, 0x9747b28c) | 1;
        int[] p = new int[K];
        for (int i = 0; i < K; i++)
            p[i] = Integer.remainderUnsigned(
                h1 + i * h2, M);
        return p;
    }

    static void guardar(String s) {
        for (int p : posicoes(s)) lampadas.set(p);
    }

    static boolean talvezContenha(String s) {
        for (int p : posicoes(s))
            if (!lampadas.get(p)) return false;
        return true; // provavelmente sim
    }

    public static void main(String[] a) {
        var w = "wikipedia.org";
        System.out.println("lâmpadas "
            + Arrays.toString(posicoes(w)));
        guardar(w);
        boolean n = talvezContenha("netflix.com");
        System.out.println("netflix.com: " + (n
            ? "provavelmente sim" : "com certeza não"));
        for (int i = 1; i <= 49; i++)
            guardar("site" + i + ".com.br");
        int falsos = 0;
        for (int i = 0; i < 1000; i++)
            if (talvezContenha("teste" + i + ".org"))
                falsos++;
        double conta = Math.pow(
            1 - Math.exp(-K * 50.0 / M), K);
        var br = Locale.of("pt", "BR");
        System.out.printf(br,
            "alarme falso medido: %.1f%%%n",
            falsos / 10.0);
        System.out.printf(br,
            "alarme falso pela conta: %.1f%%%n",
            conta * 100);
        System.out.println("memória: " + M / 8
            + " bytes, para 1 ou 1 milhão");
    }
}
```

```output
lâmpadas [78, 51, 24]
netflix.com: com certeza não
alarme falso medido: 31,1%
alarme falso pela conta: 32,9%
memória: 16 bytes, para 1 ou 1 milhão
```

```notes
24 = "Dois hashes geram os k: h1 + i·h2."
34 = "Basta uma apagada para ter certeza."
53 = "Com 50 itens, 86 das 128 lâmpadas estão acesas: as k de um item novo já foram acesas por outros. É o alarme falso."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Hash rápido, hash lento

- SHA-256 é uma impressão digital: mesmo texto, mesmo hash; uma letra muda tudo; não dá para voltar.
- Rápido é bom para integridade (checksum, ETag, deduplicar) e ruim para senha: uma GPU testa bilhões de palpites por segundo.
- Senha vai com bcrypt ou Argon2, lentos de propósito e com sal por usuário, então senhas iguais viram hashes diferentes. No Spring, é um PasswordEncoder como @Bean.

## ideia.md

```md
# Hash rápido, hash lento
- **SHA-256** (Secure Hash Algorithm, Algoritmo de Hash Seguro) é uma impressão digital de tamanho fixo.
- Mesmo texto, mesmo hash. Uma letra muda tudo. Não dá para fazer o caminho de volta.
- Por ser rápido, serve para **integridade**: checksum de arquivo, ETag, deduplicar.
- Para senha, rápido é o problema: com o banco vazado, uma **GPU** (Graphics Processing Unit, Unidade de Processamento Gráfico) testa bilhões de palpites por segundo.
- O **sal** é aleatório e diferente por usuário: senhas iguais viram hashes diferentes.
- O Diffie-Hellman combina a chave da conexão em público: é o que o TLS (Transport Layer Security, Segurança da Camada de Transporte) faz. Fundo na Cidadela.
```

```notes
6 = "O sal entra na senha antes do hash. Assim cada usuário vira um ataque à parte, e uma tabela pronta de hash → senha comum deixa de servir."
```

```panel
kind = "table"
title = "Qual hash para quê"
header = ["Para", "Use"]
rows = [
  ["checksum, ETag", "SHA-256"],
  ["HashMap, Bloom", "hash não criptográfico (`hashCode`, Murmur): espalha, não protege"],
  ["senha", "bcrypt ou Argon2, com sal"],
  ["comparar token", "`MessageDigest.isEqual`, sem atalho de tempo"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## Senhas.java

```java
import java.security.MessageDigest;
import java.util.HexFormat;
import org.springframework.security.crypto.bcrypt.*;

public class Senhas {
    static String sha256(String s) throws Exception {
        byte[] h = MessageDigest.getInstance("SHA-256")
            .digest(s.getBytes());
        return HexFormat.of().formatHex(h, 0, 8);
    }

    public static void main(String[] a)
            throws Exception {
        String senha = "laranja123"; // ana e bia
        System.out.println("SHA ana: " + sha256(senha));
        System.out.println("SHA bia: " + sha256(senha));

        // no Spring Boot: um @Bean PasswordEncoder
        var bcrypt = new BCryptPasswordEncoder(10);
        String ana = bcrypt.encode(senha);
        String bia = bcrypt.encode(senha);
        System.out.println("bcrypt: "
            + ana.substring(0, 7) + "...");
        System.out.println("ana igual a bia? "
            + ana.equals(bia));
        System.out.println("login da ana: "
            + bcrypt.matches(senha, ana));
    }
}
```

```output
SHA ana: 5391cf64932e26fe
SHA bia: 5391cf64932e26fe
bcrypt: $2a$10$...
ana igual a bia? false
login da ana: true
```

```notes
9 = "Só os 8 primeiros bytes, em hexadecimal, para caber na tela."
19 = "Custo 2^10 rodadas: subir 1 dobra o tempo de quem ataca, e o seu."
20 = "O sal sorteado vai dentro do próprio hash."
```

# Mais fundo: o que o entrevistador cava

- A rubro-negra garante que o caminho mais longo tenha no máximo o dobro do mais curto: altura até ~2 log n, ainda O(log n).
- Desde o Java 8, um balde do HashMap com 8 colisões, numa tabela de 64 ou mais posições, vira rubro-negra: a busca nele cai de O(n) para O(log n).
- Na B+tree os dados ficam só nas folhas, encadeadas: o range scan desce uma vez e segue de folha em folha.
- Bloom a 1% custa ~9,6 bits por item e 7 hashes; dividir o erro por 10 custa ~4,8 bits a mais. Se encheu, reconstrua maior a partir da fonte, ou use um scalable Bloom.

## arvores.md

```md
# Árvores por dentro
- A **rubro-negra** não é perfeita: o caminho mais longo tem no máximo o dobro do mais curto. Altura até ~2 log n.
- Desde o Java 8, um balde do `HashMap` com 8 colisões, numa tabela de 64 ou mais posições, vira rubro-negra: de O(n) para O(log n).
- **B-tree** com 500 chaves por nó: 500³ = 125 milhões de entradas em 3 níveis.
- **B+tree**: os dados ficam só nas folhas, e cada folha aponta para a próxima.
- `WHERE data BETWEEN ...` desce uma vez até a 1ª folha e segue de folha em folha.
```

```notes
3 = "TREEIFY_THRESHOLD = 8 e MIN_TREEIFY_CAPACITY = 64. Com 6 ou menos, o balde volta a ser lista."
4 = "Os níveis de cima são poucos e muito usados, então ficam no cache: na prática, uma ou duas leituras reais."
```

```panel
kind = "table"
title = "Rubro-negra × B+tree"
header = ["", "Rubro-negra", "B-tree / B+tree"]
rows = [
  ["Chaves por nó", "1", "centenas (cabe numa página)"],
  ["Altura com 1 bilhão", "~30 a 60", "3 ou 4"],
  ["Feita para", "memória", "disco (leituras de página)"],
]
```

## Dimensionar.java

```java
import java.util.Locale;

public class Dimensionar {
    static final Locale BR = Locale.of("pt", "BR");
    static final double LN2 = Math.log(2);
    static final String LINHA =
        "%4.1f%%: %4.1f bits/item, k=%2d, %3.0f MB%n";

    static double bits(double n, double erro) {
        return -n * Math.log(erro) / (LN2 * LN2);
    }

    public static void main(String[] a) {
        double n = 100_000_000; // itens esperados
        double[] erros = {0.1, 0.01, 0.001};
        for (double p : erros) {
            double m = bits(n, p);
            long k = Math.round(m / n * LN2);
            System.out.printf(BR, LINHA,
                p * 100, m / n, k, m / 8 / 1e6);
        }
        // planejado para 1%, mas chegou o triplo
        double m = bits(n, 0.01);
        int k = 7;
        double erro = Math.pow(
            1 - Math.exp(-k * 3 * n / m), k);
        System.out.printf(BR,
            "com o triplo de itens: %.0f%%%n",
            erro * 100);
    }
}
```

```output
10,0%:  4,8 bits/item, k= 3,  60 MB
 1,0%:  9,6 bits/item, k= 7, 120 MB
 0,1%: 14,4 bits/item, k=10, 180 MB
com o triplo de itens: 44%
```

```notes
10 = "Na prática, BloomFilter.create(funnel, esperados, 0.01) do Guava faz essa conta."
18 = "O k ideal é ~0,7 × bits por item."
26 = "A conta da página: (1 − e^(−k·n/m))^k, com o painel calculado para n, recebendo 3n."
```

## incidente-bloom.log

{{quiz:c5-incident-1}}
