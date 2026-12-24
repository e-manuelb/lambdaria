+++
title = "Valores, limites e escolhas"
npc = "Mestre Anselmo Vitral"
hello = [
  "Todo valor tem um tipo, e todo tipo tem um limite. Conheça o seu.",
  "Vamos passar do limite de propósito e depois fazer o programa avisar em vez de mentir.",
]
after = "Bom. Proteja as contas que importam, guarde dinheiro em decimal e nunca confie em texto vindo de fora."

[techniques.checked-where-wrapping-is-a-bug]
name = "Confira onde dar a volta seria um bug"
desc = "A aritmética inteira dá a volta sem avisar. Ponha `checked(...)` nas contas que não podem dar a volta, para o estouro lançar erro."

[techniques.csharp-money-in-decimal]
name = "Dinheiro em decimal"
desc = "`double` conta na base dois, então 0.1 não é exato. Use `decimal`, escrito com `m`, para dinheiro, e `double` para medidas."

[techniques.tryparse-for-outside-input]
name = "TryParse para texto de fora"
desc = "Texto digitado por pessoas ou enviado por outro programa pode estar errado. `int.TryParse` responde `false` em vez de lançar erro; teste a resposta antes de usar o número."

[techniques.switch-expression-covers-every-case]
name = "Faça o switch cobrir todos os casos"
desc = "A expressão switch testa os braços de cima para baixo e devolve um valor. Acrescente um braço `_` para o resto e leia o aviso CS8509 como um caso esquecido."
+++

# Tipos e variáveis

- Cada variável tem um tipo, fixo na declaração.
- `var` tira o tipo do valor.
- A divisão de inteiros guarda só a parte inteira.

## ideia.md

```md
# Tipos e variáveis
- `int` e `long` guardam inteiros, `byte` vai de 0 a 255, `double` tem casas decimais, `bool` é verdadeiro ou falso, `char` é um caractere.
- `var x = 5;` tira o tipo do valor. A variável continua `int` para sempre.
- `const int Lugares = 40;` é fixado na compilação e nunca pode ser atribuído de novo.
- `/` entre dois inteiros guarda a parte inteira, e `%` dá o resto.
- `int.MaxValue` é o maior `int`.
- `string` guarda texto e `decimal` valores exatos. Escreva o tipo no lugar de `var` quando o valor não o mostrar.
- Veja a documentação do .NET, "Integral numeric types" e "Floating-point numeric types".
```

```notes
3 = "`var` não é um tipo próprio: o compilador escolhe um."
5 = "A fração é cortada, não arredondada."
```

## Tipos.cs

```csharp
byte nivel = 200;
long populacao = 8_000_000_000;
bool aberto = true;
char nota = 'B';
var nome = "Ines";
Console.WriteLine($"{nivel} {populacao} {aberto} {nota} {nome}");
Console.WriteLine(int.MaxValue);
```

```output
200 8000000000 True B Ines
2147483647
```

```notes
2 = "Os sublinhados só ajudam quem lê."
4 = "Um `char` usa aspas simples."
5 = "`var` faz disto um `string`."
```

## Dividir.cs

```csharp
const int Caixa = 6;
var ovos = 20;
Console.WriteLine(ovos / Caixa);
Console.WriteLine(ovos % Caixa);
```

```output
3
2
```

```notes
3 = "Três caixas cheias."
4 = "Sobram dois ovos."
```

# Além do limite

- A aritmética inteira dá a volta por padrão, sem erro.
- `checked` transforma o estouro em exceção.
- Estouro entre constantes não compila.

## ideia.md

```md
# Além do limite
- Somar além do limite de um `int` dá a volta para os valores mais baixos, em silêncio.
- `checked(...)` ou um bloco `checked { ... }` lança `OverflowException` no lugar disso. Só as contas escritas ali dentro são conferidas.
- `+=` em um `byte` converte a soma de volta para `byte`, então também dá a volta.
- O compilador calcula sozinho as expressões constantes, e um estouro ali é erro, CS0220.
- O programa pode capturar a exceção com `try` e `catch`. A ilha 4 trata de exceções.
- Veja a documentação do .NET, "The checked and unchecked statements".
```

```notes
2 = "Sem erro, sem aviso: só um número errado."
5 = "A compilação para, muito antes de alguém rodar o programa."
```

## Transbordo.cs

```csharp
int pontos = int.MaxValue;
pontos = pontos + 1;
Console.WriteLine(pontos);
```

```output
-2147483648
```

```notes
2 = "Um a mais que o máximo dá a volta para o mínimo."
```

## Conferido.cs

```csharp
int pontos = int.MaxValue;
try
{
    pontos = checked(pontos + 1);
}
catch (OverflowException)
{
    Console.WriteLine("grande demais");
}
Console.WriteLine(pontos);
```

```output
grande demais
2147483647
```

```notes
4 = "A soma lança o erro, então `pontos` nunca é atribuído."
6 = "`catch` só roda quando essa exceção acontece."
```

## incidente-estoque.log

{{quiz:c2-incident-1}}

# Dinheiro e texto de fora

- `double` é para medidas e `decimal` para dinheiro.
- Tipos menores se ampliam sozinhos; estreitar pede um cast.
- `TryParse` responde `false` para texto ruim.

## ideia.md

```md
# Dinheiro e texto de fora
- `double` conta na base dois, então `0.1 + 0.2` não é exatamente `0.3`. `decimal`, com o sufixo `m`, conta na base dez.
- Um `int` vira `long` ou `double` sozinho. O caminho inverso pede um cast, `(int)x`, que descarta a fração.
- Um cast para um tipo inteiro menor também pode perder o próprio valor.
- `int.Parse(texto)` lança erro para texto ruim. `int.TryParse(texto, out int n)` devolve `false` e põe 0 em `n`.
- `out` marca uma variável que a chamada preenche.
- Veja a documentação do .NET, "Built-in numeric conversions".
```

```notes
2 = "A diferença é mínima e aparece em comparações e totais."
5 = "Leia o `bool` antes de confiar no número."
```

## Dinheiro.cs

```csharp
double a = 0.1 + 0.2;
decimal b = 0.1m + 0.2m;
Console.WriteLine(a == 0.3);
Console.WriteLine(b == 0.3m);
```

```output
False
True
```

```notes
3 = "A soma binária fica um fio acima de 0.3."
4 = "Na base dez a soma é exata."
```

## Converter.cs

```csharp
double peso = 9.8;
int inteiro = (int)peso;
long largo = inteiro;
Console.WriteLine($"{inteiro} {largo}");
bool ok = int.TryParse("42", out int quantos);
Console.WriteLine($"{ok} {quantos}");
bool ruim = int.TryParse("x", out int outro);
Console.WriteLine($"{ruim} {outro}");
```

```output
9 9
True 42
False 0
```

```notes
2 = "O cast corta a fração: não arredonda."
3 = "Ampliar não pede cast."
```

## ArmadilhaBlocos.cs

{{quiz:c3-trap-1}}

## incidente-nota.log

{{quiz:c3-incident-1}}

# Escolher e repetir

- `if`, `for`, `foreach` e `while` conduzem o programa.
- A expressão switch devolve um valor.
- Um rótulo deixa `break` e `continue` alcançarem um laço externo.

## ideia.md

```md
# Escolher e repetir
- `for` conta, `foreach` percorre cada item, `while` repete enquanto o teste é verdadeiro.
- `pontos switch { > 9 => "a", _ => "b" }` devolve um valor. Os braços são testados de cima para baixo, e `_` pega o resto.
- Um braço que nunca pode ser alcançado é erro de compilação, CS8510.
- A expressão switch que deixa um valor de fora gera o aviso CS8509 e lança erro se o valor chegar.
- `switch` também existe como instrução, com `case` e `break`.
- `break` sai do laço mais próximo e `continue` vai para a próxima volta. No C# 15, `break linhas;` e `continue linhas;` agem sobre o laço rotulado `linhas:`.
- Veja a documentação do .NET, "switch expression" e "What's new in C# 15".
- Veja no Lambdaria: nenhum código C#. Compare `crates/shared/src/path.rs`, onde o Rust confere cada passo no mapa.
```

```notes
3 = "A ordem importa: o primeiro braço que casa vence."
7 = "Antes do C# 15, usava-se uma variável de controle ou um `goto` para isso."
```

## Lacos.cs

```csharp
foreach (char letra in "ab")
{
    Console.Write(letra);
}
for (int i = 0; i < 3; i++)
{
    Console.Write(i);
}
int resta = 2;
while (resta > 0)
{
    Console.Write("!");
    resta--;
}
Console.WriteLine();
```

```output
ab012!!
```

```notes
1 = "Um `string` pode ser percorrido um `char` por vez."
13 = "Sem isto o laço nunca acabaria."
```

## Nivel.cs

```csharp
int pontos = 7;
string nivel = pontos switch
{
    > 9 => "ouro",
    > 5 => "prata",
    _ => "bronze",
};
Console.WriteLine(nivel);
```

```output
prata
```

```notes
5 = "O primeiro teste verdadeiro dá o valor."
6 = "O braço que pega o resto."
```

## Rotulos.cs

```csharp
linhas: for (int linha = 0; linha < 3; linha++)
{
    foreach (char lugar in "AB")
    {
        if (linha == 1)
        {
            continue linhas;
        }
        Console.WriteLine($"{linha}{lugar}");
    }
}
```

```output
0A
0B
2A
2B
```

```notes
1 = "O rótulo dá nome ao laço externo."
7 = "Isto passa para a próxima linha, não para o próximo lugar."
```

## incidente-status.log

{{quiz:c4-incident-1}}

# Extra: maior e mais rígido

- `BigInteger` cresce até onde a memória deixar.
- Uma configuração pode conferir toda a aritmética inteira.
- `unchecked` deixa uma expressão dar a volta.

## ideia.md

```md
# Maior e mais rígido
- `BigInteger`, de `System.Numerics`, guarda inteiros de qualquer tamanho, e custa mais tempo e memória.
- `#:property CheckForOverflowUnderflow=true` no topo de um programa de um arquivo confere toda a aritmética inteira. Um projeto define isso no `.csproj`.
- Com a conferência ligada, `unchecked(...)` ainda deixa uma expressão dar a volta.
- Veja a documentação do .NET, "System.Numerics.BigInteger".
```

```notes
2 = "Use quando nenhum tamanho fixo basta."
3 = "Uma linha que começa com `#:` configura um programa de um arquivo."
```

## Grande.cs

```csharp
using System.Numerics;

BigInteger enorme = long.MaxValue;
enorme = enorme * 10;
Console.WriteLine(enorme);
```

```output
92233720368547758070
```

```notes
3 = "Começa no maior `long`."
4 = "Dez vezes mais, e ainda cabe."
```

## Ligado.cs

```csharp
int maximo = int.MaxValue;
checked
{
    Console.WriteLine(unchecked(maximo + 1));
}
```

```output
-2147483648
```

```notes
2 = "A aritmética escrita neste bloco é conferida."
4 = "A soma pode dar a volta, então o menor valor é impresso."
```

## projeto.xml

```xml
<PropertyGroup>
  <CheckForOverflowUnderflow>true</CheckForOverflowUnderflow>
</PropertyGroup>
```

```notes
2 = "A mesma configuração, dentro de um arquivo `.csproj`."
```
