+++
title = "O garbage collector"
npc = "Mestra Graça Vassoura"
hello = [
  "Varro o galpão todo dia, mas só o que ninguém segura na mão.",
  "O que você deixa amarrado num canto, eu não posso levar.",
]
after = "Muito bem. Dê um limite ao heap, escolha o modo de coleta e solte o que já não usa."

[techniques.csharp-set-a-gc-heap-limit]
name = "Dar um limite ao heap do GC"
desc = "Diga ao GC quanta memória o heap pode usar, para sobrar espaço para o resto do que roda no mesmo limite."

[techniques.csharp-server-gc-for-throughput]
name = "Server GC para serviços de vazão"
desc = "Em um serviço que processa muito em paralelo, ligue o server GC, que coleta com várias threads e vários heaps."

[techniques.csharp-release-what-caches-and-events-hold]
name = "Soltar o que caches e eventos seguram"
desc = "Cancele a inscrição em eventos, limite os caches e use referências fracas quando o dado não deve manter o objeto vivo."
+++

# Gerações

- Objetos novos são a geração 0.
- Quem sobrevive é promovido.
- Coletar pouco é barato.

## ideia.md

```md
# Gerações
- O **GC** libera sozinho os objetos que o programa não alcança mais a partir das raízes (variáveis, campos estáticos, pilhas).
- Um objeto novo começa na **geração 0**. Se sobrevive a uma coleta, passa para a 1, e depois para a 2, a mais velha (`GC.MaxGeneration`).
- A coleta da geração 0 olha pouca coisa e é barata. A da geração 2 é completa e inclui as mais novas.
- A ideia vem de um costume: quase todo objeto morre jovem.
- `GC.CollectionCount(n)` conta as coletas da geração `n`. `GC.Collect` força uma, útil para aprender, raro em produção.
- Veja a documentação do .NET, "Fundamentals of garbage collection".
- Compare: o coletor geracional da JVM, no mestre `jvm-gc` da trilha Java.
```

```notes
4 = "Barata porque é pequena."
```

## Geracoes.cs

```csharp
var fatura = new byte[100];

Console.WriteLine(GC.GetGeneration(fatura));
GC.Collect();
Console.WriteLine(GC.GetGeneration(fatura));
GC.Collect();
Console.WriteLine(GC.GetGeneration(fatura));
GC.Collect();
Console.WriteLine(GC.GetGeneration(fatura));

int jovens = GC.CollectionCount(0);
int completas = GC.CollectionCount(2);
GC.Collect(0);
Console.WriteLine($"gen0 +{GC.CollectionCount(0) - jovens}, gen2 +{GC.CollectionCount(2) - completas}");
GC.KeepAlive(fatura);
```

```output
0
1
2
2
gen0 +1, gen2 +0
```

```notes
4 = "Sobreviveu: sobe uma geração."
13 = "Só a geração 0 é coletada."
15 = "Mantém o objeto vivo até aqui."
```

# Objetos grandes

- 85.000 bytes é o corte.
- Grandes vão para o LOH.
- O LOH sai com a geração 2.

## ideia.md

```md
# Objetos grandes
- Um objeto de **85.000 bytes ou mais** vai para o **LOH** (large object heap), e não para a geração 0.
- O LOH é recolhido junto com a geração 2: só em uma coleta completa.
- Para o GC, um objeto no LOH aparece como geração 2.
- Por padrão o LOH não é compactado, então alocar e soltar muitos objetos grandes pode deixar buracos.
- O tamanho conta os bytes dos elementos e um pequeno cabeçalho. Em um array, o tipo do elemento muda a conta: um `long` ou um `double` usa 8 bytes e um `char` usa 2.
- Reaproveitar um buffer grande costuma sair melhor que criar um por pedido.
- Veja a documentação do .NET, "The large object heap on Windows systems" (vale para todos os sistemas).
```

```notes
5 = "Sem compactação, há fragmentação."
```

## ObjetoGrande.cs

```csharp
var pequeno = new byte[84_000];
var grande = new byte[85_000];

Console.WriteLine($"84.000 bytes: geracao {GC.GetGeneration(pequeno)}");
Console.WriteLine($"85.000 bytes: geracao {GC.GetGeneration(grande)}");
GC.KeepAlive(pequeno);
GC.KeepAlive(grande);
```

```output
84.000 bytes: geracao 0
85.000 bytes: geracao 2
```

```notes
1 = "Abaixo do corte, mesmo com o cabeçalho."
2 = "No LOH desde o nascimento."
```

# Modos e limites

- Workstation ou server.
- O limite do contêiner conta.
- Variáveis são hexadecimais.

## ideia.md

```md
# Modos e limites
- **Workstation GC** é o padrão de um app de console: coleta com pouca thread, bom para pouca memória.
- **Server GC** usa um heap por núcleo lógico e várias threads de coleta. Rende mais vazão e gasta mais memória. Apps ASP.NET Core o ligam por padrão.
- **DATAS**, ligado por padrão no server GC desde o .NET 9, ajusta o número de heaps à carga.
- Em um contêiner com limite de memória, o GC usa por padrão no máximo 75% dele (ou 20 MB, o que for maior) para o heap.
- `DOTNET_GCHeapHardLimit` e `DOTNET_GCHeapHardLimitPercent` trocam esse teto. Em variáveis `DOTNET_`, o número é lido como **hexadecimal**.
- Em `runtimeconfig.template.json` o número é decimal.
- Veja "Workstation and server garbage collection" e "Runtime configuration options for garbage collection".
```

```notes
6 = "Um mesmo número, dois sistemas."
```

## Limite.cs

```csharp
using System.Runtime;

var dados = GC.GetGCMemoryInfo();
Console.WriteLine($"limite: {dados.TotalAvailableMemoryBytes / (1024 * 1024)} MiB");
Console.WriteLine($"server GC: {GCSettings.IsServerGC}");
```

```output
limite: 64 MiB
server GC: False
```

```notes
3 = "O que o GC pode usar."
```

## ModoServidor.cs

```csharp
#:property ServerGarbageCollection=true
using System.Runtime;

Console.WriteLine($"server GC: {GCSettings.IsServerGC}");
```

```output
server GC: True
```

```notes
1 = "Liga o server GC no app de arquivo."
```

## runtimeconfig.template.json

```json
{
  "configProperties": {
    "System.GC.Server": true,
    "System.GC.HeapHardLimitPercent": 60
  }
}
```

```notes
4 = "Aqui, 60 é sessenta."
```

## incidente-memoria.log

{{quiz:c3-incident-1}}

## incidente-fila.log

{{quiz:c3-incident-2}}

# Vazamentos com GC

- Alcançável não é coletado.
- Eventos seguram inscritos.
- Referência fraca não segura.

## ideia.md

```md
# Vazamentos com GC
- Com GC ainda há vazamento: um objeto que continua **alcançável** nunca é liberado, mesmo sem uso.
- Um **evento** guarda uma referência para cada inscrito. Se quem publica vive muito, o inscrito também vive, até o `-=`.
- Um campo `static` é uma raiz: o que uma coleção estática guarda só sai se alguém remover. Um `Timer` ativo também segura o que seu callback usa.
- `WeakReference<T>` aponta para um objeto sem mantê-lo vivo. `TryGetTarget` diz se ele ainda existe.
- `ConditionalWeakTable<K, V>` liga dados extras a um objeto e não impede a coleta da chave.
- Veja a documentação do .NET, "Fundamentals of garbage collection" e "ConditionalWeakTable".
- Compare: `Weak` e `Rc` no mestre `rust-smart-pointers`.
```

```notes
3 = "Quem publica segura quem escuta."
```

## Evento.cs

```csharp
using System.Runtime.CompilerServices;

var relogio = new Relogio();
var esquecido = Abrir(relogio, fechar: false);
var fechado = Abrir(relogio, fechar: true);
relogio.Avancar();

GC.Collect();
GC.WaitForPendingFinalizers();
GC.Collect();

Console.WriteLine($"sem cancelar a inscricao, vivo: {esquecido.IsAlive}");
Console.WriteLine($"com inscricao cancelada, vivo: {fechado.IsAlive}");
GC.KeepAlive(relogio);

[MethodImpl(MethodImplOptions.NoInlining)]
static WeakReference Abrir(Relogio relogio, bool fechar)
{
    var painel = new Painel();
    relogio.Tique += painel.Atualizar;
    if (fechar)
    {
        relogio.Tique -= painel.Atualizar;
    }

    return new WeakReference(painel);
}

class Relogio
{
    public event Action? Tique;

    public void Avancar() => Tique?.Invoke();
}

class Painel
{
    public void Atualizar() { }
}
```

```output
sem cancelar a inscricao, vivo: True
com inscricao cancelada, vivo: False
```

```notes
12 = "O publicador ainda guarda o painel."
23 = "Com o -=, ninguém mais o segura."
```

## armadilha-consultas.cs

{{quiz:c4-trap-1}}

## incidente-sessoes.log

{{quiz:c4-incident-1}}

# Extra: finalização

- Finalizador roda depois.
- Dispose é na hora.
- Há regiões sem coleta.

## ideia.md

```md
# Finalização
- Um **finalizador** (`~Nome()`) roda em uma thread própria, algum tempo depois de o objeto ficar inalcançável. Não há hora marcada.
- Um objeto com finalizador sobrevive a mais uma coleta, o que o torna mais caro.
- Recursos que não são memória, como arquivos e sockets, pedem `IDisposable`: `Dispose` libera na hora em que você chama.
- `GC.SuppressFinalize(this)` diz que o finalizador já não é necessário.
- `GC.TryStartNoGCRegion(bytes)` pede para não coletar enquanto o programa aloca até aquele total. É para trechos curtos e críticos.
- Veja a documentação do .NET, "Implement a Dispose method".
```

```notes
2 = "A hora é do GC, não sua."
```

## Finalizador.cs

```csharp
using System.Runtime.CompilerServices;

Criar();
GC.Collect();
GC.WaitForPendingFinalizers();
Console.WriteLine($"finalizadores executados: {Alca.Finalizadas}");

Console.WriteLine($"regiao sem GC: {GC.TryStartNoGCRegion(1_000_000)}");
GC.EndNoGCRegion();

[MethodImpl(MethodImplOptions.NoInlining)]
static void Criar() => _ = new Alca();

class Alca
{
    public static int Finalizadas;

    ~Alca() => Finalizadas++;
}
```

```output
finalizadores executados: 1
regiao sem GC: True
```

```notes
5 = "Espera a thread de finalização."
8 = "True se o pedido couber."
```
