+++
title = "O que é copiado e o que é compartilhado"
npc = "Mestra Dalva Quartzo"
hello = [
  "Duas variáveis. Uma mudança. Quem sente? Se você não sabe responder, o programa responde por você.",
  "Vamos olhar o que viaja inteiro e o que viaja só como um endereço.",
]
after = "Bom. Struct pequena e imutável, `ref` só quando a mudança precisa voltar, e nada de caixas em laços quentes."

[techniques.small-immutable-struct]
name = "Struct só para valor pequeno e imutável"
desc = "Use `readonly struct` para um valor pequeno que nunca muda, como um ponto ou um preço. O resto costuma ser `class`."

[techniques.ref-only-to-change-the-caller]
name = "ref só para mudar quem chamou"
desc = "Passe por `ref` quando o método precisa trocar a variável de quem chamou. Em qualquer outro caso, devolva um valor."

[techniques.avoid-boxing-in-hot-paths]
name = "Sem boxing em caminho quente"
desc = "Guardar uma struct em `object` ou interface cria uma caixa com uma cópia. Em laços muito executados, use genéricos."
+++

# Cópia ou a mesma coisa

- Uma `struct` é copiada na atribuição.
- Uma `class` é compartilhada.
- Vale também para argumentos.

## ideia.md

```md

# Cópia ou a mesma coisa
- Uma variável de `struct` guarda o próprio valor. `b = a` copia todos os campos.
- Uma variável de `class` guarda uma referência. `b = a` faz as duas apontarem para o mesmo objeto.
- Passar um argumento é como atribuir: o método recebe a cópia do valor ou a cópia da referência.
- `int`, `bool`, `double` e `decimal` são structs.
- Compare com Rust, que distingue mover, copiar e emprestar (mestres `rust-ownership-moves` e `rust-borrowing`).
- Veja a documentação do .NET, "Value types" e "Reference types".
```

```notes
3 = "A cópia vive separada: mudar uma não muda a outra."
4 = "Há um só objeto, com duas variáveis olhando para ele."
```

## Copias.cs

```csharp
var casa = new Ponto { X = 1 };
var copia = casa;
copia.X = 9;
Console.WriteLine($"{casa.X} {copia.X}");

var conta = new Conta { Saldo = 1 };
var mesma = conta;
mesma.Saldo = 9;
Console.WriteLine($"{conta.Saldo} {mesma.Saldo}");

struct Ponto
{
    public int X;
}

class Conta
{
    public int Saldo;
}
```

```output
1 9
9 9
```

```notes
2 = "Cópia de todos os campos."
7 = "Cópia só da referência."
```

## Chamadas.cs

```csharp
var termometro = new Leitura { Graus = 20 };
var sensor = new Aparelho { Graus = 20 };
Aquecer(termometro, sensor);
Console.WriteLine($"{termometro.Graus} {sensor.Graus}");

static void Aquecer(Leitura leitura, Aparelho aparelho)
{
    leitura.Graus += 5;
    aparelho.Graus += 5;
}

struct Leitura
{
    public int Graus;
}

class Aparelho
{
    public int Graus;
}
```

```output
20 25
```

```notes
8 = "Muda a cópia que o método recebeu."
9 = "Muda o objeto que os dois enxergam."
```

# ref, in e out

- `ref` entrega a própria variável.
- `in` entrega só para leitura.
- `out` exige que o método preencha.

## ideia.md

```md

# ref, in e out
- `ref` faz o parâmetro ser um outro nome da variável de quem chamou. A palavra aparece na declaração e na chamada.
- `in` passa por referência sem deixar o método atribuir. Evita copiar uma struct grande.
- `out` é para o método devolver um valor a mais: ele é obrigado a atribuir antes de sair.
- Um `ref` local, `ref int x = ref v[0];`, é um apelido para uma posição que já existe.
- Sem `ref`, o método até pode trocar o seu parâmetro, mas quem chamou não vê a troca.
- Veja a documentação do .NET, "Method parameters".
```

```notes
2 = "Quem lê a chamada vê que a variável pode mudar."
6 = "O parâmetro é uma variável nova, com o mesmo conteúdo."
```

## Referencias.cs

```csharp
int vidas = 3;
SemRef(vidas);
ComRef(ref vidas);
Dividir(17, 5, out int sobra);
Console.WriteLine($"{vidas} {sobra}");

static void SemRef(int n) => n = 100;
static void ComRef(ref int n) => n++;
static void Dividir(int a, int b, out int resto) => resto = a % b;
```

```output
4 2
```

```notes
7 = "Só o parâmetro local recebe 100."
8 = "Aqui é a própria variável de quem chamou."
```

## Apelido.cs

```csharp
int[] notas = [7, 8, 9];
ref int primeira = ref notas[0];
primeira = 10;
int solta = notas[1];
solta = 0;
Console.WriteLine($"{notas[0]} {notas[1]}");
```

```output
10 8
```

```notes
2 = "Apelido da posição 0 do vetor."
4 = "Cópia do valor da posição 1."
```

## incidente-tentativas.log

{{quiz:c2-incident-1}}

# Boxing

- Struct em `object` vira uma cópia na caixa.
- A caixa é um objeto na memória.
- Genéricos evitam a caixa.

## ideia.md

```md

# Boxing
- Boxing é guardar uma struct onde se espera um `object` ou uma interface. O runtime cria um objeto novo e copia o valor para dentro.
- Mudar a variável original não mexe na caixa, e mudar a caixa não mexe na original.
- Unboxing, `(int)caixa`, copia o valor de volta. O tipo precisa ser o mesmo que entrou, senão vem `InvalidCastException`.
- Cada caixa custa memória e trabalho para o coletor de lixo. Num laço executado milhões de vezes isso pesa.
- `List<int>` guarda os números direto, sem caixa. Uma lista de `object` cria uma caixa para cada um.
- Cada boxing cria o seu objeto: `==` entre duas variáveis `object` compara as caixas, e `Equals` compara os valores de dentro.
- Veja a documentação do .NET, "Boxing and Unboxing".
```

```notes
2 = "A conversão é automática: nada no código avisa."
5 = "O genérico sabe o tipo exato dos itens."
```

## Caixa.cs

```csharp
int pontos = 5;
object caixa = pontos;
pontos = 8;
Console.WriteLine($"{pontos} {caixa}");
int volta = (int)caixa;
Console.WriteLine(volta);
try
{
    long grande = (long)caixa;
    Console.WriteLine(grande);
}
catch (InvalidCastException)
{
    Console.WriteLine("tipo errado");
}
```

```output
8 5
5
tipo errado
```

```notes
2 = "Aqui nasce a caixa, com uma cópia de 5."
9 = "A caixa tem um `int`: tirar direto como `long` falha."
```

## ContadorEmInterface.cs

```csharp
var contador = new Contador();
IContavel caixa = contador;
caixa.Somar();
caixa.Somar();
Console.WriteLine($"{contador.Total} {caixa.Total}");

interface IContavel
{
    int Total { get; }
    void Somar();
}

struct Contador : IContavel
{
    public int Total { get; private set; }
    public void Somar() => Total++;
}
```

```output
0 2
```

```notes
2 = "A interface recebe uma cópia dentro de uma caixa."
3 = "Os métodos mudam a caixa, não a variável."
```

## incidente-medidor.log

{{quiz:c3-incident-1}}

# string e a escolha

- `string` é referência e não muda.
- `==` compara o texto.
- Struct: pequena e imutável.

## ideia.md

```md

# string e a escolha
- `string` é uma classe, mas imutável: nenhum método altera o texto, todos devolvem outro.
- `==` entre textos compara os caracteres, não os endereços.
- Escolha `struct` quando o valor é pequeno, é uma coisa só (como um ponto) e não muda depois de criado. `readonly struct` faz o compilador garantir isso.
- Escolha `class` quando o objeto tem identidade, muda ao longo da vida ou é grande.
- Para "mudar" uma struct imutável, crie outra.
- Um método como `Replace` ou `ToUpper` devolve um texto novo, e o antigo continua.
- Veja a documentação do .NET, "Choosing between class and struct".
```

```notes
2 = "Por isso é seguro compartilhar um texto."
6 = "O valor antigo continua como estava."
```

## Textos.cs

```csharp
string nome = "ana";
string outro = nome;
outro = outro.ToUpper();
Console.WriteLine($"{nome} {outro}");
string montado = new string(['a', 'n', 'a']);
Console.WriteLine(nome == montado);
```

```output
ana ANA
True
```

```notes
3 = "Cria um texto novo; `nome` segue igual."
6 = "Objetos diferentes, mesmo texto."
```

## Preco.cs

```csharp
var cheio = new Preco(80);
var promocao = cheio.Com(desconto: 15);
Console.WriteLine($"{cheio.Valor} {promocao.Valor}");

readonly struct Preco(int valor)
{
    public int Valor => valor;
    public Preco Com(int desconto) => new(valor - desconto);
}
```

```output
80 65
```

```notes
5 = "`readonly`: nenhum membro pode alterar o estado."
8 = "Em vez de mudar, devolve outro `Preco`."
```

## armadilha-lista.cs

{{quiz:c4-trap-1}}

## incidente-fila.log

{{quiz:c4-incident-1}}

# Extra: pilha, heap e ref struct

- Onde o valor mora depende de onde ele está.
- Objetos de classe ficam no heap.
- `ref struct` não sai da pilha.

## ideia.md

```md

# Pilha, heap e ref struct
- A pilha guarda as variáveis locais de cada chamada e é liberada quando o método volta. O heap guarda objetos e o coletor de lixo os recolhe depois.
- Uma struct não mora sempre na pilha: campo de uma classe ou item de vetor fica junto do objeto, no heap.
- `ref struct` é uma struct que só pode viver na pilha. O exemplo mais comum é `Span<T>`, uma janela para um trecho de memória.
- Por isso ela não pode ser campo de uma classe nem ir para uma caixa de `object`.
- A ilha de runtime volta a esse assunto.
- `ToArray()` num span copia os itens para um vetor novo, ao contrário do próprio span.
- Veja a documentação do .NET, "ref struct types".
```

```notes
3 = "O lugar segue o dono do valor."
4 = "O `Span<T>` não copia o trecho: olha para ele."
```

## Janela.cs

```csharp
int[] dias = [1, 2, 3, 4, 5];
Span<int> meio = dias.AsSpan(1, 3);
meio[0] = 40;
Console.WriteLine($"{dias[1]} {meio.Length}");
```

```output
40 3
```

```notes
2 = "Três posições do mesmo vetor, a partir da segunda."
3 = "Escreve no vetor original."
```
