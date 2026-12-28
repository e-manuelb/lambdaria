+++
title = "SOAP, gRPC e GraphQL"
npc = "Embaixador Fulgêncio"
hello = [
  "Saudações. Falo três línguas de corte, e cada reino exige a sua.",
  "Ao banco, carta em XML com selo. Aos vizinhos, código curto. Ao povo, pergunta livre.",
]
after = "Diplomacia é saber qual língua cada reino fala, e o que ela custa."

[techniques.field-number-contract]
name = "Número de campo é o contrato"
desc = "No .proto, nunca mude nem reaproveite o número de um campo; ao remover, marque-o como reserved."

[techniques.always-deadline]
name = "Deadline em toda chamada"
desc = "Chamada gRPC sem deadline espera para sempre e prende os recursos de quem chamou (em Java, withDeadlineAfter)."

[techniques.query-cost-limit]
name = "Limite de profundidade e custo"
desc = "GraphQL público analisa a consulta antes de executar e recusa a que é funda ou cara demais."
+++

# Quem desenha a resposta

- REST devolve recursos fixos: campos à toa e outra rodada pelos ligados.
- SOAP e gRPC: operação sob medida. GraphQL: o cliente pergunta.
- REST público, gRPC entre serviços, GraphQL como BFF, SOAP só se o parceiro exige.

## ideia.md

```md
# Quem desenha a resposta
- Tela "detalhe do pedido": **REST** (Representational State Transfer, Transferência de Estado Representacional) devolve cada recurso inteiro, com campos à toa (**over-fetching**).
- O pedido traz só ids: mais uma rodada (**under-fetching**), e cada uma custa um RTT (Round-Trip Time, Tempo de Ida e Volta).
- **RPC** (Remote Procedure Call, Chamada de Procedimento Remoto): uma operação devolve tudo de uma vez.
- **SOAP** (Simple Object Access Protocol, Protocolo Simples de Acesso a Objetos) faz RPC em XML (Extensible Markup Language, Linguagem de Marcação Extensível). O contrato é o WSDL (Web Services Description Language, Linguagem de Descrição de Serviços Web).
- **gRPC** (gRPC Remote Procedure Calls, Chamadas de Procedimento Remoto gRPC) faz RPC em binário. O contrato é um arquivo `.proto`.
- **GraphQL**: o cliente escolhe os campos; resposta em JSON (JavaScript Object Notation, Notação de Objetos JavaScript).
Tudo sobre HTTP (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto). Muda quem desenha a resposta da API (Application Programming Interface, Interface de Programação de Aplicações).
```

```notes
5 = "Vive onde contrato formal pesa mais: bancos, seguradoras, governo. É legado que se integra, não escolha para começar do zero."
6 = "Brilha entre serviços: mensagem pequena, contrato gerado nos dois lados, streaming. O navegador precisa de proxy; binário é ruim de depurar."
7 = "No laboratório da página, desmarcar campos encolhe o GraphQL, não o REST."
```

```panel
kind = "bars"
title = "Bytes da mesma tela"
caption = "Saída do programa da página. O cap. 2 mostra por que o gRPC cabe em 53."
unit = "bytes"
items = [
  { label = "REST (4 requisições, 2 rodadas)", value = 506.0, color = "num" },
  { label = "GraphQL", value = 198.0, color = "fn" },
  { label = "SOAP", value = 568.0, color = "erro" },
  { label = "gRPC", value = 53.0, color = "ok" },
]
```

## Rodadas.java

```java
public class Rodadas {
    static final int CELULAR = 100; // ms
    static final int INTERNO = 1; // datacenter

    // cada rodada espera um RTT inteiro
    static int esperas(int rodadas, int rtt) {
        return rodadas * rtt;
    }

    public static void main(String[] args) {
        // GET /pedidos/1001, depois cliente
        // e produtos em paralelo
        int rest = esperas(2, CELULAR);

        // 1 POST /graphql; lá dentro, pedido,
        // itens e produtos, um depois do outro
        int bff = esperas(1, CELULAR)
            + esperas(3, INTERNO);

        System.out.println("REST pelo celular: "
            + rest + " ms");
        System.out.println("GraphQL/BFF: "
            + bff + " ms");
    }
}
```

```output
REST pelo celular: 200 ms
GraphQL/BFF: 103 ms
```

```notes
2 = "Valor ilustrativo, o mesmo da página. É a conta do porto: latência = RTT × esperas."
13 = "A 2ª rodada espera a 1ª: os ids do cliente e dos produtos vêm nela."
17 = "O **BFF** (Backend for Frontend, Backend para o Front-end) não elimina as buscas: leva-as para perto dos dados."
```

```python name=rodadas.py
CELULAR = 100  # ms
INTERNO = 1  # datacenter


# cada rodada espera um RTT inteiro
def esperas(rodadas: int, rtt: int) -> int:
    return rodadas * rtt


# GET /pedidos/1001, depois cliente
# e produtos em paralelo
rest = esperas(2, CELULAR)

# 1 POST /graphql; lá dentro, pedido,
# itens e produtos, um depois do outro
bff = esperas(1, CELULAR) + esperas(3, INTERNO)

print("REST pelo celular:", rest, "ms")
print("GraphQL/BFF:", bff, "ms")
```

```output
REST pelo celular: 200 ms
GraphQL/BFF: 103 ms
```

```notes
1 = "Valor ilustrativo, o mesmo da página. É a conta do porto: latência = RTT × esperas."
12 = "A 2ª rodada espera a 1ª: os ids do cliente e dos produtos vêm nela."
16 = "O **BFF** (Backend for Frontend, Backend para o Front-end) não elimina as buscas: leva-as para perto dos dados."
```

```go name=rodadas.go
package main

import "fmt"

const celular = 100 // ms
const interno = 1   // datacenter

// cada rodada espera um RTT inteiro
func esperas(rodadas, rtt int) int {
	return rodadas * rtt
}

func main() {
	// GET /pedidos/1001, depois cliente
	// e produtos em paralelo
	rest := esperas(2, celular)

	// 1 POST /graphql; lá dentro, pedido,
	// itens e produtos, um depois do outro
	bff := esperas(1, celular) +
		esperas(3, interno)

	fmt.Println("REST pelo celular:", rest, "ms")
	fmt.Println("GraphQL/BFF:", bff, "ms")
}
```

```output
REST pelo celular: 200 ms
GraphQL/BFF: 103 ms
```

```notes
5 = "Valor ilustrativo, o mesmo da página. É a conta do porto: latência = RTT × esperas."
16 = "A 2ª rodada espera a 1ª: os ids do cliente e dos produtos vêm nela."
20 = "O **BFF** (Backend for Frontend, Backend para o Front-end) não elimina as buscas: leva-as para perto dos dados."
```

```typescript name=rodadas.ts
const CELULAR = 100; // ms
const INTERNO = 1; // datacenter

// cada rodada espera um RTT inteiro
function esperas(rodadas: number, rtt: number): number {
  return rodadas * rtt;
}

// GET /pedidos/1001, depois cliente
// e produtos em paralelo
const rest = esperas(2, CELULAR);

// 1 POST /graphql; lá dentro, pedido,
// itens e produtos, um depois do outro
const bff = esperas(1, CELULAR)
  + esperas(3, INTERNO);

console.log(`REST pelo celular: ${rest} ms`);
console.log(`GraphQL/BFF: ${bff} ms`);
```

```output
REST pelo celular: 200 ms
GraphQL/BFF: 103 ms
```

```notes
1 = "Valor ilustrativo, o mesmo da página. É a conta do porto: latência = RTT × esperas."
11 = "A 2ª rodada espera a 1ª: os ids do cliente e dos produtos vêm nela."
15 = "O **BFF** (Backend for Frontend, Backend para o Front-end) não elimina as buscas: leva-as para perto dos dados."
```

```kotlin name=rodadas.kt
const val CELULAR = 100 // ms
const val INTERNO = 1 // datacenter

// cada rodada espera um RTT inteiro
fun esperas(rodadas: Int, rtt: Int) = rodadas * rtt

fun main() {
    // GET /pedidos/1001, depois cliente
    // e produtos em paralelo
    val rest = esperas(2, CELULAR)

    // 1 POST /graphql; lá dentro, pedido,
    // itens e produtos, um depois do outro
    val bff = esperas(1, CELULAR) + esperas(3, INTERNO)

    println("REST pelo celular: $rest ms")
    println("GraphQL/BFF: $bff ms")
}
```

```output
REST pelo celular: 200 ms
GraphQL/BFF: 103 ms
```

```notes
1 = "Valor ilustrativo, o mesmo da página. É a conta do Porto: latência = RTT × esperas."
10 = "A 2ª rodada espera a 1ª: os ids de cliente e produtos vêm nela."
14 = "O **BFF** (Backend for Frontend) não elimina as buscas: ele as leva para perto dos dados."
```

```ruby name=rodadas.rb
CELULAR = 100 # ms
INTERNO = 1 # datacenter

# cada rodada espera um RTT inteiro
def esperas(rodadas, rtt) = rodadas * rtt

# GET /pedidos/1001, depois cliente
# e produtos em paralelo
rest = esperas(2, CELULAR)

# 1 POST /graphql; lá dentro, pedido,
# itens e produtos, um depois do outro
bff = esperas(1, CELULAR) + esperas(3, INTERNO)

puts "REST pelo celular: #{rest} ms"
puts "GraphQL/BFF: #{bff} ms"
```

```output
REST pelo celular: 200 ms
GraphQL/BFF: 103 ms
```

```notes
1 = "Valor ilustrativo, o mesmo da página. É a conta do Porto: latência = RTT × esperas."
9 = "A 2ª rodada espera a 1ª: os ids de cliente e produtos vêm nela."
13 = "O **BFF** (Backend for Frontend) não elimina as consultas: leva para perto dos dados."
```

## incidente-wsdl.txt

{{quiz:c1-incident-1}}

# No gRPC, o número é o contrato

- O contrato é o .proto; o protoc gera o stub do cliente e a base do servidor.
- Na rede só viaja o número do campo: tag = (número << 3) | tipo de fio, e inteiros em varint, 7 bits por byte.
- Campo novo ganha número novo; nunca mudo número nem tipo; o removido vira reserved.

## ideia.md

```md
# O nome não viaja, só o número
- O contrato é um `.proto`: serviços, métodos e mensagens. O `protoc` gera o **stub** do cliente e a base do servidor.
- Cada campo vai como **tag** + valor. Tag = `(número << 3) | tipo de fio`.
- Inteiros vão em **varint**: 7 bits por byte. 150 vira `08 96 01`; 1001 cabe em 2 bytes.
- Cada chamada é um stream do HTTP/2, com 5 bytes na frente: 1 de "comprimida?" e 4 de tamanho.
- O navegador não fala gRPC direto: precisa de **gRPC-Web** e de um proxy.
```

```notes
3 = "O tipo de fio diz o tamanho do valor. Assim, quem lê salta um campo cujo número não conhece."
5 = "Muitas chamadas correm juntas numa conexão só: é a multiplexação do HTTP/2, ensinada no porto."
```

```panel
kind = "table"
title = "Os bytes da resposta"
caption = "Só quem tem o `.proto` sabe que o campo 1 é id. A resposta inteira: 48 bytes + 5 de moldura."
header = ["Bytes", "Quer dizer"]
rows = [
  ["`08 e9 07`", "campo 1, varint: 1001"],
  ["`12 04 50 41 47 4f`", "campo 2, tamanho 4: \"PAGO\""],
  ["`18 fa 74`", "campo 3, varint: 14970"],
]
```

## Protobuf.java

```java
import java.io.ByteArrayOutputStream;
import java.util.HexFormat;

public class Protobuf {
    // 7 bits por byte; o bit 8 diz "tem mais"
    static void varint(ByteArrayOutputStream out,
                       long v) {
        while ((v & ~0x7FL) != 0) {
            out.write((int) ((v & 0x7F) | 0x80));
            v >>>= 7;
        }
        out.write((int) v);
    }

    public static void main(String[] args) {
        var pb = new ByteArrayOutputStream();
        varint(pb, (1 << 3) | 0); // campo 1, varint
        varint(pb, 150);
        var hex = HexFormat.ofDelimiter(" ");
        System.out.println("campo 1 = 150: "
            + hex.formatHex(pb.toByteArray()));

        var id = new ByteArrayOutputStream();
        varint(id, 1001);
        System.out.println("varint de 1001: "
            + hex.formatHex(id.toByteArray()));

        String json = "{\"id\":150}";
        System.out.println("protobuf: " + pb.size()
            + " bytes, JSON: " + json.length()
            + " bytes");
        // o nome "id" não viaja, só o número 1
    }
}
```

```output
campo 1 = 150: 08 96 01
varint de 1001: e9 07
protobuf: 3 bytes, JSON: 10 bytes
```

```notes
9 = "Guarda os 7 bits de baixo e liga o bit 8: \"tem mais byte\". O último byte sai sem ele."
17 = "Número do campo deslocado 3 bits, mais o tipo de fio: 0 é varint, 2 é tamanho + bytes."
```

```python name=protobuf.py
# 7 bits por byte; o bit 8 diz "tem mais"
def varint(saida: bytearray, v: int) -> None:
    while v >= 0x80:
        saida.append((v & 0x7F) | 0x80)
        v >>= 7
    saida.append(v)


pb = bytearray()
varint(pb, (1 << 3) | 0)  # campo 1, varint
varint(pb, 150)
print("campo 1 = 150:", pb.hex(" "))

ident = bytearray()
varint(ident, 1001)
print("varint de 1001:", ident.hex(" "))

json = '{"id":150}'
print("protobuf:", len(pb),
      "bytes, JSON:", len(json), "bytes")
# o nome "id" não viaja, só o número 1
```

```output
campo 1 = 150: 08 96 01
varint de 1001: e9 07
protobuf: 3 bytes, JSON: 10 bytes
```

```notes
4 = "Guarda os 7 bits de baixo e liga o bit 8: \"tem mais byte\". O último byte sai sem ele."
10 = "Número do campo deslocado 3 bits, mais o tipo de fio: 0 é varint, 2 é tamanho + bytes."
```

```go name=protobuf.go
package main

import "fmt"

// 7 bits por byte; o bit 8 diz "tem mais"
func varint(saida []byte, v uint64) []byte {
	for v >= 0x80 {
		saida = append(saida, byte(v&0x7F)|0x80)
		v >>= 7
	}
	return append(saida, byte(v))
}

func main() {
	var pb []byte
	pb = varint(pb, (1<<3)|0) // campo 1, varint
	pb = varint(pb, 150)
	fmt.Printf("campo 1 = 150: % x\n", pb)

	fmt.Printf("varint de 1001: % x\n",
		varint(nil, 1001))

	json := `{"id":150}`
	fmt.Println("protobuf:", len(pb),
		"bytes, JSON:", len(json), "bytes")
	// o nome "id" não viaja, só o número 1
}
```

```output
campo 1 = 150: 08 96 01
varint de 1001: e9 07
protobuf: 3 bytes, JSON: 10 bytes
```

```notes
8 = "Guarda os 7 bits de baixo e liga o bit 8: \"tem mais byte\". O último byte sai sem ele."
16 = "Número do campo deslocado 3 bits, mais o tipo de fio: 0 é varint, 2 é tamanho + bytes."
```

```typescript name=protobuf.ts
// 7 bits por byte; o bit 8 diz "tem mais"
function varint(out: number[], v: number): void {
  while (v >= 128) {
    out.push((v % 128) | 0x80);
    v = Math.floor(v / 128);
  }
  out.push(v);
}

const hex = (bytes: number[]): string =>
  Buffer.from(bytes).toString("hex")
    .match(/../g)!.join(" ");

const pb: number[] = [];
varint(pb, (1 << 3) | 0); // campo 1, varint
varint(pb, 150);
console.log(`campo 1 = 150: ${hex(pb)}`);

const id: number[] = [];
varint(id, 1001);
console.log(`varint de 1001: ${hex(id)}`);

const json = JSON.stringify({ id: 150 });
console.log(`protobuf: ${pb.length} bytes, `
  + `JSON: ${Buffer.byteLength(json)} bytes`);
// o nome "id" não viaja, só o número 1
```

```output
campo 1 = 150: 08 96 01
varint de 1001: e9 07
protobuf: 3 bytes, JSON: 10 bytes
```

```notes
4 = "Guarda os 7 bits de baixo e liga o bit 8: \"tem mais byte\". O último byte sai sem ele."
15 = "Número do campo deslocado 3 bits, mais o tipo de fio: 0 é varint, 2 é tamanho + bytes."
```

```kotlin name=protobuf.kt
import java.io.ByteArrayOutputStream

// 7 bits por byte; o bit 8 diz "tem mais"
fun ByteArrayOutputStream.varint(valor: Long) {
    var v = valor
    while (v and 0x7FL.inv() != 0L) {
        write((v and 0x7F or 0x80).toInt())
        v = v ushr 7
    }
    write(v.toInt())
}

fun main() {
    val pb = ByteArrayOutputStream()
    pb.varint((1L shl 3) or 0) // campo 1, varint
    pb.varint(150)
    val formato = HexFormat { bytes.byteSeparator = " " }
    println("campo 1 = 150: "
        + pb.toByteArray().toHexString(formato))

    val id = ByteArrayOutputStream()
    id.varint(1001)
    println("varint de 1001: "
        + id.toByteArray().toHexString(formato))

    val texto = """{"id":150}"""
    println("protobuf: ${pb.size()} bytes, " +
        "JSON: ${texto.length} bytes")
    // o nome "id" não viaja, só o número 1
}
```

```output
campo 1 = 150: 08 96 01
varint de 1001: e9 07
protobuf: 3 bytes, JSON: 10 bytes
```

```notes
7 = "Guarda os 7 bits baixos e liga o bit 8: \"vem outro byte\". O último sai sem ele."
15 = "O número do campo deslocado 3 bits, mais o wire type: 0 é varint, 2 é tamanho + bytes."
```

```ruby name=protobuf.rb
# 7 bits por byte; o bit 8 diz "tem mais"
def varint(valor)
  bytes = []
  while valor > 0x7F
    bytes << ((valor & 0x7F) | 0x80)
    valor >>= 7
  end
  bytes << valor
end

def hex(bytes) = bytes.map { format("%02x", it) }.join(" ")

mensagem = varint((1 << 3) | 0) + varint(150) # campo 1, varint
puts "campo 1 = 150: #{hex(mensagem)}"
puts "varint de 1001: #{hex(varint(1001))}"

json = '{"id":150}'
puts "protobuf: #{mensagem.size} bytes, JSON: #{json.bytesize} bytes"
# o nome "id" não viaja, só o número 1
```

```output
campo 1 = 150: 08 96 01
varint de 1001: e9 07
protobuf: 3 bytes, JSON: 10 bytes
```

```notes
5 = "Guarda os 7 bits baixos e liga o bit 8: \"vem mais um byte\". O último byte sai sem ele."
13 = "O número do campo deslocado 3 bits, mais o wire type: 0 é varint, 2 é tamanho + bytes."
```

## armadilha.proto

{{quiz:c2-trap-1}}

# gRPC em produção: prazo e balanceamento

- Sem deadline a chamada gRPC espera para sempre: withDeadlineAfter em toda chamada, menor que o prazo de quem chamou.
- O código diz se repito: UNAVAILABLE sim, DEADLINE_EXCEEDED só se idempotente, NOT_FOUND nunca.
- O canal usa uma conexão HTTP/2 longa, e o Service L4 balanceia conexões: balanceio por chamada, com round_robin e headless service ou proxy L7.
- Com DNS puro, maxConnectionAge no servidor faz os pods novos receberem tráfego.

## ideia.md

```md
# Um canal, muitas chamadas
- O `ManagedChannel` mantém uma conexão HTTP/2 longa e multiplexa tudo nela. Um por destino, reaproveitado, como o HttpClient.
- **Deadline** em toda chamada: o prazo viaja com ela, e o servidor sabe quanto ainda resta.
- Sem deadline não há limite: um parceiro travado prende as threads de quem chamou.
- Toda chamada termina com um **código de status**. É ele, não o texto, que diz se vale tentar de novo.
```

```panel
kind = "table"
title = "Vale tentar de novo?"
caption = "Backoff com jitter fica com o mestre do HTTP e REST."
header = ["Código", "Repetir?"]
rows = [
  ["`UNAVAILABLE`", "sim: em geral nem chegou; em pagamento, só com chave de idempotência"],
  ["`DEADLINE_EXCEEDED`", "só se idempotente: o servidor pode ter executado"],
  ["`NOT_FOUND`, `INVALID_ARGUMENT`", "nunca: a resposta não muda"],
]
```

```panel
kind = "text"
track = "ruby"
title = "No Ruby"
lines = [
  "`stub.buscar_cobranca(req, deadline: Time.now + 0.3)`",
  "Sem `deadline:` nem `timeout:` no stub, não há limite de tempo.",
  "Opção do canal: `\"grpc.lb_policy_name\" => \"round_robin\"`.",
  "Opção do servidor: `grpc.max_connection_age_ms`.",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-pod.log

{{quiz:c3-incident-1}}

# GraphQL: o custo muda de lado

- Esquema tipado, o cliente pede só os campos, um resolver por campo: bom para BFF.
- Resolver por campo gera N+1: 50 pedidos viram 201 SELECTs. A correção é o DataLoader, o @BatchMapping do Spring.
- No servidor ficam: cache HTTP difícil, erro com 200, limite de custo, autorização por campo.

## ideia.md

```md
# O cliente pergunta, o servidor paga
- O servidor publica um **esquema** tipado. O cliente manda, quase sempre num `POST /graphql`, só os campos que quer.
- O servidor chama um **resolver** por campo. Uma rodada, só o pedido: por isso brilha como BFF.
- **N+1**: cada resolver busca sozinho. O **DataLoader** junta as buscas num lote.
- **Cache HTTP** quase some: tudo é POST no mesmo endereço.
- Erro pode vir com status 200 e um array `errors`.
- O cliente escreve a consulta: limite profundidade e custo **antes** de executar, e autorize por campo, não por endpoint.
```

```notes
4 = "No Spring for GraphQL, o lote é o @BatchMapping: um método recebe todos os pais juntos."
6 = "A spec GraphQL over HTTP pede 4xx só quando a consulta nem executa."
7 = "O graphql-java traz a MaxQueryDepthInstrumentation e a MaxQueryComplexityInstrumentation; o Spring Boot aplica todo bean Instrumentation."
```

```panel
kind = "flow"
title = "Uma consulta, muitos resolvers"
caption = "Se cada resolver for ao banco: 1 + 50 + 50 + 100 = 201 buscas."
steps = [
  "Query.pedidosRecentes",
  "Pedido.cliente",
  "Pedido.itens",
  "Item.produto",
]
```

```panel
kind = "text"
track = "ruby"
title = "No graphql-ruby"
lines = [
  "`dataloader.with(FonteClientes).load(id)`",
  "`fetch(ids)` consulta uma vez por lote.",
  "Limites: `max_depth`, `max_complexity`, `default_max_page_size`.",
]
```

## incidente-201.log

{{quiz:c4-incident-1}}

## Resolvers.java

```java
import static java.util.stream.Collectors.toSet;

import java.util.*;

public class Resolvers {
    record Pedido(int id, int clienteId) {}
    record Item(int pedidoId, int produtoId) {}

    // repositório falso: cada chamada, 1 SELECT
    static int selects;
    static <T> T select(T linhas) {
        selects++;
        return linhas;
    }

    static List<Pedido> recentes() {
        var l = new ArrayList<Pedido>();
        for (int i = 1; i <= 50; i++)
            l.add(new Pedido(i, i % 7));
        return select(l);
    }

    static List<Item> itens(Collection<Integer> ps) {
        var l = new ArrayList<Item>();
        for (int p : ps) {
            l.add(new Item(p, 1));
            l.add(new Item(p, 2));
        }
        return select(l);
    }

    static Map<Integer, String> porId(
            Collection<Integer> ids, String tabela) {
        var m = new HashMap<Integer, String>();
        for (int id : ids) m.put(id, tabela + id);
        return select(m);
    }

    public static void main(String[] args) {
        // um resolver por objeto: busca sozinho
        for (var p : recentes()) {
            porId(List.of(p.clienteId()), "cliente");
            for (var i : itens(List.of(p.id())))
                porId(List.of(i.produtoId()), "prod");
        }
        System.out.println("campo a campo: "
            + selects + " SELECTs");

        // um resolver por campo: a lista inteira
        selects = 0;
        var ps = recentes();
        var clientes = porId(ps.stream()
            .map(Pedido::clienteId).collect(toSet()),
            "cliente");
        var its = itens(ps.stream()
            .map(Pedido::id).toList());
        var prods = porId(its.stream()
            .map(Item::produtoId).collect(toSet()),
            "prod");
        System.out.println("por lote: " + selects
            + " SELECTs (" + clientes.size()
            + " clientes, " + prods.size()
            + " produtos)");
    }
}
```

```output
campo a campo: 201 SELECTs
por lote: 4 SELECTs (7 clientes, 2 produtos)
```

```notes
42 = "É o @SchemaMapping comum: roda uma vez por pedido. 50 pedidos, 50 buscas de cliente."
52 = "É o @BatchMapping: `Map<Pedido, Cliente> cliente(List<Pedido> lote)`, chamado uma vez com todos os pedidos."
53 = "No Spring o mapa sai de um toMap, que não aceita null: deixe de fora o pedido sem cliente."
```

```python name=resolvers.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Pedido:
    id: int
    cliente_id: int


@dataclass(frozen=True)
class Item:
    pedido_id: int
    produto_id: int


# repositório falso: cada chamada, 1 SELECT
selects = 0


def consultar[T](linhas: T) -> T:
    global selects
    selects += 1
    return linhas


def recentes() -> list[Pedido]:
    return consultar(
        [Pedido(i, i % 7) for i in range(1, 51)])


def itens(pedidos: list[int]) -> list[Item]:
    return consultar(
        [Item(p, n) for p in pedidos for n in (1, 2)])


def por_id(tabela: str,
           ids: set[int]) -> dict[int, str]:
    return consultar({i: f"{tabela}{i}" for i in ids})


# um resolver por objeto: busca sozinho
for p in recentes():
    por_id("cliente", {p.cliente_id})
    for i in itens([p.id]):
        por_id("prod", {i.produto_id})
print("campo a campo:", selects, "SELECTs")

# um resolver por campo: a lista inteira
selects = 0
ps = recentes()
clientes = por_id("cliente",
                  {p.cliente_id for p in ps})
linhas = itens([p.id for p in ps])
prods = por_id("prod", {i.produto_id for i in linhas})
print(f"por lote: {selects} SELECTs "
      f"({len(clientes)} clientes, "
      f"{len(prods)} produtos)")
```

```output
campo a campo: 201 SELECTs
por lote: 4 SELECTs (7 clientes, 2 produtos)
```

```notes
42 = "Um resolver por objeto: roda uma vez por pedido. 50 pedidos, 50 buscas de cliente."
51 = "O resolver em lote: uma chamada recebe os ids de todos os pedidos, como um DataLoader."
52 = "O set tira ids repetidos: 50 pedidos pedem 7 clientes."
```

```go name=resolvers.go
package main

import (
	"fmt"
	"slices"
)

type Pedido struct{ ID, ClienteID int }
type Item struct{ PedidoID, ProdutoID int }

// repositório falso: cada chamada, 1 SELECT
var selects int

func consultar[T any](linhas T) T {
	selects++
	return linhas
}

func recentes() (l []Pedido) {
	for i := 1; i <= 50; i++ {
		l = append(l, Pedido{i, i % 7})
	}
	return consultar(l)
}

func itens(pedidos ...int) (l []Item) {
	for _, p := range pedidos {
		l = append(l, Item{p, 1}, Item{p, 2})
	}
	return consultar(l)
}

func porID(tabela string, ids ...int) map[int]string {
	m := map[int]string{}
	for _, id := range ids {
		m[id] = fmt.Sprint(tabela, id)
	}
	return consultar(m)
}

func unicos(ids []int) []int {
	slices.Sort(ids)
	return slices.Compact(ids)
}

func main() {
	// um resolver por objeto: busca sozinho
	for _, p := range recentes() {
		porID("cliente", p.ClienteID)
		for _, i := range itens(p.ID) {
			porID("prod", i.ProdutoID)
		}
	}
	fmt.Println("campo a campo:", selects, "SELECTs")

	// um resolver por campo: a lista inteira
	selects = 0
	var pedidoIDs, clienteIDs, produtoIDs []int
	for _, p := range recentes() {
		pedidoIDs = append(pedidoIDs, p.ID)
		clienteIDs = append(clienteIDs, p.ClienteID)
	}
	clientes := porID("cliente", unicos(clienteIDs)...)
	for _, i := range itens(pedidoIDs...) {
		produtoIDs = append(produtoIDs, i.ProdutoID)
	}
	prods := porID("prod", unicos(produtoIDs)...)
	fmt.Printf("por lote: %d SELECTs "+
		"(%d clientes, %d produtos)\n",
		selects, len(clientes), len(prods))
}
```

```output
campo a campo: 201 SELECTs
por lote: 4 SELECTs (7 clientes, 2 produtos)
```

```notes
49 = "Um resolver por objeto: roda uma vez por pedido. 50 pedidos, 50 buscas de cliente."
63 = "O resolver em lote: uma chamada recebe os ids de todos os pedidos, como um DataLoader."
43 = "Ids se repetem: ordenados e compactados, 50 pedidos pedem 7 clientes."
```

```typescript name=resolvers.ts
type Pedido = { id: number; clienteId: number };
type Item = { pedidoId: number; produtoId: number };

// repositório falso: cada chamada, 1 SELECT
let selects = 0;
function select<T>(linhas: T): T {
  selects++;
  return linhas;
}

const recentes = (): Pedido[] => select(Array.from(
  { length: 50 },
  (_, i) => ({ id: i + 1, clienteId: (i + 1) % 7 })));

const itensDe = (pedidos: number[]): Item[] =>
  select(pedidos.flatMap((pedidoId) =>
    [1, 2].map((prod) => ({ pedidoId, produtoId: prod }))));

const porId = (ids: Set<number>, tabela: string) =>
  select(new Map(
    [...ids].map((id) => [id, tabela + id])));

// um resolver por objeto: busca sozinho
for (const p of recentes()) {
  porId(new Set([p.clienteId]), "cliente");
  for (const i of itensDe([p.id]))
    porId(new Set([i.produtoId]), "prod");
}
console.log(`campo a campo: ${selects} SELECTs`);

// um resolver por campo: a lista inteira
selects = 0;
const pedidos = recentes();
const clientes = porId(
  new Set(pedidos.map((p) => p.clienteId)), "cliente");
const itens = itensDe(pedidos.map((p) => p.id));
const prods = porId(
  new Set(itens.map((i) => i.produtoId)), "prod");
console.log(`por lote: ${selects} SELECTs`
  + ` (${clientes.size} clientes,`
  + ` ${prods.size} produtos)`);
```

```output
campo a campo: 201 SELECTs
por lote: 4 SELECTs (7 clientes, 2 produtos)
```

```notes
25 = "É o resolver de campo comum: roda uma vez por pedido. 50 pedidos, 50 buscas de cliente."
34 = "O resolver em lote recebe todos os pedidos e busca uma vez. No ecossistema JS, a biblioteca DataLoader faz essa junção."
```

```kotlin name=resolvers.kt
data class Pedido(val id: Int, val clienteId: Int)
data class Item(val pedidoId: Int, val produtoId: Int)

// repositório falso: cada chamada, 1 SELECT
var selects = 0

fun <T> select(linhas: T): T = linhas.also { selects++ }

fun recentes() =
    select(List(50) { Pedido(it + 1, (it + 1) % 7) })

fun itens(pedidos: List<Int>) = select(pedidos.flatMap {
    listOf(Item(it, 1), Item(it, 2))
})

fun porId(ids: Collection<Int>, tabela: String) =
    select(ids.associateWith { "$tabela$it" })

fun main() {
    // um resolver por objeto: busca sozinho
    for (p in recentes()) {
        porId(listOf(p.clienteId), "cliente")
        for (i in itens(listOf(p.id)))
            porId(listOf(i.produtoId), "prod")
    }
    println("campo a campo: $selects SELECTs")

    // um resolver por campo: a lista inteira
    selects = 0
    val ps = recentes()
    val clientes = porId(
        ps.map { it.clienteId }.toSet(), "cliente")
    val linhas = itens(ps.map { it.id })
    val prods = porId(
        linhas.map { it.produtoId }.toSet(), "prod")
    println("por lote: $selects SELECTs " +
        "(${clientes.size} clientes, " +
        "${prods.size} produtos)")
}
```

```output
campo a campo: 201 SELECTs
por lote: 4 SELECTs (7 clientes, 2 produtos)
```

```notes
22 = "Um resolver por objeto: roda uma vez por pedido. 50 pedidos, 50 buscas de cliente."
31 = "É a ideia do DataLoader: junta as chaves e busca de uma vez."
32 = "O `toSet` tira os repetidos: 50 pedidos, 7 clientes."
```

```ruby name=resolvers.rb
Pedido = Data.define(:id, :cliente_id)
Item = Data.define(:pedido_id, :produto_id)

# repositório falso: cada chamada, 1 SELECT
class Repo
  attr_reader :selects

  def initialize
    @selects = 0
  end

  def recentes
    select((1..50).map { Pedido.new(it, it % 7) })
  end

  def itens(ids)
    select(ids.flat_map { [Item.new(it, 1), Item.new(it, 2)] })
  end

  def por_id(ids, tabela)
    select(ids.to_h { [it, "#{tabela}#{it}"] })
  end

  private

  def select(linhas)
    @selects += 1
    linhas
  end
end

# um resolver por objeto: busca sozinho
repo = Repo.new
repo.recentes.each do |pedido|
  repo.por_id([pedido.cliente_id], "cliente")
  repo.itens([pedido.id]).each { repo.por_id([it.produto_id], "prod") }
end
puts "campo a campo: #{repo.selects} SELECTs"

# um resolver por campo: a lista inteira
repo = Repo.new
pedidos = repo.recentes
ids = pedidos.map(&:cliente_id).uniq
clientes = repo.por_id(ids, "cliente")
itens = repo.itens(pedidos.map(&:id))
produtos = repo.por_id(itens.map(&:produto_id).uniq, "prod")
puts "por lote: #{repo.selects} SELECTs " \
     "(#{clientes.size} clientes, #{produtos.size} produtos)"
```

```output
campo a campo: 201 SELECTs
por lote: 4 SELECTs (7 clientes, 2 produtos)
```

```notes
35 = "Um resolver por objeto: 50 pedidos, 50 consultas."
43 = "`uniq`: 50 pedidos, 7 clientes."
44 = "No graphql-ruby, uma `GraphQL::Dataloader::Source` faz este lote."
```

# Mais fundo: o que o entrevistador cava

- Acima de 4 MB o receptor gRPC recusa com RESOURCE_EXHAUSTED: pagino ou faço streaming em pedaços, respeitando isReady.
- Keepalive no cliente pede permitKeepAliveTime no servidor, senão vem GOAWAY too_many_pings.
- Erro de negócio com dados vai num google.rpc.Status com detalhes tipados; hedging, só em idempotente.
- GraphQL público: custo por pontos e trusted documents; APQ não protege; campo sai com @deprecated e medição.

## incidente-grande.log

{{quiz:c5-incident-1}}

## graphql-publico.md

```md
# GraphQL público: uma requisição derruba o banco
- O cliente aninha fundo, pede listas enormes, repete um campo caro com **aliases** ou manda várias operações num POST.
- Rate limit por requisição vê uma só. Cobre **pontos de custo** por cliente, pesando listas por `first` ou `limit`, como a API do GitHub.
- No seu app: **trusted documents** (persisted queries) registrados no build. O cliente manda só o hash, por GET, que a CDN cacheia.
- **APQ** (Automatic Persisted Queries, Consultas Persistidas Automáticas) registra no 1º uso: poupa banda, não protege.
- Esquema que não é público: `spring.graphql.schema.introspection.enabled=false`.
- Sem /v2: marque o campo com `@deprecated`, meça quem ainda pede e só então remova.
```

```panel
kind = "table"
title = "Defesa: protege?"
header = ["Defesa", "Protege?"]
rows = [
  ["rate limit por requisição", "não"],
  ["timeout", "não: o banco já recebeu"],
  ["`MaxQueryComplexityInstrumentation`", "sim"],
  ["trusted documents", "sim"],
  ["APQ", "não"],
]
```

```panel
kind = "text"
track = "ruby"
title = "No graphql-ruby"
lines = [
  "`max_complexity` no schema limita o custo.",
  "`disable_introspection_entry_points` fecha a introspecção.",
]
```

```panel
kind = "text"
track = "ruby"
title = "No gRPC Ruby"
lines = [
  "`RpcServer.new(server_args: {...})` recebe as opções do servidor, como `grpc.http2.min_ping_interval_without_data_ms`.",
  "`retryPolicy` e `hedgingPolicy` ficam na service config.",
]
```

## incidente-ping.log

{{quiz:c5-incident-2}}
