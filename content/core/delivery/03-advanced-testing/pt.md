+++
title = "Testes avançados: propriedades e mutação"
npc = "Dona Prumo"
hello = [
  "Eu não passo o prumo em três chapas escolhidas. Passo em mil, sorteadas.",
  "E de vez em quando risco uma de propósito, para ver se o inspetor percebe.",
]
after = "Risco que passa pelo inspetor é inspetor que precisa de treino."

[techniques.general-property]
name = "Propriedade, não só exemplo"
desc = "Declare o que vale para qualquer entrada e deixe a ferramenta gerar centenas de casos e encolher a falha."

[techniques.boundary-test]
name = "Assert na fronteira"
desc = "Mutante sobrevivente pede um teste com assert no valor exato da regra: R$ 100,00, o teto, o zero."
+++

# Propriedade em vez de exemplo

- O teste por exemplo confere o caso em que pensei; a propriedade diz o que vale para qualquer entrada válida.
- A ferramenta gera muitas entradas, com bordas como 0 e 1, e encolhe a falha até o menor caso que ainda falha.
- Depois de corrigir, o caso encolhido vira um teste por exemplo fixo: outra semente pode não sortear esse caso.

## ideia.md

```md
# Propriedade em vez de exemplo
- **Exemplo**: testa o caso em que você pensou. O bug mora no outro.
- **Propriedade**: diz o que vale para toda entrada válida. A soma das partes é o total, nenhuma é negativa.
- A ferramenta gera muitas entradas, 1000 por padrão, com bordas como 0, 1 e o máximo.
- Quando uma falha, ela **encolhe** a entrada até o menor caso que ainda falha.
- A **semente** do sorteio reproduz a falha. Outra semente pode não sortear o mesmo caso: por isso o caso encolhido, depois de corrigido, vira teste de exemplo fixo.
```

```notes
3 = "Outro invariante: a lista ordenada tem os mesmos elementos que a original."
```

```panel
kind = "list"
title = "Em jqwik"
caption = "Roda no JUnit 5; 1000 tentativas por padrão."
items = [
  "`@Property`",
  "`@ForAll @LongRange(min = 0, max = 1_000_000) long total`",
  "`@ForAll @IntRange(min = 1, max = 12) int n`",
]
```

## Propriedade.java

```java
import java.util.*;

public class Propriedade {
    // com bug: arredonda e joga a sobra na última
    static long[] dividir(long total, int n) {
        long[] p = new long[n];
        long parte = Math.round((double) total / n);
        Arrays.fill(p, parte);
        p[n - 1] = total - parte * (n - 1);
        return p;
    }
    // vale para QUALQUER entrada válida
    static boolean vale(long total, int n) {
        long[] p = dividir(total, n);
        var s = Arrays.stream(p).summaryStatistics();
        return s.getSum() == total && s.getMin() >= 0
            && s.getMax() - s.getMin() <= 1;
    }

    public static void main(String[] a) {
        System.out.println("exemplo 1000 em 4: "
            + Arrays.toString(dividir(1000, 4)));
        Random rnd = new Random(7);
        for (int i = 1; i <= 1000; i++) {
            long t = rnd.nextLong(1_000_000);
            int n = 1 + rnd.nextInt(12);
            if (vale(t, n)) continue;
            System.out.println("tentativa " + i
                + ": falhou com " + t + " em " + n);
            // encolher enquanto o menor ainda falha
            for (boolean mudou = true; mudou; ) {
                mudou = false;
                for (long m = 0; m < t; m++)
                    if (!vale(m, n)) {
                        t = m; mudou = true; break;
                    }
                if (n > 1 && !vale(t, n - 1)) {
                    n--; mudou = true;
                }
            }
            System.out.println("encolhido: " + t
                + " em " + n + " = "
                + Arrays.toString(dividir(t, n)));
            return;
        }
        System.out.println("1000 entradas, tudo vale");
    }
}
```

```output
exemplo 1000 em 4: [250, 250, 250, 250]
tentativa 7: falhou com 114151 em 11
encolhido: 2 em 4 = [1, 1, 1, -1]
```

```notes
7 = "Arredonda cada parte e joga a sobra na última. Com 2 em 4, a parte é 1 e a última fica 2 − 3 = −1."
13 = "Três propriedades, nenhum valor esperado fixo: soma igual ao total, nenhuma negativa, diferença de no máximo 1."
23 = "Semente fixa: a mesma falha se repete. O jqwik imprime a semente pelo mesmo motivo."
31 = "Tenta entradas menores e fica com a primeira que ainda falha."
```

## incidente-desconto.log

{{quiz:c1-incident-1}}

# Que propriedade escrever

- Propriedade vale onde a lógica é pura e a regra é clara: dinheiro, parsers, serialização, máquinas de estado.
- Nunca reimplemento a função no teste, nem comparo o resultado com ele mesmo: passa com qualquer bug.
- A ida e volta do JSON pega campo esquecido, fuso, escala de BigDecimal e Unicode.

## ideia.md

```md
# Que propriedade escrever
- Vale onde a lógica é pura e a regra é clara: dinheiro, parsers, serialização, máquinas de estado.
- Não vale em código de cola, como o controller que só repassa.
- Não reimplemente a função no teste: se a regra estiver errada, teste e código erram juntos.
- Não compare o resultado consigo mesmo.
```

```panel
kind = "table"
title = "Os padrões"
header = ["Padrão", "Exemplo no backend"]
rows = [
  ["invariante", "a soma das partes é o total"],
  ["ida e volta", "ler o JSON (JavaScript Object Notation, Notação de Objetos JavaScript) escrito devolve o DTO (Data Transfer Object, Objeto de Transferência de Dados) original"],
  ["oráculo", "a versão otimizada dá o mesmo que a antiga, lenta e certa; apague a antiga depois do deploy"],
  ["idempotência", "processar a mesma mensagem duas vezes dá o mesmo saldo"],
  ["determinismo", "a mesma entrada dá a mesma saída: pega relógio, ordem de HashMap, estado compartilhado"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-fuso.log

{{quiz:c2-incident-1}}

# Quem testa os testes: mutação

- Cobertura diz que a linha rodou, não que um assert conferiu o resultado.
- A mutação planta um bug pequeno e roda a suíte: mutante morto foi pego; sobrevivente aponta o que ninguém verifica.
- Quem mata o mutante de fronteira é o assert no valor exato da regra: R$ 100,00, o teto, o zero.

## ideia.md

```md
# Quem testa os testes
- **Cobertura** diz que a linha rodou. Não diz que um assert conferiu o resultado.
- **Mutação** é soltar fumaça perto do detector e ver se ele apita: a ferramenta planta um bug pequeno e roda a suíte.
- Mutante **morto**: algum teste pegou. **Sobrevivente**: a linha e a mudança que ninguém verifica.
- No Java, o **PIT** (pitest) muta o bytecode e roda só os testes que cobrem a linha mutada.
```

```notes
4 = "Pontuação de mutação = mortos ÷ total."
```

```panel
kind = "table"
title = "Mutadores que mais pegam bug"
header = ["Mutador", "O que troca"]
rows = [
  ["fronteira", "`<` por `<=` e o inverso"],
  ["matemática", "`*` por `/`, `+` por `-`"],
  ["condição negada", "`if (x)` vira `if (!x)`"],
  ["retorno", "o retorno vira vazio ou 0"],
  ["chamada removida", "a chamada some"],
]
```

## Mutacao.java

```java
import java.util.*;
import java.util.function.Predicate;

public class Mutacao {
    interface T { long c(long v); }
    record Teste(String nome, Predicate<T> ok) {}
    static final String[] M = {"v < 0", "v < 10_000",
        "v * 3", "sem Math.min"};

    // k = 0 é o original; 1 a 4 mudam um ponto só
    static T tarifa(int k) {
        return v -> {
            if (k == 1 ? v < 0 : v <= 0)
                throw new IllegalArgumentException();
            if (k == 2 ? v < 10_000 : v <= 10_000)
                return 0;
            long x = v * (k == 3 ? 3 : 2) / 100;
            return k == 4 ? x : Math.min(500, x);
        };
    }

    static boolean lanca(T t) {
        try { t.c(0); return false; }
        catch (IllegalArgumentException e) {
            return true;
        }
    }

    static void rodar(String nome, List<Teste> ts) {
        for (var t : ts)
            if (!t.ok().test(tarifa(0)))
                throw new AssertionError(t.nome());
        int mortos = 0;
        System.out.println(nome);
        for (int k = 1; k <= 4; k++) {
            var m = tarifa(k);
            var matou = ts.stream()
                .filter(t -> !t.ok().test(m))
                .findFirst();
            if (matou.isPresent()) mortos++;
            System.out.println("  " + M[k - 1] + ": "
                + (matou.isPresent() ? "MORTO por "
                    + matou.get().nome()
                    : "SOBREVIVEU"));
        }
        System.out.println("  mortos: " + mortos + "/4");
    }

    public static void main(String[] a) {
        var fraca = List.of(
            new Teste("R$ 50", t -> t.c(5_000) == 0),
            new Teste("R$ 200",
                t -> t.c(20_000) == 400));
        var forte = new ArrayList<>(fraca);
        forte.add(new Teste("R$ 100,00",
            t -> t.c(10_000) == 0));
        forte.add(new Teste("teto",
            t -> t.c(100_000) == 500));
        forte.add(new Teste("zero", Mutacao::lanca));
        rodar("suíte fraca", fraca);
        rodar("suíte forte", forte);
    }
}
```

```output
suíte fraca
  v < 0: SOBREVIVEU
  v < 10_000: SOBREVIVEU
  v * 3: MORTO por R$ 200
  sem Math.min: SOBREVIVEU
  mortos: 1/4
suíte forte
  v < 0: MORTO por zero
  v < 10_000: MORTO por R$ 100,00
  v * 3: MORTO por R$ 200
  sem Math.min: MORTO por teto
  mortos: 4/4
```

```notes
13 = "Mutante de fronteira: `v < 0` deixa o zero passar. Só um teste com o zero exato o mata."
30 = "Pré-condição do PIT: todos os testes passam no código original. Se algum falhar, não há o que comparar."
```

```panel
kind = "text"
title = "O código sob teste"
lines = [
  "Tarifa em centavos. Até R$ 100,00 é isento; acima, 2% com teto de R$ 5; valor ≤ 0 é inválido.",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

# Mutação no CI, cobertura como piso

- Cobertura como meta vira teste sem assert. Como piso, serve: linha não coberta é com certeza não testada.
- O PIT é caro: roda no pacote de domínio crítico e de forma incremental, só nas classes do PR.
- Um limite de pontuação de mutação nesse pacote reprova o build no CI.

## ideia.md

```md
# Cobertura é piso, mutação é medida
- Cobertura como meta ("90% ou o build falha") vira teste sem assert. Como piso, ela serve: linha não coberta é com certeza não testada.
- O PIT é caro: rode no domínio crítico (tarifas, pagamentos), não em controller e configuração.
- Rode de forma incremental, só nas classes do PR.
- Um limite de pontuação reprova o build na **CI** (Continuous Integration, Integração Contínua).
```

```notes
2 = "Lei de Goodhart: quando uma medida vira meta, deixa de ser boa medida."
```

```panel
kind = "table"
title = "O PIT no pom"
caption = "`mvn test-compile org.pitest:pitest-maven:mutationCoverage`"
header = ["Parâmetro", "Valor", "Efeito"]
rows = [
  ["`targetClasses`", "`com.acme.pagamentos.tarifas.*`", "só o domínio"],
  ["`mutationThreshold`", "`80`", "o build falha abaixo"],
  ["`withHistory`", "`true`", "reaproveita o resultado anterior e refaz só o que mudou"],
]
```

## incidente-pit.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Teste com estado gera sequências de comandos, confere o invariante depois de cada um e encolhe a sequência.
- Propriedade que falha na CI e passa no rerun não é instável: é uma entrada rara. Reproduzo pela semente, corrijo e fixo o caso. Nunca @Disabled.
- Mutante equivalente nunca morre; por isso o limite é 80%, não 100%.

## estado.md

```md
# Estado e mutantes que não morrem
- **Teste com estado**: gere sequências aleatórias de comandos (autorizar, capturar, estornar) e confira o invariante depois de cada um.
- O encolhimento reduz a sequência à menor que ainda quebra.
- **Mutante equivalente**: muda o código sem mudar o comportamento, como `i < n` virar `i != n` num laço de 0 até n ≥ 0, de 1 em 1. Nunca morre.
- Não se escreve teste para ele. É por isso que o limite é 80%.
- Propriedade não aposenta exemplo: os exemplos fixam os casos de negócio conhecidos, e as propriedades cobrem todas as outras entradas.
```

```notes
2 = "No jqwik, as ActionChain geram e encolhem as sequências."
```

## Sequencias.java

```java
import java.util.*;

public class Sequencias {
    record Cmd(char op, int v) {
        public String toString() { return op + "" + v; }
    }

    static boolean falha(List<Cmd> seq) {
        int aut = 0, cap = 0, est = 0;
        for (var c : seq) {
            switch (c.op()) {
                case 'A' -> aut += c.v();
                case 'C' -> {
                    if (cap + c.v() <= aut) cap += c.v();
                }
                default -> {
                    // bug: devia comparar com cap
                    if (est + c.v() <= aut) est += c.v();
                }
            }
            if (est > cap) return true; // invariante
        }
        return false;
    }

    static List<Cmd> encolher(List<Cmd> s) {
        for (boolean m = true; m; ) {
            m = false;
            for (int i = 0; i < s.size() && !m; i++) {
                var t = new ArrayList<>(s);
                var c = t.remove(i);
                if (falha(t)) { s = t; m = true; }
                else if (c.v() > 1) {
                    t.add(i, new Cmd(c.op(), c.v() / 2));
                    if (falha(t)) { s = t; m = true; }
                }
            }
        }
        return s;
    }

    public static void main(String[] a) {
        var r = new Random(11);
        for (int n = 1; n <= 1000; n++) {
            var s = new ArrayList<Cmd>();
            int tam = 2 + r.nextInt(7);
            for (int i = 0; i < tam; i++)
                s.add(new Cmd("ACE".charAt(r.nextInt(3)),
                    1 + r.nextInt(200)));
            if (!falha(s)) continue;
            System.out.println("falhou na " + n
                + ": " + s);
            System.out.println("encolhida: "
                + encolher(s));
            return;
        }
    }
}
```

```output
falhou na 2: [A108, E95, A10, C119, E92]
encolhida: [A1, E1]
```

```notes
18 = "O bug: o estorno confere contra o autorizado, não contra o capturado. Estornar sem capturar passa."
27 = "Tenta tirar cada comando, ou cortar o valor ao meio, e fica com o que ainda falha."
```

```panel
kind = "text"
title = "Como ler a sequência"
lines = [
  "`A108` autoriza 108, `C` captura e `E` estorna. O invariante: o estornado nunca passa do capturado.",
]
```

## incidente-semente.log

{{quiz:c5-incident-1}}
