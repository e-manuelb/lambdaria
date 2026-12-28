+++
title = "Arquitetura limpa e hexagonal"
npc = "Almoxarife Sebastião Tomada"
hello = [
  "Um abajur não liga se a tomada da parede é velha ou nova. Liga que o plugue encaixe.",
  "Suas regras de negócio são o abajur. Todo o resto é parede.",
]
after = "Regras no meio, plugues na borda, e toda seta apontando para dentro."

[techniques.point-dependencies-inward]
name = "Dependências apontam para dentro"
desc = "O código-fonte dos anéis internos nunca cita os externos: nenhum import de tipo de web, banco ou framework no domínio ou nos casos de uso."

[techniques.own-the-port]
name = "O lado de dentro é dono da porta"
desc = "A interface mora junto do código que precisa dela, na linguagem do caso de uso; o adaptador a implementa por fora."

[techniques.map-at-the-boundary]
name = "Mapear na fronteira"
desc = "Converta entre tipos de transporte, armazenamento e domínio na borda, para nenhum tipo externo entrar no centro."

[[further_reading]]
title = "Clean Architecture"
author = "Robert C. Martin"
chapter = "o capítulo sobre a regra da dependência e a parte sobre princípios de componentes"
+++

# A regra da dependência

- As regras de negócio ficam no centro. Web, banco e frameworks são detalhes externos.
- As dependências de código-fonte apontam só para dentro: o código interno nunca cita um tipo externo.
- O controle pode sair e voltar; a seta da dependência não.

## idea.md

```md
# A regra da dependência
- Desenhe anéis. Centro: regras do **domínio**. Depois: **casos de uso**. Fora: adaptadores (web, banco, fila) e o framework.
- A regra: uma **dependência de código-fonte** aponta só para dentro. Um anel interno nunca importa um externo.
- Por quê: as regras não devem mudar porque o banco ou o framework web mudaram.
- O **fluxo de controle** ainda pode sair e voltar: o caso de uso pede para salvar, o banco salva, o controle retorna.
- O truque é que o caso de uso chama uma interface que é dele, e o código de fora a implementa.
- Um teste rápido: apague as pastas de web e banco. O centro ainda compila?
```

```notes
7 = "Se não compila, algum arquivo interno cita um tipo externo."
```

```panel
kind = "table"
title = "Os anéis"
header = ["Anel", "Contém", "Pode importar"]
rows = [
  ["Domínio", "entidades, regras de negócio", "nada fora de si"],
  ["Casos de uso", "o que o app faz para um ator", "domínio"],
  ["Adaptadores", "web, banco, filas", "casos de uso, domínio"],
  ["Framework", "bibliotecas, drivers", "tudo"],
]
```

## trap-imports.txt

{{quiz:c1-trap-1}}

# Portas e adaptadores

- Uma porta é uma interface que pertence à aplicação: o que ela oferece (condutora) ou o que ela precisa (conduzida).
- Um adaptador encaixa uma tecnologia numa porta: um controller HTTP, um repositório de banco, um consumidor de fila.
- O hexágono só diz "muitos lados". Troque um adaptador e o centro nem percebe.

## idea.md

```md
# Portas e adaptadores
- Uma **porta** é uma interface que pertence à aplicação.
- Porta **condutora** (de entrada): como o mundo pede ao app que faça algo, como o próprio caso de uso.
- Porta **conduzida** (de saída): o que o app precisa do mundo, como "salvar um pedido".
- Um **adaptador** implementa ou chama uma porta com uma tecnologia real: um controller, um repositório, uma fila.
- O hexágono é só um desenho com muitos lados: cada lado é uma porta com adaptadores.
- Teste com um adaptador falso, rode com o real. O caso de uso é o mesmo código.
```

```notes
3 = "Um caso de uso também é uma porta: controllers o chamam, e os testes o chamam."
```

## SwapAdapter.java

```java
import java.util.*;

public class SwapAdapter {
    record Order(String id, int cents) {}

    // porta: do caso de uso, sem tecnologia nenhuma
    interface OrderStore {
        void save(Order order);
        List<Order> all();
    }

    // caso de uso: conhece a porta, nunca o adaptador
    static class PlaceOrder {
        private final OrderStore store;

        PlaceOrder(OrderStore store) {
            this.store = store;
        }

        String run(String id, int cents) {
            if (cents <= 0) return "rejected " + id;
            store.save(new Order(id, cents));
            return "placed " + id;
        }
    }

    // adaptador 1: uma lista em memória
    static class MemoryStore implements OrderStore {
        private final List<Order> rows = new ArrayList<>();

        public void save(Order order) {
            rows.add(order);
        }

        public List<Order> all() {
            return rows;
        }
    }

    // adaptador 2: linhas de texto, como um arquivo guardaria
    static class CsvStore implements OrderStore {
        private final StringBuilder file = new StringBuilder();

        public void save(Order order) {
            file.append(order.id()).append(',')
                .append(order.cents()).append('\n');
        }

        public List<Order> all() {
            List<Order> out = new ArrayList<>();
            for (String line : file.toString().split("\n")) {
                if (line.isEmpty()) continue;
                String[] part = line.split(",");
                out.add(new Order(part[0],
                    Integer.parseInt(part[1])));
            }
            return out;
        }
    }

    public static void main(String[] args) {
        List<OrderStore> stores =
            List.of(new MemoryStore(), new CsvStore());
        for (OrderStore store : stores) {
            PlaceOrder useCase = new PlaceOrder(store);
            System.out.println(store.getClass().getSimpleName());
            System.out.println(useCase.run("A1", 1250));
            System.out.println(useCase.run("B2", 0));
            System.out.println(useCase.run("C3", 480));
            System.out.println(store.all());
        }
    }
}
```

```output
MemoryStore
placed A1
rejected B2
placed C3
[Order[id=A1, cents=1250], Order[id=C3, cents=480]]
CsvStore
placed A1
rejected B2
placed C3
[Order[id=A1, cents=1250], Order[id=C3, cents=480]]
```

```notes
7 = "A porta fala a língua do caso de uso: salvar e listar pedidos, nada de arquivos ou SQL."
14 = "O campo tem o tipo da porta. Nenhum nome de adaptador aparece dentro do caso de uso."
63 = "Só o ponto de entrada cita os dois adaptadores. Trocar um pelo outro muda esta linha, mais nada."
```

```go name=trocar_adaptador.go
package main

import (
	"fmt"
	"strconv"
	"strings"
)

type Pedido struct {
	Codigo   string
	Centavos int
}

// porta: do caso de uso, sem tecnologia nenhuma
type RepositorioPedidos interface {
	Salvar(p Pedido)
	Todos() []Pedido
}

// caso de uso: conhece a porta, nunca o adaptador
type RegistrarPedido struct {
	repositorio RepositorioPedidos
}

func (c RegistrarPedido) Executar(codigo string, centavos int) string {
	if centavos <= 0 {
		return "recusado " + codigo
	}
	c.repositorio.Salvar(Pedido{codigo, centavos})
	return "registrado " + codigo
}

// adaptador 1: uma lista em memória
type RepositorioMemoria struct {
	linhas []Pedido
}

func (r *RepositorioMemoria) Salvar(p Pedido) {
	r.linhas = append(r.linhas, p)
}

func (r *RepositorioMemoria) Todos() []Pedido {
	return r.linhas
}

// adaptador 2: linhas de texto, como um arquivo guardaria
type RepositorioCSV struct {
	arquivo strings.Builder
}

func (r *RepositorioCSV) Salvar(p Pedido) {
	fmt.Fprintf(&r.arquivo, "%s,%d\n", p.Codigo, p.Centavos)
}

func (r *RepositorioCSV) Todos() []Pedido {
	var saida []Pedido
	for linha := range strings.Lines(r.arquivo.String()) {
		codigo, resto, _ := strings.Cut(strings.TrimSpace(linha), ",")
		centavos, _ := strconv.Atoi(resto)
		saida = append(saida, Pedido{codigo, centavos})
	}
	return saida
}

func main() {
	opcoes := []RepositorioPedidos{&RepositorioMemoria{}, &RepositorioCSV{}}
	for _, repositorio := range opcoes {
		caso := RegistrarPedido{repositorio}
		fmt.Printf("%T\n", repositorio)
		fmt.Println(caso.Executar("A1", 1250))
		fmt.Println(caso.Executar("B2", 0))
		fmt.Println(caso.Executar("C3", 480))
		fmt.Printf("%+v\n", repositorio.Todos())
	}
}
```

```output
*main.RepositorioMemoria
registrado A1
recusado B2
registrado C3
[{Codigo:A1 Centavos:1250} {Codigo:C3 Centavos:480}]
*main.RepositorioCSV
registrado A1
recusado B2
registrado C3
[{Codigo:A1 Centavos:1250} {Codigo:C3 Centavos:480}]
```

```notes
15 = "A porta é uma interface escrita no vocabulário do caso de uso. Nenhum adaptador declara que a implementa: basta ter os métodos."
22 = "O campo tem o tipo da porta. Nenhum nome de adaptador aparece dentro do caso de uso."
66 = "Só esta linha cita os dois adaptadores. Trocar um pelo outro muda esta linha, mais nada."
```

```python name=trocar_adaptador.py
from dataclasses import dataclass
from typing import Protocol


@dataclass(frozen=True)
class Pedido:
    codigo: str
    centavos: int


# porta: do caso de uso, sem tecnologia nenhuma
class RepositorioPedidos(Protocol):
    def salvar(self, pedido: Pedido) -> None: ...

    def todos(self) -> list[Pedido]: ...


# caso de uso: conhece a porta, nunca o adaptador
class RegistrarPedido:
    def __init__(self, repositorio: RepositorioPedidos) -> None:
        self.repositorio = repositorio

    def executar(self, codigo: str, centavos: int) -> str:
        if centavos <= 0:
            return f"recusado {codigo}"
        self.repositorio.salvar(Pedido(codigo, centavos))
        return f"registrado {codigo}"


# adaptador 1: uma lista em memória
class RepositorioMemoria:
    def __init__(self) -> None:
        self.linhas: list[Pedido] = []

    def salvar(self, pedido: Pedido) -> None:
        self.linhas.append(pedido)

    def todos(self) -> list[Pedido]:
        return self.linhas


# adaptador 2: linhas de texto, como um arquivo guardaria
class RepositorioCsv:
    def __init__(self) -> None:
        self.arquivo = ""

    def salvar(self, pedido: Pedido) -> None:
        self.arquivo += f"{pedido.codigo},{pedido.centavos}\n"

    def todos(self) -> list[Pedido]:
        partes = [linha.split(",") for linha in self.arquivo.splitlines()]
        return [Pedido(codigo, int(centavos)) for codigo, centavos in partes]


opcoes: list[RepositorioPedidos] = [RepositorioMemoria(), RepositorioCsv()]
for repositorio in opcoes:
    caso = RegistrarPedido(repositorio)
    print(type(repositorio).__name__)
    print(caso.executar("A1", 1250))
    print(caso.executar("B2", 0))
    print(caso.executar("C3", 480))
    print(repositorio.todos())
```

```output
RepositorioMemoria
registrado A1
recusado B2
registrado C3
[Pedido(codigo='A1', centavos=1250), Pedido(codigo='C3', centavos=480)]
RepositorioCsv
registrado A1
recusado B2
registrado C3
[Pedido(codigo='A1', centavos=1250), Pedido(codigo='C3', centavos=480)]
```

```notes
12 = "O `Protocol` é a porta, escrita no vocabulário do caso de uso. Os adaptadores não precisam herdar dele."
21 = "O atributo tem o tipo da porta. Nenhum nome de adaptador aparece dentro do caso de uso."
55 = "Só esta linha cita os dois adaptadores. Trocar um pelo outro muda esta linha, mais nada."
```

```typescript name=trocar-adaptador.ts
type Pedido = { codigo: string; centavos: number };

// porta: do caso de uso, sem tecnologia nenhuma
type RepositorioPedidos = {
  salvar(pedido: Pedido): void;
  todos(): Pedido[];
};

// caso de uso: conhece a porta, nunca o adaptador
function registrarPedido(repositorio: RepositorioPedidos) {
  return (codigo: string, centavos: number): string => {
    if (centavos <= 0) return `recusado ${codigo}`;
    repositorio.salvar({ codigo, centavos });
    return `registrado ${codigo}`;
  };
}

// adaptador 1: uma lista em memória
function repositorioMemoria(): RepositorioPedidos {
  const linhas: Pedido[] = [];
  return {
    salvar: (pedido) => void linhas.push(pedido),
    todos: () => linhas,
  };
}

// adaptador 2: linhas de texto, como um arquivo guardaria
function repositorioCsv(): RepositorioPedidos {
  let arquivo = "";
  return {
    salvar: ({ codigo, centavos }) => {
      arquivo += `${codigo},${centavos}\n`;
    },
    todos: () =>
      arquivo.trimEnd().split("\n").filter(Boolean).map((linha) => {
        const [codigo, centavos] = linha.split(",");
        return { codigo, centavos: Number(centavos) };
      }),
  };
}

const opcoes = { memoria: repositorioMemoria(), csv: repositorioCsv() };
for (const [nome, repositorio] of Object.entries(opcoes)) {
  const registrar = registrarPedido(repositorio);
  console.log(nome);
  console.log(registrar("A1", 1250));
  console.log(registrar("B2", 0));
  console.log(registrar("C3", 480));
  console.log(JSON.stringify(repositorio.todos()));
}
```

```output
memoria
registrado A1
recusado B2
registrado C3
[{"codigo":"A1","centavos":1250},{"codigo":"C3","centavos":480}]
csv
registrado A1
recusado B2
registrado C3
[{"codigo":"A1","centavos":1250},{"codigo":"C3","centavos":480}]
```

```notes
4 = "A porta é só um tipo, no vocabulário do caso de uso, e o Node o apaga. Os adaptadores não herdam de nada."
10 = "O parâmetro tem o tipo da porta. Nenhum nome de adaptador aparece dentro do caso de uso."
42 = "Só esta linha cria os dois adaptadores. Trocar um pelo outro muda esta linha, mais nada."
```

```kotlin name=trocar_adaptador.kt
data class Pedido(val codigo: String, val centavos: Int)

// porta: do caso de uso, sem tecnologia nenhuma
interface RepositorioPedidos {
    fun salvar(pedido: Pedido)
    fun todos(): List<Pedido>
}

// caso de uso: conhece a porta, nunca o adaptador
class RegistrarPedido(private val repositorio: RepositorioPedidos) {
    fun executar(codigo: String, centavos: Int): String {
        if (centavos <= 0) return "recusado $codigo"
        repositorio.salvar(Pedido(codigo, centavos))
        return "registrado $codigo"
    }
}

// adaptador 1: uma lista em memória
class RepositorioMemoria : RepositorioPedidos {
    private val linhas = mutableListOf<Pedido>()

    override fun salvar(pedido: Pedido) {
        linhas.add(pedido)
    }

    override fun todos(): List<Pedido> = linhas
}

// adaptador 2: linhas de texto, como um arquivo guardaria
class RepositorioCSV : RepositorioPedidos {
    private val arquivo = StringBuilder()

    override fun salvar(pedido: Pedido) {
        arquivo.append(pedido.codigo).append(',')
            .append(pedido.centavos).append('\n')
    }

    override fun todos(): List<Pedido> =
        arquivo.lines().filter { it.isNotEmpty() }.map { linha ->
            val (codigo, centavos) = linha.split(",")
            Pedido(codigo, centavos.toInt())
        }
}

fun main() {
    for (repositorio in listOf(RepositorioMemoria(), RepositorioCSV())) {
        val caso = RegistrarPedido(repositorio)
        println(repositorio::class.simpleName)
        println(caso.executar("A1", 1250))
        println(caso.executar("B2", 0))
        println(caso.executar("C3", 480))
        println(repositorio.todos())
    }
}
```

```output
RepositorioMemoria
registrado A1
recusado B2
registrado C3
[Pedido(codigo=A1, centavos=1250), Pedido(codigo=C3, centavos=480)]
RepositorioCSV
registrado A1
recusado B2
registrado C3
[Pedido(codigo=A1, centavos=1250), Pedido(codigo=C3, centavos=480)]
```

```notes
4 = "A porta fala a língua do caso de uso: salvar e listar pedidos, nada de arquivo ou SQL."
10 = "O construtor recebe o tipo da porta. Nenhum nome de adaptador aparece dentro do caso de uso."
46 = "Só o ponto de entrada nomeia os dois adaptadores. Trocar um pelo outro muda esta linha e mais nada."
```

## incident-slow-tests.txt

{{quiz:c2-incident-1}}

# Casos de uso no centro

- Um caso de uso é uma coisa que o app faz para um ator: fazer um pedido, cancelá-lo.
- Ele orquestra objetos de domínio por portas e guarda regras da aplicação, não HTTP nem SQL.
- Entrada e saída cruzam a fronteira como dados simples, mapeados na borda.

## idea.md

```md
# Casos de uso no centro
- Um **caso de uso** é uma coisa que o app faz para um ator: fazer um pedido, cancelar um pedido, emitir um reembolso.
- Ele carrega objetos de domínio por portas conduzidas, pede que apliquem as regras e guarda o resultado.
- Ele **não sabe nada** de códigos de status HTTP, JSON, tabelas ou telas.
- Entrada e saída são **dados simples**: um objeto de requisição e um de resposta, não um tipo web nem uma linha de banco.
- **Mapeie na fronteira**: o controller transforma JSON em requisição, o repositório transforma linhas em objetos de domínio.
- Um tipo de framework dentro do caso de uso amarra o centro a esse framework.
```

```panel
kind = "flow"
title = "Um pedido, mapeado em cada borda"
steps = ["controller: JSON vira requisição", "caso de uso: regras", "repositório: objeto vira linha"]
```

## CancelOrder.java

{{quiz:c3-trap-1}}

# Coesão e acoplamento de componentes

- O que muda junto fica no mesmo componente. O que é usado junto deve ser liberado junto.
- Instabilidade mede a facilidade de um componente se mover: dependências de saída sobre todas as dependências.
- Dependa em direção ao estável. Ciclos entre componentes precisam ser quebrados.

## idea.md

```md
# Coesão e acoplamento de componentes
- Um **componente** é uma unidade que você libera: um módulo, uma biblioteca, um pacote.
- **Coesão**: classes que mudam pelo mesmo motivo ficam juntas.
- **Acoplamento**: conte as setas entre componentes. Menos, e apontando para um lado só, é melhor.
- Acoplamento **aferente** (Ca): quantos componentes dependem de mim. **Eferente** (Ce): de quantos eu dependo.
- **Instabilidade** = Ce / (Ca + Ce). Perto de 0: estável, difícil de mover, muitos dependem dele. Perto de 1: livre para mudar.
- Regra: dependa em direção à estabilidade. Regras e abstrações devem ser estáveis; adaptadores podem ser instáveis.
- **Ciclos** entre componentes os tornam uma só unidade: liberar e testar juntos.
```

```notes
6 = "Um componente com 3 dependentes e 1 dependência tem instabilidade 1 / (3 + 1) = 0,25."
```

```panel
kind = "table"
title = "Instabilidade numa loja pequena"
header = ["Componente", "Ca", "Ce", "Instabilidade"]
rows = [
  ["domain", "3", "0", "0"],
  ["use cases", "2", "1", "0.33"],
  ["web adapter", "0", "2", "1"],
]
```

## incident-cycle.txt

{{quiz:c4-incident-1}}

# SOLID sem dogma

- Cada letra previne um bug concreto; diga qual antes de aplicar.
- Aplicada em excesso, cada uma vira indireção que ninguém pede: interfaces de uma implementação só, classes de um método.
- O sinal para aplicar é a dor de mudar ou testar o código, não o desenho bonito.


## idea.md

```md
# Cinco letras, cinco bugs
- **S**, responsabilidade única: uma classe muda por um motivo. Excesso: o fluxo se espalha em dez arquivos.
- **O**, aberto/fechado: caso novo não reescreve o que funciona. Excesso: pontos de extensão que ninguém usa.
- **L**, substituição de Liskov: o subtipo cumpre a promessa do tipo. Excesso: proibir toda herança.
- **I**, segregação de interfaces: ninguém depende do que não usa. Excesso: uma interface por método.
- **D**, inversão de dependência: a regra não conhece o banco. Excesso: interface para tudo, inclusive um record.
```

```go name=idea.md
# Cinco letras, cinco bugs
- **S**, responsabilidade única: um tipo muda por um motivo. Excesso: o fluxo se espalha em dez arquivos.
- **O**, aberto/fechado: caso novo não reescreve o que funciona. Excesso: pontos de extensão que ninguém usa.
- **L**, substituição de Liskov: o subtipo cumpre a promessa do tipo. Excesso: proibir todo embedding. Go não tem herança: quem embute outro tipo e satisfaz a interface promete o mesmo que ela.
- **I**, segregação de interfaces: ninguém depende do que não usa. Excesso: uma interface por método.
- **D**, inversão de dependência: a regra não conhece o banco. Excesso: interface para tudo, inclusive um struct só de dados.
```

```panel
kind = "table"
title = "O bug que cada uma evita"
header = ["Letra", "Bug"]
rows = [
  ["S", "mudar o relatório quebra o cálculo do imposto"],
  ["O", "o tipo novo esquecido num dos vários if"],
  ["L", "o lote que para no meio por uma exceção do subtipo"],
  ["I", "o método obrigatório que só lança exceção"],
  ["D", "a regra que só se testa com o banco ligado"],
]
```

## Substituicao.java

```java
import java.util.*;

public class Substituicao {
    static class Conta {
        protected int saldo = 100;

        void sacar(int v) {
            saldo -= v;
        }
    }

    // herda o tipo, quebra a promessa
    static class Poupanca extends Conta {
        @Override
        void sacar(int v) {
            throw new UnsupportedOperationException(
                "carência");
        }
    }

    static void cobrarTarifa(List<Conta> contas) {
        for (Conta c : contas) {
            c.sacar(10);
            System.out.println("tarifa ok, saldo "
                + c.saldo);
        }
    }

    public static void main(String[] args) {
        try {
            cobrarTarifa(List.of(new Conta(),
                new Poupanca(), new Conta()));
        } catch (UnsupportedOperationException e) {
            System.out.println("lote parou: "
                + e.getMessage());
        }
    }
}
```

```output
tarifa ok, saldo 90
lote parou: carência
```

```notes
16 = "Compila: o tipo diz que sacar existe, e o subtipo responde com exceção."
23 = "A terceira conta nunca é cobrada: o laço morre na segunda."
```

```go name=substituicao.go
package main

import "fmt"

// o contrato: sacar desconta o valor do saldo
type Sacavel interface {
	Sacar(valor int)
	Saldo() int
}

type Conta struct{ saldo int }

func (c *Conta) Sacar(valor int) { c.saldo -= valor }

func (c *Conta) Saldo() int { return c.saldo }

// embute a conta, mas quebra a promessa
type Poupanca struct{ *Conta }

func (Poupanca) Sacar(valor int) {
	panic("carência")
}

func cobrarTarifa(contas []Sacavel) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println("lote parou:", r)
		}
	}()
	for _, c := range contas {
		c.Sacar(10)
		fmt.Println("tarifa ok, saldo", c.Saldo())
	}
}

func main() {
	cobrarTarifa([]Sacavel{
		&Conta{100},
		Poupanca{&Conta{100}},
		&Conta{100},
	})
}
```

```output
tarifa ok, saldo 90
lote parou: carência
```

```notes
18 = "Go não tem herança: o tipo embute a conta e ganha os métodos dela."
20 = "A assinatura é a mesma, então compila e satisfaz a interface, e o método responde com `panic`."
40 = "A terceira conta nunca é cobrada: o laço morre na segunda."
```

```python name=substituicao.py
class Conta:
    def __init__(self) -> None:
        self.saldo = 100

    def sacar(self, valor: int) -> None:
        self.saldo -= valor


# herda o tipo, quebra a promessa
class Poupanca(Conta):
    def sacar(self, valor: int) -> None:
        raise NotImplementedError("carência")


def cobrar_tarifa(contas: list[Conta]) -> None:
    for conta in contas:
        conta.sacar(10)
        print(f"tarifa ok, saldo {conta.saldo}")


try:
    cobrar_tarifa([Conta(), Poupanca(), Conta()])
except NotImplementedError as erro:
    print(f"lote parou: {erro}")
```

```output
tarifa ok, saldo 90
lote parou: carência
```

```notes
12 = "A assinatura é a mesma, então o verificador de tipos aceita, e o subtipo responde com exceção."
17 = "A terceira conta nunca é cobrada: o laço morre na segunda."
```

```typescript name=substituicao.ts
class Conta {
  saldo = 100;

  sacar(valor: number): void {
    this.saldo -= valor;
  }
}

// herda o tipo, quebra a promessa
class Poupanca extends Conta {
  sacar(valor: number): void {
    throw new Error("carência");
  }
}

function cobrarTarifa(contas: Conta[]): void {
  for (const conta of contas) {
    conta.sacar(10);
    console.log(`tarifa ok, saldo ${conta.saldo}`);
  }
}

try {
  cobrarTarifa([new Conta(), new Poupanca(), new Conta()]);
} catch (erro) {
  if (!(erro instanceof Error)) throw erro;
  console.log(`lote parou: ${erro.message}`);
}
```

```output
tarifa ok, saldo 90
lote parou: carência
```

```notes
12 = "A assinatura é a mesma, então o verificador de tipos aceita, e o subtipo responde com exceção."
24 = "A terceira conta nunca é cobrada: o laço morre na segunda."
```

```kotlin name=substituicao.kt
// open: sem isso, o Kotlin não deixa herdar nem sobrescrever
open class Conta {
    var saldo = 100
        protected set

    open fun sacar(v: Int) {
        saldo -= v
    }
}

// herda o tipo, quebra a promessa
class Poupanca : Conta() {
    override fun sacar(v: Int) {
        throw UnsupportedOperationException("carência")
    }
}

fun cobrarTarifa(contas: List<Conta>) {
    for (c in contas) {
        c.sacar(10)
        println("tarifa ok, saldo ${c.saldo}")
    }
}

fun main() {
    try {
        cobrarTarifa(listOf(Conta(), Poupanca(), Conta()))
    } catch (e: UnsupportedOperationException) {
        println("lote parou: ${e.message}")
    }
}
```

```output
tarifa ok, saldo 90
lote parou: carência
```

```notes
2 = "No Kotlin, classes e funções são finais se não tiverem `open`. Abri-las permite a subclasse, mas o compilador continua sem conferir se ela cumpre a promessa."
14 = "Compila: o tipo diz que sacar existe, e o subtipo responde com uma exceção."
20 = "A terceira conta nunca é cobrada: o laço morre na segunda."
```

## armadilha-solid.java

{{quiz:c5-trap-1}}

# Mais fundo: manter a regra, e o seu preço

- Vigie a regra com uma fitness function, como em Características de arquitetura, ou ela vai erodir.
- O preço é código de mapeamento e indireção. Uma tela de CRUD fina pode não compensar.
- Limpa, hexagonal e cebola são a mesma ideia com desenhos diferentes.
- Um vocabulário de tipos de acoplamento e de connascence dá nome ao que você está cortando.

## idea.md

```md
# Manter a regra, e o seu preço
- Uma regra num documento erode. Transforme-a numa **verificação**: um teste que falha quando um pacote interno importa um externo.
- O preço: mapeadores, classes de requisição e resposta, mais uma interface por dependência.
- Vale quando as regras são ricas, duradouras e pedem testes rápidos sem banco.
- Não vale para uma tela de CRUD fina: um registro vai da tabela ao JSON e volta.
- **Limpa**, **hexagonal** e **cebola** desenham a mesma regra com figuras diferentes.
- Um estilo **em camadas** também pode seguir a regra, se a camada de dados depender de uma interface que a de negócio possui.
```

```notes
2 = "Veja Características de arquitetura, capítulo 4, para fitness functions."
```

## coupling.md

```md
# Tipos de acoplamento
- **Ocultação de informação**: um componente mostra uma superfície pequena e guarda o interior em privado. Menos exposto, menos a quebrar.
- Acoplamento de **domínio**: A chama B porque B é dono de um passo do negócio. Normal e desejado.
- Acoplamento **pass-through**: A manda a B um dado que só um terceiro usa. B passa a depender de um formato que nunca lê.
- Acoplamento **comum**: componentes dividem uma coisa mutável, como uma tabela de configurações.
- Acoplamento de **conteúdo**: A mexe no interior de B, como nas tabelas privadas dele.
- **Connascence**: duas peças são connascentes quando mudar uma obriga a mudar a outra.
- Formas fracas: o mesmo nome ou tipo. Formas fortes: a mesma posição numa lista, o mesmo significado de um valor mágico.
- Reduza a força e mantenha as formas fortes perto uma da outra.
```

```panel
kind = "table"
title = "Quatro tipos de acoplamento"
header = ["Tipo", "Exemplo", "Risco"]
rows = [
  ["domínio", "pedidos pede a preços um total", "esperado"],
  ["pass-through", "um objeto de cupom viaja pelo frete até a cobrança", "o frete quebra quando o cupom muda"],
  ["comum", "duas partes escrevem numa tabela de configurações", "qualquer uma pode quebrar a outra"],
  ["conteúdo", "um relatório lê as tabelas privadas de outra parte", "uma renomeação quebra o relatório"],
]
```

## incident-crud.txt

{{quiz:c5-incident-1}}
