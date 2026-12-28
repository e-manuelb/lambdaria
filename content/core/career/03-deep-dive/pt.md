+++
title = "Deep dive na sua experiência"
npc = "Henrik Dahl"
hello = [
  "Escolha qualquer projeto do currículo. Vou perguntar o porquê até o fim.",
  "Não procuro o fundo. Procuro até onde você chega.",
]
after = "Seus números fecharam. Os da maioria não fecham. Pode seguir."

[techniques.project-you-decided]
name = "Projeto em que você decidiu"
desc = "Escolha o projeto em que os porquês eram seus, não o maior."

[techniques.numbers-that-add-up]
name = "Chamadas por usuário por dia"
desc = "Antes de dizer uma taxa, confira as chamadas por usuário por dia: 432 cadastros por dia por cliente não convence."

[techniques.order-of-magnitude]
name = "Ordem de grandeza"
desc = "Se os números são sigilosos, dê a faixa: \"centenas de RPS\"."
+++

# As camadas que ele cava

- 7 camadas. A primeira em que falta o porquê é o seu nível.
- Escolha um projeto em que você decidiu algo, mesmo pequeno.
- Trade-off: duas opções, o custo da sua, um desempate do negócio.
- "O que faria diferente?": sua decisão, o custo, a correção que adotou.

## ideia.md

```md
# O visitante que aponta a viga
Numa visita à obra: "Por que esta viga é de aço?" Quem decidiu explica. Quem só assinou a planta trava.
O deep dive desce 7 camadas, na ordem ao lado.
Em "sua parte", separe "eu" de "nós": o resto é cobrado nesse escopo, e a checagem de referência confirma.
Escolha um projeto em que VOCÊ decidiu algo, mesmo pequeno. Se outros decidiram, todo porquê termina em outra pessoa.
Antes da entrevista, releia os ADRs (Architecture Decision Records, Registros de Decisão de Arquitetura): eles guardam os porquês esquecidos.
```

```notes
4 = "Prepare a primeira camada em que falta detalhe real."
```

```panel
kind = "flow"
title = "O que cada camada mede"
steps = [
  ["Contexto de negócio", "por que existia"],
  ["Arquitetura", "o sistema inteiro"],
  ["Sua parte", "você vs. o time"],
  ["Decisão difícil", "pesa mais para sênior"],
  ["Falhas e limites", "o seu limite"],
  ["Números", "operou ou só leu"],
  ["Retrospectiva", "maturidade: o que VOCÊ mudaria"],
]
```

## incidente-kafka.txt

{{quiz:c1-incident-1}}

## tradeoff.md

```md
# Um trade-off tem três partes
**Duas opções:** "Escrita dupla era mais rápida, mas uma queda entre as gravações dessincroniza. Escolhi CDC (Change Data Capture, Captura de Mudanças de Dados), lendo o log do banco."
**O custo:** "Uma semana de setup e um componente novo para operar."
**O desempate:** "A corretude da cobrança importava mais que a velocidade."
```

```notes
4 = "Dizer o que a escolha custou é o que prova que foi uma escolha."
```

```panel
kind = "table"
title = "Diga isto, evite aquilo"
header = ["Parte", "O que dizer", "Sinal vermelho"]
rows = [
  ["Opções", "Duas reais", "\"Best practice\""],
  ["Custo", "Tempo, um componente", "Nenhum custo"],
  ["Desempate", "Negócio", "Motivo técnico solto"],
]
```

# Números que fecham

- Saiba de cabeça: RPS médio e no pico, p99, tamanho dos dados, instâncias. Se não sabe, abra o dashboard antes.
- RPS médio = eventos por dia / 86.400. Pico = médio x o fator de pico do dashboard.
- A checagem de sanidade: RPS x 86.400 / usuários tem de dar um número plausível de chamadas por usuário por dia.
- Lei de Little: em andamento = taxa x tempo. Com o p99 é um limite pessimista, e você diz isso.
- Sigiloso? Dê a ordem de grandeza, nunca um número exato inventado.

## ideia.md

```md
# Saiba seus números como um motorista de caminhão
O motorista de caminhão sabe o consumo de cabeça. Saiba os seus: **RPS** (Requests Per Second, Requisições Por Segundo) médio e no pico, latência p99, tamanho dos dados, instâncias.
**RPS = eventos por dia / 86.400 x fator de pico.**
Checagem de sanidade: RPS x 86.400 / usuários = chamadas por usuário por dia. Tem de ser plausível.
**Lei de Little: em andamento = taxa x tempo** (L = λ x W). Multiplica, nunca divide.
Sigiloso? Dê a ordem de grandeza.
```

```notes
5 = "Com a latência média é a média. Com o p99 é o pior caso: diga que é pessimista."
6 = "\"Não posso dar números exatos, mas fica nas centenas de requisições por segundo, e a tabela principal tem alguns terabytes.\""
```

## SanityCheck.java

```java
import java.util.Locale;

public class SanityCheck {
    static final int DAY = 86_400; // seconds

    public static void main(String[] args) {
        // "it handled 10k requests per second"
        long customers = 2_000_000;
        long perDay = 10_000L * DAY;
        System.out.println("calls/day: " + perDay);
        System.out.println("per customer/day: "
            + perDay / customers);

        // numbers you can defend: from the dashboard
        long eventsPerDay = 3_000_000;
        double avg = eventsPerDay / (double) DAY;
        double peak = avg * 5;       // peak factor
        // Little: in flight = rate x time (80 ms)
        double inFlight = peak * 0.080;
        System.out.println(String.format(Locale.ROOT,
            "avg %.1f rps, peak %.1f, in flight %.1f",
            avg, peak, inFlight));
        double atP99 = peak * 0.400; // p99: 400 ms
        System.out.println(String.format(Locale.ROOT,
            "in flight at p99: %.1f", atP99));
    }
}
```

```output
calls/day: 864000000
per customer/day: 432
avg 34.7 rps, peak 173.6, in flight 13.9
in flight at p99: 69.4
```

```notes
11 = "É a conta que o entrevistador faz de cabeça enquanto você fala."
17 = "O fator de pico vem do dashboard, não de um chute."
```

```typescript name=conferir-numeros.ts
const DIA = 86_400; // segundos

// "aguentava 10 mil requisições por segundo"
const clientes = 2_000_000;
const porDia = 10_000 * DIA;
console.log("chamadas/dia:", porDia);
console.log("por cliente/dia:", porDia / clientes);

// números que você defende: vêm do painel
const eventosPorDia = 3_000_000;
const media = eventosPorDia / DIA;
const pico = media * 5; // fator de pico
// Little: em andamento = taxa x tempo (80 ms)
const emAndamento = pico * 0.080;
console.log(`média ${media.toFixed(1)} rps, ` +
  `pico ${pico.toFixed(1)}, ` +
  `em andamento ${emAndamento.toFixed(1)}`);
const noP99 = pico * 0.400; // p99: 400 ms
console.log(`em andamento no p99: ${noP99.toFixed(1)}`);
```

```output
chamadas/dia: 864000000
por cliente/dia: 432
média 34.7 rps, pico 173.6, em andamento 13.9
em andamento no p99: 69.4
```

```notes
7 = "É a conta que o entrevistador faz de cabeça enquanto você fala."
12 = "O fator de pico vem do painel, não de um chute."
```

```python name=conta_sanidade.py
DIA = 86_400  # segundos

# "aguentava 10 mil requisições por segundo"
clientes = 2_000_000
por_dia = 10_000 * DIA
print("chamadas/dia:", por_dia)
print("por cliente/dia:", por_dia // clientes)

# números que você defende: vêm do painel
eventos_por_dia = 3_000_000
media = eventos_por_dia / DIA
pico = media * 5             # fator de pico
# Little: em andamento = taxa x tempo (80 ms)
em_andamento = pico * 0.080
print(f"média {media:.1f} rps, pico {pico:.1f}, "
      f"em andamento {em_andamento:.1f}")
no_p99 = pico * 0.400        # p99: 400 ms
print(f"em andamento no p99: {no_p99:.1f}")
```

```output
chamadas/dia: 864000000
por cliente/dia: 432
média 34.7 rps, pico 173.6, em andamento 13.9
em andamento no p99: 69.4
```

```notes
7 = "É a conta que o entrevistador faz de cabeça enquanto você fala."
12 = "O fator de pico vem do painel, não de um chute."
```

```go name=conferir_numeros.go
package main

import "fmt"

const dia = 86_400 // segundos

func main() {
	// "it handled 10k requests per second"
	clientes := 2_000_000
	porDia := 10_000 * dia
	fmt.Println("calls/day:", porDia)
	fmt.Println("per customer/day:", porDia/clientes)

	// números que você defende: do painel
	eventosPorDia := 3_000_000
	media := float64(eventosPorDia) / dia
	pico := media * 5 // fator de pico
	// Little: em voo = taxa x tempo (80 ms)
	emVoo := pico * 0.080
	fmt.Printf("avg %.1f rps, peak %.1f, in flight %.1f\n",
		media, pico, emVoo)
	noP99 := pico * 0.400 // p99: 400 ms
	fmt.Printf("in flight at p99: %.1f\n", noP99)
}
```

```output
calls/day: 864000000
per customer/day: 432
avg 34.7 rps, peak 173.6, in flight 13.9
in flight at p99: 69.4
```

```notes
12 = "É a conta que o entrevistador faz de cabeça enquanto você fala."
17 = "O fator de pico vem do dashboard, não de um chute."
```

```kotlin name=conta_sanidade.kt
import java.util.Locale

const val DIA = 86_400 // segundos

fun main() {
    // "aguentava 10 mil requisições por segundo"
    val clientes = 2_000_000L
    val porDia = 10_000L * DIA
    println("chamadas/dia: $porDia")
    println("por cliente/dia: ${porDia / clientes}")

    // números que dá para defender: do dashboard
    val eventosPorDia = 3_000_000L
    val media = eventosPorDia / DIA.toDouble()
    val pico = media * 5 // fator de pico
    // Little: em andamento = taxa x tempo (80 ms)
    val emAndamento = pico * 0.080
    println("média %.1f rps, pico %.1f, em andamento %.1f"
        .format(Locale.ROOT, media, pico, emAndamento))
    val noP99 = pico * 0.400 // p99: 400 ms
    println("em andamento no p99: %.1f".format(Locale.ROOT, noP99))
}
```

```output
chamadas/dia: 864000000
por cliente/dia: 432
média 34.7 rps, pico 173.6, em andamento 13.9
em andamento no p99: 69.4
```

```notes
10 = "É a conta que o entrevistador faz de cabeça enquanto você fala."
15 = "O fator de pico vem do dashboard, não de um chute."
```

```cpp name=conta_sanidade.cpp
#include <print>

constexpr int DIA = 86'400; // segundos

int main() {
    // "aguentava 10 mil requisições por segundo"
    constexpr long long clientes = 2'000'000;
    constexpr long long por_dia = 10'000LL * DIA;
    std::println("chamadas/dia: {}", por_dia);
    std::println("por cliente/dia: {}", por_dia / clientes);

    // números que dá para defender: do dashboard
    constexpr long long eventos_por_dia = 3'000'000;
    const double media = static_cast<double>(eventos_por_dia) / DIA;
    const double pico = media * 5; // fator de pico
    // Little: em andamento = taxa x tempo (80 ms)
    const double em_andamento = pico * 0.080;
    std::println("média {:.1f} rps, pico {:.1f}, em andamento {:.1f}", media, pico, em_andamento);
    const double no_p99 = pico * 0.400; // p99: 400 ms
    std::println("em andamento no p99: {:.1f}", no_p99);
}
```

```output
chamadas/dia: 864000000
por cliente/dia: 432
média 34.7 rps, pico 173.6, em andamento 13.9
em andamento no p99: 69.4
```

```notes
8 = "O `LL` faz a conta em `long long`: não dependa de o resultado caber em `int`."
10 = "É a conta que o entrevistador faz de cabeça enquanto você fala."
15 = "O fator de pico vem do dashboard, não de um chute."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Contar o incidente sem se enterrar

- Conte em ordem: detecção, impacto, mitigação, causa raiz com as hipóteses descartadas, prevenção com dono e prova.
- Mitigue primeiro com uma ação segura e reversível; entenda e corrija de vez depois.
- Sem culpados: nomeie o mecanismo e a lacuna honesta, não uma pessoa. Se foi seu, diga.
- "Fomos mais cuidadosos" não é prevenção. Timeout, alerta ou teste é, com a prova de que pegou algo.

## ideia.md

```md
# Conte como uma investigação de acidente
A investigação de acidente aéreo não para em "o piloto errou". Ela pergunta o que deixou o erro passar.
Cinco etapas, nesta ordem. A mitigação estanca. A causa raiz corrige de vez.
Sem culpados: nomeie o mecanismo e a lacuna (o teste ou alerta que não existia). Se o erro foi seu, diga.
```

```panel
kind = "table"
title = "As cinco etapas"
header = ["Etapa", "Frase de exemplo"]
rows = [
  ["Detecção", "\"Fomos acionados pelo alerta de taxa de erro às 9h40, uns cinco minutos depois do deploy.\""],
  ["Impacto", "\"Cerca de um terço das requisições de boleto falhou durante vinte minutos.\""],
  ["Mitigação", "\"Fiz o rollback primeiro e investiguei depois, porque o rollback era seguro.\""],
  ["Causa raiz", "\"Os traces mostraram que o tempo ia em esperar uma conexão, não na query.\""],
  ["Prevenção", "\"Colocamos um timeout na chamada ao parceiro e um alerta de saturação do pool; ele disparou uma vez desde então e pegamos cedo.\""],
]
```

## incidente-parceiro.log

{{quiz:c3-incident-1}}

# O que quebra primeiro com 10x

- Depois de "quantas em voo", pergunte "o que cada uma segura". Segurar conexão do banco enquanto o parceiro responde dimensiona o pool pela latência do parceiro.
- Com 10x, as em voo multiplicam por 10 e passam de qualquer pool razoável. Réplicas de leitura não ajudam: as conexões estão ociosas, esperando.
- Corrija em ordem: soltar a conexão na chamada externa, depois timeout e bulkhead, só então pooler ou réplicas.

## ideia.md

```md
# Little diz quantas. Agora: segurando o quê?
Uma requisição que segura a conexão durante uma chamada HTTP (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto) externa dimensiona o pool pela latência do parceiro, não pela da query.
Com 10x, as em voo x10 (14 para 140 na média, 70 para 700 no pior caso). Réplicas de leitura não ajudam: essas conexões não rodam query, esperam.
Correção 1: transação curta só em volta do banco, e, no Spring, `spring.jpa.open-in-view=false`.
Correção 2: timeout e bulkhead na chamada ao parceiro.
Correção 3, só depois: um pooler (PgBouncer) ou réplicas, se a leitura crescer.
```

```notes
4 = "Mantém o contexto de persistência, e com ele a conexão, até a resposta ser escrita."
5 = "Limita quantas threads podem estar na chamada ao parceiro ao mesmo tempo."
```

```typescript name=conexoes.ts
// Little diz quantas. Depois: segurando o quê?

// Uma requisição que segura uma conexão numa chamada HTTP
// externa dimensiona o pool pela latência do parceiro.
// A 10x, em voo x10. Réplicas de leitura não ajudam.
// Correção 1: conexão só em volta do trabalho no banco.
// Correção 2: timeout e bulkhead na chamada ao parceiro.
// Correção 3, só então: um pooler ou réplicas.
```

```notes
6 = "Em Node, não faça chamada HTTP entre o `BEGIN` e o `COMMIT`."
7 = "O bulkhead limita quantas requisições podem estar na chamada ao parceiro ao mesmo tempo."
```

```go name=conexoes.go
// Little diz quantas. Depois: segurando o quê?
package main

// Uma requisição que segura uma conexão numa chamada HTTP
// externa dimensiona o pool pela latência do parceiro.
// A 10x, em voo x10. Réplicas de leitura não ajudam.
// Correção 1: conexão só em volta do trabalho no banco.
// Correção 2: timeout e bulkhead na chamada ao parceiro.
// Correção 3, só então: um pooler ou réplicas.
```

```notes
7 = "Em Go, não faça chamada HTTP entre o `Begin` e o `Commit`."
8 = "O bulkhead limita quantas goroutines podem estar na chamada ao parceiro ao mesmo tempo."
```

```kotlin name=conexoes.kt
// Little diz quantas. Depois: segurando o quê?

// Uma requisição que segura uma conexão numa chamada HTTP
// externa dimensiona o pool pela latência do parceiro.
// A 10x, em voo x10. Réplicas de leitura não ajudam.
// Correção 1: pegue a conexão só em volta do banco.
// Correção 2: timeout e bulkhead na chamada ao parceiro.
// Correção 3, só depois: um pooler ou réplicas.
```

```notes
6 = "No Exposed, não faça chamada HTTP dentro de um bloco `transaction { }`."
7 = "Um `Semaphore` é um bulkhead simples: limita quantas chamadas esperam o parceiro ao mesmo tempo."
```

```cpp name=conexoes.cpp
// Little diz quantas. Depois: segurando o quê?

// Uma requisição que segura uma conexão numa chamada HTTP
// externa dimensiona o pool pela latência do parceiro.
// A 10x, em voo x10. Réplicas de leitura não ajudam.
// Correção 1: pegue a conexão só em volta do banco.
// Correção 2: timeout e bulkhead na chamada ao parceiro.
// Correção 3, só depois: um pooler ou réplicas.
```

```notes
6 = "Com RAII, o guard devolve a conexão no fim do escopo: feche o escopo antes do HTTP."
7 = "`std::counting_semaphore` é um bulkhead simples: limita quantas chamadas esperam o parceiro."
```

```panel
kind = "bars"
title = "Conexões em uso no pico (3 instâncias x pool 10 = 30)"
caption = "Little com 170 RPS; o p99 é limite pessimista."
unit = "conexões"
items = [
  { label = "hoje, média", value = 14.0, color = "ok", text = "14" },
  { label = "hoje, p99", value = 70.0, color = "num", text = "70" },
  { label = "10x, média", value = 140.0, color = "erro", text = "140" },
  { label = "10x, p99", value = 700.0, color = "erro", text = "700" },
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## HeldPool.java

```java
import java.util.Locale;

public class HeldPool {
    static final double DB = 0.008;      // s of query
    static final double PARTNER = 0.072; // s waiting
    static final int POOL = 30;

    // Little: in use = rate x time HELD
    static double inUse(double rps, double w) {
        return rps * w;
    }

    public static void main(String[] args) {
        for (int x : new int[] {1, 10}) {
            double rps = 170.0 * x;
            double wide = inUse(rps, DB + PARTNER);
            double narrow = inUse(rps, DB);
            var f = "%dx, %s: ~%.1f%n";
            var r = Locale.ROOT;
            System.out.printf(r, f, x, "partner", wide);
            System.out.printf(r, f, x, "DB only", narrow);
        }
        System.out.println("pool total: " + POOL);
    }
}
```

```output
1x, partner: ~13.6
1x, DB only: ~1.4
10x, partner: ~136.0
10x, DB only: ~13.6
pool total: 30
```

```notes
16 = "W é quanto tempo o recurso fica preso, não quanto o request demora."
```

```typescript name=pool-preso.ts
const BANCO = 0.008;    // s de consulta
const PARCEIRO = 0.072; // s esperando
const POOL = 30;

// Little: em uso = taxa x tempo PRESO
function emUso(rps: number, w: number): number {
  return rps * w;
}

for (const x of [1, 10]) {
  const rps = 170 * x;
  const largo = emUso(rps, BANCO + PARCEIRO);
  const curto = emUso(rps, BANCO);
  console.log(`${x}x, parceiro: ~${largo.toFixed(1)}`);
  console.log(`${x}x, só banco: ~${curto.toFixed(1)}`);
}
console.log("total do pool:", POOL);
```

```output
1x, parceiro: ~13.6
1x, só banco: ~1.4
10x, parceiro: ~136.0
10x, só banco: ~13.6
total do pool: 30
```

```notes
3 = "Em Node, o `pg.Pool` guarda o pool; a opção `max` define o teto, 10 por padrão."
12 = "W é quanto tempo o recurso fica preso, não quanto a requisição demora."
```

```python name=pool_preso.py
BANCO = 0.008     # s de consulta
PARCEIRO = 0.072  # s esperando
POOL = 30


# Little: em uso = taxa x tempo PRESO
def em_uso(rps, w):
    return rps * w


for x in (1, 10):
    rps = 170 * x
    largo = em_uso(rps, BANCO + PARCEIRO)
    curto = em_uso(rps, BANCO)
    print(f"{x}x, parceiro: ~{largo:.1f}")
    print(f"{x}x, só banco: ~{curto:.1f}")
print("total do pool:", POOL)
```

```output
1x, parceiro: ~13.6
1x, só banco: ~1.4
10x, parceiro: ~136.0
10x, só banco: ~13.6
total do pool: 30
```

```notes
7 = "W: tempo preso, não a requisição."
17 = "A `Session` segura a conexão até `commit`, `rollback` ou `close`."
```

```go name=pool_preso.go
package main

import "fmt"

const (
	db       = 0.008 // s de consulta
	parceiro = 0.072 // s esperando
	pool     = 30
)

// Little: em uso = taxa x tempo PRESO
func emUso(rps, w float64) float64 {
	return rps * w
}

func main() {
	for _, x := range []int{1, 10} {
		rps := 170.0 * float64(x)
		largo := emUso(rps, db+parceiro)
		curto := emUso(rps, db)
		fmt.Printf("%dx, partner: ~%.1f\n", x, largo)
		fmt.Printf("%dx, DB only: ~%.1f\n", x, curto)
	}
	fmt.Println("pool total:", pool)
}
```

```output
1x, partner: ~13.6
1x, DB only: ~1.4
10x, partner: ~136.0
10x, DB only: ~13.6
pool total: 30
```

```notes
8 = "Em Go o pool fica dentro do `sql.DB`; o `SetMaxOpenConns` define o teto."
12 = "W é quanto tempo o recurso fica preso, não quanto a requisição demora."
```

```kotlin name=pool_preso.kt
import java.util.Locale

const val BANCO = 0.008    // s de query
const val PARCEIRO = 0.072 // s esperando
const val POOL = 30

// Little: em uso = taxa x tempo PRESO
fun emUso(rps: Double, w: Double) = rps * w

fun mostrar(x: Int, oque: String, valor: Double) =
    println("%dx, %s: ~%.1f".format(Locale.ROOT, x, oque, valor))

fun main() {
    for (x in listOf(1, 10)) {
        val rps = 170.0 * x
        mostrar(x, "parceiro", emUso(rps, BANCO + PARCEIRO))
        mostrar(x, "só banco", emUso(rps, BANCO))
    }
    println("total do pool: $POOL")
}
```

```output
1x, parceiro: ~13.6
1x, só banco: ~1.4
10x, parceiro: ~136.0
10x, só banco: ~13.6
total do pool: 30
```

```notes
8 = "W é quanto tempo o recurso fica preso, não quanto o request demora. No `Dispatchers.IO` rodam chamadas bloqueantes, como JDBC."
```

```cpp name=pool_preso.cpp
#include <print>
#include <string_view>

constexpr double BANCO = 0.008;    // s de query
constexpr double PARCEIRO = 0.072; // s esperando
constexpr int POOL = 30;

// Little: em uso = taxa x tempo PRESO
constexpr double em_uso(double rps, double w) { return rps * w; }

void mostrar(int x, std::string_view oque, double valor) {
    std::println("{}x, {}: ~{:.1f}", x, oque, valor);
}

int main() {
    for (int x : {1, 10}) {
        const double rps = 170.0 * x;
        mostrar(x, "parceiro", em_uso(rps, BANCO + PARCEIRO));
        mostrar(x, "só banco", em_uso(rps, BANCO));
    }
    std::println("total do pool: {}", POOL);
}
```

```output
1x, parceiro: ~13.6
1x, só banco: ~1.4
10x, parceiro: ~136.0
10x, só banco: ~13.6
total do pool: 30
```

```notes
9 = "W é quanto tempo o recurso fica preso, não quanto o request demora."
```

# Mais fundo: dados vivos e provar que foi você

- Escrita dupla é rápida mas diverge em silêncio. CDC não mexe no legado mas acopla ao esquema velho. Outbox dá contrato limpo mas muda o caminho de escrita.
- Reconcilie com dados de produção contra uma regra de corte combinada antes. Voltar a rota é uma flag; voltar os dados exige sincronização reversa.
- Conector de CDC parado faz o replication slot segurar o WAL e encher o disco do primário.
- Para provar "reduzi o p99 em 60%": métrica, carga, causa. Compare sob a mesma carga e some uma métrica do mecanismo.

## migracao.md

```md
# Mover dados vivos
**Escrita dupla:** o código grava no velho e no novo. Rápida, mas uma falha entre as duas gravações diverge em silêncio.
**CDC:** lê o **WAL** (Write-Ahead Log, Log de Escrita Antecipada) e publica cada mudança de linha. Backfill uma vez, CDC para o que muda depois.
**Outbox:** a linha de negócio e uma linha de evento na mesma transação; outro processo a repassa.
Antes da virada, reconcilie com dados de produção (contagem por dia, hash dos campos-chave) contra uma regra combinada antes: "duas semanas sem divergência inexplicada".
Voltar a rota é uma flag. Voltar os dados não é: mantenha a sincronização reversa por um tempo.
```

```notes
3 = "O Debezium tem o Outbox Event Router: lê a tabela outbox por CDC e junta os dois."
```

```panel
kind = "table"
title = "Três jeitos de levar as mudanças"
header = ["Técnica", "Ganha", "Paga"]
rows = [
  ["Escrita dupla", "Rápida de fazer", "Divergência silenciosa se falhar"],
  ["CDC", "Legado intocado", "Um componente a mais; acoplado ao esquema velho (contenha com uma camada de tradução)"],
  ["Outbox", "Evento de domínio com contrato claro", "Mexe no caminho de escrita da origem"],
]
```

## incidente-slot.log

{{quiz:c5-incident-1}}

## prova-p99.md

```md
# "Você cortou o p99 em 60%". Prove.
**Diga:** "p99 de 900 para 350 ms no mesmo pico de ~170 RPS, duas semanas antes e depois."
**Prove a causa:** um canary numa instância, comparado com as outras sob a mesma carga. Some uma métrica do mecanismo: consultas por request caíram de ~40 para 2.
**Custo da correção:** um fetch join não pagina em SQL, então são duas consultas: ids, depois fetch.
**O que não melhorou:** o p50 quase não mexeu, dominado pela rede. Diga isso.
```

```notes
2 = "Os números são do exemplo fictício: use só os seus, os que você consegue mostrar."
4 = "Os detalhes estão na lição de ORM (Object-Relational Mapping, Mapeamento Objeto-Relacional), JPA e N+1."
```
