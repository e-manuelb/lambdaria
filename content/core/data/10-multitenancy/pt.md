+++
title = "Multitenancy"
npc = "Hospedeira Zulmira Chaves"
hello = [
  "Uma casa, muitos hóspedes, e nenhuma chave abre o quarto do outro.",
  "Me diga o que eles dividem e eu digo o que pode dar errado.",
]
after = "Todo caminho leva o nome do hóspede. O que esquece é o que vaza."

[techniques.match-isolation-to-tenant]
name = "Isolamento sob medida"
desc = "Escolha tabelas compartilhadas, schema ou banco pelo que cada cliente precisa e pelo custo de operar."

[techniques.carry-the-tenant]
name = "Levar o tenant a todo lugar"
desc = "Tire-o da identidade verificada e ponha-o em toda consulta, chave de cache, mensagem e policy."

[techniques.cap-each-tenant]
name = "Limite por tenant"
desc = "Limite taxa e concorrência por tenant, atenda filas em rodízio e meça cada um."

[techniques.map-tenant-to-shard]
name = "Diretório de tenants"
desc = "Mantenha um diretório, para alocar ou mudar um cliente grande sem mexer nos outros."
+++

# Onde mora um tenant

- Um **tenant** é um cliente de um sistema que atende vários: uma escola, uma loja, uma empresa.
- Os dados deles podem dividir tabelas, ter um schema cada um ou um banco cada um.
- Mais isolamento custa mais por tenant; um mesmo produto pode misturar os três.

## ideia.md

```md
# Dividir ou separar
- **Tabelas compartilhadas**: toda linha leva um `tenant_id`. É o mais barato por tenant, e toda consulta precisa filtrar por ele.
- **Schema por tenant**: as mesmas tabelas repetidas num banco. Uma mudança nas tabelas roda uma vez por schema.
- **Banco por tenant**: a parede mais forte e um backup próprio. Cada banco traz conexões, monitoramento e custo seus.
- Enquanto uma mudança roda tenant por tenant, eles ficam em versões diferentes das tabelas, e a mesma aplicação atende todos.
- Uma mistura comum: clientes pequenos dividem; um grande ou regulado ganha um banco só dele.
```

```panel
kind = "table"
title = "Três arranjos"
header = ["Arranjo", "Ganha", "Paga"]
rows = [
  ["Tabelas compartilhadas", "muitos tenants, custo baixo", "um filtro esquecido vaza dados"],
  ["Schema para cada", "tabelas separadas", "migrations crescem com os tenants"],
  ["Banco para cada", "parede forte, restore próprio", "custo e operação por tenant"],
]
```

## Atualizacao.java

```java
import java.util.*;

public class Atualizacao {
    public static void main(String[] args) {
        var esquemas = new LinkedHashMap<String, Integer>();
        for (var tenant : List.of("acme", "birch", "cobalt", "dune"))
            esquemas.put(tenant, 7);
        for (var tenant : esquemas.keySet()) {
            if (tenant.equals("cobalt")) {
                System.out.println("V8 falhou em " + tenant);
                break;
            }
            esquemas.put(tenant, 8);
        }
        System.out.println(esquemas);
    }
}
```

```output
V8 falhou em cobalt
{acme=8, birch=8, cobalt=7, dune=7}
```

```notes
7 = "Um schema por tenant, todos na versão 7."
11 = "Uma falha no meio deixa duas versões no ar."
```

```kotlin name=atualizacao.kt
fun main() {
    val esquemas = linkedMapOf<String, Int>()
    for (tenant in listOf("acme", "birch", "cobalt", "dune"))
        esquemas[tenant] = 7
    for (tenant in esquemas.keys) {
        if (tenant == "cobalt") {
            println("V8 falhou em $tenant")
            break
        }
        esquemas[tenant] = 8
    }
    println(esquemas)
}
```

```output
V8 falhou em cobalt
{acme=8, birch=8, cobalt=7, dune=7}
```

```notes
4 = "Um schema por tenant, todos na versão 7."
8 = "Uma falha no meio deixa duas versões no ar."
```

```python name=atualizacao.py
esquemas: dict[str, int] = {}
for tenant in ["acme", "birch", "cobalt", "dune"]:
    esquemas[tenant] = 7
for tenant in esquemas:
    if tenant == "cobalt":
        print(f"V8 falhou em {tenant}")
        break
    esquemas[tenant] = 8
print(esquemas)
```

```output
V8 falhou em cobalt
{'acme': 8, 'birch': 8, 'cobalt': 7, 'dune': 7}
```

```notes
3 = "Um schema por tenant, todos na versão 7."
7 = "Uma falha no meio deixa duas versões no ar."
```

```typescript name=atualizacao.ts
const esquemas = new Map<string, number>();
for (const tenant of ["acme", "birch", "cobalt", "dune"])
  esquemas.set(tenant, 7);
for (const tenant of esquemas.keys()) {
  if (tenant === "cobalt") {
    console.log(`V8 falhou em ${tenant}`);
    break;
  }
  esquemas.set(tenant, 8);
}
console.log(esquemas);
```

```output
V8 falhou em cobalt
Map(4) { 'acme' => 8, 'birch' => 8, 'cobalt' => 7, 'dune' => 7 }
```

```notes
3 = "Um schema por tenant, todos na versão 7."
7 = "Uma falha no meio deixa duas versões no ar."
```

```go name=atualizacao.go
package main

import "fmt"

func main() {
	tenants := []string{"acme", "birch", "cobalt", "dune"}
	esquemas := map[string]int{}
	for _, tenant := range tenants {
		esquemas[tenant] = 7
	}
	for _, tenant := range tenants {
		if tenant == "cobalt" {
			fmt.Println("V8 falhou em", tenant)
			break
		}
		esquemas[tenant] = 8
	}
	fmt.Println(esquemas)
}
```

```output
V8 falhou em cobalt
map[acme:8 birch:8 cobalt:7 dune:7]
```

```notes
9 = "Um schema por tenant, todos na versão 7."
14 = "Uma falha no meio deixa duas versões em uso."
```

```ruby name=atualizacao.rb
esquemas = %w[acme birch cobalt dune].to_h { [it, 7] }

esquemas.each_key do |tenant|
  if tenant == "cobalt"
    puts "V8 falhou em #{tenant}"
    break
  end
  esquemas[tenant] = 8
end

puts esquemas
```

```output
V8 falhou em cobalt
{"acme" => 8, "birch" => 8, "cobalt" => 7, "dune" => 7}
```

```notes
1 = "Um schema por tenant, todos na versão 7."
6 = "Uma falha no meio deixa duas versões no ar."
```

## incidente-cupom.log

{{quiz:c1-incident-1}}

# Leve o tenant a todo lugar

- O tenant vem da identidade autenticada, nunca de um campo do cliente.
- Consultas, caches, arquivos e mensagens precisam dele.
- O PostgreSQL pode impor o filtro sozinho com **row-level security**.

## ideia.md

```md
# Um lugar esquecido é um vazamento
- Leia o tenant do token verificado. Um id na URL é só um pedido, a conferir.
- O banco não é a única cópia: cache, índice de busca, arquivo e fila também precisam dele.
- **Row-level security** (RLS): o banco soma a policy a toda consulta da tabela.
- A policy lê uma configuração. Defina-a **por transação**, pois uma conexão do pool atende vários tenants.
- O dono pula a policy sem `FORCE`; superusuários e `BYPASSRLS` sempre pulam.
- Uma policy é de uma tabela; cópias das linhas têm regras próprias.
```

## CacheDeFaturas.java

```java
import java.util.*;

public class CacheDeFaturas {
    record Chave(String tenant, int numero) {}

    public static void main(String[] args) {
        var porNumero = new HashMap<Integer, String>();
        var porTenant = new HashMap<Chave, String>();
        for (var tenant : List.of("acme", "birch")) {
            String fatura = "fatura 1 de " + tenant;
            porNumero.putIfAbsent(1, fatura);
            porTenant.putIfAbsent(new Chave(tenant, 1), fatura);
        }
        System.out.println("birch, pelo número: " + porNumero.get(1));
        System.out.println("birch, pelo tenant: "
            + porTenant.get(new Chave("birch", 1)));
    }
}
```

```output
birch, pelo número: fatura 1 de acme
birch, pelo tenant: fatura 1 de birch
```

```notes
11 = "Todo tenant tem uma fatura número 1."
12 = "O tenant faz parte da chave."
```

```kotlin name=cache_de_faturas.kt
data class Chave(val tenant: String, val numero: Int)

fun main() {
    val porNumero = hashMapOf<Int, String>()
    val porTenant = hashMapOf<Chave, String>()
    for (tenant in listOf("acme", "birch")) {
        val fatura = "fatura 1 de $tenant"
        porNumero.putIfAbsent(1, fatura)
        porTenant.putIfAbsent(Chave(tenant, 1), fatura)
    }
    println("birch, pelo número: ${porNumero[1]}")
    println("birch, pelo tenant: ${porTenant[Chave("birch", 1)]}")
}
```

```output
birch, pelo número: fatura 1 de acme
birch, pelo tenant: fatura 1 de birch
```

```notes
8 = "Todo tenant tem uma fatura número 1."
9 = "O tenant faz parte da chave."
```

```python name=cache_de_faturas.py
por_numero: dict[int, str] = {}
por_tenant: dict[tuple[str, int], str] = {}
for tenant in ["acme", "birch"]:
    fatura = f"fatura 1 de {tenant}"
    por_numero.setdefault(1, fatura)
    por_tenant.setdefault((tenant, 1), fatura)
print("birch, pelo número:", por_numero[1])
print("birch, pelo tenant:", por_tenant["birch", 1])
```

```output
birch, pelo número: fatura 1 de acme
birch, pelo tenant: fatura 1 de birch
```

```notes
5 = "Todo tenant tem uma fatura número 1."
6 = "O tenant faz parte da chave."
```

```typescript name=cache-de-faturas.ts
const porNumero = new Map<number, string>();
const porTenant = new Map<string, string>();
const chaveDe = (tenant: string, numero: number) => `${tenant}:${numero}`;

function guardarSeFalta<K>(cache: Map<K, string>, chave: K, valor: string) {
  if (!cache.has(chave)) cache.set(chave, valor);
}

for (const tenant of ["acme", "birch"]) {
  const fatura = `fatura 1 de ${tenant}`;
  guardarSeFalta(porNumero, 1, fatura);
  guardarSeFalta(porTenant, chaveDe(tenant, 1), fatura);
}
console.log(`birch, pelo número: ${porNumero.get(1)}`);
console.log(`birch, pelo tenant: ${porTenant.get(chaveDe("birch", 1))}`);
```

```output
birch, pelo número: fatura 1 de acme
birch, pelo tenant: fatura 1 de birch
```

```notes
11 = "Todo tenant tem uma fatura número 1."
12 = "O tenant faz parte da chave."
```

```go name=cache_de_faturas.go
package main

import "fmt"

type chave struct {
	tenant string
	numero int
}

func main() {
	porNumero := map[int]string{}
	porTenant := map[chave]string{}
	for _, tenant := range []string{"acme", "birch"} {
		fatura := "fatura 1 de " + tenant
		if _, achou := porNumero[1]; !achou {
			porNumero[1] = fatura
		}
		porTenant[chave{tenant, 1}] = fatura
	}
	fmt.Println("birch, pelo número:", porNumero[1])
	fmt.Println("birch, pelo tenant:", porTenant[chave{"birch", 1}])
}
```

```output
birch, pelo número: fatura 1 de acme
birch, pelo tenant: fatura 1 de birch
```

```notes
16 = "Todo tenant tem uma fatura número 1."
18 = "O tenant faz parte da chave."
```

```ruby name=cache_de_faturas.rb
Chave = Data.define(:tenant, :numero)

por_numero = {}
por_tenant = {}
%w[acme birch].each do |tenant|
  fatura = "fatura 1 de #{tenant}"
  por_numero[1] ||= fatura
  por_tenant[Chave.new(tenant, 1)] ||= fatura
end

puts "birch, pelo número: #{por_numero[1]}"
puts "birch, pelo tenant: #{por_tenant[Chave.new("birch", 1)]}"
```

```output
birch, pelo número: fatura 1 de acme
birch, pelo tenant: fatura 1 de birch
```

```notes
7 = "Todo tenant tem uma fatura número 1."
8 = "O tenant faz parte da chave."
```

## politica.sql

```sql
ALTER TABLE faturas ENABLE ROW LEVEL SECURITY;

CREATE POLICY um_tenant ON faturas
  USING (tenant_id = current_setting('app.tenant'));

-- no começo de toda transação
BEGIN;
SELECT set_config('app.tenant', 'birch', true);
SELECT numero, total FROM faturas;  -- só birch
COMMIT;
```

```notes
4 = "Linhas de outros tenants não existem para esta consulta."
8 = "O terceiro argumento faz valer só até o COMMIT."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-exportacao.log

{{quiz:c2-incident-1}}

# O vizinho barulhento

- Tenants que dividem máquinas dividem CPU, conexões e filas.
- Limite cada um: requisições por segundo, trabalho simultâneo, armazenamento.
- Observe latência e consumo por tenant, não só o total.

## ideia.md

```md
# Um cliente, problema de todos
- Um **vizinho barulhento** é um tenant cuja carga deixa os outros lentos.
- Um **rate limit** limita com que frequência as requisições chegam. Um **limite de concorrência** limita quantas rodam ao mesmo tempo: o bulkhead visto em Resiliência, um por tenant.
- Com uma fila só, a rajada de um tenant passa na frente de todos. **Uma fila por tenant**, atendida em rodízio, conserta a ordem (o Agendador de tarefas, em Design de Sistemas, faz isso).
- Recuse o excesso com uma resposta clara (429), só para o tenant que o causou.
- Sem medir por tenant, o total parece bem enquanto um cliente sofre.
```

## Rodizio.java

```java
import java.util.*;

public class Rodizio {
    public static void main(String[] args) {
        var chegada = new ArrayList<>(Collections.nCopies(100, "acme"));
        chegada.add("birch");
        var filas = new LinkedHashMap<String, Deque<String>>();
        for (var tenant : chegada)
            filas.computeIfAbsent(tenant, t -> new ArrayDeque<>())
                .add(tenant);
        var atendidos = new ArrayList<String>();
        while (atendidos.size() < chegada.size())
            for (var fila : filas.values())
                if (!fila.isEmpty()) atendidos.add(fila.poll());
        System.out.println("fila única: birch é o trabalho "
            + (chegada.indexOf("birch") + 1));
        System.out.println("em rodízio: birch é o trabalho "
            + (atendidos.indexOf("birch") + 1));
    }
}
```

```output
fila única: birch é o trabalho 101
em rodízio: birch é o trabalho 2
```

```notes
6 = "Um trabalho da birch chega atrás de 100 da acme."
14 = "Um trabalho de cada tenant, na sua vez."
```

```kotlin name=rodizio.kt
fun main() {
    val chegada = MutableList(100) { "acme" }
    chegada.add("birch")
    val filas = linkedMapOf<String, ArrayDeque<String>>()
    for (tenant in chegada)
        filas.getOrPut(tenant) { ArrayDeque() }.add(tenant)
    val atendidos = mutableListOf<String>()
    while (atendidos.size < chegada.size)
        for (fila in filas.values)
            fila.removeFirstOrNull()?.let { atendidos.add(it) }
    println("fila única: birch é o trabalho ${chegada.indexOf("birch") + 1}")
    println("em rodízio: birch é o trabalho ${atendidos.indexOf("birch") + 1}")
}
```

```output
fila única: birch é o trabalho 101
em rodízio: birch é o trabalho 2
```

```notes
3 = "Um trabalho da birch chega atrás de 100 da acme."
10 = "Um trabalho de cada tenant, na sua vez."
```

```python name=rodizio.py
from collections import deque

chegada = ["acme"] * 100 + ["birch"]
filas: dict[str, deque[str]] = {}
for tenant in chegada:
    filas.setdefault(tenant, deque()).append(tenant)
atendidos: list[str] = []
while len(atendidos) < len(chegada):
    for fila in filas.values():
        if fila:
            atendidos.append(fila.popleft())
print("fila única: birch é o trabalho", chegada.index("birch") + 1)
print("em rodízio: birch é o trabalho", atendidos.index("birch") + 1)
```

```output
fila única: birch é o trabalho 101
em rodízio: birch é o trabalho 2
```

```notes
3 = "Um trabalho da birch chega atrás de 100 da acme."
9 = "Um trabalho de cada tenant, na sua vez."
```

```typescript name=rodizio.ts
const chegada: string[] = new Array(100).fill("acme");
chegada.push("birch");
const filas = new Map<string, string[]>();
for (const tenant of chegada) {
  const fila = filas.get(tenant) ?? [];
  filas.set(tenant, fila);
  fila.push(tenant);
}
const atendidos: string[] = [];
while (atendidos.length < chegada.length)
  for (const fila of filas.values())
    if (fila.length > 0) atendidos.push(fila.shift()!);
console.log(`fila única: birch é o trabalho ${chegada.indexOf("birch") + 1}`);
console.log(`em rodízio: birch é o trabalho ${atendidos.indexOf("birch") + 1}`);
```

```output
fila única: birch é o trabalho 101
em rodízio: birch é o trabalho 2
```

```notes
2 = "Um trabalho da birch chega atrás de 100 da acme."
12 = "Um trabalho de cada tenant, na sua vez."
```

```go name=rodizio.go
package main

import (
	"fmt"
	"slices"
)

func main() {
	chegada := append(slices.Repeat([]string{"acme"}, 100), "birch")
	filas := map[string][]string{}
	var ordem []string // percorrer um map não tem ordem fixa
	for _, tenant := range chegada {
		if _, achou := filas[tenant]; !achou {
			ordem = append(ordem, tenant)
		}
		filas[tenant] = append(filas[tenant], tenant)
	}
	var atendidos []string
	for len(atendidos) < len(chegada) {
		for _, tenant := range ordem {
			if fila := filas[tenant]; len(fila) > 0 {
				atendidos = append(atendidos, fila[0])
				filas[tenant] = fila[1:]
			}
		}
	}
	fmt.Println("fila única: birch é o trabalho", slices.Index(chegada, "birch")+1)
	fmt.Println("em rodízio: birch é o trabalho", slices.Index(atendidos, "birch")+1)
}
```

```output
fila única: birch é o trabalho 101
em rodízio: birch é o trabalho 2
```

```notes
9 = "Um trabalho da birch chega atrás de 100 da acme."
20 = "Um trabalho de cada tenant, por vez."
```

```ruby name=rodizio.rb
chegada = Array.new(100, "acme") << "birch"
filas = chegada.group_by(&:itself)

atendidos = []
while atendidos.size < chegada.size
  filas.each_value do |fila|
    atendidos << fila.shift unless fila.empty?
  end
end

puts "fila única: birch é o trabalho #{chegada.index("birch") + 1}"
puts "em rodízio: birch é o trabalho #{atendidos.index("birch") + 1}"
```

```output
fila única: birch é o trabalho 101
em rodízio: birch é o trabalho 2
```

```notes
1 = "Um trabalho da birch chega atrás de 100 da acme."
7 = "Um trabalho de cada tenant, na sua vez."
```

## incidente-fila.log

{{quiz:c3-incident-1}}

# Tenants divididos em shards

- O tenant costuma ser uma boa shard key.
- Um **diretório** deixa um tenant mudar sozinho.

## ideia.md

```md
# Quem vai para onde
- Sharding está em Replicação, sharding e CAP. Aqui a chave é o tenant.
- **Hash do id**: nada a guardar, mas você não escolhe o lugar.
- **Diretório**: tabela de tenant para shard; você escolhe quem vai onde.
- Mudança: copiar, pausar escritas, aplicar, apontar, liberar.
- A carga de um shard é o tráfego somado, não o número de tenants.
- Um tenant maior que um shard é um caso à parte.
```

## Alocacao.java

```java
import java.util.*;

public class Alocacao {
    static final Map<String, Integer> trafego =
        Map.of("baleia", 900, "acme", 40, "birch", 30, "cobalt", 30);

    static void mostrar(Map<String, Integer> diretorio) {
        var shards = new TreeMap<Integer, Integer>();
        trafego.forEach((tenant, rps) ->
            shards.merge(diretorio.get(tenant), rps, Integer::sum));
        System.out.println("requisições/s por shard: " + shards);
    }

    public static void main(String[] args) {
        var diretorio = new HashMap<>(
            Map.of("baleia", 1, "acme", 1, "birch", 2, "cobalt", 2));
        mostrar(diretorio);
        diretorio.put("acme", 2);
        mostrar(diretorio);
    }
}
```

```output
requisições/s por shard: {1=940, 2=60}
requisições/s por shard: {1=900, 2=100}
```

```notes
18 = "Os dados são copiados antes; esta linha só muda o endereço."
```

```kotlin name=alocacao.kt
val trafego = mapOf("baleia" to 900, "acme" to 40, "birch" to 30, "cobalt" to 30)

fun mostrar(diretorio: Map<String, Int>) {
    val shards = sortedMapOf<Int, Int>()
    for ((tenant, rps) in trafego)
        shards.merge(diretorio.getValue(tenant), rps, Int::plus)
    println("requisições/s por shard: $shards")
}

fun main() {
    val diretorio = mutableMapOf("baleia" to 1, "acme" to 1, "birch" to 2, "cobalt" to 2)
    mostrar(diretorio)
    diretorio["acme"] = 2
    mostrar(diretorio)
}
```

```output
requisições/s por shard: {1=940, 2=60}
requisições/s por shard: {1=900, 2=100}
```

```notes
13 = "Os dados são copiados antes; esta linha só muda o endereço."
```

```python name=alocacao.py
trafego = {"baleia": 900, "acme": 40, "birch": 30, "cobalt": 30}


def mostrar(diretorio: dict[str, int]) -> None:
    shards: dict[int, int] = {}
    for tenant, rps in trafego.items():
        shard = diretorio[tenant]
        shards[shard] = shards.get(shard, 0) + rps
    print("requisições/s por shard:", dict(sorted(shards.items())))


diretorio = {"baleia": 1, "acme": 1, "birch": 2, "cobalt": 2}
mostrar(diretorio)
diretorio["acme"] = 2
mostrar(diretorio)
```

```output
requisições/s por shard: {1: 940, 2: 60}
requisições/s por shard: {1: 900, 2: 100}
```

```notes
14 = "Os dados são copiados antes; esta linha só muda o endereço."
```

```typescript name=alocacao.ts
const trafego = new Map([
  ["baleia", 900], ["acme", 40], ["birch", 30], ["cobalt", 30],
]);

function mostrar(diretorio: Map<string, number>) {
  const shards = new Map<number, number>();
  for (const [tenant, rps] of trafego) {
    const shard = diretorio.get(tenant)!;
    shards.set(shard, (shards.get(shard) ?? 0) + rps);
  }
  console.log("requisições/s por shard:", shards);
}

const diretorio = new Map([
  ["baleia", 1], ["acme", 1], ["birch", 2], ["cobalt", 2],
]);
mostrar(diretorio);
diretorio.set("acme", 2);
mostrar(diretorio);
```

```output
requisições/s por shard: Map(2) { 1 => 940, 2 => 60 }
requisições/s por shard: Map(2) { 1 => 900, 2 => 100 }
```

```notes
18 = "Os dados são copiados antes; esta linha só muda o endereço."
```

```go name=alocacao.go
package main

import "fmt"

var trafego = map[string]int{"baleia": 900, "acme": 40, "birch": 30, "cobalt": 30}

func mostrar(diretorio map[string]int) {
	shards := map[int]int{}
	for tenant, rps := range trafego {
		shards[diretorio[tenant]] += rps
	}
	fmt.Println("requisições/s por shard:", shards)
}

func main() {
	diretorio := map[string]int{"baleia": 1, "acme": 1, "birch": 2, "cobalt": 2}
	mostrar(diretorio)
	diretorio["acme"] = 2
	mostrar(diretorio)
}
```

```output
requisições/s por shard: map[1:940 2:60]
requisições/s por shard: map[1:900 2:100]
```

```notes
18 = "Os dados são copiados antes; esta linha só troca o endereço."
```

```ruby name=alocacao.rb
TRAFEGO = { "baleia" => 900, "acme" => 40, "birch" => 30, "cobalt" => 30 }.freeze

def mostrar(diretorio)
  shards = Hash.new(0)
  TRAFEGO.each { |tenant, rps| shards[diretorio.fetch(tenant)] += rps }
  puts "requisições/s por shard: #{shards.sort.to_h}"
end

diretorio = { "baleia" => 1, "acme" => 1, "birch" => 2, "cobalt" => 2 }
mostrar(diretorio)
diretorio["acme"] = 2
mostrar(diretorio)
```

```output
requisições/s por shard: {1 => 940, 2 => 60}
requisições/s por shard: {1 => 900, 2 => 100}
```

```notes
11 = "Os dados são copiados antes; esta linha só muda o endereço."
```

```panel
kind = "flow"
title = "Mudar um tenant"
steps = [
  "copiar as linhas",
  "pausar as escritas dele",
  "aplicar as mudanças",
  "apontar o diretório",
  "liberar as escritas",
]
```

## incidente-fatura.log

{{quiz:c4-incident-1}}
