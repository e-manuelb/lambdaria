+++
title = "I/O, datas, regex e anotações"
npc = "Seu Licínio Telégrafo"
hello = [
  "Estação do café, telégrafo da vila. Pode entrar.",
  "Aqui chega pulso, não letra. E horário de trem, cada um no relógio da sua cidade.",
]
after = "Anota no relógio único, converte só pra avisar o passageiro."

[techniques.instant-utc]
name = "Gravar o Instant"
desc = "Grave o momento como Instant ou timestamptz e converta para o fuso só para mostrar."

[techniques.unambiguous-regex]
name = "Regex sem ambiguidade"
desc = "Cada caractere consumido de um jeito só, mais limite de tamanho na entrada, evita o ReDoS."

[techniques.runtime-retention]
name = "Retenção RUNTIME"
desc = "Anotação lida por framework precisa de @Retention(RUNTIME); o padrão CLASS some da reflexão."
+++

# Momento exato, fuso só na borda

- Instant é o momento exato. LocalDateTime é só relógio de parede: o mesmo 12:00 vira 15:00Z em São Paulo e 16:00Z em Nova York.
- Gravo Instant no Java e timestamptz no PostgreSQL, trafego ISO-8601 com offset e só converto para ZoneId na borda.
- Vencimento é LocalDate mais o fuso do negócio. O "agora" vem de um Clock injetado, e o teste o congela com Clock.fixed.

## ideia.md

```md
# O piloto anota num relógio único
- O piloto anota tudo num relógio único e só converte para avisar os passageiros.
- **Instant** é o momento exato, em **UTC** (Coordinated Universal Time, Tempo Universal Coordenado). É o que você grava e compara.
- **LocalDateTime** é só o relógio de parede: não diz quando algo aconteceu.
- No **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript), trafegue texto no padrão **ISO** (International Organization for Standardization, Organização Internacional de Normalização) 8601, com offset.
- O fuso (`ZoneId`) entra só na borda: exibir, ou regra de calendário.
```

```notes
3 = "O `timestamptz` do PostgreSQL guarda só o instante: converte para UTC, descarta o offset recebido e devolve no fuso da sessão."
```

```panel
kind = "table"
title = "Qual tipo usar"
header = ["Tipo", "Use para"]
rows = [
  ["`Instant`", "quando algo aconteceu"],
  ["`OffsetDateTime`", "JSON e leitura de `timestamptz`"],
  ["`ZonedDateTime`", "cálculo de calendário"],
  ["`LocalDate`", "aniversário, vencimento"],
  ["`LocalDateTime`", "quase nunca para gravar"],
]
```

## Momento.java

```java
import java.time.*;

public class Momento {
    static final ZoneId SP =
        ZoneId.of("America/Sao_Paulo");
    static final ZoneId NY =
        ZoneId.of("America/New_York");

    public static void main(String[] args) {
        // grave o momento exato: Instant, em UTC
        Instant pix =
            Instant.parse("2026-03-08T12:00:00Z");
        System.out.println("em SP: "
            + pix.atZone(SP).toLocalTime());
        System.out.println("em NY: "
            + pix.atZone(NY).toLocalTime());

        // relógio de parede: quem lê escolhe o fuso
        var meioDia =
            LocalDateTime.of(2026, 3, 8, 12, 0);
        System.out.println("12:00 em SP: "
            + meioDia.atZone(SP).toInstant());
        System.out.println("12:00 em NY: "
            + meioDia.atZone(NY).toInstant());
    }
}
```

```output
em SP: 09:00
em NY: 08:00
12:00 em SP: 2026-03-08T15:00:00Z
12:00 em NY: 2026-03-08T16:00:00Z
```

```notes
20 = "Mesmo texto, dois momentos: quem lê escolhe o fuso."
```

## incidente-boleto.log

{{quiz:c1-incident-1}}

## Vencimento.java

```java
import java.time.*;

public class Vencimento {
    static final ZoneId SP =
        ZoneId.of("America/Sao_Paulo");

    static String situacao(LocalDate hoje, LocalDate v) {
        return hoje.isAfter(v) ? "vencido" : "em dia";
    }

    public static void main(String[] args) {
        LocalDate venc = LocalDate.of(2026, 3, 9);
        // no teste, o tempo parado: 21:30 do dia 9 em SP
        Clock relogio = Clock.fixed(
            Instant.parse("2026-03-10T00:30:00Z"),
            ZoneOffset.UTC);

        LocalDate hojeUtc = LocalDate.now(relogio);
        LocalDate hojeSp =
            LocalDate.now(relogio.withZone(SP));
        System.out.println("em UTC: "
            + situacao(hojeUtc, venc));
        System.out.println("em São Paulo: "
            + situacao(hojeSp, venc));
    }
}
```

```output
em UTC: vencido
em São Paulo: em dia
```

```notes
14 = "No Spring, um `@Bean Clock`. No teste, `Clock.fixed` congela o tempo."
20 = "`Instant.now()` espalhado pelo código torna esse teste impossível."
```

# O dia que tem 23 horas

- No horário de verão, uma hora local some e outra se repete. O java.time não lança erro: empurra na lacuna e escolhe o offset mais cedo na sobreposição.
- `plusDays(1)` mantém o relógio local; `plus(Duration.ofDays(1))` soma 24 h exatas. Calendário é `plusDays` ou `Period`; timeout é `Duration`.
- Job por horário local leva fuso explícito, foge da janela de mudança e é idempotente pela data de negócio.

## ideia.md

```md
# Uma hora some, outra se repete
- No horário de verão, uma hora local não existe (**lacuna**) e outra acontece duas vezes (**sobreposição**).
- O java.time não lança erro: na lacuna empurra pelo tamanho dela, e na sobreposição escolhe o offset mais cedo.
- `plusDays(1)` mantém o relógio local. `plus(Duration.ofDays(1))` soma 24 h exatas.
- Mensalidade e "amanhã no mesmo horário" são calendário. Timeout e TTL são `Duration`.
- `@Scheduled` sem `zone` usa o fuso do servidor, e 02:30 pode não existir ou se repetir. Fixe o `zone`, fuja da janela de mudança e faça o job **idempotente** pela data de negócio: rodar duas vezes não estraga nada.
```

```notes
2 = "O Brasil não tem horário de verão desde 2019, mas cliente, parceiro e servidor podem estar fora. A regra é decreto: a base de fusos muda."
```

```panel
kind = "flow"
title = "Nova York, 08/03/2026"
steps = [
  "01:59 -05:00",
  "03:00 -04:00",
  "02:30",
]
```

```panel
kind = "flow"
title = "Nova York, 01/11/2026"
steps = [
  "01:30 -04:00",
  "01:30 -05:00",
]
```

## Telegrafo.java

```java
import java.time.*;

public class Telegrafo {
    static final ZoneId NY =
        ZoneId.of("America/New_York");

    static ZonedDateTime em(int m, int d, int h, int mi) {
        var local = LocalDateTime.of(2026, m, d, h, mi);
        return ZonedDateTime.of(local, NY);
    }

    public static void main(String[] args) {
        // lacuna: 02:30 não existe em NY neste dia
        var gap = em(3, 8, 2, 30);
        System.out.println("02:30 vira "
            + gap.toLocalTime());

        // sobreposição: 01:30 acontece duas vezes
        var dup = em(11, 1, 1, 30);
        System.out.println("01:30: " + dup.getOffset()
            + " e " + dup.withLaterOffsetAtOverlap()
                .getOffset());

        // um dia de calendário contra 24 h exatas
        var sab = em(3, 7, 9, 0);
        System.out.println("plusDays(1):  "
            + sab.plusDays(1).toLocalTime());
        System.out.println("Duration 24h: "
            + sab.plus(Duration.ofDays(1)).toLocalTime());
        System.out.println("horas até domingo 09:00: "
            + Duration.between(sab, sab.plusDays(1))
                .toHours());
    }
}
```

```output
02:30 vira 03:30
01:30: -04:00 e -05:00
plusDays(1):  09:00
Duration 24h: 10:00
horas até domingo 09:00: 23
```

```notes
31 = "Esse domingo tem 23 horas."
```

## incidente-lembrete.log

{{quiz:c2-incident-1}}

# A regex que trava a thread

- O motor volta atrás. Numa regex ambígua, a entrada que falha no fim força 2^(n-1) caminhos: cada letra dobra o tempo.
- É ReDoS: 27 caracteres prendem uma thread a 100% de CPU. Corrijo com regex sem ambiguidade e limite de tamanho antes do match.
- `Pattern` compila caro e é imutável: `static final`. O `Matcher` é por uso. `String.matches` compila a cada chamada.

## ideia.md

```md
# O caça-palavras com cortes livres
- Se a regra deixa cortar a sequência em pedaços de qualquer tamanho, 4 letras têm 8 cortes e 26 letras têm 33 milhões.
- O motor **volta atrás** (backtracking). Numa regex ambígua, entrada que falha no fim obriga a tentar todos os caminhos.
- É o **ReDoS** (Regular Expression Denial of Service, Negação de Serviço por Expressão Regular): 27 caracteres prendem uma thread com **CPU** (Central Processing Unit, Unidade Central de Processamento) a 100%.
- Correção: regex sem ambiguidade e limite de tamanho antes do match.
```

```notes
3 = "Desde o JDK (Java Development Kit, Kit de Desenvolvimento Java) 9, o clássico (a+)+$ não explode mais. Um limite {1,64} ou uma retro-referência desliga a proteção."
```

```panel
kind = "bars"
title = "Medido no JDK 21 (Apple M4 Pro)"
caption = "Dobra a cada letra. A regex sem ambiguidade leva 2 ms com 100.000 letras."
unit = "ms"
items = [
  { label = "16 letras", value = 3.0, color = "ok" },
  { label = "18 letras", value = 7.0, color = "ok" },
  { label = "20 letras", value = 21.0, color = "num" },
  { label = "22 letras", value = 83.0, color = "num" },
  { label = "24 letras", value = 346.0, color = "erro" },
  { label = "26 letras", value = 1325.0, color = "erro", text = "1.325" },
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## RegexCatastrofica.java

```java
import java.util.regex.Pattern;

public class RegexCatastrofica {
    // ambígua: o {1,64} desliga a proteção do JDK
    static final Pattern RUIM = Pattern.compile(
        "^([a-z0-9]+[._-]?){1,64}@[a-z]+\\.com$");

    // sem ambiguidade: cada letra tem um só caminho
    static final Pattern BOA = Pattern.compile(
        "^[a-z0-9]+(?:[._-][a-z0-9]+)*@[a-z]+\\.com$");

    static long ms(Pattern p, String entrada) {
        long ini = System.nanoTime();
        p.matcher(entrada).matches();
        return (System.nanoTime() - ini) / 1_000_000;
    }

    public static void main(String[] args) {
        String ok = "ana.souza@banco.com";
        System.out.println(RUIM.matcher(ok).matches()
            + " " + BOA.matcher(ok).matches());

        long ruim = ms(RUIM, "a".repeat(26) + "!");
        long boa = ms(BOA, "a".repeat(100_000) + "!");
        var r = ruim > 200
            ? "lento (> 200 ms)" : "rápido";
        var b = boa < 100
            ? "rápido (< 100 ms)" : "lento";
        System.out.println("ruim, 26 letras + !: " + r);
        System.out.println("boa, 100 mil + !: " + b);
    }
}
```

```output
true true
ruim, 26 letras + !: lento (> 200 ms)
boa, 100 mil + !: rápido (< 100 ms)
```

```notes
5 = "Compilar a regex custa caro, e o `Pattern` pronto é imutável: um só serve a todas as threads. Já o `Matcher` guarda o estado do match: um por uso."
10 = "Depois de um separador vem obrigatoriamente uma letra: só um jeito de fatiar."
```

## incidente-cadastro.log

{{quiz:c3-incident-1}}

# Anotação é etiqueta: alguém precisa ler

- Anotação é metadado e não executa nada: quem age é o código que a lê.
- `@Retention`: SOURCE fica no código-fonte, CLASS (o padrão) vai para o .class mas a reflexão não a vê, RUNTIME chega à execução. Spring, JPA e Jackson leem RUNTIME.
- O Spring lê uma vez na subida e põe proxy. Anotação própria sem RUNTIME nunca dispara, e não dá erro.

## ideia.md

```md
# A etiqueta "frágil" na caixa
- Anotação é metadado: não executa nada. Alguém precisa lê-la.
- A etiqueta só vale se o carregador a lê. Arrancada antes de a caixa sair do depósito, ele nunca fica sabendo.
- `@Retention` diz até onde ela chega. RUNTIME é o que Spring, **JPA** (Jakarta Persistence API, API de Persistência Jakarta) e Jackson leem.
- O Spring varre na subida, registra beans, mapeia rotas e põe proxy no `@Transactional`.
```

```notes
5 = "Reflexão é lenta e passa por cima do compilador: por isso o framework varre uma vez na subida e guarda o resultado."
```

```panel
kind = "table"
title = "As três retenções"
header = ["Retenção", "Quem lê", "Exemplo"]
rows = [
  ["SOURCE", "compilador e processadores", "`@Override`, Lombok"],
  ["CLASS (padrão)", "ferramentas de bytecode", "quase nunca é o que você quer"],
  ["RUNTIME", "reflexão, em execução", "`@Transactional`, `@Entity`"],
]
```

## Anotacoes.java

```java
import java.lang.annotation.*;
import java.lang.reflect.Method;
import java.util.*;

public class Anotacoes {
    // RUNTIME: chega à execução, como no Spring
    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.METHOD)
    @interface Auditar { String acao(); }

    // CLASS (o padrão): vai para o .class, mas a
    // reflexão não a enxerga
    @Retention(RetentionPolicy.CLASS)
    @Target(ElementType.METHOD)
    @interface SoNoBytecode {}

    public static class ServicoPix {
        @Auditar(acao = "PIX_ENVIADO")
        public String enviar(String chave) {
            return "pix enviado para " + chave;
        }

        @SoNoBytecode
        public String consultar(String chave) {
            return "chave " + chave + " ativa";
        }
    }

    public static void main(String[] args)
            throws Exception {
        var servico = new ServicoPix();
        var ms = ServicoPix.class.getDeclaredMethods();
        Arrays.sort(ms,
            Comparator.comparing(Method::getName));
        for (Method m : ms) {
            var a = m.getAnnotation(Auditar.class);
            boolean so =
                m.isAnnotationPresent(SoNoBytecode.class);
            System.out.println(m.getName()
                + ": @Auditar? " + (a != null)
                + ", @SoNoBytecode? " + so);
            if (a != null) {
                System.out.println("  > " + a.acao());
                Object r = m.invoke(servico, "ana");
                System.out.println("  = " + r);
            }
        }
    }
}
```

```output
consultar: @Auditar? false, @SoNoBytecode? false
enviar: @Auditar? true, @SoNoBytecode? false
  > PIX_ENVIADO
  = pix enviado para ana
```

```notes
7 = "Sem esta linha, vale CLASS."
36 = "É tudo o que um framework faz: perguntar."
44 = "O Spring envolve com proxy em vez de chamar por reflexão toda vez."
```

# Bytes não são texto

- Arquivo e rede entregam bytes. O charset é a tabela, e os bytes não dizem qual usar: passo sempre `StandardCharsets.UTF_8`.
- Tabela errada quase funciona: o ASCII sai igual, e só os acentos viram lixo (ConceiÃ§Ã£o).
- `Files.lines`, `list` e `walk` seguram o arquivo aberto: sempre em try-with-resources, senão "Too many open files".

## ideia.md

```md
# O telegrafista e o código dos pulsos
- **I/O** (Input/Output, Entrada e Saída): `InputStream` e `OutputStream` movem bytes. `Reader` e `Writer` movem caracteres e precisam de um charset.
- Os bytes não dizem qual tabela usar. Sempre passe `StandardCharsets.UTF_8`.
- Tabela errada quase funciona: o **ASCII** (American Standard Code for Information Interchange, Código Padrão Americano para Troca de Informações) sai igual, e só os acentos viram lixo.
- Desde o Java 18, o padrão é **UTF** (Unicode Transformation Format, Formato de Transformação Unicode) 8, pela **JEP** (JDK Enhancement Proposal, Proposta de Melhoria do JDK) 400. Parceiros podem usar ISO-8859-1.
```

```notes
5 = "Antes do Java 18, o padrão dependia do sistema: o mesmo código lia certo no Linux e errado no Windows."
```

## Bytes.java

```java
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.Locale;
import java.util.stream.Stream;

public class Bytes {
    public static void main(String[] args)
            throws Exception {
        var utf8 = StandardCharsets.UTF_8;
        var csv = Files.createTempFile("pedidos", ".csv");
        Files.writeString(csv, "id;cliente;valor\n"
            + "1;Ana;120.50\n2;João;80.00\n"
            + "3;Conceição;42.10\n", utf8);

        try (Stream<String> linhas =
                Files.lines(csv, utf8)) {
            double total = linhas.skip(1).mapToDouble(
                l -> Double.parseDouble(l.split(";")[2]))
                .sum();
            System.out.printf(Locale.ROOT,
                "total: %.2f (%d bytes)%n",
                total, Files.size(csv));
        }
        Files.delete(csv);

        String nome = "Conceição";
        byte[] bytes = nome.getBytes(utf8);
        System.out.println(nome.length() + " caracteres, "
            + bytes.length + " bytes em UTF-8");
        var iso = StandardCharsets.ISO_8859_1;
        System.out.println("como ISO-8859-1: "
            + new String(bytes, iso));
    }
}
```

```output
total: 242.60 (64 bytes)
9 caracteres, 11 bytes em UTF-8
como ISO-8859-1: ConceiÃ§Ã£o
```

```notes
15 = "`Files.lines` lê sob demanda e segura o arquivo aberto: precisa do try."
32 = "O ç vira 2 bytes em UTF-8. A tabela errada mostra cada byte como uma letra."
```

## incidente-conciliacao.log

{{quiz:c5-incident-1}}

# Mais fundo: datas na fronteira e regex blindada

- Instant saindo como número no JSON quase sempre é um `@Bean ObjectMapper` próprio, que substituiu o do Boot. Customize o do Boot.
- Coluna `timestamp` sem fuso: a conversão JDBC usa o fuso da JVM, e dois pods gravam o mesmo Instant com 3 h de diferença.
- Possessivo e atômico cortam a explosão, mas mudam o significado: uso onde não preciso voltar.

## incidente-jackson.log

{{quiz:c6-incident-1}}

## incidente-dois-pods.log

{{quiz:c6-incident-2}}

## regex-blindada.md

```md
# Defesas a mais contra a explosão
- **Possessivo** (`a++`) e **atômico** (`(?>...)`) proíbem o motor de devolver o que consumiu.
- Mas mudam o significado: `[a-z]++a` nunca casa, porque o `a` final já foi engolido.
- O `Matcher` não para por interrupção. Teste com entrada maliciosa: muitos válidos e um inválido no fim.
```

```notes
4 = "Truque de produção: um `CharSequence` que checa um prazo no `charAt` e lança, para cortar uma regex de terceiros."
```

```panel
kind = "table"
title = "Da defesa mais barata à mais cara"
header = ["Defesa", "Custo"]
rows = [
  ["Limitar o tamanho", "quase nenhum"],
  ["Reescrever sem ambiguidade", "pensar na regex"],
  ["Possessivo ou atômico", "muda o significado"],
  ["Testar com entrada maliciosa", "um teste a mais"],
]
```
