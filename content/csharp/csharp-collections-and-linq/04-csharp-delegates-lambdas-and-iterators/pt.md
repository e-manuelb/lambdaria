+++
title = "Delegates, lambdas e iteradores"
npc = "Mestre Joaquim Gancho"
hello = [
  "Uma função também é um valor: dá para guardar, passar e juntar.",
  "Só não esqueça o que ela leva junto.",
]
after = "Bom. Saiba o que a lambda segura, solte os eventos que assinou e entregue itens só quando pedirem."

[techniques.csharp-closures-capture-variables]
name = "Closure segura a variável"
desc = "A lambda lê a variável na hora da chamada, não uma cópia do valor de quando foi criada."

[techniques.csharp-unsubscribe-what-you-subscribe]
name = "Cancele o que você assinou"
desc = "Quem publica segura o assinante. Tire com `-=` quando o assinante sair de cena."

[techniques.csharp-yield-to-produce-on-demand]
name = "`yield` para produzir sob demanda"
desc = "Um iterador entrega um item por vez, só quando pedem, e a limpeza roda quando o enumerador é descartado."
+++

# Delegates e lambdas

- Um delegate é um tipo para funções.
- `Func`, `Action` e `Predicate` cobrem o comum.
- Um método pelo nome também serve.

## ideia.md

```md
# Delegates e lambdas
- Um delegate guarda uma referência a código que pode ser chamado.
- `Func<A, R>` recebe `A` e devolve `R`; o último tipo é sempre o retorno. `Action<A>` não devolve nada. `Predicate<A>` devolve `bool`.
- Uma lambda `n => n * 2` cria um delegate. O nome de um método, sem parênteses, também.
- `+=` encadeia delegates. A chamada roda todos, mas uma cadeia com retorno entrega só o do último.
- Veja a documentação do .NET, \"Delegates\" e \"Lambda expressions\".
```

```notes
3 = "O último tipo de `Func` é o retorno."
```

## Funcoes.cs

```csharp
Func<int, int> dobro = n => n * 2;
Action<string> anota = texto => Console.WriteLine($"> {texto}");
Predicate<int> par = n => n % 2 == 0;
anota($"{dobro(21)} {par(3)}");
int[] lotes = [1, 4, 6];
Console.WriteLine(Array.FindAll(lotes, par).Length);
```

```output
> 42 False
2
```

```notes
6 = "O delegate é passado como argumento."
```

## Metodo.cs

```csharp
string[] palavras = ["a", "b"];
Func<string, string> maiuscula = Sobe;
Console.WriteLine(string.Join("", palavras.Select(maiuscula)));

static string Sobe(string s) => s.ToUpperInvariant();
```

```output
AB
```

```notes
2 = "Sem parênteses: guarda o método, não o chama."
```

## incidente-regras.log

{{quiz:c1-incident-1}}

# Closures

- A lambda enxerga as variáveis de fora.
- Ela segura a variável, não o valor.
- `for` e `foreach` se comportam diferente.

## ideia.md

```md
# Closures
- Uma lambda que usa variáveis de fora as captura: isso é uma closure.
- Ela lê a variável na hora em que roda. A variável vive enquanto o delegate viver.
- No `for`, há uma só variável para o laço todo, que termina no valor final.
- No `foreach`, cada volta tem a sua própria variável.
- Para guardar o valor de uma volta, copie para uma variável declarada dentro do laço.
- Compare com o mestre `rust-iterators-closures`: no Rust, a closure empresta ou move o que captura, e o compilador confere.
```

```notes
2 = "Capturar é guardar a variável."
```

## Contador.cs

```csharp
var proximo = CriarContador();
Console.WriteLine($"{proximo()} {proximo()} {proximo()}");

static Func<int> CriarContador()
{
    int total = 0;
    return () => ++total;
}
```

```output
1 2 3
```

```notes
6 = "A variável sobrevive ao fim do método."
```

## Lacos.cs

```csharp
var doFor = new List<Func<int>>();
for (int i = 0; i < 3; i++) doFor.Add(() => i);
var doForeach = new List<Func<int>>();
foreach (var i in new[] { 0, 1, 2 }) doForeach.Add(() => i);
Console.WriteLine(string.Join(" ", doFor.Select(f => f())));
Console.WriteLine(string.Join(" ", doForeach.Select(f => f())));
```

```output
3 3 3
0 1 2
```

```notes
2 = "Três lambdas, uma variável `i`."
```

## armadilha-fichas.cs

{{quiz:c2-trap-1}}

# Eventos

- Um evento é um delegate que só o dono dispara.
- Assine com `+=`, saia com `-=`.
- Quem publica segura o assinante.

## ideia.md

```md
# Eventos
- Com `event`, quem está de fora só pode assinar (`+=`) e cancelar (`-=`). Apenas a classe que declara dispara.
- O padrão é `event EventHandler<T>`, com o remetente e um dado.
- `Aberta?.Invoke(...)` não faz nada se ninguém assinou.
- Enquanto a assinatura existe, quem publica referencia o assinante, e o coletor não o libera.
- Para cancelar, use o mesmo método ou a mesma variável de delegate usada ao assinar.
- Veja a documentação do .NET, \"Events\".
```

```notes
5 = "Uma referência a mais prende o objeto."
```

## Porta.cs

```csharp
var porta = new Porta();
EventHandler<string> oi = (_, quem) => Console.WriteLine($"oi {quem}");
porta.Aberta += oi;
porta.Abrir("Ana");
porta.Aberta -= oi;
porta.Abrir("Rui");
Console.WriteLine("fim");

class Porta
{
    public event EventHandler<string>? Aberta;

    public void Abrir(string quem) => Aberta?.Invoke(this, quem);
}
```

```output
oi Ana
fim
```

```notes
5 = "Depois do `-=`, ninguém ouve."
13 = "Só a classe dispara o evento."
```

## incidente-painel.log

{{quiz:c3-incident-1}}

# Iteradores

- `yield return` entrega um item e pausa.
- Nada roda até alguém pedir.
- Um tipo seu pode entrar no `foreach`.

## ideia.md

```md
# Iteradores
- Um método com `yield return` é um iterador: ele pausa em cada item e continua dali no pedido seguinte.
- Chamar o método não roda o corpo. O corpo começa no primeiro pedido, e cada novo percurso recomeça.
- `yield break` encerra a sequência. Um iterador não usa `return valor`.
- Para um tipo próprio funcionar no `foreach`, implemente `IEnumerable<T>`, de preferência com `yield`.
- Veja a documentação do .NET, \"Iterators\" e \"yield statement\".
```

```notes
2 = "A pausa fica no `yield return`."
```

## Passos.cs

```csharp
foreach (var n in Contar())
{
    Console.WriteLine($"recebi {n}");
    if (n == 2) break;
}

static IEnumerable<int> Contar()
{
    for (int i = 1; ; i++)
    {
        Console.WriteLine($"criando {i}");
        yield return i;
    }
}
```

```output
criando 1
recebi 1
criando 2
recebi 2
```

```notes
9 = "Laço sem fim, mas só anda quando pedem."
```

## Arvore.cs

```csharp
var raiz = new No(2, new No(1), new No(3));
Console.WriteLine(string.Join(" ", raiz));

class No(int valor, No? esq = null, No? dir = null) : IEnumerable<int>
{
    public IEnumerator<int> GetEnumerator()
    {
        foreach (var v in esq ?? Enumerable.Empty<int>()) yield return v;
        yield return valor;
        foreach (var v in dir ?? Enumerable.Empty<int>()) yield return v;
    }

    System.Collections.IEnumerator System.Collections.IEnumerable.GetEnumerator() => GetEnumerator();
}
```

```output
1 2 3
```

```notes
9 = "Esquerda, o próprio valor, direita."
```

# Extra: o enumerador

- `foreach` descarta o enumerador.
- É aí que o `finally` roda.
- Função local ou lambda.

## ideia.md

```md
# Extra: o enumerador
- `foreach` chama `GetEnumerator`, depois `MoveNext`, e no fim `Dispose`, mesmo com `break` ou exceção.
- Num iterador, o `finally` roda quando a sequência termina ou quando o enumerador é descartado.
- Quem chama `GetEnumerator` à mão precisa descartar o enumerador.
- Uma função local tem nome, pode chamar a si mesma e usar `yield`; uma lambda não usa `yield`.
```

```notes
2 = "É o `Dispose` que aciona a limpeza."
```

## Limpeza.cs

```csharp
foreach (var linha in Linhas())
{
    Console.WriteLine(linha);
    break;
}
Console.WriteLine("depois");

static IEnumerable<string> Linhas()
{
    try
    {
        yield return "um";
        yield return "dois";
    }
    finally
    {
        Console.WriteLine("fechado");
    }
}
```

```output
um
fechado
depois
```

```notes
4 = "Sair no meio ainda descarta o enumerador."
```

## incidente-arquivos.log

{{quiz:c5-incident-1}}
