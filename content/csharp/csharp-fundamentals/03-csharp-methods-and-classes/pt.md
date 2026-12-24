+++
title = "Métodos, classes e propriedades"
npc = "Mestra Delfina Arruda"
hello = [
  "Sente-se. Um programa que faz tudo numa lista comprida logo esquece o que estava fazendo.",
  "Vamos dar um nome a cada tarefa e depois uma casa para os dados, com alguém na porta.",
]
after = "Muito bem. Dê nome aos argumentos parecidos, deixe os dados atrás de propriedades e entregue à classe o que ela precisa na criação."

[techniques.named-arguments-for-look-alike-parameters]
name = "Nomeie argumentos parecidos"
desc = "Quando dois parâmetros têm o mesmo tipo, o compilador aceita os dois trocados. Escreva `Metodo(largura: 3, altura: 4)` para a chamada dizer qual é qual."

[techniques.properties-not-getter-setter-methods]
name = "Propriedades, não métodos get e set"
desc = "Exponha dados como `{ get; set; }`. Uma verificação posterior vai dentro do `set`, com `field`, e nenhum chamador muda."

[techniques.primary-constructor-for-simple-dependencies]
name = "Construtor primário para o que a classe usa"
desc = "Escreva `class Nome(string valor)` quando a classe só precisa receber algo e usar. Trate o parâmetro como somente leitura: uma atribuição permanece na próxima chamada."
+++

# Métodos

- Um método dá nome a uma tarefa, recebe parâmetros e pode devolver um valor.
- Parâmetros podem ter um valor padrão.
- Argumentos podem ser passados pelo nome.

## ideia.md

```md
# Métodos
- `int Area(int largura, int altura)` diz o tipo devolvido, o nome e os parâmetros. `return` entrega o valor. `void` não devolve nada.
- `int copias = 1` é um parâmetro opcional: quem chama pode omitir. Os opcionais vêm depois dos obrigatórios.
- Um argumento nomeado, `altura: 4`, pode vir em qualquer ordem. Um argumento simples não pode vir depois de um nomeado fora do lugar.
- Dois parâmetros do mesmo tipo podem ser trocados sem nenhum erro. Nomear mostra a intenção.
- `params int[] pontos` aceita qualquer quantidade de valores. `int[]` é um array, uma fila de valores `int`. O C# 13 também aceita outras coleções.
- Um método escrito entre as instruções do nível superior funciona como qualquer outro e pode ficar abaixo das chamadas.
- Veja a documentação do .NET, "Methods (C# programming guide)".
```

```notes
2 = "O cabeçalho: tipo devolvido, nome, parâmetros."
5 = "O compilador confere tipos, não a intenção."
```

## Area.cs

```csharp
Console.WriteLine(Area(3, 4));
Console.WriteLine(Area(altura: 10, largura: 2));

int Area(int largura, int altura)
{
    return largura * altura;
}
```

```output
12
20
```

```notes
2 = "Argumentos nomeados, na outra ordem."
```

## Faixa.cs

```csharp
Anunciar("luzes");
Anunciar("luzes", 2);

void Anunciar(string palavra, int vezes = 1)
{
    for (int i = 0; i < vezes; i++)
    {
        Console.Write($"{palavra} ");
    }
    Console.WriteLine();
}
```

```output
luzes 
luzes luzes 
```

```notes
1 = "`vezes` usa o padrão, 1."
```

## Soma.cs

```csharp
Console.WriteLine(Somar(2, 3, 5));
Console.WriteLine(Somar());

int Somar(params int[] pontos)
{
    int total = 0;
    foreach (int ponto in pontos)
    {
        total += ponto;
    }
    return total;
}
```

```output
10
0
```

```notes
2 = "Sem valores, o array fica vazio."
```

## ArmadilhaCorreio.cs

{{quiz:c1-trap-1}}

# Valores out e funções pequenas

- `out` devolve mais um valor.
- Uma função local vive dentro de outro código.
- `=>` escreve um corpo curto.

## ideia.md

```md
# Valores out e funções pequenas
- Um parâmetro marcado com `out` é preenchido pelo método, que precisa atribuir a ele em todo caminho antes de retornar.
- O padrão Try devolve um `bool` e põe o resultado num parâmetro `out`. `int.TryParse` funciona assim.
- `out int metade` na chamada declara a variável ali mesmo. Ela continua utilizável depois, mesmo quando a resposta foi `false`.
- Uma função local é declarada dentro de um método ou entre as instruções do nível superior. Ela lê e altera as variáveis declaradas ao redor, e vê o valor delas no momento da chamada.
- `=> expressão` substitui um corpo que só devolve um valor.
- Veja a documentação do .NET, "out parameter modifier" e "Local functions".
```

```notes
2 = "O compilador acusa um caminho que esquece."
```

## Metade.cs

```csharp
if (TentarMetade(10, out int metade))
{
    Console.WriteLine($"a metade é {metade}");
}
Console.WriteLine(TentarMetade(7, out int outro));

bool TentarMetade(int numero, out int resultado)
{
    resultado = numero / 2;
    return numero % 2 == 0;
}
```

```output
a metade é 5
False
```

```notes
1 = "`metade` existe daqui em diante."
```

## Distancia.cs

```csharp
string unidade = "km";
Console.WriteLine(Descrever(12));
Console.WriteLine(Descrever(30));

string Descrever(int distancia) => $"faltam {distancia} {unidade}";
```

```output
faltam 12 km
faltam 30 km
```

```notes
5 = "Ela lê `unidade` do código ao redor."
```

## incidente-etiquetas.log

{{quiz:c2-incident-1}}

# Classes e propriedades

- Uma classe junta os dados com o código que trabalha neles.
- Uma propriedade é lida como variável e pode protegê-la.
- `field` é o armazenamento por trás da propriedade.

## ideia.md

```md
# Classes e propriedades
- `class Pacote` descreve um tipo de objeto, e `new Pacote()` cria um.
- Um campo é uma variável dentro do objeto. Membros são `private`, usáveis só dentro da classe, a menos que escritos como `public`.
- `public int Peso { get; set; }` é uma propriedade automática: o compilador cuida do armazenamento. `private set` deixa só a classe alterar.
- `init` no lugar de `set` permite um valor só durante a criação do objeto, como em `new Bicho { Nome = "Bo" }`.
- Quando a propriedade precisa de uma regra, escreva o acessor e use `field` (C# 14). Quem chama continua igual.
- `texto.Trim()` devolve o texto sem os espaços das pontas, e `texto.ToUpper()` em maiúsculas.
- Veja a documentação do .NET, "Properties" e "The field keyword".
```

```notes
6 = "O setter pode ajustar o valor antes de guardar."
```

## Hospede.cs

```csharp
Hospede primeira = new Hospede { Quarto = 12 };
primeira.Nome = "  Lia  ";
primeira.Visitar();
primeira.Visitar();
Console.WriteLine($"{primeira.Nome}|{primeira.Quarto}|{primeira.Visitas}");

class Hospede
{
    public int Quarto { get; init; }
    public int Visitas { get; private set; }
    public string Nome
    {
        get;
        set => field = value.Trim();
    } = "";

    public void Visitar()
    {
        Visitas++;
    }
}
```

```output
Lia|12|2
```

```notes
14 = "Os espaços nunca são guardados."
```

## incidente-progresso.log

{{quiz:c3-incident-1}}

# Construtores e static

- Um construtor prepara um objeto novo.
- Um construtor primário põe os parâmetros na linha da classe.
- `static` pertence à classe, não a um objeto.

## ideia.md

```md
# Construtores e static
- Um construtor tem o nome da classe e nenhum tipo de retorno. Ele roda quando se usa `new`.
- `class Cracha(string prefixo)` é um construtor primário (C# 12). Os parâmetros são visíveis no corpo inteiro da classe. Um método que usa um deles o guarda junto do objeto: é uma variável comum, não uma propriedade, e o código pode atribuir a ela.
- Um membro `static` existe uma vez para a classe e é compartilhado por todos os objetos. Ele é usado pelo nome da classe.
- Uma `static class` só tem membros estáticos e não pode ser criada com `new`.
- Um método estático não tem objeto, então não alcança sozinho os membros de instância.
- Veja a documentação do .NET, "Primary constructors" e "Static classes and static class members".
```

```notes
3 = "Curto, para quem só recebe e usa."
```

## Cracha.cs

```csharp
Porta porta = new Porta("norte");
Cracha cracha = new Cracha("visita");
Console.WriteLine(porta.Placa);
Console.WriteLine(cracha.Imprimir("Lia"));
Console.WriteLine(Regras.Limite);

class Porta
{
    public string Placa { get; }

    public Porta(string lado)
    {
        Placa = $"porta {lado}";
    }
}

class Cracha(string prefixo)
{
    public string Imprimir(string nome) => $"{prefixo}: {nome}";
}

static class Regras
{
    public static int Limite => 3;
}
```

```output
porta norte
visita: Lia
3
```

```notes
11 = "Um construtor: o mesmo nome da classe."
17 = "A linha da classe declara o parâmetro."
```

## incidente-envio.log

{{quiz:c4-incident-1}}

# Extra: por que propriedades

- Propriedades mantêm a chamada igual quando as regras chegam.
- Um inicializador de objeto preenche propriedades na criação.

## ideia.md

```md
# Por que propriedades
- Outras linguagens costumam escrever `GetNome()` e `SetNome()`. O C# oferece propriedades: quem chama escreve `usuario.Nome`, e uma regra pode aparecer depois dentro do acessor.
- Bibliotecas que leem um objeto, como serializadores, em geral procuram propriedades, não métodos nem campos.
- Em `new Caneca { Tamanho = 3 }` o construtor roda primeiro, e só depois as propriedades listadas são atribuídas.
- Uma propriedade escrita como `=> expressão` não guarda nada: é calculada de novo a cada leitura.
- Veja a documentação do .NET, "Object and collection initializers".
```

```notes
2 = "Quem chama não muda quando a regra muda."
```

## Caneca.cs

```csharp
Caneca caneca = new Caneca { Cor = "vermelha" };
Console.WriteLine(caneca.Rotulo);
caneca.Cor = "azul";
Console.WriteLine(caneca.Rotulo);

class Caneca
{
    public string Cor { get; set; } = "branca";
    public string Rotulo => $"caneca {Cor}";
}
```

```output
caneca vermelha
caneca azul
```

```notes
1 = "Um inicializador: não foi preciso escrever construtor."
9 = "Calculada a cada leitura."
```
