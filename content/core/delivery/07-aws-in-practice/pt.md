+++
title = "AWS na prática"
npc = "Seu Abílio Conferente"
hello = [
  "Todo contêiner que entra leva etiqueta, e a etiqueta diz em que pilha ele fica.",
  "Se todo mundo etiqueta com a data de hoje, uma pilha tomba e as outras ficam vazias.",
]
after = "Etiqueta boa espalha a carga. Etiqueta ruim afunda uma pilha só."

[techniques.query-sort-key]
name = "Query por faixa de SK"
desc = "Desenhe PK e SK a partir dos padrões de acesso, para uma Query ler só um trecho ordenado em vez de um Scan na tabela toda."

[techniques.write-sharding]
name = "Sufixo na chave quente"
desc = "Espalhe um valor de PK quente com sufixo (MERCHANT#id#7) e leia consultando todos os sufixos."

[techniques.sns-fan-out]
name = "Fan-out SNS para filas"
desc = "Um tópico SNS com uma fila SQS por consumidor: cada serviço no seu ritmo, com retry e DLQ próprios."
+++

# Fila, tópico, barramento ou stream

- Fila é trabalho para um consumidor; tópico é um fato com uma cópia por assinante; barramento roteia pelo conteúdo; stream guarda e deixa reler.
- Para avisar vários serviços, uso um tópico com uma fila por consumidor: cada um tem seu ritmo, seu retry e sua DLQ.
- Quem decide o resultado continua síncrono. E todo consumidor é idempotente, porque a entrega é pelo menos uma vez.

## ideia.md

```md
# Quem recebe a mensagem?
- **Fila**, a bandeja da cozinha: cada papel vai para um cozinheiro só. Na **AWS** (Amazon Web Services, Serviços Web da Amazon) é o **SQS** (Simple Queue Service, Serviço de Filas Simples).
- **Tópico**, o alto-falante: todo assinante ouve. É o **SNS** (Simple Notification Service, Serviço de Notificação Simples).
- **Barramento**, a recepção que lê o destinatário: regras roteiam pelo conteúdo. É o EventBridge.
- **Stream**, o livro de registro: cada um relê no seu ritmo. É o Kafka no **MSK** (Managed Streaming for Apache Kafka, Kafka Gerenciado) ou o Kinesis.
**Regra:** trabalho a fazer → fila; fato para vários → tópico com filas; rotear por conteúdo → barramento; ordem e releitura → stream.
- Todos entregam **pelo menos uma vez**: o consumidor precisa ser idempotente.
```

```notes
2 = "A fila FIFO (First In, First Out, primeiro a entrar, primeiro a sair) dá ordem por grupo e deduplicação, com vazão menor."
5 = "O SQS apaga a mensagem ao consumir. O stream guarda o histórico, e cada consumidor relê no seu ritmo."
```

```panel
kind = "table"
title = "Quatro modelos"
header = ["Modelo", "Serviço", "Quem recebe", "Escolha quando"]
rows = [
  ["fila", "SQS", "um consumidor por mensagem", "trabalho a fazer, com retry e DLQ (Dead-Letter Queue, Fila de Mensagens Mortas)"],
  ["tópico", "SNS", "todos os assinantes", "avisar vários de um fato"],
  ["barramento", "EventBridge", "quem casa com a regra", "rotear pelo conteúdo"],
  ["stream", "MSK, Kinesis", "cada consumidor, relendo", "volume alto, ordem por chave"],
]
```

## FanOut.java

```java
public class FanOut {
    static final String[] S =
        {"antifraude", "e-mail", "contabilidade"};

    static void ver(String titulo, int[] n) {
        System.out.println(titulo);
        for (int i = 0; i < 3; i++)
            System.out.println(
                "  " + S[i] + ": " + n[i]);
    }

    public static void main(String[] args) {
        // uma fila: cada mensagem vai para um só
        int[] fila = new int[3];
        for (int p = 0; p < 6; p++) fila[p % 3]++;
        ver("uma fila (de 6):", fila);

        // tópico + uma fila por serviço
        int[] filas = new int[3];
        int enviadas = 0;
        for (int p = 0; p < 6; p++, enviadas++)
            for (int i = 0; i < 3; i++) filas[i]++;
        // o publicador enviou cada mensagem uma vez
        ver("tópico + filas (de 6):", filas);

        // o e-mail cai; os outros consomem tudo
        filas[0] = 0;
        filas[2] = 0;
        ver("e-mail caiu (pendentes):", filas);
        System.out.println("publicador enviou "
            + enviadas + " mensagens, não 18");
    }
}
```

```output
uma fila (de 6):
  antifraude: 2
  e-mail: 2
  contabilidade: 2
tópico + filas (de 6):
  antifraude: 6
  e-mail: 6
  contabilidade: 6
e-mail caiu (pendentes):
  antifraude: 0
  e-mail: 6
  contabilidade: 0
publicador enviou 6 mensagens, não 18
```

```notes
22 = "Publica uma vez; o SNS copia para cada fila assinante."
29 = "A mensagem espera na fila. Depois de N falhas, vai para a DLQ."
```

```python name=fan_out.py
from collections import deque
from itertools import cycle

SERVICOS = ("antifraude", "e-mail", "contabilidade")


def ver(titulo: str, totais: dict) -> None:
    print(titulo)
    for nome, total in totais.items():
        print(f"  {nome}: {total}")


# uma fila: cada mensagem vai para um só
recebidas = dict.fromkeys(SERVICOS, 0)
for _, nome in zip(range(6), cycle(SERVICOS)):
    recebidas[nome] += 1
ver("uma fila (de 6):", recebidas)

# tópico + uma fila por serviço
filas = {nome: deque() for nome in SERVICOS}
enviadas = 0
for pagamento in range(6):
    enviadas += 1  # o publicador envia uma vez
    for fila in filas.values():
        fila.append(pagamento)
ver("tópico + filas (de 6):",
    {nome: len(f) for nome, f in filas.items()})

# o e-mail cai; os outros consomem tudo
for nome, fila in filas.items():
    if nome != "e-mail":
        fila.clear()
ver("e-mail caiu (pendentes):",
    {nome: len(f) for nome, f in filas.items()})
print(f"publicador enviou {enviadas} mensagens, não 18")
```

```output
uma fila (de 6):
  antifraude: 2
  e-mail: 2
  contabilidade: 2
tópico + filas (de 6):
  antifraude: 6
  e-mail: 6
  contabilidade: 6
e-mail caiu (pendentes):
  antifraude: 0
  e-mail: 6
  contabilidade: 0
publicador enviou 6 mensagens, não 18
```

```notes
23 = "Publica uma vez; o SNS copia para cada fila assinante."
30 = "A mensagem espera na fila. Depois de N falhas, vai para a DLQ."
```

```go name=fan_out.go
package main

import "fmt"

var servicos = []string{"antifraude", "e-mail", "contabilidade"}

func ver(titulo string, n []int) {
	fmt.Println(titulo)
	for i, nome := range servicos {
		fmt.Printf("  %s: %d\n", nome, n[i])
	}
}

func main() {
	// uma fila: cada mensagem vai para um só
	fila := make([]int, len(servicos))
	for p := range 6 {
		fila[p%len(fila)]++
	}
	ver("uma fila (de 6):", fila)

	// tópico + uma fila por serviço
	filas := make([]int, len(servicos))
	enviadas := 0
	for range 6 {
		enviadas++ // o publicador envia cada uma só uma vez
		for i := range filas {
			filas[i]++
		}
	}
	ver("tópico + filas (de 6):", filas)

	// o e-mail cai; os outros consomem tudo
	filas[0], filas[2] = 0, 0
	ver("e-mail caiu (pendentes):", filas)
	fmt.Println("publicador enviou", enviadas, "mensagens, não 18")
}
```

```output
uma fila (de 6):
  antifraude: 2
  e-mail: 2
  contabilidade: 2
tópico + filas (de 6):
  antifraude: 6
  e-mail: 6
  contabilidade: 6
e-mail caiu (pendentes):
  antifraude: 0
  e-mail: 6
  contabilidade: 0
publicador enviou 6 mensagens, não 18
```

```notes
28 = "Publica uma vez; o SNS copia para cada fila assinante."
35 = "A mensagem espera na fila. Depois de N falhas, vai para a DLQ."
```

```typescript name=fan-out.ts
const servicos = ["antifraude", "e-mail", "contabilidade"];

function ver(titulo: string, totais: number[]): void {
  console.log(titulo);
  servicos.forEach((servico, i) => {
    console.log(`  ${servico}: ${totais[i]}`);
  });
}

// uma fila: cada mensagem vai para um só
const fila = [0, 0, 0];
for (let p = 0; p < 6; p++) fila[p % 3]++;
ver("uma fila (de 6):", fila);

// tópico + uma fila por serviço
const filas: number[][] = servicos.map(() => []);
let enviadas = 0;
for (let pagamento = 0; pagamento < 6; pagamento++) {
  enviadas++; // o publicador envia uma vez
  for (const pendentes of filas) pendentes.push(pagamento);
}
ver("tópico + filas (de 6):", filas.map((f) => f.length));

// o e-mail cai; os outros consomem tudo
filas.forEach((pendentes, i) => {
  if (servicos[i] !== "e-mail") pendentes.length = 0;
});
ver("e-mail caiu (pendentes):", filas.map((f) => f.length));
console.log(`publicador enviou ${enviadas} mensagens, não 18`);
```

```output
uma fila (de 6):
  antifraude: 2
  e-mail: 2
  contabilidade: 2
tópico + filas (de 6):
  antifraude: 6
  e-mail: 6
  contabilidade: 6
e-mail caiu (pendentes):
  antifraude: 0
  e-mail: 6
  contabilidade: 0
publicador enviou 6 mensagens, não 18
```

```notes
19 = "Uma só publicação; o SNS entrega uma cópia a cada fila inscrita."
28 = "Pendentes ficam na fila. Após N falhas, vão para a DLQ."
```

```kotlin name=fanout.kt
val servicos = listOf("antifraude", "e-mail", "contabilidade")

fun ver(titulo: String, n: IntArray) {
    println(titulo)
    servicos.forEachIndexed { i, s -> println("  $s: ${n[i]}") }
}

fun main() {
    // uma fila: cada mensagem vai para um só
    val fila = IntArray(3)
    repeat(6) { fila[it % 3]++ }
    ver("uma fila (de 6):", fila)

    // tópico + uma fila por serviço
    val filas = IntArray(3)
    var enviadas = 0
    repeat(6) {
        for (i in filas.indices) filas[i]++
        enviadas++
    }
    // o publicador enviou cada mensagem uma vez
    ver("tópico + filas (de 6):", filas)

    // o e-mail cai; os outros consomem tudo
    filas[0] = 0
    filas[2] = 0
    ver("e-mail caiu (pendentes):", filas)
    println("publicador enviou $enviadas mensagens, não 18")
}
```

```output
uma fila (de 6):
  antifraude: 2
  e-mail: 2
  contabilidade: 2
tópico + filas (de 6):
  antifraude: 6
  e-mail: 6
  contabilidade: 6
e-mail caiu (pendentes):
  antifraude: 0
  e-mail: 6
  contabilidade: 0
publicador enviou 6 mensagens, não 18
```

```notes
18 = "Publica uma vez; o SNS copia para cada fila assinante."
27 = "A mensagem espera na fila. Depois de N falhas, vai para a DLQ."
```

```csharp name=FanOut.cs
string[] servicos = ["antifraude", "e-mail", "contabilidade"];

// uma fila só: cada mensagem vai para um único
var fila = new int[3];
for (var p = 0; p < 6; p++) fila[p % 3]++;
Mostrar("uma fila (de 6):", fila);

// tópico + uma fila por serviço
var filas = new int[3];
var enviadas = 0;
for (var p = 0; p < 6; p++, enviadas++)
    for (var i = 0; i < filas.Length; i++) filas[i]++;
// o publicador mandou cada mensagem uma vez
Mostrar("tópico + filas (de 6):", filas);

// o e-mail cai; os outros consomem tudo
filas[0] = 0;
filas[2] = 0;
Mostrar("e-mail caiu (pendentes):", filas);
Console.WriteLine($"publicador enviou {enviadas} mensagens, não 18");

void Mostrar(string titulo, int[] contagens)
{
    Console.WriteLine(titulo);
    foreach (var (servico, n) in servicos.Zip(contagens))
        Console.WriteLine($"  {servico}: {n}");
}
```

```output
uma fila (de 6):
  antifraude: 2
  e-mail: 2
  contabilidade: 2
tópico + filas (de 6):
  antifraude: 6
  e-mail: 6
  contabilidade: 6
e-mail caiu (pendentes):
  antifraude: 0
  e-mail: 6
  contabilidade: 0
publicador enviou 6 mensagens, não 18
```

```notes
12 = "Publica uma vez; o SNS copia para cada fila assinante."
18 = "A mensagem espera na fila. Depois de N falhas, vai para a DLQ."
```

```ruby name=fan_out.rb
SERVICOS = %w[antifraude e-mail contabilidade].freeze

def mostrar(titulo, totais)
  puts titulo
  totais.each { |nome, total| puts "  #{nome}: #{total}" }
end

# uma fila: cada mensagem vai para um só
mostrar("uma fila (de 6):", SERVICOS.cycle.take(6).tally)

# tópico + uma fila por serviço
filas = SERVICOS.to_h { [it, []] }
enviadas = 0
6.times do |pagamento|
  enviadas += 1 # o publicador envia uma vez
  filas.each_value { it << pagamento }
end
mostrar("tópico + filas (de 6):", filas.transform_values(&:size))

# o e-mail cai; os outros consomem tudo
filas.except("e-mail").each_value(&:clear)
mostrar("e-mail caiu (pendentes):", filas.transform_values(&:size))
puts "publicador enviou #{enviadas} mensagens, não 18"
```

```output
uma fila (de 6):
  antifraude: 2
  e-mail: 2
  contabilidade: 2
tópico + filas (de 6):
  antifraude: 6
  e-mail: 6
  contabilidade: 6
e-mail caiu (pendentes):
  antifraude: 0
  e-mail: 6
  contabilidade: 0
publicador enviou 6 mensagens, não 18
```

```notes
15 = "Publica uma vez; o SNS copia para cada fila assinante."
21 = "A mensagem espera na fila. Depois de N falhas, vai para a DLQ."
```

```cpp name=fan_out.cpp
#include <array>
#include <cstddef>
#include <print>
#include <string_view>

constexpr std::array<std::string_view, 3> servicos{"antifraude", "e-mail", "contabilidade"};

void mostrar(std::string_view titulo, const std::array<int, 3>& total) {
    std::println("{}", titulo);
    for (std::size_t i = 0; i < servicos.size(); i++) {
        std::println("  {}: {}", servicos[i], total[i]);
    }
}

int main() {
    // uma fila: cada mensagem vai para um so
    std::array<int, 3> fila{};
    for (int pedido = 0; pedido < 6; pedido++) {
        fila[pedido % 3]++;
    }
    mostrar("uma fila (de 6):", fila);

    // topico + uma fila por servico
    std::array<int, 3> filas{};
    int enviadas = 0;
    for (int pedido = 0; pedido < 6; pedido++, enviadas++) {
        for (int& pendentes : filas) {
            pendentes++;
        }
    }
    // o publicador enviou cada mensagem uma vez
    mostrar("topico + filas (de 6):", filas);

    // o e-mail cai; os outros consomem tudo
    filas[0] = 0;
    filas[2] = 0;
    mostrar("e-mail caiu (pendentes):", filas);
    std::println("publicador enviou {} mensagens, nao 18", enviadas);
}
```

```output
uma fila (de 6):
  antifraude: 2
  e-mail: 2
  contabilidade: 2
topico + filas (de 6):
  antifraude: 6
  e-mail: 6
  contabilidade: 6
e-mail caiu (pendentes):
  antifraude: 0
  e-mail: 6
  contabilidade: 0
publicador enviou 6 mensagens, nao 18
```

```notes
27 = "Publica uma vez; o SNS copia para cada fila."
35 = "A mensagem espera na fila. Depois de N falhas, vai para a DLQ."
```

## incidente-pagamento.log

{{quiz:c1-incident-1}}

# Arquivo grande vai direto ao S3

- O arquivo não passa pela API: ela autoriza e devolve uma URL pré-assinada curta, e o cliente envia direto ao S3.
- O evento do bucket cai numa fila e um worker processa, então a API fica sem estado, sem heap estourado e sem timeout.
- Crio um cliente do SDK por aplicação, como bean, e a credencial vem da cadeia padrão, nunca do código.

## ideia.md

```md
# Quem assina, quem recebe
- O **S3** (Simple Storage Service, Serviço de Armazenamento Simples) guarda o arquivo. A **API** (Application Programming Interface, Interface de Programação de Aplicações) só assina uma **URL** (Uniform Resource Locator, Localizador Uniforme de Recursos) pré-assinada.
- A URL é uma permissão curta: vale poucos minutos.
- Arquivo grande vai em **multipart**: partes em paralelo e retomada de falha. Alguns **SDKs** (Software Development Kit, Kit de Desenvolvimento de Software) têm gerenciador de transferências; sem ele, você envia as partes.
- **Block Public Access** ligado, sempre: bucket público por engano é vazamento clássico.
- Uma regra de **ciclo de vida** apaga multipart incompleto, que cobra calado.
- Objeto criado vira evento numa fila, e um worker processa.
```

```notes
7 = "O worker é idempotente: o evento pode chegar duas vezes, como no capítulo 1."
```

```panel
kind = "flow"
title = "O caminho do comprovante"
caption = "Com credencial de role, a validade da URL acaba junto com a da sessão."
steps = [
  "cliente pede a URL",
  "API",
  "cliente",
  "S3",
  "fila SQS",
  "worker processa",
]
```

## incidente-upload.log

{{quiz:c2-incident-1}}

## Assinar.java

```java
import java.net.URI;
import java.time.Duration;
import software.amazon.awssdk.auth.credentials.*;
import software.amazon.awssdk.regions.Region;
import software.amazon.awssdk.services.s3.presigner.*;

public class Assinar {
    public static void main(String[] args) {
        // chaves falsas, só para rodar offline
        var chave = AwsBasicCredentials
            .create("AKIAFALSA", "segredo-falso");
        var presigner = S3Presigner.builder()
            .region(Region.EU_WEST_1)
            .credentialsProvider(
                StaticCredentialsProvider
                    .create(chave))
            .build();

        var url = presigner.presignPutObject(r -> r
            .signatureDuration(Duration.ofMinutes(10))
            .putObjectRequest(b -> b
                .bucket("acme-comprovantes")
                .key("pagamentos/p233.pdf")));
        var u = URI.create(url.url().toString());
        p("método", url.httpRequest().method());
        p("host", u.getHost());
        p("caminho", u.getPath());
        p("expira (s)", q(u, "X-Amz-Expires"));
        p("assinados", q(u, "X-Amz-SignedHeaders"));
        p("bytes do arquivo na API", 0);
    }

    static void p(String k, Object v) {
        System.out.println(k + ": " + v);
    }

    static String q(URI u, String nome) {
        for (var s : u.getQuery().split("&"))
            if (s.startsWith(nome + "="))
                return s.substring(nome.length() + 1);
        return "?";
    }
}
```

```output
método: PUT
host: acme-comprovantes.s3.eu-west-1.amazonaws.com
caminho: /pagamentos/p233.pdf
expira (s): 600
assinados: host
bytes do arquivo na API: 0
```

```notes
10 = "Em produção, nada de chave aqui: a cadeia padrão de credenciais acha a task role do ECS (Elastic Container Service, Serviço de Contêineres Elástico)."
12 = "Um por aplicação, como @Bean. Vale para o S3Client: thread-safe, guarda o pool de conexões. Assinar é conta local: não chama a rede."
```

```python name=assinar.py
import hashlib
import hmac
from urllib.parse import parse_qs, quote, urlencode, urlsplit

# chaves falsas, só para rodar offline
CHAVE = "AKIAFALSA"
SEGREDO = "segredo-falso"
REGIAO = "eu-west-1"


def mac(k: bytes, texto: str) -> bytes:
    return hmac.new(k, texto.encode(), hashlib.sha256).digest()


def assinar_put(bucket: str, objeto: str, expira: int,
                agora: str) -> str:
    host = f"{bucket}.s3.{REGIAO}.amazonaws.com"
    path = "/" + quote(objeto)
    escopo = f"{agora[:8]}/{REGIAO}/s3/aws4_request"
    consulta = urlencode({
        "X-Amz-Algorithm": "AWS4-HMAC-SHA256",
        "X-Amz-Credential": f"{CHAVE}/{escopo}",
        "X-Amz-Date": agora,
        "X-Amz-Expires": expira,
        "X-Amz-SignedHeaders": "host",
    }, quote_via=quote, safe="")
    pedido = "\n".join(["PUT", path, consulta, f"host:{host}",
                         "", "host", "UNSIGNED-PAYLOAD"])
    resumo = hashlib.sha256(pedido.encode()).hexdigest()
    a_assinar = "\n".join(
        ["AWS4-HMAC-SHA256", agora, escopo, resumo])
    derivada = f"AWS4{SEGREDO}".encode()
    for parte in (agora[:8], REGIAO, "s3", "aws4_request"):
        derivada = mac(derivada, parte)
    assinatura = mac(derivada, a_assinar).hex()
    return (f"https://{host}{path}?{consulta}"
            f"&X-Amz-Signature={assinatura}")


# data fixa, para a saída se repetir
url = urlsplit(assinar_put(
    "acme-comprovantes", "pagamentos/p233.pdf", 600,
    "20261001T120000Z"))
params = parse_qs(url.query)
print("método: PUT")
print(f"host: {url.netloc}")
print(f"caminho: {url.path}")
print(f"expira (s): {params['X-Amz-Expires'][0]}")
print(f"assinados: {params['X-Amz-SignedHeaders'][0]}")
print("bytes do arquivo na API: 0")
```

```output
método: PUT
host: acme-comprovantes.s3.eu-west-1.amazonaws.com
caminho: /pagamentos/p233.pdf
expira (s): 600
assinados: host
bytes do arquivo na API: 0
```

```notes
6 = "Em produção, nada de chave aqui: o boto3 pega a task role do ECS (Elastic Container Service, Serviço de Contêineres Elástico) pela cadeia padrão."
15 = "Assinatura feita à mão, para ver por dentro; com boto3, use `generate_presigned_url`. É conta local: não chama a rede."
```

```go name=assinar.go
package main

import (
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"net/url"
	"strconv"
	"strings"
	"time"
)

// chaves falsas, só para rodar offline
const chave, segredo = "AKIAFALSA", "segredo-falso"
const regiao = "eu-west-1"

func mac(k []byte, dado string) []byte {
	h := hmac.New(sha256.New, k)
	h.Write([]byte(dado))
	return h.Sum(nil)
}

// assinar monta uma URL do S3 assinada (SigV4), offline
func assinar(metodo, host, caminho string,
	agora time.Time, ttl time.Duration) string {
	dia := agora.Format("20060102")
	hora := agora.Format("20060102T150405Z")
	escopo := dia + "/" + regiao + "/s3/aws4_request"
	q := url.Values{
		"X-Amz-Algorithm":     {"AWS4-HMAC-SHA256"},
		"X-Amz-Credential":    {chave + "/" + escopo},
		"X-Amz-Date":          {hora},
		"X-Amz-Expires":       {strconv.Itoa(int(ttl.Seconds()))},
		"X-Amz-SignedHeaders": {"host"},
	}.Encode() // em ordem de nome, como a assinatura pede
	pedido := strings.Join([]string{metodo, caminho, q,
		"host:" + host + "\n", "host", "UNSIGNED-PAYLOAD"}, "\n")
	soma := sha256.Sum256([]byte(pedido))
	aAssinar := "AWS4-HMAC-SHA256\n" + hora + "\n" + escopo + "\n" +
		hex.EncodeToString(soma[:])
	k := mac([]byte("AWS4"+segredo), dia)
	k = mac(mac(mac(k, regiao), "s3"), "aws4_request")
	return "https://" + host + caminho + "?" + q +
		"&X-Amz-Signature=" + hex.EncodeToString(mac(k, aAssinar))
}

func main() {
	host := "acme-comprovantes.s3." + regiao + ".amazonaws.com"
	assinada := assinar("PUT", host, "/pagamentos/p233.pdf",
		time.Now().UTC(), 10*time.Minute)
	u, err := url.Parse(assinada)
	if err != nil {
		panic(err)
	}
	fmt.Println("método: PUT")
	fmt.Println("host:", u.Host)
	fmt.Println("caminho:", u.Path)
	fmt.Println("expira (s):", u.Query().Get("X-Amz-Expires"))
	fmt.Println("assinados:", u.Query().Get("X-Amz-SignedHeaders"))
	fmt.Println("bytes do arquivo na API:", 0)
}
```

```output
método: PUT
host: acme-comprovantes.s3.eu-west-1.amazonaws.com
caminho: /pagamentos/p233.pdf
expira (s): 600
assinados: host
bytes do arquivo na API: 0
```

```notes
15 = "Em produção, nada de chave aqui: a cadeia padrão de credenciais acha a task role do ECS (Elastic Container Service, Serviço de Contêineres Elástico)."
25 = "Em produção, o aws-sdk-go-v2 faz isso (s3.NewPresignClient): um cliente por aplicação, seguro para uso concorrente. A assinatura é matemática local: não chama a rede."
```

```typescript name=assinar.ts
import { createHash, createHmac } from "node:crypto";

// chaves falsas, só para rodar offline
const CHAVE = "AKIAFALSA";
const SEGREDO = "segredo-falso";
const REGIAO = "eu-west-1";

const mac = (k: string | Buffer, texto: string): Buffer =>
  createHmac("sha256", k).update(texto).digest();

function assinarPut(bucket: string, objeto: string,
                    expira: number, agora: string): string {
  const host = `${bucket}.s3.${REGIAO}.amazonaws.com`;
  const caminho = "/" +
    objeto.split("/").map(encodeURIComponent).join("/");
  const escopo = `${agora.slice(0, 8)}/${REGIAO}/s3/aws4_request`;
  const consulta = new URLSearchParams({
    "X-Amz-Algorithm": "AWS4-HMAC-SHA256",
    "X-Amz-Credential": `${CHAVE}/${escopo}`,
    "X-Amz-Date": agora,
    "X-Amz-Expires": String(expira),
    "X-Amz-SignedHeaders": "host",
  }).toString();
  const pedido = ["PUT", caminho, consulta, `host:${host}`,
    "", "host", "UNSIGNED-PAYLOAD"].join("\n");
  const resumo = createHash("sha256").update(pedido)
    .digest("hex");
  const aAssinar = ["AWS4-HMAC-SHA256", agora, escopo, resumo]
    .join("\n");
  let derivada: string | Buffer = `AWS4${SEGREDO}`;
  for (const parte of
    [agora.slice(0, 8), REGIAO, "s3", "aws4_request"]) {
    derivada = mac(derivada, parte);
  }
  const assinatura = mac(derivada, aAssinar).toString("hex");
  return `https://${host}${caminho}?${consulta}` +
    `&X-Amz-Signature=${assinatura}`;
}

// data fixa, para a saída se repetir
const url = new URL(assinarPut(
  "acme-comprovantes", "pagamentos/p233.pdf", 600,
  "20261001T120000Z"));
console.log("método: PUT");
console.log(`host: ${url.host}`);
console.log(`caminho: ${url.pathname}`);
console.log("expira (s): " +
  url.searchParams.get("X-Amz-Expires"));
console.log("assinados: " +
  url.searchParams.get("X-Amz-SignedHeaders"));
console.log("bytes do arquivo na API: 0");
```

```output
método: PUT
host: acme-comprovantes.s3.eu-west-1.amazonaws.com
caminho: /pagamentos/p233.pdf
expira (s): 600
assinados: host
bytes do arquivo na API: 0
```

```notes
5 = "Código de produção não guarda chaves: a cadeia de credenciais padrão do SDK usa a role da task do ECS (Elastic Container Service)."
41 = "SDK v3: o getSignedUrl recebe um S3Client e assina localmente."
```

```kotlin name=assinar.kt
import java.net.URI
import java.net.URLEncoder
import java.security.MessageDigest
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec

// chaves falsas, só para rodar offline
const val CHAVE = "AKIAFALSA"
const val SEGREDO = "segredo-falso"
const val REGIAO = "eu-west-1"

fun mac(k: ByteArray, texto: String): ByteArray =
    Mac.getInstance("HmacSHA256").run {
        init(SecretKeySpec(k, algorithm))
        doFinal(texto.toByteArray())
    }

fun cod(s: String): String = URLEncoder.encode(s, "UTF-8")

fun assinarPut(bucket: String, objeto: String,
               expira: Int, agora: String): String {
    val host = "$bucket.s3.$REGIAO.amazonaws.com"
    val dia = agora.take(8)
    val escopo = "$dia/$REGIAO/s3/aws4_request"
    val consulta = listOf(
        "X-Amz-Algorithm" to "AWS4-HMAC-SHA256",
        "X-Amz-Credential" to "$CHAVE/$escopo",
        "X-Amz-Date" to agora,
        "X-Amz-Expires" to "$expira",
        "X-Amz-SignedHeaders" to "host",
    ).joinToString("&") { (k, v) -> "$k=${cod(v)}" }
    val pedido = listOf("PUT", "/$objeto", consulta,
        "host:$host", "", "host", "UNSIGNED-PAYLOAD")
        .joinToString("\n")
    val resumo = MessageDigest.getInstance("SHA-256")
        .digest(pedido.toByteArray()).toHexString()
    val aAssinar = "AWS4-HMAC-SHA256\n$agora\n$escopo\n$resumo"
    val derivada = listOf(dia, REGIAO, "s3", "aws4_request")
        .fold("AWS4$SEGREDO".toByteArray(), ::mac)
    val assinatura = mac(derivada, aAssinar).toHexString()
    return "https://$host/$objeto?$consulta" +
        "&X-Amz-Signature=$assinatura"
}

fun main() {
    // data fixa, para a saída se repetir
    val url = URI(assinarPut("acme-comprovantes",
        "pagamentos/p233.pdf", 600, "20261001T120000Z"))
    val params = url.query.split("&").associate {
        it.substringBefore("=") to it.substringAfter("=")
    }
    println("método: PUT")
    println("host: ${url.host}")
    println("caminho: ${url.path}")
    println("expira (s): ${params["X-Amz-Expires"]}")
    println("assinados: ${params["X-Amz-SignedHeaders"]}")
    println("bytes do arquivo na API: 0")
}
```

```output
método: PUT
host: acme-comprovantes.s3.eu-west-1.amazonaws.com
caminho: /pagamentos/p233.pdf
expira (s): 600
assinados: host
bytes do arquivo na API: 0
```

```notes
8 = "Em produção, nada de chave aqui: sem `credentialsProvider`, o SDK acha a task role do ECS (Elastic Container Service, Serviço de Contêineres Elástico)."
41 = "Assinatura V4 à mão com o JDK, para ver por dentro; num serviço, use o `presignPutObject` do SDK da AWS para Kotlin, no seu único `S3Client`. Conta local: sem rede."
```

```csharp name=Assinar.cs
using System.Security.Cryptography;
using System.Text;

// chaves falsas, só para rodar offline
const string ChaveDeAcesso = "AKIAFAKE", Segredo = "fake-secret";
const string Regiao = "eu-west-1";

var url = new Uri(Assinar("PUT",
    $"acme-comprovantes.s3.{Regiao}.amazonaws.com",
    "/pagamentos/p233.pdf",
    new DateTime(2026, 10, 1, 12, 0, 0, DateTimeKind.Utc),
    TimeSpan.FromMinutes(10)));

var consulta = url.Query.TrimStart('?').Split('&')
    .Select(par => par.Split('='))
    .ToDictionary(kv => kv[0], kv => kv[1]);
Console.WriteLine("método: PUT");
Console.WriteLine($"host: {url.Host}");
Console.WriteLine($"caminho: {url.AbsolutePath}");
Console.WriteLine($"expira (s): {consulta["X-Amz-Expires"]}");
Console.WriteLine($"assinados: {consulta["X-Amz-SignedHeaders"]}");
Console.WriteLine("bytes do arquivo na API: 0");

// Signature Version 4 na query string
static string Assinar(string metodo, string host,
    string caminho, DateTime agora, TimeSpan validade)
{
    var carimbo = agora.ToString("yyyyMMdd'T'HHmmss'Z'");
    var dia = carimbo[..8];
    var escopo = $"{dia}/{Regiao}/s3/aws4_request";
    var consulta = "X-Amz-Algorithm=AWS4-HMAC-SHA256"
        + "&X-Amz-Credential="
        + Uri.EscapeDataString($"{ChaveDeAcesso}/{escopo}")
        + $"&X-Amz-Date={carimbo}"
        + $"&X-Amz-Expires={(int)validade.TotalSeconds}"
        + "&X-Amz-SignedHeaders=host";
    var pedido = $"{metodo}\n{caminho}\n{consulta}\n"
        + $"host:{host}\n\nhost\nUNSIGNED-PAYLOAD";
    var aAssinar = $"AWS4-HMAC-SHA256\n{carimbo}\n{escopo}\n"
        + Hex(SHA256.HashData(Encoding.UTF8.GetBytes(pedido)));
    var chave = Encoding.UTF8.GetBytes("AWS4" + Segredo);
    foreach (var parte in (string[])
        [dia, Regiao, "s3", "aws4_request"])
        chave = Hmac(chave, parte);
    var assinatura = Hex(Hmac(chave, aAssinar));
    return $"https://{host}{caminho}?{consulta}"
        + $"&X-Amz-Signature={assinatura}";
}

static byte[] Hmac(byte[] chave, string dados) =>
    HMACSHA256.HashData(chave, Encoding.UTF8.GetBytes(dados));

static string Hex(byte[] bytes) =>
    Convert.ToHexStringLower(bytes);
```

```output
método: PUT
host: acme-comprovantes.s3.eu-west-1.amazonaws.com
caminho: /pagamentos/p233.pdf
expira (s): 600
assinados: host
bytes do arquivo na API: 0
```

```notes
5 = "Em produção, nada de chave aqui: o `AmazonS3Client` sem argumentos acha a task role do ECS (Elastic Container Service, Serviço de Contêineres Elástico) pela cadeia padrão de credenciais."
25 = "Assinado à mão para ver por dentro; num serviço, chame `GetPreSignedURL` no seu único `IAmazonS3`. Conta local: sem rede."
```

```ruby name=assinar.rb
require "openssl"
require "uri"

# chaves falsas, só para rodar offline
CHAVE = "AKIAFALSA".freeze
SEGREDO = "segredo-falso".freeze
REGIAO = "eu-west-1".freeze

def mac(chave, texto) = OpenSSL::HMAC.digest("SHA256", chave, texto)

def consulta_para(escopo, validade, agora)
  URI.encode_www_form(
    "X-Amz-Algorithm" => "AWS4-HMAC-SHA256",
    "X-Amz-Credential" => "#{CHAVE}/#{escopo}",
    "X-Amz-Date" => agora,
    "X-Amz-Expires" => validade,
    "X-Amz-SignedHeaders" => "host"
  )
end

def assinatura(escopo, agora, pedido)
  resumo = OpenSSL::Digest::SHA256.hexdigest(pedido)
  a_assinar = ["AWS4-HMAC-SHA256", agora, escopo, resumo].join("\n")
  do_dia = escopo.split("/").reduce("AWS4#{SEGREDO}") do |chave, parte|
    mac(chave, parte)
  end
  OpenSSL::HMAC.hexdigest("SHA256", do_dia, a_assinar)
end

def assinar_put(bucket:, objeto:, validade:, agora:)
  host = "#{bucket}.s3.#{REGIAO}.amazonaws.com"
  escopo = "#{agora[0, 8]}/#{REGIAO}/s3/aws4_request"
  consulta = consulta_para(escopo, validade, agora)
  pedido = ["PUT", "/#{objeto}", consulta, "host:#{host}", "",
            "host", "UNSIGNED-PAYLOAD"].join("\n")
  prova = assinatura(escopo, agora, pedido)
  URI("https://#{host}/#{objeto}?#{consulta}&X-Amz-Signature=#{prova}")
end

# data fixa, para a saída se repetir
url = assinar_put(bucket: "acme-comprovantes", objeto: "pagamentos/p233.pdf",
                  validade: 600, agora: "20261001T120000Z")
params = URI.decode_www_form(url.query).to_h
puts "método: PUT"
puts "host: #{url.host}"
puts "caminho: #{url.path}"
puts "expira (s): #{params["X-Amz-Expires"]}"
puts "assinados: #{params["X-Amz-SignedHeaders"]}"
puts "bytes do arquivo na API: 0"
```

```output
método: PUT
host: acme-comprovantes.s3.eu-west-1.amazonaws.com
caminho: /pagamentos/p233.pdf
expira (s): 600
assinados: host
bytes do arquivo na API: 0
```

```notes
5 = "Em produção, nada de chave aqui: a cadeia padrão de credenciais acha a task role do ECS (Elastic Container Service, Serviço de Contêineres Elástico)."
30 = "À mão só para mostrar: use `Aws::S3::Presigner`."
```

```panel
kind = "table"
track = "java"
title = "No Spring Boot (Spring Cloud AWS 3.x)"
header = ["Preciso de", "Uso"]
rows = [
  ["URL pré-assinada", "`S3Template.createSignedPutURL`"],
  ["fila", "`SqsTemplate` e `@SqsListener`"],
  ["tópico", "`SnsTemplate`"],
  ["segredo como propriedade", "`spring.config.import: aws-secretsmanager:/prod/pagamentos/db`"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# DynamoDB: a tabela nasce das perguntas

- No DynamoDB começo pelos padrões de acesso: cada um vira uma Query com uma PK e uma faixa de SK.
- A PK escolhe a partição por hash; a SK ordena os itens dela e permite faixa e prefixo.
- Scan lê e cobra a tabela toda. Padrão novo ganha um GSI, e consulta ad hoc ou join é caso de banco relacional.

## ideia.md

```md
# Etiqueta, gaveta e folha
- O **DynamoDB** é um arquivo de pastas suspensas. A **PK** (Partition Key, Chave de Partição) é a etiqueta: por hash, escolhe a gaveta.
- A **SK** (Sort Key, Chave de Ordenação) mantém as folhas da pasta em ordem.
- **Query** abre uma pasta e lê um trecho seguido. **Scan** lê o arquivo todo.
- Primeiro liste os padrões de acesso; depois desenhe as chaves.
- Padrão que a chave não cobre ganha um **GSI** (Global Secondary Index, Índice Secundário Global).
- Relatório, filtro livre e join: banco relacional.
```

```notes
2 = "Cada partição aguenta cerca de 1.000 escritas/s (itens de até 1 KB), por maior que seja a tabela. Tráfego concentrado numa PK pode bater nesse limite e ser rejeitado."
6 = "Outra PK e SK sobre os mesmos itens, atualizada de forma assíncrona: a leitura nele pode vir atrasada."
```

```panel
kind = "table"
title = "Do padrão de acesso à chave"
caption = "Item de no máximo 400 KB."
header = ["Padrão de acesso", "Chave"]
rows = [
  ["pedidos do cliente em outubro", "PK `CLIENTE#42`, SK entre `PEDIDO#2026-10` e `PEDIDO#2026-10~`"],
  ["perfil e pedidos numa ida", "PK `CLIENTE#42`, entidades por prefixo na mesma tabela"],
  ["pendentes do dia", "GSI com PK `STATUS#PENDENTE`"],
]
```

## Tabela.java

```java
import java.util.*;

public class Tabela {
    // PK -> (SK em ordem -> valor)
    static Map<String, TreeMap<String, String>> t =
        new HashMap<>();

    static void put(String pk, String sk, String v) {
        t.computeIfAbsent(pk, k -> new TreeMap<>())
            .put(sk, v);
    }

    public static void main(String[] args) {
        String pk = "CLIENTE#42";
        put(pk, "PERFIL", "Ana");
        put(pk, "PEDIDO#2026-09-12", "39,90");
        put(pk, "PEDIDO#2026-10-01", "120,00");
        put(pk, "PEDIDO#2026-10-15", "15,50");
        put(pk, "PEDIDO#2026-11-02", "42,00");
        for (int c = 1; c <= 2000; c++)
            put("CLIENTE#" + (1000 + c),
                "PEDIDO#2026-10-05", "10,00");

        // Query: uma PK e uma faixa de SK
        var outubro = t.get(pk).subMap(
            "PEDIDO#2026-10", "PEDIDO#2026-11");
        System.out.println("Query: " + outubro);
        System.out.println("itens lidos: "
            + outubro.size());

        // Scan: lê a tabela toda e filtra depois
        int lidos = t.values().stream()
            .mapToInt(Map::size).sum();
        System.out.println("Scan leria: " + lidos);
    }
}
```

```output
Query: {PEDIDO#2026-10-01=120,00, PEDIDO#2026-10-15=15,50}
itens lidos: 2
Scan leria: 2005
```

```notes
25 = "Isto é a Query: uma PK e uma faixa de SK. Lê só o que devolve."
32 = "O filtro do Scan vem depois da leitura: você paga os 2.005 itens."
```

```python name=tabela.py
from bisect import bisect_left, insort

# PK -> lista de (SK, valor), mantida na ordem da SK
tabela: dict = {}


def gravar(pk: str, sk: str, valor: str) -> None:
    insort(tabela.setdefault(pk, []), (sk, valor))


def query(pk: str, de: str, ate: str) -> list:
    itens = tabela[pk]
    inicio = bisect_left(itens, (de,))
    fim = bisect_left(itens, (ate,))
    return itens[inicio:fim]


pk = "CLIENTE#42"
gravar(pk, "PERFIL", "Ana")
gravar(pk, "PEDIDO#2026-09-12", "39,90")
gravar(pk, "PEDIDO#2026-10-01", "120,00")
gravar(pk, "PEDIDO#2026-10-15", "15,50")
gravar(pk, "PEDIDO#2026-11-02", "42,00")
for c in range(1, 2001):
    gravar(f"CLIENTE#{1000 + c}", "PEDIDO#2026-10-05", "10,00")

# Query: uma PK e uma faixa de SK
outubro = query(pk, "PEDIDO#2026-10", "PEDIDO#2026-11")
print(f"Query: {dict(outubro)}")
print(f"itens lidos: {len(outubro)}")

# Scan: lê a tabela inteira e filtra depois
lidos = sum(len(itens) for itens in tabela.values())
print(f"Scan leria: {lidos}")
```

```output
Query: {'PEDIDO#2026-10-01': '120,00', 'PEDIDO#2026-10-15': '15,50'}
itens lidos: 2
Scan leria: 2005
```

```notes
28 = "Isto é a Query: uma PK e uma faixa de SK. Lê só o que devolve."
33 = "O filtro do Scan vem depois da leitura: você paga os 2.005 itens."
```

```go name=tabela.go
package main

import (
	"cmp"
	"fmt"
	"slices"
)

type Item struct{ SK, Valor string }

// PK -> itens mantidos em ordem de SK
var tabela = map[string][]Item{}

func posicao(itens []Item, sk string) int {
	i, _ := slices.BinarySearchFunc(itens, sk,
		func(it Item, sk string) int { return cmp.Compare(it.SK, sk) })
	return i
}

func put(pk, sk, valor string) {
	itens := tabela[pk]
	i := posicao(itens, sk)
	tabela[pk] = slices.Insert(itens, i, Item{sk, valor})
}

func main() {
	pk := "CLIENTE#42"
	put(pk, "PERFIL", "Ana")
	put(pk, "PEDIDO#2026-09-12", "39,90")
	put(pk, "PEDIDO#2026-10-01", "120,00")
	put(pk, "PEDIDO#2026-10-15", "15,50")
	put(pk, "PEDIDO#2026-11-02", "42,00")
	for c := range 2000 {
		put(fmt.Sprintf("CLIENTE#%d", 1001+c),
			"PEDIDO#2026-10-05", "10,00")
	}

	// Query: uma PK e uma faixa de SK
	itens := tabela[pk]
	outubro := itens[posicao(itens, "PEDIDO#2026-10"):posicao(itens,
		"PEDIDO#2026-11")]
	fmt.Println("Query:", outubro)
	fmt.Println("itens lidos:", len(outubro))

	// Scan: lê a tabela toda e filtra depois
	lidos := 0
	for _, todos := range tabela {
		lidos += len(todos)
	}
	fmt.Println("Scan leria:", lidos)
}
```

```output
Query: [{PEDIDO#2026-10-01 120,00} {PEDIDO#2026-10-15 15,50}]
itens lidos: 2
Scan leria: 2005
```

```notes
40 = "Isto é a Query: uma PK e uma faixa de SK. Lê só o que devolve."
46 = "O filtro do Scan vem depois da leitura: você paga os 2.005 itens."
```

```typescript name=tabela.ts
// PK -> pares [SK, valor], mantidos na ordem da SK
const tabela = new Map<string, [string, string][]>();

function gravar(pk: string, sk: string, valor: string): void {
  const itens = tabela.get(pk) ?? [];
  const pos = itens.findIndex(([outra]) => outra > sk);
  itens.splice(pos < 0 ? itens.length : pos, 0, [sk, valor]);
  tabela.set(pk, itens);
}

function query(pk: string, de: string, ate: string) {
  const itens = tabela.get(pk)!;
  const inicio = itens.findIndex(([sk]) => sk >= de);
  if (inicio < 0) return [];
  const fim = itens.findIndex(([sk]) => sk >= ate);
  return itens.slice(inicio, fim < 0 ? itens.length : fim);
}

const pk = "CLIENTE#42";
gravar(pk, "PERFIL", "Ana");
gravar(pk, "PEDIDO#2026-09-12", "39,90");
gravar(pk, "PEDIDO#2026-10-01", "120,00");
gravar(pk, "PEDIDO#2026-10-15", "15,50");
gravar(pk, "PEDIDO#2026-11-02", "42,00");
for (let c = 1; c <= 2000; c++) {
  gravar(`CLIENTE#${1000 + c}`, "PEDIDO#2026-10-05", "10,00");
}

// Query: uma PK e uma faixa de SK
const outubro = query(pk, "PEDIDO#2026-10", "PEDIDO#2026-11");
console.log("Query:", Object.fromEntries(outubro));
console.log(`itens lidos: ${outubro.length}`);

// Scan: lê a tabela inteira e filtra depois
const lidos = [...tabela.values()]
  .reduce((total, itens) => total + itens.length, 0);
console.log(`Scan leria: ${lidos}`);
```

```output
Query: { 'PEDIDO#2026-10-01': '120,00', 'PEDIDO#2026-10-15': '15,50' }
itens lidos: 2
Scan leria: 2005
```

```notes
30 = "Este é o Query: uma PK e uma faixa de SK. Ele lê só o que devolve."
35 = "O Scan filtra depois de ler: os 2.005 itens entram na conta."
```

```kotlin name=tabela.kt
import java.util.TreeMap

// PK -> (SK em ordem -> valor)
val tabela = HashMap<String, TreeMap<String, String>>()

fun put(pk: String, sk: String, v: String) {
    tabela.getOrPut(pk) { TreeMap() }[sk] = v
}

fun main() {
    val pk = "CLIENTE#42"
    put(pk, "PERFIL", "Ana")
    put(pk, "PEDIDO#2026-09-12", "39,90")
    put(pk, "PEDIDO#2026-10-01", "120,00")
    put(pk, "PEDIDO#2026-10-15", "15,50")
    put(pk, "PEDIDO#2026-11-02", "42,00")
    for (c in 1..2000)
        put("CLIENTE#${1000 + c}",
            "PEDIDO#2026-10-05", "10,00")

    // Query: uma PK e uma faixa de SK
    val outubro = tabela.getValue(pk)
        .subMap("PEDIDO#2026-10", "PEDIDO#2026-11")
    println("Query: $outubro")
    println("itens lidos: ${outubro.size}")

    // Scan: lê a tabela toda e filtra depois
    val lidos = tabela.values.sumOf { it.size }
    println("Scan leria: $lidos")
}
```

```output
Query: {PEDIDO#2026-10-01=120,00, PEDIDO#2026-10-15=15,50}
itens lidos: 2
Scan leria: 2005
```

```notes
22 = "Isto é a Query: uma PK e uma faixa de SK. Lê só o que devolve."
28 = "O filtro do Scan vem depois da leitura: você paga os 2.005 itens."
```

```csharp name=Tabela.cs
// PK -> itens mantidos na ordem da SK
var tabela = new Dictionary<string, SortedSet<Item>>();
var porSk = Comparer<Item>.Create(
    (a, b) => string.CompareOrdinal(a.Sk, b.Sk));

var cliente = "CLIENTE#42";
Gravar(cliente, "PERFIL", "Ana");
Gravar(cliente, "PEDIDO#2026-09-12", "39,90");
Gravar(cliente, "PEDIDO#2026-10-01", "120,00");
Gravar(cliente, "PEDIDO#2026-10-15", "15,50");
Gravar(cliente, "PEDIDO#2026-11-02", "42,00");
for (var c = 1; c <= 2000; c++)
    Gravar($"CLIENTE#{1000 + c}", "PEDIDO#2026-10-05", "10,00");

// Query: uma PK e uma faixa de SK
var outubro = tabela[cliente].GetViewBetween(
    new("PEDIDO#2026-10", ""), new("PEDIDO#2026-11", ""));
var achados = outubro.Select(i => $"{i.Sk}={i.Valor}");
Console.WriteLine($"Query: {{{string.Join(", ", achados)}}}");
Console.WriteLine($"itens lidos: {outubro.Count}");

// Scan: lê a tabela inteira e filtra depois
var lidos = tabela.Values.Sum(pasta => pasta.Count);
Console.WriteLine($"Scan leria: {lidos}");

void Gravar(string pk, string sk, string valor)
{
    if (!tabela.TryGetValue(pk, out var pasta))
        tabela[pk] = pasta = new(porSk);
    pasta.Add(new(sk, valor));
}

record Item(string Sk, string Valor);
```

```output
Query: {PEDIDO#2026-10-01=120,00, PEDIDO#2026-10-15=15,50}
itens lidos: 2
Scan leria: 2005
```

```notes
16 = "Isto é a Query: uma PK e uma faixa de SK. Lê só o que devolve."
23 = "O filtro do Scan vem depois da leitura: você paga os 2.005 itens."
```

```ruby name=tabela.rb
# PK -> pares [SK, valor], mantidos em ordem de SK
TABELA = Hash.new { |tabela, pk| tabela[pk] = [] }

def posicao(itens, ordem)
  itens.bsearch_index { |chave, _| chave >= ordem } || itens.size
end

def gravar(particao, ordem, valor)
  itens = TABELA[particao]
  itens.insert(posicao(itens, ordem), [ordem, valor])
end

def consultar(particao, inicio, fim)
  itens = TABELA.fetch(particao)
  itens[posicao(itens, inicio)...posicao(itens, fim)]
end

pk = "CLIENTE#42"
gravar(pk, "PERFIL", "Ana")
gravar(pk, "PEDIDO#2026-09-12", "39,90")
gravar(pk, "PEDIDO#2026-10-01", "120,00")
gravar(pk, "PEDIDO#2026-10-15", "15,50")
gravar(pk, "PEDIDO#2026-11-02", "42,00")
1.upto(2000) do |c|
  gravar("CLIENTE#{1000 + c}", "PEDIDO#2026-10-05", "10,00")
end

# Query: uma PK e uma faixa de SK
outubro = consultar(pk, "PEDIDO#2026-10", "PEDIDO#2026-11")
puts "Query: #{outubro.to_h}"
puts "itens lidos: #{outubro.size}"

# Scan: lê a tabela inteira e filtra depois
puts "Scan leria: #{TABELA.values.sum(&:size)}"
```

```output
Query: {"PEDIDO#2026-10-01" => "120,00", "PEDIDO#2026-10-15" => "15,50"}
itens lidos: 2
Scan leria: 2005
```

```notes
29 = "Isto é a Query: uma PK e uma faixa de SK. Lê só o que devolve."
34 = "O filtro do Scan vem depois da leitura: você paga os 2.005 itens."
```

```cpp name=tabela.cpp
#include <cstddef>
#include <map>
#include <print>
#include <string>

// PK -> (SK em ordem -> valor)
std::map<std::string, std::map<std::string, std::string>> tabela;

void gravar(const std::string& pk, const std::string& sk, const std::string& valor) {
    tabela[pk][sk] = valor;
}

int main() {
    const std::string pk = "CLIENTE#42";
    gravar(pk, "PERFIL", "Ana");
    gravar(pk, "PEDIDO#2026-09-12", "39,90");
    gravar(pk, "PEDIDO#2026-10-01", "120,00");
    gravar(pk, "PEDIDO#2026-10-15", "15,50");
    gravar(pk, "PEDIDO#2026-11-02", "42,00");
    for (int c = 1; c <= 2000; c++) {
        auto outro = "CLIENTE#" + std::to_string(1000 + c);
        gravar(outro, "PEDIDO#2026-10-05", "10,00");
    }

    // Query: uma PK e uma faixa de SK
    const auto& pedidos = tabela.at(pk);
    auto fim = pedidos.lower_bound("PEDIDO#2026-11");
    int lidos = 0;
    for (auto it = pedidos.lower_bound("PEDIDO#2026-10"); it != fim; ++it) {
        std::println("Query: {} = {}", it->first, it->second);
        lidos++;
    }
    std::println("itens lidos: {}", lidos);

    // Scan: le a tabela toda e filtra depois
    std::size_t varridos = 0;
    for (const auto& [chave, itens] : tabela) {
        varridos += itens.size();
    }
    std::println("Scan leria: {}", varridos);
}
```

```output
Query: PEDIDO#2026-10-01 = 120,00
Query: PEDIDO#2026-10-15 = 15,50
itens lidos: 2
Scan leria: 2005
```

```notes
10 = "`std::map` mantém as chaves em ordem, como a sort key dentro de uma partição. `[]` cria a entrada que falta."
29 = "Isto é a Query: uma PK e uma faixa de SK. `lower_bound` pula direto para o começo da faixa."
38 = "O filtro do Scan vem depois da leitura: você paga os 2.005 itens."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Chave quente: tabela ociosa que rejeita

- Cada partição aguenta cerca de 1.000 escritas e 3.000 leituras por segundo, seja qual for a capacidade da tabela. Uma PK quente pode bater nesse teto.
- Acho a chave com o CloudWatch Contributor Insights, que mostra as PKs mais acessadas e as mais rejeitadas.
- Corrijo com sufixo na PK, pagando N Queries na leitura, ou com PK de alta cardinalidade e GSI. On-demand não resolve chave quente.

## incidente-throttling.log

{{quiz:c4-incident-1}}

## Particoes.java

```java
import java.util.*;
import java.util.function.*;

public class Particoes {
    static final int N = 10, LIMITE = 1000;

    static int particao(String pk) {
        return Math.floorMod(
            pk.hashCode() * 0x9E3779B1, N);
    }

    static char barra(int x) {
        if (x > LIMITE) return '█';
        if (x > LIMITE / 2) return '▆';
        return x > 0 ? '▂' : '·';
    }

    // 5.000 escritas/s; cada chave cai numa partição
    static void carga(String nome,
                      Supplier<String> chave) {
        int[] p = new int[N];
        var b = new StringBuilder();
        for (int i = 0; i < 5000; i++)
            p[particao(chave.get())]++;
        int rej = 0;
        for (int x : p) {
            rej += Math.max(0, x - LIMITE);
            b.append(barra(x));
        }
        System.out.printf("%-26s %s  rejeitadas %4d%n",
            nome, b, rej);
    }

    public static void main(String[] args) {
        var r = new Random(1);
        // 200 lojas; a loja-1 tem 40% do tráfego
        Supplier<String> loja = () ->
            r.nextDouble() < 0.4 ? "loja-1"
                : "loja-" + (2 + r.nextInt(199));
        carga("PK = data", () -> "2026-10-29");
        carga("PK = lojaId", loja);
        carga("PK = lojaId + sufixo 0..9",
            () -> loja.get() + "#" + r.nextInt(10));
        carga("PK = pedidoId (UUID)", () ->
            new UUID(r.nextLong(), r.nextLong())
                .toString());
    }
}
```

```output
PK = data                  ····█·····  rejeitadas 4000
PK = lojaId                ▂▂▂▂█▂▂▂▂▂  rejeitadas 1287
PK = lojaId + sufixo 0..9  ▂▂▂▂▆▆▆▆▂▆  rejeitadas    0
PK = pedidoId (UUID)       ▂▂▆▆▂▆▂▂▆▂  rejeitadas    0
```

```notes
40 = "Todas as escritas do dia na mesma chave: 80% rejeitadas."
43 = "Aqui o sufixo é sorteado. Calcule-o de algo do item, como o id do pedido, para saber onde cada um está."
45 = "Espalha bem, mas só responde \"o pedido X\"."
```

```python name=particoes.py
import hashlib
import random
import uuid

N, LIMITE = 10, 1000


def particao(pk: str) -> int:
    resumo = hashlib.md5(pk.encode()).digest()
    return int.from_bytes(resumo) % N


def barra(x: int) -> str:
    if x > LIMITE:
        return "█"
    if x > LIMITE / 2:
        return "▆"
    return "▂" if x > 0 else "·"


# 5.000 escritas/s; cada chave cai numa partição
def carga(nome: str, chave) -> None:
    escritas = [0] * N
    for _ in range(5000):
        escritas[particao(chave())] += 1
    rejeitadas = sum(max(0, x - LIMITE) for x in escritas)
    barras = "".join(map(barra, escritas))
    print(f"{nome:<26} {barras}  rejeitadas {rejeitadas:4}")


rng = random.Random(1)


# 200 lojas; a loja-1 tem 40% do tráfego
def loja() -> str:
    if rng.random() < 0.4:
        return "loja-1"
    return f"loja-{rng.randint(2, 200)}"


carga("PK = data", lambda: "2026-10-29")
carga("PK = lojaId", loja)
carga("PK = lojaId + sufixo 0..9",
      lambda: f"{loja()}#{rng.randrange(10)}")
carga("PK = pedidoId (UUID)",
      lambda: str(uuid.UUID(int=rng.getrandbits(128))))
```

```output
PK = data                  ·········█  rejeitadas 4000
PK = lojaId                ▂█▂▂▂▂▂▂▂▂  rejeitadas 1379
PK = lojaId + sufixo 0..9  ▂▆▆▆▂▆▂▂▂▆  rejeitadas    0
PK = pedidoId (UUID)       ▂▆▂▆▆▂▂▆▆▂  rejeitadas    0
```

```notes
41 = "Todas as escritas do dia na mesma chave: 80% rejeitadas."
44 = "Aqui o sufixo é sorteado. Calcule-o de algo do item, como o id do pedido, para saber onde cada um está."
45 = "Espalha bem, mas só responde \"o pedido X\"."
```

```go name=particoes.go
package main

import (
	"encoding/binary"
	"fmt"
	"hash/crc32"
	"math/rand/v2"
	"strconv"
	"strings"
	"uuid"
)

const n, limite = 10, 1000

func particao(pk string) int {
	return int(crc32.ChecksumIEEE([]byte(pk)) % n)
}

func barra(x int) string {
	switch {
	case x > limite:
		return "█"
	case x > limite/2:
		return "▆"
	case x > 0:
		return "▂"
	}
	return "·"
}

// 5.000 escritas/s; cada chave cai numa partição
func carga(nome string, chave func() string) {
	var p [n]int
	for range 5000 {
		p[particao(chave())]++
	}
	rej := 0
	var b strings.Builder
	for _, x := range p {
		rej += max(0, x-limite)
		b.WriteString(barra(x))
	}
	fmt.Printf("%-26s %s  rejeitadas %4d\n", nome, b.String(), rej)
}

func main() {
	r := rand.New(rand.NewPCG(1, 2))
	// 200 lojas; a loja-1 tem 40% do tráfego
	loja := func() string {
		if r.Float64() < 0.4 {
			return "loja-1"
		}
		return "loja-" + strconv.Itoa(2+r.IntN(199))
	}
	carga("PK = data", func() string { return "2026-10-29" })
	carga("PK = lojaId", loja)
	carga("PK = lojaId + sufixo 0..9",
		func() string { return loja() + "#" + strconv.Itoa(r.IntN(10)) })
	carga("PK = pedidoId (UUID)", func() string {
		var id uuid.UUID
		binary.BigEndian.PutUint64(id[:8], r.Uint64())
		binary.BigEndian.PutUint64(id[8:], r.Uint64())
		return id.String()
	})
}
```

```output
PK = data                  ········█·  rejeitadas 4000
PK = lojaId                ▂█▂▂▂▂▂▂▂▂  rejeitadas 1357
PK = lojaId + sufixo 0..9  ▂▂▆▆▂▂▂▂▆▆  rejeitadas    0
PK = pedidoId (UUID)       ▂▆▂▂▆▂▆▂▂▆  rejeitadas    0
```

```notes
55 = "Todas as escritas do dia na mesma chave: 80% rejeitadas."
58 = "Aqui o sufixo é sorteado. Calcule-o de algo do item, como o id do pedido, para saber onde cada um está."
59 = "Espalha bem, mas só responde \"o pedido X\"."
```

```typescript name=particoes.ts
const N = 10;
const LIMITE = 1000;

// o hash FNV-1a da PK escolhe a partição
function particao(pk: string): number {
  let hash = 0x811c9dc5;
  for (const letra of pk) {
    hash = Math.imul(hash ^ letra.codePointAt(0)!, 0x01000193);
  }
  return (hash >>> 0) % N;
}

function barra(x: number): string {
  if (x > LIMITE) return "█";
  if (x > LIMITE / 2) return "▆";
  return x > 0 ? "▂" : "·";
}

// gerador com semente (mulberry32), para a saída se repetir
let semente = 1;
function sortear(): number {
  let t = (semente += 0x6d2b79f5);
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}
const abaixo = (n: number) => Math.floor(sortear() * n);
const hex = () => abaixo(2 ** 32).toString(16).padStart(8, "0");

// 5.000 escritas/s; cada chave cai numa partição
function carga(nome: string, chave: () => string): void {
  const escritas: number[] = Array.from({ length: N }, () => 0);
  for (let i = 0; i < 5000; i++) escritas[particao(chave())]++;
  const rejeitadas = escritas.reduce(
    (total, x) => total + Math.max(0, x - LIMITE), 0);
  const barras = escritas.map(barra).join("");
  console.log(`${nome.padEnd(26)} ${barras}` +
    `  rejeitadas ${String(rejeitadas).padStart(4)}`);
}

// 200 lojas; a loja-1 tem 40% do tráfego
const loja = () =>
  sortear() < 0.4 ? "loja-1" : `loja-${2 + abaixo(199)}`;

carga("PK = data", () => "2026-10-29");
carga("PK = lojaId", loja);
carga("PK = lojaId + sufixo 0..9",
  () => `${loja()}#${abaixo(10)}`);
carga("PK = pedidoId (sorteado)", () => hex() + hex());
```

```output
PK = data                  ·······█··  rejeitadas 4000
PK = lojaId                ▂▂▂▂▂▂▂▂▂█  rejeitadas 1331
PK = lojaId + sufixo 0..9  ▆▆▆▂▂▆▆▂▆▂  rejeitadas    0
PK = pedidoId (sorteado)   ▆▆▂▆▆▂▂▂▂▆  rejeitadas    0
```

```notes
45 = "Todas as escritas do dia caem numa só chave: 80% rejeitadas."
48 = "Aqui o sufixo é sorteado. Calcule-o de um campo do item, como o id do pedido, para saber onde cada um foi parar."
49 = "Espalha bem, mas só responde à pergunta \"pedido X\"."
```

```kotlin name=particoes.kt
import java.util.Random
import java.util.UUID

const val N = 10
const val LIMITE = 1000

fun particao(pk: String) =
    (pk.hashCode() * 0x9E3779B1.toInt()).mod(N)

fun barra(x: Int) = when {
    x > LIMITE -> "█"
    x > LIMITE / 2 -> "▆"
    x > 0 -> "▂"
    else -> "·"
}

// 5.000 escritas/s; cada chave cai numa partição
fun carga(nome: String, chave: () -> String) {
    val p = IntArray(N)
    repeat(5000) { p[particao(chave())]++ }
    val rej = p.sumOf { maxOf(0, it - LIMITE) }
    val barras = p.joinToString("") { barra(it) }
    println("%-26s %s  rejeitadas %4d".format(nome, barras, rej))
}

fun main() {
    val r = Random(1)
    // 200 lojas; a loja-1 tem 40% do tráfego
    val loja = {
        if (r.nextDouble() < 0.4) "loja-1"
        else "loja-${2 + r.nextInt(199)}"
    }
    carga("PK = data") { "2026-10-29" }
    carga("PK = lojaId", loja)
    carga("PK = lojaId + sufixo 0..9") {
        "${loja()}#${r.nextInt(10)}"
    }
    carga("PK = pedidoId (UUID)") {
        UUID(r.nextLong(), r.nextLong()).toString()
    }
}
```

```output
PK = data                  ····█·····  rejeitadas 4000
PK = lojaId                ▂▂▂▂█▂▂▂▂▂  rejeitadas 1287
PK = lojaId + sufixo 0..9  ▂▂▂▂▆▆▆▆▂▆  rejeitadas    0
PK = pedidoId (UUID)       ▂▂▆▆▂▆▂▂▆▂  rejeitadas    0
```

```notes
33 = "Todas as escritas do dia na mesma chave: 80% rejeitadas."
36 = "Aqui o sufixo é sorteado. Calcule-o de algo do item, como o id do pedido, para saber onde cada um está."
38 = "Espalha bem, mas só responde \"o pedido X\"."
```

```csharp name=Particoes.cs
using System.Buffers.Binary;
using System.Security.Cryptography;
using System.Text;

const int Particoes = 10, Limite = 1000;

var r = new Random(1);
// 200 lojas; a loja-1 tem 40% do tráfego
Func<string> loja = () => r.NextDouble() < 0.4
    ? "loja-1" : $"loja-{r.Next(2, 201)}";

Carga("PK = data", () => "2026-10-29");
Carga("PK = lojaId", loja);
Carga("PK = lojaId + sufixo 0..9",
    () => $"{loja()}#{r.Next(10)}");
Carga("PK = pedidoId (UUID)", () =>
{
    var bytes = new byte[16];
    r.NextBytes(bytes);
    return new Guid(bytes).ToString();
});

// um hash fixo: string.GetHashCode() muda a cada execução
static int ParticaoDe(string pk) =>
    (int)(BinaryPrimitives.ReadUInt32BigEndian(MD5.HashData(
        Encoding.UTF8.GetBytes(pk)).AsSpan(4)) % Particoes);

static char Barra(int x) => x switch
{
    > Limite => '█',
    > Limite / 2 => '▆',
    > 0 => '▂',
    _ => '·',
};

// 5.000 escritas/s; cada chave cai numa partição
static void Carga(string nome, Func<string> chave)
{
    var p = new int[Particoes];
    for (var i = 0; i < 5000; i++) p[ParticaoDe(chave())]++;
    var rejeitadas = p.Sum(x => Math.Max(0, x - Limite));
    var barras = string.Concat(p.Select(Barra));
    Console.WriteLine(
        $"{nome,-26} {barras}  rejeitadas {rejeitadas,4}");
}
```

```output
PK = data                  ····█·····  rejeitadas 4000
PK = lojaId                ▂▂▂▂▂▂▂▂▂█  rejeitadas 1397
PK = lojaId + sufixo 0..9  ▂▆▆▂▂▂▆▆▂▆  rejeitadas    0
PK = pedidoId (UUID)       ▂▂▂▆▂▆▆▆▆▂  rejeitadas    0
```

```notes
12 = "Todas as escritas do dia na mesma chave: 80% rejeitadas."
14 = "Aqui o sufixo é sorteado. Calcule-o de algo do item, como o id do pedido, para saber onde cada um está."
16 = "Espalha bem, mas só responde \"o pedido X\"."
```

```ruby name=particoes.rb
require "random/formatter"
require "zlib"

N = 10
LIMITE = 1000

def particao(chave) = Zlib.crc32(chave) % N

def barra(escritas)
  case escritas
  when 0 then "·"
  when ..(LIMITE / 2) then "▂"
  when ..LIMITE then "▆"
  else "█"
  end
end

# 5.000 escritas/s; cada chave cai numa partição
def simular(nome)
  contagem = Array.new(5000) { particao(yield) }.tally
  escritas = Array.new(N) { contagem.fetch(it, 0) }
  rejeitadas = escritas.sum { [it - LIMITE, 0].max }
  barras = escritas.map { barra(it) }.join
  rotulo = nome.ljust(26)
  puts "#{rotulo} #{barras}  rejeitadas #{rejeitadas.to_s.rjust(4)}"
end

sorteio = Random.new(1)

# 200 lojas; a loja-1 tem 40% do tráfego
loja = -> { sorteio.rand < 0.4 ? "loja-1" : "loja-#{sorteio.rand(2..200)}" }

simular("PK = data") { "2026-10-29" }
simular("PK = lojaId") { loja.call }
simular("PK = lojaId + sufixo 0..9") { "#{loja.call}##{sorteio.rand(10)}" }
simular("PK = pedidoId (UUID)") { sorteio.uuid }
```

```output
PK = data                  ········█·  rejeitadas 4000
PK = lojaId                ▂█▂▂▂▂▂▂▂▂  rejeitadas 1357
PK = lojaId + sufixo 0..9  ▂▂▆▆▂▆▂▆▂▆  rejeitadas    0
PK = pedidoId (UUID)       ▂▂▆▆▂▆▂▆▆▂  rejeitadas    0
```

```notes
33 = "Todas as escritas do dia na mesma chave: 80% rejeitadas."
35 = "Aqui o sufixo é sorteado. Calcule-o de algo do item, como o id do pedido, para saber onde cada um está."
36 = "Espalha bem, mas só responde \"o pedido X\"."
```

```cpp name=particoes.cpp
#include <algorithm>
#include <array>
#include <cstdint>
#include <functional>
#include <print>
#include <random>
#include <string>
#include <string_view>

constexpr int particoes = 10;
constexpr int limite = 1000;

// FNV-1a: um hash fixo, igual em toda execucao
int particao_de(std::string_view chave) {
    std::uint32_t hash = 2166136261u;
    for (unsigned char byte : chave) {
        hash = (hash ^ byte) * 16777619u;
    }
    return static_cast<int>(hash % particoes);
}

std::string_view barra(int escritas) {
    if (escritas > limite) {
        return "█";
    }
    if (escritas > limite / 2) {
        return "▆";
    }
    return escritas > 0 ? "▂" : "·";
}

// 5.000 escritas/s; cada chave cai numa particao
void carga(std::string_view nome, const std::function<std::string()>& chave) {
    std::array<int, particoes> escritas{};
    for (int i = 0; i < 5000; i++) {
        escritas[particao_de(chave())]++;
    }
    std::string barras;
    int rejeitadas = 0;
    for (int n : escritas) {
        rejeitadas += std::max(0, n - limite);
        barras += barra(n);
    }
    std::println("{:<26} {}  rejeitadas {:4}", nome, barras, rejeitadas);
}

int main() {
    std::mt19937 sorteio(1);
    // 200 lojas; a loja-1 tem 40% do trafego
    auto loja = [&sorteio]() -> std::string {
        if (sorteio() % 10 < 4) {
            return "loja-1";
        }
        return "loja-" + std::to_string(2 + sorteio() % 199);
    };
    carga("PK = data", [] { return std::string("2026-10-29"); });
    carga("PK = lojaId", loja);
    carga("PK = lojaId + sufixo 0..9", [&] {
        auto nome_loja = loja();
        auto sufixo = sorteio() % 10;
        return nome_loja + "#" + std::to_string(sufixo);
    });
    carga("PK = pedidoId", [&sorteio] { return std::to_string(sorteio()); });
}
```

```output
PK = data                  ·······█··  rejeitadas 4000
PK = lojaId                ▂▂▂▂▂▂▂▂▂█  rejeitadas 1338
PK = lojaId + sufixo 0..9  ▂▆▆▂▂▆▆▂▂▂  rejeitadas    0
PK = pedidoId              ▂▆▆▆▆▂▂▂▂▆  rejeitadas    0
```

```notes
19 = "O DynamoDB faz o hash da PK para escolher a partição. O FNV-1a aqui faz o papel desse hash interno."
48 = "Com a semente fixa, o `std::mt19937` dá a mesma sequência em toda execução."
56 = "Todas as escritas do dia na mesma chave: 80% rejeitadas."
60 = "Aqui o sufixo é sorteado. Calcule-o de algo do item, como o id do pedido, para saber onde cada um está."
63 = "Espalha bem, mas só responde \"o pedido X\"."
```

```panel
kind = "table"
title = "Dois caminhos"
caption = "O modo on-demand ajusta a capacidade da tabela inteira, não o limite de cada partição."
header = ["Correção", "Escrita", "Leitura"]
rows = [
  ["sufixo na PK quente", "espalha por N chaves", "N Queries em paralelo, e juntar"],
  ["PK = pedidoId + GSI por loja", "espalha", "o GSI também tem partição e esquenta igual"],
]
```

# Mais fundo: a conta dobrou e o resto do mapa

- Conta alta: Cost Explorer por serviço e tag, depois por usage type. NAT, tráfego entre zonas, logs e Scans não aparecem no diagrama.
- S3 e DynamoDB pelo NAT: gateway endpoint grátis. Os outros serviços: interface endpoint, que compensa com volume.
- Na borda, ALB basta para Spring no ECS; API Gateway entra com Lambda, chaves e planos de uso.

## incidente-fatura.log

{{quiz:c5-incident-1}}

## borda-e-config.md

```md
# Borda, segredos e custo de log
- **ALB** (Application Load Balancer, Balanceador de Carga de Aplicação) basta para Spring no ECS. O API Gateway entra com Lambda, chaves e planos de uso por cliente, e corta em 29 s por padrão.
- **Secrets Manager** tem rotação e cobra por segredo. O **Parameter Store** guarda configuração e SecureString, e o padrão é sem custo.
- **CloudWatch Logs** cobra por GB ingerido e guarda para sempre sem retenção. DEBUG e corpo de requisição custam mais que servidor.
- **LocalStack** exige conta e token desde março de 2026. Alternativas: ElasticMQ e Moto.
- O melhor teste isola o SDK atrás de uma interface sua.
- **DynamoDB**: on-demand é ótimo para carga irregular. Com carga alta e estável, capacidade provisionada com auto scaling sai bem mais barata.
```

```notes
3 = "Leia uma vez e guarde em cache, respeitando a rotação; nunca a cada requisição."
5 = "No CI (Continuous Integration, Integração Contínua) também: o token vira segredo do pipeline."
```
