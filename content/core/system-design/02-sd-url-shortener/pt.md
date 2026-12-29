+++
title = "Encurtador de URL"
npc = "Síndico Wanderley Portaria"
hello = [
  "Neste prédio ninguém decora endereço. Decora o número da sala.",
  "Senha de padaria nunca repete. Quer ver como eu distribuo os números?",
]
after = "Pode levar seu rolo de mil senhas. Não precisa me chamar a cada visitante."

[techniques.base62-ranges]
name = "Contador base62 em faixas"
desc = "Um id único vira texto base62, e cada instância reserva 1.000 ids por ida à sequência: nunca colide e não vai à rede a cada link."

[techniques.redirect-302]
name = "302, não 301"
desc = "Com 302, por padrão, todo acesso passa pelo servidor: dá para contar cliques, expirar e trocar o destino. O 301 o navegador pode guardar."

[techniques.queued-clicks]
name = "Clique na fila, sem esperar"
desc = "O send do clique ao Kafka pode esperar só poucos ms (no cliente Java, max.block.ms, padrão 60 s) e descarta o clique se falhar; gravar no banco antes do 302 multiplica as escritas por 100."
+++

# O código curto: contador, não hash

- Não derivo o código da URL: um id único vira base62, e sete caracteres dão 3,5 trilhões de códigos.
- Hash truncado colide muito antes do que parece: colisões ≈ n² ÷ 2N.
- Cada instância reserva uma faixa de 1.000 ids, e código de contador é previsível.

## ideia.md

```md
# Contador, não hash
A leitura é 100:1. O desafio é gerar códigos que nunca colidem.
- **Hash** da **URL** (Uniform Resource Locator, Localizador Uniforme de Recursos) truncado, como o **MD5** (Message-Digest Algorithm 5, Algoritmo de Resumo de Mensagem 5): sem coordenação, mas colide cedo.
- **Contador + base62**: um id único vira texto em 0-9, a-z, A-Z. Nunca colide.
- Cada instância reserva uma **faixa** de 1.000 ids: uma ida ao banco por faixa.
Cuidado: código de contador é adivinhável.
```

```notes
3 = "Paradoxo do aniversário: o que cresce são os pares. Colisões esperadas ≈ n² ÷ 2N, com n links e N códigos possíveis."
4 = "Base62 não leva +, / nem =, ao contrário do base64."
6 = "Código curto não é senha: destino privado exige login, e código imprevisível sai de gerador aleatório seguro com checagem de unicidade."
```

```panel
kind = "table"
title = "Como gerar o código"
header = ["Estratégia", "Colisão", "Coordenação", "Previsível?"]
rows = [
  ["hash truncado", "cresce com n²", "nenhuma; toda escrita consulta o banco", "não"],
  ["contador + faixas", "nunca", "uma ida por faixa", "sim"],
  ["chaves pré-geradas", "resolvida antes", "um serviço de chaves", "não"],
  ["Snowflake (64 bits)", "nunca", "só o id da máquina", "em parte; 11 caracteres"],
]
```

## Base62.java

```java
public class Base62 {
    static final String A = "0123456789"
        + "abcdefghijklmnopqrstuvwxyz"
        + "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

    static String codificar(long n) {
        var sb = new StringBuilder();
        do {
            sb.append(A.charAt((int) (n % 62)));
            n /= 62;
        } while (n > 0);
        return sb.reverse().toString();
    }

    static long sequencia = 1; // SEQUENCE no banco
    static long reservar(int tamanho) {
        long ini = sequencia;  // 1 ida ao banco
        sequencia += tamanho;
        return ini;
    }

    public static void main(String[] args) {
        for (long id : new long[]{61, 62, 1_000_000})
            System.out.println(id + " -> "
                + codificar(id));
        long a = reservar(1000);
        long b = reservar(1000);
        System.out.println("api-1: " + a + " a "
            + (a + 999) + ", sem rede");
        System.out.println("api-2: " + b + " a "
            + (b + 999) + ", sem rede");
        System.out.println("62^7 = "
            + (long) Math.pow(62, 7));
    }
}
```

```output
61 -> Z
62 -> 10
1000000 -> 4c92
api-1: 1 a 1000, sem rede
api-2: 1001 a 2000, sem rede
62^7 = 3521614606208
```

```notes
9 = "O resto da divisão é o dígito menos significativo e sai primeiro: por isso o reverse."
16 = "No JPA (Jakarta Persistence API, API de Persistência Jakarta) é o allocationSize do @SequenceGenerator. Reiniciar deixa buracos: num link, não importa."
```

```python name=base62.py
from string import ascii_lowercase, ascii_uppercase, digits

A = digits + ascii_lowercase + ascii_uppercase


def codificar(n: int) -> str:
    saida = []
    while True:
        n, resto = divmod(n, 62)
        saida.append(A[resto])
        if n == 0:
            return "".join(reversed(saida))


sequencia = 1  # SEQUENCE no banco


def reservar(tamanho: int) -> range:
    global sequencia
    ini = sequencia  # 1 ida ao banco
    sequencia += tamanho
    return range(ini, sequencia)


for n in (61, 62, 1_000_000):
    print(f"{n} -> {codificar(n)}")
a = reservar(1000)
b = reservar(1000)
print(f"api-1: {a[0]} a {a[-1]}, sem rede")
print(f"api-2: {b[0]} a {b[-1]}, sem rede")
print(f"62^7 = {62**7}")
```

```output
61 -> Z
62 -> 10
1000000 -> 4c92
api-1: 1 a 1000, sem rede
api-2: 1001 a 2000, sem rede
62^7 = 3521614606208
```

```notes
9 = "O resto da divisão é o dígito menos significativo e sai primeiro."
21 = "No Postgres, uma SEQUENCE com INCREMENT BY 1000 dá uma faixa por nextval. Buracos não importam."
```

```kotlin name=base62.kt
const val A = "0123456789" +
    "abcdefghijklmnopqrstuvwxyz" +
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ"

fun codificar(id: Long): String {
    val sb = StringBuilder()
    var n = id
    do {
        sb.insert(0, A[(n % 62).toInt()])
        n /= 62
    } while (n > 0)
    return sb.toString()
}

var sequencia = 1L // SEQUENCE no banco

// 1 ida ao banco
fun reservar(tamanho: Int): LongRange {
    val ini = sequencia
    sequencia += tamanho
    return ini until sequencia
}

fun main() {
    for (id in listOf(61L, 62L, 1_000_000L))
        println("$id -> ${codificar(id)}")
    val a = reservar(1000)
    val b = reservar(1000)
    println("api-1: ${a.first} a ${a.last}, sem rede")
    println("api-2: ${b.first} a ${b.last}, sem rede")
    println("62^7 = ${(1..7).fold(1L) { p, _ -> p * 62 }}")
}
```

```output
61 -> Z
62 -> 10
1000000 -> 4c92
api-1: 1 a 1000, sem rede
api-2: 1001 a 2000, sem rede
62^7 = 3521614606208
```

```notes
9 = "O resto da divisão é o dígito menos significativo e sai primeiro."
21 = "No JPA (Jakarta Persistence API, API de Persistência Jakarta) é o allocationSize do @SequenceGenerator. Reiniciar deixa buracos: num link, não importa."
```

```go name=base62.go
package main

import (
	"fmt"
	"slices"
)

const alfabeto = "0123456789" +
	"abcdefghijklmnopqrstuvwxyz" +
	"ABCDEFGHIJKLMNOPQRSTUVWXYZ"

func codificar(n int64) string {
	var b []byte
	for {
		b = append(b, alfabeto[n%62])
		n /= 62
		if n == 0 {
			break
		}
	}
	slices.Reverse(b)
	return string(b)
}

var sequencia int64 = 1 // SEQUENCE no banco

func reservar(tamanho int64) int64 {
	ini := sequencia // 1 ida ao banco
	sequencia += tamanho
	return ini
}

func main() {
	for _, id := range []int64{61, 62, 1_000_000} {
		fmt.Println(id, "->", codificar(id))
	}
	a := reservar(1000)
	b := reservar(1000)
	fmt.Printf("api-1: %d a %d, sem rede\n", a, a+999)
	fmt.Printf("api-2: %d a %d, sem rede\n", b, b+999)
	total := int64(1)
	for range 7 {
		total *= 62
	}
	fmt.Println("62^7 =", total)
}
```

```output
61 -> Z
62 -> 10
1000000 -> 4c92
api-1: 1 a 1000, sem rede
api-2: 1001 a 2000, sem rede
62^7 = 3521614606208
```

```notes
15 = "O resto da divisão é o dígito menos significativo e sai primeiro: por isso o slices.Reverse."
27 = "No Postgres, uma SEQUENCE com INCREMENT BY 1000 dá uma faixa por nextval. Buracos não importam."
```

```typescript name=base62.ts
const A = "0123456789" +
  "abcdefghijklmnopqrstuvwxyz" +
  "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

function codificar(n: number): string {
  const saida: string[] = [];
  do {
    saida.push(A.charAt(n % 62));
    n = Math.floor(n / 62);
  } while (n > 0);
  return saida.reverse().join("");
}

let sequencia = 1; // SEQUENCE no banco
function reservar(tamanho: number) {
  const inicio = sequencia; // 1 ida ao banco
  sequencia += tamanho;
  return inicio;
}

for (const id of [61, 62, 1_000_000]) console.log(`${id} -> ${codificar(id)}`);
const a = reservar(1000);
const b = reservar(1000);
console.log(`api-1: ${a} a ${a + 999}, sem rede`);
console.log(`api-2: ${b} a ${b + 999}, sem rede`);
console.log(`62^7 = ${62 ** 7}`);
```

```output
61 -> Z
62 -> 10
1000000 -> 4c92
api-1: 1 a 1000, sem rede
api-2: 1001 a 2000, sem rede
62^7 = 3521614606208
```

```notes
8 = "O resto da divisão é o dígito menos significativo e sai primeiro."
17 = "No Postgres, uma SEQUENCE com INCREMENT BY 1000 dá uma faixa por nextval. Buracos não importam."
```

```ruby name=base62.rb
ALFABETO = [*"0".."9", *"a".."z", *"A".."Z"].join

def codificar(numero)
  digitos = +""
  loop do
    numero, resto = numero.divmod(62)
    digitos << ALFABETO[resto]
    break if numero.zero?
  end
  digitos.reverse
end

# SEQUENCE no banco
class Sequencia
  def initialize = @proximo = 1

  def reservar(tamanho)
    inicio = @proximo # 1 ida ao banco
    @proximo += tamanho
    inicio...@proximo
  end
end

[61, 62, 1_000_000].each do |id|
  puts "#{id} -> #{codificar(id)}"
end
sequencia = Sequencia.new
%w[api-1 api-2].each do |api|
  faixa = sequencia.reservar(1000)
  puts "#{api}: #{faixa.min} a #{faixa.max}, sem rede"
end
puts "62^7 = #{62**7}"
```

```output
61 -> Z
62 -> 10
1000000 -> 4c92
api-1: 1 a 1000, sem rede
api-2: 1001 a 2000, sem rede
62^7 = 3521614606208
```

```notes
6 = "O primeiro resto é o último dígito: daí o reverse."
19 = "No Postgres: sequência com INCREMENT BY 1000. Buracos não importam."
```

```csharp name=base62.cs
const string Alfabeto = "0123456789"
    + "abcdefghijklmnopqrstuvwxyz"
    + "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

string Codificar(long n)
{
    var digitos = new Stack<char>();
    do
    {
        digitos.Push(Alfabeto[(int)(n % 62)]);
        n /= 62;
    } while (n > 0);
    return new string([.. digitos]);
}

long sequencia = 1; // SEQUENCE no banco
long Reservar(int tamanho)
{
    var inicio = sequencia; // 1 ida ao banco
    sequencia += tamanho;
    return inicio;
}

foreach (var id in new long[] { 61, 62, 1_000_000 })
    Console.WriteLine($"{id} -> {Codificar(id)}");
var a = Reservar(1000);
var b = Reservar(1000);
Console.WriteLine($"api-1: {a} a {a + 999}, sem rede");
Console.WriteLine($"api-2: {b} a {b + 999}, sem rede");
var total = Enumerable.Repeat(62L, 7).Aggregate((p, x) => p * x);
Console.WriteLine($"62^7 = {total}");
```

```output
61 -> Z
62 -> 10
1000000 -> 4c92
api-1: 1 a 1000, sem rede
api-2: 1001 a 2000, sem rede
62^7 = 3521614606208
```

```notes
10 = "O primeiro resto é o último dígito: a pilha devolve na ordem inversa."
16 = "No Postgres: sequência com INCREMENT BY 1000. Buracos não importam."
```

```php name=base62.php
<?php

declare(strict_types=1);

const ALFABETO = '0123456789'
    . 'abcdefghijklmnopqrstuvwxyz'
    . 'ABCDEFGHIJKLMNOPQRSTUVWXYZ';

function codificar(int $n): string
{
    $digitos = '';
    do {
        $digitos .= ALFABETO[$n % 62];
        $n = intdiv($n, 62);
    } while ($n > 0);
    return strrev($digitos);
}

final class Sequencia
{
    private int $proximo = 1; // SEQUENCE no banco

    public function reservar(int $tamanho): int
    {
        $inicio = $this->proximo; // 1 ida ao banco
        $this->proximo += $tamanho;
        return $inicio;
    }
}

foreach ([61, 62, 1_000_000] as $id) {
    echo "$id -> ", codificar($id), "\n";
}
$sequencia = new Sequencia();
$a = $sequencia->reservar(1000);
$b = $sequencia->reservar(1000);
echo "api-1: $a a ", $a + 999, ", sem rede\n";
echo "api-2: $b a ", $b + 999, ", sem rede\n";
echo '62^7 = ', 62 ** 7, "\n";
```

```output
61 -> Z
62 -> 10
1000000 -> 4c92
api-1: 1 a 1000, sem rede
api-2: 1001 a 2000, sem rede
62^7 = 3521614606208
```

```notes
16 = "O primeiro resto é o último dígito: o strrev devolve a ordem."
26 = "No Postgres: sequência com INCREMENT BY 1000. Buracos não importam."
```

```panel
kind = "list"
title = "Por que faixa e não um id por link"
items = [
  "Uma `SEQUENCE` ou um `INCR` aguentam dezenas de milhares de ids/s: vazão não é o motivo.",
  "A faixa tira uma ida à rede e um ponto único de falha de cada criação.",
]
```

## incidente-boletos.log

{{quiz:c1-incident-1}}

# Leitura manda: 302, cache e o clique fora do caminho

- Redirecionar é o produto: cache-aside, Redis primeiro e banco na falta.
- Uso 302, para todo acesso passar pelo servidor: contar, expirar e trocar o destino.
- O clique vai como evento ao Kafka, esperando no máximo poucos ms (max.block.ms no Java), e nunca vira escrita antes do 302.

## ideia.md

```md
# Dois caminhos, um é o produto
- **Criar** é raro: id da faixa, base62, grava.
- **Redirecionar** é o produto: Redis primeiro e, na falta, o banco, com **TTL** (Time To Live, Tempo de Vida). É o cache-aside.
- O 404 também vai ao cache, por pouco tempo.
- **302**: todo acesso volta ao servidor. O 301 o navegador guarda.
- O **clique** sai como evento, sem esperar.
```

```notes
2 = "A **API** (Application Programming Interface, Interface de Programação de Aplicações) pega um id da faixa reservada."
4 = "É o cache negativo da Usina. Um robô que chuta códigos não chega ao banco."
6 = "No cliente Java do Kafka, o send() devolve um futuro; .get() esperaria o broker. Antes, ele espera os metadados do tópico até max.block.ms (padrão 60.000 ms)."
```

```python name=ideia.md
# Dois caminhos, um é o produto
- **Criar** é raro: id da faixa, base62, grava.
- **Redirecionar** é o produto: Redis primeiro e, na falta, o banco, com **TTL** (Time To Live, Tempo de Vida). É o cache-aside.
- O 404 também vai ao cache, por pouco tempo.
- **302**: todo acesso volta ao servidor. O 301 o navegador guarda.
- O **clique** sai como evento, sem esperar.
```

```notes
2 = "A **API** (Application Programming Interface, Interface de Programação de Aplicações) pega um id da faixa reservada."
4 = "É o cache negativo da Usina. Um robô que chuta códigos não chega ao banco."
6 = "No aiokafka, await send() devolve um futuro, e esperar esse futuro seria esperar o broker. Antes, o send() espera os metadados do tópico até request_timeout_ms (padrão 40.000 ms)."
```

```go name=ideia.md
# Dois caminhos, um é o produto
- **Criar** é raro: id da faixa, base62, grava.
- **Redirecionar** é o produto: Redis primeiro e, na falta, o banco, com **TTL** (Time To Live, Tempo de Vida). É o cache-aside.
- O 404 também vai ao cache, por pouco tempo.
- **302**: todo acesso volta ao servidor. O 301 o navegador guarda.
- O **clique** sai como evento, sem esperar.
```

```notes
2 = "A **API** (Application Programming Interface, Interface de Programação de Aplicações) pega um id da faixa reservada."
4 = "É o cache negativo da Usina. Um robô que chuta códigos não chega ao banco."
6 = "Em Go, o r.Context() é cancelado quando o handler retorna: o que publica o clique depois disso precisa de um contexto próprio, com prazo."
```

```typescript name=ideia.md
# Dois caminhos, um é o produto
- **Criar** é raro: id da faixa, base62, grava.
- **Redirecionar** é o produto: Redis primeiro e, na falta, o banco, com **TTL** (Time To Live, Tempo de Vida). É o cache-aside.
- O 404 também vai ao cache, por pouco tempo.
- **302**: todo acesso volta ao servidor. O 301 o navegador guarda.
- O **clique** sai como evento, sem esperar.
```

```notes
2 = "A **API** (Application Programming Interface, Interface de Programação de Aplicações) pega um id da faixa reservada."
4 = "É o cache negativo da Usina. Um robô que chuta códigos não chega ao banco."
6 = "No KafkaJS, send() devolve uma promise que é rejeitada se a entrega falha: uma rejeição que ninguém trata derruba o Node."
```

```ruby name=ideia.md
# Dois caminhos, um é o produto
- **Criar** é raro: id da faixa, base62, grava.
- **Redirecionar** é o produto: Redis primeiro e, na falta, o banco, com **TTL** (Time To Live, Tempo de Vida). É o cache-aside.
- O 404 também vai ao cache, por pouco tempo.
- **302**: todo acesso volta ao servidor. O 301 o navegador guarda.
- O **clique** sai como evento, sem esperar.
```

```notes
2 = "A **API** (Application Programming Interface, Interface de Programação de Aplicações) pega um id da faixa reservada."
4 = "É o cache negativo da Usina. Um robô que chuta códigos não chega ao banco."
6 = "No WaterDrop, o produtor do Karafka, produce_sync espera o broker confirmar; produce_async devolve um handle sem esperar."
```

```csharp name=ideia.md
# Dois caminhos, um é o produto
- **Criar** é raro: id da faixa, base62, grava.
- **Redirecionar** é o produto: Redis primeiro e, na falta, o banco, com **TTL** (Time To Live, Tempo de Vida). É o cache-aside.
- O 404 também vai ao cache, por pouco tempo.
- **302**: todo acesso volta ao servidor. O 301 o navegador guarda.
- O **clique** sai como evento, sem esperar.
```

```notes
2 = "A **API** (Application Programming Interface, Interface de Programação de Aplicações) pega um id da faixa reservada."
4 = "É o cache negativo da Usina. Um robô que chuta códigos não chega ao banco."
6 = "No Confluent.Kafka, ProduceAsync devolve uma Task que completa quando o broker responde; Produce só enfileira e retorna."
```

```php name=ideia.md
# Dois caminhos, um é o produto
- **Criar** é raro: id da faixa, base62, grava.
- **Redirecionar** é o produto: Redis primeiro e, na falta, o banco, com **TTL** (Time To Live, Tempo de Vida). É o cache-aside.
- O 404 também vai ao cache, por pouco tempo.
- **302**: todo acesso volta ao servidor. O 301 o navegador guarda.
- O **clique** sai como evento, sem esperar.
```
```notes
2 = "A **API** (Application Programming Interface, Interface de Programação de Aplicações) pega um id da faixa reservada."
4 = "É o cache negativo da Usina. Um robô que chuta códigos não chega ao banco."
6 = "O PHP não traz cliente Kafka: o usual é a extensão php-rdkafka, sobre a librdkafka. No PHP-FPM, fastcgi_finish_request() entrega a resposta ao cliente e o script continua rodando, com o worker ainda ocupado."
```

```panel
kind = "flow"
title = "GET /{code}"
caption = "O clique sai para o Kafka e um agregador, sem esperar."
steps = [
  "Cliente",
  "API",
  "Redis",
  "Banco",
  "302",
]
```

```panel
kind = "table"
title = "301 × 302"
header = ["", "O navegador guarda?", "O que você perde"]
rows = [
  ["301", "sim, pode", "cliques, e trocar ou revogar o destino"],
  ["302", "não, por padrão", "nada: toda visita chega"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## CargaNoBanco.java

```java
public class CargaNoBanco {
    static final int LER = 100_000, CRIAR = 1_000;

    // operações no banco para LER redirecionamentos
    static long banco(double acerto, boolean sync) {
        long faltas = Math.round(LER * (1 - acerto));
        long cliques = sync ? LER : 0;
        return faltas + cliques + CRIAR;
    }

    public static void main(String[] args) {
        System.out.println("sem cache, clique sincrono: "
            + banco(0, true));
        System.out.println("cache 95%, clique sincrono: "
            + banco(0.95, true));
        System.out.println("cache 95%, clique na fila:  "
            + banco(0.95, false));
    }
}
```

```output
sem cache, clique sincrono: 201000
cache 95%, clique sincrono: 106000
cache 95%, clique na fila:  6000
```

```notes
7 = "Cada leitura vira uma escrita."
17 = "O Kafka absorve, e o banco principal só vê faltas e criações."
```

```python name=carga_no_banco.py
LER = 100_000
CRIAR = 1_000


# operações no banco para LER redirecionamentos
def banco(acerto: float, sync: bool) -> int:
    faltas = round(LER * (1 - acerto))
    cliques = LER if sync else 0
    return faltas + cliques + CRIAR


print(f"sem cache, clique síncrono: {banco(0, sync=True)}")
print(f"cache 95%, clique síncrono: {banco(0.95, sync=True)}")
print(f"cache 95%, clique na fila:  {banco(0.95, sync=False)}")
```

```output
sem cache, clique síncrono: 201000
cache 95%, clique síncrono: 106000
cache 95%, clique na fila:  6000
```

```notes
8 = "Cada leitura vira uma escrita."
14 = "O Kafka absorve, e o banco principal só vê faltas e criações."
```

```kotlin name=carga_no_banco.kt
import kotlin.math.roundToLong

const val LER = 100_000L
const val CRIAR = 1_000L

// operações no banco para LER redirecionamentos
fun banco(acerto: Double, sync: Boolean): Long {
    val faltas = (LER * (1 - acerto)).roundToLong()
    val cliques = if (sync) LER else 0L
    return faltas + cliques + CRIAR
}

fun main() {
    println("sem cache, clique síncrono: " +
        banco(0.0, sync = true))
    println("cache 95%, clique síncrono: " +
        banco(0.95, sync = true))
    println("cache 95%, clique na fila:  " +
        banco(0.95, sync = false))
}
```

```output
sem cache, clique síncrono: 201000
cache 95%, clique síncrono: 106000
cache 95%, clique na fila:  6000
```

```notes
9 = "Cada leitura vira uma escrita."
19 = "O Kafka absorve, e o banco principal só vê faltas e criações."
```

```go name=carga_no_banco.go
package main

import (
	"fmt"
	"math"
)

const (
	ler   = 100_000
	criar = 1_000
)

// operações no banco para ler redirecionamentos
func banco(acerto float64, sincrono bool) int64 {
	faltas := int64(math.Round(ler * (1 - acerto)))
	var cliques int64
	if sincrono {
		cliques = ler
	}
	return faltas + cliques + criar
}

func main() {
	fmt.Println("sem cache, clique síncrono:",
		banco(0, true))
	fmt.Println("cache 95%, clique síncrono:",
		banco(0.95, true))
	fmt.Println("cache 95%, clique na fila: ",
		banco(0.95, false))
}
```

```output
sem cache, clique síncrono: 201000
cache 95%, clique síncrono: 106000
cache 95%, clique na fila:  6000
```

```notes
18 = "Cada leitura vira uma escrita."
29 = "O Kafka absorve, e o banco principal só vê faltas e criações."
```

```typescript name=carga-no-banco.ts
const LER = 100_000;
const CRIAR = 1_000;

// operações no banco para LER redirecionamentos
function banco(acerto: number, { sincrono }: { sincrono: boolean }) {
  const faltas = Math.round(LER * (1 - acerto));
  const cliques = sincrono ? LER : 0;
  return faltas + cliques + CRIAR;
}

console.log(`sem cache, clique síncrono: ${banco(0, { sincrono: true })}`);
console.log(`cache 95%, clique síncrono: ${banco(0.95, { sincrono: true })}`);
console.log(`cache 95%, clique na fila:  ${banco(0.95, { sincrono: false })}`);
```

```output
sem cache, clique síncrono: 201000
cache 95%, clique síncrono: 106000
cache 95%, clique na fila:  6000
```

```notes
7 = "Cada leitura vira uma escrita."
13 = "O Kafka absorve, e o banco principal só vê faltas e criações."
```

```ruby name=carga_no_banco.rb
LER = 100_000
CRIAR = 1_000

# operações no banco para LER redirecionamentos
def banco(acerto, sincrono:)
  faltas = (LER * (1 - acerto)).round
  cliques = sincrono ? LER : 0
  faltas + cliques + CRIAR
end

puts "sem cache, clique síncrono: " \
     "#{banco(0, sincrono: true)}"
puts "cache 95%, clique síncrono: " \
     "#{banco(0.95, sincrono: true)}"
puts "cache 95%, clique na fila:  " \
     "#{banco(0.95, sincrono: false)}"
```

```output
sem cache, clique síncrono: 201000
cache 95%, clique síncrono: 106000
cache 95%, clique na fila:  6000
```

```notes
7 = "Cada leitura vira uma escrita."
16 = "O Kafka absorve, e o banco principal só vê faltas e criações."
```

```csharp name=carga_no_banco.cs
const int Ler = 100_000, Criar = 1_000;

// operações no banco para Ler redirecionamentos
long Banco(double acerto, bool sincrono)
{
    var faltas = (long)Math.Round(Ler * (1 - acerto));
    long cliques = sincrono ? Ler : 0;
    return faltas + cliques + Criar;
}

Console.WriteLine($"sem cache, clique síncrono: {Banco(0, sincrono: true)}");
Console.WriteLine($"cache 95%, clique síncrono: {Banco(0.95, sincrono: true)}");
Console.WriteLine($"cache 95%, clique na fila:  {Banco(0.95, sincrono: false)}");
```

```output
sem cache, clique síncrono: 201000
cache 95%, clique síncrono: 106000
cache 95%, clique na fila:  6000
```

```notes
7 = "Cada leitura vira uma escrita."
13 = "O Kafka absorve, e o banco principal só vê faltas e criações."
```

```php name=carga_no_banco.php
<?php

declare(strict_types=1);

const LEITURAS = 100_000;
const CRIACOES = 1_000;

// operações no banco para LEITURAS redirecionamentos
function banco(float $acerto, bool $sync): int
{
    $faltas = (int) round(LEITURAS * (1 - $acerto));
    $cliques = $sync ? LEITURAS : 0;
    return $faltas + $cliques + CRIACOES;
}

echo 'sem cache, clique síncrono: ', banco(0, sync: true), "\n";
echo 'cache 95%, clique síncrono: ', banco(0.95, sync: true), "\n";
echo 'cache 95%, clique na fila:  ', banco(0.95, sync: false), "\n";
```

```output
sem cache, clique síncrono: 201000
cache 95%, clique síncrono: 106000
cache 95%, clique na fila:  6000
```

```notes
12 = "Cada leitura vira uma escrita."
18 = "O Kafka absorve, e o banco principal só vê faltas e criações."
```

## incidente-kafka.log

{{quiz:c2-incident-1}}

# Quando o cache cai ou uma chave esquenta

- Com 95% de acerto o banco vê 5%. Sem o Redis, vê 20 vezes mais: dimensiono para o modo degradado.
- Mais nós não dividem uma chave quente: copio o valor com cache local, réplicas ou CDN.
- Desativar um link é limpar cada camada, e o shard é pelo próprio código.

## incidente-redis.log

{{quiz:c3-incident-1}}

## ideia.md

```md
# Chave quente, invalidação, shard
- **Chave quente**: um link viral cai inteiro num nó. Mais nós não ajudam. Copie o valor: cache local de segundos, réplicas ou **CDN** (Content Delivery Network, Rede de Distribuição de Conteúdo).
- **Desativar** é limpar cada camada. O que escapar é limitado pelo TTL.
- **Shard pelo código**: toda leitura é uma busca por código. O anel (Biblioteca) move cerca de 1/N das chaves ao entrar um shard; o hash % N, de 3 para 4, move 75%.
```

```notes
4 = "Durante a migração, leia do dono novo e, se faltar, do antigo."
```

```panel
kind = "table"
title = "Desativar: camada por camada"
header = ["Camada", "Como limpar", "Pior caso"]
rows = [
  ["Redis", "`DEL`", "nenhum"],
  ["cache local", "evento de invalidação", "TTL de segundos"],
  ["CDN", "purge", "TTL curto"],
  ["navegador com 301", "impossível", "para sempre"],
]
```

## ChaveQuente.java

```java
public class ChaveQuente {
    static final int RPS = 200_000; // um link viral

    // a chave mora em um nó só: os outros ficam livres
    static long noMaisCheio(int nos) {
        long[] carga = new long[nos];
        int h = "aZ3k9Qx".hashCode();
        carga[Math.floorMod(h, nos)] = RPS;
        long max = 0;
        for (long c : carga) max = Math.max(max, c);
        return max;
    }

    // cada instância busca no Redis 1 vez por TTL
    static long redisVe(int instancias, int ttlSeg) {
        return instancias / ttlSeg;
    }

    public static void main(String[] args) {
        for (int nos : new int[] {3, 12})
            System.out.println(nos + " nós: mais cheio "
                + noMaisCheio(nos) + " req/s");
        System.out.println("cache local 1 s, 50 pods:");
        System.out.println("  Redis vê " + redisVe(50, 1)
            + " req/s");
    }
}
```

```output
3 nós: mais cheio 200000 req/s
12 nós: mais cheio 200000 req/s
cache local 1 s, 50 pods:
  Redis vê 50 req/s
```

```notes
23 = "O preço: um link desativado segue redirecionando até o TTL vencer."
```

```python name=chave_quente.py
from zlib import crc32

RPS = 200_000  # um link viral


# a chave mora em um nó só: os outros ficam livres
def no_mais_cheio(nos: int) -> int:
    carga = [0] * nos
    dono = crc32(b"aZ3k9Qx") % nos
    carga[dono] = RPS
    return max(carga)


# cada instância busca no Redis 1 vez por TTL
def redis_ve(instancias: int, ttl_seg: int) -> int:
    return instancias // ttl_seg


for nos in (3, 12):
    print(f"{nos} nós: mais cheio {no_mais_cheio(nos)} req/s")
print("cache local 1 s, 50 pods:")
print(f"  Redis vê {redis_ve(50, 1)} req/s")
```

```output
3 nós: mais cheio 200000 req/s
12 nós: mais cheio 200000 req/s
cache local 1 s, 50 pods:
  Redis vê 50 req/s
```

```notes
16 = "O preço: um link desativado segue redirecionando até o TTL vencer."
```

```kotlin name=chave_quente.kt
const val RPS = 200_000L // um link viral

// a chave mora em um nó só: os outros ficam livres
fun noMaisCheio(nos: Int): Long {
    val dono = "aZ3k9Qx".hashCode().mod(nos)
    val carga = LongArray(nos) { if (it == dono) RPS else 0 }
    return carga.max()
}

// cada instância busca no Redis 1 vez por TTL
fun redisVe(instancias: Int, ttlSeg: Int) =
    instancias / ttlSeg

fun main() {
    for (nos in listOf(3, 12))
        println("$nos nós: mais cheio " +
            "${noMaisCheio(nos)} req/s")
    println("cache local 1 s, 50 pods:")
    println("  Redis vê ${redisVe(50, 1)} req/s")
}
```

```output
3 nós: mais cheio 200000 req/s
12 nós: mais cheio 200000 req/s
cache local 1 s, 50 pods:
  Redis vê 50 req/s
```

```notes
12 = "O preço: um link desativado segue redirecionando até o TTL vencer."
```

```go name=chave_quente.go
package main

import (
	"fmt"
	"hash/fnv"
)

const rps = 200_000 // um link viral

// a chave mora em um nó só: os outros ficam livres
func noMaisCheio(nos int) int {
	carga := make([]int, nos)
	h := fnv.New32a()
	h.Write([]byte("aZ3k9Qx"))
	carga[h.Sum32()%uint32(nos)] = rps
	maior := 0
	for _, c := range carga {
		maior = max(maior, c)
	}
	return maior
}

// cada instância busca no Redis 1 vez por TTL
func redisVe(instancias, ttlSeg int) int {
	return instancias / ttlSeg
}

func main() {
	for _, nos := range []int{3, 12} {
		fmt.Printf("%d nós: mais cheio %d req/s\n",
			nos, noMaisCheio(nos))
	}
	fmt.Println("cache local 1 s, 50 pods:")
	fmt.Printf("  Redis vê %d req/s\n", redisVe(50, 1))
}
```

```output
3 nós: mais cheio 200000 req/s
12 nós: mais cheio 200000 req/s
cache local 1 s, 50 pods:
  Redis vê 50 req/s
```

```notes
33 = "O preço: um link desativado segue redirecionando até o TTL vencer."
```

```typescript name=chave-quente.ts
import { createHash } from "node:crypto";

const RPS = 200_000; // um link viral

// a chave mora em um nó só: os outros ficam livres
function noMaisCheio(nos: number) {
  const carga = new Array<number>(nos).fill(0);
  const hash = createHash("md5").update("aZ3k9Qx").digest();
  carga[hash.readUInt32BE() % nos] = RPS;
  return Math.max(...carga);
}

// cada instância busca no Redis 1 vez por TTL
const redisVe = (instancias: number, ttlSeg: number) => instancias / ttlSeg;

for (const nos of [3, 12]) {
  console.log(`${nos} nós: mais cheio ${noMaisCheio(nos)} req/s`);
}
console.log("cache local 1 s, 50 pods:");
console.log(`  Redis vê ${redisVe(50, 1)} req/s`);
```

```output
3 nós: mais cheio 200000 req/s
12 nós: mais cheio 200000 req/s
cache local 1 s, 50 pods:
  Redis vê 50 req/s
```

```notes
14 = "O preço: um link desativado segue redirecionando até o TTL vencer."
```

```ruby name=chave_quente.rb
require "zlib"

RPS = 200_000 # um link viral

# a chave mora em um nó só: os outros ficam livres
def no_mais_cheio(nos)
  carga = Array.new(nos, 0)
  carga[Zlib.crc32("aZ3k9Qx") % nos] = RPS
  carga.max
end

# cada instância busca no Redis 1 vez por TTL
def redis_ve(instancias, ttl_seg) = instancias / ttl_seg

[3, 12].each do |nos|
  puts "#{nos} nós: mais cheio #{no_mais_cheio(nos)} req/s"
end
puts "cache local 1 s, 50 pods:"
puts "  Redis vê #{redis_ve(50, 1)} req/s"
```

```output
3 nós: mais cheio 200000 req/s
12 nós: mais cheio 200000 req/s
cache local 1 s, 50 pods:
  Redis vê 50 req/s
```

```notes
19 = "O preço: um link desativado segue redirecionando até o TTL vencer."
```

```csharp name=chave_quente.cs
using System.Buffers.Binary;
using System.Security.Cryptography;
using System.Text;

const long Rps = 200_000; // um link viral

// a chave mora em um nó só: os outros ficam livres
long NoMaisCheio(int nos)
{
    var hash = SHA256.HashData(Encoding.UTF8.GetBytes("aZ3k9Qx"));
    var dono = BinaryPrimitives.ReadUInt32BigEndian(hash) % nos;
    var carga = new long[nos];
    carga[dono] = Rps;
    return carga.Max();
}

// cada instância busca no Redis 1 vez por TTL
long RedisVe(int instancias, int ttlSeg) => instancias / ttlSeg;

foreach (var nos in new[] { 3, 12 })
    Console.WriteLine($"{nos} nós: mais cheio {NoMaisCheio(nos)} req/s");
Console.WriteLine("cache local 1 s, 50 pods:");
Console.WriteLine($"  Redis vê {RedisVe(50, 1)} req/s");
```

```output
3 nós: mais cheio 200000 req/s
12 nós: mais cheio 200000 req/s
cache local 1 s, 50 pods:
  Redis vê 50 req/s
```

```notes
18 = "O preço: um link desativado segue redirecionando até o TTL vencer."
```

```php name=chave_quente.php
<?php

declare(strict_types=1);

const RPS = 200_000; // um link viral

// a chave mora em um nó só: os outros ficam livres
function noMaisCheio(int $nos): int
{
    $carga = array_fill(0, $nos, 0);
    $dono = crc32('aZ3k9Qx') % $nos;
    $carga[$dono] = RPS;
    return max($carga);
}

// cada instância busca no Redis 1 vez por TTL
function redisVe(int $instancias, int $ttlSeg): int
{
    return intdiv($instancias, $ttlSeg);
}

foreach ([3, 12] as $nos) {
    echo "$nos nós: mais cheio ", noMaisCheio($nos), " req/s\n";
}
echo "cache local 1 s, 50 pods:\n";
echo '  Redis vê ', redisVe(50, 1), " req/s\n";
```

```output
3 nós: mais cheio 200000 req/s
12 nós: mais cheio 200000 req/s
cache local 1 s, 50 pods:
  Redis vê 50 req/s
```

```notes
19 = "O preço: um link desativado segue redirecionando até o TTL vencer."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Mais fundo: o que o entrevistador cava

- O alias é o mesmo código na mesma chave primária: entra com escrita condicional, e o conflito vira 409.
- Contador e alias têm espaços de chave separados por construção, e a criação de alias vai a uma região dona.
- Cliques contam pela hora do evento, e a partição quente se resolve pré-agregando ou com sal na chave.

## armadilha-alias.java

{{quiz:c4-trap-1}}

## incidente-alias.log

{{quiz:c4-incident-1}}

## fundo.md

```md
# Mais fundo
- Duas regiões ativas e "a última escrita vence": o alias vai para um dos dois, em silêncio.
- Cliques contam pela hora do evento, com tolerância a atraso (`TimeWindows.ofSizeAndGrace`).
- Link viral: uma partição só. Mais partições não ajudam: pré-agregue por segundo ou ponha sal na chave.
- Varredura: proporção de 404 por IP e por **ASN** (Autonomous System Number, Número de Sistema Autônomo). A defesa de fundo é o código imprevisível.
```

```notes
3 = "Visitantes únicos usam HyperLogLog, já visto em Algoritmos."
```

```python name=fundo.md
# Mais fundo
- Duas regiões ativas e "a última escrita vence": o alias vai para um dos dois, em silêncio.
- Cliques contam pela hora do evento, com tolerância a atraso (janela com período de carência).
- Link viral: uma partição só. Mais partições não ajudam: pré-agregue por segundo ou ponha sal na chave.
- Varredura: proporção de 404 por IP e por **ASN** (Autonomous System Number, Número de Sistema Autônomo). A defesa de fundo é o código imprevisível.
```

```notes
3 = "Visitantes únicos usam HyperLogLog, já visto em Algoritmos."
```

```go name=fundo.md
# Mais fundo
- Duas regiões ativas e "a última escrita vence": o alias vai para um dos dois, em silêncio.
- Cliques contam pela hora do evento, com tolerância a atraso (janela com período de carência).
- Link viral: uma partição só. Mais partições não ajudam: pré-agregue por segundo ou ponha sal na chave.
- Varredura: proporção de 404 por IP e por **ASN** (Autonomous System Number, Número de Sistema Autônomo). A defesa de fundo é o código imprevisível.
```

```notes
3 = "Visitantes únicos usam HyperLogLog, já visto em Algoritmos."
```

```typescript name=fundo.md
# Mais fundo
- Duas regiões ativas e "a última escrita vence": o alias vai para um dos dois, em silêncio.
- Cliques contam pela hora do evento, com tolerância a atraso (janela com período de carência).
- Link viral: uma partição só. Mais partições não ajudam: pré-agregue por segundo ou ponha sal na chave.
- Varredura: proporção de 404 por IP e por **ASN** (Autonomous System Number, Número de Sistema Autônomo). A defesa de fundo é o código imprevisível.
```

```notes
3 = "Visitantes únicos usam HyperLogLog, já visto em Algoritmos."
```

```ruby name=fundo.md
# Mais fundo
- Duas regiões ativas e "a última escrita vence": o alias vai para um dos dois, em silêncio.
- Cliques contam pela hora do evento, com tolerância a atraso (janela com período de carência).
- Link viral: uma partição só. Mais partições não ajudam: pré-agregue por segundo ou ponha sal na chave.
- Varredura: proporção de 404 por IP e por **ASN** (Autonomous System Number, Número de Sistema Autônomo). A defesa de fundo é o código imprevisível.
```

```notes
3 = "Visitantes únicos usam HyperLogLog, já visto em Algoritmos."
```

```csharp name=fundo.md
# Mais fundo
- Duas regiões ativas e "a última escrita vence": o alias vai para um dos dois, em silêncio.
- Cliques contam pela hora do evento, com tolerância a atraso (janela com período de carência).
- Link viral: uma partição só. Mais partições não ajudam: pré-agregue por segundo ou ponha sal na chave.
- Varredura: proporção de 404 por IP e por **ASN** (Autonomous System Number, Número de Sistema Autônomo). A defesa de fundo é o código imprevisível.
```

```notes
3 = "Visitantes únicos usam HyperLogLog, já visto em Algoritmos."
```

```php name=fundo.md
# Mais fundo
- Duas regiões ativas e "a última escrita vence": o alias vai para um dos dois, em silêncio.
- Cliques contam pela hora do evento, com tolerância a atraso (janela com período de carência).
- Link viral: uma partição só. Mais partições não ajudam: pré-agregue por segundo ou ponha sal na chave.
- Varredura: proporção de 404 por IP e por **ASN** (Autonomous System Number, Número de Sistema Autônomo). A defesa de fundo é o código imprevisível.
```
```notes
3 = "Visitantes únicos usam HyperLogLog, já visto em Algoritmos."
```

```panel
kind = "list"
title = "Kafka fora por 10 min"
items = [
  "O redirecionamento nem percebe.",
  "A janela do período sai marcada como incompleta, não como uma queda silenciosa.",
]
```
