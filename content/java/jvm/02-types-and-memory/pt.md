+++
title = "Tipos, variáveis e memória"
npc = "Dona Firmina das Sacas"
hello = [
  "Chega, moço. Aqui no armazém ninguém carrega saca na mão.",
  "A gente carrega a ficha com o endereço dela. Copiar ficha é fácil; saca continua uma só.",
]
after = "Confere a etiqueta com equals. A ficha só diz onde a saca mora."

[techniques.objects-equals]
name = "Objects.equals nos wrappers"
desc = "Long e Integer só são reaproveitados de -128 a 127; compare ids com Objects.equals ou como long primitivo."

[techniques.reference-copy]
name = "Cópia da referência"
desc = "Java passa a referência por valor: mudar o objeto aparece lá fora, reatribuir o parâmetro não."

[techniques.long-literal]
name = "long desde o 1º fator"
desc = "Conta que passa de 2,1 bilhões leva L no primeiro fator, ou Duration, para não estourar o int."
+++

# A ficha e a saca: o que a variável guarda

- Variável de primitivo guarda o valor. Variável de objeto guarda a referência, e o objeto mora no heap.
- Cada thread tem a sua stack de frames. O heap é um só, e o objeto vive enquanto for alcançável.
- Java passa sempre por valor: copia o número ou a referência. Mudar o objeto pela cópia aparece lá fora; reatribuir o parâmetro, não.
- Método que altera o objeto recebido vaza a mudança. Record ou cópia defensiva fecham esse bug.

## ideia.md

```md
# A ficha e a saca
- Primitivo guarda o **valor**. Objeto guarda a **referência**: a ficha com o endereço.
- Cada chamada ganha um frame na **stack**, e cada thread tem a sua. O objeto mora no **heap**, um só para todas.
- O objeto vive enquanto for alcançável: quando ninguém mais aponta, o GC (Garbage Collector, Coletor de Lixo) recolhe.
- Java passa sempre uma cópia: do número ou da ficha. Na JVM (Java Virtual Machine, Máquina Virtual Java) não existe passagem por referência.
```

```notes
4 = "GC root é o ponto de partida: variáveis locais das stacks ativas e campos `static`. O resto é alcançado seguindo as fichas."
```

```panel
kind = "table"
title = "Estado no passo \"Conta mesma = conta\""
caption = "Duas fichas, uma saca. No fim de `trocar`, a conta Bia (#2) fica sem nenhuma ficha."
header = ["Stack de main", "Heap"]
rows = [
  ["`idade` = 30", ""],
  ["`conta` → #1", "#1 Conta Ana, saldo 100"],
  ["`mesma` → #1", "(a mesma conta)"],
]
```

## FichaDeEndereco.java

```java
public class FichaDeEndereco {
    static class Saca {
        int kg;
        Saca(int kg) { this.kg = kg; }
    }

    static void encher(Saca s) { s.kg += 10; }
    static void trocar(Saca s) { s = new Saca(0); }

    public static void main(String[] args) {
        Saca saca = new Saca(50);
        encher(saca);  // segue o endereço
        trocar(saca);  // troca só a cópia
        System.out.println("saca = " + saca.kg + " kg");
    }
}
```

```output
saca = 60 kg
```

```notes
7 = "Segue a ficha e mexe na saca: o main vê."
8 = "A cópia da ficha passa a apontar para outra saca. O main não vê, e a saca nova fica sem ninguém."
```

## incidente-frete.log

{{quiz:c1-incident-1}}

# == olha a placa, equals olha o carro

- Em objeto, == compara referências e equals compara conteúdo.
- Integer e Long reaproveitam objetos de -128 a 127: == entre ids passa no teste e falha em produção.
- Wrapper com primitivo desembrulha: compara valor, mas lança NullPointerException se o wrapper for null.
- Literais iguais viram um objeto no pool. String montada em tempo de execução é objeto novo: texto se compara com equals.

## ideia.md

```md
# == olha a placa, equals olha o carro
- Em primitivo, `==` compara valores. Em objeto, compara referências. O `equals` compara conteúdo.
- O autoboxing chama `valueOf`, que reaproveita `Integer` e `Long` de -128 a 127.
- Com um lado primitivo, o wrapper é desembrulhado e compara valores. Desembrulhar um `null` (o `get` de um mapa sem a chave, por exemplo) lança NullPointerException.
- Literal vai para o pool. `new String` e concatenação com variável criam objeto novo.
```

```panel
kind = "table"
title = "Os casos do laboratório"
header = ["Caso", "==", "equals"]
rows = [
  ["`Integer` 127 e 127", "true", "true"],
  ["`Integer` 128 e 128", "false", "true"],
  ["`Integer` 128 com `int` 128", "true", "-"],
  ["`\"pix\"` e `\"pix\"`", "true", "true"],
  ["`new String(\"pix\")` e `\"pix\"`", "false", "true"],
  ["`p + \"ix\"` e `\"pix\"`", "false", "true"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## IgualdadeEmJava.java

```java
import java.util.Objects;

public class IgualdadeEmJava {
    public static void main(String[] args) {
        Long a = 42L, b = 42L;
        Long c = 1000L, d = 1000L;
        System.out.println("42 == 42: " + (a == b));
        System.out.println("1000 == 1000: " + (c == d));
        System.out.println("Objects.equals: "
            + Objects.equals(c, d));

        Integer x = 128;
        int y = 128;
        System.out.println("Integer == int: " + (x == y));

        String s = "pix", p = "p";
        System.out.println("literal: " + (s == "pix"));
        System.out.println("p + ix: " + (p + "ix" == s));
    }
}
```

```output
42 == 42: true
1000 == 1000: false
Objects.equals: true
Integer == int: true
literal: true
p + ix: false
```

```notes
8 = "Fora do cache: cada autoboxing cria um objeto, e o == compara endereços."
14 = "Um lado é `int`: o `Integer` é desembrulhado e compara valor."
18 = "Concatenação com variável cria a String na hora. Só `\"p\" + \"ix\"` constante viraria o literal."
```

# Bits contados: overflow e cast

- Cada primitivo tem tamanho fixo: int vai até ~2,1 bilhões e long até ~9,2 × 10^18.
- Overflow é silencioso e dá a volta para o negativo. Math.addExact troca o silêncio por exceção.
- Cast para tipo menor guarda só os bits de baixo, e (int) 3.99 corta. Divisão entre ints descarta a fração.
- Conta de milissegundos leva L no primeiro fator, ou melhor, Duration.

## ideia.md

```md
# Bits contados
- Todo primitivo tem número fixo de bits, como um hodômetro de 5 dígitos.
- Passou do máximo, dá a volta, sem avisar.
- O cast para tipo menor guarda só os bits de baixo. Não arredonda.
- Divisão entre ints descarta a fração: 7 / 2 = 3.
```

```panel
kind = "table"
title = "Os tipos que importam"
header = ["Tipo", "Bits", "Uso em backend"]
rows = [
  ["`byte`", "8", "dados binários, buffers"],
  ["`char`", "16", "uma unidade de texto UTF-16"],
  ["`int`", "32", "contador, tamanho, índice (até ~2,1 bi)"],
  ["`long`", "64", "id, timestamp em ms"],
  ["`double`", "64", "métrica; nunca dinheiro"],
]
```

## ConversoesDeTipo.java

```java
public class ConversoesDeTipo {
    public static void main(String[] args) {
        int max = Integer.MAX_VALUE;
        System.out.println("MAX + 1 = " + (max + 1));
        try {
            Math.addExact(max, 1);
        } catch (ArithmeticException e) {
            System.out.println("addExact: "
                + e.getMessage());
        }
        System.out.println("7 / 2 = " + (7 / 2)
            + "; 7 / 2.0 = " + (7 / 2.0));
        System.out.println("(int) 3.99 = " + (int) 3.99
            + "; round = " + Math.round(3.99));
        int duzentos = 200;
        System.out.println("(byte) 200 = "
            + (byte) duzentos);
        long ano = 365L * 24 * 60 * 60 * 1000;
        int errado = 365 * 24 * 60 * 60 * 1000;
        System.out.println("ms por ano: "
            + ano + " e " + errado);
    }
}
```

```output
MAX + 1 = -2147483648
addExact: integer overflow
7 / 2 = 3; 7 / 2.0 = 3.5
(int) 3.99 = 3; round = 4
(byte) 200 = -56
ms por ano: 31536000000 e 1471228928
```

```notes
16 = "200 = 11001000. Como byte, o 1º bit vira sinal: -56."
18 = "O L no 1º fator faz a conta inteira em long. No fim já é tarde."
```

## incidente-ttl.log

{{quiz:c3-incident-1}}

# Dinheiro não é double

- O double é binário: 0,1 não tem representação exata, e somar centavos gera diferença de conciliação.
- Dinheiro é BigDecimal criado de String, ou long em centavos. new BigDecimal(19.90) herda o erro.
- No BigDecimal, equals compara valor e escala (10.0 ≠ 10.00). compareTo compara só o valor.
- Divisão inexata exige escala e RoundingMode, senão lança ArithmeticException.

## Dinheiro.java

```java
import java.math.BigDecimal;
import java.math.RoundingMode;

public class Dinheiro {
    public static void main(String[] a) {
        System.out.println("double: " + (0.1 + 0.2));
        String exato = new BigDecimal(0.1).toString();
        System.out.println("de double: "
            + exato.substring(0, 22) + "...");
        System.out.println("de String: "
            + new BigDecimal("0.1")
                .add(new BigDecimal("0.2")));
        var dez = new BigDecimal("10.0");
        var dez2 = new BigDecimal("10.00");
        System.out.println("equals: " + dez.equals(dez2));
        System.out.println("compareTo: "
            + dez.compareTo(dez2));
        System.out.println("100 / 3 = "
            + new BigDecimal("100").divide(
                new BigDecimal("3"), 2,
                RoundingMode.HALF_EVEN));
    }
}
```

```output
double: 0.30000000000000004
de double: 0.10000000000000000555...
de String: 0.3
equals: false
compareTo: 0
100 / 3 = 33.33
```

```notes
7 = "O construtor de double copia o erro binário inteiro, com dezenas de casas."
20 = "O `2` é a escala. Sem escala e RoundingMode, uma divisão sem fim, como 100 ÷ 3, lança ArithmeticException."
21 = "HALF_EVEN é o arredondamento bancário: o meio vai para o par."
```

## ideia.md

```md
# Dinheiro: escala e arredondamento
- O `double` erra porque é binário.
- O `BigDecimal` é um inteiro sem limite mais a **escala**: as casas depois da vírgula.
- Regra: crie de String ou use centavos, escolha escala e `RoundingMode` de propósito, compare com `compareTo`.
- No JPA, mapeie para `numeric(19,2)`.
```

```panel
kind = "table"
title = "Como guardar R$ 19,90"
header = ["Forma", "Fica", "Serve?"]
rows = [
  ["`double 19.90`", "19,8999999999999985...", "não"],
  ["`new BigDecimal(19.90)`", "19,8999999999999985...", "não"],
  ["`new BigDecimal(\"19.90\")`", "19,90 exato", "sim"],
  ["`long` 1990 centavos", "1990", "sim"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

# Mais fundo: o que o entrevistador cava

- Um Long pesa 24 bytes. Um List<Long> custa bem mais que um long[], então em coleção grande uso primitivo.
- Compressed oops valem até ~32 GB de heap: passou disso, toda referência dobra.
- String é imutável para ser compartilhada sem trava, servir de chave e ser segura depois de validada. Em laço, uso StringBuilder.
- NaN não é igual a nada: uso Double.isNaN. Cast de diferença de double para int em comparator trunca.

## incidente-histograma.log

{{quiz:c5-incident-1}}

## heap.md

```md
# Quanto pesa o heap
- Um `Long` pesa 24 bytes: cabeçalho de 12, alinhamento e o campo de 8. Com cabeçalho compacto, 16.
- Um `ArrayList<Long>` de 1 milhão ocupa ~28 MB, contra 8 MB de um `long[]`.
- **Compressed oops** guardam a referência em 32 bits até ~32 GB de heap. Acima, toda referência dobra.
```

```notes
2 = "Compact object headers: opção no JDK (Java Development Kit, Kit de Desenvolvimento Java) 25, padrão no 27."
4 = "Confira: `java -XX:+PrintFlagsFinal -version | grep UseCompressedOops`."
```

## armadilha.java

{{quiz:c5-trap-1}}

## string.md

```md
# Por que String é imutável
- Compartilha entre threads sem trava.
- Serve de chave de `HashMap`: o hash fica guardado e não muda.
- Segue segura depois de validada, e permite o pool.
```

```notes
4 = "Desde o JDK 9, texto Latin-1 usa 1 byte por caractere. E `intern()` em dado dinâmico, não."
```

```panel
kind = "text"
title = "E o double?"
lines = [
  "Divisão de double por zero não lança: dá infinito, ou NaN (Not a Number, Não é um Número) em 0.0 / 0.0.",
  "Pela regra do ponto flutuante, `==`, `<` e `>` com NaN dão false, até NaN com NaN. Para testar, `Double.isNaN(x)`.",
]
```
