+++
title = "Hash rolante: Rabin-Karp e blocos por conteúdo"
npc = "Escriba Rolando"
hello = [
  "Procuro frases em pergaminhos de mil metros. Não releio cada trecho.",
  "Carrego um número da janela e só leio de verdade quando ele bate.",
]
after = "Número igual é suspeita, não prova. Sempre confira o pergaminho."

[techniques.rolling-window]
name = "Janela que rola"
desc = "Atualiza o hash da janela em O(1): tira quem saiu, multiplica pela base, soma quem entrou, com floorMod."

[techniques.check-collision]
name = "Conferir quando o hash bate"
desc = "Hash igual não prova texto igual: confirme com regionMatches antes de registrar o achado."

[techniques.content-defined-chunking]
name = "Corte por conteúdo"
desc = "Corta blocos onde o hash rolante termina em zeros: inserir bytes no começo só muda os blocos perto da inserção."
+++

# O hash polinomial que o Java já usa

- Um hash polinomial lê o texto como um número na base B. O String.hashCode usa base 31, h = 31 * h + c, com overflow de int, e fica em cache na String.
- A fórmula é pública, então colisão se fabrica: "Aa" e "BB" dão 2112, e toda emenda deles também. Foi o HashDoS; desde o JDK 8, gaveta lotada vira árvore, O(log n).
- Hash igual é suspeita, não prova. Com 32 bits, a chance de colisão passa de 50% perto de 77 mil chaves: hashCode não serve de identidade.

## ideia.md

```md
# O hash que o Java já usa
"472" = 4·100 + 7·10 + 2: um **hash polinomial** de base 10. Cada caractere é um dígito.
O `String.hashCode` usa base 31: `h = 31 * h + c` para cada caractere, com overflow de `int`.
A String calcula uma vez e guarda no campo `hash`: chave String no HashMap sai barata.
A fórmula é pública, então **colisão se fabrica**: "Aa" e "BB" dão 2112, e toda emenda deles também.
Foi o **HashDoS** de 2011, negação de serviço (Denial of Service): parâmetros de formulário feitos para cair na mesma gaveta.
Desde o JDK (Java Development Kit, Kit de Desenvolvimento Java) 8, gaveta lotada do HashMap vira **árvore**: pior caso O(log n), não O(n).
```

```notes
3 = "31 é ímpar e primo, e a JVM (Java Virtual Machine, Máquina Virtual Java) troca `31 * h` por `(h << 5) - h`."
7 = "A árvore só vale porque String é Comparable: as chaves que colidem ainda podem ser ordenadas."
```

```panel
kind = "table"
title = "A conta do 2112"
caption = "Baixar o 1º caractere em 1 tira 31; subir o 2º em 31 devolve."
header = ["String", "Conta", "Hash"]
rows = [
  ["\"Aa\"", "65·31 + 97", "2112"],
  ["\"BB\"", "66·31 + 66", "2112"],
]
```

## PolinomioJava.java

```java
import java.util.*;

public class PolinomioJava {
    static int hashComoJava(String s) {
        int h = 0;
        for (int i = 0; i < s.length(); i++)
            h = 31 * h + s.charAt(i);
        return h;
    }

    public static void main(String[] a) {
        System.out.println("Aa à mão: "
            + hashComoJava("Aa")
            + ", hashCode: " + "Aa".hashCode());
        System.out.println("BB: " + "BB".hashCode());
        for (var s : List.of("AaAa", "AaBB",
                "BBAa", "BBBB"))
            System.out.println(s + ": " + s.hashCode());

        // 10 pedaços, cada um Aa ou BB: 2^10 strings
        var hashes = new HashSet<Integer>();
        for (int bits = 0; bits < 1 << 10; bits++) {
            var sb = new StringBuilder();
            for (int k = 0; k < 10; k++)
                sb.append((bits >> k & 1) == 0
                    ? "Aa" : "BB");
            hashes.add(sb.toString().hashCode());
        }
        System.out.println("1024 strings, "
            + hashes.size() + " hash");
    }
}
```

```output
Aa à mão: 2112, hashCode: 2112
BB: 2112
AaAa: 2031744
AaBB: 2031744
BBAa: 2031744
BBBB: 2031744
1024 strings, 1 hash
```

```notes
22 = "É a matéria-prima do HashDoS: mil chaves na mesma gaveta."
```

## incidente-dedup.log

{{quiz:c1-incident-1}}

# Rabin-Karp: a janela que rola

- Rolar a janela custa três contas, O(1): tira quem sai vezes B^(m−1), multiplica por B, soma quem entra, tudo módulo um primo M.
- Quando os hashes batem, confiro com regionMatches. Esperado O(n + m); com muitas colisões, O(n·m).
- Em Java: contas em long, M abaixo de 2³¹, e Math.floorMod porque o % devolve negativo.
- Para um padrão só, uso String.indexOf. Rabin-Karp compensa com muitos padrões do mesmo tamanho ou para achar trechos repetidos.

## ideia.md

```md
# A janela que rola
Procurar 728 numa fita de dígitos: em vez de reler a janela a cada casa, mantenho o **número da janela**.
Rolar custa três contas, **O(1)**: tira quem sai × B^(m−1), multiplica por B, soma quem entra.
Tudo **módulo um primo M**. Em Java: contas em `long`, M abaixo de 2³¹.
Hash bateu? **Confere** com `regionMatches`: pode ser colisão.
Esperado **O(n + m)**. Com muitas colisões, volta a **O(n·m)**.
```

```notes
4 = "Primo espalha os valores. Abaixo de 2³¹, dois valores menores que M multiplicados cabem num long."
```

```panel
kind = "flow"
title = "Base 10, janela 472 → 728"
caption = "Sem reler a janela."
steps = [
  "472",
  "72",
  "720",
  "728",
]
```

```panel
kind = "table"
title = "Quando usar o quê"
caption = "Rabin-Karp: muitos padrões do mesmo tamanho, ou trechos repetidos."
header = ["Caso", "Use"]
rows = [
  ["um padrão", "`String.indexOf`: otimizado, acelerado pela JVM, sem colisão"],
  ["pior caso garantido", "KMP (Knuth-Morris-Pratt)"],
  ["muitos padrões de tamanhos variados", "Aho-Corasick"],
]
```

## RabinKarp.java

```java
public class RabinKarp {
    static final long B = 31, M = 13; // M pequeno

    public static void main(String[] a) {
        String txt = "abracadabra", pad = "abra";
        int m = pad.length();
        long bm = 1; // B^(m-1) mod M
        for (int i = 1; i < m; i++) bm = bm * B % M;
        long hp = 0, hj = 0;
        for (int i = 0; i < m; i++) {
            hp = (hp * B + pad.charAt(i)) % M;
            hj = (hj * B + txt.charAt(i)) % M;
        }
        for (int i = 0; ; i++) {
            if (hp == hj) {
                boolean ok = txt.regionMatches(
                    i, pad, 0, m);
                System.out.println("pos " + i + " "
                    + txt.substring(i, i + m) + ": "
                    + (ok ? "achou" : "colisão"));
            }
            if (i + m >= txt.length()) break;
            long sai = txt.charAt(i) * bm % M;
            hj = Math.floorMod(hj - sai, M);
            hj = (hj * B + txt.charAt(i + m)) % M;
        }
    }
}
```

```output
pos 0 abra: achou
pos 1 brac: colisão
pos 7 abra: achou
```

```notes
7 = "B^(m−1) é calculado uma vez: é o peso do caractere que sai."
15 = "Com M = 13 sobra colisão; com 1.000.000.007 quase nunca, mas a conferência fica."
24 = "O `%` do Java mantém o sinal: hj − sai pode dar negativo. `floorMod` devolve sempre de 0 a M − 1."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Blocos por conteúdo: dois hashes, dois papéis

- Com blocos de tamanho fixo, inserir alguns bytes no começo desloca todos os cortes e nada se reaproveita.
- No corte por conteúdo, uma janela pequena rola e corta onde os últimos k bits do hash são zero: blocos de ~2^k bytes, e os cortes voltam aos mesmos lugares.
- O hash rolante só decide onde cortar. Quem identifica o bloco é o SHA-256: o arquivo vira lista de hashes e só bloco novo sobe.

## ideia.md

```md
# Cortar pelo conteúdo
Livro em blocos de 10 páginas: uma página nova no começo desloca todos os cortes. Nada se reaproveita.
Cortando no fim de cada capítulo, só o 1º bloco muda.
**Chunking por conteúdo**: uma janela de ~48 bytes rola e corta onde os últimos k bits do hash são zero. Blocos de ~2^k bytes.
Cada bloco é chaveado pelo **SHA-256** (Secure Hash Algorithm, Algoritmo de Hash Seguro) num **armazenamento endereçado por conteúdo**.
O arquivo vira uma lista de hashes, e só bloco novo sobe.
restic e Borg deduplicam versões assim. O rsync acha com um checksum rolante o que o destino já tem.
```

```panel
kind = "table"
title = "Dois hashes, dois papéis"
header = ["Papel", "Hash", "Precisa de"]
rows = [
  ["decidir onde cortar", "rolante", "O(1) por byte"],
  ["identificar o bloco", "SHA-256", "resistência a colisão"],
]
```

## Blocos.java

```java
import java.util.*;

public class Blocos {
    static final long B = 256, M = 1_000_000_007L;

    static List<String> porConteudo(String s,
            int w, int bits) {
        var blocos = new ArrayList<String>();
        long bw = 1; // B^(w-1) mod M
        for (int i = 1; i < w; i++) bw = bw * B % M;
        long mascara = (1L << bits) - 1, h = 0;
        int ini = 0;
        for (int i = 0; i < s.length(); i++) {
            if (i >= w) h = Math.floorMod(
                h - s.charAt(i - w) * bw % M, M);
            h = (h * B + s.charAt(i)) % M;
            if (i + 1 - ini >= w
                    && (h & mascara) == 0) {
                blocos.add(s.substring(ini, i + 1));
                ini = i + 1;
            }
        }
        if (ini < s.length())
            blocos.add(s.substring(ini));
        return blocos;
    }

    static List<String> fixos(String s, int tam) {
        var b = new ArrayList<String>();
        for (int i = 0; i < s.length(); i += tam)
            b.add(s.substring(i,
                Math.min(s.length(), i + tam)));
        return b;
    }

    static String reuso(List<String> v1,
            List<String> v2) {
        var antes = new HashSet<>(v1);
        long r = v2.stream()
            .filter(antes::contains).count();
        return String.format(Locale.of("pt", "BR"),
            "%d de %d (%.1f%%)", r, v2.size(),
            100.0 * r / v2.size());
    }

    public static void main(String[] a) {
        String[] p = {"pedido", "cliente",
            "pagamento", "status", "valor",
            "entrega", "nota", "boleto", "pix",
            "cartao"};
        var r = new Random(9);
        var doc = new StringBuilder();
        for (int i = 0; i < 4_000; i++)
            doc.append(p[r.nextInt(p.length)])
                .append(' ');
        String v1 = doc.toString();
        String v2 = "CABEÇALHO NOVO " + v1;
        System.out.println("fixos de 64:  " + reuso(
            fixos(v1, 64), fixos(v2, 64)));
        System.out.println("por conteúdo: " + reuso(
            porConteudo(v1, 16, 6),
            porConteudo(v2, 16, 6)));
    }
}
```

```output
fixos de 64:  0 de 430 (0,0%)
por conteúdo: 349 de 350 (99,7%)
```

```notes
17 = "Ainda não tem janela cheia desde o último corte: não corta."
18 = "6 bits zero: chance de 1 em 64 em cada posição."
```

```panel
kind = "bars"
title = "Blocos reaproveitados na versão 2"
caption = "A versão 2 só ganhou 15 caracteres no começo."
unit = "%"
items = [
  { label = "fixos de 64", value = 0.0, color = "erro", text = "0%" },
  { label = "por conteúdo", value = 99.7, color = "ok", text = "99,7%" },
]
```

## armadilha.java

{{quiz:c3-trap-1}}

# Mais fundo: o que o entrevistador cava

- Com alfabeto pequeno, a janela vira um número exato: DNA em 2 bits por letra, rolar é shift de 2, OR com a nova letra e máscara de 20 bits.
- Se existe substring repetida de tamanho L, existe de todo tamanho menor: busca binária em L com o hash rolante, O(n log n) esperado.
- Conferir garante correção; aleatorizar garante tempo: base sorteada na subida e, se preciso, dois módulos.
- No corte por conteúdo, o mínimo evita blocos minúsculos e o máximo evita um bloco gigante num trecho de um byte repetido.

## ideia.md

```md
# O que o entrevistador cava
**Alfabeto pequeno**: DNA (Deoxyribonucleic Acid, Ácido Desoxirribonucleico) tem 4 letras, A=00, C=01, G=10, T=11. 10 letras cabem em 20 bits.
Isso é **codificação**, não hash: sem colisão, nem precisa conferir.
**Longest Duplicate Substring**: "existe repetida de tamanho L?" sai em O(n) esperado com o rolante.
A resposta é **monotônica**: busca binária em L entre 1 e n−1, **O(n log n)** esperado.
**Adversário** que conhece B e M faz toda janela colidir: volta a O(n·m).
Defesa: **base sorteada** na subida e, se preciso, **hash duplo** com dois módulos.
```

```notes
5 = "Se existe repetida de tamanho L, corte um caractere das duas cópias: ainda são iguais."
7 = "Só trata como igual o que bate nos dois módulos."
```

```panel
kind = "table"
title = "Conferir x aleatorizar"
header = ["Defesa", "Garante"]
rows = [
  ["conferir caractere a caractere", "a resposta certa"],
  ["base aleatória", "o tempo"],
]
```

## Repetidos10.java

```java
import java.util.*;

public class Repetidos10 {
    static List<String> repetidos10(String s) {
        int k = 10, mascara = (1 << (2 * k)) - 1;
        Set<Integer> vistos = new HashSet<>(),
            jaNaResposta = new HashSet<>();
        List<String> resposta = new ArrayList<>();
        int janela = 0;
        for (int i = 0; i < s.length(); i++) {
            int codigo = switch (s.charAt(i)) {
                case 'A' -> 0; case 'C' -> 1;
                case 'G' -> 2; default -> 3;
            };
            janela = ((janela << 2) | codigo)
                & mascara;
            if (i >= k - 1 && !vistos.add(janela)
                    && jaNaResposta.add(janela))
                resposta.add(
                    s.substring(i - k + 1, i + 1));
        }
        return resposta;
    }

    public static void main(String[] a) {
        System.out.println(repetidos10(
            "AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT"));
    }
}
```

```output
[AAAAACCCCC, CCCCCAAAAA]
```

```notes
15 = "Empurra a letra mais velha para fora; a máscara corta o que passou de 20 bits."
17 = "add devolve false quando já existia: é a repetição."
```

## incidente-backup.log

{{quiz:c4-incident-1}}
