+++
title = "Do código à JVM"
npc = "Seu Torquato Fornalha"
hello = [
  "Bom dia! A fábrica lá atrás é a JVM, e eu cuido da fornalha dela.",
  "Ela não entende o seu .java. Entende bytecode, uma ordem de cada vez.",
]
after = "Fornalha fria demora. Esquenta antes de abrir o portão."

[techniques.aligned-release]
name = "Bytecode na versão da imagem"
desc = "Alinhe o release do compilador com a JVM da imagem: um .class do Java 21 (65) não roda num Java 17."

[techniques.warm-up-before-ready]
name = "Aquecer antes do tráfego"
desc = "Tráfego sintético nos endpoints quentes antes do readiness e tráfego liberado aos poucos, para o JIT compilar antes do cliente chegar."

[techniques.floor-mod]
name = "Math.floorMod no índice"
desc = "O % fica com o sinal do dividendo; para escolher partição por hash, use Math.floorMod."
+++

# Do .java ao .class

- O javac gera bytecode, ordens para a JVM. O mesmo .class roda em qualquer sistema com JVM, mas não em versão mais velha.
- O .class carrega a versão (65 é Java 21, 61 é Java 17). Alinho o release do build com a imagem de runtime.
- A JVM é máquina de pilha: a instrução tira operandos do topo e empilha o resultado, e só o istore grava na variável.

## ideia.md

```md
# Do .java ao .class
- O **javac** gera **bytecode**: ordens para a JVM (Java Virtual Machine, Máquina Virtual Java), não para o processador.
- O mesmo `.class` roda em qualquer sistema com JVM. Em JVM mais velha, não.
- O `.class` leva a própria versão: 65 é o Java 21, 61 é o Java 17.
- A JVM é **máquina de pilha**: cada chamada ganha um frame, com variáveis locais e uma pilha de operandos.
```

```notes
2 = "O JDK (Java Development Kit, Kit de Desenvolvimento Java) traz o javac. Só rodar pede o JRE (Java Runtime Environment, Ambiente de Execução Java). No container, só o runtime."
4 = "São os bytes 5 a 8 do `.class`: 0x41 = 65. Confira com `javap -v`."
5 = "A pilha não amarra o bytecode aos registradores de nenhuma CPU e deixa as instruções curtas. Ao compilar, o JIT traduz para os registradores reais."
```

```panel
kind = "flow"
title = "O caminho até a CPU"
caption = "O class loader, o interpretador e o JIT ficam para o capítulo 3."
steps = [
  ".java",
  "javac",
  ".class",
  "class loader",
  "interpretador",
  "JIT",
  "código de máquina",
]
```

## PilhaDeOperandos.java

```java
import java.util.ArrayDeque;
import java.util.Deque;

public class PilhaDeOperandos {
    public static void main(String[] args) {
        // locais do frame: 0 = limite, 1 = soma, 2 = i
        int[] local = {4, 2, 4};
        Deque<Integer> pilha = new ArrayDeque<>();
        // soma += i, como o javac gera
        String[] codigo =
            {"iload_1", "iload_2", "iadd", "istore_1"};
        for (String op : codigo) {
            switch (op) {
                case "iload_1" -> pilha.push(local[1]);
                case "iload_2" -> pilha.push(local[2]);
                case "iadd" ->
                    pilha.push(pilha.pop() + pilha.pop());
                case "istore_1" -> local[1] = pilha.pop();
            }
            System.out.printf("%-8s pilha=%-6s soma=%d%n",
                op, pilha, local[1]);
        }
    }
}
```

```output
iload_1  pilha=[2]    soma=2
iload_2  pilha=[4, 2] soma=2
iadd     pilha=[6]    soma=2
istore_1 pilha=[]     soma=6
```

```notes
7 = "Variáveis locais numeradas a partir de 0, parâmetros primeiro."
17 = "O iadd só mexe na pilha: a soma continua 2 até o istore_1."
```

```panel
kind = "table"
title = "javap -c de soma += i"
caption = "O simulador faz exatamente o que o javac gerou."
header = ["Posição", "Instrução"]
rows = [
  ["15", "`iload_1`"],
  ["16", "`iload_2`"],
  ["17", "`iadd`"],
  ["18", "`istore_1`"],
]
```

## incidente-versao.log

{{quiz:c1-incident-1}}

# Contas que mordem em produção

- A divisão inteira corta para zero e o % fica com o sinal do dividendo. Índice de hash pede Math.floorMod.
- O += esconde um cast: byte 120 += 10 dá -126, e b = b + 10 nem compila.
- Math.abs(Integer.MIN_VALUE) continua negativo, então abs não protege o índice.
- && e || param cedo. & e | avaliam os dois lados e dão NPE na checagem de null.

## Contas.java

```java
public class Contas {
    public static void main(String[] a) {
        System.out.println("-7 / 2 = " + (-7 / 2));
        System.out.println("-7 % 3 = " + (-7 % 3));
        System.out.println("floorMod = "
            + Math.floorMod(-7, 3));
        byte b = 120;
        b += 10;
        System.out.println("byte = " + b);
        String cupom = null;
        System.out.println("cupom: " + (cupom != null
            && cupom.startsWith("PIX")));
    }
}
```

```output
-7 / 2 = -3
-7 % 3 = -1
floorMod = 2
byte = -126
cupom: false
```

```notes
3 = "A divisão inteira corta em direção a zero, não para baixo."
4 = "O resto fica com o sinal do dividendo: -1, não 2."
6 = "floorMod dá sempre de 0 a 2: serve para índice de hash."
8 = "O += vira i2b no bytecode: corta para 8 bits sem avisar."
12 = "O && nem olha o lado direito: sem NPE (NullPointerException, Exceção de Ponteiro Nulo)."
```

```panel
kind = "list"
title = "Mais duas que mordem"
items = [
  "`&` e `|` em boolean avaliam sempre os dois lados. Só `&&` e `||` param quando já sabem a resposta.",
  "O int vai de -2147483648 a 2147483647: o menor não tem positivo. `Math.abs(Integer.MIN_VALUE)` devolve o próprio valor, negativo.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# O JIT esquenta a fornalha

- A classe carrega na 1ª vez que é usada. O interpretador conta chamadas, o C1 compila rápido e o C2 otimiza com o perfil.
- O javac quase não otimiza. Quem otimiza é o JIT, com o tráfego real: por isso o serviço começa lento e acelera.
- O TieredStopAtLevel=1 serve para teste e ferramenta de linha de comando, não para serviço de longa vida.
- Loop com nanoTime não é benchmark: o JIT pode eliminar o trabalho. Uso JMH.

## ideia.md

```md
# O JIT esquenta a fornalha
- A classe só carrega quando alguém a usa: o class loader lê, a JVM verifica e roda o `static`.
- O interpretador executa o bytecode e conta chamadas e voltas de loop.
- Método quente vai para o **C1**: compila rápido e ainda conta. Se segue quente, o **C2** recompila com o perfil.
- A compilação roda em threads à parte: o código segue na versão antiga até a nova ficar pronta.
- O `javac` quase não otimiza. Quem otimiza é o JIT.
```

```notes
3 = "O OSR (On-Stack Replacement, Troca na Pilha) compila o loop que já está rodando."
4 = "O C2 faz inlining e escape analysis: o `Item` que não sai do método nem vai para o heap."
6 = "O C2 também apaga a conta cujo resultado ninguém lê (eliminação de código morto). Por isso cronometrar um loop com nanoTime engana."
```

```panel
kind = "bars"
title = "Medido na página (Apple M4 Pro, JDK 21)"
caption = "Mesmo código, 3 fases. Na sua máquina mudam os números, não a forma."
unit = "µs por lote de 20 chamadas"
items = [
  { label = "interpretador", value = 560.0, color = "erro", text = "~560" },
  { label = "C1", value = 55.0, color = "num", text = "~55" },
  { label = "C2", value = 3.0, color = "ok", text = "~3" },
]
```

## Aquecimento.java

```java
public class Aquecimento {
    // custo do lote em µs: medianas da página
    static int custo(String modo, int lote) {
        return switch (modo) {
            case "padrão" -> lote <= 6 ? 260
                : lote <= 53 ? 55 : 3;
            case "só C1" -> lote <= 6 ? 255 : 30;
            case "só C2" -> lote <= 12 ? 255 : 3;
            default -> 560;
        };
    }

    public static void main(String[] a) {
        String[] modos =
            {"padrão", "só C1", "só C2", "-Xint"};
        for (String m : modos) {
            int total = 0;
            for (int l = 1; l <= 100; l++)
                total += custo(m, l);
            System.out.printf("%-7s %5d us, fim %3d%n",
                m, total, custo(m, 100));
        }
    }
}
```

```output
padrão   4286 us, fim   3
só C1    4350 us, fim  30
só C2    3324 us, fim   3
-Xint   56000 us, fim 560
```

```notes
5 = "Padrão: interpretador, C1 no lote 6 e C2 no 53."
7 = "`-XX:TieredStopAtLevel=1`: para no C1. Chega a ~30 no lote 7, antes do padrão, mas nunca desce disso."
8 = "`-XX:-TieredCompilation`: pula o C1 e salta direto para o C2."
9 = "`-Xint`: só interpretador, a linha nunca desce."
```

```panel
kind = "list"
title = "Rode de verdade"
items = [
  "`javac AquecimentoJit.java` e depois `java AquecimentoJit`, com `-XX:TieredStopAtLevel=1`, `-XX:-TieredCompilation` ou `-Xint`.",
  "`java -Xlog:jit+compilation=debug AquecimentoJit | grep totalDoPedido` mostra quando cada compilação começa.",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

# Aquecimento em produção

- O readiness passa quando o contexto sobe, mas o código ainda está no interpretador e no C1. Por isso o p99 fica alto nos primeiros minutos do deploy.
- Mando tráfego sintético antes do ready, libero o tráfego aos poucos e não estrangulo a CPU na subida.
- Separo subida (até o ready) de aquecimento (até o pico) antes de escolher ferramenta.

## incidente-deploy.log

{{quiz:c4-incident-1}}

## ideia.md

```md
# Subida × aquecimento
- **Subida**: carregar classes e montar o contexto Spring, até o pod ficar pronto.
- **Aquecimento**: o JIT chegar ao pico, depois do readiness.
- Meço qual dos dois pesa e só então escolho a ferramenta.
```

```notes
3 = "Por que Java e não Go? O Go compila antes e não aquece, mas também não otimiza com o tráfego real."
```

```panel
kind = "table"
title = "Qual ferramenta ajuda em quê"
caption = "CDS (Class Data Sharing, Compartilhamento de Dados de Classes). AOT (Ahead-Of-Time, Antecipado). CRaC (Coordinated Restore at Checkpoint, Restauração Coordenada a partir de Checkpoint)."
header = ["Opção", "Guarda", "Ajuda em"]
rows = [
  ["AppCDS", "classes já processadas", "subida"],
  ["cache AOT (JDK 24+)", "classes carregadas e ligadas; no 25, perfis", "subida e, no 25, aquecimento"],
  ["CRaC", "snapshot da JVM aquecida", "os dois"],
  ["Native Image", "executável nativo", "subida, com pico menor"],
]
```

# Mais fundo: o que o entrevistador cava

- Uma classe é o nome mais o loader que a definiu. Cada loader pergunta ao pai antes de procurar.
- NoClassDefFoundError "Could not initialize class" é o static que já explodiu, não jar faltando.
- O C2 especula e volta atrás com um uncommon trap. Chamada megamórfica perde inlining.
- Code cache cheio desliga o JIT sem exceção, e o cache AOT só vale com o mesmo JDK e classpath.

## incidente-init.log

{{quiz:c5-incident-1}}

## jit-volta-atras.md

```md
# O JIT especula e volta atrás
- O C2 especula com o perfil: só viu um tipo naquela chamada? Faz inlining dele.
- Cada suposição ganha uma guarda. Se ela falha, dispara um **uncommon trap**.
- O frame volta ao interpretador, o código vira **made not entrant** e o método é recompilado.
- 1 ou 2 tipos na chamada: inlining. 3 ou mais: **megamórfico**, sem inlining e sem escape analysis.
- Confirme com JMH ou profiler. Não vire regra de projeto.
- O código compilado mora no **code cache**: fora do heap, com tamanho máximo (240 MB por padrão).
```

```panel
kind = "list"
title = "Como enxergar"
items = [
  "`-XX:+PrintCompilation` marca `made not entrant`.",
  "JFR (Java Flight Recorder, Gravador de Voo Java): evento `jdk.Deoptimization`, ligado no perfil padrão.",
]
```

```panel
kind = "list"
title = "Cache AOT (Ahead-Of-Time, Antecipado)"
items = [
  "Só vale com a mesma versão do JDK, o mesmo SO e arquitetura e o classpath do treino.",
  "Quando não bate, o padrão é avisar e seguir sem ele. `-XX:AOTMode=on` faz a subida falhar.",
]
```

## incidente-codecache.log

{{quiz:c5-incident-2}}
