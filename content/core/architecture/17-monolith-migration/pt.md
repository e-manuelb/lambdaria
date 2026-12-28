+++
title = "Migrando um monolito, passo a passo"
npc = "Carpinteiro Heitor Escora"
hello = [
  "Ninguém tira a viga de uma parede antes de pôr o escoramento.",
  "Diga o que sustenta o quê, e a gente escora primeiro.",
]
after = "Escore, troque, prove, e só então derrube o antigo."

[techniques.branch-by-abstraction]
name = "Ramo por abstração"
desc = "Ponha uma interface na emenda, construa a substituta atrás dela, troque com uma chave e apague o código antigo, tudo na linha principal."

[techniques.decorate-the-collaborator]
name = "Decorar o colaborador"
desc = "Envolva o componente que o monolito já chama, para somar comportamento novo sem editar quem chama."

[techniques.run-both-trust-the-old]
name = "Rodar os dois, confiar no antigo"
desc = "Entregue o resultado antigo, rode o código novo ao lado, compare os campos que importam e registre cada diferença."

[techniques.view-before-copy]
name = "Visão antes da cópia"
desc = "Dê ao serviço novo primeiro uma visão só de leitura, e uma cópia sincronizada só quando a visão não bastar."

[techniques.one-writer-at-cutover]
name = "Um escritor na virada"
desc = "Quando a propriedade muda, a sincronização antiga para e as escritas antigas são revogadas, e sobra um escritor."

[[further_reading]]
title = "Monolith to Microservices"
author = "Sam Newman"
chapter = "capítulos 3 e 4"
+++

# Ramo por abstração

- Um proxy só enxerga chamadas que cruzam a rede. Uma chamada entre duas classes do mesmo processo nunca passa por ele.
- Ramo por abstração: uma interface na emenda, o código novo atrás dela, uma chave para trocar, e então apagar o código antigo.
- Tudo acontece na linha principal. Não há ramo longo para juntar depois.

## ideia.md

```md
# Ramo por abstração
- O strangler fig desvia o tráfego na borda. Ele não substitui código que outros chamam **dentro** do processo.
- O **ramo por abstração** trabalha dentro do código, em cinco passos:
  1. Ponha uma **interface** (a emenda) na frente do código antigo.
  2. Mova todos os chamadores para a interface.
  3. Construa a implementação nova atrás da mesma interface, na linha principal, desligada.
  4. Uma **chave** escolhe a implementação. Ligue para um chamador, depois para todos.
  5. Apague a implementação antiga e a chave.
- Cada passo pode ir para produção. Voltar atrás é desligar a chave.
- O código novo pode viver no mesmo processo ou chamar um serviço novo. Quem chama não percebe.
- A interface é andaime. Se ela também serve de porta do domínio (veja portas e adaptadores), fica; senão, apague-a também.
```

```panel
kind = "flow"
title = "Cinco passos"
steps = [
  "interface",
  "chamadores migram",
  "novo atrás dela",
  "chave ligada",
  "apagar o antigo",
]
```

## TrocaImposto.java

```java
import java.util.*;

public class TrocaImposto {
    interface CalculoImposto {
        int impostoEmCentavos(int liquido);
    }

    // o codigo antigo, ainda o padrao
    static class ImpostoAntigo implements CalculoImposto {
        public int impostoEmCentavos(int liquido) {
            return liquido * 20 / 100;
        }
    }

    // a substituta, feita atras da mesma interface
    static class ImpostoPorTabela implements CalculoImposto {
        private final Map<String, Integer> aliquotas = Map.of("padrao", 20);

        public int impostoEmCentavos(int liquido) {
            return liquido * aliquotas.get("padrao") / 100;
        }
    }

    static boolean usarNova = false;

    // quem chama so conhece a interface; uma chave escolhe o codigo
    static CalculoImposto atual() {
        return usarNova ? new ImpostoPorTabela() : new ImpostoAntigo();
    }

    static int totalDaNota(int liquido) {
        return liquido + atual().impostoEmCentavos(liquido);
    }

    public static void main(String[] args) {
        String nome = atual().getClass().getSimpleName();
        System.out.println("chave desligada: " + nome + " -> " + totalDaNota(4000));
        usarNova = true;
        nome = atual().getClass().getSimpleName();
        System.out.println("chave ligada:    " + nome + " -> " + totalDaNota(4000));
        usarNova = false;
        nome = atual().getClass().getSimpleName();
        System.out.println("volta atrás:     " + nome + " -> " + totalDaNota(4000));
    }
}
```

```output
chave desligada: ImpostoAntigo -> 4800
chave ligada:    ImpostoPorTabela -> 4800
volta atrás:     ImpostoAntigo -> 4800
```

```notes
28 = "A chave é o único lugar que conhece as duas implementações."
32 = "Quem chama passa pela interface e nunca cita uma classe."
```

```go name=troca_imposto.go
package main

import "fmt"

type CalculoImposto interface {
	ImpostoEmCentavos(liquido int) int
}

// o código antigo, ainda o padrão
type ImpostoAntigo struct{}

func (ImpostoAntigo) ImpostoEmCentavos(liquido int) int {
	return liquido * 20 / 100
}

// a substituta, feita atrás da mesma interface
type ImpostoPorTabela struct {
	aliquotas map[string]int
}

func (i ImpostoPorTabela) ImpostoEmCentavos(liquido int) int {
	return liquido * i.aliquotas["padrao"] / 100
}

var usarNova = false

// quem chama só conhece a interface; uma chave escolhe o código
func atual() CalculoImposto {
	if usarNova {
		return ImpostoPorTabela{map[string]int{"padrao": 20}}
	}
	return ImpostoAntigo{}
}

func totalDaNota(liquido int) int {
	return liquido + atual().ImpostoEmCentavos(liquido)
}

func main() {
	fmt.Printf("chave desligada: %T -> %d\n", atual(), totalDaNota(4000))
	usarNova = true
	fmt.Printf("chave ligada:    %T -> %d\n", atual(), totalDaNota(4000))
	usarNova = false
	fmt.Printf("volta atrás:     %T -> %d\n", atual(), totalDaNota(4000))
}
```

```output
chave desligada: main.ImpostoAntigo -> 4800
chave ligada:    main.ImpostoPorTabela -> 4800
volta atrás:     main.ImpostoAntigo -> 4800
```

```notes
28 = "A chave é o único lugar que escolhe entre as duas implementações."
36 = "Quem chama passa pela interface e nunca cita uma implementação."
```

```python name=troca_imposto.py
from typing import Protocol


class CalculoImposto(Protocol):
    def imposto_em_centavos(self, liquido: int) -> int: ...


# o código antigo, ainda o padrão
class ImpostoAntigo:
    def imposto_em_centavos(self, liquido: int) -> int:
        return liquido * 20 // 100


# a substituta, feita atrás da mesma interface
class ImpostoPorTabela:
    aliquotas = {"padrão": 20}

    def imposto_em_centavos(self, liquido: int) -> int:
        return liquido * self.aliquotas["padrão"] // 100


usar_nova = False


# quem chama só conhece a interface; uma chave escolhe o código
def atual() -> CalculoImposto:
    return ImpostoPorTabela() if usar_nova else ImpostoAntigo()


def total_da_nota(liquido: int) -> int:
    return liquido + atual().imposto_em_centavos(liquido)


nome = type(atual()).__name__
print(f"chave desligada: {nome} -> {total_da_nota(4000)}")
usar_nova = True
nome = type(atual()).__name__
print(f"chave ligada:    {nome} -> {total_da_nota(4000)}")
usar_nova = False
nome = type(atual()).__name__
print(f"volta atrás:     {nome} -> {total_da_nota(4000)}")
```

```output
chave desligada: ImpostoAntigo -> 4800
chave ligada:    ImpostoPorTabela -> 4800
volta atrás:     ImpostoAntigo -> 4800
```

```notes
27 = "A chave é o único lugar que conhece as duas implementações."
31 = "Quem chama passa pela interface e nunca cita uma classe."
```

```typescript name=troca-imposto.ts
type CalculoImposto = (liquido: number) => number;

// o código antigo, ainda o padrão
const impostoAntigo: CalculoImposto = (liquido) =>
  Math.floor((liquido * 20) / 100);

// a substituta, feita com o mesmo tipo de função
const aliquotas = { padrao: 20 };
const impostoPorTabela: CalculoImposto = (liquido) =>
  Math.floor((liquido * aliquotas.padrao) / 100);

let usarNova = false;

// quem chama só conhece o tipo; uma chave escolhe o código
function atual(): CalculoImposto {
  return usarNova ? impostoPorTabela : impostoAntigo;
}

function totalDaNota(liquido: number): number {
  return liquido + atual()(liquido);
}

console.log(`chave desligada: ${atual().name} -> ${totalDaNota(4000)}`);
usarNova = true;
console.log(`chave ligada:    ${atual().name} -> ${totalDaNota(4000)}`);
usarNova = false;
console.log(`volta atrás:     ${atual().name} -> ${totalDaNota(4000)}`);
```

```output
chave desligada: impostoAntigo -> 4800
chave ligada:    impostoPorTabela -> 4800
volta atrás:     impostoAntigo -> 4800
```

```notes
1 = "Um tipo de função: some na execução, e qualquer função com essa assinatura serve."
16 = "A chave é o único lugar que conhece as duas implementações."
20 = "Quem chama passa pelo tipo da função e nunca cita uma implementação."
```

```kotlin name=troca_imposto.kt
interface CalculoImposto {
    fun impostoEmCentavos(liquido: Int): Int
}

// o código antigo, ainda o padrão
class ImpostoAntigo : CalculoImposto {
    override fun impostoEmCentavos(liquido: Int) = liquido * 20 / 100
}

// a substituta, feita atrás da mesma interface
class ImpostoPorTabela : CalculoImposto {
    private val aliquotas = mapOf("padrao" to 20)

    override fun impostoEmCentavos(liquido: Int) =
        liquido * aliquotas.getValue("padrao") / 100
}

var usarNova = false

// quem chama só conhece a interface; uma chave escolhe o código
fun atual(): CalculoImposto = if (usarNova) ImpostoPorTabela() else ImpostoAntigo()

fun totalDaNota(liquido: Int) = liquido + atual().impostoEmCentavos(liquido)

fun main() {
    var nome = atual()::class.simpleName
    println("chave desligada: $nome -> ${totalDaNota(4000)}")
    usarNova = true
    nome = atual()::class.simpleName
    println("chave ligada:    $nome -> ${totalDaNota(4000)}")
    usarNova = false
    nome = atual()::class.simpleName
    println("volta atrás:     $nome -> ${totalDaNota(4000)}")
}
```

```output
chave desligada: ImpostoAntigo -> 4800
chave ligada:    ImpostoPorTabela -> 4800
volta atrás:     ImpostoAntigo -> 4800
```

```notes
21 = "A chave é o único lugar que conhece as duas implementações."
23 = "Quem chama passa pela interface e nunca nomeia uma classe."
```

```csharp name=troca_imposto.cs
var nome = Faturamento.Atual().GetType().Name;
Console.WriteLine($"chave desligada: {nome} -> {Faturamento.Total(4000)}");
Faturamento.UsarNova = true;
nome = Faturamento.Atual().GetType().Name;
Console.WriteLine($"chave ligada:    {nome} -> {Faturamento.Total(4000)}");
Faturamento.UsarNova = false;
nome = Faturamento.Atual().GetType().Name;
Console.WriteLine($"volta atrás:     {nome} -> {Faturamento.Total(4000)}");

interface ICalculoImposto
{
    int ImpostoEmCentavos(int liquido);
}

// o código antigo, ainda o padrão
class ImpostoAntigo : ICalculoImposto
{
    public int ImpostoEmCentavos(int liquido) => liquido * 20 / 100;
}

// a substituta, feita atrás da mesma interface
class ImpostoPorTabela : ICalculoImposto
{
    private readonly Dictionary<string, int> _aliquotas =
        new() { ["padrao"] = 20 };

    public int ImpostoEmCentavos(int liquido) =>
        liquido * _aliquotas["padrao"] / 100;
}

// quem chama só conhece a interface; uma chave escolhe o código
static class Faturamento
{
    public static bool UsarNova { get; set; }

    public static ICalculoImposto Atual() =>
        UsarNova ? new ImpostoPorTabela() : new ImpostoAntigo();

    public static int Total(int liquido) =>
        liquido + Atual().ImpostoEmCentavos(liquido);
}
```

```output
chave desligada: ImpostoAntigo -> 4800
chave ligada:    ImpostoPorTabela -> 4800
volta atrás:     ImpostoAntigo -> 4800
```

```notes
37 = "A chave é o único lugar que conhece as duas implementações."
40 = "Quem chama passa pela interface e nunca cita uma classe."
```

## armadilha-ramo.txt

{{quiz:c1-trap-1}}

# Decorando o colaborador

- Um decorador implementa a mesma interface do componente que envolve. Ele repassa a chamada e depois soma algo.
- Use quando o serviço novo precisa saber o que o monolito faz, e o código do monolito deve ficar como está.
- O resultado original é o que vale. A chamada nova nunca pode quebrá-lo.

## ideia.md

```md
# Decorando o colaborador
- Um **colaborador** é um componente que o monolito já chama, como o que registra um pedido.
- Um **decorador** tem a mesma interface. Ele chama o original e depois faz mais uma coisa, como avisar o serviço novo.
- Os chamadores e o código original não são editados. Só a ligação muda, num lugar só.
- O ramo por abstração **substitui** código. O decorador **soma** ao lado, e a lógica antiga continua rodando.
- Regras para a chamada extra:
  - O resultado original é sempre devolvido.
  - O original roda primeiro, ou a chamada extra tem um timeout curto, para um serviço novo lento nunca segurar o caminho antigo.
  - A falha da chamada extra é capturada e registrada. Uma mensagem perdida pede uma recuperação (veja o outbox).
- Quando o serviço novo estiver pronto para ser dono do comportamento, troque o decorador pelo ramo por abstração.
```

```panel
kind = "table"
title = "Duas entradas no monolito"
header = ["Técnica", "O código antigo", "Use quando"]
rows = [
  ["ramo por abstração", "substituído", "o comportamento sai"],
  ["decorador", "mantido, observado", "o lado novo precisa saber"],
]
```

## GanchoFidelidade.java

```java
import java.util.*;

public class GanchoFidelidade {
    interface RegistradorPedido {
        String registrar(String pedidoId, int centavos);
    }

    // o codigo do proprio monolito, intocado
    static class RegistradorMonolito implements RegistradorPedido {
        public String registrar(String pedidoId, int centavos) {
            return "registrado " + pedidoId;
        }
    }

    static boolean fidelidadeNoAr = true;
    static List<String> logFidelidade = new ArrayList<>();

    static void servicoFidelidade(String pedidoId, int centavos) {
        if (!fidelidadeNoAr) throw new IllegalStateException("fidelidade fora do ar");
        logFidelidade.add(pedidoId + ":" + centavos / 100);
    }

    // o decorador repassa primeiro, depois avisa o servico novo
    static class DecoradorFidelidade implements RegistradorPedido {
        private final RegistradorPedido interno;

        DecoradorFidelidade(RegistradorPedido interno) {
            this.interno = interno;
        }

        public String registrar(String pedidoId, int centavos) {
            String resultado = interno.registrar(pedidoId, centavos);
            try {
                servicoFidelidade(pedidoId, centavos);
            } catch (RuntimeException e) {
                System.out.println("  pulou " + pedidoId + ": " + e.getMessage());
            }
            return resultado;
        }
    }

    public static void main(String[] args) {
        RegistradorPedido registrador = new DecoradorFidelidade(new RegistradorMonolito());
        System.out.println(registrador.registrar("A1", 2500));
        fidelidadeNoAr = false;
        System.out.println(registrador.registrar("A2", 1800));
        System.out.println("fidelidade viu: " + logFidelidade);
    }
}
```

```output
registrado A1
  pulou A2: fidelidade fora do ar
registrado A2
fidelidade viu: [A1:25]
```

```notes
32 = "O original roda primeiro e o resultado dele é mantido."
35 = "Uma falha no serviço novo é registrada e engolida: o pedido é registrado de qualquer jeito."
```

```go name=gancho_fidelidade.go
package main

import (
	"errors"
	"fmt"
)

type RegistradorPedido interface {
	Registrar(pedidoID string, centavos int) string
}

// o código do próprio monólito, intocado
type RegistradorMonolito struct{}

func (RegistradorMonolito) Registrar(pedidoID string, centavos int) string {
	return "registrado " + pedidoID
}

var fidelidadeNoAr = true
var logFidelidade []string

func servicoFidelidade(pedidoID string, centavos int) error {
	if !fidelidadeNoAr {
		return errors.New("fidelidade fora do ar")
	}
	logFidelidade = append(logFidelidade, fmt.Sprintf("%s:%d", pedidoID, centavos/100))
	return nil
}

// o decorador repassa primeiro, depois avisa o serviço novo
type DecoradorFidelidade struct {
	interno RegistradorPedido
}

func (d DecoradorFidelidade) Registrar(pedidoID string, centavos int) string {
	resultado := d.interno.Registrar(pedidoID, centavos)
	if err := servicoFidelidade(pedidoID, centavos); err != nil {
		fmt.Printf("  pulou %s: %v\n", pedidoID, err)
	}
	return resultado
}

func main() {
	registrador := DecoradorFidelidade{RegistradorMonolito{}}
	fmt.Println(registrador.Registrar("A1", 2500))
	fidelidadeNoAr = false
	fmt.Println(registrador.Registrar("A2", 1800))
	fmt.Println("fidelidade viu:", logFidelidade)
}
```

```output
registrado A1
  pulou A2: fidelidade fora do ar
registrado A2
fidelidade viu: [A1:25]
```

```notes
36 = "O original roda primeiro e o resultado dele é mantido."
37 = "O erro do serviço novo é registrado e não sobe: o pedido é registrado de qualquer jeito."
```

```python name=gancho_fidelidade.py
from typing import Protocol


class RegistradorPedido(Protocol):
    def registrar(self, pedido_id: str, centavos: int) -> str: ...


# o código do próprio monólito, intocado
class RegistradorMonolito:
    def registrar(self, pedido_id: str, centavos: int) -> str:
        return f"registrado {pedido_id}"


fidelidade_no_ar = True
log_fidelidade: list[str] = []


def servico_fidelidade(pedido_id: str, centavos: int) -> None:
    if not fidelidade_no_ar:
        raise RuntimeError("fidelidade fora do ar")
    log_fidelidade.append(f"{pedido_id}:{centavos // 100}")


# o decorador repassa primeiro, depois avisa o serviço novo
class DecoradorFidelidade:
    def __init__(self, interno: RegistradorPedido) -> None:
        self.interno = interno

    def registrar(self, pedido_id: str, centavos: int) -> str:
        resultado = self.interno.registrar(pedido_id, centavos)
        try:
            servico_fidelidade(pedido_id, centavos)
        except Exception as erro:
            print(f"  pulou {pedido_id}: {erro}")
        return resultado


registrador = DecoradorFidelidade(RegistradorMonolito())
print(registrador.registrar("A1", 2500))
fidelidade_no_ar = False
print(registrador.registrar("A2", 1800))
print(f"fidelidade viu: {log_fidelidade}")
```

```output
registrado A1
  pulou A2: fidelidade fora do ar
registrado A2
fidelidade viu: ['A1:25']
```

```notes
30 = "O original roda primeiro e o resultado dele é mantido."
33 = "Uma falha no serviço novo é registrada e engolida: o pedido é registrado de qualquer jeito."
```

```typescript name=gancho-fidelidade.ts
type RegistradorPedido = (pedidoId: string, centavos: number) => string;

// o código do próprio monólito, intocado
const registrarNoMonolito: RegistradorPedido = (pedidoId) =>
  `registrado ${pedidoId}`;

let fidelidadeNoAr = true;
const logFidelidade: string[] = [];

function servicoFidelidade(pedidoId: string, centavos: number): void {
  if (!fidelidadeNoAr) throw new Error("fidelidade fora do ar");
  logFidelidade.push(`${pedidoId}:${Math.floor(centavos / 100)}`);
}

// o decorador repassa primeiro, depois avisa o serviço novo
function comFidelidade(interno: RegistradorPedido): RegistradorPedido {
  return (pedidoId, centavos) => {
    const resultado = interno(pedidoId, centavos);
    try {
      servicoFidelidade(pedidoId, centavos);
    } catch (erro) {
      if (!(erro instanceof Error)) throw erro;
      console.log(`  pulou ${pedidoId}: ${erro.message}`);
    }
    return resultado;
  };
}

const registrar = comFidelidade(registrarNoMonolito);
console.log(registrar("A1", 2500));
fidelidadeNoAr = false;
console.log(registrar("A2", 1800));
console.log(`fidelidade viu: ${JSON.stringify(logFidelidade)}`);
```

```output
registrado A1
  pulou A2: fidelidade fora do ar
registrado A2
fidelidade viu: ["A1:25"]
```

```notes
18 = "O original roda primeiro e o resultado dele é mantido."
23 = "Uma falha no serviço novo é registrada e engolida: o pedido é registrado de qualquer jeito."
```

```kotlin name=gancho_fidelidade.kt
interface RegistradorPedido {
    fun registrar(pedidoId: String, centavos: Int): String
    fun cancelar(pedidoId: String): String
}

// o código do próprio monólito, intocado
class RegistradorMonolito : RegistradorPedido {
    override fun registrar(pedidoId: String, centavos: Int) = "registrado $pedidoId"
    override fun cancelar(pedidoId: String) = "cancelado $pedidoId"
}

var fidelidadeNoAr = true
val logFidelidade = mutableListOf<String>()

fun servicoFidelidade(pedidoId: String, centavos: Int) {
    check(fidelidadeNoAr) { "fidelidade fora do ar" }
    logFidelidade.add("$pedidoId:${centavos / 100}")
}

// `by interno` repassa todo membro que o decorador não sobrescreve
class DecoradorFidelidade(private val interno: RegistradorPedido) : RegistradorPedido by interno {
    // registrar repassa primeiro, depois avisa o serviço novo
    override fun registrar(pedidoId: String, centavos: Int): String {
        val resultado = interno.registrar(pedidoId, centavos)
        try {
            servicoFidelidade(pedidoId, centavos)
        } catch (e: RuntimeException) {
            println("  pulou $pedidoId: ${e.message}")
        }
        return resultado
    }
}

fun main() {
    val registrador = DecoradorFidelidade(RegistradorMonolito())
    println(registrador.registrar("A1", 2500))
    fidelidadeNoAr = false
    println(registrador.registrar("A2", 1800))
    println(registrador.cancelar("A1"))
    println("fidelidade viu: $logFidelidade")
}
```

```output
registrado A1
  pulou A2: fidelidade fora do ar
registrado A2
cancelado A1
fidelidade viu: [A1:25]
```

```notes
21 = "A delegação faz o repasse: `cancelar` chega ao monólito sozinho."
24 = "O original roda primeiro e o resultado dele é guardado."
27 = "A falha no serviço novo é registrada e engolida: o pedido sai mesmo assim."
```

```csharp name=gancho_fidelidade.cs
var fidelidade = new ServicoFidelidade();
IRegistradorPedido registrador =
    new DecoradorFidelidade(new RegistradorMonolito(), fidelidade);
Console.WriteLine(registrador.Registrar("A1", 2500));
fidelidade.NoAr = false;
Console.WriteLine(registrador.Registrar("A2", 1800));
var viu = string.Join(", ", fidelidade.Log);
Console.WriteLine($"fidelidade viu: [{viu}]");

interface IRegistradorPedido
{
    string Registrar(string pedidoId, int centavos);
}

// o código do próprio monólito, intocado
class RegistradorMonolito : IRegistradorPedido
{
    public string Registrar(string pedidoId, int centavos) =>
        $"registrado {pedidoId}";
}

class ServicoFidelidade
{
    public bool NoAr { get; set; } = true;
    public List<string> Log { get; } = [];

    public void Avisar(string pedidoId, int centavos)
    {
        if (!NoAr)
            throw new InvalidOperationException("fidelidade fora do ar");
        Log.Add($"{pedidoId}:{centavos / 100}");
    }
}

// o decorador repassa primeiro, depois avisa o serviço novo
class DecoradorFidelidade(
    IRegistradorPedido interno, ServicoFidelidade fidelidade)
    : IRegistradorPedido
{
    public string Registrar(string pedidoId, int centavos)
    {
        var resultado = interno.Registrar(pedidoId, centavos);
        try
        {
            fidelidade.Avisar(pedidoId, centavos);
        }
        catch (Exception e)
        {
            Console.WriteLine($"  pulou {pedidoId}: {e.Message}");
        }
        return resultado;
    }
}
```

```output
registrado A1
  pulou A2: fidelidade fora do ar
registrado A2
fidelidade viu: [A1:25]
```

```notes
42 = "O original roda primeiro e o resultado dele é mantido."
49 = "Uma falha no serviço novo é registrada e engolida: o pedido é registrado de qualquer jeito."
```

## incidente-notificacao.txt

{{quiz:c2-incident-1}}

# Execução paralela: confie no antigo

- Na execução paralela, quem chama recebe o resultado antigo e o código novo roda ao lado, só para ser comparado.
- Compare os campos que carregam significado de negócio. Horários e ids gerados sempre diferem.
- O caminho sombra não pode repetir efeitos reais, nem prejudicar quem chama quando falha.

## ideia.md

```md
# Execução paralela: confie no antigo
- **Execução paralela**: cada requisição vai às duas versões. Quem chama recebe o resultado **antigo**.
- O resultado novo é **comparado**, nunca entregue. Uma diferença é registrada com a entrada que a causou.
- Compare só os **campos que importam** (uma taxa, um total). Horários, ids gerados e ordem são ruído.
- Mantenha a comparação fora do caminho crítico: timeout curto, e qualquer erro no caminho sombra é capturado.
- O caminho sombra deve ser livre de efeitos: sem e-mail, sem cobrança, sem escrita em dados compartilhados. Leia, ou escreva num sandbox.
- Num sistema movimentado, **amostre**: compare uma fração das requisições, e todas as arriscadas.
- A virada é uma decisão, não uma data: troque quando as diferenças estiverem explicadas ou corrigidas, ao longo de um ciclo de negócio inteiro. Nem toda diferença é bug do código novo: algumas são bugs antigos que ninguém conhecia.
```

```panel
kind = "table"
title = "O que fazer com uma diferença"
header = ["Diferença", "Causa provável", "Ação"]
rows = [
  ["horário, id", "ruído", "deixe fora da comparação"],
  ["arredondamento", "regra escrita de dois jeitos", "decida qual está certa"],
  ["só o novo falha", "um bug ou entrada faltando", "corrija e continue rodando"],
]
```

## ComparaSombra.java

```java
import java.util.*;

public class ComparaSombra {
    record Cotacao(int taxaCentavos, long calculadaEmMs) {}

    static Cotacao cotacaoAntiga(int gramas) {
        return new Cotacao((gramas * 3 + 50) / 100, 1000L);
    }

    static Cotacao cotacaoNova(int gramas) {
        return new Cotacao(gramas * 3 / 100, 1007L);
    }

    static int diferencas = 0;

    // quem chama sempre recebe a resposta antiga; a nova so e comparada
    static Cotacao atender(int gramas) {
        Cotacao entregue = cotacaoAntiga(gramas);
        try {
            Cotacao sombra = cotacaoNova(gramas);
            if (entregue.taxaCentavos() != sombra.taxaCentavos()) {
                diferencas++;
                System.out.println("DIFF gramas=" + gramas + " antiga=" + entregue.taxaCentavos() + " nova=" + sombra.taxaCentavos());
            }
        } catch (RuntimeException e) {
            System.out.println("sombra falhou: " + e.getMessage());
        }
        return entregue;
    }

    public static void main(String[] args) {
        int[] entradas = {100, 250, 1000, 333, 840};
        int total = 0;
        for (int gramas : entradas) total += atender(gramas).taxaCentavos();
        System.out.println("total entregue: " + total);
        System.out.println("diferenças: " + diferencas + " de " + entradas.length);
    }
}
```

```output
DIFF gramas=250 antiga=8 nova=7
DIFF gramas=333 antiga=10 nova=9
total entregue: 76
diferenças: 2 de 5
```

```notes
18 = "O que quem chama recebe sempre vem do código antigo."
21 = "Só a taxa é comparada. O horário do cálculo difere em toda requisição e fica de fora."
25 = "Uma falha no código novo é registrada e nunca chega a quem chama."
```

```go name=compara_sombra.go
package main

import "fmt"

type Cotacao struct {
	TaxaCentavos  int
	CalculadaEmMs int64
}

func cotacaoAntiga(gramas int) Cotacao {
	return Cotacao{(gramas*3 + 50) / 100, 1000}
}

func cotacaoNova(gramas int) Cotacao {
	return Cotacao{gramas * 3 / 100, 1007}
}

var diferencas = 0

func comparar(gramas int, entregue Cotacao) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println("sombra falhou:", r)
		}
	}()
	sombra := cotacaoNova(gramas)
	if entregue.TaxaCentavos != sombra.TaxaCentavos {
		diferencas++
		fmt.Printf("DIFF gramas=%d antiga=%d nova=%d\n",
			gramas, entregue.TaxaCentavos, sombra.TaxaCentavos)
	}
}

// quem chama sempre recebe a resposta antiga; a nova só é comparada
func atender(gramas int) Cotacao {
	entregue := cotacaoAntiga(gramas)
	comparar(gramas, entregue)
	return entregue
}

func main() {
	entradas := []int{100, 250, 1000, 333, 840}
	total := 0
	for _, gramas := range entradas {
		total += atender(gramas).TaxaCentavos
	}
	fmt.Println("total entregue:", total)
	fmt.Println("diferenças:", diferencas, "de", len(entradas))
}
```

```output
DIFF gramas=250 antiga=8 nova=7
DIFF gramas=333 antiga=10 nova=9
total entregue: 76
diferenças: 2 de 5
```

```notes
22 = "Um `panic` no código novo é recuperado aqui e não chega a quem chama."
27 = "Só a taxa é comparada. O horário do cálculo difere em toda requisição e fica de fora."
38 = "O que quem chama recebe sempre vem do código antigo."
```

```python name=compara_sombra.py
from typing import NamedTuple


class Cotacao(NamedTuple):
    taxa_centavos: int
    calculada_em_ms: int


def cotacao_antiga(gramas: int) -> Cotacao:
    return Cotacao((gramas * 3 + 50) // 100, 1000)


def cotacao_nova(gramas: int) -> Cotacao:
    return Cotacao(gramas * 3 // 100, 1007)


diferencas = 0


# quem chama sempre recebe a resposta antiga; a nova só é comparada
def atender(gramas: int) -> Cotacao:
    global diferencas
    entregue = cotacao_antiga(gramas)
    try:
        sombra = cotacao_nova(gramas)
        if entregue.taxa_centavos != sombra.taxa_centavos:
            diferencas += 1
            print(f"DIFF gramas={gramas} antiga={entregue.taxa_centavos} "
                  f"nova={sombra.taxa_centavos}")
    except Exception as erro:
        print(f"sombra falhou: {erro}")
    return entregue


entradas = [100, 250, 1000, 333, 840]
total = sum(atender(gramas).taxa_centavos for gramas in entradas)
print(f"total entregue: {total}")
print(f"diferenças: {diferencas} de {len(entradas)}")
```

```output
DIFF gramas=250 antiga=8 nova=7
DIFF gramas=333 antiga=10 nova=9
total entregue: 76
diferenças: 2 de 5
```

```notes
23 = "O que quem chama recebe sempre vem do código antigo."
26 = "Só a taxa é comparada. O horário do cálculo difere em toda requisição e fica de fora."
30 = "Uma falha no código novo é registrada e nunca chega a quem chama."
```

```typescript name=compara-sombra.ts
type Cotacao = { taxaCentavos: number; calculadaEmMs: number };

function cotacaoAntiga(gramas: number): Cotacao {
  return { taxaCentavos: Math.floor((gramas * 3 + 50) / 100), calculadaEmMs: 1000 };
}

function cotacaoNova(gramas: number): Cotacao {
  return { taxaCentavos: Math.floor((gramas * 3) / 100), calculadaEmMs: 1007 };
}

let diferencas = 0;

// quem chama sempre recebe a resposta antiga; a nova só é comparada
function atender(gramas: number): Cotacao {
  const entregue = cotacaoAntiga(gramas);
  try {
    const sombra = cotacaoNova(gramas);
    if (entregue.taxaCentavos !== sombra.taxaCentavos) {
      diferencas += 1;
      console.log(
        `DIFF gramas=${gramas} antiga=${entregue.taxaCentavos} nova=${sombra.taxaCentavos}`,
      );
    }
  } catch (erro) {
    console.log(`sombra falhou: ${erro}`);
  }
  return entregue;
}

const entradas = [100, 250, 1000, 333, 840];
const total = entradas.reduce((soma, gramas) => soma + atender(gramas).taxaCentavos, 0);
console.log(`total entregue: ${total}`);
console.log(`diferenças: ${diferencas} de ${entradas.length}`);
```

```output
DIFF gramas=250 antiga=8 nova=7
DIFF gramas=333 antiga=10 nova=9
total entregue: 76
diferenças: 2 de 5
```

```notes
18 = "Só a taxa é comparada. O horário do cálculo difere em toda requisição e fica de fora."
25 = "Uma falha no código novo é registrada e nunca chega a quem chama."
27 = "O que quem chama recebe sempre vem do código antigo."
```

```kotlin name=compara_sombra.kt
data class Cotacao(val taxaCentavos: Int, val calculadaEmMs: Long)

fun cotacaoAntiga(gramas: Int) = Cotacao((gramas * 3 + 50) / 100, 1000L)

fun cotacaoNova(gramas: Int) = Cotacao(gramas * 3 / 100, 1007L)

var diferencas = 0

// quem chama sempre recebe a resposta antiga; a nova só é comparada
fun atender(gramas: Int): Cotacao {
    val entregue = cotacaoAntiga(gramas)
    try {
        val sombra = cotacaoNova(gramas)
        if (entregue.taxaCentavos != sombra.taxaCentavos) {
            diferencas++
            println("DIFF gramas=$gramas antiga=${entregue.taxaCentavos} nova=${sombra.taxaCentavos}")
        }
    } catch (e: RuntimeException) {
        println("sombra falhou: ${e.message}")
    }
    return entregue
}

fun main() {
    val entradas = intArrayOf(100, 250, 1000, 333, 840)
    var total = 0
    for (gramas in entradas) total += atender(gramas).taxaCentavos
    println("total entregue: $total")
    println("diferenças: $diferencas de ${entradas.size}")
}
```

```output
DIFF gramas=250 antiga=8 nova=7
DIFF gramas=333 antiga=10 nova=9
total entregue: 76
diferenças: 2 de 5
```

```notes
14 = "Só a taxa é comparada. O tempo de cálculo muda a cada pedido e fica de fora."
18 = "Um erro no código novo vai para o log e nunca chega a quem chama."
21 = "O que quem chama recebe vem sempre do código antigo."
```

```csharp name=compara_sombra.cs
int[] entradas = [100, 250, 1000, 333, 840];
var sombra = new Sombra();
var total = 0;
foreach (var g in entradas) total += sombra.Atender(g).TaxaCentavos;
Console.WriteLine($"total entregue: {total}");
Console.WriteLine($"diferenças: {sombra.Difs} de {entradas.Length}");

record Cotacao(int TaxaCentavos, long CalculadaEmMs);

class Sombra
{
    public int Difs { get; private set; }

    static Cotacao CotacaoAntiga(int gramas) =>
        new((gramas * 3 + 50) / 100, 1000);

    static Cotacao CotacaoNova(int gramas) => new(gramas * 3 / 100, 1007);

    // quem chama recebe sempre a resposta antiga; a nova só é comparada
    public Cotacao Atender(int gramas)
    {
        var entregue = CotacaoAntiga(gramas);
        try
        {
            var nova = CotacaoNova(gramas);
            if (entregue.TaxaCentavos != nova.TaxaCentavos)
            {
                Difs++;
                Console.WriteLine($"DIFF gramas={gramas} "
                    + $"antiga={entregue.TaxaCentavos} "
                    + $"nova={nova.TaxaCentavos}");
            }
        }
        catch (Exception e)
        {
            Console.WriteLine($"sombra falhou: {e.Message}");
        }
        return entregue;
    }
}
```

```output
DIFF gramas=250 antiga=8 nova=7
DIFF gramas=333 antiga=10 nova=9
total entregue: 76
diferenças: 2 de 5
```

```notes
22 = "O que quem chama recebe sempre vem do código antigo."
26 = "Só a taxa é comparada. O horário do cálculo difere em toda requisição e fica de fora."
36 = "Uma falha no código novo é registrada e nunca chega a quem chama."
```

## armadilha-sombra.txt

{{quiz:c3-trap-1}}

# Dividindo o banco de dados

- Ordem: schema compartilhado, visão só de leitura, cópia sincronizada, troca do escritor.
- Quando o escritor muda, a sincronização antiga para e as permissões antigas saem. Dois escritores e uma sincronização se sobrescrevem.

## ideia.md

```md
# Dividindo o banco de dados
- **Banco compartilhado**: o serviço novo usa as tabelas do monolito. Começa rápido, mas uma mudança de um lado quebra o outro. Mantenha curto.
- **Visão**: o monolito continua dono da tabela e expõe uma **visão só de leitura** com as colunas que o serviço novo pode ler. A visão é o contrato, e a tabela pode mudar por trás dela.
- **Sincronização**: o serviço novo ganha a própria tabela, preenchida a partir da antiga por eventos ou CDC. Um lado é a fonte, e a sincronização corre em uma direção.
- **Trocar o dono**: a tabela nova vira a fonte. As escritas vão ao serviço novo, a sincronização antiga para, e as permissões de escrita antigas são revogadas.
- Uma **chave estrangeira** não cruza dois bancos. Guarde o id como dado simples e confira por uma chamada ou por uma cópia.
```

```panel
kind = "table"
title = "Etapas de uma divisão"
header = ["Etapa", "Quem escreve", "O serviço novo lê"]
rows = [
  ["schema compartilhado", "os dois, por hábito", "as tabelas"],
  ["visão", "monolito", "uma visão só de leitura"],
  ["sincronização", "monolito", "a própria cópia"],
  ["dono trocado", "serviço novo", "a própria tabela"],
]
```

## incidente-dono-duplo.txt

{{quiz:c4-incident-1}}
