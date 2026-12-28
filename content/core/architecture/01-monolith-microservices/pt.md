+++
title = "Monólito, SOA e microsserviços"
npc = "Construtor de Pontes Eleutério"
hello = [
  "Toda ponte que eu levanto é mais uma coisa que pode cair.",
  "Antes de pedir ponte nova, me diga: quem cuida da ilha do outro lado?",
]
after = "Ponte boa liga times, não tabelas. E se levanta uma de cada vez."

[techniques.serial-multiplies]
name = "Série multiplica"
desc = "Dependências síncronas em série multiplicam a disponibilidade; paralelo só encurta a latência, e réplica é que compensa a cadeia."

[techniques.team-boundary]
name = "Fronteira do time"
desc = "O serviço segue a fronteira do time e do domínio, com banco próprio; fronteira que corta time ou divide tabela vira monólito distribuído."

[techniques.strangler-fig]
name = "Strangler fig"
desc = "Uma fachada desvia uma capacidade por vez para o serviço novo, e o resto continua no monólito; voltar é apagar a rota."
+++

# Cada ponte custa

- Monólito é uma unidade de deploy: chamar outra parte é chamar um método, e uma transação cobre tudo.
- Cada fronteira troca nanossegundos por rede: em série a latência soma e a disponibilidade multiplica. 3 de 99,9% dão 99,7%, uns 130 min fora por mês contra 43.
- Paralelo só encurta a latência. Quem compensa a cadeia é réplica, ou tirar a dependência do caminho síncrono.
- @Transactional não atravessa a rede: o que o outro serviço já confirmou, o rollback não desfaz.

## ideia.md

```md
# Cada ponte custa
- **Monólito**: um artefato, um processo, um banco. Chamar outra parte é chamar um método, e uma transação **ACID** (Atomicity, Consistency, Isolation, Durability; Atomicidade, Consistência, Isolamento, Durabilidade) cobre tudo.
- **Microsserviços**: cada ilha com seu banco e sua transação, conversando pela rede, em geral por **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto).
- Cada fronteira troca um método de nanossegundos por uma chamada de rede, mais lenta e que falha.
- **Em série**, latências somam e disponibilidades **multiplicam**. **Em paralelo**, vale a latência da mais lenta, mas a disponibilidade segue multiplicando.
- A pergunta é qual conjunto de problemas a empresa prefere: código acoplado, ou rede, dados e operação.
```

```notes
4 = "Medido na página: método ~137 ns, HTTP em localhost ~192 µs, uns 1.400x, sem rede real no meio."
```

```panel
kind = "table"
title = "Três estilos"
header = ["Estilo", "Deploy", "Comunicação", "Dados"]
rows = [
  ["Monólito", "uma unidade", "chamada de método", "um banco, transação única"],
  ["Monólito modular", "uma unidade", "interface pública do módulo, eventos internos", "um banco, tabelas por módulo"],
  ["Microsserviços", "uma por serviço", "HTTP, eventos", "um banco por serviço"],
]
```

## Disponibilidade.java

```java
import java.util.Locale;

public class Disponibilidade {
    static final double MIN_MES = 30 * 24 * 60;

    // em série: só funciona se TODAS funcionarem
    static double serie(double... partes) {
        double a = 1;
        for (double p : partes) a *= p;
        return a;
    }

    static void mostrar(String nome, double a) {
        System.out.printf(Locale.ROOT,
            "%-13s %8.4f%% %6.1f min/mês fora%n",
            nome, a * 100, (1 - a) * MIN_MES);
    }

    public static void main(String[] args) {
        double s = 0.999;
        mostrar("monólito", s);
        mostrar("3 em série", serie(s, s, s));
        mostrar("6 em série", serie(s, s, s, s, s, s));
        double par = 1 - Math.pow(1 - s, 2);
        mostrar("3 c/ réplica", serie(par, par, par));

        // latência: série soma, paralelo vale a pior
        int ped = 12, est = 18, pag = 25;
        System.out.println("série:    "
            + (ped + est + pag) + " ms");
        System.out.println("paralelo: "
            + (ped + Math.max(est, pag)) + " ms");
    }
}
```

```output
monólito       99.9000%   43.2 min/mês fora
3 em série     99.7003%  129.5 min/mês fora
6 em série     99.4015%  258.6 min/mês fora
3 c/ réplica   99.9997%    0.1 min/mês fora
série:    55 ms
paralelo: 37 ms
```

```notes
24 = "Duas réplicas só caem juntas se as duas falharem. Supõe falhas independentes: réplicas na mesma zona ou com o mesmo bug caem juntas."
```

```kotlin name=disponibilidade.kt
import java.util.Locale

const val MIN_MES = 30 * 24 * 60.0

// em série: só funciona se TODAS funcionarem
fun serie(vararg partes: Double): Double =
    partes.fold(1.0) { a, p -> a * p }

fun mostrar(nome: String, a: Double) {
    println("%-13s %8.4f%% %6.1f min/mês fora".format(
        Locale.ROOT, nome, a * 100, (1 - a) * MIN_MES))
}

fun main() {
    val s = 0.999
    mostrar("monólito", s)
    mostrar("3 em série", serie(s, s, s))
    mostrar("6 em série", serie(s, s, s, s, s, s))
    val par = 1 - (1 - s) * (1 - s)
    mostrar("3 c/ réplica", serie(par, par, par))

    // latência: série soma, paralelo vale a pior
    val ped = 12
    val est = 18
    val pag = 25
    println("série:    ${ped + est + pag} ms")
    println("paralelo: ${ped + maxOf(est, pag)} ms")
}
```

```output
monólito       99.9000%   43.2 min/mês fora
3 em série     99.7003%  129.5 min/mês fora
6 em série     99.4015%  258.6 min/mês fora
3 c/ réplica   99.9997%    0.1 min/mês fora
série:    55 ms
paralelo: 37 ms
```

```notes
19 = "Duas réplicas só caem juntas se as duas falharem. Supõe falhas independentes: réplicas na mesma zona ou com o mesmo bug caem juntas."
```

```python name=disponibilidade.py
import math

MIN_MES = 30 * 24 * 60


# em série: só funciona se TODAS funcionarem
def serie(*partes):
    return math.prod(partes)


def mostrar(nome, a):
    fora = (1 - a) * MIN_MES
    print(f"{nome:<13} {a * 100:8.4f}% {fora:6.1f} min/mês fora")


s = 0.999
mostrar("monólito", s)
mostrar("3 em série", serie(s, s, s))
mostrar("6 em série", serie(s, s, s, s, s, s))
par = 1 - (1 - s) ** 2
mostrar("3 c/ réplica", serie(par, par, par))

# latência: série soma, paralelo vale a pior
ped, est, pag = 12, 18, 25
print(f"série:    {ped + est + pag} ms")
print(f"paralelo: {ped + max(est, pag)} ms")
```

```output
monólito       99.9000%   43.2 min/mês fora
3 em série     99.7003%  129.5 min/mês fora
6 em série     99.4015%  258.6 min/mês fora
3 c/ réplica   99.9997%    0.1 min/mês fora
série:    55 ms
paralelo: 37 ms
```

```notes
20 = "Duas réplicas só caem juntas se as duas falharem. Supõe falhas independentes: réplicas na mesma zona ou com o mesmo bug caem juntas."
```

```typescript name=disponibilidade.ts
const MIN_MES = 30 * 24 * 60;

// em série: só funciona se TODAS funcionarem
function serie(...partes: number[]): number {
  return partes.reduce((total, p) => total * p, 1);
}

function mostrar(nome: string, a: number) {
  const noAr = (a * 100).toFixed(4).padStart(8);
  const fora = ((1 - a) * MIN_MES).toFixed(1).padStart(6);
  console.log(`${nome.padEnd(13)} ${noAr}% ${fora} min/mês fora`);
}

const s = 0.999;
mostrar("monólito", s);
mostrar("3 em série", serie(s, s, s));
mostrar("6 em série", serie(s, s, s, s, s, s));
const par = 1 - (1 - s) ** 2;
mostrar("3 c/ réplica", serie(par, par, par));

// latência: série soma, paralelo vale a pior
const ped = 12, est = 18, pag = 25;
console.log(`série:    ${ped + est + pag} ms`);
console.log(`paralelo: ${ped + Math.max(est, pag)} ms`);
```

```output
monólito       99.9000%   43.2 min/mês fora
3 em série     99.7003%  129.5 min/mês fora
6 em série     99.4015%  258.6 min/mês fora
3 c/ réplica   99.9997%    0.1 min/mês fora
série:    55 ms
paralelo: 37 ms
```

```notes
18 = "Duas réplicas só caem juntas se as duas falharem. Supõe falhas independentes: réplicas na mesma zona ou com o mesmo bug caem juntas."
```

```go name=disponibilidade.go
package main

import (
	"fmt"
	"math"
)

const minutosMes = 30 * 24 * 60

// em série: só funciona se TODAS funcionarem
func serie(partes ...float64) float64 {
	a := 1.0
	for _, p := range partes {
		a *= p
	}
	return a
}

func mostrar(nome string, a float64) {
	fmt.Printf("%-13s %8.4f%% %6.1f min/mês fora\n",
		nome, a*100, (1-a)*minutosMes)
}

func main() {
	s := 0.999
	mostrar("monólito", s)
	mostrar("3 em série", serie(s, s, s))
	mostrar("6 em série", serie(s, s, s, s, s, s))
	par := 1 - math.Pow(1-s, 2)
	mostrar("3 c/ réplica", serie(par, par, par))

	// latência: série soma, paralelo vale a pior
	ped, est, pag := 12, 18, 25
	fmt.Println("série:   ", ped+est+pag, "ms")
	fmt.Println("paralelo:", ped+max(est, pag), "ms")
}
```

```output
monólito       99.9000%   43.2 min/mês fora
3 em série     99.7003%  129.5 min/mês fora
6 em série     99.4015%  258.6 min/mês fora
3 c/ réplica   99.9997%    0.1 min/mês fora
série:    55 ms
paralelo: 37 ms
```

```notes
29 = "Caem juntas só se as duas falharem; réplicas com o mesmo bug caem juntas."
```

```csharp name=disponibilidade.cs
using System.Globalization;

var cultura = CultureInfo.GetCultureInfo("pt-BR");
const double MinutosPorMes = 30 * 24 * 60;

// em série: só funciona se TODAS funcionarem
static double Serie(params double[] partes) =>
    partes.Aggregate(1.0, (a, p) => a * p);

void Mostrar(string nome, double a)
{
    var fora = (1 - a) * MinutosPorMes;
    Console.WriteLine(string.Create(cultura,
        $"{nome,-13} {a * 100,8:F4}% {fora,6:F1} min/mês fora"));
}

var s = 0.999;
Mostrar("monólito", s);
Mostrar("3 em série", Serie(s, s, s));
Mostrar("6 em série", Serie(s, s, s, s, s, s));
var par = 1 - Math.Pow(1 - s, 2);
Mostrar("3 c/ réplica", Serie(par, par, par));

// latência: série soma, paralelo vale a pior
int pedido = 12, estoque = 18, pagamento = 25;
Console.WriteLine($"série:    {pedido + estoque + pagamento} ms");
var pior = Math.Max(estoque, pagamento);
Console.WriteLine($"paralelo: {pedido + pior} ms");
```

```output
monólito       99,9000%   43,2 min/mês fora
3 em série     99,7003%  129,5 min/mês fora
6 em série     99,4015%  258,6 min/mês fora
3 c/ réplica   99,9997%    0,1 min/mês fora
série:    55 ms
paralelo: 37 ms
```

```notes
21 = "Supõe falhas independentes entre réplicas."
```

```ruby name=disponibilidade.rb
MINUTOS_MES = 30 * 24 * 60

# em série: só funciona se TODAS funcionarem
def serie(*partes) = partes.reduce(1.0, :*)

def mostrar(nome, no_ar)
  fora = (1 - no_ar) * MINUTOS_MES
  puts format("%<nome>-13s %<pct>8.4f%% %<fora>6.1f min/mês fora",
              nome:, pct: no_ar * 100, fora:)
end

sozinho = 0.999
mostrar("monólito", sozinho)
mostrar("3 em série", serie(*[sozinho] * 3))
mostrar("6 em série", serie(*[sozinho] * 6))
replica = 1 - ((1 - sozinho)**2)
mostrar("3 c/ réplica", serie(*[replica] * 3))

# latência: série soma, paralelo vale a pior
pedidos = 12
estoque = 18
pagamento = 25
total = [pedidos, estoque, pagamento].sum
mais_lento = pedidos + [estoque, pagamento].max
puts "série:    #{total} ms"
puts "paralelo: #{mais_lento} ms"
```

```output
monólito       99.9000%   43.2 min/mês fora
3 em série     99.7003%  129.5 min/mês fora
6 em série     99.4015%  258.6 min/mês fora
3 c/ réplica   99.9997%    0.1 min/mês fora
série:    55 ms
paralelo: 37 ms
```

```notes
16 = "Só cai se as duas réplicas caírem, supondo falhas independentes."
```

```panel
kind = "bars"
title = "Minutos fora do ar por mês"
caption = "É esse número que entra no SLA (Service Level Agreement, Acordo de Nível de Serviço)."
unit = "min"
items = [
  { label = "monólito", value = 43.2, color = "ok", text = "43,2" },
  { label = "3 em série", value = 129.5, color = "num", text = "129,5" },
  { label = "6 em série", value = 258.6, color = "erro", text = "258,6" },
  { label = "3 c/ réplica", value = 0.1, color = "acento", text = "0,1" },
]
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-reserva.log

{{quiz:c1-incident-1}}

# Fronteira de time, não de tabela

- O motivo bom para microsserviços é organizacional: times que publicam sem esperar os outros. Raramente é escala.
- Pela Lei de Conway, fronteira que corta time vira reunião, e serviço que só sobe junto com outro é monólito distribuído.
- Divido por capacidade de negócio, com banco próprio; por entidade ou camada, toda mudança atravessa vários serviços.
- Com um ou dois times e domínio nebuloso, começo pelo monólito modular.
- SOA buscava reuso, com regras num ESB e banco compartilhado; microsserviços buscam autonomia, com lógica nas pontas e banco por serviço.

## ideia.md

```md
# Fronteira de time, não de tabela
- O motivo bom é **deploy independente**: times que publicam sem esperar os outros.
- **Lei de Conway**: o sistema copia a comunicação da organização. Fronteira que corta time vira reunião.
- Serviço que só sobe junto com outro é **monólito distribuído**: rede sem autonomia.
- Divida por **capacidade de negócio**, com banco próprio. Banco compartilhado é contrato implícito.
- Um ou dois times e domínio nebuloso? **Monólito modular** primeiro, como no Vale; extraia depois.
```

```notes
6 = "Prime Video, 2023: juntou num processo um fluxo distribuído e cortou mais de 90% do custo."
```

```panel
kind = "table"
title = "SOA (Service-Oriented Architecture, Arquitetura Orientada a Serviços) x microsserviços"
header = ["", "SOA", "Microsserviços"]
rows = [
  ["Objetivo", "reuso corporativo", "autonomia dos times"],
  ["Integração", "ESB (Enterprise Service Bus, Barramento de Serviços Corporativo) no meio, com regras", "pontas inteligentes, canais simples"],
  ["Dados", "banco compartilhado", "um banco por serviço"],
]
```

## Fronteiras.java

```java
import java.util.*;

public class Fronteiras {
    static List<String> MOD = List.of("pedidos",
        "pagamento", "estoque", "frete",
        "catalogo", "clientes", "nota");
    static List<String> TIME = List.of(
        "Checkout", "Checkout", "Logistica",
        "Logistica", "Catalogo", "Cadastro",
        "Cadastro");
    // chamadas síncronas do checkout
    static String[] CHECKOUT = {
        "pedidos clientes", "pedidos catalogo",
        "pedidos estoque", "pedidos frete",
        "pedidos pagamento", "frete estoque",
        "pagamento clientes"};
    // módulos que cada funcionalidade muda
    static String[] FUNCS = {
        "pedidos pagamento catalogo", // cupom
        "frete",           // nova transportadora
        "pagamento",       // Pix parcelado
        "estoque pedidos", // reserva por 15 min
        "nota clientes",   // nota fiscal nova
        "frete pedidos"};  // frete grátis

    // em quantos serviços caem esses módulos
    static int servicos(String mapa, String mods) {
        Set<Character> s = new HashSet<>();
        for (String m : mods.split(" "))
            s.add(mapa.charAt(MOD.indexOf(m)));
        return s.size();
    }

    static void corte(String nome, String mapa) {
        int rede = 0, coord = 0, doisTimes = 0;
        for (String c : CHECKOUT)
            if (servicos(mapa, c) > 1) rede++;
        for (String f : FUNCS)
            if (servicos(mapa, f) > 1) coord++;
        var times = new HashMap<Character,
            Set<String>>();
        for (int i = 0; i < MOD.size(); i++)
            times.computeIfAbsent(mapa.charAt(i),
                k -> new HashSet<>())
                .add(TIME.get(i));
        for (Set<String> t : times.values())
            if (t.size() > 1) doisTimes++;
        System.out.printf("%-11s %4d %6d %7d%n",
            nome, rede, coord, doisTimes);
    }

    public static void main(String[] args) {
        System.out.println(
            "corte       rede  coord  2 times");
        // dígito i = serviço do módulo i
        corte("monólito", "1111111");
        corte("entidade", "1234567");
        corte("capacidade", "1122344");
        corte("errado", "1221334");
    }
}
```

```output
corte       rede  coord  2 times
monólito       0      0       1
entidade       7      4       0
capacidade     5      3       0
errado         6      3       3
```

```notes
37 = "Chamada entre módulos de serviços diferentes vira rede: latência e mais um ponto de falha."
47 = "Serviço com dois times donos: cada deploy vira negociação. No monólito, os quatro times dividem um deploy."
57 = "Por entidade: 7 chamadas no checkout e 4 de 6 funcionalidades com deploy coordenado."
```

```kotlin name=fronteiras.kt
val MOD = listOf("pedidos", "pagamento", "estoque",
    "frete", "catalogo", "clientes", "nota")
val TIME = listOf("Checkout", "Checkout", "Logistica",
    "Logistica", "Catalogo", "Cadastro",
    "Cadastro")

// chamadas síncronas do checkout
val CHECKOUT = listOf(
    "pedidos clientes", "pedidos catalogo",
    "pedidos estoque", "pedidos frete",
    "pedidos pagamento", "frete estoque",
    "pagamento clientes")

// módulos que cada funcionalidade muda
val FUNCS = listOf(
    "pedidos pagamento catalogo", // cupom
    "frete",           // nova transportadora
    "pagamento",       // Pix parcelado
    "estoque pedidos", // reserva por 15 min
    "nota clientes",   // nota fiscal nova
    "frete pedidos")   // frete grátis

// em quantos serviços caem esses módulos
fun servicos(mapa: String, mods: String): Int =
    mods.split(" ")
        .map { mapa[MOD.indexOf(it)] }
        .toSet().size

fun corte(nome: String, mapa: String) {
    val rede = CHECKOUT.count { servicos(mapa, it) > 1 }
    val coord = FUNCS.count { servicos(mapa, it) > 1 }
    val doisTimes = MOD.indices
        .groupBy({ mapa[it] }, { TIME[it] })
        .values
        .count { it.toSet().size > 1 }
    println("%-11s %4d %6d %7d".format(
        nome, rede, coord, doisTimes))
}

fun main() {
    println("corte       rede  coord  2 times")
    // dígito i = serviço do módulo i
    corte("monólito", "1111111")
    corte("entidade", "1234567")
    corte("capacidade", "1122344")
    corte("errado", "1221334")
}
```

```output
corte       rede  coord  2 times
monólito       0      0       1
entidade       7      4       0
capacidade     5      3       0
errado         6      3       3
```

```notes
30 = "Chamada entre módulos de serviços diferentes vira rede: latência e mais um ponto de falha."
35 = "Serviço com dois times donos: cada deploy vira negociação. No monólito, os quatro times dividem um deploy."
44 = "Por entidade: 7 chamadas no checkout e 4 de 6 funcionalidades com deploy coordenado."
```

```python name=fronteiras.py
MOD = ["pedidos", "pagamento", "estoque", "frete",
       "catalogo", "clientes", "nota"]
TIME = ["Checkout", "Checkout", "Logistica", "Logistica",
        "Catalogo", "Cadastro", "Cadastro"]
# chamadas síncronas do checkout
CHECKOUT = [
    "pedidos clientes", "pedidos catalogo", "pedidos estoque",
    "pedidos frete", "pedidos pagamento", "frete estoque",
    "pagamento clientes"]
# módulos que cada funcionalidade muda
FUNCS = [
    "pedidos pagamento catalogo",  # cupom
    "frete",            # nova transportadora
    "pagamento",        # Pix parcelado
    "estoque pedidos",  # reserva por 15 min
    "nota clientes",    # nota fiscal nova
    "frete pedidos"]    # frete grátis


# em quantos serviços caem esses módulos
def servicos(mapa, mods):
    return len({mapa[MOD.index(m)] for m in mods.split()})


def corte(nome, mapa):
    rede = sum(servicos(mapa, c) > 1 for c in CHECKOUT)
    coord = sum(servicos(mapa, f) > 1 for f in FUNCS)
    times = {}
    for servico, time in zip(mapa, TIME):
        times.setdefault(servico, set()).add(time)
    dois_times = sum(len(t) > 1 for t in times.values())
    print(f"{nome:<11} {rede:4} {coord:6} {dois_times:7}")


print("corte       rede  coord  2 times")
# dígito i = serviço do módulo i
corte("monólito", "1111111")
corte("entidade", "1234567")
corte("capacidade", "1122344")
corte("errado", "1221334")
```

```output
corte       rede  coord  2 times
monólito       0      0       1
entidade       7      4       0
capacidade     5      3       0
errado         6      3       3
```

```notes
26 = "Chamada entre módulos de serviços diferentes vira rede: latência e mais um ponto de falha."
31 = "Serviço com dois times donos: cada deploy vira negociação. No monólito, os quatro times dividem um deploy."
38 = "Por entidade: 7 chamadas no checkout e 4 de 6 funcionalidades com deploy coordenado."
```

```typescript name=fronteiras.ts
const MOD = ["pedidos", "pagamento", "estoque", "frete",
  "catalogo", "clientes", "nota"];
const TIME = ["Checkout", "Checkout", "Logistica", "Logistica",
  "Catalogo", "Cadastro", "Cadastro"];
// chamadas síncronas do checkout
const CHECKOUT = [
  "pedidos clientes", "pedidos catalogo", "pedidos estoque",
  "pedidos frete", "pedidos pagamento", "frete estoque",
  "pagamento clientes"];
// módulos que cada funcionalidade muda
const FUNCS = [
  "pedidos pagamento catalogo", // cupom
  "frete",            // nova transportadora
  "pagamento",        // Pix parcelado
  "estoque pedidos",  // reserva por 15 min
  "nota clientes",    // nota fiscal nova
  "frete pedidos"];   // frete grátis

// em quantos serviços caem esses módulos
function servicos(mapa: string, mods: string): number {
  const alvos = mods.split(" ").map((m) => mapa[MOD.indexOf(m)]);
  return new Set(alvos).size;
}

function corte(nome: string, mapa: string) {
  const divididos = (lista: string[]) =>
    lista.filter((mods) => servicos(mapa, mods) > 1).length;
  const times = new Map<string, Set<string | undefined>>();
  [...mapa].forEach((servico, i) => {
    const donos = times.get(servico) ?? new Set();
    times.set(servico, donos.add(TIME[i]));
  });
  const mistos = [...times.values()].filter((t) => t.size > 1).length;
  const linha = [divididos(CHECKOUT), divididos(FUNCS), mistos];
  console.log(nome.padEnd(11), String(linha[0]).padStart(4),
    String(linha[1]).padStart(6), String(linha[2]).padStart(7));
}

console.log("corte       rede  coord  2 times");
// dígito i = serviço do módulo i
corte("monólito", "1111111");
corte("entidade", "1234567");
corte("capacidade", "1122344");
corte("errado", "1221334");
```

```output
corte       rede  coord  2 times
monólito       0      0       1
entidade       7      4       0
capacidade     5      3       0
errado         6      3       3
```

```notes
27 = "Chamada entre módulos de serviços diferentes vira rede: latência e mais um ponto de falha."
33 = "Serviço com dois times donos: cada deploy vira negociação. No monólito, os quatro times dividem um deploy."
42 = "Por entidade: 7 chamadas no checkout e 4 de 6 funcionalidades com deploy coordenado."
```

```go name=fronteiras.go
package main

import (
	"fmt"
	"slices"
	"strings"
)

var modulos = []string{"pedidos", "pagamento", "estoque",
	"frete", "catalogo", "clientes", "nota"}

// dono[i] é o time de modulos[i]
var dono = []string{"Checkout", "Checkout", "Logistica",
	"Logistica", "Catalogo", "Cadastro", "Cadastro"}

// chamadas síncronas do checkout
var checkout = []string{
	"pedidos clientes", "pedidos catalogo",
	"pedidos estoque", "pedidos frete",
	"pedidos pagamento", "frete estoque",
	"pagamento clientes"}

// módulos que cada funcionalidade muda
var funcionalidades = []string{
	"pedidos pagamento catalogo", // cupom
	"frete",                      // nova transportadora
	"pagamento",                  // Pix parcelado
	"estoque pedidos",            // reserva por 15 min
	"nota clientes",              // nota fiscal nova
	"frete pedidos"}              // frete grátis

// em quantos serviços caem esses módulos
func servicos(mapa, mods string) int {
	vistos := map[byte]bool{}
	for _, m := range strings.Fields(mods) {
		vistos[mapa[slices.Index(modulos, m)]] = true
	}
	return len(vistos)
}

func corte(nome, mapa string) {
	rede, coord, doisTimes := 0, 0, 0
	for _, chamada := range checkout {
		if servicos(mapa, chamada) > 1 {
			rede++
		}
	}
	for _, f := range funcionalidades {
		if servicos(mapa, f) > 1 {
			coord++
		}
	}
	times := map[byte]map[string]bool{}
	for i, t := range dono {
		if times[mapa[i]] == nil {
			times[mapa[i]] = map[string]bool{}
		}
		times[mapa[i]][t] = true
	}
	for _, t := range times {
		if len(t) > 1 {
			doisTimes++
		}
	}
	fmt.Printf("%-11s %4d %6d %7d\n",
		nome, rede, coord, doisTimes)
}

func main() {
	fmt.Println("corte       rede  coord  2 times")
	// dígito i = serviço do módulo i
	corte("monólito", "1111111")
	corte("entidade", "1234567")
	corte("capacidade", "1122344")
	corte("errado", "1221334")
}
```

```output
corte       rede  coord  2 times
monólito       0      0       1
entidade       7      4       0
capacidade     5      3       0
errado         6      3       3
```

```notes
45 = "Chamada entre módulos de serviços diferentes vira rede: latência e mais um ponto de falha."
62 = "Serviço com dois times donos: cada deploy vira negociação. No monólito, os quatro times dividem um deploy."
73 = "Por entidade: 7 chamadas no checkout e 4 de 6 funcionalidades com deploy coordenado."
```

```csharp name=fronteiras.cs
string[] modulos = ["pedidos", "pagamento", "estoque",
    "frete", "catalogo", "clientes", "nota"];
string[] time = ["Checkout", "Checkout", "Logistica",
    "Logistica", "Catalogo", "Cadastro", "Cadastro"];
// chamadas síncronas do checkout
string[] checkout = [
    "pedidos clientes", "pedidos catalogo",
    "pedidos estoque", "pedidos frete",
    "pedidos pagamento", "frete estoque",
    "pagamento clientes"];
// módulos que cada funcionalidade muda
string[] funcs = [
    "pedidos pagamento catalogo", // cupom
    "frete",        // nova transportadora
    "pagamento",       // Pix parcelado
    "estoque pedidos", // reserva por 15 min
    "nota clientes", // nota fiscal nova
    "frete pedidos"];  // frete grátis

// em quantos serviços caem esses módulos
int Servicos(string map, string mods) => mods.Split(' ')
    .Select(m => map[Array.IndexOf(modulos, m)])
    .Distinct().Count();

void Corte(string nome, string map)
{
    var rede = checkout.Count(c => Servicos(map, c) > 1);
    var coord = funcs.Count(f => Servicos(map, f) > 1);
    var doisTimes = time.Select((t, i) => (Service: map[i], Team: t))
        .GroupBy(x => x.Service, x => x.Team)
        .Count(g => g.Distinct().Count() > 1);
    Console.WriteLine($"{nome,-11} {rede,4} {coord,6} {doisTimes,7}");
}

Console.WriteLine("corte       rede  coord  2 times");
// dígito i = serviço do módulo i
Corte("monólito", "1111111");
Corte("entidade", "1234567");
Corte("capacidade", "1122344");
Corte("errado", "1221334");
```

```output
corte       rede  coord  2 times
monólito       0      0       1
entidade       7      4       0
capacidade     5      3       0
errado         6      3       3
```

```notes
27 = "Chamada entre módulos de serviços diferentes é rede: latência e mais um ponto de falha."
31 = "Serviço com dois times: cada deploy vira negociação. No monólito, os quatro times dividem um deploy só."
38 = "Por entidade: 7 chamadas no checkout e 4 de 6 funcionalidades com deploy coordenado."
```

```ruby name=fronteiras.rb
MODULOS = %w[
  pedidos pagamento estoque frete
  catalogo clientes nota
].freeze
TIMES = %w[
  Checkout Checkout Logistica Logistica
  Catalogo Cadastro Cadastro
].freeze
# chamadas síncronas do checkout
CHECKOUT = [
  %w[pedidos clientes], %w[pedidos catalogo],
  %w[pedidos estoque], %w[pedidos frete],
  %w[pedidos pagamento], %w[frete estoque],
  %w[pagamento clientes]
].freeze
# módulos que cada funcionalidade muda
FUNCIONALIDADES = [
  %w[pedidos pagamento catalogo], # cupom
  %w[frete], # nova transportadora
  %w[pagamento], # Pix parcelado
  %w[estoque pedidos], # reserva por 15 min
  %w[nota clientes], # nota fiscal nova
  %w[frete pedidos] # frete grátis
].freeze

# em quantos serviços caem esses módulos
def servicos(mapa, modulos)
  modulos.map { mapa[MODULOS.index(it)] }.uniq.size
end

def cortar(nome, mapa)
  rede = CHECKOUT.count { servicos(mapa, it) > 1 }
  coordenados = FUNCIONALIDADES.count { servicos(mapa, it) > 1 }
  donos = mapa.chars.zip(TIMES).group_by(&:first)
  dois_times = donos.values.count do |pares|
    pares.map(&:last).uniq.size > 1
  end
  puts format("%<nome>-11s %<em_rede>4d %<em_coord>6d %<com_dois>7d",
              nome:, em_rede: rede, em_coord: coordenados, com_dois: dois_times)
end

puts "corte       rede  coord  2 times"
# dígito i = serviço do módulo i
cortar("monólito", "1111111")
cortar("entidade", "1234567")
cortar("capacidade", "1122344")
cortar("errado", "1221334")
```

```output
corte       rede  coord  2 times
monólito       0      0       1
entidade       7      4       0
capacidade     5      3       0
errado         6      3       3
```

```notes
32 = "Chamada entre módulos de serviços diferentes vira rede: latência e mais um ponto de falha."
35 = "Serviço com dois times donos: cada deploy vira negociação. No monólito, os quatro times dividem um deploy."
45 = "Por entidade: 7 chamadas no checkout e 4 de 6 funcionalidades com deploy coordenado."
```

## incidente-ordem-de-deploy.log

{{quiz:c2-incident-1}}

# Uma ponte de cada vez

- Strangler fig: uma fachada desvia uma capacidade por vez para o serviço novo, e o resto segue no monólito. Voltar é desligar a rota.
- Começo pelo que muda muito e tem poucas dependências, nunca pela reescrita inteira nem por camada técnica.
- Extrair o código é a parte fácil. Antes de mover os dados, o serviço novo vira o único que escreve, o monólito chama a API dele e perde os grants nas tabelas.

## ideia.md

```md
# Uma ponte de cada vez
- **Strangler fig**: uma fachada desvia **uma capacidade por vez** para o serviço novo. O resto segue no monólito.
- A fachada pode ser o próprio proxy reverso. Cada passo entrega valor, e voltar é desligar a rota.
- Comece pelo que **muda muito e tem poucas dependências**. Nunca a reescrita inteira, nem por camada técnica.
- **Dono antes de mudança**: o serviço novo vira o único que escreve nas tabelas dele. O monólito chama a **API** (Application Programming Interface, Interface de Programação de Aplicações) e perde os grants.
```

```notes
3 = "No nginx, um `location` por capacidade: `/api/pagamentos/` para o serviço novo, `/` para o monólito."
```

```panel
kind = "flow"
title = "O primeiro passo"
steps = [
  "cliente",
  "fachada",
  "serviço novo",
  "monólito",
]
```

## Fachada.java

```java
import java.util.*;

public class Fachada {
    static Map<String, String> ROTAS = Map.of(
        "/", "monolito",
        "/api/pagamentos/", "pagamentos");
    static boolean pagamentosNoNovo = true;

    static String destino(String caminho) {
        String melhor = "/";
        for (String p : ROTAS.keySet())
            if (caminho.startsWith(p)
                    && p.length() > melhor.length())
                melhor = p;
        String alvo = ROTAS.get(melhor);
        if (alvo.equals("pagamentos")
                && !pagamentosNoNovo)
            return "monolito";
        return alvo;
    }

    static void rotear(String caminho) {
        System.out.printf("%-20s -> %s%n",
            caminho, destino(caminho));
    }

    public static void main(String[] args) {
        rotear("/api/pagamentos/42");
        rotear("/api/pedidos/7");
        rotear("/home");
        pagamentosNoNovo = false; // deu ruim
        rotear("/api/pagamentos/42");
    }
}
```

```output
/api/pagamentos/42   -> pagamentos
/api/pedidos/7       -> monolito
/home                -> monolito
/api/pagamentos/42   -> monolito
```

```notes
13 = "Prefixo mais longo vence: `/api/pagamentos/42` casa com `/` e com `/api/pagamentos/`, e o mais específico ganha."
31 = "Rollback é configuração, não deploy: a flag devolve pagamentos ao monólito."
```

```kotlin name=fachada.kt
val ROTAS = mapOf(
    "/" to "monolito",
    "/api/pagamentos/" to "pagamentos")

var pagamentosNoNovo = true

fun destino(caminho: String): String {
    val melhor = ROTAS.keys
        .filter { caminho.startsWith(it) }
        .maxBy { it.length }
    val alvo = ROTAS.getValue(melhor)
    return if (alvo == "pagamentos" && !pagamentosNoNovo)
        "monolito" else alvo
}

fun rotear(caminho: String) {
    println("%-20s -> %s".format(caminho, destino(caminho)))
}

fun main() {
    rotear("/api/pagamentos/42")
    rotear("/api/pedidos/7")
    rotear("/home")
    pagamentosNoNovo = false // deu ruim
    rotear("/api/pagamentos/42")
}
```

```output
/api/pagamentos/42   -> pagamentos
/api/pedidos/7       -> monolito
/home                -> monolito
/api/pagamentos/42   -> monolito
```

```notes
10 = "Prefixo mais longo vence: `/api/pagamentos/42` casa com `/` e com `/api/pagamentos/`, e o mais específico ganha."
24 = "Rollback é configuração, não deploy: a flag devolve pagamentos ao monólito."
```

```python name=fachada.py
ROTAS = {
    "/": "monolito",
    "/api/pagamentos/": "pagamentos",
}
pagamentos_no_novo = True


def destino(caminho):
    melhor = max((p for p in ROTAS if caminho.startswith(p)), key=len)
    alvo = ROTAS[melhor]
    if alvo == "pagamentos" and not pagamentos_no_novo:
        return "monolito"
    return alvo


def rotear(caminho):
    print(f"{caminho:<20} -> {destino(caminho)}")


rotear("/api/pagamentos/42")
rotear("/api/pedidos/7")
rotear("/home")
pagamentos_no_novo = False  # deu ruim
rotear("/api/pagamentos/42")
```

```output
/api/pagamentos/42   -> pagamentos
/api/pedidos/7       -> monolito
/home                -> monolito
/api/pagamentos/42   -> monolito
```

```notes
9 = "Prefixo mais longo vence: `/api/pagamentos/42` casa com `/` e com `/api/pagamentos/`, e o mais específico ganha."
23 = "Rollback é configuração, não deploy: a flag devolve pagamentos ao monólito."
```

```typescript name=fachada.ts
const ROTAS = new Map([
  ["/", "monolito"],
  ["/api/pagamentos/", "pagamentos"],
]);
let pagamentosNoNovo = true;

function destino(caminho: string): string {
  let melhor = "/";
  for (const p of ROTAS.keys())
    if (caminho.startsWith(p) && p.length > melhor.length) melhor = p;
  const alvo = ROTAS.get(melhor)!;
  if (alvo === "pagamentos" && !pagamentosNoNovo) return "monolito";
  return alvo;
}

function rotear(caminho: string) {
  console.log(`${caminho.padEnd(20)} -> ${destino(caminho)}`);
}

rotear("/api/pagamentos/42");
rotear("/api/pedidos/7");
rotear("/home");
pagamentosNoNovo = false; // deu ruim
rotear("/api/pagamentos/42");
```

```output
/api/pagamentos/42   -> pagamentos
/api/pedidos/7       -> monolito
/home                -> monolito
/api/pagamentos/42   -> monolito
```

```notes
10 = "Prefixo mais longo vence: `/api/pagamentos/42` casa com `/` e com `/api/pagamentos/`, e o mais específico ganha."
23 = "Rollback é configuração, não deploy: a flag devolve pagamentos ao monólito."
```

```go name=fachada.go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
)

var pagamentosNoNovo = true

func monolito(w http.ResponseWriter, _ *http.Request) {
	fmt.Fprint(w, "monolito")
}

func pagamentos(w http.ResponseWriter, r *http.Request) {
	if !pagamentosNoNovo {
		monolito(w, r)
		return
	}
	fmt.Fprint(w, "pagamentos")
}

func main() {
	fachada := http.NewServeMux()
	fachada.HandleFunc("/", monolito)
	fachada.HandleFunc("/api/pagamentos/", pagamentos)

	rotear := func(caminho string) {
		rec := httptest.NewRecorder()
		fachada.ServeHTTP(rec, httptest.NewRequest("GET", caminho, nil))
		fmt.Printf("%-20s -> %s\n", caminho, rec.Body)
	}
	rotear("/api/pagamentos/42")
	rotear("/api/pedidos/7")
	rotear("/home")
	pagamentosNoNovo = false // deu ruim
	rotear("/api/pagamentos/42")
}
```

```output
/api/pagamentos/42   -> pagamentos
/api/pedidos/7       -> monolito
/home                -> monolito
/api/pagamentos/42   -> monolito
```

```notes
26 = "Vence o padrão mais específico: `/api/pagamentos/42` casa com `/` e com `/api/pagamentos/`, e o `ServeMux` escolhe o segundo."
36 = "Rollback é configuração, não deploy: a flag devolve pagamentos ao monólito."
```

```csharp name=fachada.cs
var rotas = new Dictionary<string, string>
{
    ["/"] = "monolito",
    ["/api/pagamentos/"] = "pagamentos",
};
var pagamentosNoNovo = true;

string Destino(string caminho)
{
    var melhor = rotas.Keys
        .Where(caminho.StartsWith)
        .MaxBy(p => p.Length)!;
    var alvo = rotas[melhor];
    return alvo == "pagamentos" && !pagamentosNoNovo
        ? "monolito"
        : alvo;
}

void Rotear(string caminho) =>
    Console.WriteLine($"{caminho,-20} -> {Destino(caminho)}");

Rotear("/api/pagamentos/42");
Rotear("/api/pedidos/7");
Rotear("/home");
pagamentosNoNovo = false; // deu ruim
Rotear("/api/pagamentos/42");
```

```output
/api/pagamentos/42   -> pagamentos
/api/pedidos/7       -> monolito
/home                -> monolito
/api/pagamentos/42   -> monolito
```

```notes
12 = "Vence o prefixo mais longo: `/api/pagamentos/42` casa com `/` e com `/api/pagamentos/`, e ganha o mais específico."
25 = "Voltar atrás é configuração, não deploy: a flag devolve os pagamentos ao monólito."
```

```ruby name=fachada.rb
ROTAS = {
  "/" => "monolito",
  "/api/pagamentos/" => "pagamentos"
}.freeze

class Fachada
  attr_writer :pagamentos_no_novo

  def initialize = @pagamentos_no_novo = true

  def destino(caminho)
    prefixos = ROTAS.keys.select { caminho.start_with?(it) }
    alvo = ROTAS.fetch(prefixos.max_by(&:length))
    return "monolito" if alvo == "pagamentos" && !@pagamentos_no_novo

    alvo
  end

  def rotear(caminho)
    puts format("%<caminho>-20s -> %<alvo>s",
                caminho:, alvo: destino(caminho))
  end
end

fachada = Fachada.new
fachada.rotear("/api/pagamentos/42")
fachada.rotear("/api/pedidos/7")
fachada.rotear("/home")
fachada.pagamentos_no_novo = false # deu ruim
fachada.rotear("/api/pagamentos/42")
```

```output
/api/pagamentos/42   -> pagamentos
/api/pedidos/7       -> monolito
/home                -> monolito
/api/pagamentos/42   -> monolito
```

```notes
13 = "Prefixo mais longo vence: `/api/pagamentos/42` casa com `/` e com `/api/pagamentos/`, e o mais específico ganha."
29 = "Rollback é configuração, não deploy: a flag devolve pagamentos ao monólito."
```

## incidente-duas-verdades.log

{{quiz:c3-incident-1}}

# Mais fundo: o que o entrevistador cava

- Para mover os dados sem parar, uso CDC: snapshot e depois o WAL ou o binlog alimentando o banco novo. Escrita dupla pela aplicação diverge na primeira falha parcial.
- Viro a chave depois de um parallel run com divergência zero por um ciclo de negócio inteiro, fechamento de mês incluído, e só com sincronização reversa, flag na fachada e processamento idempotente.
- Fan-out amplifica a cauda: com 5 chamadas, ~5% dos checkouts pegam o 1% mais lento de alguém. Meço do lado de quem chama.
- Service mesh resolve transporte (mTLS, retries, timeouts, canary por peso), não consistência. E o Istio já faz 2 retries por padrão.

## virada.md

```md
# Virar a chave dos dados
1. **Dono antes de mudança**: só o serviço novo escreve (cap. 3).
2. **Copiar sem parar**: **CDC** (Change Data Capture, Captura de Mudanças de Dados). Snapshot, depois o **WAL** (Write-Ahead Log, Log de Escrita Antecipada) do PostgreSQL ou o binlog do MySQL alimentam o banco novo.
3. **Provar**: parallel run, mais reconciliação de contagens e checksums. Vira com divergência zero por um ciclo inteiro, fechamento de mês incluído.
4. **Caminho de volta**: sincronização reversa para as tabelas antigas, rota atrás de flag, processamento idempotente.
```

```notes
3 = "O Debezium faz isso. Escrita dupla pela aplicação, não: sem transação comum, a primeira falha parcial deixa os bancos diferentes."
5 = "Sem caminho reverso, voltar é perder os pagamentos do período. O time diz isso em voz alta antes da virada."
```

```panel
kind = "flow"
title = "A ordem segura"
steps = [
  "dono",
  "cópia",
  "prova",
  "volta",
]
```

## ParallelRun.java

```java
import java.util.*;

public class ParallelRun {
    // 1ª parcela em centavos: o resto vai nela
    static long monolito(long total, int n) {
        return total / n + total % n;
    }

    // serviço novo: o resto ficou na última
    static long novo(long total, int n) {
        return total / n;
    }

    static List<String> divergencias =
        new ArrayList<>();

    static long fachada(long total, int n) {
        long resposta = monolito(total, n);
        long sombra = novo(total, n);
        if (resposta != sombra)
            divergencias.add(total + " em " + n
                + "x: monólito " + resposta
                + ", novo " + sombra);
        return resposta;
    }

    public static void main(String[] args) {
        long[][] pedidos = {{9000, 3}, {12000, 4},
            {10000, 3}, {5990, 1}, {25000, 5}};
        for (long[] p : pedidos)
            fachada(p[0], (int) p[1]);
        System.out.println("divergências: "
            + divergencias.size() + " de "
            + pedidos.length);
        divergencias.forEach(System.out::println);
    }
}
```

```output
divergências: 1 de 5
10000 em 3x: monólito 3334, novo 3333
```

```notes
3 = "O GitHub publicou esse padrão como a biblioteca Scientist."
20 = "Na fachada real, a comparação roda em segundo plano."
24 = "Quem responde ao usuário é sempre o monólito. O novo só é comparado."
```

```kotlin name=parallel_run.kt
// 1ª parcela em centavos: o resto vai nela
fun monolito(total: Long, n: Int): Long =
    total / n + total % n

// serviço novo: o resto ficou na última
fun novo(total: Long, n: Int): Long = total / n

val divergencias = mutableListOf<String>()

fun fachada(total: Long, n: Int): Long {
    val resposta = monolito(total, n)
    val sombra = novo(total, n)
    if (resposta != sombra) {
        divergencias += "$total em ${n}x: " +
            "monólito $resposta, novo $sombra"
    }
    return resposta
}

fun main() {
    val pedidos = listOf(9000L to 3, 12000L to 4,
        10000L to 3, 5990L to 1, 25000L to 5)
    for ((total, n) in pedidos) fachada(total, n)
    println("divergências: ${divergencias.size} de ${pedidos.size}")
    divergencias.forEach(::println)
}
```

```output
divergências: 1 de 5
10000 em 3x: monólito 3334, novo 3333
```

```notes
12 = "O GitHub publicou esse padrão como a biblioteca Scientist."
13 = "Na fachada real, a comparação roda em segundo plano."
17 = "Quem responde ao usuário é sempre o monólito. O novo só é comparado."
```

```python name=execucao_paralela.py
# 1ª parcela em centavos: o resto vai nela
def monolito(total, n):
    return total // n + total % n


# serviço novo: o resto ficou na última
def novo(total, n):
    return total // n


divergencias = []


def fachada(total, n):
    resposta = monolito(total, n)
    sombra = novo(total, n)
    if resposta != sombra:
        divergencias.append(f"{total} em {n}x: monólito {resposta}, "
                            f"novo {sombra}")
    return resposta


pedidos = [(9000, 3), (12000, 4), (10000, 3), (5990, 1), (25000, 5)]
for total, n in pedidos:
    fachada(total, n)
print(f"divergências: {len(divergencias)} de {len(pedidos)}")
for d in divergencias:
    print(d)
```

```output
divergências: 1 de 5
10000 em 3x: monólito 3334, novo 3333
```

```notes
11 = "O GitHub publicou esse padrão como a biblioteca Scientist."
16 = "Na fachada real, a comparação roda em segundo plano."
20 = "Quem responde ao usuário é sempre o monólito. O novo só é comparado."
```

```typescript name=execucao-paralela.ts
// 1ª parcela em centavos: o resto vai nela
function monolito(total: number, n: number): number {
  return Math.floor(total / n) + (total % n);
}

// serviço novo: o resto ficou na última
function novo(total: number, n: number): number {
  return Math.floor(total / n);
}

const divergencias: string[] = [];

function fachada(total: number, n: number): number {
  const resposta = monolito(total, n);
  const sombra = novo(total, n);
  if (resposta !== sombra)
    divergencias.push(`${total} em ${n}x: monólito ${resposta}, `
      + `novo ${sombra}`);
  return resposta;
}

const pedidos: [number, number][] = [[9000, 3], [12000, 4],
  [10000, 3], [5990, 1], [25000, 5]];
for (const [total, n] of pedidos) fachada(total, n);
console.log(`divergências: ${divergencias.length} de ${pedidos.length}`);
for (const d of divergencias) console.log(d);
```

```output
divergências: 1 de 5
10000 em 3x: monólito 3334, novo 3333
```

```notes
13 = "O GitHub publicou esse padrão como a biblioteca Scientist."
16 = "Na fachada real, a comparação roda em segundo plano."
19 = "Quem responde ao usuário é sempre o monólito. O novo só é comparado."
```

```go name=execucao_paralela.go
package main

import "fmt"

// 1ª parcela em centavos: o resto vai nela
func monolito(total, n int64) int64 { return total/n + total%n }

// serviço novo: o resto ficou na última
func novo(total, n int64) int64 { return total / n }

type fachada struct{ divergencias []string }

func (f *fachada) primeira(total, n int64) int64 {
	resposta := monolito(total, n)
	sombra := novo(total, n)
	if resposta != sombra {
		f.divergencias = append(f.divergencias, fmt.Sprintf(
			"%d em %dx: monólito %d, novo %d",
			total, n, resposta, sombra))
	}
	return resposta
}

func main() {
	pedidos := []struct{ total, n int64 }{{9000, 3},
		{12000, 4}, {10000, 3}, {5990, 1}, {25000, 5}}
	var f fachada
	for _, p := range pedidos {
		f.primeira(p.total, p.n)
	}
	fmt.Println("divergências:", len(f.divergencias),
		"de", len(pedidos))
	for _, d := range f.divergencias {
		fmt.Println(d)
	}
}
```

```output
divergências: 1 de 5
10000 em 3x: monólito 3334, novo 3333
```

```notes
13 = "O GitHub publicou esse padrão como a biblioteca Scientist."
15 = "Na fachada real, a comparação roda em segundo plano."
21 = "Quem responde ao usuário é sempre o monólito. O novo só é comparado."
```

```csharp name=execucao_paralela.cs
List<string> divergencias = [];

(long, int)[] pedidos = [(9000, 3), (12000, 4),
    (10000, 3), (5990, 1), (25000, 5)];
foreach (var (total, n) in pedidos)
{
    Fachada(total, n);
}
Console.WriteLine(
    $"divergências: {divergencias.Count} de {pedidos.Length}");
divergencias.ForEach(Console.WriteLine);

// 1ª parcela em centavos: o resto vai nela
static long Monolito(long total, int n) => total / n + total % n;

// serviço novo: o resto ficou na última
static long ServicoNovo(long total, int n) => total / n;

long Fachada(long total, int n)
{
    var resposta = Monolito(total, n);
    var sombra = ServicoNovo(total, n);
    if (resposta != sombra)
    {
        divergencias.Add($"{total} em {n}x: "
            + $"monólito {resposta}, novo {sombra}");
    }
    return resposta;
}
```

```output
divergências: 1 de 5
10000 em 3x: monólito 3334, novo 3333
```

```notes
1 = "O GitHub publicou esse padrão como a biblioteca Scientist."
22 = "Numa fachada real, a comparação roda em segundo plano."
28 = "Quem responde ao usuário é sempre o monólito. O novo só é comparado."
```

```ruby name=execucao_paralela.rb
# 1ª parcela em centavos: o resto vai nela
def monolito(total, parcelas) = (total / parcelas) + (total % parcelas)

# serviço novo: o resto ficou na última
def novo(total, parcelas) = total / parcelas

class ExecucaoParalela
  attr_reader :divergencias

  def initialize = @divergencias = []

  def fachada(total, parcelas)
    resposta = monolito(total, parcelas)
    sombra = novo(total, parcelas)
    if resposta != sombra
      diferenca = "monólito #{resposta}, novo #{sombra}"
      @divergencias << "#{total} em #{parcelas}x: #{diferenca}"
    end
    resposta
  end
end

pedidos = [
  [9000, 3], [12_000, 4], [10_000, 3], [5990, 1], [25_000, 5]
]
execucao = ExecucaoParalela.new
pedidos.each { |total, parcelas| execucao.fachada(total, parcelas) }
total = execucao.divergencias.size
puts "divergências: #{total} de #{pedidos.size}"
puts execucao.divergencias
```

```output
divergências: 1 de 5
10000 em 3x: monólito 3334, novo 3333
```

```notes
10 = "O GitHub publicou esse padrão como a biblioteca Scientist."
14 = "Na fachada real, a comparação roda em segundo plano."
19 = "Quem responde ao usuário é sempre o monólito. O novo só é comparado."
```

```panel
kind = "text"
title = "Por que teste não pega"
lines = [
  "Só R$ 100,00 em 3x não divide exato. O teste com valores redondos passa; o dado real acha o centavo.",
]
```

## incidente-p99.log

{{quiz:c4-incident-1}}
