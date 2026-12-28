+++
title = "IA no dia a dia de desenvolvimento"
npc = "Técnico Anísio Lupa"
hello = [
  "O assistente do laboratório escreve código mais rápido que eu.",
  "Mas quem assina o tubo de ensaio sou eu. Então eu confiro com a lupa, linha por linha.",
]
after = "Teste verde só diz que o teste não pegou. A lupa continua sua."

[techniques.characterize-first]
name = "Fixar antes de refatorar"
desc = "Testes de caracterização prendem o comportamento atual antes de a IA reescrever, e mostram o que mudou."

[techniques.definition-of-done]
name = "Pedido com critério de pronto"
desc = "O pedido diz objetivo, contexto do projeto, restrição e qual teste tem de passar, em vez de adjetivos."

[techniques.verify-dependency]
name = "Conferir quem publica"
desc = "Dependência sugerida só entra depois de ver no registro de pacotes se o nome é o oficial, desde quando e quem usa (em Java, o groupId no Maven Central)."
+++

# Pedir como quem passa um briefing

- Peço com objetivo, contexto, restrição e o teste que tem de passar.
- Tarefa grande: plano primeiro, depois passos pequenos com teste rodando.
- O que eu corrijo toda vez vai no arquivo de instruções do repositório. Procedimento ocasional vira skill.

## ideia.md

```md
# Pedir como quem passa um briefing
O assistente de **IA** (Inteligência Artificial) tem três modos: **autocompletar**, **chat** e **agente**.
Um bom pedido tem 5 partes: **objetivo**, **contexto**, **restrição**, **critério de pronto** e **formato**.
Tarefa grande: **plano primeiro**, você revisa o plano, depois passos pequenos.
A 1ª resposta é rascunho. Exemplo do projeto vale mais que adjetivo.
```

```notes
2 = "Por baixo é sempre um LLM (Large Language Model, Grande Modelo de Linguagem) com ferramentas: ler, buscar, editar, executar comando, rodar build e testes."
```

```panel
kind = "table"
title = "Fraco, forte, e o que mudou"
header = ["Pedido fraco", "Pedido forte", "O que mudou"]
rows = [
  ["Crie um endpoint de faturas.", "Em FaturaController, GET /faturas do usuário autenticado, paginado, no padrão de PedidoController. Spring Boot 3, sem dependência nova. Pronto quando FaturaControllerTest passar.", "objetivo, contexto, exemplo, restrição e critério de pronto"],
  ["Melhore este método.", "Sem mudar o comportamento, extraia as regras de desconto. Antes, escreva testes que fixem a saída atual.", "define \"melhor\" e protege o comportamento"],
  ["Por que está dando erro?", "Este teste falha com a stack trace abaixo. Liste três hipóteses e como descartar cada uma, antes de corrigir.", "dá evidência e pede raciocínio verificável"],
]
```

## CLAUDE.md

```md
# Serviço de cobrança
## Comandos
- Testes: ./mvnw test
## Convenções
- Java 21, Spring Boot 3. Records para DTOs.
- Dinheiro: BigDecimal com HALF_EVEN, nunca double.
## Armadilhas
- Endpoint de fatura filtra pelo cliente do token.
```

```notes
1 = "Arquivo de instruções do projeto: o agente lê em toda sessão, e ele muda por PR (Pull Request, Pedido de Integração), como código."
6 = "Regra que o código comum da internet viola: o agente não adivinha."
8 = "Prepara o cap. 2: o assistente tende a filtrar pelo id da URL."
```

```panel
kind = "list"
title = "Skill nova-migracao"
caption = "Só a description fica sempre no contexto. O resto entra quando a tarefa pede."
items = [
  "`name: nova-migracao` e `description: Cria uma migração Flyway no padrão do time.`",
  "NULL antes do NOT NULL, em outra migração.",
  "`CREATE INDEX CONCURRENTLY`, em arquivo separado.",
]
```

## incidente-time.txt

{{quiz:c1-incident-1}}

# Revisar como quem assina

- Reviso na ordem: entender, segurança, bordas, efeitos colaterais, erros, estilo.
- Confiro se todo método, propriedade e dependência existe na nossa versão, e quem publica.
- Teste verde só prova algo se falharia com o código errado.

## ideia.md

```md
# A IA escreve, você assina
A IA erra onde não tinha contexto: **IDOR** (Insecure Direct Object Reference, Referência Direta Insegura a Objeto), **SQL** (Structured Query Language, Linguagem de Consulta Estruturada) concatenado, transação.
Ordem: entender sem crer no comentário, segurança, bordas, efeitos colaterais, erros, estilo.
Alucinação em 3 graus: **método** (o compilador pega), **propriedade** (ignorada), **dependência** (ataque).
Teste gerado pela mesma IA costuma testar o mock.
```

```notes
2 = "Transação: o Spring aplica `@Transactional` por proxy. Método private, ou chamado de dentro da própria classe, não passa pelo proxy e fica sem transação."
4 = "`spring.datasource.hikari.max-pool` não existe: o Spring ignora e sobe com o padrão."
5 = "Mude um sinal no código: se o teste continua verde, ele não testa nada."
```

```panel
kind = "list"
title = "Antes de aprovar"
items = [
  "Consigo explicar cada linha?",
  "Quem pode chamar isso e de quem são os dados?",
  "Todo método e propriedade citados existem na nossa versão?",
  "O que acontece com entrada vazia, nula ou enorme?",
  "Erros viram log e status certo, ou somem?",
  "Os testes falhariam se o código estivesse errado?",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## Desconto.java

```java
import java.math.*;

public class Desconto {
    public static void main(String[] args) {
        System.out.println("double: "
            + new BigDecimal(0.1));
        System.out.println("String: "
            + new BigDecimal("0.10"));

        var valor = new BigDecimal("19.99");
        var bruto = valor.subtract(
            valor.multiply(new BigDecimal("0.10")));
        System.out.println("bruto: " + bruto);
        System.out.println("HALF_EVEN: "
            + bruto.setScale(2, RoundingMode.HALF_EVEN));
        try {
            bruto.setScale(2);
        } catch (ArithmeticException e) {
            System.out.println("setScale(2): "
                + e.getMessage());
        }
    }
}
```

```output
double: 0.1000000000000000055511151231257827021181583404541015625
String: 0.10
bruto: 17.9910
HALF_EVEN: 17.99
setScale(2): Rounding necessary
```

```notes
17 = "Somado ao catch da armadilha, fatura com mais de 2 casas vira lista vazia: dois erros que se escondem."
```

```rust name=desconto.rs
// dinheiro como inteiro: valor * 10^4
const ESCALA: i64 = 10_000;

fn texto(v: i64, casas: usize) -> String {
    let p = 10_i64.pow(casas as u32);
    format!("{}.{:0w$}", v / p, v % p, w = casas)
}

fn meio_par(v: i64) -> i64 {
    let (q, r) = (v / 100, v % 100);
    if r > 50 || (r == 50 && q % 2 == 1) { q + 1 } else { q }
}

fn escala_2(v: i64) -> Result<i64, &'static str> {
    if v % 100 == 0 { Ok(v / 100) } else { Err("precisa arredondar") }
}

fn main() {
    println!("f64: {:.55}", 0.1_f64);
    println!("inteiro: {}", texto(ESCALA / 10, 4));

    let valor = 19 * ESCALA + 9900; // 19.99
    let bruto = valor - valor * 10 / 100;
    println!("bruto: {}", texto(bruto, 4));
    println!("HALF_EVEN: {}", texto(meio_par(bruto), 2));
    if let Err(e) = escala_2(bruto) {
        println!("escala_2: {e}");
    }
}
```

```output
f64: 0.1000000000000000055511151231257827021181583404541015625
inteiro: 0.1000
bruto: 17.9910
HALF_EVEN: 17.99
escala_2: precisa arredondar
```

```notes
15 = "Somado ao `unwrap_or_default` da armadilha, fatura com mais de 2 casas vira lista vazia: dois erros que se escondem."
```

```python name=desconto.py
from decimal import ROUND_HALF_EVEN, Decimal, Inexact, localcontext

print(f"float: {Decimal(0.1)}")
print(f"str:   {Decimal('0.10')}")

valor = Decimal("19.99")
bruto = valor - valor * Decimal("0.10")
centavos = Decimal("0.01")
print(f"bruto: {bruto}")
print(f"HALF_EVEN: {bruto.quantize(centavos, rounding=ROUND_HALF_EVEN)}")

with localcontext() as contexto:
    contexto.traps[Inexact] = True
    try:
        bruto.quantize(centavos)
    except Inexact as e:
        print(f"com o trap Inexact: {type(e).__name__}")
```

```output
float: 0.1000000000000000055511151231257827021181583404541015625
str:   0.10
bruto: 17.9910
HALF_EVEN: 17.99
com o trap Inexact: Inexact
```

```notes
3 = "Criado de um `float`, o `Decimal` leva o erro binário junto. Crie dinheiro a partir de `str`."
13 = "Por padrão o `quantize` arredonda calado. O trap de `Inexact` transforma o dígito perdido em erro."
```

```go name=desconto.go
package main

import (
	"errors"
	"fmt"
)

// dinheiro como inteiro: valor * 10^4
const escala = 10_000

var errArredondar = errors.New("precisa arredondar")

func texto(v int64, casas int) string {
	p := int64(1)
	for range casas {
		p *= 10
	}
	return fmt.Sprintf("%d.%0*d", v/p, casas, v%p)
}

func meioPar(v int64) int64 {
	q, r := v/100, v%100
	if r > 50 || (r == 50 && q%2 == 1) {
		q++
	}
	return q
}

func centavos(v int64) (int64, error) {
	if v%100 != 0 {
		return 0, errArredondar
	}
	return v / 100, nil
}

func main() {
	fmt.Printf("float64: %.55f\n", 0.1)
	fmt.Println("inteiro:", texto(escala/10, 4))

	valor := int64(19*escala + 9900) // 19,99
	bruto := valor - valor*10/100
	fmt.Println("bruto:", texto(bruto, 4))
	fmt.Println("meio par:", texto(meioPar(bruto), 2))
	if _, err := centavos(bruto); err != nil {
		fmt.Println("centavos:", err)
	}
}
```

```output
float64: 0.1000000000000000055511151231257827021181583404541015625
inteiro: 0.1000
bruto: 17.9910
meio par: 17.99
centavos: precisa arredondar
```

```notes
37 = "`float64` carrega o erro binário junto. Dinheiro é inteiro ou `math/big`, nunca `float64`."
44 = "Somado ao erro ignorado da armadilha, uma fatura com mais de 2 casas vira uma lista vazia: dois erros que se escondem."
```

```typescript name=desconto.ts
// dinheiro como inteiro: valor × 10^4
const escala = 10_000n;

function texto(v: bigint, casas: number): string {
  const p = 10n ** BigInt(casas);
  const resto = String(v % p).padStart(casas, "0");
  return `${v / p}.${resto}`;
}

function meioPar(v: bigint): bigint {
  const [q, r] = [v / 100n, v % 100n];
  const sobe = r > 50n || (r === 50n && q % 2n === 1n);
  return sobe ? q + 1n : q;
}

function centavos(v: bigint): bigint {
  if (v % 100n !== 0n) throw new Error("precisa arredondar");
  return v / 100n;
}

console.log("number:", (0.1).toFixed(55));
console.log("inteiro:", texto(escala / 10n, 4));

const valor = 19n * escala + 9900n; // 19,99
const bruto = valor - (valor * 10n) / 100n;
console.log("bruto:", texto(bruto, 4));
console.log("meio par:", texto(meioPar(bruto), 2));
try {
  centavos(bruto);
} catch (erro) {
  console.log("centavos:", (erro as Error).message);
}
```

```output
number: 0.1000000000000000055511151231257827021181583404541015625
inteiro: 0.1000
bruto: 17.9910
meio par: 17.99
centavos: precisa arredondar
```

```notes
21 = "`number` carrega o erro binário junto. Dinheiro é `bigint` ou biblioteca decimal, nunca `number`."
29 = "Somado ao erro engolido da armadilha, uma fatura com mais de 2 casas vira uma lista vazia: dois erros que se escondem."
```

```kotlin name=desconto.kt
import java.math.BigDecimal
import java.math.RoundingMode

fun main() {
    println("double: ${BigDecimal(0.1)}")
    println("String: ${"0.10".toBigDecimal()}")
    println("toBigDecimal: ${0.1.toBigDecimal()}")

    val valor = "19.99".toBigDecimal()
    val bruto = valor - valor * "0.10".toBigDecimal()
    println("bruto: $bruto")
    val par = bruto.setScale(2, RoundingMode.HALF_EVEN)
    println("HALF_EVEN: $par")
    try {
        bruto.setScale(2)
    } catch (e: ArithmeticException) {
        println("setScale(2): ${e.message}")
    }
}
```

```output
double: 0.1000000000000000055511151231257827021181583404541015625
String: 0.10
toBigDecimal: 0.1
bruto: 17.9910
HALF_EVEN: 17.99
setScale(2): Rounding necessary
```

```notes
7 = "Num `Double`, `toBigDecimal()` passa pelo texto dele e dá 0.1. `BigDecimal(0.1)` guarda o erro binário."
15 = "Somado ao erro engolido da armadilha, fatura com mais de 2 casas vira lista vazia: dois erros que se escondem."
```

```csharp name=Desconto.cs
using System.Globalization;

var cultura = CultureInfo.GetCultureInfo("en-US");
Console.WriteLine($"double: {0.1.ToString("F25", cultura)}");
Console.WriteLine($"cast:   {((decimal)0.1).ToString(cultura)}");
Console.WriteLine($"m:      {0.10m.ToString(cultura)}");

var valor = 19.99m;
var bruto = valor - valor * 0.10m;
Mostrar("bruto", bruto);
Mostrar("arredondado", Math.Round(bruto, 2));
Mostrar("2.125", Math.Round(2.125m, 2));
Mostrar("2.125 para cima",
    Math.Round(2.125m, 2, MidpointRounding.AwayFromZero));

// decimal não avisa quando um dígito se perde: compare
if (Math.Round(bruto, 2) != bruto)
    Console.WriteLine("perdeu um dígito em 2 casas");

void Mostrar(string rotulo, decimal numero) =>
    Console.WriteLine($"{rotulo}: {numero.ToString(cultura)}");
```

```output
double: 0.1000000000000000055511151
cast:   0.1000000000000000055511151231
m:      0.10
bruto: 17.9910
arredondado: 17.99
2.125: 2.12
2.125 para cima: 2.13
perdeu um dígito em 2 casas
```

```notes
5 = "No .NET 11, converter um `double` leva o erro binário para o `decimal`. Comece o dinheiro por um literal `m` ou uma string."
12 = "`Math.Round` vai para o vizinho par por padrão. Diga o modo quando a regra for outra."
```

## incidente-dependencia.log

{{quiz:c2-incident-1}}

# Refatorar com rede, e saber quando não usar

- Antes de a IA refatorar, fixo o comportamento com testes e peço passos pequenos sem mudar comportamento.
- Quem abre e quem aprova o PR responde pelo código. PR gerado tem de caber numa revisão de verdade.
- Regra que vira código fica código. LLM só para texto livre, com a saída validada.

## ideia.md

```md
# Refatorar rápido exige rede
Fixe o comportamento **antes**, com testes de caracterização.
Passos pequenos, e peça "**sem mudar comportamento**".
Quem abre e quem aprova o PR responde pelo código.
Regra que vira código fica código: juros, imposto, validar o **CPF** (Cadastro de Pessoas Físicas).
Doc plausível e errada é pior que nenhuma: confira cada afirmação.
```

```notes
3 = "Misturar refatoração com correção de bug é o jeito mais fácil de quebrar algo sem ver."
4 = "Responder inclui o tamanho: PR que ninguém consegue ler inteiro é aprovado no cansaço."
```

```panel
kind = "table"
title = "Código tradicional contra LLM no sistema"
caption = "DORA (DevOps Research and Assessment, Pesquisa e Avaliação de DevOps) 2025: a IA amplifica o que o time já é."
header = ["", "Código", "LLM"]
rows = [
  ["Mesma saída?", "sim", "não garantido, nem com temperatura 0"],
  ["Como testar", "asserção exata", "casos avaliados por regra, amostragem"],
  ["Custo e latência", "microssegundos", "segundos e custo por token"],
  ["Bom para", "regra, cálculo, validação", "texto livre: resumir, classificar, extrair"],
]
```

## Caracterizacao.java

```java
public class Caracterizacao {
    // versão em produção, sem testes
    static int antigo(int kg, boolean capital) {
        if (kg <= 0) return 0;
        return (capital ? 10 : 15) + 2 * kg;
    }

    // versão "limpa" que o assistente devolveu
    static int novo(int kg, boolean capital) {
        int base = capital ? 10 : 15;
        return base + 2 * Math.max(kg, 0);
    }

    static int casos, mudou;

    // teste de caracterização: fixa o que existe
    static void conferir(int kg, boolean cap) {
        int a = antigo(kg, cap), n = novo(kg, cap);
        casos++;
        if (a == n) return;
        mudou++;
        System.out.println("kg=" + kg + " capital="
            + cap + ": " + a + " -> " + n);
    }

    public static void main(String[] args) {
        for (int kg : new int[]{0, 1, 5}) {
            conferir(kg, true);
            conferir(kg, false);
        }
        System.out.println(mudou + " de " + casos
            + " casos mudaram: não aprove");
    }
}
```

```output
kg=0 capital=true: 0 -> 10
kg=0 capital=false: 0 -> 15
2 de 6 casos mudaram: não aprove
```

```notes
11 = "A versão limpa mudou o kg=0: devolvia 0, agora cobra a base."
17 = "Teste de caracterização não diz o que é certo: diz o que mudou."
```

```rust name=caracterizacao.rs
// versao em producao, sem testes
fn antigo(kg: i32, capital: bool) -> i32 {
    if kg <= 0 {
        return 0;
    }
    (if capital { 10 } else { 15 }) + 2 * kg
}

// versao "limpa" que o assistente devolveu
fn novo(kg: i32, capital: bool) -> i32 {
    let base = if capital { 10 } else { 15 };
    base + 2 * kg.max(0)
}

// teste de caracterizacao: fixa o que existe
fn conferir(kg: i32, capital: bool, casos: &mut u32, mudou: &mut u32) {
    let (a, n) = (antigo(kg, capital), novo(kg, capital));
    *casos += 1;
    if a == n {
        return;
    }
    *mudou += 1;
    println!("kg={kg} capital={capital}: {a} -> {n}");
}

fn main() {
    let (mut casos, mut mudou) = (0, 0);
    for kg in [0, 1, 5] {
        conferir(kg, true, &mut casos, &mut mudou);
        conferir(kg, false, &mut casos, &mut mudou);
    }
    println!("{mudou} de {casos} casos mudaram: nao aprove");
}
```

```output
kg=0 capital=true: 0 -> 10
kg=0 capital=false: 0 -> 15
2 de 6 casos mudaram: nao aprove
```

```notes
12 = "A versão limpa mudou kg=0: antes devolvia 0, agora cobra a base."
23 = "Teste de caracterização não diz o que é certo: diz o que mudou."
```

```python name=caracterizacao.py
# versão em produção, sem testes
def legado(kg: int, capital: bool) -> int:
    if kg <= 0:
        return 0
    return (10 if capital else 15) + 2 * kg


# versão "limpa" que o assistente devolveu
def limpo(kg: int, capital: bool) -> int:
    base = 10 if capital else 15
    return base + 2 * max(kg, 0)


# teste de caracterização: trava o que existe
casos = mudaram = 0
for kg in (0, 1, 5):
    for capital in (True, False):
        antes, depois = legado(kg, capital), limpo(kg, capital)
        casos += 1
        if antes != depois:
            mudaram += 1
            print(f"kg={kg} capital={capital}: {antes} -> {depois}")
print(f"{mudaram} de {casos} casos mudaram: não aprovar")
```

```output
kg=0 capital=True: 0 -> 10
kg=0 capital=False: 0 -> 15
2 de 6 casos mudaram: não aprovar
```

```notes
11 = "A versão limpa mudou o kg=0: antes devolvia 0, agora cobra a base."
20 = "Um teste de caracterização não diz o que está certo: diz o que mudou."
```

```go name=caracterizacao.go
package main

import "fmt"

// versao em producao, sem testes
func legado(kg int, capital bool) int {
	if kg <= 0 {
		return 0
	}
	return base(capital) + 2*kg
}

// versao "limpa" que o assistente devolveu
func limpo(kg int, capital bool) int {
	return base(capital) + 2*max(kg, 0)
}

func base(capital bool) int {
	if capital {
		return 10
	}
	return 15
}

var casos, mudaram int

// teste de caracterizacao: trava o que existe
func conferir(kg int, capital bool) {
	a, n := legado(kg, capital), limpo(kg, capital)
	casos++
	if a == n {
		return
	}
	mudaram++
	fmt.Printf("kg=%d capital=%t: %d -> %d\n", kg, capital, a, n)
}

func main() {
	for _, kg := range []int{0, 1, 5} {
		conferir(kg, true)
		conferir(kg, false)
	}
	fmt.Printf("%d de %d casos mudaram: nao aprovar\n",
		mudaram, casos)
}
```

```output
kg=0 capital=true: 0 -> 10
kg=0 capital=false: 0 -> 15
2 de 6 casos mudaram: nao aprovar
```

```notes
15 = "A versão limpa mudou o kg=0: devolvia 0, agora cobra a base."
28 = "Teste de caracterização não diz o que é certo: diz o que mudou."
```

```typescript name=caracterizacao.ts
// versão em produção, sem testes
function legado(kg: number, capital: boolean): number {
  if (kg <= 0) return 0;
  return base(capital) + 2 * kg;
}

// versão "limpa" que o assistente devolveu
function limpo(kg: number, capital: boolean): number {
  return base(capital) + 2 * Math.max(kg, 0);
}

function base(capital: boolean): number {
  return capital ? 10 : 15;
}

let casos = 0;
let mudaram = 0;

// teste de caracterização: trava o que existe
function conferir(kg: number, capital: boolean): void {
  const [a, n] = [legado(kg, capital), limpo(kg, capital)];
  casos++;
  if (a === n) return;
  mudaram++;
  console.log(`kg=${kg} capital=${capital}: ${a} -> ${n}`);
}

for (const kg of [0, 1, 5]) {
  conferir(kg, true);
  conferir(kg, false);
}
console.log(
  `${mudaram} de ${casos} casos mudaram: não aprovar`,
);
```

```output
kg=0 capital=true: 0 -> 10
kg=0 capital=false: 0 -> 15
2 de 6 casos mudaram: não aprovar
```

```notes
9 = "A versão limpa mudou o kg=0: devolvia 0, agora cobra a base."
20 = "Teste de caracterização não diz o que é certo: diz o que mudou."
```

```kotlin name=caracterizacao.kt
// versão em produção, sem testes
fun antigo(kg: Int, capital: Boolean): Int =
    if (kg <= 0) 0 else (if (capital) 10 else 15) + 2 * kg

// versão "limpa" que o assistente devolveu
fun novo(kg: Int, capital: Boolean): Int {
    val base = if (capital) 10 else 15
    return base + 2 * maxOf(kg, 0)
}

// teste de caracterização: fixa o que existe
fun main() {
    val casos = listOf(0, 1, 5)
        .flatMap { listOf(it to true, it to false) }
    val mudou = casos.filter { (kg, capital) ->
        antigo(kg, capital) != novo(kg, capital)
    }
    for ((kg, capital) in mudou) {
        val antes = antigo(kg, capital)
        val depois = novo(kg, capital)
        println("kg=$kg capital=$capital: $antes -> $depois")
    }
    println("${mudou.size} de ${casos.size} casos mudaram: " +
        "não aprove")
}
```

```output
kg=0 capital=true: 0 -> 10
kg=0 capital=false: 0 -> 15
2 de 6 casos mudaram: não aprove
```

```notes
8 = "A versão limpa mudou o kg=0: devolvia 0, agora cobra a base."
15 = "Teste de caracterização não diz o que é certo: diz o que mudou."
```

```csharp name=Caracterizacao.cs
var casos = 0;
var mudou = 0;

foreach (var kg in (int[])[0, 1, 5])
{
    Conferir(kg, true);
    Conferir(kg, false);
}
Console.WriteLine(
    $"{mudou} de {casos} casos mudaram: não aprove");

// teste de caracterização: fixa o que existe
void Conferir(int kg, bool capital)
{
    var antes = Antigo(kg, capital);
    var depois = Novo(kg, capital);
    casos++;
    if (antes == depois) return;
    mudou++;
    Console.WriteLine(
        $"kg={kg} capital={capital}: {antes} -> {depois}");
}

// versão em produção, sem testes
static int Antigo(int kg, bool capital)
{
    if (kg <= 0) return 0;
    return (capital ? 10 : 15) + 2 * kg;
}

// versão "limpa" que o assistente devolveu
static int Novo(int kg, bool capital) =>
    (capital ? 10 : 15) + 2 * Math.Max(kg, 0);
```

```output
kg=0 capital=True: 0 -> 10
kg=0 capital=False: 0 -> 15
2 de 6 casos mudaram: não aprove
```

```notes
33 = "A versão limpa mudou o kg=0: antes devolvia 0, agora cobra a base."
12 = "Teste de caracterização não diz o que é certo: diz o que mudou."
```

## incidente-pr.txt

{{quiz:c3-incident-1}}

# Mais fundo: o que o entrevistador cava

- Sensação de velocidade não é dado: separo percepção de medição e meço tempo de ciclo, revisão e defeitos.
- Tudo que o agente lê pode virar instrução. A defesa é privilégio mínimo e PR revisado, não system prompt.
- Segredos fora do repositório e regras de deny no agente: o que ele lê pode ir ao provedor.
- Licença: a empresa responde como sempre. O detalhe jurídico é do jurídico.

## incidente-injection.txt

{{quiz:c4-incident-1}}

## settings.json

```json
{
  "permissions": {
    "deny": [
      "Read(./.env)",
      "Read(./.env.*)",
      "Read(./secrets/**)"
    ]
  }
}
```

```notes
4 = "O agente não lê só o que precisa: lê o que estiver ao alcance."
```

```panel
kind = "list"
title = "Na sua máquina"
items = [
  "Segredo fora do repositório.",
  "Nunca cole credencial de produção no chat.",
  "Plano que não treina com os seus dados.",
]
```

```panel
kind = "list"
title = "Código de terceiros"
items = [
  "O modelo pode reproduzir um trecho grande de código com licença restritiva, como a **GPL** (GNU General Public License, Licença Pública Geral GNU).",
  "Defesa: a política da empresa, o filtro de código público da ferramenta (o GitHub Copilot tem) e conferir bloco grande e específico.",
]
```

## produtividade.md

```md
# Sensação não é dado
**METR** (organização de pesquisa em avaliação de IA), 2025: estudo randomizado com devs experientes nos próprios repositórios.
Com IA, levaram ~19% mais tempo e achavam ter sido ~20% mais rápidos.
Dados de 2026 sugerem algum ganho, mas os autores chamam de evidência fraca.
Meça no time: tempo do 1º commit ao merge, rodadas de revisão e defeitos pós-merge.
Entrevista com IA liberada: o problema e a abordagem são seus, antes de qualquer prompt. Leia cada linha e rode as bordas.
```

```panel
kind = "bars"
title = "Percebido contra medido"
caption = "METR 2025. Os dados de 2026 apontam algum ganho, com evidência fraca."
unit = "%"
items = [
  { label = "Percebido", value = 20.0, color = "ok", text = "20% mais rápido" },
  { label = "Medido", value = 19.0, color = "erro", text = "19% mais lento" },
]
```
