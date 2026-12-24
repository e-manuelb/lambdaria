+++
title = "Contratos, heranças e uniões"
npc = "Mestre Caio Lapidar"
hello = [
  "Muitos tipos, uma só pergunta: quem faz o quê? Há três jeitos de responder.",
  "O último é novo: uma lista fechada de casos, com o compilador contando um por um.",
]
after = "Bom. Selado por padrão, `override` em vez de esconder e uma união no lugar da etiqueta de tipo."

[techniques.sealed-by-default]
name = "sealed por padrão"
desc = "Marque as classes como `sealed` e abra só as feitas para herança. Ninguém passa a depender de um ponto que você não planejou."

[techniques.union-with-exhaustive-switch]
name = "União com switch completo"
desc = "Quando um valor é um de poucos casos, declare uma união e trate cada um sem `_`. Um caso novo vira aviso em cada `switch`."

[techniques.override-rather-than-hide]
name = "override em vez de esconder"
desc = "Para mudar o comportamento herdado, use `virtual` e `override`. `new` só esconde: a chamada pelo tipo base ignora o seu método."
+++

# Interfaces

- Uma interface é um contrato.
- Uma classe pode ter várias.
- Pode trazer um método padrão.

## ideia.md

```md
# Interfaces
- Uma interface lista o que um tipo sabe fazer, sem dizer como.
- Quem usa a interface não precisa saber o tipo concreto.
- Uma implementação explícita, `int IMedida.Valor()`, só é visível através da interface. Serve quando dois contratos têm o mesmo nome.
- Um método de interface pode ter corpo: é o padrão, usado por quem não escreve o seu.
- Esse padrão também só é visível pela interface.
- Por convenção o nome começa com `I`.
- Veja a documentação do .NET, "Interfaces".
```

```notes
2 = "O contrato separa o quê do como."
5 = "Acrescentar um método assim não quebra quem já implementa."
```

## Alarmes.cs

```csharp
IAlarme[] alarmes = [new Sino(), new Sirene()];
foreach (var alarme in alarmes)
{
    Console.WriteLine($"{alarme.Tocar()} {alarme.Volume()}");
}

interface IAlarme
{
    string Tocar();
    int Volume() => 5;
}

class Sino : IAlarme
{
    public string Tocar() => "blem";
}

class Sirene : IAlarme
{
    public string Tocar() => "uiiu";
    public int Volume() => 9;
}
```

```output
blem 5
uiiu 9
```

```notes
10 = "Método padrão."
21 = "A sirene troca o padrão."
```

## incidente-desconto.log

{{quiz:c1-incident-1}}

# Herança

- `virtual` abre, `override` troca.
- `new` apenas esconde.
- `sealed` fecha.

## ideia.md

```md

# Herança
- `class Gato : Animal` herda os membros de `Animal`. `abstract` marca uma classe que não se cria diretamente, ou um método sem corpo.
- Só um método `virtual` ou `abstract` pode ser trocado com `override`: a chamada segue o tipo real do objeto.
- `new` esconde o método da base: pela variável do tipo base, roda o da base.
- Esconder sem escrever `new` gera o aviso CS0108.
- `base.Metodo()` chama a versão herdada.
- `sealed` impede que outra classe herde. Sele por padrão e abra com intenção.
- Veja a documentação do .NET, "Inheritance".
```

```notes
3 = "A decisão acontece em tempo de execução."
4 = "A decisão usa o tipo da variável."
```

## Bichos.cs

```csharp
Animal bicho = new Gato();
Console.WriteLine($"{bicho.Falar()} {bicho.Andar()}");
Gato gato = (Gato)bicho;
Console.WriteLine(gato.Andar());

class Animal
{
    public virtual string Falar() => "...";
    public string Andar() => "anda";
}

sealed class Gato : Animal
{
    public override string Falar() => "miau, " + base.Falar();
    public new string Andar() => "pula";
}
```

```output
miau, ... anda
pula
```

```notes
2 = "`Falar` segue o objeto; `Andar` segue a variável."
15 = "`new` avisa que esconder foi de propósito."
```

## Silencio.cs

```csharp
Console.WriteLine(new Gato().Andar());

class Animal
{
    public string Andar() => "anda";
}

class Gato : Animal
{
    public string Andar() => "pula";
}
```

```output
Silencio.cs(10,19): warning CS0108: 'Gato.Andar()' hides inherited member 'Animal.Andar()'. Use the new keyword if hiding was intended.
```

```notes
10 = "Sem `new` nem `override`: o compilador desconfia."
```

## armadilha-tarifa.cs

{{quiz:c2-trap-1}}

# Padrões

- `is` testa e declara.
- O `switch` casa formas.
- Listas também casam.

## ideia.md

```md
# Padrões
- `objeto is Gato g` testa o tipo e já cria a variável.
- Um padrão de propriedade, `{ Idade: > 3 }`, olha dentro do objeto.
- Padrões relacionais usam `<` e `>`, e `and`, `or`, `not` combinam.
- Padrões de lista casam a forma de um vetor: `[var a, .., var z]`.
- O `switch` testa de cima para baixo.
- Veja a documentação do .NET, "Pattern matching overview".
```

```notes
2 = "Sem conversão escrita."
5 = "Os dois pontos aceitam qualquer quantidade."
```

## Entradas.cs

```csharp
object[] entradas = [7, "oi", new[] { 1, 2, 3 }, -4, 2.5];
foreach (var item in entradas)
{
    Console.WriteLine(item switch
    {
        int n and > 0 => "positivo",
        int => "outro inteiro",
        string { Length: < 3 } => "curto",
        int[] and [var a, .., var z] => $"{a} a {z}",
        _ => "?",
    });
}
```

```output
positivo
curto
1 a 3
outro inteiro
?
```

```notes
6 = "Tipo e condição juntos."
9 = "Primeiro e último do vetor."
```

# Uniões

- Uma união é uma lista fechada.
- O `switch` precisa cobrir tudo.
- `closed` fecha uma hierarquia.

## ideia.md

```md

# Uniões
- `union Entrega(Correio, Balcao, Moto);` é um valor que guarda exatamente um dos três tipos. É do C# 15.
- Cada caso converte sozinho para a união, e o `switch` olha o valor de dentro.
- Com todos os casos escritos, não precisa de `_`. Se faltar um, o compilador avisa com CS8509.
- Evite `_` aqui: ele esconde o caso novo.
- Uma base `closed record` faz o mesmo para herança: só os tipos declarados junto dela derivam, e o `switch` pode ser completo.
- Veja a documentação do .NET, "Union types" e "What's new in C# 15".
```

```notes
2 = "Três tipos sem base comum."
5 = "Um `_` aceitaria o caso novo sem reclamar."
```

## Entregas.cs

```csharp
Entrega[] fila = [new Correio(3), new Balcao()];
foreach (var entrega in fila)
{
    Console.WriteLine(entrega switch
    {
        Correio c => $"correio em {c.Dias} dias",
        Balcao => "retirar no balcao",
    });
}

record Correio(int Dias);
record Balcao;
union Entrega(Correio, Balcao);
```

```output
correio em 3 dias
retirar no balcao
```

```notes
13 = "A lista de casos é toda a união."
```

## Faltando.cs

```csharp
Entrega entrega = new Balcao();
Console.WriteLine(entrega switch
{
    Correio => "correio",
    Balcao => "balcao",
});

record Correio;
record Balcao;
record Moto;
union Entrega(Correio, Balcao, Moto);
```

```output
Faltando.cs(2,27): warning CS8509: The switch expression does not handle all possible values of its input type (it is not exhaustive). For example, the pattern 'Moto' is not covered.
```

```notes
11 = "`Moto` entrou na união e o `switch` não sabe."
```

## Fechado.cs

```csharp
Sinal sinal = new Verde();
Console.WriteLine(sinal switch
{
    Verde => "siga",
    Vermelho => "pare",
});

closed record Sinal;
sealed record Verde : Sinal;
sealed record Vermelho : Sinal;
```

```output
siga
```

```notes
8 = "Ninguém de fora pode criar outro sinal."
```

## incidente-cobranca.log

{{quiz:c4-incident-1}}

# Extra: estender e compor

- Membros de extensão somam métodos.
- Compor é ter um campo.
- Herdar é ser.

## ideia.md

```md

# Estender e compor
- Um bloco `extension(string texto)` numa classe estática acrescenta membros a um tipo que você não controla. É do C# 14.
- A chamada parece um método do próprio tipo.
- O membro não vê os campos privados do tipo.
- Composição: a classe guarda outra num campo e usa o que ela oferece. Costuma quebrar menos que uma árvore funda de heranças.
- Herde quando o novo tipo é mesmo um caso do antigo.
- Veja a documentação do .NET, "Extension members".
```

```notes
2 = "Sem herdar e sem alterar o tipo."
5 = "Trocar a peça não mexe na árvore."
```

## Extensao.cs

```csharp
Console.WriteLine("ana".Gritar());
Console.WriteLine("ana".Tamanho);

static class Textos
{
    extension(string texto)
    {
        public string Gritar() => texto.ToUpper() + "!";
        public int Tamanho => texto.Length;
    }
}
```

```output
ANA!
3
```

```notes
2 = "Também dá para estender com propriedades."
```

## Composicao.cs

```csharp
var relatorio = new Relatorio(new Cabecalho("Vendas"));
Console.WriteLine(relatorio.Texto(3));

sealed class Cabecalho(string titulo)
{
    public string Linha => $"== {titulo} ==";
}

sealed class Relatorio(Cabecalho cabecalho)
{
    public string Texto(int total) => $"{cabecalho.Linha} total {total}";
}
```

```output
== Vendas == total 3
```

```notes
9 = "Tem um cabeçalho, não é um cabeçalho."
```

## incidente-relatorio.log

{{quiz:c5-incident-1}}
