+++
title = "Manipulação de bits"
npc = "Lanterneiro Tadashi"
hello = [
  "Trinta e duas lanternas no beiral do dojo. Cada uma acesa ou apagada.",
  "A da ponta esquerda é diferente: ela diz se o número é negativo.",
]
after = "Quem chega em par acende e apaga. Só o solitário fica aceso."

[techniques.clear-lowest-bit]
name = "x & (x - 1) apaga o bit"
desc = "Apaga o bit ligado mais baixo: testa potência de 2 (com x > 0) e conta bits em uma volta por bit ligado."

[techniques.xor-cancels-pairs]
name = "XOR cancela os pares"
desc = "Como a ^ a = 0, o XOR de todos deixa só o número sem par, com memória O(1)."

[techniques.byte-mask]
name = "Máscara & 0xFF no byte"
desc = "O byte vira int com o sinal estendido; b & 0xFF devolve o valor de 0 a 255."
+++

# 32 interruptores e o bit do sinal

- Com uma máscara eu testo, ligo, desligo ou inverto o bit i de um int.
- O bit 31 é o sinal: -x é ~x + 1, e Integer.MIN_VALUE não tem positivo.
- >> copia o sinal; >>> enche de zeros e lê o int como bits sem sinal.
- O shift de int usa só distância & 31: 1 << 32 é 1. Passou de 31, use 1L << i.

## ideia.md

```md
# 32 interruptores num int
- `&`, `|`, `^` e `~` agem nos 32 bits de uma vez. O `^` é o **XOR** (exclusive or, ou exclusivo): 1 quando os bits diferem.
- A máscara escolhe o bit: `&` deixa passar, `|` liga, `^` inverte. Testar é `(x >> i & 1) == 1`.
- O bit 31 é o sinal. Negativo é complemento de dois: **-x = ~x + 1**.
- `>>` copia o sinal. `>>>` enche de zeros: lê o int como sem sinal.
- A distância do shift vale só `& 31`: `1 << 32` é 1. Passou de 31, use `1L << i`.
```

```notes
3 = "Em Java, == vem antes de &: x & 1 == 0 nem compila. Escreva (x & 1) == 0."
4 = "Integer.MIN_VALUE é 1 seguido de 31 zeros: -MIN_VALUE dá ele mesmo, e Math.abs(MIN_VALUE) continua negativo."
```

```panel
kind = "table"
title = "O bit i"
header = ["Quero", "Escrevo"]
rows = [
  ["Testar", "`(x >> i & 1) == 1`"],
  ["Ligar", "`x | (1 << i)`"],
  ["Desligar", "`x & ~(1 << i)`"],
  ["Inverter", "`x ^ (1 << i)`"],
]
```

## Sinal.java

```java
public class Sinal {
    static String bin(int x) {
        return String.format("%32s",
            Integer.toBinaryString(x)).replace(' ', '0');
    }

    public static void main(String[] args) {
        System.out.println(bin(-8) + " = -8");
        System.out.println(bin(-8 >> 1)
            + " = " + (-8 >> 1));
        System.out.println(bin(-8 >>> 1)
            + " = " + (-8 >>> 1));
        System.out.println("1 << 31 = " + (1 << 31));
        System.out.println("1 << 32 = " + (1 << 32));
        System.out.println("1L << 32 = " + (1L << 32));
        System.out.println("-MIN = "
            + -Integer.MIN_VALUE);
    }
}
```

```output
11111111111111111111111111111000 = -8
11111111111111111111111111111100 = -4
01111111111111111111111111111100 = 2147483644
1 << 31 = -2147483648
1 << 32 = 1
1L << 32 = 4294967296
-MIN = -2147483648
```

```notes
12 = "O bit 31 vira 0: o número fica positivo e enorme."
14 = "A especificação da linguagem usa só distância & 31 no int e & 63 no long."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Três truques que caem

- O XOR de tudo cancela os pares e sobra o único, com memória O(1).
- x & (x - 1) apaga o bit ligado mais baixo; x & -x o isola.
- Potência de 2 é x > 0 && (x & (x - 1)) == 0: o x > 0 tira o zero e o MIN_VALUE.
- Em produção uso Integer.bitCount; o laço de Kernighan é para a entrevista.

## ideia.md

```md
# Três truques
- Festa das lâmpadas: cada convidado acende ou apaga a do seu nome. Quem chega em par some. É o XOR: `a ^ a = 0`, `a ^ 0 = a`.
- Sobra só o único, em memória O(1). Um HashSet gastaria O(n).
- `x - 1` inverte o bit ligado mais baixo e os zeros abaixo dele. Então `x & (x - 1)` apaga esse bit e `x & -x` o isola.
- Potência de 2 tem um bit só: `x > 0 && (x & (x - 1)) == 0`.
- Em produção, `Integer.bitCount`: a **JVM** (Java Virtual Machine, Máquina Virtual Java) o troca por uma instrução da **CPU** (Central Processing Unit, Unidade Central de Processamento).
```

```notes
2 = "No Missing Number, XOR de 0..n com os elementos deixa o que falta, sem o estouro da fórmula da soma."
```

```panel
kind = "flow"
title = "x = 176"
caption = "x & -x daria 00010000: o bit isolado, Integer.lowestOneBit."
steps = [
  "10110000",
  "x - 1 = 10101111",
  "x & (x - 1) = 10100000",
]
```

## Bits.java

```java
public class Bits {
    static int unico(int... nums) {
        int r = 0;
        for (int x : nums) r ^= x; // pares somem
        return r;
    }

    static boolean pot2(int x) {
        return x > 0 && (x & (x - 1)) == 0;
    }

    static String bin(int x) {
        return Integer.toBinaryString(x);
    }

    public static void main(String[] args) {
        System.out.println("unico(4,1,2,1,2) = "
            + unico(4, 1, 2, 1, 2));
        int x = 0b1011_0000; // 176
        System.out.println("x         = " + bin(x));
        System.out.println("x & (x-1) = "
            + bin(x & (x - 1)));
        System.out.println("x & -x    = "
            + bin(x & -x));
        System.out.println("pot2: 64=" + pot2(64)
            + " 96=" + pot2(96)
            + " MIN=" + pot2(Integer.MIN_VALUE));
    }
}
```

```output
unico(4,1,2,1,2) = 4
x         = 10110000
x & (x-1) = 10100000
x & -x    = 10000
pot2: 64=true 96=false MIN=false
```

```notes
4 = "A ordem não importa: o par de um número desfaz o que ele fez, mesmo chegando depois."
27 = "1 seguido de 31 zeros: um bit só, mas é o sinal, então é negativo."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Bits na fronteira do Java

- byte tem sinal: 0xF0 vira -16. Leio 0 a 255 com b & 0xFF, ou uso HexFormat.
- Flags: int só na fronteira (banco, token, protocolo); no domínio, EnumSet.
- Resto de hash pode ser negativo: tiro o sinal com & 0x7FFFFFFF ou Math.floorMod.
- A capacidade do HashMap é potência de 2 para achar a gaveta com hash & (n - 1).

## Fronteira.java

```java
import java.util.*;

public class Fronteira {
    enum Permissao { LER, ESCREVER, APAGAR, ADMIN }

    public static void main(String[] args) {
        byte b = (byte) 0xF0;
        System.out.println(b + " e " + (b & 0xFF));

        byte[] d = {(byte) 0xAB, 0x0A};
        System.out.println(HexFormat.of().formatHex(d));
        System.out.println(Integer.toHexString(d[0]));

        int doBanco = 0b0011;
        var set = EnumSet.noneOf(Permissao.class);
        for (var p : Permissao.values()) {
            int bit = doBanco >> p.ordinal() & 1;
            if (bit == 1) set.add(p);
        }
        System.out.println(set);
        int volta = 0;
        for (var p : set) volta |= 1 << p.ordinal();
        System.out.println(volta);
    }
}
```

```output
-16 e 240
ab0a
ffffffab
[LER, ESCREVER]
3
```

```notes
7 = "byte tem sinal: 0xF0 é -16. Ao virar int, o sinal se copia para os 24 bits de cima; & 0xFF os apaga."
15 = "Com até 64 constantes é um único long: contains é um teste de bit, com tipo e nome no toString."
17 = "ordinal() como posição do bit: nunca reordene as constantes, o banco guarda a posição."
```

```panel
kind = "table"
title = "Em vez de / Use"
header = ["Em vez de", "Use"]
rows = [
  ["Laço de Kernighan", "`Integer.bitCount`"],
  ["Constantes int de flag", "`EnumSet` (int só na fronteira)"],
  ["`HashSet<Integer>` de milhões de identificadores densos", "`BitSet`: 1 bit por identificador, num `long[]`"],
]
```

```panel
kind = "text"
title = "Gaveta do HashMap"
lines = [
  "Com n potência de 2, n − 1 é só uns embaixo (16 − 1 = 1111). `h & (n − 1)` guarda os bits baixos de h: dá de 0 a 15, sem divisão, e o bit do sinal fica de fora.",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-rollout.log

{{quiz:c3-incident-1}}

# Mais fundo: o que o entrevistador cava

- Trincas não se cancelam no XOR: conto cada posição de bit e tiro % 3.
- Com dois únicos, diff & -diff separa x de y e cada grupo cancela os seus pares.
- Um identificador estilo Snowflake é um long: tempo nos bits altos, máquina no meio, sequência embaixo.

## Variacoes.java

```java
import java.util.*;

public class Variacoes {
    static int unicoEntreTrincas(int... nums) {
        int r = 0;
        for (int i = 0; i < 32; i++) {
            int soma = 0;
            for (int x : nums) soma += x >> i & 1;
            if (soma % 3 == 1) r |= 1 << i;
        }
        return r;
    }

    static int[] doisUnicos(int... nums) {
        int diff = 0;
        for (int x : nums) diff ^= x;
        int bit = diff & -diff;
        int a = 0, b = 0;
        for (int x : nums) {
            if ((x & bit) == 0) a ^= x; else b ^= x;
        }
        return new int[] {a, b};
    }

    public static void main(String[] args) {
        System.out.println(unicoEntreTrincas(2, 2, 3, 2));
        System.out.println(
            unicoEntreTrincas(-4, -4, -4, 7));
        System.out.println(Arrays.toString(
            doisUnicos(1, 2, 1, 3, 2, 5)));
    }
}
```

```output
3
7
[5, 3]
```

```notes
9 = "Quem aparece três vezes soma 0 ou 3 na coluna; o único soma 0 ou 1."
17 = "O truque do cap. 2: um bit em que x e y discordam. Os pares iguais caem sempre no mesmo grupo."
```

## armadilha.java

{{quiz:c4-trap-1}}
