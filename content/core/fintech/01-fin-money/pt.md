+++
title = "Dinheiro em Java"
npc = "Seu Centavo"
hello = [
  "Ah, plantonista novo! Sente aí.",
  "Trinta anos de agência me ensinaram: o computador também erra centavo.",
]
after = "Lembre: dinheiro não é double. Nunca."

[techniques.bigdecimal-from-string]
name = "BigDecimal de String"
desc = "Criado de String (ou valueOf), nunca com new BigDecimal(double)."

[techniques.round-half-even]
name = "Arredondar no fim (HALF_EVEN)"
desc = "Um arredondamento só, no resultado, com o modo do contrato, em geral HALF_EVEN."

[techniques.largest-remainder-split]
name = "Rateio pelo maior resto"
desc = "Entrega os centavos que sobram por regra fixa, e a soma sempre fecha."
+++

# Dinheiro não é double

- O double guarda frações em base 2, então 0,1 vira dízima e 0.1 + 0.2 dá 0.30000000000000004.
- Saldo em long de centavos, taxa e conta do meio em BigDecimal criado de String.
- O equals do BigDecimal olha a escala (2.0 ≠ 2.00): comparo com compareTo e normalizo a escala.

## ideia.md

```md
# Dinheiro não é double
- **double** guarda frações em base 2: 0,1 vira dízima, como 1/3 em decimal.
- Saldo e lançamento: **long** de centavos. É exato e cabe num BIGINT.
- Taxa, juros e conta do meio: **BigDecimal**, sempre criado de String.
- Compare com `compareTo`. O `equals` olha a escala também.
- BigDecimal é imutável: `total.add(x)` sem atribuir não faz nada.
```

```notes
2 = "A régua do double marca potências de 2. Um décimo não cai em marca nenhuma."
3 = "`Math.addExact` e `multiplyExact` lançam ArithmeticException no estouro, em vez de virar lixo em silêncio."
```

```panel
kind = "table"
title = "Qual tipo, para quê"
header = ["Tipo", "Use para"]
rows = [
  ["`long` de centavos", "saldo, lançamento, valor de pagamento"],
  ["`BigDecimal`", "taxa, juros, câmbio, conta do meio"],
  ["`double`", "nunca para valor; ok para métrica"],
]
```

## Dinheiro.java

```java
import java.math.BigDecimal;
import java.util.*;

public class Dinheiro {
    public static void main(String[] args) {
        System.out.println(0.1 + 0.2);
        System.out.println(new BigDecimal(0.1));
        System.out.println(new BigDecimal("0.1"));

        var a = new BigDecimal("2.0");
        var b = new BigDecimal("2.00");
        System.out.println(a.equals(b));
        System.out.println(a.compareTo(b) == 0);
        var set = new HashSet<>(List.of(a, b));
        System.out.println(set.size());
    }
}
```

```output
0.30000000000000004
0.1000000000000000055511151231257827021181583404541015625
0.1
false
true
2
```

```notes
7 = "O construtor de double herda o erro: o 0,1 que chegou torto da base 2 vira esses 55 dígitos."
15 = "Dois elementos: `2.0` e `2.00` têm hash diferente. Um TreeSet usa compareTo e guardaria 1."
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-tarifa.log

{{quiz:c1-incident-1}}

# Dinheiro não é Double {track=kotlin}

- O Double guarda frações em base 2, então 0,1 vira dízima e 0.1 + 0.2 dá 0.30000000000000004.
- Saldo em Long de centavos, taxa e conta do meio em BigDecimal criado de String.
- No BigDecimal, == chama equals, que olha a escala (2.0 ≠ 2.00): comparo com compareTo, < ou >.

## ideia.md

```md
# Dinheiro não é Double
- **Double** guarda frações em base 2: 0,1 vira dízima, como 1/3 em decimal.
- Saldo e lançamento: **Long** de centavos. É exato e cabe num BIGINT.
- Taxa, juros e conta do meio: **BigDecimal**, criado de String: `"0.1".toBigDecimal()`.
- BigDecimal aceita `+ - * /`. O `==` chama `equals`, que olha a escala também; `compareTo`, `<` e `>` olham só o valor.
- BigDecimal é imutável: `total + x` sem atribuir não faz nada.
```

```notes
2 = "A régua do double marca potências de 2. Um décimo não cai em marca nenhuma."
3 = "A conta com `Long` dá a volta em silêncio no estouro. `Math.addExact` e `multiplyExact` lançam ArithmeticException."
```

```panel
kind = "table"
title = "Qual tipo, para quê"
header = ["Tipo", "Use para"]
rows = [
  ["`Long` de centavos", "saldo, lançamento, valor de pagamento"],
  ["`BigDecimal`", "taxa, juros, câmbio, conta do meio"],
  ["`Double`", "nunca para valor; ok para métrica"],
]
```

## dinheiro.kt

```kotlin
import java.math.BigDecimal

fun main() {
    println(0.1 + 0.2)
    println(BigDecimal(0.1))
    println(0.1.toBigDecimal())
    println("0.1".toBigDecimal())

    val a = "2.0".toBigDecimal()
    val b = "2.00".toBigDecimal()
    println(a == b)
    println(a.compareTo(b) == 0)
    println(setOf(a, b).size)

    var total = a
    total + b
    println(total)
    total += b
    println(total)
}
```

```output
0.30000000000000004
0.1000000000000000055511151231257827021181583404541015625
0.1
0.1
false
true
2
2.0
4.00
```

```notes
5 = "O construtor de Double herda o erro: o 0.1 que já chegou torto da base 2 vira esses 55 dígitos."
6 = "O `Double.toBigDecimal()` do Kotlin passa pelo texto do Double, por isso imprime 0.1. Ele não conserta uma soma que já desviou."
13 = "Dois elementos: `2.0` e `2.00` têm hashes diferentes. O `sortedSetOf` usa compareTo e guardaria 1."
16 = "O resultado é jogado fora, e o compilador avisa. `total += b` numa `var` guarda o objeto novo."
```

## armadilha.kt

{{quiz:c1-trap-2}}

## incidente-fechamento.log

{{quiz:c1-incident-2}}

# Dinheiro não é float {track=python}

- O float guarda frações em base 2, então 0,1 vira dízima e 0.1 + 0.2 dá 0.30000000000000004.
- Saldo em int de centavos, taxa e conta do meio em Decimal criado de texto.
- O == do Decimal olha o valor (2.0 == 2.00), mas o texto guarda a escala.

## ideia.md

```md
# Dinheiro não é float
- **float** guarda frações em base 2: 0,1 vira dízima, como 1/3 em decimal.
- Saldo e lançamento: **int** de centavos. É exato e cabe num BIGINT.
- Taxa, juros e conta do meio: **Decimal**, criado de texto: `Decimal("0.1")`.
- `Decimal * float` não passa: dá TypeError, e o erro aparece cedo.
- Decimal é imutável: `total + x` sem atribuir não faz nada.
```

```notes
2 = "A régua do float marca potências de 2. Um décimo não cai em marca nenhuma."
3 = "O `int` do Python não estoura, mas a coluna BIGINT tem limite: valide antes de gravar."
```

```panel
kind = "table"
title = "Qual tipo, para quê"
header = ["Tipo", "Use para"]
rows = [
  ["`int` de centavos", "saldo, lançamento, valor de pagamento"],
  ["`Decimal`", "taxa, juros, câmbio, conta do meio"],
  ["`float`", "nunca para valor; ok para métrica"],
]
```

## dinheiro.py

```python
from decimal import Decimal

print(0.1 + 0.2)
print(Decimal(0.1))
print(Decimal(str(0.1)))
print(Decimal("0.1"))

a = Decimal("2.0")
b = Decimal("2.00")
print(a == b, len({a, b}))
print(a, b)

try:
    Decimal("19.90") * 1.1
except TypeError as erro:
    print(type(erro).__name__)

total = a
total + b
print(total)
total += b
print(total)
```

```output
0.30000000000000004
0.1000000000000000055511151231257827021181583404541015625
0.1
0.1
True 1
2.0 2.00
TypeError
2.0
4.00
```

```notes
4 = "`Decimal(0.1)` copia o float inteiro, com o erro da base 2: são esses 55 dígitos."
5 = "`str(0.1)` é o texto curto do float e dá 0.1. Não conserta uma soma que já desviou."
10 = "`2.0` e `2.00` são iguais e têm o mesmo hash: o set fica com um só."
19 = "O resultado é jogado fora, sem aviso. `total += b` guarda o objeto novo."
```

## armadilha.py

{{quiz:c1-trap-3}}

## incidente-webhook.log

{{quiz:c1-incident-3}}

# Dinheiro não é float64 {track=go}

- O float64 guarda frações em base 2, então 0,1 vira dízima, e somar variáveis float64 com 0.1 e 0.2 dá 0.30000000000000004.
- Saldo em int64 de centavos, taxa e conta do meio em big.Rat criado de string.
- Um *big.Rat é um ponteiro: == compara endereços, então comparo valores com Cmp.

## ideia.md

```md
# Dinheiro não é float64
- **float64** guarda frações em base 2: 0,1 vira dízima, como 1/3 em decimal.
- Saldo e lançamento: **int64** de centavos. É exato e cabe num BIGINT.
- Taxa, juros e conta do meio: **big.Rat**, uma fração exata do math/big, criada de uma string com `SetString`.
- Compare valores com `Cmp`. O `==` entre dois *big.Rat olha os ponteiros.
- Um método do big.Rat escreve no receptor: `total.Add(total, x)` muda o próprio total.
```

```notes
2 = "A régua do float marca potências de 2. Um décimo não cai em marca nenhuma."
3 = "A conta com int64 dá a volta em silêncio no estouro. O Go não tem `+` com checagem: teste o limite antes de somar."
```

## dinheiro.go

```go
package main

import (
	"fmt"
	"math/big"
)

func main() {
	decimo, quinto := 0.1, 0.2
	fmt.Println(decimo + quinto)
	fmt.Println(0.1 + 0.2)
	deFloat := new(big.Rat).SetFloat64(0.1)
	fmt.Println(deFloat.FloatString(55))
	deTexto, _ := new(big.Rat).SetString("0.1")
	fmt.Println(deTexto.FloatString(1))

	a, _ := new(big.Rat).SetString("2.0")
	b, _ := new(big.Rat).SetString("2.00")
	fmt.Println(a == b)
	fmt.Println(a.Cmp(b) == 0)
	vistos := map[*big.Rat]bool{a: true, b: true}
	fmt.Println(len(vistos))
}
```

```output
0.30000000000000004
0.3
0.1000000000000000055511151231257827021181583404541015625
0.1
false
true
2
```

```notes
11 = "Literais são constantes sem tipo, somadas com exatidão na compilação: aqui sai 0.3. O desvio aparece com variáveis float64."
12 = "O SetFloat64 guarda exatamente o que o float64 tem: 55 casas do décimo torto."
21 = "Uma chave *big.Rat é comparada pelo ponteiro, então a e b são duas chaves."
```

## armadilha.go

{{quiz:c1-trap-4}}

## incidente-taxa-externa.log

{{quiz:c1-incident-4}}

# Dinheiro não é number {track=js-ts}

- number guarda frações em base 2: 0,1 vira dízima e 0.1 + 0.2 dá 0.30000000000000004.
- Saldo em bigint de centavos; taxa como inteiro com escala.
- Inteiro em number só é exato até 2^53 - 1: acima disso, vizinhos se confundem.

## ideia.md

```md
# Dinheiro não é number
- **number** guarda frações em base 2: 0,1 vira dízima, como 1/3 em decimal.
- Saldo e lançamento: centavos em **bigint**. É exato e cabe num BIGINT.
- Taxa: inteiro com escala. 0,033% é `33n` sobre `100_000n`.
- Texto vira centavos lendo os dígitos, nunca por `Number(texto) * 100`.
- `bigint` e `number` não se misturam numa conta: dá TypeError.
```

```notes
2 = "A régua do number marca potências de 2. Um décimo não cai em marca nenhuma."
3 = "`bigint` não tem o teto do number, mas a coluna BIGINT tem um: valide antes de gravar."
```

```panel
kind = "table"
title = "Qual tipo, para quê"
header = ["Tipo", "Use para"]
rows = [
  ["`bigint` de centavos", "saldo, lançamento, valor de pagamento"],
  ["inteiro com escala", "taxa, juros, câmbio, conta do meio"],
  ["`number`", "nunca para valor; ok para métrica"],
]
```

## dinheiro.ts

```typescript
console.log(0.1 + 0.2);
console.log((0.1).toFixed(20));
console.log(Number.MAX_SAFE_INTEGER);
console.log(2 ** 53 + 1);
console.log(9007199254740991n + 2n);

function centavos(texto: string): bigint {
  const m = /^(\d+)(?:\.(\d{1,2}))?$/.exec(texto);
  if (!m) throw new Error("valor inválido: " + texto);
  const resto = (m[2] ?? "").padEnd(2, "0");
  return BigInt(m[1]!) * 100n + BigInt(resto);
}

console.log(new Set(["2.0", "2.00"]).size);
const iguais = [centavos("2.0"), centavos("2.00")];
console.log(new Set(iguais).size);
```

```output
0.30000000000000004
0.10000000000000000555
9007199254740991
9007199254740992
9007199254740993n
2
1
```

```notes
2 = "`toFixed(20)` mostra o valor guardado: o 0,1 chega torto da base 2."
4 = "Passou de 2^53 - 1, o `number` pula inteiros: o último dígito se perde sem erro."
16 = "Em `bigint`, 2.0 e 2.00 viram os mesmos 200 centavos. Como texto, são duas entradas."
```

## armadilha.ts

{{quiz:c1-trap-5}}

## incidente-recarga.log

{{quiz:c1-incident-5}}

# Dinheiro não é double {track=csharp}

- Um double guarda frações em base 2: 0,1 não tem forma exata e 0.1 + 0.2 dá 0.30000000000000004.
- Guarde saldo em long de centavos, e faça taxa e conta intermediária em decimal, que trabalha em base 10.
- Comparar dois decimais olha o valor, então 2.0m é igual a 2.00m, mas o texto guarda as casas.

## ideia.md

```md
# Dinheiro não é double
- Um **double** guarda frações em base 2: 0,1 vira dízima, como 1/3 em decimal.
- Saldo e lançamento: centavos em um **long**. É exato e cabe num BIGINT.
- Taxa e conta intermediária: **decimal**, escrito com `m`, como em `0.1m`. Guarda de 28 a 29 dígitos significativos.
- `decimal` e `double` não se misturam: `total * 1.1` não compila.
- Um `decimal` é imutável: `decimal.Add(total, x)` devolve um valor novo.
```

```notes
2 = "A régua do double marca potências de 2. Um décimo não cai em marca nenhuma."
3 = "Um `long` de centavos tem um teto muito acima de qualquer saldo, e tem o mesmo tamanho de uma coluna BIGINT."
```

```panel
kind = "table"
title = "Que tipo, para quê"
header = ["Tipo", "Use para"]
rows = [
  ["`long` de centavos", "saldo, lançamento, valor de pagamento"],
  ["`decimal`", "taxa, juros, câmbio, conta intermediária"],
  ["`double`", "nunca para valores; serve para métricas"],
]
```

## Dinheiro.cs

```csharp
using System.Globalization;

CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo("en-US");

Console.WriteLine(0.1 + 0.2);
Console.WriteLine(0.1m + 0.2m);
Console.WriteLine(new decimal(0.1));
Console.WriteLine((decimal)(0.1 + 0.2));
Console.WriteLine(0.1 + 0.2 == 0.3);

var a = 2.0m;
var b = 2.00m;
Console.WriteLine(a == b);
Console.WriteLine(new HashSet<decimal> { a, b }.Count);
Console.WriteLine($"{a} {b}");

var total = a;
decimal.Add(total, b);
Console.WriteLine(total);
total += b;
Console.WriteLine(total);
```

```output
0.30000000000000004
0.3
0.1000000000000000055511151231
0.3000000000000000444089209850
False
True
1
2.0 2.00
2.0
4.00
```

```notes
7 = "Criado a partir de um double, o decimal copia o erro do double. No .NET 11 isso vale para `new decimal` e para a conversão; antes, arredondava para 15 dígitos."
14 = "2.0m e 2.00m são iguais e têm o mesmo código hash: um elemento só no conjunto."
18 = "O resultado é jogado fora, e `total` continua 2.0."
```

## armadilha.cs

{{quiz:c1-trap-6}}

## incidente-pedido.log

{{quiz:c1-incident-6}}

# Arredondar uma vez, com a regra do contrato

- Toda conta que cria casas pede escala e modo explícitos: divide sem escala numa dízima lança ArithmeticException.
- HALF_UP acumula viés numa soma. HALF_EVEN leva o empate ao par e o viés some.
- O modo vem do contrato ou do regulador, e arredondo uma vez, no fim.

## ideia.md

```md
# Uma casa nova pede escala e modo
- Divisão, taxa, juros e câmbio criam casas: diga sempre a **escala** e o **modo**.
- **HALF_UP** sobe todo empate e cria viés. **HALF_EVEN**, o do banqueiro, leva o empate ao par: 2,345 vira 2,34 e 2,355 vira 2,36.
- O modo vem do **contrato** ou do regulador. Eu o deixo explícito, num lugar só, com teste.
- Arredonde **uma vez, no fim**: arredondar a cada passo faz o erro render.
```

```notes
2 = "`UNNECESSARY` lança exceção se precisar arredondar: bom para validar entrada."
3 = "`DOWN` trunca rumo a zero. `FLOOR` desce até nos negativos: -2,345 vira -2,35."
```

```panel
kind = "bars"
title = "Somando 10.000 valores com meio centavo"
caption = "Soma exata: 500.000,00. A cantina que sobe todo meio centavo ganha em cada troco."
unit = "R$"
items = [
  { label = "HALF_UP", value = 50.0, color = "erro", text = "+50,00" },
  { label = "HALF_EVEN", value = 0.0, color = "ok", text = "+0,00" },
]
```

## Arredondar.java

```java
import java.math.*;
import java.util.List;
import static java.math.RoundingMode.*;

public class Arredondar {
    static String r(String v, RoundingMode m) {
        var x = new BigDecimal(v);
        return x.setScale(2, m).toString();
    }

    public static void main(String[] args) {
        var casos = List.of("2.345", "2.355", "-2.345");
        for (var v : casos) {
            System.out.println(v
                + " UP=" + r(v, HALF_UP)
                + " EVEN=" + r(v, HALF_EVEN)
                + " DOWN=" + r(v, DOWN)
                + " FLOOR=" + r(v, FLOOR));
        }
        var dez = new BigDecimal("10");
        var tres = new BigDecimal("3");
        try {
            dez.divide(tres);
        } catch (ArithmeticException e) {
            var msg = e.getMessage();
            System.out.println(msg.split(";")[0]);
        }
        var q = dez.divide(tres, 2, HALF_EVEN);
        System.out.println(q);
    }
}
```

```output
2.345 UP=2.35 EVEN=2.34 DOWN=2.34 FLOOR=2.34
2.355 UP=2.36 EVEN=2.36 DOWN=2.35 FLOOR=2.35
-2.345 UP=-2.35 EVEN=-2.34 DOWN=-2.34 FLOOR=-2.35
Non-terminating decimal expansion
3.33
```

```notes
18 = "DOWN e FLOOR só se separam nos negativos: -2,345 dá -2,34 com DOWN e -2,35 com FLOOR."
23 = "Sem escala, 10/3 não tem fim e lança exceção."
```

## incidente-parcelas.log

{{quiz:c2-incident-1}}

# Arredondar uma vez, com a regra do contrato {track=kotlin}

- Toda conta que cria casas pede escala e modo: divide sem eles numa dízima lança ArithmeticException.
- O / do Kotlin no BigDecimal arredonda com HALF_EVEN e mantém a escala do lado esquerdo: prático, e fácil de perder casas.
- HALF_UP acumula viés numa soma. O modo vem do contrato ou do regulador, e arredondo uma vez, no fim.

## ideia.md

```md
# Uma casa nova pede escala e modo
- Divisão, taxa, juros e câmbio criam casas: saiba sempre a **escala** e o **modo**.
- **HALF_UP** sobe todo empate e cria viés. **HALF_EVEN**, o do banqueiro, leva o empate ao par: 2,345 vira 2,34 e 2,355 vira 2,36.
- `a / b` é `a.divide(b, RoundingMode.HALF_EVEN)`: o resultado tem a **escala de `a`**.
- O modo vem do **contrato** ou do regulador. Eu o deixo explícito, num lugar só, com teste.
- Arredonde **uma vez, no fim**: arredondar a cada passo faz o erro render.
```

```notes
2 = "`UNNECESSARY` lança exceção se precisar arredondar: bom para validar entrada."
3 = "`DOWN` trunca rumo a zero. `FLOOR` desce mesmo nos negativos: -2.345 vira -2.35."
```

```panel
kind = "bars"
title = "Somando 10.000 valores com meio centavo"
caption = "Soma exata: 500.000,00. A cantina que sobe todo meio centavo ganha em cada troco."
unit = "R$"
items = [
  { label = "HALF_UP", value = 50.0, color = "erro", text = "+50.00" },
  { label = "HALF_EVEN", value = 0.0, color = "ok", text = "+0.00" },
]
```

## arredondar.kt

```kotlin
import java.math.BigDecimal
import java.math.RoundingMode
import java.math.RoundingMode.*

fun r(v: String, modo: RoundingMode) =
    v.toBigDecimal().setScale(2, modo)

fun main() {
    for (v in listOf("2.345", "2.355", "-2.345")) {
        println("$v UP=${r(v, HALF_UP)}" +
            " EVEN=${r(v, HALF_EVEN)}" +
            " DOWN=${r(v, DOWN)}" +
            " FLOOR=${r(v, FLOOR)}")
    }
    val dez = "10".toBigDecimal()
    val tres = "3".toBigDecimal()
    try {
        dez.divide(tres)
    } catch (e: ArithmeticException) {
        println(e.message?.substringBefore(";"))
    }
    println(dez.divide(tres, 2, HALF_EVEN))
    println(dez / tres)
    println("10.00".toBigDecimal() / tres)
}
```

```output
2.345 UP=2.35 EVEN=2.34 DOWN=2.34 FLOOR=2.34
2.355 UP=2.36 EVEN=2.36 DOWN=2.35 FLOOR=2.35
-2.345 UP=-2.35 EVEN=-2.34 DOWN=-2.34 FLOOR=-2.35
Non-terminating decimal expansion
3.33
3
3.33
```

```notes
13 = "DOWN e FLOOR só se separam nos negativos: -2.345 dá -2.34 com DOWN e -2.35 com FLOOR."
18 = "Sem escala, 10/3 não termina e lança exceção."
23 = "O operador mantém a escala do lado esquerdo: `10` tem escala 0, então 10 / 3 dá 3."
```

## incidente-taxa.log

{{quiz:c2-incident-2}}

# Arredondar uma vez, com a regra do contrato {track=python}

- O Decimal corta cada operação na precisão do contexto (28 dígitos): uma dízima não lança erro, e o centavo sai de um quantize.
- HALF_UP acumula viés numa soma. HALF_EVEN, o padrão do contexto, leva o empate ao par.
- O modo vem do contrato ou do regulador, e arredondo uma vez, no fim.

## ideia.md

```md
# Uma casa nova pede escala e modo
- Divisão, taxa, juros e câmbio criam casas: saiba sempre a **escala** e o **modo**.
- **HALF_UP** sobe todo empate e cria viés. **HALF_EVEN**, o do banqueiro, leva o empate ao par: 2,345 vira 2,34 e 2,355 vira 2,36.
- `x.quantize(Decimal("0.01"))` deixa `x` com as casas do modelo; sem `rounding=`, vale o modo do contexto.
- O modo vem do **contrato** ou do regulador. Eu o deixo explícito, num lugar só, com teste.
- Arredonde **uma vez, no fim**: arredondar a cada passo faz o erro render.
```

```notes
2 = "Ligar a armadilha `Inexact` do contexto faz um arredondamento virar exceção: bom para validar entrada."
3 = "`ROUND_DOWN` trunca rumo a zero. `ROUND_FLOOR` desce mesmo nos negativos: -2.345 vira -2.35."
```

```panel
kind = "bars"
title = "Somando 10.000 valores com meio centavo"
caption = "Soma exata: 500.000,00. A cantina que sobe todo meio centavo ganha em cada troco."
unit = "R$"
items = [
  { label = "HALF_UP", value = 50.0, color = "erro", text = "+50.00" },
  { label = "HALF_EVEN", value = 0.0, color = "ok", text = "+0.00" },
]
```

## arredondar.py

```python
from decimal import (
    ROUND_DOWN, ROUND_FLOOR, ROUND_HALF_EVEN,
    ROUND_HALF_UP, Decimal, Inexact, localcontext)

CENTAVO = Decimal("0.01")


def r(v, modo):
    return Decimal(v).quantize(CENTAVO, rounding=modo)


for v in ["2.345", "2.355", "-2.345"]:
    print(f"{v} UP={r(v, ROUND_HALF_UP)}"
          f" EVEN={r(v, ROUND_HALF_EVEN)}"
          f" DOWN={r(v, ROUND_DOWN)}"
          f" FLOOR={r(v, ROUND_FLOOR)}")

terco = Decimal("10") / Decimal("3")
print(terco)
print(terco.quantize(CENTAVO))
print(Decimal("2.665").quantize(CENTAVO))
print(round(Decimal("2.665"), 2), round(2.665, 2))

with localcontext() as contexto:
    contexto.traps[Inexact] = True
    try:
        Decimal("2.665").quantize(CENTAVO)
    except Inexact:
        print("precisaria arredondar")
```

```output
2.345 UP=2.35 EVEN=2.34 DOWN=2.34 FLOOR=2.34
2.355 UP=2.36 EVEN=2.36 DOWN=2.35 FLOOR=2.35
-2.345 UP=-2.35 EVEN=-2.34 DOWN=-2.34 FLOOR=-2.35
3.333333333333333333333333333
3.33
2.66
2.66 2.67
precisaria arredondar
```

```notes
16 = "DOWN e FLOOR só se separam nos negativos: -2.345 dá -2.34 com DOWN e -2.35 com FLOOR."
19 = "10/3 não termina, e o contexto corta em 28 dígitos, sem exceção."
22 = "O `round` do Decimal usa HALF_EVEN. O float 2.665 já é um fio acima de 2,665, por isso sobe."
25 = "Com a armadilha ligada, arredondar levanta `Inexact`."
```

## incidente-juros.log

{{quiz:c2-incident-3}}

# Arredondar uma vez, com a regra do contrato {track=go}

- Toda conta que cria casas pede escala e modo: a divisão de int64 joga o resto fora em silêncio.
- Meio para cima acumula viés numa soma. Meio para o par leva o empate ao dígito par e o viés some.
- O modo vem do contrato ou do regulador, e arredondo uma vez, no fim.

## ideia.md

```md
# Uma casa nova pede escala e modo
- Divisão, taxa, juros e câmbio criam casas: diga sempre a **escala** e o **modo**.
- **Meio para cima** leva todo empate para longe do zero e cria viés. **Meio para o par**, o do banqueiro, leva o empate ao dígito par: 2,345 vira 2,34 e 2,355 vira 2,36.
- `big.Int.Divide` arredonda um quociente com `big.Trunc`, `big.Floor`, `big.Round` (meio para o par) ou `big.Ceil`. Não há modo meio para cima.
- O modo vem do **contrato** ou do regulador. Eu o deixo explícito, num lugar só, com teste.
- Arredonde **uma vez, no fim**: arredondar a cada passo faz o erro render.
```

```notes
2 = "Com dinheiro em int64, a escala é a unidade escolhida: centavos são duas casas."
4 = "`big.Trunc` corta rumo a zero. `big.Floor` desce até nos negativos."
```

## arredondar.go

```go
package main

import (
	"fmt"
	"math/big"
)

func centavos(c *big.Int) string {
	return new(big.Rat).SetFrac(c, big.NewInt(100)).FloatString(2)
}

func main() {
	for _, milesimos := range []int64{2345, 2355, -2345} {
		x := big.NewInt(milesimos)
		dez := big.NewInt(10)
		par, _ := new(big.Int).Divide(x, dez, nil, big.Round)
		baixo, _ := new(big.Int).Divide(x, dez, nil, big.Trunc)
		piso, _ := new(big.Int).Divide(x, dez, nil, big.Floor)
		valor := big.NewRat(milesimos, 1000)
		fmt.Println(valor.FloatString(3),
			"UP="+valor.FloatString(2),
			"EVEN="+centavos(par),
			"DOWN="+centavos(baixo),
			"FLOOR="+centavos(piso))
	}
	terco := big.NewRat(10, 3)
	fmt.Println(terco.RatString(), terco.FloatString(2))
}
```

```output
2.345 UP=2.35 EVEN=2.34 DOWN=2.34 FLOOR=2.34
2.355 UP=2.36 EVEN=2.36 DOWN=2.35 FLOOR=2.35
-2.345 UP=-2.35 EVEN=-2.34 DOWN=-2.34 FLOOR=-2.35
10/3 3.33
```

```notes
18 = "Trunc e Floor só se separam nos negativos: -2.345 dá -2.34 com Trunc e -2.35 com Floor."
21 = "O FloatString desempata para longe do zero, ou seja, meio para cima: formatar também é arredondar."
27 = "Um big.Rat guarda 10/3 exato. Ele só vira decimal no FloatString, que pede as casas."
```

## incidente-comissao.log

{{quiz:c2-incident-4}}

# Arredondar uma vez, com a regra do contrato {track=js-ts}

- A divisão de bigint corta a fração: o modo de arredondamento é código seu, sobre o resto.
- Meio para o par leva o empate ao dígito par. Um só arredondamento, no fim, com o modo do contrato.
- toFixed arredonda o valor binário, não o decimal que você digitou.

## ideia.md

```md
# Uma casa nova pede escala e modo
- Divisão, taxa, juros e câmbio criam casas: diga sempre a **escala** e o **modo**.
- **Meio para cima** leva todo empate para longe do zero e cria viés. **Meio para o par**, o do banqueiro, leva o empate ao dígito par: 2,345 vira 2,34 e 2,355 vira 2,36.
- A divisão de `bigint` corta rumo a zero: o modo sai do quociente e do resto, num lugar só, com teste.
- `toFixed` trabalha sobre o binário: `(1.005).toFixed(2)` dá "1.00".
- Para exibir, `Intl.NumberFormat` tem a opção `roundingMode` e aceita o decimal como texto.
- Arredonde **uma vez, no fim**: arredondar a cada passo faz o erro render.
```

```notes
2 = "A escala é a unidade em que você guarda: centavos são duas casas."
4 = "Cortar rumo a zero é o DOWN. O FLOOR desce até nos negativos: -2,345 vira -2,35."
```

## arredondar.ts

```typescript
type Modo = "up" | "even" | "down" | "floor";

// d > 0: corta e arredonda o resto uma única vez
function dividir(n: bigint, d: bigint, modo: Modo) {
  let q = n / d; // corta em direção a zero
  const r = n % d;
  const sinal = n < 0n ? -1n : 1n;
  const dobro = 2n * r * sinal;
  const impar = q % 2n !== 0n;
  if (modo === "floor" && r < 0n) q -= 1n;
  if (modo === "up" && dobro >= d) q += sinal;
  if (modo === "even"
      && (dobro > d || (dobro === d && impar)))
    q += sinal;
  return q;
}

function texto(c: bigint) {
  const s = c < 0n ? "-" : "";
  const a = c < 0n ? -c : c;
  const fim = String(a % 100n).padStart(2, "0");
  return `${s}${a / 100n}.${fim}`;
}

const casos = [2345n, 2355n, -2345n]; // milésimos
for (const v of casos) {
  const r = (m: Modo) => texto(dividir(v, 10n, m));
  console.log((Number(v) / 1000).toFixed(3)
    + " UP=" + r("up") + " EVEN=" + r("even")
    + " DOWN=" + r("down") + " FLOOR=" + r("floor"));
}
console.log(10n / 3n);
console.log(texto(dividir(1000n, 3n, "even")));
console.log((1.005).toFixed(2));
```

```output
2.345 UP=2.35 EVEN=2.34 DOWN=2.34 FLOOR=2.34
2.355 UP=2.36 EVEN=2.36 DOWN=2.35 FLOOR=2.35
-2.345 UP=-2.35 EVEN=-2.34 DOWN=-2.34 FLOOR=-2.35
3n
3.33
1.00
```

```notes
30 = "DOWN e FLOOR só se separam nos negativos: -2,345 dá -2,34 com DOWN e -2,35 com FLOOR."
32 = "10/3 em `bigint` dá 3: o resto some sem aviso."
```

## incidente-estorno.log

{{quiz:c2-incident-5}}

# Arredondar uma vez, com a regra do contrato {track=csharp}

- 10m / 3 não lança nada: o resultado é cortado em 28 a 29 dígitos, e o centavo sai do Math.Round com o modo declarado.
- Math.Round sem modo leva o empate ao dígito par; AwayFromZero é meio para cima e acumula um viés.
- Tire o modo do contrato, e arredonde uma única vez, no fim.

## ideia.md

```md
# Uma casa nova pede escala e modo
- Diga os dois: quantas casas, e qual modo de **MidpointRounding**.
- **AwayFromZero** leva o empate para cima em valores positivos. **ToEven** leva ao dígito par: 2,345 vira 2,34 e 2,355 vira 2,36.
- `Math.Round(x, 2)` sem modo é **ToEven**. O modo é o terceiro argumento.
- A regra vem do **contrato**, não do gosto do engenheiro.
- Arredonde **uma vez**, no fim. A conta intermediária guarda todos os dígitos.
- Para chegar a um inteiro, a conversão `(long)` descarta a fração, e `Convert.ToInt64` arredonda.
```

```notes
3 = "Em muitos empates, subir sempre soma um centavo atrás do outro. Indo ao par, as subidas e descidas se cancelam."
4 = "`ToZero` só corta. `ToNegativeInfinity` e `ToPositiveInfinity` não esperam um empate: cada um vai para o seu lado."
```

```panel
kind = "bars"
title = "Somando 10.000 valores com meio centavo"
caption = "Soma exata: 500.000,00. Subir todo meio centavo acrescenta 50,00 inteiros a ela."
unit = "R$"
items = [
  { label = "AwayFromZero", value = 50.0, color = "erro", text = "+50,00" },
  { label = "ToEven", value = 0.0, color = "ok", text = "+0,00" },
]
```

## Arredondar.cs

```csharp
using System.Globalization;
using static System.MidpointRounding;

CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo("en-US");

foreach (var v in new[] { 2.345m, 2.355m, -2.345m })
{
    Console.WriteLine($"{v} UP={Math.Round(v, 2, AwayFromZero)}"
        + $" EVEN={Math.Round(v, 2, ToEven)}"
        + $" DOWN={Math.Round(v, 2, ToZero)}"
        + $" FLOOR={Math.Round(v, 2, ToNegativeInfinity)}");
}

var terco = 10m / 3;
Console.WriteLine(terco);
Console.WriteLine(Math.Round(terco, 2, ToEven));
Console.WriteLine(Math.Round(2.665m, 2));
```

```output
2.345 UP=2.35 EVEN=2.34 DOWN=2.34 FLOOR=2.34
2.355 UP=2.36 EVEN=2.36 DOWN=2.35 FLOOR=2.35
-2.345 UP=-2.35 EVEN=-2.34 DOWN=-2.34 FLOOR=-2.35
3.3333333333333333333333333333
3.33
2.66
```

```notes
10 = "`ToZero` trunca em direção a zero, nos dois sinais."
17 = "Sem modo informado: o empate em 2,665 vai para o dígito par, 6."
```

## incidente-recibo.log

{{quiz:c2-incident-6}}

# O centavo que sobra

- Arredondar cada parte quase nunca fecha a soma: 100,00 em 3 dá 99,99.
- Maior resto: trunco em centavos e entrego os centavos que faltam às partes de maior resto, com desempate fixo.
- Defendo e testo o invariante: a soma das partes é o total, e cada parte fica a menos de 1 centavo do ideal.

## ideia.md

```md
# O centavo que sobra
- Três amigos, conta de 100,00: 33,33 cada e sobra 1 centavo. Alguém paga 33,34.
- **Maior resto**: trunco cada parte em centavos e dou os centavos que faltam, um a um, às partes de maior resto.
- O centavo extra vai para um lugar **fixo e documentado**: 1ª parcela, maior parte ou conta da casa. A auditoria refaz a conta.
- Aparece em split entre lojistas, parcelas, frete e comissão.
```

```notes
4 = "No parcelamento brasileiro, é comum a 1ª ou a última parcela absorver a diferença, conforme o contrato."
```

```panel
kind = "table"
title = "100,00 em pesos 1, 1 e 1"
header = ["Parte", "Ideal", "Arredondado", "Maior resto"]
rows = [
  ["1", "33,3333", "33,33", "33,34"],
  ["2", "33,3333", "33,33", "33,33"],
  ["3", "33,3333", "33,33", "33,33"],
  ["**Soma**", "100,00", "99,99", "100,00"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Rateio.java

```java
import java.math.BigDecimal;
import java.util.*;

public class Rateio {
    static long[] ratear(long total, long... pesos) {
        int n = pesos.length;
        long soma = Arrays.stream(pesos).sum();
        long[] parte = new long[n], resto = new long[n];
        long dado = 0;
        for (int i = 0; i < n; i++) {
            long v = Math.multiplyExact(total, pesos[i]);
            parte[i] = v / soma;
            resto[i] = v % soma;
            dado += parte[i];
        }
        Integer[] ordem = new Integer[n];
        for (int i = 0; i < n; i++) ordem[i] = i;
        Arrays.sort(ordem,
            (a, b) -> Long.compare(resto[b], resto[a]));
        for (int k = 0; k < total - dado; k++)
            parte[ordem[k]]++;
        return parte;
    }

    static String r(long[] a) {
        return Arrays.stream(a)
            .mapToObj(c -> BigDecimal.valueOf(c, 2))
            .toList().toString();
    }

    static boolean fecha(long total, long[] pesos) {
        long[] p = ratear(total, pesos);
        long soma = Arrays.stream(pesos).sum(), s = 0;
        for (int i = 0; i < p.length; i++) {
            double ideal = 1.0 * total * pesos[i] / soma;
            if (Math.abs(p[i] - ideal) >= 1) return false;
            s += p[i];
        }
        return s == total;
    }

    public static void main(String[] args) {
        System.out.println(r(ratear(10_000, 1, 1, 1)));
        System.out.println(r(ratear(10_000, 50, 30, 20)));
        System.out.println(r(ratear(1_999, 85, 10, 5)));

        var rnd = new Random(3);
        boolean ok = true;
        for (int t = 0; t < 100_000; t++) {
            long total = rnd.nextInt(10_000_000);
            int n = 1 + rnd.nextInt(12);
            var pesos = rnd.longs(n, 1, 1000);
            ok &= fecha(total, pesos.toArray());
        }
        var res = ok ? "ok" : "FALHOU";
        System.out.println("100 mil rateios: " + res);
    }
}
```

```output
[33.34, 33.33, 33.33]
[50.00, 30.00, 20.00]
[16.99, 2.00, 1.00]
100 mil rateios: ok
```

```notes
18 = "Arrays.sort de objetos é estável: no empate de resto, vence o menor índice. É o desempate fixo."
47 = "Teste de propriedade: sorteia 100 mil casos e confere o invariante. É o teste que eu levaria para o projeto."
```

```kotlin name=rateio.kt
import java.math.BigDecimal
import kotlin.math.abs
import kotlin.random.Random

fun ratear(total: Long, pesos: List<Long>): LongArray {
    val soma = pesos.sum()
    val exato = pesos.map {
        Math.multiplyExact(total, it)
    }
    val parte = LongArray(pesos.size) { exato[it] / soma }
    val ordem = pesos.indices
        .sortedByDescending { exato[it] % soma }
    val sobra = (total - parte.sum()).toInt()
    for (i in ordem.take(sobra)) parte[i]++
    return parte
}

fun mostrar(a: LongArray) =
    a.map { BigDecimal.valueOf(it, 2) }

fun fecha(total: Long, pesos: List<Long>): Boolean {
    val parte = ratear(total, pesos)
    val soma = pesos.sum()
    val perto = pesos.indices.all {
        val ideal = 1.0 * total * pesos[it] / soma
        abs(parte[it] - ideal) < 1
    }
    return perto && parte.sum() == total
}

fun main() {
    println(mostrar(ratear(10_000, listOf(1L, 1, 1))))
    println(mostrar(ratear(10_000, listOf(50L, 30, 20))))
    println(mostrar(ratear(1_999, listOf(85L, 10, 5))))

    val rnd = Random(3)
    val ok = (1..100_000).all {
        val total = rnd.nextLong(10_000_000)
        val pesos = List(rnd.nextInt(1, 13)) {
            rnd.nextLong(1, 1000)
        }
        fecha(total, pesos)
    }
    val res = if (ok) "ok" else "FALHOU"
    println("100 mil rateios: $res")
}
```

```output
[33.34, 33.33, 33.33]
[50.00, 30.00, 20.00]
[16.99, 2.00, 1.00]
100 mil rateios: ok
```

```notes
12 = "`sortedByDescending` é estável: empate de resto vai para o menor índice. É o desempate fixo."
37 = "Teste de propriedade: sorteia 100 mil casos e confere o invariante. É o teste que eu levaria para o projeto."
```

```python name=rateio.py
import random
from decimal import Decimal


def ratear(total, pesos):
    soma = sum(pesos)
    contas = [divmod(total * p, soma) for p in pesos]
    parte = [q for q, _ in contas]
    ordem = sorted(range(len(pesos)),
                   key=lambda i: contas[i][1],
                   reverse=True)
    for i in ordem[:total - sum(parte)]:
        parte[i] += 1
    return parte


def mostrar(partes):
    reais = [str(Decimal(c).scaleb(-2)) for c in partes]
    return "[" + ", ".join(reais) + "]"


def fecha(total, pesos):
    partes = ratear(total, pesos)
    soma = sum(pesos)
    perto = all(
        abs(parte * soma - total * peso) < soma
        for parte, peso in zip(partes, pesos))
    return perto and sum(partes) == total


print(mostrar(ratear(10_000, [1, 1, 1])))
print(mostrar(ratear(10_000, [50, 30, 20])))
print(mostrar(ratear(1_001, [40, 35, 25])))

sorteio = random.Random(3)
ok = True
for _ in range(100_000):
    total = sorteio.randrange(10_000_000)
    n = sorteio.randint(1, 12)
    pesos = [sorteio.randrange(1, 1000) for _ in range(n)]
    ok &= fecha(total, pesos)
resultado = "ok" if ok else "FALHOU"
print(f"100 mil rateios: {resultado}")
```

```output
[33.34, 33.33, 33.33]
[50.00, 30.00, 20.00]
[4.01, 3.50, 2.50]
100 mil rateios: ok
```

```notes
9 = "`sorted` é estável, mesmo com `reverse=True`: no empate de resto, vence o menor índice. É o desempate fixo."
26 = "O invariante usa só inteiros: a parte fica a menos de 1 centavo do ideal."
37 = "Teste de propriedade: sorteia 100 mil casos e confere o invariante. É o teste que eu levaria para o projeto."
```

```go name=rateio.go
package main

import (
	"cmp"
	"fmt"
	"math"
	"math/big"
	"math/rand/v2"
	"slices"
)

func ratear(total int64, pesos []int64) []int64 {
	var soma, dado int64
	for _, w := range pesos {
		soma += w
	}
	parte := make([]int64, len(pesos))
	resto := make([]int64, len(pesos))
	ordem := make([]int, len(pesos))
	for i, w := range pesos {
		parte[i] = total * w / soma
		resto[i] = total * w % soma
		dado += parte[i]
		ordem[i] = i
	}
	slices.SortStableFunc(ordem, func(a, b int) int {
		return cmp.Compare(resto[b], resto[a])
	})
	for _, i := range ordem[:total-dado] {
		parte[i]++
	}
	return parte
}

func mostrar(a []int64) []string {
	var saida []string
	for _, c := range a {
		saida = append(saida, big.NewRat(c, 100).FloatString(2))
	}
	return saida
}

func fecha(total int64, pesos []int64) bool {
	var soma, s int64
	for _, w := range pesos {
		soma += w
	}
	parte := ratear(total, pesos)
	for i, w := range pesos {
		ideal := float64(total) * float64(w) / float64(soma)
		if math.Abs(float64(parte[i])-ideal) >= 1 {
			return false
		}
		s += parte[i]
	}
	return s == total
}

func main() {
	fmt.Println(mostrar(ratear(10_000, []int64{1, 1, 1})))
	fmt.Println(mostrar(ratear(10_000, []int64{50, 30, 20})))
	fmt.Println(mostrar(ratear(1_999, []int64{85, 10, 5})))

	rnd := rand.New(rand.NewPCG(3, 3))
	ok := true
	for range 100_000 {
		total := rnd.Int64N(10_000_000)
		pesos := make([]int64, 1+rnd.IntN(12))
		for i := range pesos {
			pesos[i] = 1 + rnd.Int64N(999)
		}
		ok = fecha(total, pesos) && ok
	}
	res := "ok"
	if !ok {
		res = "FALHOU"
	}
	fmt.Println("100 mil rateios:", res)
}
```

```output
[33.34 33.33 33.33]
[50.00 30.00 20.00]
[16.99 2.00 1.00]
100 mil rateios: ok
```

```notes
26 = "O SortStableFunc mantém a ordem original no empate de resto, então vence o menor índice. É o desempate fixo."
66 = "Teste de propriedade: sorteia 100 mil casos e confere o invariante. É o teste que eu levaria para o projeto."
```

```typescript name=rateio.ts
function ratear(total: bigint, pesos: bigint[]) {
  const soma = pesos.reduce((s, p) => s + p, 0n);
  const parte = pesos.map((p) => (total * p) / soma);
  const resto = pesos.map((p) => (total * p) % soma);
  const dado = parte.reduce((s, p) => s + p, 0n);
  const ordem = pesos.map((_, i) => i).sort(
    (a, b) => Number(resto[b]! - resto[a]!));
  for (let k = 0; k < Number(total - dado); k++)
    parte[ordem[k]!]! += 1n;
  return parte;
}

function texto(partes: bigint[]) {
  const um = (c: bigint) =>
    `${c / 100n}.${String(c % 100n).padStart(2, "0")}`;
  return "[" + partes.map(um).join(", ") + "]";
}

function fecha(total: bigint, pesos: bigint[]) {
  const p = ratear(total, pesos);
  const soma = pesos.reduce((s, x) => s + x, 0n);
  let s = 0n;
  for (let i = 0; i < p.length; i++) {
    const d = p[i]! * soma - total * pesos[i]!;
    if (d >= soma || d <= -soma) return false;
    s += p[i]!;
  }
  return s === total;
}

console.log(texto(ratear(10_000n, [1n, 1n, 1n])));
console.log(texto(ratear(10_000n, [50n, 30n, 20n])));
console.log(texto(ratear(1_999n, [85n, 10n, 5n])));

let semente = 3;
const sorteia = (n: number) => {
  semente = (semente * 48271) % 2147483647;
  return semente % n;
};
let ok = true;
for (let t = 0; t < 100_000; t++) {
  const total = BigInt(sorteia(10_000_000));
  const pesos = Array.from(
    { length: 1 + sorteia(12) },
    () => BigInt(1 + sorteia(999)));
  ok &&= fecha(total, pesos);
}
console.log("100 mil rateios: " + (ok ? "ok" : "FALHOU"));
```

```output
[33.34, 33.33, 33.33]
[50.00, 30.00, 20.00]
[16.99, 2.00, 1.00]
100 mil rateios: ok
```

```notes
6 = "`sort` é estável: no empate de resto, ganha o menor índice. É o desempate fixo."
35 = "Teste de propriedade: sorteia 100 mil casos, com semente fixa, e confere o invariante."
```

```csharp name=Rateio.cs
using System.Globalization;

var cultura = CultureInfo.GetCultureInfo("en-US");

Console.WriteLine(Mostrar(Ratear(10_000, [1, 1, 1])));
Console.WriteLine(Mostrar(Ratear(10_000, [50, 30, 20])));
Console.WriteLine(Mostrar(Ratear(1_999, [85, 10, 5])));

var sorteio = new Random(3);
var ok = true;
for (var t = 0; t < 100_000; t++)
{
    long total = sorteio.Next(10_000_000);
    var pesos = new long[sorteio.Next(1, 13)];
    for (var i = 0; i < pesos.Length; i++)
        pesos[i] = sorteio.Next(1, 1000);
    ok &= Fecha(total, pesos);
}
Console.WriteLine("100k rateios: " + (ok ? "ok" : "FALHOU"));

static long[] Ratear(long total, long[] pesos)
{
    var soma = pesos.Sum();
    var exato = pesos.Select(w => checked(total * w)).ToArray();
    var parte = exato.Select(e => e / soma).ToArray();
    var ordem = Enumerable.Range(0, pesos.Length)
        .OrderByDescending(i => exato[i] % soma);
    foreach (var i in ordem.Take((int)(total - parte.Sum())))
        parte[i]++;
    return parte;
}

string Mostrar(long[] partes) =>
    "[" + string.Join(", ",
        partes.Select(c => (c / 100m).ToString("F2", cultura))) + "]";

static bool Fecha(long total, long[] pesos)
{
    var parte = Ratear(total, pesos);
    var soma = pesos.Sum();
    var perto = parte.Zip(pesos,
        (s, w) => Math.Abs(s * soma - total * w) < soma);
    return perto.All(x => x) && parte.Sum() == total;
}
```

```output
[33.34, 33.33, 33.33]
[50.00, 30.00, 20.00]
[16.99, 2.00, 1.00]
100k rateios: ok
```

```notes
17 = "Teste de propriedade: sorteia 100 mil casos, com semente fixa, e confere a invariante."
27 = "`OrderByDescending` é estável: no empate de resto, ganha o menor índice. É o desempate fixo."
```

# Valor tem moeda, e a borda devolve o double

- Valor sem moeda é número solto: o record Money recusa somar moedas diferentes.
- Cada moeda tem suas casas (EUR 2, JPY 0, KWD 3): uso getDefaultFractionDigits, nunca × 100 fixo.
- Na API o valor vai como inteiro na unidade menor mais a moeda, e no banco como NUMERIC ou BIGINT, nunca FLOAT.

## ideia.md

```md
# Valor tem moeda
- **Money** = valor em unidade menor + moeda, juntos num record.
- Cada moeda tem suas casas. Pergunte à moeda, nunca assuma 2.
- Moedas diferentes não se somam: o Money recusa.
- Casas demais também: 10,005 em EUR é recusado.
```

```panel
kind = "table"
title = "Casas por moeda"
header = ["Moeda", "Casas"]
rows = [
  ["EUR", "2"],
  ["BRL", "2"],
  ["JPY", "0"],
  ["KWD", "3"],
]
```

## Moeda.java

```java
import java.math.*;
import java.util.Currency;
import static java.math.RoundingMode.UNNECESSARY;

public class Moeda {
    record Money(long centavos, Currency moeda) {
        static Money de(String valor, String cod) {
            var c = Currency.getInstance(cod);
            int casas = c.getDefaultFractionDigits();
            var v = new BigDecimal(valor)
                .setScale(casas, UNNECESSARY);
            var un = v.movePointRight(casas);
            return new Money(un.longValueExact(), c);
        }

        Money mais(Money o) {
            if (!moeda.equals(o.moeda))
                throw new IllegalArgumentException(
                    "moedas diferentes");
            long s = Math.addExact(centavos, o.centavos);
            return new Money(s, moeda);
        }

        public String toString() {
            int casas = moeda.getDefaultFractionDigits();
            return BigDecimal.valueOf(centavos, casas)
                + " " + moeda.getCurrencyCode();
        }
    }

    static void tenta(String rotulo, Runnable r) {
        try {
            r.run();
        } catch (RuntimeException e) {
            var msg = e.getMessage();
            System.out.println(rotulo + ": " + msg);
        }
    }

    public static void main(String[] args) {
        System.out.println(Money.de("1500", "JPY")
            + " · " + Money.de("12.345", "KWD"));
        tenta("10.005 EUR",
            () -> Money.de("10.005", "EUR"));
        tenta("EUR + BRL",
            () -> Money.de("10", "EUR")
                .mais(Money.de("10", "BRL")));
    }
}
```

```output
1500 JPY · 12.345 KWD
10.005 EUR: Rounding necessary
EUR + BRL: moedas diferentes
```

```notes
11 = "O UNNECESSARY recusa 10.005 em EUR: arredondar seria perder dinheiro em silêncio."
13 = "O longValueExact estoura em vez de truncar."
```

## incidente-iene.log

{{quiz:c4-incident-1}}

## bordas.md

```md
# Na borda, o double volta
- Na **API** (Application Programming Interface, Interface de Programação de Aplicações), o valor vai como inteiro na unidade menor mais a moeda: `{"amount": 1999, "currency": "BRL"}`.
- Número **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript) como `19.99` vira double no JavaScript e, sem configuração, também no Jackson.
- No banco, `NUMERIC` ou `BIGINT` de centavos, com a moeda numa coluna ao lado. No **JPA** (Jakarta Persistence API, API de Persistência Jakarta), `BigDecimal` com precision e scale explícitos.
```

```panel
kind = "table"
title = "Na borda"
header = ["Camada", "Faça", "Nunca"]
rows = [
  ["JSON", "`amount` inteiro + `currency`, ou string", "número 19.99"],
  ["Jackson", "`USE_BIG_DECIMAL_FOR_FLOATS`", "DTO com `double`"],
  ["Banco", "`NUMERIC(19,4)` ou `BIGINT` + moeda", "`FLOAT`"],
  ["JPA", "`@Column(precision = 19, scale = 4)` ou `@Embeddable Money`", "`Double` na entidade"],
]
```

# Valor tem moeda, e a borda devolve o Double {track=kotlin}

- Valor sem moeda é número solto: a data class Money recusa somar moedas diferentes.
- Cada moeda tem suas casas (EUR 2, JPY 0, KWD 3): uso defaultFractionDigits, nunca × 100 fixo.
- Na API o valor vai como inteiro na unidade menor mais a moeda, e no banco como NUMERIC ou BIGINT, nunca FLOAT.

## ideia.md

```md
# Valor tem moeda
- **Money** = valor em unidade menor + moeda, juntos numa data class.
- Cada moeda tem suas casas. Pergunte à moeda, nunca assuma 2.
- Com `operator fun plus`, o `a + b` confere as moedas: o Money recusa misturar.
- Casas demais também: 10,005 em EUR é recusado.
```

```panel
kind = "table"
title = "Casas por moeda"
header = ["Moeda", "Casas"]
rows = [
  ["EUR", "2"],
  ["BRL", "2"],
  ["JPY", "0"],
  ["KWD", "3"],
]
```

## moeda.kt

```kotlin
import java.math.BigDecimal
import java.math.RoundingMode.UNNECESSARY
import java.util.Currency

data class Money(val centavos: Long, val moeda: Currency) {
    operator fun plus(outro: Money): Money {
        require(moeda == outro.moeda) {
            "moedas diferentes"
        }
        val soma = Math.addExact(centavos, outro.centavos)
        return copy(centavos = soma)
    }

    override fun toString(): String {
        val casas = moeda.defaultFractionDigits
        return BigDecimal.valueOf(centavos, casas)
            .toString() + " " + moeda.currencyCode
    }

    companion object {
        fun de(valor: String, codigo: String): Money {
            val moeda = Currency.getInstance(codigo)
            val casas = moeda.defaultFractionDigits
            val unidades = valor.toBigDecimal()
                .setScale(casas, UNNECESSARY)
                .movePointRight(casas)
            return Money(unidades.longValueExact(), moeda)
        }
    }
}

fun tenta(rotulo: String, bloco: () -> Unit) {
    try {
        bloco()
    } catch (e: RuntimeException) {
        println("$rotulo: ${e.message}")
    }
}

fun main() {
    val iene = Money.de("1500", "JPY")
    val dinar = Money.de("12.345", "KWD")
    println("$iene · $dinar")
    tenta("10.005 EUR") { Money.de("10.005", "EUR") }
    tenta("EUR + BRL") {
        Money.de("10", "EUR") + Money.de("10", "BRL")
    }
}
```

```output
1500 JPY · 12.345 KWD
10.005 EUR: Rounding necessary
EUR + BRL: moedas diferentes
```

```notes
25 = "UNNECESSARY recusa 10.005 em EUR: arredondar seria perder dinheiro em silêncio."
27 = "O longValueExact estoura em vez de truncar."
```

## incidente-centavo.log

{{quiz:c4-incident-2}}

## bordas.md

```md
# Na borda, o Double volta
- Na **API** (Application Programming Interface, Interface de Programação de Aplicações), o valor vai como inteiro na unidade menor mais a moeda: `{"amount": 1999, "currency": "BRL"}`.
- Número **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript) como `19.99` vira double no JavaScript e, sem configuração, também no Jackson.
- Com **kotlinx.serialization**, declare a propriedade do DTO como `val amount: Long`. BigDecimal não tem serializer pronto: envie uma String ou escreva o seu.
- No banco, `NUMERIC` ou `BIGINT` de centavos, com a moeda numa coluna ao lado. No **Exposed**, `decimal("amount", 19, 4)`.
```

```panel
kind = "table"
title = "Na borda"
header = ["Camada", "Faça", "Nunca"]
rows = [
  ["JSON", "`amount` inteiro + `currency`, ou string", "número 19.99"],
  ["DTO", "`Long`, ou `String` convertida em `BigDecimal`", "propriedade `Double`"],
  ["Jackson", "`USE_BIG_DECIMAL_FOR_FLOATS`", "DTO com `Double`"],
  ["Banco", "`NUMERIC(19,4)` ou `BIGINT` + moeda", "`FLOAT`"],
  ["Exposed", "`decimal(\"amount\", 19, 4)`", "`double(\"amount\")`"],
]
```

# Valor tem moeda, e a borda devolve o float {track=python}

- Valor sem moeda é número solto: a dataclass Money recusa somar moedas diferentes.
- Cada moeda tem suas casas (EUR 2, JPY 0, KWD 3): guardo numa tabela, nunca × 100 fixo.
- Na API o valor vai como inteiro na unidade menor mais a moeda, e no banco como NUMERIC ou BIGINT, nunca FLOAT.

## ideia.md

```md
# Valor tem moeda
- **Money** = valor em unidade menor + moeda, juntos numa dataclass.
- Cada moeda tem suas casas. A biblioteca padrão não traz essa tabela: eu a guardo.
- Com `__add__`, o `a + b` confere as moedas: o Money recusa misturar.
- Casas demais também: 10,005 em EUR é recusado.
```

```panel
kind = "table"
title = "Casas por moeda"
header = ["Moeda", "Casas"]
rows = [
  ["EUR", "2"],
  ["BRL", "2"],
  ["JPY", "0"],
  ["KWD", "3"],
]
```

## moeda.py

```python
from dataclasses import dataclass
from decimal import Decimal

CASAS = {"EUR": 2, "BRL": 2, "JPY": 0, "KWD": 3}


@dataclass(frozen=True)
class Money:
    centavos: int
    moeda: str

    @classmethod
    def de(cls, valor, moeda):
        unidades = Decimal(valor).scaleb(CASAS[moeda])
        if unidades != unidades.to_integral_value():
            raise ValueError("casas demais")
        return cls(int(unidades), moeda)

    def __add__(self, outro):
        if self.moeda != outro.moeda:
            raise ValueError("moedas diferentes")
        soma = self.centavos + outro.centavos
        return Money(soma, self.moeda)

    def __str__(self):
        casas = CASAS[self.moeda]
        valor = Decimal(self.centavos).scaleb(-casas)
        return f"{valor} {self.moeda}"


def tenta(rotulo, acao):
    try:
        acao()
    except ValueError as erro:
        print(f"{rotulo}: {erro}")


print(Money.de("1500", "JPY"), "·",
      Money.de("12.345", "KWD"))
tenta("10.005 EUR",
      lambda: Money.de("10.005", "EUR"))
tenta("EUR + BRL",
      lambda: Money.de("10", "EUR")
      + Money.de("10", "BRL"))
```

```output
1500 JPY · 12.345 KWD
10.005 EUR: casas demais
EUR + BRL: moedas diferentes
```

```notes
14 = "`scaleb` anda a vírgula sem passar por float."
15 = "Sobrou fração de centavo: recusar é melhor que arredondar em silêncio."
```

## incidente-importacao.log

{{quiz:c4-incident-3}}

## bordas.md

```md
# Na borda, o float volta
- Na **API** (Application Programming Interface, Interface de Programação de Aplicações), o valor vai como inteiro na unidade menor mais a moeda: `{"amount": 1999, "currency": "BRL"}`.
- Número **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript) como `19.99` vira double no JavaScript e, sem configuração, float no `json` do Python.
- `json.loads(corpo, parse_float=Decimal)` entrega o número como Decimal. Para escrever, `json.dumps` não aceita Decimal: mande `str(valor)`.
- No banco, `NUMERIC` ou `BIGINT` de centavos, com a moeda numa coluna ao lado. No **SQLAlchemy**, `Numeric(19, 4)`.
```

```panel
kind = "table"
title = "Na borda"
header = ["Camada", "Faça", "Nunca"]
rows = [
  ["JSON", "`amount` inteiro + `currency`, ou string", "número 19.99"],
  ["DTO", "`int`, ou `Decimal` lido de string", "campo `float`"],
  ["`json`", "`parse_float=Decimal`", "`float` no meio do caminho"],
  ["Banco", "`NUMERIC(19,4)` ou `BIGINT` + moeda", "`FLOAT`"],
  ["SQLAlchemy", "`Numeric(19, 4)`", "`Float`"],
]
```

# Valor tem moeda, e a borda devolve o float64 {track=go}

- Valor sem moeda é número solto: o Somar de Money recusa moedas diferentes.
- Cada moeda tem suas casas (EUR 2, JPY 0, KWD 3): a biblioteca padrão do Go não tem tabela de moedas, então mantenho uma, nunca × 100 fixo.
- Na API o valor vai como inteiro na unidade menor mais a moeda, e no banco como NUMERIC ou BIGINT, nunca FLOAT.

## ideia.md

```md
# Valor tem moeda
- **Money** = valor em unidade menor + moeda, juntos numa struct.
- Cada moeda tem suas casas. Consulte pelo código da moeda, nunca assuma 2.
- Moedas diferentes não se somam: o Somar devolve um erro.
- Casas demais também: 10,005 em EUR é recusado.
```

## moeda.go

```go
package main

import (
	"errors"
	"fmt"
	"math/big"
)

var casas = map[string]int{
	"EUR": 2, "BRL": 2, "JPY": 0, "KWD": 3,
}

type Money struct {
	Unidades int64
	Moeda    string
}

func pow10(n int) int64 {
	unidade := int64(1)
	for range n {
		unidade *= 10
	}
	return unidade
}

func Ler(valor, codigo string) (Money, error) {
	n, ok := casas[codigo]
	if !ok {
		return Money{}, errors.New("moeda desconhecida")
	}
	v, ok := new(big.Rat).SetString(valor)
	if !ok {
		return Money{}, errors.New("não é um número")
	}
	v.Mul(v, big.NewRat(pow10(n), 1))
	if !v.IsInt() || !v.Num().IsInt64() {
		return Money{}, fmt.Errorf("mais de %d casas", n)
	}
	return Money{v.Num().Int64(), codigo}, nil
}

func (m Money) Somar(o Money) (Money, error) {
	if m.Moeda != o.Moeda {
		return Money{}, errors.New("moedas diferentes")
	}
	return Money{m.Unidades + o.Unidades, m.Moeda}, nil
}

func (m Money) String() string {
	n := casas[m.Moeda]
	quantia := big.NewRat(m.Unidades, pow10(n))
	return quantia.FloatString(n) + " " + m.Moeda
}

func main() {
	iene, _ := Ler("1500", "JPY")
	dinar, _ := Ler("12.345", "KWD")
	fmt.Println(iene, "·", dinar)
	if _, err := Ler("10.005", "EUR"); err != nil {
		fmt.Println("10.005 EUR:", err)
	}
	eur, _ := Ler("10", "EUR")
	brl, _ := Ler("10", "BRL")
	if _, err := eur.Somar(brl); err != nil {
		fmt.Println("EUR + BRL:", err)
	}
}
```

```output
1500 JPY · 12.345 KWD
10.005 EUR: mais de 2 casas
EUR + BRL: moedas diferentes
```

```notes
27 = "O ok pega um código que não está na tabela: sem ele, o mapa responderia com o valor zero."
36 = "O IsInt recusa 10.005 em EUR: arredondar seria perder dinheiro em silêncio."
```

## incidente-zerado.log

{{quiz:c4-incident-4}}

## bordas.md

```md
# Na borda, o float64 volta
- Na **API** (Application Programming Interface, Interface de Programação de Aplicações), o valor vai como inteiro na unidade menor mais a moeda: `{"amount": 1999, "currency": "BRL"}`.
- O **encoding/json** põe um número **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript) como `19.99` num float64 quando o destino é `any`. Um campo int64 o recusa com erro.
- Se um decimal precisa chegar inteiro, receba como string, ou chame `UseNumber` no decoder e leia um `json.Number`.
- No banco, `NUMERIC` ou `BIGINT` de centavos, com a moeda numa coluna ao lado. Com **pgx**, leia o BIGINT num int64.
```

# Valor tem moeda, e a borda devolve o number {track=js-ts}

- Valor sem moeda é número solto: a soma recusa moedas diferentes.
- Cada moeda tem suas casas (EUR 2, JPY 0, KWD 3): uso a tabela ISO 4217, nunca × 100 fixo.
- Na API o valor vai como inteiro na unidade menor mais a moeda, e no banco como NUMERIC ou BIGINT, nunca FLOAT.

## ideia.md

```md
# Valor tem moeda
- **Money** = valor em unidade menor, um `bigint`, mais a moeda, juntos num tipo.
- Cada moeda tem suas casas. Tire-as da tabela ISO 4217, nunca assuma 2.
- Moedas diferentes não se somam: a função de soma recusa.
- Casas demais também: 10,005 em EUR é recusado.
```

```panel
kind = "table"
title = "Casas por moeda"
header = ["Moeda", "Casas"]
rows = [
  ["EUR", "2"],
  ["BRL", "2"],
  ["JPY", "0"],
  ["KWD", "3"],
]
```

## moeda.ts

```typescript
type Money = { menor: bigint; moeda: string };

const CASAS: Record<string, number> =
  { EUR: 2, BRL: 2, JPY: 0, KWD: 3 };
function casas(cod: string) {
  const n = CASAS[cod];
  if (n === undefined) throw new Error(cod);
  return n;
}

function de(valor: string, cod: string): Money {
  const n = casas(cod);
  const [int = "", frac = ""] = valor.split(".");
  if (frac.length > n)
    throw new Error("casas demais para " + cod);
  const menor = BigInt(int + frac.padEnd(n, "0"));
  return { menor, moeda: cod };
}

function mais(a: Money, b: Money): Money {
  if (a.moeda !== b.moeda)
    throw new Error("moedas diferentes");
  return { ...a, menor: a.menor + b.menor };
}

function texto(m: Money) {
  const n = casas(m.moeda);
  const s = String(m.menor).padStart(n + 1, "0");
  const corte = s.length - n;
  const valor = n === 0 ? s
    : s.slice(0, corte) + "." + s.slice(corte);
  return valor + " " + m.moeda;
}

function tenta(rotulo: string, f: () => unknown) {
  try {
    f();
  } catch (e) {
    if (e instanceof Error)
      console.log(rotulo + ": " + e.message);
  }
}

console.log(texto(de("1500", "JPY"))
  + " · " + texto(de("12.345", "KWD")));
tenta("10.005 EUR", () => de("10.005", "EUR"));
tenta("EUR + BRL",
  () => mais(de("10", "EUR"), de("10", "BRL")));
```

```output
1500 JPY · 12.345 KWD
10.005 EUR: casas demais para EUR
EUR + BRL: moedas diferentes
```

```notes
4 = "Tabela ISO 4217 (ou a do provedor). O `Intl` só exibe: as casas dele não são a unidade menor."
15 = "Recusar é melhor que arredondar calado: 10.005 em EUR perderia dinheiro."
16 = "`BigInt` lê o texto dos dígitos: o valor nunca passa por `number`."
```

## incidente-exportacao.log

{{quiz:c4-incident-5}}

## bordas.md

```md
# Na borda, o number volta
- Na **API** (Application Programming Interface, Interface de Programação de Aplicações), o valor vai como inteiro na unidade menor mais a moeda: `{"amount": 1999, "currency": "BRL"}`.
- `JSON.parse` entrega número **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript) como `number`: `19.99` chega em binário.
- `JSON.stringify` recusa `bigint` com TypeError: mande o valor grande como string e leia com `BigInt`.
- No banco, `NUMERIC` ou `BIGINT` de centavos, com a moeda numa coluna ao lado.
```

```panel
kind = "table"
title = "Na borda"
header = ["Camada", "Faça", "Nunca"]
rows = [
  ["JSON", "`amount` inteiro + `currency`, ou string", "número 19.99"],
  ["DTO", "`bigint` lido de string ou de inteiro conferido", "campo `number` com fração"],
  ["Banco", "`NUMERIC(19,4)` ou `BIGINT` + moeda", "`FLOAT`"],
]
```

# Valor tem moeda, e a borda devolve o double {track=csharp}

- Valor sem moeda é número solto: a soma recusa moedas diferentes.
- Cada moeda tem suas casas (EUR 2, JPY 0, KWD 3): uso uma tabela por código ISO 4217, nunca × 100 fixo.
- Na API o valor vai como inteiro na unidade menor mais a moeda, e no banco como NUMERIC ou BIGINT, nunca uma coluna de ponto flutuante.

## ideia.md

```md
# Valor tem moeda
- Valor e **moeda** andam juntos num tipo só, como `record Dinheiro`.
- Somar euro com real é um erro, não uma conversão.
- O .NET não tem um tipo de moeda com as casas dela: mantenha uma tabela por código **ISO 4217**.
- Recuse entrada com mais casas do que a moeda tem: arredondar calado esconde um bug de quem enviou.
```

```notes
2 = "Um record compara por valor: dois valores só são iguais se o número e a moeda forem os mesmos."
```

```panel
kind = "table"
title = "Casas decimais por moeda"
header = ["Moeda", "Casas", "1 unidade na unidade menor"]
rows = [
  ["EUR", "2", "100"],
  ["BRL", "2", "100"],
  ["JPY", "0", "1"],
  ["KWD", "3", "1000"],
]
```

## Moeda.cs

```csharp
using System.Globalization;

CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo("en-US");

Console.WriteLine($"{Dinheiro.De("1500", "JPY")} · {Dinheiro.De("12.345", "KWD")}");
Tentar("10.005 EUR", () => Dinheiro.De("10.005", "EUR"));
Tentar("EUR + BRL", () => Dinheiro.De("10", "EUR") + Dinheiro.De("10", "BRL"));

static void Tentar(string rotulo, Func<Dinheiro> criar)
{
    try
    {
        criar();
    }
    catch (ArgumentException e)
    {
        Console.WriteLine($"{rotulo}: {e.Message}");
    }
}

record Dinheiro(long Centavos, string Moeda)
{
    static readonly Dictionary<string, int> Casas =
        new() { ["EUR"] = 2, ["BRL"] = 2, ["JPY"] = 0, ["KWD"] = 3 };

    static decimal Unidade(string codigo)
    {
        var unidade = 1m;
        for (var i = 0; i < Casas[codigo]; i++) unidade *= 10;
        return unidade;
    }

    public static Dinheiro De(string valor, string codigo)
    {
        var menor = decimal.Parse(valor, CultureInfo.InvariantCulture)
            * Unidade(codigo);
        if (menor != decimal.Truncate(menor))
            throw new ArgumentException("casas decimais demais");
        return new Dinheiro((long)menor, codigo);
    }

    public static Dinheiro operator +(Dinheiro a, Dinheiro b)
    {
        if (a.Moeda != b.Moeda)
            throw new ArgumentException("moedas diferentes");
        return new Dinheiro(checked(a.Centavos + b.Centavos), a.Moeda);
    }

    public override string ToString() =>
        (Centavos / Unidade(Moeda)).ToString($"F{Casas[Moeda]}",
            CultureInfo.InvariantCulture) + " " + Moeda;
}
```

```output
1500 JPY · 12.345 KWD
10.005 EUR: casas decimais demais
EUR + BRL: moedas diferentes
```

```notes
24 = "A tabela é a fonte das casas. Um código que não está nela lança erro, em vez de supor 2."
37 = "Uma terceira casa em EUR é recusada, não arredondada."
```

## incidente-dinar.log

{{quiz:c4-incident-6}}

## bordas.md

```md
# Na borda, o double volta
- Na **API** (Application Programming Interface), o valor vai como inteiro na unidade menor mais a moeda: `{"amount": 1999, "currency": "BRL"}`.
- Um número **JSON** (JavaScript Object Notation) vira `double` num cliente JavaScript: `19.99` chega em binário.
- Com o **System.Text.Json**, declare a propriedade como `decimal`, que é lida do texto do número. Nunca `double`.
- No banco, `NUMERIC(19,4)` ou um `BIGINT` de centavos, com a moeda numa coluna ao lado.
- No **EF Core** (Entity Framework Core), declare o tamanho da coluna: `HasPrecision(19, 4)`.
```

```panel
kind = "table"
title = "Na borda"
header = ["Camada", "Faça", "Nunca"]
rows = [
  ["JSON", "`amount` inteiro + `currency`", "o número 19.99"],
  ["DTO", "`long` de centavos, ou `decimal`", "uma propriedade `double`"],
  ["Banco", "`NUMERIC(19,4)` ou `BIGINT` + moeda", "`double precision` ou `real`"],
]
```


# Mais fundo: juros, planilha e câmbio

- Juros simples são uma conta e um setScale no fim. Nos compostos, o MathContext fixa a precisão do meio.
- Diferença contra a planilha: compare a regra antes do código e uma amostra antes do total.
- Câmbio é fato histórico: guardo taxa, fonte e momento, e nunca recalculo com a taxa de hoje.

## juros.md

```md
# Juros: uma conta, um arredondamento
- **Simples**: principal × taxa diária × dias, e um `setScale` no fim.
- **Compostos**: principal × (1 + taxa)^n. Arredondar a cada dia faz o erro render.
- `pow` sem limite cria casas sem fim. O **MathContext** fixa a precisão do meio: `DECIMAL128` dá 34 dígitos.
- **Precisão** é o total de dígitos. **Escala** são as casas depois da vírgula, e só entra no resultado.
- **Câmbio** é fato histórico: guarde origem, destino, taxa, fonte e hora.
```

```notes
2 = "A taxa entra como String ou vem do banco como NUMERIC, nunca por double."
6 = "O ledger lança as duas pernas, e a diferença vai para uma conta de ganho ou perda cambial."
```

## Juros.java

```java
import java.math.*;

public class Juros {
    public static void main(String[] args) {
        var principal = new BigDecimal("1234.56");
        var taxa = new BigDecimal("0.00033"); // ao dia
        int dias = 47;

        var simples = principal.multiply(taxa)
            .multiply(BigDecimal.valueOf(dias))
            .setScale(2, RoundingMode.HALF_EVEN);
        var fator = BigDecimal.ONE.add(taxa);
        var pot = fator.pow(dias, MathContext.DECIMAL128);
        var composto = principal.multiply(pot)
            .subtract(principal)
            .setScale(2, RoundingMode.HALF_EVEN);
        System.out.println("simples:  " + simples);
        System.out.println("composto: " + composto);
        System.out.println("escala sem MathContext: "
            + fator.pow(dias).scale());
    }
}
```

```output
simples:  19.15
composto: 19.29
escala sem MathContext: 235
```

```notes
11 = "O modo vem do contrato, não do engenheiro."
```

## incidente-planilha.txt

{{quiz:c5-incident-1}}

# Mais fundo: juros, planilha e câmbio {track=kotlin}

- Juros simples são uma conta e um setScale no fim. Nos compostos, o MathContext fixa a precisão do meio.
- Diferença contra a planilha: compare a regra antes do código e uma amostra antes do total.
- Câmbio é fato histórico: guardo taxa, fonte e momento, e nunca recalculo com a taxa de hoje.

## juros.md

```md
# Juros: uma conta, um arredondamento
- **Simples**: `principal * taxa * dias.toBigDecimal()`, e um `setScale` no fim.
- **Compostos**: principal × (1 + taxa)^n. Arredondar a cada dia faz o erro render.
- O `*` soma as escalas, e o `pow` sem limite cria casas sem fim. O **MathContext** fixa a precisão do meio: `DECIMAL128` dá 34 dígitos.
- **Precisão** é o total de dígitos. **Escala** são as casas depois da vírgula, e só entra no resultado.
- **Câmbio** é fato histórico: guarde origem, destino, taxa, fonte e hora.
```

```notes
2 = "A taxa entra como String ou do banco como NUMERIC, nunca passando por double."
6 = "O ledger lança as duas pontas, e a diferença vai para uma conta de ganho ou perda cambial."
```

## juros.kt

```kotlin
import java.math.BigDecimal
import java.math.MathContext.DECIMAL128
import java.math.RoundingMode.HALF_EVEN

fun main() {
    val principal = "1234.56".toBigDecimal()
    val taxa = "0.00033".toBigDecimal() // ao dia
    val dias = 47

    val simples = (principal * taxa * dias.toBigDecimal())
        .setScale(2, HALF_EVEN)
    val fator = BigDecimal.ONE + taxa
    val potencia = fator.pow(dias, DECIMAL128)
    val composto = (principal * potencia - principal)
        .setScale(2, HALF_EVEN)
    println("simples:  $simples")
    println("composto: $composto")
    println("escala sem MathContext: " +
        fator.pow(dias).scale())
}
```

```output
simples:  19.15
composto: 19.29
escala sem MathContext: 235
```

```notes
11 = "O modo vem do contrato, não do engenheiro."
```

## incidente-relatorio.txt

{{quiz:c5-incident-2}}

# Mais fundo: juros, planilha e câmbio {track=python}

- Juros simples são uma conta e um quantize no fim. Nos compostos, a precisão do contexto limita os dígitos do meio.
- Diferença contra a planilha: compare a regra antes do código e uma amostra antes do total.
- Câmbio é fato histórico: guardo taxa, fonte e momento, e nunca recalculo com a taxa de hoje.

## juros.md

```md
# Juros: uma conta, um arredondamento
- **Simples**: `principal * taxa * dias`, e um `quantize` no fim.
- **Compostos**: principal × (1 + taxa)^n. Arredondar a cada dia faz o erro render.
- O `*` soma as casas, até o limite do **contexto**: 28 dígitos por padrão. `localcontext(prec=34)` muda isso só dentro do bloco.
- **Precisão** é o total de dígitos. **Escala** são as casas depois da vírgula, e só entra no resultado.
- **Câmbio** é fato histórico: guarde origem, destino, taxa, fonte e hora.
```

```notes
2 = "A taxa entra como texto ou do banco como NUMERIC, nunca passando por float."
6 = "O ledger lança as duas pontas, e a diferença vai para uma conta de ganho ou perda cambial."
```

## juros.py

```python
from decimal import (
    ROUND_HALF_EVEN, Decimal, getcontext, localcontext)

CENTAVO = Decimal("0.01")
principal = Decimal("1234.56")
taxa = Decimal("0.00033")  # ao dia
dias = 47

simples = principal * taxa * dias
fator = (1 + taxa) ** dias
composto = principal * fator - principal
for nome, juros in [("simples: ", simples),
                    ("composto:", composto)]:
    final = juros.quantize(CENTAVO, ROUND_HALF_EVEN)
    print(nome, final)

print("precisão padrão:", getcontext().prec)
print("casas do fator:", -fator.as_tuple().exponent)
with localcontext(prec=1000):
    exato = (1 + taxa) ** dias
    print("casas sem cortar:", -exato.as_tuple().exponent)
```

```output
simples:  19.15
composto: 19.29
precisão padrão: 28
casas do fator: 27
casas sem cortar: 235
```

```notes
14 = "O modo vem do contrato, não do engenheiro."
19 = "Com precisão sobrando, a potência exata teria 235 casas."
```

## incidente-saldo.log

{{quiz:c5-incident-3}}

# Mais fundo: juros, planilha e câmbio {track=go}

- Juros simples são uma conta e um arredondamento no fim. Nos compostos, o big.Rat continua exato e os dígitos só crescem.
- Diferença contra a planilha: compare a regra antes do código e uma amostra antes do total.
- Câmbio é fato histórico: guardo taxa, fonte e momento, e nunca recalculo com a taxa de hoje.

## juros.md

```md
# Juros: uma conta, um arredondamento
- **Simples**: principal × taxa diária × dias, e um arredondamento no fim.
- **Compostos**: principal × (1 + taxa)^n. Arredondar a cada dia faz o erro render.
- Um big.Rat é exato: cada multiplicação alonga o numerador e o denominador. Não há limite de precisão para escolher, mas o tamanho e o custo crescem com os dias.
- **Escala** são as casas depois da vírgula, e só entra no resultado.
- **Câmbio** é fato histórico: guarde origem, destino, taxa, fonte e hora.
```

```notes
2 = "A taxa entra como string ou vem do banco como NUMERIC, nunca por float64."
6 = "O ledger lança as duas pernas, e a diferença vai para uma conta de ganho ou perda cambial."
```

## juros.go

```go
package main

import (
	"fmt"
	"math/big"
)

func centavos(v *big.Rat) string {
	x := new(big.Rat).Mul(v, big.NewRat(100, 1))
	q, _ := new(big.Int).Divide(
		x.Num(), x.Denom(), nil, big.Round)
	r := new(big.Rat).SetFrac(q, big.NewInt(100))
	return r.FloatString(2)
}

func main() {
	principal := big.NewRat(123456, 100)
	taxa := big.NewRat(33, 100_000) // ao dia
	dias := 47

	simples := new(big.Rat).Mul(principal, taxa)
	simples.Mul(simples, big.NewRat(int64(dias), 1))

	fator := new(big.Rat).Add(big.NewRat(1, 1), taxa)
	potencia := big.NewRat(1, 1)
	for range dias {
		potencia.Mul(potencia, fator)
	}
	composto := new(big.Rat).Mul(principal, potencia)
	composto.Sub(composto, principal)

	fmt.Println("simples: ", centavos(simples))
	fmt.Println("composto:", centavos(composto))
	fmt.Println("digitos no denominador:",
		len(potencia.Denom().String()))
}
```

```output
simples:  19.15
composto: 19.29
digitos no denominador: 236
```

```notes
10 = "O único arredondamento, no resultado. O modo vem do contrato, não do engenheiro."
```

## incidente-acumulo.txt

{{quiz:c5-incident-4}}

# Mais fundo: juros, planilha e câmbio {track=js-ts}

- Juros simples são uma conta e um arredondamento. Nos compostos, o bigint guarda a potência exata até o fim.
- Diferença contra a planilha: compare a regra antes do código e uma amostra antes do total.
- Câmbio é fato histórico: guardo taxa, fonte e momento, e nunca recalculo com a taxa de hoje.

## juros.md

```md
# Juros: uma conta, um arredondamento
- **Simples**: principal × taxa diária × dias, e um arredondamento no fim.
- **Compostos**: principal × (1 + taxa)^n. Arredondar a cada dia faz o erro render.
- Com `bigint`, o `**` é exato: o número e a escala crescem a cada dia, e com eles o custo.
- **Escala** são as casas depois da vírgula, e só entra no resultado.
- **Câmbio** é fato histórico: guarde origem, destino, taxa, fonte e hora.
```

```notes
2 = "A taxa entra como texto ou vem do banco como NUMERIC, nunca por `number`."
6 = "O ledger lança as duas pernas, e a diferença vai para uma conta de ganho ou perda cambial."
```

## juros.ts

```typescript
// metade para o par, só para valores positivos
function meioPar(n: bigint, d: bigint) {
  const q = n / d;
  const dobro = 2n * (n % d);
  const sobe = dobro > d
    || (dobro === d && q % 2n === 1n);
  return sobe ? q + 1n : q;
}

const principal = 123456n; // centavos
const taxa = 33n; // ao dia: 33 sobre a escala
const escala = 100_000n;
const dias = 47n;

const simples = meioPar(
  principal * taxa * dias, escala);
const fator = (escala + taxa) ** dias;
const base = escala ** dias;
const composto = meioPar(
  principal * (fator - base), base);

const texto = (c: bigint) =>
  `${c / 100n}.${String(c % 100n).padStart(2, "0")}`;
console.log("simples:  " + texto(simples));
console.log("composto: " + texto(composto));
console.log("dígitos do divisor: "
  + String(base).length);
```

```output
simples:  19.15
composto: 19.29
dígitos do divisor: 236
```

```notes
19 = "O modo vem do contrato, não do engenheiro."
```

## incidente-projecao.log

{{quiz:c5-incident-5}}

# Mais fundo: juros, planilha e câmbio {track=csharp}

- Juros simples são uma conta e um Math.Round. Nos compostos, multiplique em decimal, um dia de cada vez.
- Diferença contra a planilha: compare a regra antes do código e uma amostra antes do total.
- Câmbio é fato histórico: guardo taxa, fonte e momento, e nunca recalculo com a taxa de hoje.

## juros.md

```md
# Juros: uma conta, um arredondamento
- **Simples**: principal × taxa diária × dias, e um `Math.Round` no fim.
- **Compostos**: principal × (1 + taxa)^n. Arredondar a cada dia faz o erro render.
- `Math.Pow` recebe e devolve `double`: para dinheiro, multiplique o `decimal` num laço.
- Um `decimal` guarda de 28 a 29 dígitos significativos; casas além disso são arredondadas em silêncio.
- **Precisão** é o total de dígitos. **Escala** são as casas depois da vírgula.
- **Câmbio** é fato histórico: guarde origem, destino, taxa, fonte e hora.
```

```notes
2 = "A taxa entra como texto ou vem do banco como NUMERIC, nunca por `double`."
7 = "O ledger lança as duas pernas, e a diferença vai para uma conta de ganho ou perda cambial."
```

## Juros.cs

```csharp
using System.Globalization;

CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo("en-US");

var principal = 1234.56m;
var taxa = 0.00033m; // por dia
var dias = 47;

var simples = Math.Round(principal * taxa * dias, 2,
    MidpointRounding.ToEven);

var fator = 1m;
for (var dia = 0; dia < dias; dia++)
    fator *= 1 + taxa;
var composto = Math.Round(principal * fator - principal, 2,
    MidpointRounding.ToEven);

Console.WriteLine($"simples:  {simples}");
Console.WriteLine($"composto: {composto}");
Console.WriteLine($"escala do fator: {fator.Scale}");
```

```output
simples:  19.15
composto: 19.29
escala do fator: 28
```

```notes
14 = "Cada multiplicação soma casas até o tipo encher, e daí em diante ele arredonda."
```

## incidente-prazo.log

{{quiz:c5-incident-6}}
