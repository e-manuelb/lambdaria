+++
title = "Tabelas hash"
npc = "Alquimista Fiola"
hello = [
  "Mil frascos, e eu acho qualquer um sem procurar.",
  "Minha máquina diz a gaveta pelo nome. Sempre a mesma gaveta.",
]
after = "Armário cheio demais vira caderno bagunçado. Dobre antes."

[techniques.spreading-hash]
name = "Hash que espalha"
desc = "A função hash precisa ser consistente e espalhar bem; se tudo cai na mesma gaveta, a busca vira O(n)."

[techniques.load-factor]
name = "Dobrar e recalcular"
desc = "Passou do fator de carga, dobre as gavetas e recalcule a gaveta de cada item, porque o resto da divisão muda."

[techniques.lru-cache]
name = "Cache LRU"
desc = "HashMap mais lista duplamente encadeada: get e put em O(1), e sai quem foi usado há mais tempo."
+++

# A gaveta pela conta

- Tabela hash é um array de gavetas com uma função hash na frente: gaveta = hash(chave) % gavetas.
- Achar não depende de quantos itens existem: O(1) em média, contra O(n) da pesquisa simples e O(log n) da binária.
- A função precisa ser consistente e espalhar bem. Colisão vira uma listinha, conferida com equals.
- Hash não guarda ordem: "o próximo depois de X" pede TreeMap.

## ideia.md

```md
# A máquina que diz a gaveta
- **Função hash**: chave → número → resto da divisão pelo número de gavetas = gaveta.
- **Consistente**: depende só da chave. Nunca de relógio, sorteio ou estado da tabela.
- **Espalha bem**: chaves diferentes caem, de preferência, em gavetas diferentes.
- **Colisão**: duas chaves na mesma gaveta, como duas mochilas no mesmo armário da academia.
- A gaveta guarda uma listinha (**encadeamento**), e a busca confere item a item com `equals`.
- Lista curta, rápido. Tudo numa gaveta, lento como ler o caderno inteiro.
- A gaveta sai de uma conta, então o hash não guarda ordem. Para "a 1ª chave depois de X" ou listar em ordem: `TreeMap`, O(log n), com `ceilingEntry(x)`.
```

```notes
2 = "\"maçã\" na soma das letras dá 18; 18 % 10 = gaveta 8. Toda vez."
```

```panel
kind = "table"
title = "Quanto custa produto 487? (530 itens)"
caption = "Saída do PrecosMercado.java da página. A conta da gaveta não olha os outros itens."
header = ["Busca", "Passos"]
rows = [
  ["pesquisa simples, O(n)", "517"],
  ["pesquisa binária, O(log n)", "9"],
  ["`HashMap`, O(1)", "1 consulta"],
]
```

## Hash.java

```java
public class Hash {
    static int primeiraLetra(String s, int n) {
        return s.charAt(0) % n;
    }

    static int djb2(String s, int n) {
        long h = 5381;
        for (char c : s.toCharArray())
            h = (h * 33 + c) & 0xFFFFFFFFL;
        return (int) (h % n);
    }

    static void encher(String nome, boolean bom) {
        String[] itens = {"abacate", "abacaxi",
            "alface", "alho", "amora", "arroz",
            "azeite", "aveia"};
        int[] gavetas = new int[16];
        for (String s : itens)
            gavetas[bom ? djb2(s, 16)
                        : primeiraLetra(s, 16)]++;
        int maior = 0;
        for (int g : gavetas)
            maior = Math.max(maior, g);
        System.out.println(nome
            + ": maior listinha = " + maior);
    }

    public static void main(String[] args) {
        System.out.println("8 itens em 16 gavetas: "
            + "fator " + 8 / 16.0);
        encher("1ª letra", false);
        encher("djb2    ", true);
    }
}
```

```output
8 itens em 16 gavetas: fator 0.5
1ª letra: maior listinha = 8
djb2    : maior listinha = 1
```

```notes
3 = "Todos começam com \"a\": 97 % 16 = 1. Tudo na gaveta 1."
9 = "Corta em 32 bits, sempre do mesmo jeito: a máquina continua consistente."
```

```panel
kind = "list"
title = "Máquinas que não servem"
items = [
  "Sempre 1: consistente, mas tudo colide.",
  "Sorteio: inconsistente, nunca mais acha.",
  "\"Próxima gaveta vazia\": depende do armário, não da chave.",
  "Nº de letras: \"maçã\" e \"pera\" colidem.",
]
```

# Cheio demais: dobrar e recalcular

- Fator de carga = itens ÷ gavetas. O HashMap começa com 16 gavetas e dobra ao passar de 12 (16 × 0,75).
- Ao dobrar, todo item é recalculado, porque o resto da divisão muda.
- Redimensionar é O(n), mas dobrar deixa isso raro: cada inserção é O(1) amortizado.
- O(1) é caso médio. Tudo numa gaveta dá O(n), ou O(log n) com a gaveta em árvore do Java 8.

## ideia.md

```md
# Cheio demais: dobre e recalcule
- **Fator de carga** = itens ÷ gavetas. Muita tabela didática dobra em 0,7; o `HashMap`, em **0,75**.
- Padrão: 16 gavetas. O 13º item passa de 16 × 0,75 = 12, e a tabela dobra para 32.
- Ao dobrar, **todo item é recalculado**: o resto da divisão muda com o novo total.
- Custa O(n), mas fica raro: n + n/2 + n/4... < 2n. Cada inserção sai **O(1) amortizado**, como no `ArrayList`.
- O(1) é **caso médio**: hash que espalha e carga limitada. Tudo numa gaveta: **O(n)**.
- `new HashMap<>(1000)` é capacidade, não itens. Para n itens sem redimensionar: `HashMap.newHashMap(n)` (Java 19+).
```

```notes
2 = "Por que não 1,0? Quase cheio, cada item novo quase sempre cai em gaveta ocupada. 0,75 troca memória (gavetas vazias) por tempo."
4 = "Dobrar não salva hash ruim: se tudo tem a mesma 1ª letra, cai tudo junto de novo."
6 = "Java 8+: gaveta com mais de 8 itens, numa tabela de 64+, vira árvore rubro-negra. Aquela gaveta cai para O(log n)."
```

```panel
kind = "table"
title = "Antes e depois de dobrar (djb2)"
caption = "TabelaHashSimples da página: 6 ÷ 8 = 0,75 passou de 0,7. Alguns ficam, outros mudam: só a conta diz quem."
header = ["Item", "8 gavetas", "16 gavetas"]
rows = [
  ["leite", "0", "8"],
  ["ovos", "4", "12"],
  ["maçã", "5", "13"],
  ["banana", "6", "6"],
  ["abacate", "6", "6"],
  ["pão", "7", "7"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# hashCode escolhe a gaveta, equals decide

- hashCode() escolhe a gaveta; equals() decide qual item da listinha é o certo.
- Iguais por equals precisam ter o mesmo hashCode. O inverso não vale: hash igual é só colisão.
- Chave de mapa é record ou classe imutável: mudar um campo do hashCode depois do put "some" com o item.

## ideia.md

```md
# Duas peças: hashCode e equals
- `hashCode()` escolhe a gaveta. `equals()` decide qual item da listinha é o certo.
- **Contrato**: iguais por `equals` têm o mesmo `hashCode`. O inverso não vale: hash igual é só colisão.
- Sem `hashCode`, vale o de **identidade**: cada `new` cai numa gaveta, e `get` e `contains` falham.
- Mudar um campo do `hashCode` depois do `put` deixa o item na gaveta antiga: ele "some" e segue ocupando memória.
- Chave de mapa: **record** ou classe imutável.
```

```notes
3 = "Errar o sentido é o erro clássico de entrevista: hash igual não obriga equals igual."
```

```panel
kind = "flow"
title = "O que o get faz"
steps = [
  "`get(chave)`",
  "`hashCode()`",
  "`equals`",
  "valor ou `null`",
]
```

## Contrato.java

```java
import java.util.*;

public class Contrato {
    static class CpfSemHash {
        final String n;
        CpfSemHash(String n) { this.n = n; }
        public boolean equals(Object o) {
            return o instanceof CpfSemHash c
                && c.n.equals(n);
        }
    }

    record Cpf(String n) {}

    public static void main(String[] a) {
        var s1 = new HashSet<CpfSemHash>();
        s1.add(new CpfSemHash("123"));
        System.out.println("sem hashCode: "
            + s1.contains(new CpfSemHash("123")));

        var s2 = new HashSet<Cpf>();
        s2.add(new Cpf("123"));
        System.out.println("record: "
            + s2.contains(new Cpf("123")));

        var k = new ArrayList<>(List.of("a"));
        Map<List<String>, Integer> map =
            new HashMap<>();
        map.put(k, 1);
        k.add("b");
        System.out.println("chave mudou: "
            + map.get(k)
            + " (size " + map.size() + ")");
    }
}
```

```output
sem hashCode: false
record: true
chave mudou: null (size 1)
```

```notes
13 = "O record gera equals e hashCode a partir dos componentes: mesmo n, mesma gaveta."
19 = "Sem hashCode, vale o de identidade: os dois new caem em gavetas diferentes, e o equals nem roda."
30 = "O hash da lista mudou, mas o item ficou na gaveta do hash antigo."
```

## incidente-cache.log

{{quiz:c3-incident-1}}

# Já vi, conta e cache

- Três usos resolvem quase tudo: "já vi?" com HashSet, "quantos?" com merge e cache.
- Primeiro caractere único: conto numa passada e varro a String na outra, porque o HashMap não guarda ordem. O(n) tempo, O(k) espaço.
- LRU é HashMap chave → nó mais lista duplamente encadeada por uso; em Java, LinkedHashMap com accessOrder true.
- Com accessOrder true o get escreve: compartilhado entre threads, precisa de lock ou de uma biblioteca de cache.

## ideia.md

```md
# Três usos que resolvem quase tudo
- **Já vi?** `Set.add` devolve `false` se já existia: deduplica ids de mensagem num passo.
- **Quantos?** `HashMap` com `merge`: cada chave soma 1 na própria gaveta.
- **Cache**: chave → resultado pronto. Com tamanho limitado, alguém precisa sair.
- **LRU** (Least Recently Used, Usado Menos Recentemente): sai quem foi usado há mais tempo.
- LRU = `HashMap` chave → nó + lista duplamente encadeada por uso: get e put em O(1).
- O mapa entrega o nó; a lista sabe quem é o mais antigo. Pronto em Java: `LinkedHashMap` com `accessOrder` true.
```

```notes
2 = "Um voto por eleitor é a idempotência do pagamento: guarde a chave já processada."
7 = "Com accessOrder true, cada get move a entrada para o fim; removeEldestEntry diz quando apagar a mais antiga."
```

```panel
kind = "list"
title = "Em produção"
items = [
  "`HashSet` em memória some no restart e não vale entre instâncias: constraint única no banco ou Redis com TTL.",
  "Cache compartilhado entre threads: Caffeine com `maximumSize`.",
]
```

## Usos.java

```java
import java.util.*;

public class Usos {
    static int primeiroUnico(String s) {
        Map<Character, Integer> conta =
            new HashMap<>();
        for (char c : s.toCharArray())
            conta.merge(c, 1, Integer::sum);
        for (int i = 0; i < s.length(); i++)
            if (conta.get(s.charAt(i)) == 1)
                return i;
        return -1;
    }

    public static void main(String[] a) {
        var vistos = new HashSet<String>();
        var ids = List.of("m1", "m2", "m3", "m2");
        for (String id : ids)
            if (!vistos.add(id))
                System.out.println(
                    "duplicada: " + id);

        String s = "aabbcdc";
        int i = primeiroUnico(s);
        System.out.println("1º único: '"
            + s.charAt(i) + "' no índice " + i);
    }
}
```

```output
duplicada: m2
1º único: 'd' no índice 5
```

```notes
5 = "Só minúsculas? int[26] indexado por c - 'a' é uma tabela hash cuja função é a própria letra."
8 = "Soma 1 na gaveta da chave, ou cria com 1."
9 = "O HashMap não guarda ordem: quem dá a ordem é a String."
```

## armadilha.java

{{quiz:c4-trap-1}}

# Mais fundo: o que o entrevistador cava

- O HashMap mistura h ^ (h >>> 16) e indexa com (n - 1) & hash, que só olha os bits de baixo.
- Se o atacante escolhe as chaves e o hash é público, ele força colisões: limito a entrada, uso semente secreta e gavetas em árvore.
- Com várias instâncias, cache compartilhado com TTL; ao dividir entre nós, consistent hashing ou slots, nunca hash % n.

## ideia.md

```md
# Do hashCode ao índice
- O objeto entrega `hashCode()`, um int de 32 bits.
- O HashMap faz o XOR (eXclusive OR, OU exclusivo) da metade de cima com a de baixo: `h ^ (h >>> 16)`.
- Gavetas sempre em potência de 2; o índice é `(n - 1) & hash`.
- Sem a mistura, hashCodes que só mudam nos bits de cima colidem todos.
```

```notes
4 = "16 gavetas: n - 1 = 15 = 1111 em binário. Só os 4 bits de baixo contam."
```

```panel
kind = "table"
title = "Dois hashCodes, 16 gavetas"
caption = "A árvore da gaveta lotada desce bem com chaves Comparable (String, Integer). Sem isso, pode voltar a percorrer muitos nós."
header = ["hashCode", "sem mistura", "com mistura"]
rows = [
  ["`0x00010000`", "gaveta 0", "gaveta 1"],
  ["`0x00020000`", "gaveta 0", "gaveta 2"],
]
```

## incidente-flood.log

{{quiz:c5-incident-1}}

## ModVsAnel.java

```java
import java.util.*;

public class ModVsAnel {
    // espalha os bits (MurmurHash3)
    static int mix(String s) {
        int h = s.hashCode();
        h ^= h >>> 16; h *= 0x85ebca6b;
        h ^= h >>> 13; h *= 0xc2b2ae35;
        return h ^ (h >>> 16);
    }

    static int mod(String k, int n) {
        return Math.floorMod(mix(k), n);
    }

    // 100 pontos por servidor no anel
    static TreeMap<Integer, Integer> anel(int n) {
        var a = new TreeMap<Integer, Integer>();
        for (int no = 0; no < n; no++)
            for (int v = 0; v < 100; v++)
                a.put(mix(no + "#" + v), no);
        return a;
    }

    static int noAnel(TreeMap<Integer, Integer> a,
                      String k) {
        var e = a.ceilingEntry(mix(k));
        if (e == null) e = a.firstEntry();
        return e.getValue();
    }

    public static void main(String[] args) {
        var a4 = anel(4);
        var a5 = anel(5);
        int n = 10_000, porMod = 0, porAnel = 0;
        for (int i = 0; i < n; i++) {
            String k = "pedido:" + i;
            if (mod(k, 4) != mod(k, 5)) porMod++;
            if (noAnel(a4, k) != noAnel(a5, k))
                porAnel++;
        }
        System.out.println("4 -> 5 nós, "
            + n + " chaves");
        System.out.println("% n : " + porMod
            + " mudam de nó");
        System.out.println("anel: " + porAnel
            + " mudam de nó");
    }
}
```

```output
4 -> 5 nós, 10000 chaves
% n : 8006 mudam de nó
anel: 2164 mudam de nó
```

```notes
27 = "ceilingEntry é o \"próximo no sentido horário\": o mesmo TreeMap do cap. 1. Passou do fim, volta ao começo."
```

```panel
kind = "table"
title = "Quando um nó entra ou sai"
header = ["Estratégia", "Quem muda de nó"]
rows = [
  ["`hash % n`", "quase todas as chaves: o cache esvazia"],
  ["consistent hashing", "só o trecho do anel do nó novo"],
  ["Redis Cluster, 16.384 slots", "só os slots transferidos"],
]
```

```panel
kind = "list"
title = "Cache compartilhado"
items = [
  "Várias instâncias, uma cópia em cada: dado velho e menos acerto.",
  "Redis com TTL e `allkeys-lru`, pagando um salto de rede.",
  "Cache local pequeno na frente para as chaves quentes, se aceitar dado um pouco velho.",
]
```
