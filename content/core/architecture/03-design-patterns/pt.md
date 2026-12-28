+++
title = "Padrões de projeto"
npc = "Ourives Galdino"
hello = [
  "Cada joia tem seu molde. Não derreto o anel para fazer um brinco.",
  "Encomenda nova das ilhas? Molde novo. Os antigos ficam quietos na gaveta.",
]
after = "Escolha o molde pelo que mais muda. E nada de buscar ferramenta no meio do serviço."

[techniques.class-per-case]
name = "Uma classe por caso"
desc = "Strategy: cada caso implementa a mesma interface, e caso novo é classe nova, sem editar as que já funcionam."

[techniques.sealed-operations]
name = "Tipos fechados para operações"
desc = "Tipos fixos e operações crescendo: um conjunto fechado de tipos e um switch sobre eles (em Java, sealed interface com switch de padrões, e o compilador acusa o tipo esquecido)."

[techniques.constructor-injection]
name = "Dependência no construtor"
desc = "A dependência entra pelo construtor, à vista na assinatura; nada de buscá-la no meio do método (em Spring, bean faltando derruba a subida, e getBean() fica de fora; um ObjectProvider injetado continua valendo)."
+++

# Uma classe por caso

- Quando o mesmo if por tipo se repete em vários lugares, cada caso vira uma classe da mesma interface.
- No Spring, um @Component a mais entra na List injetada, e o que funciona não é tocado; esquecer um método vira erro de compilação.
- Com um ou dois casos estáveis, fico no if.

## ideia.md

```md
# Uma classe por caso
O `if (meio.equals("PIX"))` começou com 3 ramos. Hoje tem 12, espalhados por 5 services.
Cada meio novo edita todos os lugares: taxa, estorno, conciliação. Esquecer um compila.
O app de mapas tem um calculador por modo. A patinete entra como mais um.
**Strategy**: cada caso é uma classe da mesma interface, e o código só pergunta ao objeto.
Caso novo é classe nova, sem editar o que funciona: o **princípio aberto-fechado**.
No Spring, cada caso é um `@Component`, e o service recebe `List<Interface>` no construtor.
```

```notes
5 = "O Comparator que você passa ao sort é um Strategy de um método só."
6 = "Padrão é ferramenta, não meta: cada interface e fábrica é mais um arquivo para seguir. Só se paga quando o mesmo if já se repete em vários lugares."
```

```ruby name=ideia.md
# Uma classe por caso
O `if meio == "PIX"` começou com 3 ramos. Hoje tem 12, espalhados por 5 services.
Cada meio novo edita todos os lugares: taxa, estorno, conciliação. Esquecer um passa despercebido até aquele caminho rodar.
O app de mapas tem um calculador por modo. A patinete entra como mais um.
**Strategy**: cada caso é uma classe que responde aos mesmos métodos, e o código só pergunta ao objeto.
Caso novo é classe nova, sem editar o que funciona: o **princípio aberto-fechado**.
Em Ruby você não declara interface: basta o objeto responder à chamada (duck typing). A lista é montada uma vez, na subida.
```

```notes
5 = "O bloco que você passa ao `sort_by` é um Strategy de um método só."
6 = "Padrão é ferramenta, não meta: cada classe é mais um arquivo para seguir. Só se paga quando o mesmo if já se repete em vários lugares."
```

```panel
kind = "table"
title = "Chegou o Pix parcelado"
caption = "Os 3 lugares: cobrança, estorno e conciliação."
header = ["", "if espalhado", "Strategy"]
rows = [
  ["arquivos existentes editados", "3", "0"],
  ["esqueceu um lugar", "compila; erro na conciliação das 3h", "não compila"],
]
```

```panel
kind = "text"
track = "ruby"
title = "Em Ruby"
lines = [
  "Nada é compilado antes: uma classe sem um método só levanta NoMethodError quando alguém o chama.",
  "Um teste que chama todo método de toda classe faz aqui o papel do compilador.",
]
```

## armadilha.java

{{quiz:c1-trap-1}}

## Estrategia.java

```java
import java.util.*;
import java.util.stream.Collectors;

public class Estrategia {
    interface Meio {
        String codigo();
        long taxa(long centavos);
    }
    record Pix() implements Meio {
        public String codigo() { return "PIX"; }
        public long taxa(long v) { return 0; }
    }
    record Boleto() implements Meio {
        public String codigo() { return "BOLETO"; }
        public long taxa(long v) { return 350; }
    }
    record Cartao() implements Meio {
        public String codigo() { return "CARTAO"; }
        public long taxa(long v) {
            return v * 299 / 10_000;   // 2,99%
        }
    }
    // meio novo: uma classe nova, nada mais muda
    record PixParcelado(int n) implements Meio {
        public String codigo() { return "PIX_3X"; }
        public long taxa(long v) {
            return v * 149 / 10_000 * n;   // 1,49%
        }
    }

    // escolhe o meio pelo código
    static class Pagamentos {
        final Map<String, Meio> porCodigo;
        // no Spring: List<Meio> com os @Component
        Pagamentos(List<Meio> meios) {
            porCodigo = meios.stream()
                .collect(Collectors.toMap(
                    Meio::codigo, m -> m,
                    (a, b) -> {
                        throw new IllegalStateException(
                            "código repetido: "
                            + a.codigo());
                    },
                    LinkedHashMap::new));
        }
    }

    public static void main(String[] args) {
        var p = new Pagamentos(List.of(new Pix(),
            new Boleto(), new Cartao(),
            new PixParcelado(3)));
        long pedido = 25_000;   // R$ 250,00
        for (Meio m : p.porCodigo.values()) {
            long t = m.taxa(pedido);
            System.out.printf("%-7s taxa R$ %d,%02d%n",
                m.codigo(), t / 100, t % 100);
        }
        try {
            new Pagamentos(
                List.of(new Pix(), new Pix()));
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage());
        }
    }
}
```

```output
PIX     taxa R$ 0,00
BOLETO  taxa R$ 3,50
CARTAO  taxa R$ 7,47
PIX_3X  taxa R$ 11,16
código repetido: PIX
```

```notes
34 = "O Spring injeta todos os beans que implementam a interface; o meio novo entra só por existir."
39 = "Sem o merge, o toMap já lança IllegalStateException com chave duplicada; o merge só deixa a mensagem clara. Falha na subida, não às 3h."
```

```kotlin name=estrategia.kt
interface Meio {
    val codigo: String
    fun taxa(centavos: Long): Long
}

object Pix : Meio {
    override val codigo = "PIX"
    override fun taxa(centavos: Long) = 0L
}

object Boleto : Meio {
    override val codigo = "BOLETO"
    override fun taxa(centavos: Long) = 350L
}

object Cartao : Meio {
    override val codigo = "CARTAO"
    override fun taxa(centavos: Long) =
        centavos * 299 / 10_000 // 2,99%
}

// meio novo: uma classe nova, nada mais muda
class PixParcelado(private val n: Int) : Meio {
    override val codigo = "PIX_3X"
    override fun taxa(centavos: Long) =
        centavos * 149 / 10_000 * n // 1,49%
}

// escolhe o meio pelo código
class Pagamentos(meios: List<Meio>) {
    val porCodigo: Map<String, Meio> = buildMap {
        for (m in meios) {
            val antigo = put(m.codigo, m)
            check(antigo == null) { "código repetido: ${m.codigo}" }
        }
    }
}

fun main() {
    val p = Pagamentos(
        listOf(Pix, Boleto, Cartao, PixParcelado(3)))
    val pedido = 25_000L // R$ 250,00
    for (m in p.porCodigo.values) {
        val t = m.taxa(pedido)
        println("%-7s taxa R$ %d,%02d".format(
            m.codigo, t / 100, t % 100))
    }
    try {
        Pagamentos(listOf(Pix, Pix))
    } catch (e: IllegalStateException) {
        println(e.message)
    }
}
```

```output
PIX     taxa R$ 0,00
BOLETO  taxa R$ 3,50
CARTAO  taxa R$ 7,47
PIX_3X  taxa R$ 11,16
código repetido: PIX
```

```notes
30 = "Aqui não há contêiner: quem monta a aplicação passa a lista; meio novo é um item a mais nela."
33 = "`associateBy` ficaria calado com o último; o `put` devolve o valor anterior, então a duplicata falha na subida, não às 3h."
```

```python name=estrategia.py
from typing import Protocol


class Meio(Protocol):
    codigo: str

    def taxa(self, centavos: int) -> int: ...


class Pix:
    codigo = "PIX"

    def taxa(self, centavos: int) -> int:
        return 0


class Boleto:
    codigo = "BOLETO"

    def taxa(self, centavos: int) -> int:
        return 350


class Cartao:
    codigo = "CARTAO"

    def taxa(self, centavos: int) -> int:
        return centavos * 299 // 10_000  # 2,99%


# meio novo: uma classe nova, nada mais muda
class PixParcelado:
    codigo = "PIX_3X"

    def __init__(self, n: int) -> None:
        self.n = n

    def taxa(self, centavos: int) -> int:
        return centavos * 149 // 10_000 * self.n


# escolhe o meio pelo código
class Pagamentos:
    # a lista vem de quem monta a aplicação
    def __init__(self, meios: list[Meio]) -> None:
        self.por_codigo: dict[str, Meio] = {}
        for m in meios:
            if m.codigo in self.por_codigo:
                raise ValueError(f"código repetido: {m.codigo}")
            self.por_codigo[m.codigo] = m


p = Pagamentos([Pix(), Boleto(), Cartao(), PixParcelado(3)])
pedido = 25_000  # R$ 250,00
for m in p.por_codigo.values():
    reais, centavos = divmod(m.taxa(pedido), 100)
    print(f"{m.codigo:<7} taxa R$ {reais},{centavos:02}")
try:
    Pagamentos([Pix(), Pix()])
except ValueError as e:
    print(e)
```

```output
PIX     taxa R$ 0,00
BOLETO  taxa R$ 3,50
CARTAO  taxa R$ 7,47
PIX_3X  taxa R$ 11,16
código repetido: PIX
```

```notes
48 = "Atribuir a uma chave de `dict` que já existe troca o valor sem erro nenhum: sem esta checagem, o segundo venceria em silêncio."
53 = "Aqui não há contêiner: quem monta a aplicação passa a lista; meio novo é um item a mais nela."
```

```typescript name=estrategia.ts
interface Meio {
  readonly codigo: string;
  taxa(centavos: number): number;
}
class Pix implements Meio {
  readonly codigo = "PIX";
  taxa(): number { return 0; }
}
class Boleto implements Meio {
  readonly codigo = "BOLETO";
  taxa(): number { return 350; }
}
class Cartao implements Meio {
  readonly codigo = "CARTAO";
  taxa(v: number): number {
    return Math.floor((v * 299) / 10_000); // 2,99%
  }
}
// meio novo: uma classe nova, nada mais muda
class PixParcelado implements Meio {
  readonly codigo = "PIX_3X";
  readonly n: number;
  constructor(n: number) { this.n = n; }
  taxa(v: number): number {
    return Math.floor((v * 149) / 10_000) * this.n;
  }
}

// escolhe o meio pelo código
class Pagamentos {
  readonly porCodigo = new Map<string, Meio>();
  // a lista vem de quem monta a aplicação
  constructor(meios: Meio[]) {
    for (const m of meios) {
      if (this.porCodigo.has(m.codigo))
        throw new Error("código repetido: " + m.codigo);
      this.porCodigo.set(m.codigo, m);
    }
  }
}

const p = new Pagamentos([new Pix(), new Boleto(),
  new Cartao(), new PixParcelado(3)]);
const pedido = 25_000; // R$ 250,00
for (const m of p.porCodigo.values()) {
  const t = m.taxa(pedido);
  const centavos = String(t % 100).padStart(2, "0");
  console.log(m.codigo.padEnd(7),
    `taxa R$ ${Math.floor(t / 100)},${centavos}`);
}
try {
  new Pagamentos([new Pix(), new Pix()]);
} catch (e) {
  console.log((e as Error).message);
}
```

```output
PIX     taxa R$ 0,00
BOLETO  taxa R$ 3,50
CARTAO  taxa R$ 7,47
PIX_3X  taxa R$ 11,16
código repetido: PIX
```

```notes
33 = "Aqui não há contêiner: quem monta a aplicação passa a lista; meio novo é um item a mais nela."
36 = "`Map.set` numa chave que já existe troca o valor sem erro nenhum: sem esta checagem, o segundo venceria em silêncio."
```

```go name=estrategia.go
package main

import "fmt"

type Meio interface {
	Codigo() string
	Taxa(centavos int64) int64
}

type Pix struct{}

func (Pix) Codigo() string   { return "PIX" }
func (Pix) Taxa(int64) int64 { return 0 }

type Boleto struct{}

func (Boleto) Codigo() string   { return "BOLETO" }
func (Boleto) Taxa(int64) int64 { return 350 }

type Cartao struct{}

func (Cartao) Codigo() string     { return "CARTAO" }
func (Cartao) Taxa(v int64) int64 { return v * 299 / 10_000 } // 2,99%

// meio novo: um tipo novo, nada mais muda
type PixParcelado struct{ N int64 }

func (PixParcelado) Codigo() string { return "PIX_3X" }
func (p PixParcelado) Taxa(v int64) int64 {
	return v * 149 / 10_000 * p.N // 1,49%
}

// escolhe o meio pelo código
func NovosPagamentos(meios ...Meio) (map[string]Meio, error) {
	porCodigo := map[string]Meio{}
	for _, m := range meios {
		if _, usado := porCodigo[m.Codigo()]; usado {
			return nil, fmt.Errorf("código repetido: %s", m.Codigo())
		}
		porCodigo[m.Codigo()] = m
	}
	return porCodigo, nil
}

func main() {
	meios := []Meio{Pix{}, Boleto{}, Cartao{}, PixParcelado{3}}
	porCodigo, err := NovosPagamentos(meios...)
	if err != nil {
		panic(err)
	}
	const pedido = 25_000 // R$ 250,00
	for _, m := range meios {
		t := porCodigo[m.Codigo()].Taxa(pedido)
		fmt.Printf("%-7s taxa R$ %d,%02d\n", m.Codigo(), t/100, t%100)
	}
	if _, err := NovosPagamentos(Pix{}, Pix{}); err != nil {
		fmt.Println(err)
	}
}
```

```output
PIX     taxa R$ 0,00
BOLETO  taxa R$ 3,50
CARTAO  taxa R$ 7,47
PIX_3X  taxa R$ 11,16
código repetido: PIX
```

```notes
46 = "O Go não junta implementações sozinho: o tipo novo também precisa entrar nesta lista."
37 = "Escrever num map com chave repetida sobrescreve calado; sem esta checagem, o erro não aparece na subida."
```

```csharp name=estrategia.cs
using System.Globalization;

// no ASP.NET Core: um registro por classe, e o
// construtor recebe um IEnumerable com todos
var p = new Pagamentos([new Pix(), new Boleto(),
    new Cartao(), new PixParcelado(3)]);
var cultura = CultureInfo.GetCultureInfo("pt-BR");
long pedido = 25_000;   // R$ 250,00
foreach (var m in p.PorCodigo.Values)
{
    var t = m.Taxa(pedido) / 100m;
    Console.WriteLine(string.Create(cultura, $"{m.Codigo,-7} taxa R$ {t:F2}"));
}
try
{
    _ = new Pagamentos([new Pix(), new Pix()]);
}
catch (ArgumentException)
{
    Console.WriteLine("código repetido: PIX");
}

interface IMeio
{
    string Codigo { get; }
    long Taxa(long centavos);
}
sealed class Pix : IMeio
{
    public string Codigo => "PIX";
    public long Taxa(long v) => 0;
}
sealed class Boleto : IMeio
{
    public string Codigo => "BOLETO";
    public long Taxa(long v) => 350;
}
sealed class Cartao : IMeio
{
    public string Codigo => "CARTAO";
    public long Taxa(long v) => v * 299 / 10_000;   // 2,99%
}
// meio novo: uma classe nova, nada mais muda
sealed class PixParcelado(int n) : IMeio
{
    public string Codigo => "PIX_3X";
    public long Taxa(long v) => v * 149 / 10_000 * n;   // 1,49%
}

// escolhe o meio pelo código
sealed class Pagamentos(IEnumerable<IMeio> meios)
{
    public Dictionary<string, IMeio> PorCodigo { get; } =
        meios.ToDictionary(m => m.Codigo);
}
```

```output
PIX     taxa R$ 0,00
BOLETO  taxa R$ 3,50
CARTAO  taxa R$ 7,47
PIX_3X  taxa R$ 11,16
código repetido: PIX
```

```notes
5 = "No app, `services.AddSingleton<IMeio, Pix>()` e os outros substituem essa lista; o construtor continua igual."
54 = "`ToDictionary` lança `ArgumentException` em chave repetida: a falha aparece assim que o `Pagamentos` é montado."
```

```ruby name=estrategia.rb
class Pix
  def codigo = "PIX"

  def taxa(_centavos) = 0
end

class Boleto
  def codigo = "BOLETO"

  def taxa(_centavos) = 350
end

class Cartao
  def codigo = "CARTAO"

  # 2,99%
  def taxa(centavos) = centavos * 299 / 10_000
end

# meio novo: uma classe nova, nada mais muda
class PixParcelado
  def initialize(vezes) = @vezes = vezes

  def codigo = "PIX_3X"

  # 1,49%
  def taxa(centavos) = centavos * 149 / 10_000 * @vezes
end

# escolhe o meio pelo código
class Pagamentos
  attr_reader :por_codigo

  # a lista vem de quem monta a aplicação
  def initialize(meios)
    @por_codigo = {}
    meios.each do |m|
      raise ArgumentError, "código repetido: #{m.codigo}" if @por_codigo[m.codigo]

      @por_codigo[m.codigo] = m
    end
  end
end

pagamentos = Pagamentos.new([Pix.new, Boleto.new, Cartao.new,
                             PixParcelado.new(3)])
pedido = 25_000 # R$ 250,00
pagamentos.por_codigo.each_value do |m|
  reais, centavos = m.taxa(pedido).divmod(100)
  puts "#{m.codigo.ljust(7)} taxa R$ #{reais},#{format("%02d", centavos)}"
end
begin
  Pagamentos.new([Pix.new, Pix.new])
rescue ArgumentError => e
  puts e.message
end
```

```output
PIX     taxa R$ 0,00
BOLETO  taxa R$ 3,50
CARTAO  taxa R$ 7,47
PIX_3X  taxa R$ 11,16
código repetido: PIX
```

```notes
35 = "Sem contêiner aqui: quem monta a aplicação passa a lista; meio novo é um item a mais nela."
38 = "Gravar numa chave de Hash que já existe troca o valor sem erro: sem este teste, o segundo venceria calado."
```

# Escolher pelo eixo que muda

- Strategy facilita acrescentar tipos; switch sobre tipos selados facilita acrescentar operações.
- Escolho pelo eixo que mais muda.
- Sem default, tipo novo em permits quebra a compilação onde falta tratar.

## ideia.md

```md
# Dois eixos: tipos e operações
Strategy barateia **tipo novo**, mas **operação nova** edita todas as classes.
`sealed interface` + switch de padrões (Java 21) faz o inverso: operação nova é um método, num lugar só.
Tipos fixos por regulação e operação nova toda semana (relatório, imposto, exportação)? sealed.
**Escolha pelo eixo que mais muda.**
```

```ruby name=ideia.md
# Dois eixos: tipos e operações
Strategy barateia **tipo novo**, mas **operação nova** edita todas as classes.
Tipos `Data` + `case/in` fazem o inverso: operação nova é um método, num lugar só.
Ruby não confere a cobertura antes: sem `else`, um tipo esquecido levanta `NoMatchingPatternError` quando chega àquela linha.
Tipos fixos por regulação e operação nova toda semana (relatório, imposto, exportação)? `case/in`.
**Escolha pelo eixo que mais muda.**
```

```panel
kind = "table"
title = "Quanto custa cada mudança"
caption = "O if-else comum não tem nenhuma das duas garantias."
header = ["Mudança", "Strategy", "sealed + switch"]
rows = [
  ["tipo novo", "1 classe nova", "todo switch muda (o compilador aponta)"],
  ["operação nova", "toda classe muda", "1 método novo"],
]
```

## Impostos.java

```java
import java.util.List;

public class Impostos {
    sealed interface Pagamento
        permits Pix, Boleto, Cartao {}
    record Pix(long v) implements Pagamento {}
    record Boleto(long v) implements Pagamento {}
    record Cartao(long v) implements Pagamento {}

    // alíquotas ilustrativas, em centavos
    static long imposto(Pagamento p) {
        return switch (p) {
            case Pix x -> 0;
            case Boleto b -> b.v() * 2 / 100;
            case Cartao c -> c.v() * 5 / 100;
        };
    }

    // operação nova: um método, nenhum record muda
    static int diasParaCompensar(Pagamento p) {
        return switch (p) {
            case Pix x -> 0;
            case Boleto b -> 2;
            case Cartao c -> 30;
        };
    }

    public static void main(String[] args) {
        List<Pagamento> ps = List.of(new Pix(10_000),
            new Boleto(10_000), new Cartao(10_000));
        for (Pagamento p : ps)
            System.out.printf(
                "%-6s imposto %3d dias %d%n",
                p.getClass().getSimpleName(),
                imposto(p), diasParaCompensar(p));
    }
}
```

```output
Pix    imposto   0 dias 0
Boleto imposto 200 dias 2
Cartao imposto 500 dias 30
```

```notes
12 = "Sem default. Acrescente Debito em permits e o javac acusa: the switch expression does not cover all possible input values."
19 = "Com Strategy, esta operação seria um método novo na interface e em cada uma das classes."
```

```kotlin name=impostos.kt
sealed interface Pagamento { val v: Long }
data class Pix(override val v: Long) : Pagamento
data class Boleto(override val v: Long) : Pagamento
data class Cartao(override val v: Long) : Pagamento

// alíquotas ilustrativas, em centavos
fun imposto(p: Pagamento): Long = when (p) {
    is Pix -> 0
    is Boleto -> p.v * 2 / 100
    is Cartao -> p.v * 5 / 100
}

// operação nova: uma função, nenhuma classe muda
fun diasParaCompensar(p: Pagamento): Int = when (p) {
    is Pix -> 0
    is Boleto -> 2
    is Cartao -> 30
}

fun main() {
    val ps = listOf(Pix(10_000), Boleto(10_000), Cartao(10_000))
    for (p in ps) {
        println("%-6s imposto %3d dias %d".format(
            p::class.simpleName, imposto(p), diasParaCompensar(p)))
    }
}
```

```output
Pix    imposto   0 dias 0
Boleto imposto 200 dias 2
Cartao imposto 500 dias 30
```

```notes
7 = "Sem `else`. Acrescente uma subclasse `Debito` e o compilador acusa este `when` até ele tratá-la."
14 = "Com Strategy, esta operação seria um método novo na interface e em cada uma das classes."
```

```python name=impostos.py
from dataclasses import dataclass


@dataclass
class Pix:
    v: int


@dataclass
class Boleto:
    v: int


@dataclass
class Cartao:
    v: int


Pagamento = Pix | Boleto | Cartao


# alíquotas ilustrativas, em centavos
def imposto(p: Pagamento) -> int:
    match p:
        case Pix():
            return 0
        case Boleto(v):
            return v * 2 // 100
        case Cartao(v):
            return v * 5 // 100


# operação nova: uma função, nenhum tipo muda
def dias_para_compensar(p: Pagamento) -> int:
    match p:
        case Pix():
            return 0
        case Boleto():
            return 2
        case Cartao():
            return 30


ps: list[Pagamento] = [Pix(10_000), Boleto(10_000), Cartao(10_000)]
for p in ps:
    nome = type(p).__name__
    print(f"{nome:<6} imposto {imposto(p):>3} dias {dias_para_compensar(p)}")
```

```output
Pix    imposto   0 dias 0
Boleto imposto 200 dias 2
Cartao imposto 500 dias 30
```

```notes
24 = "Sem `case _`. Acrescente `Debito` a `Pagamento` e o `mypy --strict` acusa: `Missing return statement`."
34 = "Com Strategy, esta operação seria um método novo no protocolo e em cada uma das classes."
```

```typescript name=impostos.ts
type Pagamento =
  | { tipo: "Pix"; v: number }
  | { tipo: "Boleto"; v: number }
  | { tipo: "Cartao"; v: number };

// alíquotas ilustrativas, em centavos
function imposto(p: Pagamento): number {
  switch (p.tipo) {
    case "Pix": return 0;
    case "Boleto": return Math.floor((p.v * 2) / 100);
    case "Cartao": return Math.floor((p.v * 5) / 100);
  }
}

// operação nova: uma função, nenhum tipo muda
function diasParaCompensar(p: Pagamento): number {
  switch (p.tipo) {
    case "Pix": return 0;
    case "Boleto": return 2;
    case "Cartao": return 30;
  }
}

const ps: Pagamento[] = [
  { tipo: "Pix", v: 10_000 },
  { tipo: "Boleto", v: 10_000 },
  { tipo: "Cartao", v: 10_000 },
];
for (const p of ps) {
  const i = String(imposto(p)).padStart(3);
  console.log(
    `${p.tipo.padEnd(6)} imposto ${i} dias ${diasParaCompensar(p)}`);
}
```

```output
Pix    imposto   0 dias 0
Boleto imposto 200 dias 2
Cartao imposto 500 dias 30
```

```notes
8 = "Sem `default`. Acrescente `Debito` a `Pagamento` e o `tsc` acusa: `Function lacks ending return statement and return type does not include 'undefined'.`"
16 = "Com Strategy, esta operação seria um método novo na interface e em cada uma das classes."
```

```go name=impostos.go
package main

import "fmt"

type Pagamento interface{ Aceitar(Operacao) }

// um método por tipo: a operação precisa tratar todos
type Operacao interface {
	Pix(Pix)
	Boleto(Boleto)
	Cartao(Cartao)
}

type Pix struct{ V int64 }
type Boleto struct{ V int64 }
type Cartao struct{ V int64 }

func (p Pix) Aceitar(o Operacao)    { o.Pix(p) }
func (b Boleto) Aceitar(o Operacao) { o.Boleto(b) }
func (c Cartao) Aceitar(o Operacao) { o.Cartao(c) }

// alíquotas ilustrativas, em centavos
type Imposto struct{ Centavos int64 }

func (i *Imposto) Pix(Pix)         { i.Centavos = 0 }
func (i *Imposto) Boleto(b Boleto) { i.Centavos = b.V * 2 / 100 }
func (i *Imposto) Cartao(c Cartao) { i.Centavos = c.V * 5 / 100 }

// operação nova: um tipo novo, nenhum pagamento muda
type DiasParaCompensar struct{ Dias int }

func (d *DiasParaCompensar) Pix(Pix)       { d.Dias = 0 }
func (d *DiasParaCompensar) Boleto(Boleto) { d.Dias = 2 }
func (d *DiasParaCompensar) Cartao(Cartao) { d.Dias = 30 }

func main() {
	ps := []Pagamento{Pix{10_000}, Boleto{10_000}, Cartao{10_000}}
	for _, p := range ps {
		var i Imposto
		var d DiasParaCompensar
		p.Aceitar(&i)
		p.Aceitar(&d)
		fmt.Printf("%-11s imposto %3d dias %d\n",
			fmt.Sprintf("%T", p), i.Centavos, d.Dias)
	}
}
```

```output
main.Pix    imposto   0 dias 0
main.Boleto imposto 200 dias 2
main.Cartao imposto 500 dias 30
```

```notes
8 = "Acrescente Debito: o Aceitar dele exige um método novo aqui, e toda operação para de compilar até ter o seu. Um type switch comum compilaria."
30 = "Com Strategy, esta operação seria um método novo na interface e em cada um dos tipos."
```

```csharp name=impostos.cs
Pagamento[] ps = [new Pix(10_000), new Boleto(10_000), new Cartao(10_000)];
foreach (var p in ps)
{
    Console.WriteLine($"{Nome(p),-6} imposto {Imposto(p),3} dias {DiasParaCompensar(p)}");
}

// alíquotas ilustrativas, em centavos
static long Imposto(Pagamento p) => p switch
{
    Pix => 0,
    Boleto b => b.V * 2 / 100,
    Cartao c => c.V * 5 / 100,
};

// operação nova: um método, nenhum record muda
static int DiasParaCompensar(Pagamento p) => p switch
{
    Pix => 0,
    Boleto => 2,
    Cartao => 30,
};

static string Nome(Pagamento p) => p switch
{
    Pix => "Pix",
    Boleto => "Boleto",
    Cartao => "Cartao",
};

record Pix(long V);
record Boleto(long V);
record Cartao(long V);
union Pagamento(Pix, Boleto, Cartao);
```

```output
Pix    imposto   0 dias 0
Boleto imposto 200 dias 2
Cartao imposto 500 dias 30
```

```notes
12 = "Sem braço `_`. Ponha `Debito` na union e o compilador avisa com CS8509 nesse switch."
16 = "Com Strategy, essa operação seria um membro novo na interface e em cada uma das classes."
```

```ruby name=impostos.rb
Pix = Data.define(:centavos)
Boleto = Data.define(:centavos)
Cartao = Data.define(:centavos)

# alíquotas ilustrativas, em centavos
def imposto(pagamento)
  case pagamento
  in Pix then 0
  in Boleto(centavos:) then centavos * 2 / 100
  in Cartao(centavos:) then centavos * 5 / 100
  end
end

# operação nova: um método, nenhum tipo muda
def dias_para_compensar(pagamento)
  case pagamento
  in Pix then 0
  in Boleto then 2
  in Cartao then 30
  end
end

[Pix.new(10_000), Boleto.new(10_000), Cartao.new(10_000)].each do |p|
  dias = dias_para_compensar(p)
  puts "#{p.class.name.ljust(6)} imposto #{format("%3d", imposto(p))} dias #{dias}"
end
```

```output
Pix    imposto   0 dias 0
Boleto imposto 200 dias 2
Cartao imposto 500 dias 30
```

```notes
7 = "Sem `else`: passe a `imposto` um tipo que ele não lista e o `case/in` levanta `NoMatchingPatternError`."
15 = "Com Strategy, essa operação seria um método novo em cada uma das classes."
```

```panel
kind = "list"
track = "java"
title = "Experimente"
items = [
  "Apague `case Cartao c -> 30;` e rode: `Impostos.java:21: error: the switch expression does not cover all possible input values`.",
  "Com `default` ou `case Pagamento p`, o tipo novo passa calado.",
]
```

```panel
kind = "list"
track = "kotlin"
title = "Experimente"
items = [
  "Apague `is Cartao -> p.v * 5 / 100` de `imposto` e compile: `impostos.kt:7:35: error: 'when' expression must be exhaustive. Add the 'is Cartao' branch or an 'else' branch.`.",
  "Com `else`, o tipo novo passa batido.",
]
```

```panel
kind = "list"
track = "ruby"
title = "Experimente"
items = [
  "Apague `in Cartao then 30` e rode: depois das linhas de Pix e Boleto, o script para com `NoMatchingPatternError`.",
  "Com um `else`, o tipo novo passa calado.",
]
```

# Montar e receber objetos

- Factory esconde qual classe nasce; cada @Bean é uma.
- Builder para muitos opcionais, com validação no construtor compacto, para o build() nunca devolver lixo.
- Dependência vem no construtor: getBean no meio do método é Service Locator e falha em produção, não na subida.

## ideia.md

```md
# Pedir pronto ou montar por passos
Na pizzaria você pede "uma calabresa" e a cozinha decide como: **factory**.
Na lanchonete de montar, cada passo tem nome, e o que você pula fica no padrão: **builder**.
Factory esconde qual classe nasce: `List.of`, `Duration.ofSeconds`. Tem nome e pode devolver um objeto existente ou um subtipo. Cada `@Bean` é um factory method.
Builder serve a muitos opcionais: `new Cobranca("P-1", 1990, null, null, true)` não diz nada. Você já usa `RestClient.builder()` e `ResponseEntity.status(201).body(...)`.
Com dois ou três campos obrigatórios, construtor ou static factory basta.
Dependência vem no construtor. `getBean` no meio do método é **Service Locator**.
```

```notes
5 = "Effective Java, itens 1 e 2: prefira static factory a construtor; builder quando há muitos parâmetros."
```

```ruby name=ideia.md
# Pedir pronto ou montar por passos
Na pizzaria você pede "uma calabresa" e a cozinha decide como: **factory**.
Na lanchonete de montar, cada passo tem nome, e o que você pula fica no padrão: **builder**.
Factory esconde como o objeto nasce: `Set[1, 2]`, `Time.at(0)`. Tem nome e pode devolver um objeto existente ou uma subclasse.
Builder serve a muitos opcionais: `Cobranca.new("P-1", 1990, nil, nil, true)` não diz nada. Ruby raramente precisa de um: argumentos nomeados com padrão dão nome a cada valor.
Com dois ou três valores obrigatórios, um `new` simples basta.
A dependência vem no `initialize`. Buscá-la num registro global no meio do método é **Service Locator**.
```

```notes
5 = "Argumento nomeado omitido fica no padrão; um que o método não declara levanta `ArgumentError`."
```

## Cobranca.java

```java
import java.time.LocalDate;
import java.util.Objects;

public record Cobranca(String pedido, long valor,
        String meio, LocalDate vencimento) {
    public Cobranca {   // construtor compacto
        Objects.requireNonNull(pedido, "pedido");
        Objects.requireNonNull(meio, "meio");
        if (valor <= 0) throw new
            IllegalArgumentException(
                "valor deve ser positivo");
    }

    public static Builder builder() {
        return new Builder();
    }

    public static final class Builder {
        private String pedido;
        private long valor;
        private String meio = "PIX";
        private LocalDate vencimento;
        public Builder pedido(String p) {
            pedido = p; return this;
        }
        public Builder valor(long v) {
            valor = v; return this;
        }
        public Builder meio(String m) {
            meio = m; return this;
        }
        public Builder vencimento(LocalDate d) {
            vencimento = d; return this;
        }
        public Cobranca build() {
            return new Cobranca(pedido, valor,
                meio, vencimento);
        }
    }

    public static void main(String[] args) {
        System.out.println(Cobranca.builder()
            .pedido("P-1").valor(1990).build());
        try {
            Cobranca.builder().pedido("P-2").build();
        } catch (IllegalArgumentException e) {
            System.out.println("build() recusou: "
                + e.getMessage());
        }
    }
}
```

```output
Cobranca[pedido=P-1, valor=1990, meio=PIX, vencimento=null]
build() recusou: valor deve ser positivo
```

```notes
6 = "Roda em todo new, inclusive o do build(): nenhuma Cobranca nasce inválida."
21 = "Padrão no builder: só muda quem precisa."
```

```kotlin name=cobranca.kt
import java.time.LocalDate

data class Cobranca(
    val pedido: String,
    val valor: Long,
    val meio: String = "PIX",
    val vencimento: LocalDate? = null,
) {
    init {
        require(valor > 0) { "valor deve ser positivo" }
    }
}

fun main() {
    println(Cobranca(pedido = "P-1", valor = 1990))
    try {
        Cobranca(pedido = "P-2", valor = 0)
    } catch (e: IllegalArgumentException) {
        println("recusada: ${e.message}")
    }
}
```

```output
Cobranca(pedido=P-1, valor=1990, meio=PIX, vencimento=null)
recusada: valor deve ser positivo
```

```notes
6 = "Padrão no construtor: só muda quem precisa."
9 = "O `init` roda em toda construção: nenhuma Cobranca nasce inválida."
15 = "Argumentos nomeados e valores padrão fazem o que o builder faz no Java."
```

```python name=cobranca.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Cobranca:
    pedido: str
    valor: int
    meio: str
    vencimento: str | None


# padrões e validação num lugar só
def criar_cobranca(*, pedido: str, valor: int, meio: str = "PIX",
                   vencimento: str | None = None) -> Cobranca:
    if valor <= 0:
        raise ValueError("valor deve ser positivo")
    return Cobranca(pedido, valor, meio, vencimento)


print(criar_cobranca(pedido="P-1", valor=1990))
try:
    criar_cobranca(pedido="P-2", valor=0)
except ValueError as e:
    print(f"criar_cobranca() recusou: {e}")
```

```output
Cobranca(pedido='P-1', valor=1990, meio='PIX', vencimento=None)
criar_cobranca() recusou: valor deve ser positivo
```

```notes
13 = "Sem padrão: omitir `valor` levanta `TypeError` na chamada. O valor em si é conferido na execução, porque a anotação não o enxerga."
14 = "Padrão na assinatura: só muda quem precisa."
15 = "Roda em toda chamada de `criar_cobranca()`. Construir `Cobranca(...)` direto passa por fora: a anotação não confere o valor."
```

```typescript name=cobranca.ts
type Cobranca = Readonly<{
  pedido: string;
  valor: number;
  meio: string;
  vencimento: string | null;
}>;
type DadosCobranca = {
  pedido: string;
  valor: number;
  meio?: string;
  vencimento?: string;
};

// padrões e validação num lugar só
function criarCobranca({ pedido, valor,
    meio = "PIX", vencimento }: DadosCobranca): Cobranca {
  if (!Number.isInteger(valor) || valor <= 0)
    throw new Error("valor deve ser positivo");
  return { pedido, valor, meio,
    vencimento: vencimento ?? null };
}

console.log(criarCobranca({ pedido: "P-1", valor: 1990 }));
try {
  criarCobranca({ pedido: "P-2", valor: 0 });
} catch (e) {
  console.log("criarCobranca() recusou: "
    + (e as Error).message);
}
```

```output
{ pedido: 'P-1', valor: 1990, meio: 'PIX', vencimento: null }
criarCobranca() recusou: valor deve ser positivo
```

```notes
9 = "Sem `?`: omitir `valor` não compila. O valor em si é conferido na execução, porque o tipo não o enxerga."
16 = "Padrão na desestruturação: só muda quem precisa."
17 = "Roda em toda chamada de `criarCobranca()`. Um literal anotado como `Cobranca` passa por fora: o tipo confere a forma, não o valor."
```

```go name=cobranca.go
package main

import (
	"errors"
	"fmt"
	"time"
)

type Cobranca struct {
	Pedido     string
	Valor      int64
	Meio       string
	Vencimento *time.Time
}

type Opcao func(*Cobranca)

func ComMeio(m string) Opcao { return func(c *Cobranca) { c.Meio = m } }

func ComVencimento(d time.Time) Opcao {
	return func(c *Cobranca) { c.Vencimento = &d }
}

func NovaCobranca(pedido string, valor int64, ops ...Opcao) (Cobranca, error) {
	c := Cobranca{Pedido: pedido, Valor: valor, Meio: "PIX"}
	for _, op := range ops {
		op(&c)
	}
	if c.Pedido == "" || c.Meio == "" {
		return Cobranca{}, errors.New("pedido e meio são obrigatórios")
	}
	if c.Valor <= 0 {
		return Cobranca{}, errors.New("valor deve ser positivo")
	}
	return c, nil
}

func main() {
	c, err := NovaCobranca("P-1", 1990)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%+v\n", c)
	if _, err := NovaCobranca("P-2", 0); err != nil {
		fmt.Println("NovaCobranca recusou:", err)
	}
}
```

```output
{Pedido:P-1 Valor:1990 Meio:PIX Vencimento:<nil>}
NovaCobranca recusou: valor deve ser positivo
```

```notes
25 = "Padrão definido antes das opções: só muda quem precisa. Essas funções de opção fazem o papel do builder."
32 = "Roda depois das opções: NovaCobranca nunca devolve uma cobrança inválida. Um literal Cobranca{} passa por fora."
```

```csharp name=cobranca.cs
Console.WriteLine(new Cobranca { Pedido = "P-1", Valor = 1990 });
try
{
    Console.WriteLine(new Cobranca { Pedido = "P-2", Valor = 0 });
}
catch (ArgumentOutOfRangeException)
{
    Console.WriteLine("objeto recusado: o valor deve ser positivo");
}

record Cobranca
{
    public required string Pedido { get; init; }

    public required long Valor
    {
        get;
        init
        {
            ArgumentOutOfRangeException.ThrowIfNegativeOrZero(value);
            field = value;
        }
    }

    public string Meio { get; init; } = "PIX";
    public DateOnly? Vencimento { get; init; }
}
```

```output
Cobranca { Pedido = P-1, Valor = 1990, Meio = PIX, Vencimento =  }
objeto recusado: o valor deve ser positivo
```

```notes
20 = "A checagem fica na propriedade: valor ruim não entra, seja quem for que escreva o inicializador."
25 = "Padrão na propriedade: só quem precisa muda. Com `required`, os membros nomeados fazem o papel do builder."
```

```ruby name=cobranca.rb
Cobranca = Data.define(:pedido, :valor, :meio, :vencimento) do
  # padrões e validação num lugar só
  def initialize(pedido:, valor:, meio: "PIX", vencimento: nil)
    raise ArgumentError, "valor deve ser positivo" unless valor.positive?

    super
  end
end

puts Cobranca.new(pedido: "P-1", valor: 1990).inspect
begin
  Cobranca.new(pedido: "P-2", valor: 0)
rescue ArgumentError => e
  puts "Cobranca.new recusou: #{e.message}"
end
```

```output
#<data Cobranca pedido="P-1", valor=1990, meio="PIX", vencimento=nil>
Cobranca.new recusou: valor deve ser positivo
```

```notes
3 = "Argumentos nomeados e padrões fazem o papel do builder."
```

## incidente-builder.log

{{quiz:c3-incident-1}}

# Embrulhar e avisar

- Decorator acrescenta e empilha, Proxy controla acesso, Adapter troca a interface; os dois primeiros têm a mesma forma.
- Num decorator de retry, a operação precisa ser idempotente, ou cobra duas vezes.
- @EventListener roda dentro da transação; efeito externo vai num @TransactionalEventListener após o commit.

## ideia.md

```md
# Embrulhar sem mexer, avisar sem conhecer
O presente ganha caixa, papel e laço: cada camada acrescenta, e a ordem importa. O adaptador de tomada não acrescenta nada: só encaixa.
- **Decorator**: mesma interface, acrescenta e se empilha: `new BufferedReader(new FileReader(f))`.
- **Proxy**: mesma forma, mas controla o acesso: o Spring põe um na frente do bean `@Transactional`.
- **Adapter**: troca a interface. O SDK (Software Development Kit, Kit de Desenvolvimento de Software) do gateway fica atrás da sua interface `Gateway`.
- **Observer**: quem publica não conhece os ouvintes: `ApplicationEventPublisher` e `@EventListener`.
- **Template Method**: a base fixa o roteiro e você preenche um passo.
```

```notes
4 = "É o objeto que o Spring injeta no lugar do seu bean; só o que entra por ele é interceptado."
6 = "`@EventListener` roda na hora, na mesma thread e dentro da transação de quem publicou. `@TransactionalEventListener` espera a transação: por padrão, só roda depois do commit."
```

```ruby name=ideia.md
# Embrulhar sem mexer, avisar sem conhecer
O presente ganha caixa, papel e laço: cada camada acrescenta, e a ordem importa. O adaptador de tomada não acrescenta nada: só encaixa.
- **Decorator**: mesma interface, acrescenta e se empilha: `Zlib::GzipWriter.new(arquivo)`.
- **Proxy**: mesma forma, mas controla o acesso: uma associação `has_many` faz as vezes da lista e a carrega no primeiro uso.
- **Adapter**: troca a interface. A gem do gateway fica atrás do seu próprio objeto `Gateway`.
- **Observer**: quem publica não conhece os ouvintes: `ActiveSupport::Notifications`.
- **Template Method**: a base fixa o roteiro e você preenche um passo.
```

```notes
4 = "`cliente.pedidos` não faz consulta até você usar a lista."
6 = "`instrument` chama os assinantes na hora, na mesma thread de quem publicou."
```

```panel
kind = "table"
track = "java"
title = "Onde o Spring e o Java já usam"
header = ["Padrão", "Onde"]
rows = [
  ["Strategy", "Comparator, PasswordEncoder, List de implementações injetada"],
  ["Factory", "BeanFactory, métodos @Bean, List.of"],
  ["Builder", "RestClient.builder(), ResponseEntity, HttpSecurity"],
  ["Decorator / Proxy", "proxies de @Transactional, @Async, @Cacheable; BufferedReader"],
  ["Adapter", "HandlerAdapter; InputStreamReader"],
  ["Observer", "ApplicationEventPublisher, @EventListener"],
  ["Template Method", "OncePerRequestFilter; por callback, JdbcTemplate e TransactionTemplate"],
]
```

```panel
kind = "table"
track = "ruby"
title = "Onde o Ruby e o Rails já usam"
header = ["Padrão", "Onde"]
rows = [
  ["Strategy", "blocos de sort_by e min_by"],
  ["Factory", "Set[], Time.at"],
  ["Builder", "a cadeia de consulta do Active Record: where, order, limit"],
  ["Decorator / Proxy", "Zlib::GzipWriter; proxies de associação"],
  ["Adapter", "adaptadores de banco do Active Record"],
  ["Observer", "ActiveSupport::Notifications, callbacks de model"],
  ["Template Method", "Active Job: você escreve perform; Comparable: você escreve <=>"],
]
```

## Embrulho.java

```java
import java.util.*;

public class Embrulho {
    interface Gateway {
        String cobrar(String pedido, long centavos);
    }

    // cobra e perde a 1ª resposta no caminho
    static class GatewayInstavel implements Gateway {
        final List<String> efetivas = new ArrayList<>();
        final Map<String, String> porChave =
            new HashMap<>();
        final boolean respeitaChave;
        int chamadas = 0;
        GatewayInstavel(boolean respeitaChave) {
            this.respeitaChave = respeitaChave;
        }
        public String cobrar(String pedido, long c) {
            chamadas++;
            if (respeitaChave
                    && porChave.containsKey(pedido))
                return porChave.get(pedido);
            String id = "CB-" + (efetivas.size() + 1);
            efetivas.add(id + " (" + pedido + ")");
            porChave.put(pedido, id);
            if (chamadas == 1)
                throw new RuntimeException(
                    "timeout lendo a resposta");
            return id;
        }
    }

    record ComLog(Gateway alvo) implements Gateway {
        public String cobrar(String pedido, long c) {
            System.out.println("  log: " + pedido);
            String r = alvo.cobrar(pedido, c);
            System.out.println("  log: ok " + r);
            return r;
        }
    }

    record ComRetry(Gateway alvo, int tentativas)
            implements Gateway {
        public String cobrar(String pedido, long c) {
            for (int i = 1; ; i++) {
                try {
                    return alvo.cobrar(pedido, c);
                } catch (RuntimeException e) {
                    System.out.println(
                        "  retry: " + i + " falhou");
                    if (i == tentativas) throw e;
                }
            }
        }
    }

    static void rodar(String pedido, boolean chave) {
        var gw = new GatewayInstavel(chave);
        Gateway g = new ComLog(new ComRetry(gw, 3));
        g.cobrar(pedido, 19_990);
        System.out.println("cobranças efetivas: "
            + gw.efetivas);
    }

    public static void main(String[] args) {
        System.out.println("== sem chave");
        rodar("P-7", false);
        System.out.println("== com chave");
        rodar("P-8", true);
    }
}
```

```output
== sem chave
  log: P-7
  retry: 1 falhou
  log: ok CB-2
cobranças efetivas: [CB-1 (P-7), CB-2 (P-7)]
== com chave
  log: P-8
  retry: 1 falhou
  log: ok CB-1
cobranças efetivas: [CB-1 (P-8)]
```

```notes
27 = "O gateway cobrou; quem chamou não sabe. Repetir cobra de novo."
59 = "Cada camada tem a mesma interface: dá para empilhar em qualquer ordem, e a ordem muda o que cada uma vê."
```

```kotlin name=embrulho.kt
interface Gateway {
    fun cobrar(pedido: String, centavos: Long): String
}

// cobra e perde a 1ª resposta no caminho
class GatewayInstavel(private val respeitaChave: Boolean) : Gateway {
    val efetivas = mutableListOf<String>()
    private val porChave = mutableMapOf<String, String>()
    private var chamadas = 0

    override fun cobrar(pedido: String, centavos: Long): String {
        chamadas++
        if (respeitaChave) porChave[pedido]?.let { return it }
        val id = "CB-${efetivas.size + 1}"
        efetivas += "$id ($pedido)"
        porChave[pedido] = id
        if (chamadas == 1)
            throw RuntimeException("timeout lendo a resposta")
        return id
    }
}

class ComLog(private val alvo: Gateway) : Gateway {
    override fun cobrar(pedido: String, centavos: Long): String {
        println("  log: $pedido")
        val r = alvo.cobrar(pedido, centavos)
        println("  log: ok $r")
        return r
    }
}

class ComRetry(
    private val alvo: Gateway,
    private val tentativas: Int,
) : Gateway {
    override fun cobrar(pedido: String, centavos: Long): String {
        var i = 1
        while (true) {
            try {
                return alvo.cobrar(pedido, centavos)
            } catch (e: RuntimeException) {
                println("  retry: $i falhou")
                if (i++ == tentativas) throw e
            }
        }
    }
}

fun rodar(pedido: String, chave: Boolean) {
    val gw = GatewayInstavel(chave)
    val g: Gateway = ComLog(ComRetry(gw, 3))
    g.cobrar(pedido, 19_990)
    println("cobranças efetivas: ${gw.efetivas}")
}

fun main() {
    println("== sem chave")
    rodar("P-7", false)
    println("== com chave")
    rodar("P-8", true)
}
```

```output
== sem chave
  log: P-7
  retry: 1 falhou
  log: ok CB-2
cobranças efetivas: [CB-1 (P-7), CB-2 (P-7)]
== com chave
  log: P-8
  retry: 1 falhou
  log: ok CB-1
cobranças efetivas: [CB-1 (P-8)]
```

```notes
17 = "O gateway cobrou; quem chamou não sabe. Repetir cobra de novo."
35 = "Cada camada tem a mesma interface: dá para empilhar em qualquer ordem, e a ordem muda o que cada uma vê."
```

```python name=embrulho.py
from typing import Protocol


class Gateway(Protocol):
    def cobrar(self, pedido: str, centavos: int) -> str: ...


# cobra e perde a 1ª resposta no caminho
class GatewayInstavel:
    def __init__(self, respeita_chave: bool) -> None:
        self.respeita_chave = respeita_chave
        self.efetivas: list[str] = []
        self.por_chave: dict[str, str] = {}
        self.chamadas = 0

    def cobrar(self, pedido: str, centavos: int) -> str:
        self.chamadas += 1
        vista = self.por_chave.get(pedido)
        if self.respeita_chave and vista is not None:
            return vista
        cobranca = f"CB-{len(self.efetivas) + 1}"
        self.efetivas.append(f"{cobranca} ({pedido})")
        self.por_chave[pedido] = cobranca
        if self.chamadas == 1:
            raise TimeoutError("timeout lendo a resposta")
        return cobranca


class ComLog:
    def __init__(self, alvo: Gateway) -> None:
        self.alvo = alvo

    def cobrar(self, pedido: str, centavos: int) -> str:
        print(f"  log: {pedido}")
        r = self.alvo.cobrar(pedido, centavos)
        print(f"  log: ok {r}")
        return r


class ComRetry:
    def __init__(self, alvo: Gateway, tentativas: int) -> None:
        self.alvo = alvo
        self.tentativas = tentativas

    def cobrar(self, pedido: str, centavos: int) -> str:
        for i in range(1, self.tentativas):
            try:
                return self.alvo.cobrar(pedido, centavos)
            except TimeoutError:
                print(f"  retry: {i} falhou")
        return self.alvo.cobrar(pedido, centavos)  # última tentativa


def rodar(pedido: str, chave: bool) -> None:
    gw = GatewayInstavel(chave)
    g = ComLog(ComRetry(gw, 3))
    g.cobrar(pedido, 19_990)
    print(f"cobranças efetivas: [{', '.join(gw.efetivas)}]")


print("== sem chave")
rodar("P-7", False)
print("== com chave")
rodar("P-8", True)
```

```output
== sem chave
  log: P-7
  retry: 1 falhou
  log: ok CB-2
cobranças efetivas: [CB-1 (P-7), CB-2 (P-7)]
== com chave
  log: P-8
  retry: 1 falhou
  log: ok CB-1
cobranças efetivas: [CB-1 (P-8)]
```

```notes
25 = "O gateway cobrou; quem chamou não sabe. Repetir cobra de novo."
29 = "Cada camada recebe um `Gateway` e oferece o mesmo `cobrar`: dá para empilhar em qualquer ordem, e a ordem muda o que cada uma vê."
```

```typescript name=embrulho.ts
interface Gateway {
  cobrar(pedido: string, centavos: number): Promise<string>;
}

// cobra e perde a 1ª resposta no caminho
class GatewayInstavel implements Gateway {
  readonly efetivas: string[] = [];
  readonly porChave = new Map<string, string>();
  readonly respeitaChave: boolean;
  chamadas = 0;
  constructor(respeitaChave: boolean) {
    this.respeitaChave = respeitaChave;
  }
  async cobrar(pedido: string): Promise<string> {
    this.chamadas++;
    const vista = this.porChave.get(pedido);
    if (this.respeitaChave && vista !== undefined)
      return vista;
    const id = "CB-" + (this.efetivas.length + 1);
    this.efetivas.push(`${id} (${pedido})`);
    this.porChave.set(pedido, id);
    if (this.chamadas === 1)
      throw new Error("timeout lendo a resposta");
    return id;
  }
}

function comLog(alvo: Gateway): Gateway {
  return {
    async cobrar(pedido, centavos) {
      console.log("  log: " + pedido);
      const r = await alvo.cobrar(pedido, centavos);
      console.log("  log: ok " + r);
      return r;
    },
  };
}

function comRetry(alvo: Gateway,
    tentativas: number): Gateway {
  return {
    async cobrar(pedido, centavos) {
      for (let i = 1; ; i++) {
        try {
          return await alvo.cobrar(pedido, centavos);
        } catch (e) {
          console.log(`  retry: ${i} falhou`);
          if (i === tentativas) throw e;
        }
      }
    },
  };
}

async function rodar(pedido: string, chave: boolean) {
  const gw = new GatewayInstavel(chave);
  const g = comLog(comRetry(gw, 3));
  await g.cobrar(pedido, 19_990);
  console.log("cobranças efetivas: ["
    + gw.efetivas.join(", ") + "]");
}

console.log("== sem chave");
await rodar("P-7", false);
console.log("== com chave");
await rodar("P-8", true);
```

```output
== sem chave
  log: P-7
  retry: 1 falhou
  log: ok CB-2
cobranças efetivas: [CB-1 (P-7), CB-2 (P-7)]
== com chave
  log: P-8
  retry: 1 falhou
  log: ok CB-1
cobranças efetivas: [CB-1 (P-8)]
```

```notes
23 = "O gateway cobrou; quem chamou não sabe. Repetir cobra de novo."
28 = "Cada camada recebe um `Gateway` e devolve um `Gateway`: dá para empilhar em qualquer ordem, e a ordem muda o que cada uma vê."
45 = "Sem este `await`, a promise rejeitada sai do `try` e o `catch` nunca roda."
```

```go name=embrulho.go
package main

import (
	"errors"
	"fmt"
)

type Gateway interface {
	Cobrar(pedido string, centavos int64) (string, error)
}

// cobra e perde a 1ª resposta no caminho
type GatewayInstavel struct {
	efetivas      []string
	porChave      map[string]string
	respeitaChave bool
	chamadas      int
}

func (g *GatewayInstavel) Cobrar(pedido string, c int64) (string, error) {
	g.chamadas++
	if id, visto := g.porChave[pedido]; visto && g.respeitaChave {
		return id, nil
	}
	id := fmt.Sprintf("CB-%d", len(g.efetivas)+1)
	g.efetivas = append(g.efetivas, id+" ("+pedido+")")
	g.porChave[pedido] = id
	if g.chamadas == 1 {
		return "", errors.New("timeout lendo a resposta")
	}
	return id, nil
}

type ComLog struct{ alvo Gateway }

func (w ComLog) Cobrar(pedido string, c int64) (string, error) {
	fmt.Println("  log:", pedido)
	r, err := w.alvo.Cobrar(pedido, c)
	if err == nil {
		fmt.Println("  log: ok", r)
	}
	return r, err
}

type ComRetry struct {
	alvo       Gateway
	tentativas int
}

func (w ComRetry) Cobrar(pedido string, c int64) (string, error) {
	for i := 1; ; i++ {
		r, err := w.alvo.Cobrar(pedido, c)
		if err == nil {
			return r, nil
		}
		fmt.Println("  retry:", i, "falhou")
		if i == w.tentativas {
			return "", err
		}
	}
}

func rodar(pedido string, chave bool) {
	gw := &GatewayInstavel{porChave: map[string]string{}, respeitaChave: chave}
	g := ComLog{ComRetry{gw, 3}}
	if _, err := g.Cobrar(pedido, 19_990); err != nil {
		fmt.Println(err)
	}
	fmt.Println("cobranças efetivas:", gw.efetivas)
}

func main() {
	fmt.Println("== sem chave")
	rodar("P-7", false)
	fmt.Println("== com chave")
	rodar("P-8", true)
}
```

```output
== sem chave
  log: P-7
  retry: 1 falhou
  log: ok CB-2
cobranças efetivas: [CB-1 (P-7) CB-2 (P-7)]
== com chave
  log: P-8
  retry: 1 falhou
  log: ok CB-1
cobranças efetivas: [CB-1 (P-8)]
```

```notes
29 = "O gateway cobrou; quem chamou não sabe. Repetir cobra de novo."
34 = "Cada camada satisfaz a mesma interface: dá para empilhar em qualquer ordem, e a ordem muda o que cada uma vê."
```

```csharp name=embrulho.cs
Console.WriteLine("== sem chave");
Rodar("P-7", false);
Console.WriteLine("== com chave");
Rodar("P-8", true);

static void Rodar(string pedido, bool chave)
{
    var gw = new GatewayInstavel(chave);
    IGateway g = new ComLog(new ComRetry(gw, 3));
    g.Cobrar(pedido, 19_990);
    Console.WriteLine($"cobranças efetivas: [{string.Join(", ", gw.Efetivas)}]");
}

interface IGateway
{
    string Cobrar(string pedido, long centavos);
}

// cobra e perde a 1ª resposta no caminho
sealed class GatewayInstavel(bool respeitaChave) : IGateway
{
    readonly Dictionary<string, string> porChave = [];
    public List<string> Efetivas { get; } = [];
    int chamadas;

    public string Cobrar(string pedido, long c)
    {
        chamadas++;
        if (respeitaChave && porChave.TryGetValue(pedido, out var antigo))
        {
            return antigo;
        }
        var id = $"CB-{Efetivas.Count + 1}";
        Efetivas.Add($"{id} ({pedido})");
        porChave[pedido] = id;
        return chamadas == 1
            ? throw new TimeoutException("timeout lendo a resposta")
            : id;
    }
}

sealed class ComLog(IGateway alvo) : IGateway
{
    public string Cobrar(string pedido, long c)
    {
        Console.WriteLine($"  log: {pedido}");
        var r = alvo.Cobrar(pedido, c);
        Console.WriteLine($"  log: ok {r}");
        return r;
    }
}

sealed class ComRetry(IGateway alvo, int tentativas) : IGateway
{
    public string Cobrar(string pedido, long c)
    {
        for (var i = 1; ; i++)
        {
            try
            {
                return alvo.Cobrar(pedido, c);
            }
            catch (TimeoutException)
            {
                Console.WriteLine($"  retry: {i} falhou");
                if (i == tentativas) throw;
            }
        }
    }
}
```

```output
== sem chave
  log: P-7
  retry: 1 falhou
  log: ok CB-2
cobranças efetivas: [CB-1 (P-7), CB-2 (P-7)]
== com chave
  log: P-8
  retry: 1 falhou
  log: ok CB-1
cobranças efetivas: [CB-1 (P-8)]
```

```notes
9 = "Toda camada tem a mesma interface: empilhe em qualquer ordem; a ordem muda o que cada uma enxerga."
34 = "O gateway cobrou; quem chamou não sabe. Repetir cobra de novo."
```

```ruby name=embrulho.rb
require "timeout"

# cobra e perde a 1ª resposta no caminho
class GatewayInstavel
  attr_reader :efetivas

  def initialize(respeita_chave)
    @respeita_chave = respeita_chave
    @efetivas = []
    @por_chave = {}
    @chamadas = 0
  end

  def cobrar(pedido, _centavos)
    @chamadas += 1
    return @por_chave[pedido] if @respeita_chave && @por_chave.key?(pedido)

    id = "CB-#{@efetivas.size + 1}"
    @efetivas << "#{id} (#{pedido})"
    @por_chave[pedido] = id
    raise Timeout::Error, "timeout lendo a resposta" if @chamadas == 1

    id
  end
end

class ComLog
  def initialize(alvo) = @alvo = alvo

  def cobrar(pedido, centavos)
    puts "  log: #{pedido}"
    resultado = @alvo.cobrar(pedido, centavos)
    puts "  log: ok #{resultado}"
    resultado
  end
end

class ComRetry
  def initialize(alvo, tentativas)
    @alvo = alvo
    @tentativas = tentativas
  end

  def cobrar(pedido, centavos)
    tentativa = 0
    begin
      tentativa += 1
      @alvo.cobrar(pedido, centavos)
    rescue Timeout::Error
      puts "  retry: #{tentativa} falhou"
      retry if tentativa < @tentativas
      raise
    end
  end
end

def rodar(pedido, chave)
  gateway = GatewayInstavel.new(chave)
  embrulhado = ComLog.new(ComRetry.new(gateway, 3))
  embrulhado.cobrar(pedido, 19_990)
  puts "cobrancas efetivas: [#{gateway.efetivas.join(", ")}]"
end

puts "== sem chave"
rodar("P-7", false)
puts "== com chave"
rodar("P-8", true)
```

```output
== sem chave
  log: P-7
  retry: 1 falhou
  log: ok CB-2
cobrancas efetivas: [CB-1 (P-7), CB-2 (P-7)]
== com chave
  log: P-8
  retry: 1 falhou
  log: ok CB-1
cobrancas efetivas: [CB-1 (P-8)]
```

```notes
21 = "O gateway cobrou; quem chamou não sabe. Repetir cobra de novo."
51 = "`retry` roda o bloco `begin` de novo; depois da última tentativa, `raise` deixa o erro subir."
```

```panel
kind = "text"
title = "Retry só em operação idempotente"
lines = [
  "Timeout de leitura não diz se a cobrança aconteceu.",
  "Com a chave (o id do pedido), o gateway devolve a mesma resposta em vez de cobrar outra vez.",
]
```

## incidente-email.log

{{quiz:c4-incident-1}}

# O resto da família criacional

- Uma fábrica estática tem nome (of, valueOf); um factory method deixa a subclasse escolher a classe; uma abstract factory devolve uma família que combina.
- Um bean do Spring é um singleton gerenciado; um estático feito à mão é estado global que o teste não troca.
- Um protótipo é copiado; uma cópia rasa ainda compartilha as listas mutáveis.

## ideia.md

```md
# Quem decide o que nasce
- **Fábrica estática** (`Dinheiro.deReais(3)`): um nome claro. Dispense quando o construtor já basta.
- **Factory method**: um `novoLeitor()` abstrato que cada subclasse preenche. Dispense com um só produto.
- **Abstract factory**: uma por provedor de pagamento, devolvendo o cliente *e* o verificador de assinatura, para não misturar. Dispense com um produto só.
- **Singleton**: deixe com o contêiner. Dispense o `getInstance()`.
- **Prototype**: copie um objeto configurado. Dispense se montar é barato.
```

```ruby name=ideia.md
# Quem decide o que nasce
- **Fábrica estática** (`Dinheiro.de_reais(3)`): um nome claro. Dispense quando o `new` já basta.
- **Factory method**: um `novo_leitor` que a base chama e cada subclasse preenche. Dispense com um só produto.
- **Abstract factory**: uma por provedor de pagamento, devolvendo o cliente *e* o verificador de assinatura, para não misturar. Dispense com um produto só.
- **Singleton**: monte um objeto na subida e passe adiante. Dispense o `include Singleton`.
- **Prototype**: faça `dup` de um objeto configurado; ele copia só o primeiro nível. Dispense se montar é barato.
```

```panel
kind = "table"
title = "Qual é a necessidade"
header = ["Necessidade", "Padrão"]
rows = [
  ["um construtor mais claro", "fábrica estática"],
  ["objetos que combinam", "abstract factory"],
  ["uma cópia para ajustar", "protótipo"],
]
```

## Criacao.java

```java
import java.util.*;

public class Criacao {
    record Dinheiro(long centavos) {
        // fábrica estática: nome e unidade
        static Dinheiro deReais(long reais) {
            return new Dinheiro(reais * 100);
        }
    }

    static class Relatorio {
        final List<String> colunas;

        Relatorio(List<String> colunas) {
            this.colunas = colunas;
        }

        Relatorio copiaRasa() { // protótipo
            return new Relatorio(colunas);
        }

        Relatorio copiaFunda() {
            return new Relatorio(
                new ArrayList<>(colunas));
        }
    }

    public static void main(String[] args) {
        System.out.println(Dinheiro.deReais(3));
        var base = new Relatorio(
            new ArrayList<>(List.of("data")));
        var segura = base.copiaFunda();
        segura.colunas.add("taxa");
        System.out.println("funda: "
            + base.colunas);
        var arriscada = base.copiaRasa();
        arriscada.colunas.add("custo");
        System.out.println("rasa:  "
            + base.colunas);
    }
}
```

```output
Dinheiro[centavos=300]
funda: [data]
rasa:  [data, custo]
```

```notes
19 = "A mesma lista nos dois objetos: a armadilha do protótipo."
```

```kotlin name=criacao.kt
data class Dinheiro(val centavos: Long) {
    companion object {
        // fábrica estática: nome e unidade
        fun deReais(reais: Long) = Dinheiro(reais * 100)
    }
}

data class Relatorio(val colunas: MutableList<String>) {
    fun copiaRasa() = copy() // protótipo
    fun copiaFunda() = copy(colunas = colunas.toMutableList())
}

fun main() {
    println(Dinheiro.deReais(3))
    val base = Relatorio(mutableListOf("data"))
    val segura = base.copiaFunda()
    segura.colunas += "taxa"
    println("funda: ${base.colunas}")
    val arriscada = base.copiaRasa()
    arriscada.colunas += "custo"
    println("rasa:  ${base.colunas}")
}
```

```output
Dinheiro(centavos=300)
funda: [data]
rasa:  [data, custo]
```

```notes
9 = "O `copy()` é raso: a mesma lista nos dois objetos, a armadilha do protótipo."
```

```python name=criacao.py
import copy
from dataclasses import dataclass


@dataclass(frozen=True)
class Dinheiro:
    centavos: int

    # fábrica nomeada: o nome diz a unidade
    @classmethod
    def de_reais(cls, reais: int) -> "Dinheiro":
        return cls(reais * 100)


class Relatorio:
    def __init__(self, colunas: list[str]) -> None:
        self.colunas = colunas

    def copia_rasa(self) -> "Relatorio":  # protótipo
        return copy.copy(self)

    def copia_funda(self) -> "Relatorio":
        return copy.deepcopy(self)


print(Dinheiro.de_reais(3))
base = Relatorio(["data"])
segura = base.copia_funda()
segura.colunas.append("taxa")
print(f"funda: [{', '.join(base.colunas)}]")
arriscada = base.copia_rasa()
arriscada.colunas.append("custo")
print(f"rasa:  [{', '.join(base.colunas)}]")
```

```output
Dinheiro(centavos=300)
funda: [data]
rasa:  [data, custo]
```

```notes
20 = "A mesma lista nos dois objetos: a armadilha do protótipo. `copy.copy` duplica o objeto, não a lista dentro dele."
```

```typescript name=criacao.ts
class Dinheiro {
  readonly centavos: number;
  private constructor(centavos: number) {
    this.centavos = centavos;
  }
  // fábrica estática: nome e unidade
  static deReais(reais: number): Dinheiro {
    return new Dinheiro(reais * 100);
  }
}

class Relatorio {
  readonly colunas: string[];
  constructor(colunas: string[]) {
    this.colunas = colunas;
  }
  copiaRasa(): Relatorio { // protótipo
    return new Relatorio(this.colunas);
  }
  copiaFunda(): Relatorio {
    return new Relatorio([...this.colunas]);
  }
}

console.log(Dinheiro.deReais(3));
const base = new Relatorio(["data"]);
const segura = base.copiaFunda();
segura.colunas.push("taxa");
console.log(`funda: [${base.colunas.join(", ")}]`);
const arriscada = base.copiaRasa();
arriscada.colunas.push("custo");
console.log(`rasa:  [${base.colunas.join(", ")}]`);
```

```output
Dinheiro { centavos: 300 }
funda: [data]
rasa:  [data, custo]
```

```notes
18 = "O mesmo array nos dois objetos: a armadilha do protótipo. O `readonly` só impede trocar o campo, não o `push`."
```

```go name=criacao.go
package main

import (
	"fmt"
	"slices"
)

type Dinheiro struct{ Centavos int64 }

// função construtora
func DeReais(reais int64) Dinheiro { return Dinheiro{reais * 100} }

type Relatorio struct{ Colunas []string }

// protótipo: copiar a struct copia o cabeçalho do slice
func (r Relatorio) CopiaRasa() Relatorio { return r }

func (r Relatorio) CopiaFunda() Relatorio {
	return Relatorio{slices.Clone(r.Colunas)}
}

func main() {
	fmt.Printf("%+v\n", DeReais(3))
	base := Relatorio{[]string{"data"}}
	segura := base.CopiaFunda()
	segura.Colunas[0] = "taxa"
	fmt.Println("funda:", base.Colunas)
	arriscada := base.CopiaRasa()
	arriscada.Colunas[0] = "custo"
	fmt.Println("rasa: ", base.Colunas)
}
```

```output
{Centavos:300}
funda: [data]
rasa:  [custo]
```

```notes
16 = "Os dois slices apontam para o mesmo array: trocar um elemento aparece na base. É a armadilha do protótipo."
```

```csharp name=criacao.cs
Console.WriteLine(Dinheiro.DeReais(3));
var base_ = new Relatorio(["data"]);
var segura = base_ with { Colunas = [.. base_.Colunas] };
segura.Colunas.Add("taxa");
Console.WriteLine($"funda: [{string.Join(", ", base_.Colunas)}]");
var arriscada = base_ with { }; // protótipo
arriscada.Colunas.Add("custo");
Console.WriteLine($"rasa:  [{string.Join(", ", base_.Colunas)}]");

record Dinheiro(long Centavos)
{
    // fábrica estática: nome e unidade
    public static Dinheiro DeReais(long reais) => new(reais * 100);
}

record Relatorio(List<string> Colunas);
```

```output
Dinheiro { Centavos = 300 }
funda: [data]
rasa:  [data, custo]
```

```notes
6 = "`with` copia o record, não o que ele aponta: os dois relatórios guardam a mesma lista."
```

```ruby name=criacao.rb
Dinheiro = Data.define(:centavos) do
  # fábrica nomeada: o nome diz a unidade
  def self.de_reais(reais) = new(centavos: reais * 100)
end

class Relatorio
  attr_reader :colunas

  def initialize(colunas) = @colunas = colunas

  # protótipo
  def copia_rasa = dup

  def copia_funda = Relatorio.new(colunas.map(&:dup))
end

puts Dinheiro.de_reais(3).inspect
base = Relatorio.new([+"data"])
segura = base.copia_funda
segura.colunas << "taxa"
puts "funda: #{base.colunas}"
arriscada = base.copia_rasa
arriscada.colunas << "custo"
puts "rasa:  #{base.colunas}"
```

```output
#<data Dinheiro centavos=300>
funda: ["data"]
rasa:  ["data", "custo"]
```

```notes
12 = "`dup` cria um Relatorio novo que ainda aponta para o mesmo array: a armadilha do protótipo."
```

## armadilha-familia.java

{{quiz:c5-trap-1}}

# Padrões comportamentais no back-end

- Chain of Responsibility passa o pedido por elos; cada um trata, repassa ou encerra, e a ordem muda o que acontece.
- State escreve num lugar só quais transições de um pedido são válidas, e recusa as outras.
- Command transforma uma intenção em dado: entra numa fila, pode ser repetida e precisa de handler idempotente.


## ideia.md

```md
# Quem trata, o que pode, o que foi pedido
- **Chain of Responsibility**: filtros do Spring Security, `HandlerInterceptor` e middleware. Cada elo deixa seguir, ou não.
- **State**: um pagamento "estornado" antes de "pago" é um bug. Tabela ou `enum` com as transições, num lugar só.
- **Command**: "envie o recibo do pedido P1" vira um registro com os ids. O CQRS usa a mesma palavra no lado de escrita; a leitura vai por outro caminho.
- Um job pode chegar duas vezes: o handler confere o estado.
- **Mediator**: um objeto coordena os outros, que não se conhecem.
- **Visitor**: em tipos `sealed` seus, um `switch` de padrões costuma bastar.
```

```ruby name=ideia.md
# Quem trata, o que pode, o que foi pedido
- **Chain of Responsibility**: middleware do Rack e `before_action` no Rails. Cada elo deixa seguir, ou não.
- **State**: um pagamento "estornado" antes de "pago" é um bug. Uma tabela com as transições, num lugar só.
- **Command**: "envie o recibo do pedido P1" vira um objeto pequeno com os ids. O CQRS usa a mesma palavra no lado de escrita; a leitura vai por outro caminho.
- Um job pode chegar duas vezes: o handler confere o estado.
- **Mediator**: um objeto coordena os outros, que não se conhecem.
- **Visitor**: em tipos `Data` seus, um `case/in` costuma bastar.
```

## Cadeia.java

```java
import java.util.*;
import java.util.function.Function;

public class Cadeia {
    record Requisicao(String usuario, String rota,
        int chamadas) {}

    interface Elo {
        String tratar(Requisicao r,
            Function<Requisicao, String> proximo);
    }

    static final Elo AUTENTICACAO = (r, proximo) ->
        r.usuario() == null ? "401" : proximo.apply(r);
    static final Elo LIMITE = (r, proximo) ->
        r.chamadas() > 100 ? "429" : proximo.apply(r);
    static final Elo LOG = (r, proximo) -> {
        String status = proximo.apply(r);
        System.out.println("  log " + r.rota()
            + " " + status);
        return status;
    };

    static String rodar(List<Elo> elos, int i,
            Requisicao r) {
        if (i == elos.size()) return "200";
        return elos.get(i).tratar(r,
            seguinte -> rodar(elos, i + 1, seguinte));
    }

    public static void main(String[] args) {
        var anonimo = new Requisicao(null, "/saldo", 1);
        var guloso = new Requisicao("bia", "/saldo", 101);
        System.out.println("log na frente");
        var a = List.of(LOG, AUTENTICACAO, LIMITE);
        System.out.println(rodar(a, 0, anonimo));
        System.out.println(rodar(a, 0, guloso));
        System.out.println("log depois da autenticação");
        var b = List.of(AUTENTICACAO, LOG, LIMITE);
        System.out.println(rodar(b, 0, anonimo));
        System.out.println(rodar(b, 0, guloso));
    }
}
```

```output
log na frente
  log /saldo 401
401
  log /saldo 429
429
log depois da autenticação
401
  log /saldo 429
429
```

```notes
39 = "Sem autenticação antes, o log vê até o anônimo; depois dela, o 401 nem chega ao log."
```

```kotlin name=cadeia.kt
data class Requisicao(val usuario: String?, val rota: String,
    val chamadas: Int)

typealias Proximo = (Requisicao) -> String

fun interface Elo {
    fun tratar(r: Requisicao, proximo: Proximo): String
}

val AUTENTICACAO = Elo { r, proximo ->
    if (r.usuario == null) "401" else proximo(r)
}
val LIMITE = Elo { r, proximo ->
    if (r.chamadas > 100) "429" else proximo(r)
}
val LOG = Elo { r, proximo ->
    val status = proximo(r)
    println("  log ${r.rota} $status")
    status
}

fun rodar(elos: List<Elo>, r: Requisicao): String {
    val fim: Proximo = { "200" }
    val cadeia = elos.foldRight(fim) { elo, proximo ->
        { elo.tratar(it, proximo) }
    }
    return cadeia(r)
}

fun main() {
    val anonimo = Requisicao(null, "/saldo", 1)
    val guloso = Requisicao("bia", "/saldo", 101)
    println("log na frente")
    val a = listOf(LOG, AUTENTICACAO, LIMITE)
    println(rodar(a, anonimo))
    println(rodar(a, guloso))
    println("log depois da autenticação")
    val b = listOf(AUTENTICACAO, LOG, LIMITE)
    println(rodar(b, anonimo))
    println(rodar(b, guloso))
}
```

```output
log na frente
  log /saldo 401
401
  log /saldo 429
429
log depois da autenticação
401
  log /saldo 429
429
```

```notes
34 = "Sem autenticação antes, o log vê até o anônimo; depois dela, o 401 nem chega ao log."
```

```python name=cadeia.py
from collections.abc import Callable, Sequence
from dataclasses import dataclass


@dataclass
class Requisicao:
    usuario: str | None
    rota: str
    chamadas: int


Proximo = Callable[[Requisicao], str]
Elo = Callable[[Requisicao, Proximo], str]


def autenticacao(r: Requisicao, proximo: Proximo) -> str:
    return "401" if r.usuario is None else proximo(r)


def limite(r: Requisicao, proximo: Proximo) -> str:
    return "429" if r.chamadas > 100 else proximo(r)


def log(r: Requisicao, proximo: Proximo) -> str:
    status = proximo(r)
    print(f"  log {r.rota} {status}")
    return status


def rodar(elos: Sequence[Elo], r: Requisicao) -> str:
    if not elos:
        return "200"
    return elos[0](r, lambda seguinte: rodar(elos[1:], seguinte))


anonimo = Requisicao(None, "/saldo", 1)
guloso = Requisicao("bia", "/saldo", 101)
print("log na frente")
a = [log, autenticacao, limite]
print(rodar(a, anonimo))
print(rodar(a, guloso))
print("log depois da autenticação")
b = [autenticacao, log, limite]
print(rodar(b, anonimo))
print(rodar(b, guloso))
```

```output
log na frente
  log /saldo 401
401
  log /saldo 429
429
log depois da autenticação
401
  log /saldo 429
429
```

```notes
39 = "Sem autenticação antes, o log vê até o anônimo; depois dela, o 401 nem chega ao log."
```

```typescript name=cadeia.ts
type Requisicao = {
  usuario: string | null;
  rota: string;
  chamadas: number;
};
type Elo = (r: Requisicao, proximo: (r: Requisicao) => string) => string;

const AUTENTICACAO: Elo = (r, proximo) =>
  r.usuario === null ? "401" : proximo(r);
const LIMITE: Elo = (r, proximo) =>
  r.chamadas > 100 ? "429" : proximo(r);
const LOG: Elo = (r, proximo) => {
  const status = proximo(r);
  console.log(`  log ${r.rota} ${status}`);
  return status;
};

function rodar(elos: Elo[], i: number, r: Requisicao): string {
  if (i === elos.length) return "200";
  return elos[i](r,
    (seguinte) => rodar(elos, i + 1, seguinte));
}

const anonimo = { usuario: null, rota: "/saldo", chamadas: 1 };
const guloso = { usuario: "bia", rota: "/saldo", chamadas: 101 };
console.log("log na frente");
const a = [LOG, AUTENTICACAO, LIMITE];
console.log(rodar(a, 0, anonimo));
console.log(rodar(a, 0, guloso));
console.log("log depois da autenticação");
const b = [AUTENTICACAO, LOG, LIMITE];
console.log(rodar(b, 0, anonimo));
console.log(rodar(b, 0, guloso));
```

```output
log na frente
  log /saldo 401
401
  log /saldo 429
429
log depois da autenticação
401
  log /saldo 429
429
```

```notes
31 = "Sem autenticação antes, o log vê até o anônimo; depois dela, o 401 nem chega ao log."
```

```go name=cadeia.go
package main

import "fmt"

type Requisicao struct {
	Usuario, Rota string
	Chamadas      int
}

type Tratador func(Requisicao) string

type Elo func(r Requisicao, proximo Tratador) string

func autenticacao(r Requisicao, proximo Tratador) string {
	if r.Usuario == "" {
		return "401"
	}
	return proximo(r)
}

func limite(r Requisicao, proximo Tratador) string {
	if r.Chamadas > 100 {
		return "429"
	}
	return proximo(r)
}

func eloLog(r Requisicao, proximo Tratador) string {
	status := proximo(r)
	fmt.Println("  log", r.Rota, status)
	return status
}

func rodar(elos []Elo, r Requisicao) string {
	if len(elos) == 0 {
		return "200"
	}
	return elos[0](r, func(seguinte Requisicao) string {
		return rodar(elos[1:], seguinte)
	})
}

func main() {
	anonimo := Requisicao{"", "/saldo", 1}
	guloso := Requisicao{"bia", "/saldo", 101}
	fmt.Println("log na frente")
	a := []Elo{eloLog, autenticacao, limite}
	fmt.Println(rodar(a, anonimo))
	fmt.Println(rodar(a, guloso))
	fmt.Println("log depois da autenticação")
	b := []Elo{autenticacao, eloLog, limite}
	fmt.Println(rodar(b, anonimo))
	fmt.Println(rodar(b, guloso))
}
```

```output
log na frente
  log /saldo 401
401
  log /saldo 429
429
log depois da autenticação
401
  log /saldo 429
429
```

```notes
47 = "Sem autenticação antes, o log vê até o anônimo; depois dela, o 401 nem chega ao log."
```

```csharp name=cadeia.cs
Link autenticacao = (r, next) => r.Usuario is null ? "401" : next(r);
Link limite = (r, next) => r.Chamadas > 100 ? "429" : next(r);
Link log = (r, next) =>
{
    var status = next(r);
    Console.WriteLine($"  log {r.Rota} {status}");
    return status;
};

var anonimo = new Requisicao(null, "/saldo", 1);
var guloso = new Requisicao("bia", "/saldo", 101);
Console.WriteLine("log na frente");
Link[] a = [log, autenticacao, limite];
Console.WriteLine(Rodar(a, 0, anonimo));
Console.WriteLine(Rodar(a, 0, guloso));
Console.WriteLine("log depois da autenticação");
Link[] b = [autenticacao, log, limite];
Console.WriteLine(Rodar(b, 0, anonimo));
Console.WriteLine(Rodar(b, 0, guloso));

static string Rodar(Link[] elos, int i, Requisicao r) =>
    i == elos.Length
        ? "200"
        : elos[i](r, seguinte => Rodar(elos, i + 1, seguinte));

record Requisicao(string? Usuario, string Rota, int Chamadas);

delegate string Link(Requisicao r, Func<Requisicao, string> next);
```

```output
log na frente
  log /saldo 401
401
  log /saldo 429
429
log depois da autenticação
401
  log /saldo 429
429
```

```notes
17 = "Sem autenticação antes, o log vê até a chamada anônima; depois dela, o 401 nem chega ao log."
```

```ruby name=cadeia.rb
Requisicao = Data.define(:usuario, :rota, :chamadas)

# cada elo recebe a requisição e o que vem depois
AUTENTICACAO = ->(r, proximo) { r.usuario.nil? ? "401" : proximo.call(r) }
LIMITE = ->(r, proximo) { r.chamadas > 100 ? "429" : proximo.call(r) }
LOG = lambda do |r, proximo|
  status = proximo.call(r)
  puts "  log #{r.rota} #{status}"
  status
end

def rodar(elos, requisicao)
  primeiro, *resto = elos
  return "200" unless primeiro

  primeiro.call(requisicao, ->(seguinte) { rodar(resto, seguinte) })
end

anonimo = Requisicao.new(usuario: nil, rota: "/saldo", chamadas: 1)
guloso = Requisicao.new(usuario: "bia", rota: "/saldo", chamadas: 101)
puts "log na frente"
a = [LOG, AUTENTICACAO, LIMITE]
puts rodar(a, anonimo)
puts rodar(a, guloso)
puts "log depois da autenticação"
b = [AUTENTICACAO, LOG, LIMITE]
puts rodar(b, anonimo)
puts rodar(b, guloso)
```

```output
log na frente
  log /saldo 401
401
  log /saldo 429
429
log depois da autenticação
401
  log /saldo 429
429
```

```notes
22 = "Sem autenticação antes, o log vê até a chamada anônima; depois dela, o 401 nunca chega ao log."
```

## FluxoPedido.java

```java
import java.util.*;

public class FluxoPedido {
    enum Estado {
        CRIADO, PAGO, ENVIADO, CANCELADO;

        Set<Estado> seguintes() {
            return switch (this) {
                case CRIADO -> EnumSet.of(PAGO, CANCELADO);
                case PAGO -> EnumSet.of(ENVIADO, CANCELADO);
                case ENVIADO, CANCELADO ->
                    EnumSet.noneOf(Estado.class);
            };
        }
    }

    // o comando é só dado: cabe numa fila
    record Comando(String pedido, Estado alvo) {}

    static final Map<String, Estado> pedidos =
        new HashMap<>();

    static String executar(Comando c) {
        Estado atual = pedidos.get(c.pedido());
        if (atual == c.alvo()) return "repetido, ignorado";
        if (!atual.seguintes().contains(c.alvo()))
            return "recusado: " + atual + " -> " + c.alvo();
        pedidos.put(c.pedido(), c.alvo());
        return "ok: " + atual + " -> " + c.alvo();
    }

    public static void main(String[] args) {
        pedidos.put("P1", Estado.CRIADO);
        var fila = new ArrayDeque<>(List.of(
            new Comando("P1", Estado.ENVIADO),
            new Comando("P1", Estado.PAGO),
            new Comando("P1", Estado.PAGO),
            new Comando("P1", Estado.ENVIADO),
            new Comando("P1", Estado.CANCELADO)));
        while (!fila.isEmpty())
            System.out.println(executar(fila.poll()));
    }
}
```

```output
recusado: CRIADO -> ENVIADO
ok: CRIADO -> PAGO
repetido, ignorado
ok: PAGO -> ENVIADO
recusado: ENVIADO -> CANCELADO
```

```notes
18 = "O comando leva o id e o alvo, nunca o objeto vivo: o handler lê o estado atual."
25 = "Entrega repetida: já está no alvo, então não há nada a fazer."
```

```kotlin name=fluxo_pedido.kt
enum class Estado {
    CRIADO, PAGO, ENVIADO, CANCELADO;

    fun seguintes(): Set<Estado> = when (this) {
        CRIADO -> setOf(PAGO, CANCELADO)
        PAGO -> setOf(ENVIADO, CANCELADO)
        ENVIADO, CANCELADO -> emptySet()
    }
}

// o comando é só dado: cabe numa fila
data class Comando(val pedido: String, val alvo: Estado)

val pedidos = mutableMapOf<String, Estado>()

fun executar(c: Comando): String {
    val atual = pedidos.getValue(c.pedido)
    if (atual == c.alvo) return "repetido, ignorado"
    if (c.alvo !in atual.seguintes())
        return "recusado: $atual -> ${c.alvo}"
    pedidos[c.pedido] = c.alvo
    return "ok: $atual -> ${c.alvo}"
}

fun main() {
    pedidos["P1"] = Estado.CRIADO
    val fila = ArrayDeque(listOf(
        Comando("P1", Estado.ENVIADO),
        Comando("P1", Estado.PAGO),
        Comando("P1", Estado.PAGO),
        Comando("P1", Estado.ENVIADO),
        Comando("P1", Estado.CANCELADO)))
    while (fila.isNotEmpty())
        println(executar(fila.removeFirst()))
}
```

```output
recusado: CRIADO -> ENVIADO
ok: CRIADO -> PAGO
repetido, ignorado
ok: PAGO -> ENVIADO
recusado: ENVIADO -> CANCELADO
```

```notes
12 = "O comando leva o id e o alvo, nunca o objeto vivo: o handler lê o estado atual."
18 = "Entrega repetida: já está no alvo, então não há nada a fazer."
```

```python name=fluxo_pedido.py
from dataclasses import dataclass
from enum import StrEnum


class Estado(StrEnum):
    CRIADO = "CRIADO"
    PAGO = "PAGO"
    ENVIADO = "ENVIADO"
    CANCELADO = "CANCELADO"


SEGUINTES = {
    Estado.CRIADO: {Estado.PAGO, Estado.CANCELADO},
    Estado.PAGO: {Estado.ENVIADO, Estado.CANCELADO},
    Estado.ENVIADO: set(),
    Estado.CANCELADO: set(),
}


# o comando é só dado: cabe numa fila
@dataclass(frozen=True)
class Comando:
    pedido: str
    alvo: Estado


pedidos: dict[str, Estado] = {}


def executar(c: Comando) -> str:
    atual = pedidos.get(c.pedido)
    if atual is None:
        return "pedido desconhecido"
    if atual == c.alvo:
        return "repetido, ignorado"
    if c.alvo not in SEGUINTES[atual]:
        return f"recusado: {atual} -> {c.alvo}"
    pedidos[c.pedido] = c.alvo
    return f"ok: {atual} -> {c.alvo}"


pedidos["P1"] = Estado.CRIADO
fila = [
    Comando("P1", Estado.ENVIADO),
    Comando("P1", Estado.PAGO),
    Comando("P1", Estado.PAGO),
    Comando("P1", Estado.ENVIADO),
    Comando("P1", Estado.CANCELADO),
]
for c in fila:
    print(executar(c))
```

```output
recusado: CRIADO -> ENVIADO
ok: CRIADO -> PAGO
repetido, ignorado
ok: PAGO -> ENVIADO
recusado: ENVIADO -> CANCELADO
```

```notes
12 = "Cada estado precisa de uma entrada: sem ela, `SEGUINTES[atual]` só levanta `KeyError` na execução."
22 = "O comando leva o id e o alvo, nunca o objeto vivo: o handler lê o estado atual."
34 = "Entrega repetida: já está no alvo, então não há nada a fazer."
```

```typescript name=fluxo-pedido.ts
type Estado = "CRIADO" | "PAGO" | "ENVIADO" | "CANCELADO";

const SEGUINTES: Record<Estado, Estado[]> = {
  CRIADO: ["PAGO", "CANCELADO"],
  PAGO: ["ENVIADO", "CANCELADO"],
  ENVIADO: [],
  CANCELADO: [],
};

// o comando é só dado: cabe numa fila
type Comando = { pedido: string; alvo: Estado };

const pedidos = new Map<string, Estado>();

function executar(c: Comando): string {
  const atual = pedidos.get(c.pedido);
  if (atual === undefined) return "pedido desconhecido";
  if (atual === c.alvo) return "repetido, ignorado";
  if (!SEGUINTES[atual].includes(c.alvo))
    return `recusado: ${atual} -> ${c.alvo}`;
  pedidos.set(c.pedido, c.alvo);
  return `ok: ${atual} -> ${c.alvo}`;
}

pedidos.set("P1", "CRIADO");
const fila: Comando[] = [
  { pedido: "P1", alvo: "ENVIADO" },
  { pedido: "P1", alvo: "PAGO" },
  { pedido: "P1", alvo: "PAGO" },
  { pedido: "P1", alvo: "ENVIADO" },
  { pedido: "P1", alvo: "CANCELADO" },
];
for (const c of fila) console.log(executar(c));
```

```output
recusado: CRIADO -> ENVIADO
ok: CRIADO -> PAGO
repetido, ignorado
ok: PAGO -> ENVIADO
recusado: ENVIADO -> CANCELADO
```

```notes
3 = "`Record<Estado, Estado[]>` exige uma entrada por estado: um estado novo sem a sua não compila."
11 = "O comando leva o id e o alvo, nunca o objeto vivo: o handler lê o estado atual."
18 = "Entrega repetida: já está no alvo, então não há nada a fazer."
```

```go name=fluxo_pedido.go
package main

import (
	"fmt"
	"slices"
)

type Estado string

const (
	Criado    Estado = "CRIADO"
	Pago      Estado = "PAGO"
	Enviado   Estado = "ENVIADO"
	Cancelado Estado = "CANCELADO"
)

var seguintes = map[Estado][]Estado{
	Criado: {Pago, Cancelado},
	Pago:   {Enviado, Cancelado},
}

// o comando é só dado: cabe numa fila
type Comando struct {
	Pedido string
	Alvo   Estado
}

var pedidos = map[string]Estado{}

func executar(c Comando) string {
	atual := pedidos[c.Pedido]
	if atual == c.Alvo {
		return "repetido, ignorado"
	}
	if !slices.Contains(seguintes[atual], c.Alvo) {
		return fmt.Sprintf("recusado: %s -> %s", atual, c.Alvo)
	}
	pedidos[c.Pedido] = c.Alvo
	return fmt.Sprintf("ok: %s -> %s", atual, c.Alvo)
}

func main() {
	pedidos["P1"] = Criado
	fila := []Comando{
		{"P1", Enviado},
		{"P1", Pago},
		{"P1", Pago},
		{"P1", Enviado},
		{"P1", Cancelado},
	}
	for _, c := range fila {
		fmt.Println(executar(c))
	}
}
```

```output
recusado: CRIADO -> ENVIADO
ok: CRIADO -> PAGO
repetido, ignorado
ok: PAGO -> ENVIADO
recusado: ENVIADO -> CANCELADO
```

```notes
23 = "O comando leva o id e o alvo, nunca o objeto vivo: o handler lê o estado atual."
32 = "Entrega repetida: já está no alvo, então não há nada a fazer."
```

```csharp name=fluxo_pedido.cs
var pedidos = new Dictionary<string, Estado> { ["P1"] = Estado.Criado };
var fila = new Queue<Comando>([
    new("P1", Estado.Enviado),
    new("P1", Estado.Pago),
    new("P1", Estado.Pago),
    new("P1", Estado.Enviado),
    new("P1", Estado.Cancelado)]);
while (fila.TryDequeue(out var c))
{
    Console.WriteLine(Executar(c));
}

string Executar(Comando c)
{
    var atual = pedidos[c.Pedido];
    if (atual == c.Alvo) return "repetido, ignorado";
    if (!Seguintes(atual).Contains(c.Alvo))
        return $"recusado: {atual} -> {c.Alvo}";
    pedidos[c.Pedido] = c.Alvo;
    return $"ok: {atual} -> {c.Alvo}";
}

static Estado[] Seguintes(Estado s) => s switch
{
    Estado.Criado => [Estado.Pago, Estado.Cancelado],
    Estado.Pago => [Estado.Enviado, Estado.Cancelado],
    _ => [],
};

// o comando é só dado: cabe numa fila
record Comando(string Pedido, Estado Alvo);

enum Estado { Criado, Pago, Enviado, Cancelado }
```

```output
recusado: Criado -> Enviado
ok: Criado -> Pago
repetido, ignorado
ok: Pago -> Enviado
recusado: Enviado -> Cancelado
```

```notes
15 = "O comando leva o id e o alvo, nunca o objeto vivo: o handler lê o estado atual."
16 = "Reentrega: já está no alvo, então não há nada a fazer."
```

```ruby name=fluxo_pedido.rb
SEGUINTES = {
  criado: %i[pago cancelado],
  pago: %i[enviado cancelado],
  enviado: [],
  cancelado: []
}.freeze

# o comando é só dado: cabe numa fila
Comando = Data.define(:pedido, :alvo)

def executar(pedidos, comando)
  atual = pedidos.fetch(comando.pedido)
  return "repetido, ignorado" if atual == comando.alvo

  passo = "#{atual} -> #{comando.alvo}"
  permitidos = SEGUINTES.fetch(atual)
  return "recusado: #{passo}" unless permitidos.include?(comando.alvo)

  pedidos[comando.pedido] = comando.alvo
  "ok: #{passo}"
end

pedidos = { "P1" => :criado }
fila = %i[enviado pago pago enviado cancelado].map do |alvo|
  Comando.new(pedido: "P1", alvo:)
end
puts executar(pedidos, fila.shift) until fila.empty?
```

```output
recusado: criado -> enviado
ok: criado -> pago
repetido, ignorado
ok: pago -> enviado
recusado: enviado -> cancelado
```

```notes
9 = "O comando leva o id e o alvo, nunca o objeto vivo: o handler lê o estado atual."
13 = "Reentrega: já está no alvo, então não há o que fazer."
16 = "Todo estado precisa de entrada: sem ela, `fetch` levanta `KeyError`, só em execução."
```

## incidente-cota.log

{{quiz:c6-incident-1}}

# Padrões estruturais: fachada e composição

- Facade dá uma entrada simples para vários serviços; um BFF é a fachada feita para um tipo de cliente.
- Composite trata uma regra e um grupo de regras pela mesma interface, e dá para aninhar.
- Os dois cobram preço: a fachada vira classe-deus, e a árvore de regras esconde por que algo falhou.


## ideia.md

```md
# Uma porta na frente, uma árvore por dentro
- **Facade**: quem chama faz um pedido; a fachada orquestra os serviços e monta a resposta.
- **BFF** (Backend for Frontend): um back-end por cliente (app, web), com o formato que cada tela pede.
- Parte opcional fora do ar não precisa derrubar a tela inteira.
- **Composite**: `todas`, `alguma` e as folhas têm a mesma interface. É a base do padrão Specification.
- Cuidado: "todas" de uma lista vazia é verdadeiro.
- **Bridge**: separa duas dimensões que variam (notificação e canal). **Flyweight**: compartilha a parte imutável de muitos objetos.
```

## Regras.java

```java
import java.util.*;

public class Regras {
    record Carrinho(int centavos, boolean primeiraCompra,
        String uf) {}

    interface Regra {
        boolean vale(Carrinho c);
    }

    // folhas
    static Regra minimo(int v) {
        return c -> c.centavos() >= v;
    }
    static Regra naUf(String uf) {
        return c -> c.uf().equals(uf);
    }
    static final Regra NOVATO = Carrinho::primeiraCompra;

    // compostos: também são Regra
    static Regra todas(Regra... partes) {
        return c -> Arrays.stream(partes)
            .allMatch(r -> r.vale(c));
    }
    static Regra alguma(Regra... partes) {
        return c -> Arrays.stream(partes)
            .anyMatch(r -> r.vale(c));
    }

    public static void main(String[] args) {
        Regra freteGratis = alguma(
            minimo(20_000),
            todas(NOVATO, naUf("SP")));
        var carrinhos = List.of(
            new Carrinho(25_000, false, "BA"),
            new Carrinho(5_000, true, "SP"),
            new Carrinho(5_000, true, "BA"));
        for (var c : carrinhos)
            System.out.println(c.uf() + " "
                + c.centavos() + " "
                + freteGratis.vale(c));
        System.out.println("todas() vazia: "
            + todas().vale(carrinhos.get(2)));
    }
}
```

```output
BA 25000 true
SP 5000 true
BA 5000 false
todas() vazia: true
```

```notes
21 = "Um grupo devolve a mesma interface da folha: dá para pôr grupo dentro de grupo."
42 = "Verdade vazia: sem regra nenhuma, o carrinho ganha frete grátis."
```

```kotlin name=regras.kt
data class Carrinho(val centavos: Int, val primeiraCompra: Boolean,
    val uf: String)

fun interface Regra {
    fun vale(c: Carrinho): Boolean
}

// folhas
fun minimo(v: Int) = Regra { it.centavos >= v }
fun naUf(uf: String) = Regra { it.uf == uf }
val NOVATO = Regra { it.primeiraCompra }

// compostos: também são Regra
fun todas(vararg partes: Regra) = Regra { c ->
    partes.all { it.vale(c) }
}
fun alguma(vararg partes: Regra) = Regra { c ->
    partes.any { it.vale(c) }
}

fun main() {
    val freteGratis = alguma(
        minimo(20_000),
        todas(NOVATO, naUf("SP")))
    val carrinhos = listOf(
        Carrinho(25_000, false, "BA"),
        Carrinho(5_000, true, "SP"),
        Carrinho(5_000, true, "BA"))
    for (c in carrinhos)
        println("${c.uf} ${c.centavos} ${freteGratis.vale(c)}")
    println("todas() vazia: ${todas().vale(carrinhos[2])}")
}
```

```output
BA 25000 true
SP 5000 true
BA 5000 false
todas() vazia: true
```

```notes
14 = "Um grupo devolve a mesma interface da folha: dá para pôr grupo dentro de grupo."
31 = "Verdade vazia: sem regra nenhuma, o carrinho ganha frete grátis."
```

```python name=regras.py
from collections.abc import Callable
from dataclasses import dataclass


@dataclass
class Carrinho:
    centavos: int
    primeira_compra: bool
    uf: str


Regra = Callable[[Carrinho], bool]


# folhas
def minimo(v: int) -> Regra:
    return lambda c: c.centavos >= v


def na_uf(uf: str) -> Regra:
    return lambda c: c.uf == uf


def novato(c: Carrinho) -> bool:
    return c.primeira_compra


# compostos: também são Regra
def todas(*partes: Regra) -> Regra:
    return lambda c: all(r(c) for r in partes)


def alguma(*partes: Regra) -> Regra:
    return lambda c: any(r(c) for r in partes)


frete_gratis = alguma(
    minimo(20_000),
    todas(novato, na_uf("SP")))
carrinhos = [
    Carrinho(25_000, False, "BA"),
    Carrinho(5_000, True, "SP"),
    Carrinho(5_000, True, "BA"),
]
for c in carrinhos:
    print(c.uf, c.centavos, frete_gratis(c))
print("todas() vazia:", todas()(carrinhos[2]))
```

```output
BA 25000 True
SP 5000 True
BA 5000 False
todas() vazia: True
```

```notes
29 = "Um grupo devolve o mesmo tipo da folha: dá para pôr grupo dentro de grupo."
47 = "Verdade vazia: sem regra nenhuma, o carrinho ganha frete grátis."
```

```typescript name=regras.ts
type Carrinho = {
  centavos: number;
  primeiraCompra: boolean;
  uf: string;
};
type Regra = (c: Carrinho) => boolean;

// folhas
const minimo = (v: number): Regra =>
  (c) => c.centavos >= v;
const naUf = (uf: string): Regra =>
  (c) => c.uf === uf;
const NOVATO: Regra = (c) => c.primeiraCompra;

// compostos: também são Regra
const todas = (...partes: Regra[]): Regra =>
  (c) => partes.every((r) => r(c));
const alguma = (...partes: Regra[]): Regra =>
  (c) => partes.some((r) => r(c));

const freteGratis = alguma(
  minimo(20_000),
  todas(NOVATO, naUf("SP")));
const carrinhos: Carrinho[] = [
  { centavos: 25_000, primeiraCompra: false, uf: "BA" },
  { centavos: 5_000, primeiraCompra: true, uf: "SP" },
  { centavos: 5_000, primeiraCompra: true, uf: "BA" },
];
for (const c of carrinhos)
  console.log(c.uf, c.centavos, freteGratis(c));
console.log("todas() vazia:", todas()(carrinhos[2]));
```

```output
BA 25000 true
SP 5000 true
BA 5000 false
todas() vazia: true
```

```notes
16 = "Um grupo devolve o mesmo tipo da folha: dá para pôr grupo dentro de grupo."
31 = "Verdade vazia: sem regra nenhuma, o carrinho ganha frete grátis."
```

```go name=regras.go
package main

import "fmt"

type Carrinho struct {
	Centavos       int
	PrimeiraCompra bool
	UF             string
}

type Regra func(Carrinho) bool

// folhas
func minimo(v int) Regra {
	return func(c Carrinho) bool { return c.Centavos >= v }
}

func naUF(uf string) Regra {
	return func(c Carrinho) bool { return c.UF == uf }
}

func novato(c Carrinho) bool { return c.PrimeiraCompra }

// compostos: também são Regra
func todas(partes ...Regra) Regra {
	return func(c Carrinho) bool {
		for _, r := range partes {
			if !r(c) {
				return false
			}
		}
		return true
	}
}

func alguma(partes ...Regra) Regra {
	return func(c Carrinho) bool {
		for _, r := range partes {
			if r(c) {
				return true
			}
		}
		return false
	}
}

func main() {
	freteGratis := alguma(
		minimo(20_000),
		todas(novato, naUF("SP")))
	carrinhos := []Carrinho{
		{25_000, false, "BA"},
		{5_000, true, "SP"},
		{5_000, true, "BA"},
	}
	for _, c := range carrinhos {
		fmt.Println(c.UF, c.Centavos, freteGratis(c))
	}
	fmt.Println("todas() vazia:", todas()(carrinhos[2]))
}
```

```output
BA 25000 true
SP 5000 true
BA 5000 false
todas() vazia: true
```

```notes
25 = "Um grupo devolve o mesmo tipo da folha: dá para pôr grupo dentro de grupo."
59 = "Verdade vazia: sem regra nenhuma, o carrinho ganha frete grátis."
```

```csharp name=regras.cs
Rule novato = c => c.PrimeiraCompra;

Rule freteGratis = Alguma(
    Minimo(20_000),
    Todas(novato, NaUf("SP")));
Carrinho[] carrinhos = [
    new(25_000, false, "BA"),
    new(5_000, true, "SP"),
    new(5_000, true, "BA")];
foreach (var c in carrinhos)
{
    Console.WriteLine($"{c.Uf} {c.Centavos} {freteGratis(c)}");
}
Console.WriteLine($"Todas() vazia: {Todas()(carrinhos[2])}");

// folhas
static Rule Minimo(int v) => c => c.Centavos >= v;
static Rule NaUf(string uf) => c => c.Uf == uf;

// compostos: também são Rule
static Rule Todas(params Rule[] partes) => c => partes.All(r => r(c));
static Rule Alguma(params Rule[] partes) => c => partes.Any(r => r(c));

record Carrinho(int Centavos, bool PrimeiraCompra, string Uf);

delegate bool Rule(Carrinho c);
```

```output
BA 25000 True
SP 5000 True
BA 5000 False
Todas() vazia: True
```

```notes
14 = "Verdade vazia: sem nenhuma regra, o carrinho ganha frete grátis."
22 = "Um grupo devolve o mesmo tipo de uma folha: dá para pôr grupo dentro de grupo."
```

```ruby name=regras.rb
Carrinho = Data.define(:centavos, :primeira_compra, :uf)

# folhas
def minimo(valor) = ->(carrinho) { carrinho.centavos >= valor }
def na_uf(sigla) = ->(carrinho) { carrinho.uf == sigla }

NOVATO = lambda(&:primeira_compra)

# compostos: também são regra
def todas(*partes) = ->(c) { partes.all? { |regra| regra.call(c) } }
def alguma(*partes) = ->(c) { partes.any? { |regra| regra.call(c) } }

frete_gratis = alguma(
  minimo(20_000),
  todas(NOVATO, na_uf("SP"))
)
carrinhos = [
  Carrinho.new(centavos: 25_000, primeira_compra: false, uf: "BA"),
  Carrinho.new(centavos: 5_000, primeira_compra: true, uf: "SP"),
  Carrinho.new(centavos: 5_000, primeira_compra: true, uf: "BA")
]
carrinhos.each do |c|
  puts "#{c.uf} #{c.centavos} #{frete_gratis.call(c)}"
end
puts "todas() vazia: #{todas.call(carrinhos.last)}"
```

```output
BA 25000 true
SP 5000 true
BA 5000 false
todas() vazia: true
```

```notes
10 = "Um grupo devolve o mesmo tipo de coisa que uma folha: dá para pôr grupo dentro de grupo."
25 = "Verdade por vacuidade: sem nenhuma regra, o carrinho ganha frete grátis."
```

## TelaInicial.java

```java
import java.util.*;
import java.util.function.Supplier;

public class TelaInicial {
    record Resposta(String saudacao, int abertos,
        List<String> sugestoes) {}

    static class Fachada {
        final Supplier<String> perfil;
        final Supplier<List<String>> pedidos;
        final Supplier<List<String>> vitrine;

        Fachada(Supplier<String> perfil,
                Supplier<List<String>> pedidos,
                Supplier<List<String>> vitrine) {
            this.perfil = perfil;
            this.pedidos = pedidos;
            this.vitrine = vitrine;
        }

        Resposta inicial() {
            List<String> sugestoes;
            try {
                sugestoes = vitrine.get();
            } catch (RuntimeException e) {
                sugestoes = List.of(); // opcional
            }
            return new Resposta("Oi, " + perfil.get(),
                pedidos.get().size(), sugestoes);
        }
    }

    public static void main(String[] args) {
        var fachada = new Fachada(
            () -> "Lia",
            () -> List.of("P7", "P9"),
            () -> {
                throw new IllegalStateException("fora");
            });
        System.out.println(fachada.inicial());
    }
}
```

```output
Resposta[saudacao=Oi, Lia, abertos=2, sugestoes=[]]
```

```notes
26 = "Só a vitrine é opcional; perfil e pedidos continuam propagando a falha."
```

```kotlin name=tela_inicial.kt
data class Resposta(val saudacao: String, val abertos: Int,
    val sugestoes: List<String>)

class Fachada(
    private val perfil: () -> String,
    private val pedidos: () -> List<String>,
    private val vitrine: () -> List<String>,
) {
    fun inicial(): Resposta {
        val sugestoes = try {
            vitrine()
        } catch (e: IllegalStateException) {
            emptyList() // opcional
        }
        return Resposta("Oi, ${perfil()}",
            pedidos().size, sugestoes)
    }
}

fun main() {
    val fachada = Fachada(
        perfil = { "Lia" },
        pedidos = { listOf("P7", "P9") },
        vitrine = { error("fora") })
    println(fachada.inicial())
}
```

```output
Resposta(saudacao=Oi, Lia, abertos=2, sugestoes=[])
```

```notes
13 = "Só a vitrine é opcional; perfil e pedidos continuam propagando a falha."
```

```python name=tela_inicial.py
from collections.abc import Callable


class Fachada:
    def __init__(self, perfil: Callable[[], str],
                 pedidos: Callable[[], list[str]],
                 vitrine: Callable[[], list[str]]) -> None:
        self.perfil = perfil
        self.pedidos = pedidos
        self.vitrine = vitrine

    def inicial(self) -> dict[str, object]:
        try:
            sugestoes = self.vitrine()
        except ConnectionError:
            sugestoes = []  # opcional
        return {
            "saudacao": "Oi, " + self.perfil(),
            "abertos": len(self.pedidos()),
            "sugestoes": sugestoes,
        }


def vitrine_fora() -> list[str]:
    raise ConnectionError("fora")


fachada = Fachada(lambda: "Lia", lambda: ["P7", "P9"], vitrine_fora)
print(fachada.inicial())
```

```output
{'saudacao': 'Oi, Lia', 'abertos': 2, 'sugestoes': []}
```

```notes
15 = "Só a vitrine é opcional; perfil e pedidos continuam propagando a falha."
```

```typescript name=tela-inicial.ts
type Fonte<T> = () => Promise<T>;

class Fachada {
  readonly perfil: Fonte<string>;
  readonly pedidos: Fonte<string[]>;
  readonly vitrine: Fonte<string[]>;

  constructor(perfil: Fonte<string>,
      pedidos: Fonte<string[]>,
      vitrine: Fonte<string[]>) {
    this.perfil = perfil;
    this.pedidos = pedidos;
    this.vitrine = vitrine;
  }

  async inicial() {
    let sugestoes: string[];
    try {
      sugestoes = await this.vitrine();
    } catch {
      sugestoes = []; // opcional
    }
    return {
      saudacao: "Oi, " + (await this.perfil()),
      abertos: (await this.pedidos()).length,
      sugestoes,
    };
  }
}

const fachada = new Fachada(
  async () => "Lia",
  async () => ["P7", "P9"],
  async () => {
    throw new Error("fora");
  });
console.log(await fachada.inicial());
```

```output
{ saudacao: 'Oi, Lia', abertos: 2, sugestoes: [] }
```

```notes
21 = "Só a vitrine é opcional; perfil e pedidos continuam propagando a falha."
```

```go name=tela_inicial.go
package main

import (
	"errors"
	"fmt"
)

type Resposta struct {
	Saudacao  string
	Abertos   int
	Sugestoes []string
}

type Fachada struct {
	Perfil  func() (string, error)
	Pedidos func() ([]string, error)
	Vitrine func() ([]string, error)
}

func (f Fachada) Inicial() (Resposta, error) {
	sugestoes, err := f.Vitrine()
	if err != nil {
		sugestoes = nil // opcional
	}
	nome, err := f.Perfil()
	if err != nil {
		return Resposta{}, err
	}
	pedidos, err := f.Pedidos()
	if err != nil {
		return Resposta{}, err
	}
	return Resposta{"Oi, " + nome, len(pedidos), sugestoes}, nil
}

func main() {
	fachada := Fachada{
		Perfil: func() (string, error) { return "Lia", nil },
		Pedidos: func() ([]string, error) {
			return []string{"P7", "P9"}, nil
		},
		Vitrine: func() ([]string, error) {
			return nil, errors.New("fora")
		},
	}
	r, err := fachada.Inicial()
	if err != nil {
		panic(err)
	}
	fmt.Printf("%+v\n", r)
}
```

```output
{Saudacao:Oi, Lia Abertos:2 Sugestoes:[]}
```

```notes
23 = "Só a vitrine é opcional; o erro do perfil e o dos pedidos continuam subindo."
```

```csharp name=tela_inicial.cs
var fachada = new Fachada(
    () => Task.FromResult("Lia"),
    () => Task.FromResult<string[]>(["P7", "P9"]),
    () => Task.FromException<string[]>(new InvalidOperationException("fora")));
Console.WriteLine(await fachada.InicialAsync());

sealed class Fachada(
    Func<Task<string>> perfil,
    Func<Task<string[]>> pedidos,
    Func<Task<string[]>> vitrine)
{
    public async Task<Resposta> InicialAsync()
    {
        string[] sugestoes;
        try
        {
            sugestoes = await vitrine();
        }
        catch (InvalidOperationException)
        {
            sugestoes = []; // opcional
        }
        var open = await pedidos();
        return new($"Oi, {await perfil()}", open.Length, sugestoes.Length);
    }
}

record Resposta(string Saudacao, int Abertos, int Sugestoes);
```

```output
Resposta { Saudacao = Oi, Lia, Abertos = 2, Sugestoes = 0 }
```

```notes
21 = "Só a vitrine é opcional; perfil e pedidos continuam propagando a falha."
```

```ruby name=tela_inicial.rb
Resposta = Data.define(:saudacao, :abertos, :sugestoes)

class Fachada
  def initialize(perfil:, pedidos:, vitrine:)
    @perfil = perfil
    @pedidos = pedidos
    @vitrine = vitrine
  end

  def inicial
    Resposta.new(saudacao: "Oi, #{@perfil.call}",
                 abertos: @pedidos.call.size,
                 sugestoes: sugestoes)
  end

  private

  # opcional: com a vitrine fora, a lista vem vazia
  def sugestoes
    @vitrine.call
  rescue IOError
    []
  end
end

fachada = Fachada.new(
  perfil: -> { "Lia" },
  pedidos: -> { %w[P7 P9] },
  vitrine: -> { raise IOError, "fora" }
)
puts fachada.inicial.inspect
```

```output
#<data Resposta saudacao="Oi, Lia", abertos=2, sugestoes=[]>
```

```notes
21 = "Só a vitrine é opcional; perfil e pedidos continuam propagando a falha."
```

```panel
kind = "list"
title = "Antes de criar a fachada"
items = [
  "Se ela só repassa uma chamada, ela não simplifica nada.",
  "Regra de negócio fica nos serviços, não na fachada.",
  "Uma fachada por caso de uso ou cliente, não uma para o sistema inteiro.",
]
```

## armadilha-fachada.java

{{quiz:c7-trap-1}}

# Mais fundo: o que o entrevistador cava

- Filtro @Component dentro da cadeia de segurança roda duas vezes.
- No AFTER_COMMIT, gravar exige REQUIRES_NEW, e efeito obrigatório vai para outbox, porque evento em memória some na queda.
- Retry por fora do breaker conta cada tentativa; por dentro, só o resultado.

## incidente-filtro.log

{{quiz:c5-incident-1}}

## limites.md

```md
# Os limites do proxy e do evento
- O proxy tem fronteira física: `this.reservar()` não passa por ele (detalhe no Vale).
- Repository num listener AFTER_COMMIT entra na transação já terminada: não grava nada, sem exceção.
- A correção é `@Transactional(propagation = REQUIRES_NEW)`. Desde o Spring 6.1, outra propagação ali (salvo NOT_SUPPORTED) derruba a subida.
- Evento de aplicação vive em memória: queda entre o commit e o listener o perde. Efeito obrigatório vai para outbox ou para o registro do Modulith.
- Escolher implementação pelo nome sem `getBean`: `Map<String, Interface>` injetado, ou `ObjectProvider` para instância preguiçosa, opcional ou nova.
```

```ruby name=limites.md
# Os limites do invólucro e do callback
- Um objeto invólucro tem fronteira: `self.reservar` dentro do objeto embrulhado não passa por ele. `prepend` embrulha essas chamadas também.
- `after_commit` roda depois que a transação acabou: o que ele faz já não está coberto por ela.
- Um erro levantado ali chega a quem chamou, mas a linha já está gravada.
- Um callback em memória morre com o processo. Efeito obrigatório vai para uma tabela de outbox, gravada na mesma transação.
```

```panel
kind = "flow"
title = "Ordem dos decorators"
caption = "Com o circuito aberto, o retry falha rápido. Retry por dentro: o breaker vê só o resultado final. Seja qual for a ordem, retry só envolve operação idempotente."
steps = [
  "retry por fora",
  "breaker",
  "gateway",
]
```
