+++
title = "Como a internet funciona"
npc = "Seu Bento Estiva"
hello = [
  "Ô, novato! Pacote não voa sozinho, não.",
  "Antes de descarregar, tem que achar o cais, amarrar o barco e conferir o lacre.",
]
after = "Conta as viagens, não o peso. Cada ida e volta é espera."

[techniques.count-round-trips]
name = "Contar idas e voltas"
desc = "Tempo de rede é RTT vezes as esperas: TCP, TLS (1 no 1.3, 2 no 1.2) e o pedido."

[techniques.shared-http-client]
name = "Cliente HTTP compartilhado"
desc = "Um cliente por destino, com pool e keep-alive, para só a primeira chamada pagar TCP e TLS."

[techniques.refused-is-not-timeout]
name = "Refused não é timeout"
desc = "Recusa rápida costuma apontar processo fora da porta; timeout costuma apontar pacote sumindo na rede."
+++

# A conta das idas e voltas

- Uma conexão nova paga DNS, TCP e TLS antes do HTTP, e cada etapa espera um RTT.
- Latência é RTT × esperas + servidor: 3 RTT numa conexão nova com TLS 1.3, 1 numa reaproveitada.
- Se a dependência vai para longe, corto idas e voltas: join, lote, paralelo, cache ou dados perto.

## ideia.md

```md
# A conta das idas e voltas
- **DNS** (Domain Name System, Sistema de Nomes de Domínio) troca o nome pelo IP (Internet Protocol, Protocolo de Internet).
- **TCP** (Transmission Control Protocol, Protocolo de Controle de Transmissão) abre a conexão.
- **TLS** (Transport Layer Security, Segurança da Camada de Transporte) cifra e prova quem é o servidor.
- Só então o **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto) pede. Sobre TLS, é o **HTTPS** (HTTP Secure, HTTP Seguro).
Cada etapa espera uma ida e volta, o **RTT** (Round-Trip Time, Tempo de Ida e Volta). Só o TLS 1.2 espera 2.
**Latência = RTT × esperas + tempo do servidor.** Mais banda não encurta a distância.
```

```notes
6 = "A luz na fibra anda uns 200 km por ms: um banco a 2.000 km dá no mínimo 20 ms."
7 = "Uma resposta de 1 KB passa no fio em microssegundos: trocar 1 por 10 Gbit/s quase não muda a chamada."
```

```panel
kind = "bars"
title = "Medido com curl até a Wikipedia (TLS 1.3)"
caption = "1º byte em 136 ms, RTT de ~34 ms: uns 11 ms do HTTP foram o servidor. O modelo a seguir ignora DNS e servidor."
unit = "ms"
stacked = true
items = [
  { label = "DNS", value = 15.5, color = "tipo", text = "15,5 ms" },
  { label = "TCP", value = 33.8, color = "fn", text = "33,8 ms" },
  { label = "TLS", value = 41.1, color = "ok", text = "41,1 ms" },
  { label = "HTTP", value = 45.2, color = "acento", text = "45,2 ms" },
]
```

## PrimeiroByte.java

```java
public class PrimeiroByte {
    static final int RTT = 34; // ms, ida e volta

    // ttfb = TTFB, Time To First Byte
    // (tempo até o 1º byte) = RTT x esperas
    static int ttfb(int tcp, int tls, int http) {
        return RTT * (tcp + tls + http);
    }

    public static void main(String[] args) {
        System.out.println("nova, TLS 1.3: "
            + ttfb(1, 1, 1) + " ms");
        System.out.println("nova, TLS 1.2: "
            + ttfb(1, 2, 1) + " ms");
        System.out.println("reaproveitada: "
            + ttfb(0, 0, 1) + " ms");
    }
}
```

```output
nova, TLS 1.3: 102 ms
nova, TLS 1.2: 136 ms
reaproveitada: 34 ms
```

```notes
14 = "No TLS 1.2 o cliente espera saber a cifra escolhida para mandar a chave. No 1.3, a chave já vai no 1º pacote."
```

```rust name=primeiro_byte.rs
const RTT: u32 = 34; // ms, ida e volta

// ttfb = TTFB, Time To First Byte
// (tempo até o 1º byte) = RTT x esperas
fn ttfb(tcp: u32, tls: u32, http: u32) -> u32 {
    RTT * (tcp + tls + http)
}

fn main() {
    println!("nova, TLS 1.3: {} ms", ttfb(1, 1, 1));
    println!("nova, TLS 1.2: {} ms", ttfb(1, 2, 1));
    println!("reaproveitada: {} ms", ttfb(0, 0, 1));
}
```

```output
nova, TLS 1.3: 102 ms
nova, TLS 1.2: 136 ms
reaproveitada: 34 ms
```

```notes
11 = "No TLS 1.2 o cliente espera saber a cifra escolhida para mandar a chave. No 1.3, a chave já vai no 1º pacote."
```

```python name=primeiro_byte.py
RTT = 34  # ms, ida e volta


# ttfb = TTFB, Time To First Byte
# (tempo até o 1º byte) = RTT x esperas
def ttfb(tcp: int, tls: int, http: int) -> int:
    return RTT * (tcp + tls + http)


print(f"nova, TLS 1.3: {ttfb(1, 1, 1)} ms")
print(f"nova, TLS 1.2: {ttfb(1, 2, 1)} ms")
print(f"reaproveitada: {ttfb(0, 0, 1)} ms")
```

```output
nova, TLS 1.3: 102 ms
nova, TLS 1.2: 136 ms
reaproveitada: 34 ms
```

```notes
11 = "No TLS 1.2 o cliente espera saber a cifra escolhida para mandar a chave. No 1.3, a chave já vai no 1º pacote."
```

```go name=primeiro_byte.go
package main

import "fmt"

const rtt = 34 // ms, ida e volta

// ttfb = TTFB, Time To First Byte
// (tempo ate o 1o byte) = rtt x esperas
func ttfb(tcp, tls, http int) int {
	return rtt * (tcp + tls + http)
}

func main() {
	fmt.Println("nova, TLS 1.3:", ttfb(1, 1, 1), "ms")
	fmt.Println("nova, TLS 1.2:", ttfb(1, 2, 1), "ms")
	fmt.Println("reaproveitada:", ttfb(0, 0, 1), "ms")
}
```

```output
nova, TLS 1.3: 102 ms
nova, TLS 1.2: 136 ms
reaproveitada: 34 ms
```

```notes
15 = "No TLS 1.2 o cliente espera saber a cifra escolhida para mandar a chave. No 1.3, a chave já vai no 1º pacote."
```

```typescript name=primeiro_byte.ts
const rtt = 34; // ms, ida e volta

// TTFB (Time To First Byte): tempo até o 1º byte
function ttfb(tcp: number, tls: number, http: number): number {
  return rtt * (tcp + tls + http);
}

console.log(`nova, TLS 1.3: ${ttfb(1, 1, 1)} ms`);
console.log(`nova, TLS 1.2: ${ttfb(1, 2, 1)} ms`);
console.log(`reaproveitada: ${ttfb(0, 0, 1)} ms`);
```

```output
nova, TLS 1.3: 102 ms
nova, TLS 1.2: 136 ms
reaproveitada: 34 ms
```

```notes
9 = "No TLS 1.2 o cliente espera saber a cifra escolhida para mandar a chave. No 1.3, a chave já vai no 1º pacote."
```

```kotlin name=primeiro_byte.kt
const val RTT = 34 // ms, ida e volta

// ttfb = TTFB, Time To First Byte
// (tempo até o 1º byte) = RTT x esperas
fun ttfb(tcp: Int, tls: Int, http: Int): Int =
    RTT * (tcp + tls + http)

fun main() {
    println("nova, TLS 1.3: ${ttfb(1, 1, 1)} ms")
    println("nova, TLS 1.2: ${ttfb(1, 2, 1)} ms")
    println("reaproveitada: ${ttfb(0, 0, 1)} ms")
}
```

```output
nova, TLS 1.3: 102 ms
nova, TLS 1.2: 136 ms
reaproveitada: 34 ms
```

```notes
10 = "No TLS 1.2 o cliente espera saber a cifra escolhida para mandar a chave. No 1.3, a chave já vai no 1º pacote."
```

```php name=primeiro_byte.php
<?php

declare(strict_types=1);

const RTT = 34; // ms, ida e volta

// ttfb = TTFB, Time To First Byte
// (tempo até o 1º byte) = RTT x esperas
function ttfb(int $tcp, int $tls, int $http): int
{
    return RTT * ($tcp + $tls + $http);
}

echo "nova, TLS 1.3: ", ttfb(tcp: 1, tls: 1, http: 1), " ms\n";
echo "nova, TLS 1.2: ", ttfb(tcp: 1, tls: 2, http: 1), " ms\n";
echo "reaproveitada: ", ttfb(tcp: 0, tls: 0, http: 1), " ms\n";
```

```output
nova, TLS 1.3: 102 ms
nova, TLS 1.2: 136 ms
reaproveitada: 34 ms
```

```notes
11 = "No TLS 1.2 o cliente espera saber a cifra escolhida para mandar a chave. No 1.3, a chave já vai no 1º pacote."
```

```panel
kind = "list"
title = "Meça na sua máquina"
items = [
  "`curl -so /dev/null -w 'dns=%{time_namelookup} tcp=%{time_connect} tls=%{time_appconnect} ttfb=%{time_starttransfer}\\n' https://www.wikipedia.org/`",
  "Cada tempo é acumulado desde o início: subtraia o anterior para ter cada etapa.",
]
```

## incidente-regiao.log

{{quiz:c1-incident-1}}

# O erro diz a camada

- A exceção diz a camada: DNS, TCP, TLS ou aplicação.
- Refused chega na hora: ninguém escuta, então olho o processo. Connect timeout é silêncio, então olho a rede.
- O HTTP não guarda estado: a sessão vai no cookie ou token, e qualquer instância atende.

## ideia.md

```md
# Cada camada cuida de uma parte
- **IP** é o endereço do prédio: leva pacotes entre máquinas, sem garantia.
- A **porta** é o apartamento: escolhe o programa que recebe.
- **TCP** é a carta registrada: numera, confirma e reenvia o que se perdeu.
- **UDP** (User Datagram Protocol, Protocolo de Datagramas do Usuário) manda solto, sem conexão nem handshake: DNS, voz, vídeo, jogo.
- No topo, o HTTP/1.1 é **texto**: linha inicial, cabeçalhos, linha em branco e corpo.
- O HTTP **não guarda estado**: a sessão é o cookie ou token reenviado em todo pedido.
```

```notes
6 = "`Host` escolhe o site entre vários no mesmo IP. `Content-Length` diz quantos bytes de corpo ler, e a conexão pode seguir aberta."
7 = "Por isso qualquer instância atrás do balanceador atende o próximo pedido, se o estado ficar fora dela. Conexão não é sessão."
```

```panel
kind = "table"
title = "Pedido e resposta lado a lado"
caption = "É só texto, linha a linha, dentro da conexão TCP. O HTTP/2 manda o mesmo em quadros binários."
header = ["Pedido", "Resposta"]
rows = [
  ["`GET /pedidos/42 HTTP/1.1`", "`HTTP/1.1 200 OK`"],
  ["`Host: loja.exemplo.com.br`", "`Content-Type: application/json`"],
  ["`Cookie: SESSION=8f3a...`", "`Content-Length: 9`"],
  ["(linha em branco)", "(linha em branco)"],
  ["(sem corpo num GET)", "`{\"id\":42}`"],
]
```

## Recusa.java

```java
import java.net.*;

public class Recusa {
    public static void main(String[] a) throws Exception {
        var ip = InetAddress.getLoopbackAddress();
        int porta;
        try (var srv = new ServerSocket(0, 50, ip)) {
            porta = srv.getLocalPort();
            try (var s = new Socket(ip, porta)) {
                System.out.println("no ar: conectou");
            }
        } // servidor fechado: ninguém mais escuta

        var alvo = new InetSocketAddress(ip, porta);
        try (var s = new Socket()) {
            s.connect(alvo, 2000); // connect timeout
        } catch (ConnectException e) {
            System.out.println("fora do ar: "
                + e.getClass().getSimpleName());
            System.out.println("msg: " + e.getMessage());
        }
    }
}
```

```output
no ar: conectou
fora do ar: ConnectException
msg: Connection refused
```

```notes
17 = "Chegou na hora, sem esperar os 2 s: o destino respondeu com um RST (reset, reiniciar) do TCP. Ninguém escuta na porta."
```

```rust name=recusa.rs
use std::net::{TcpListener, TcpStream};

fn main() {
    let alvo = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let r = TcpStream::connect_timeout(&alvo, std::time::Duration::from_secs(2));
    println!("{:?}", r.unwrap_err().kind());
}
```

```output
ConnectionRefused
```

```notes
5 = "Na hora, sem esperar 2 s: RST. Isso separa refused de timeout."
```

```python name=recusa.py
import socket

with socket.create_server(("127.0.0.1", 0)) as servidor:
    alvo = servidor.getsockname()
    with socket.create_connection(alvo):
        print("no ar: conectou")
# servidor fechado: ninguém mais escuta

try:
    socket.create_connection(alvo, timeout=2)  # tempo limite de conexão
except ConnectionRefusedError as e:
    print(f"caiu: {type(e).__name__}")
    print(f"msg: {e.strerror}")
```

```output
no ar: conectou
caiu: ConnectionRefusedError
msg: Connection refused
```

```notes
11 = "Outras camadas: `socket.gaierror` (DNS), `TimeoutError` (silêncio), `ssl.SSLError` (TLS)."
```

```go name=recusa.go
package main

import (
	"errors"
	"fmt"
	"net"
	"syscall"
	"time"
)

func main() {
	srv, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		panic(err)
	}
	alvo := srv.Addr().String()
	conn, err := net.Dial("tcp", alvo)
	if err != nil {
		panic(err)
	}
	fmt.Println("no ar: conectou")
	conn.Close()
	srv.Close() // servidor fechado: ninguem mais escuta

	_, err = net.DialTimeout("tcp", alvo, 2*time.Second)
	var op *net.OpError
	if errors.As(err, &op) {
		fmt.Println("caiu:", op.Op)
		fmt.Println("msg:", op.Err)
	}
	fmt.Println("recusada:", errors.Is(err, syscall.ECONNREFUSED))
}
```

```output
no ar: conectou
caiu: dial
msg: connect: connection refused
recusada: true
```

```notes
25 = "Chegou na hora: veio um RST (reset, reiniciar) do TCP."
```

```typescript name=recusa.ts
import { once } from "node:events";
import { connect, createServer } from "node:net";
import type { AddressInfo } from "node:net";

const servidor = createServer().listen(0, "127.0.0.1");
await once(servidor, "listening");
const { port } = servidor.address() as AddressInfo;

const conexao = connect(port, "127.0.0.1");
await once(conexao, "connect");
console.log("no ar: conectou");
conexao.destroy();
servidor.close(); // servidor fechado: ninguém mais escuta

const outra = connect({ port, host: "127.0.0.1" });
outra.setTimeout(2000, () =>
  outra.destroy(new Error("tempo esgotado")),
);
try {
  await once(outra, "connect");
} catch (erro) {
  const { syscall, code } = erro as NodeJS.ErrnoException;
  console.log("caiu:", syscall);
  console.log("código:", code);
}
```

```output
no ar: conectou
caiu: connect
código: ECONNREFUSED
```

```notes
16 = "Aqui o prazo é nosso: `setTimeout` conta o silêncio no socket, e `destroy` desiste."
```

```kotlin name=recusa.kt
import java.net.*

fun main() {
    val ip = InetAddress.getLoopbackAddress()
    val porta = ServerSocket(0, 50, ip).use { servidor ->
        Socket(ip, servidor.localPort).use {
            println("no ar: conectou")
        }
        servidor.localPort
    } // servidor fechado: ninguém mais escuta

    val alvo = InetSocketAddress(ip, porta)
    try {
        Socket().use { it.connect(alvo, 2000) } // connect timeout
    } catch (e: ConnectException) {
        println("fora do ar: ${e.javaClass.simpleName}")
    }
}
```

```output
no ar: conectou
fora do ar: ConnectException
```

```notes
14 = "Chegou na hora, sem esperar os 2 s: o destino respondeu com um RST (reset, reiniciar) do TCP. Ninguém escuta na porta."
```

```php name=recusa.php
<?php

declare(strict_types=1);

$servidor = stream_socket_server("tcp://127.0.0.1:0")
    ?: throw new RuntimeException("sem servidor");
$alvo = "tcp://" . stream_socket_get_name($servidor, false);

if (stream_socket_client($alvo, timeout: 2) !== false) {
    echo "no ar: conectou\n";
}
fclose($servidor); // servidor fechado: ninguém mais escuta

$cliente = @stream_socket_client($alvo, $codigo, $mensagem, 2); // tempo limite de conexão
if ($cliente === false) {
    echo "caiu: $mensagem\n";
    echo "código: $codigo\n";
}
```

```output
no ar: conectou
caiu: Connection refused
código: 111
```

```notes
14 = "Na hora, sem esperar os 2 s: voltou um TCP RST (reset). Volta `false`, sem exceção; o `@` esconde o aviso. 111 é `ECONNREFUSED` no Linux."
```

```panel
kind = "table"
title = "A exceção diz a camada"
header = ["Exceção", "Camada", "O que houve"]
rows = [
  ["`UnknownHostException`", "DNS", "o DNS não achou o IP"],
  ["`ConnectException`", "TCP", "refused: ninguém escuta na porta"],
  ["`SocketTimeoutException: Connect timed out`, `HttpConnectTimeoutException`", "TCP", "connect timeout: silêncio até o prazo"],
  ["`SSLHandshakeException`", "TLS", "o handshake falhou, ex.: certificado"],
  ["`SocketTimeoutException: Read timed out`, `HttpTimeoutException`", "resposta", "o servidor demorou"],
  ["status 4xx/5xx", "aplicação", "o servidor respondeu com erro"],
]
```

## incidente-deploy.log

{{quiz:c2-incident-1}}

# Reaproveitar a conexão

- Conexão nova paga TCP e TLS; o pool paga isso uma vez por conexão, não por pedido.
- Em Java o pool mora dentro do HttpClient, então eu crio um cliente por destino, como @Bean, e nunca um por chamada.
- HTTP/1.1 trava na resposta lenta, HTTP/2 trava no TCP, HTTP/3 sobre QUIC não trava no transporte.

## ideia.md

```md
# Abrir conexão é caro: reaproveite
- **Keep-alive**: a conexão fica aberta depois da resposta. A próxima chamada não paga TCP nem TLS.
- **Pool**: o cliente guarda conexões abertas e paga o handshake uma vez por conexão, não por pedido.
- O pool mora dentro do cliente: **um HttpClient ou RestClient por destino**, como `@Bean`.
- **HTTP/1.1**: uma resposta por vez em cada conexão. **HTTP/2**: vários streams **multiplexados** numa só.
- **HTTP/3**: roda sobre QUIC, em UDP, e tira o bloqueio que o HTTP/2 ainda tem no TCP.
```

```notes
5 = "Se a 1ª resposta demora, as outras da conexão esperam atrás dela: **bloqueio de cabeça de fila**."
```

```panel
kind = "table"
title = "As três versões"
caption = "A semântica é a mesma nas três, definida na RFC (Request for Comments, Pedido de Comentários) 9110; muda o transporte."
header = ["Versão", "Onde trava"]
rows = [
  ["HTTP/1.1", "na aplicação: resposta lenta trava a conexão; por isso abre várias"],
  ["HTTP/2", "no TCP: um pacote perdido segura todos os streams"],
  ["HTTP/3", "não trava no transporte; UDP bloqueado em algumas redes"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Conexoes.java

```java
import com.sun.net.httpserver.HttpServer;
import java.net.*;
import java.net.http.*;
import java.util.*;

public class Conexoes {
    static Set<Integer> portas =
        Collections.synchronizedSet(new HashSet<>());

    public static void main(String[] a) throws Exception {
        var srv = HttpServer.create(
            new InetSocketAddress("127.0.0.1", 0), 0);
        srv.createContext("/", t -> {
            portas.add(t.getRemoteAddress().getPort());
            t.sendResponseHeaders(200, -1);
            t.close();
        });
        srv.start();
        var req = HttpRequest.newBuilder(URI.create(
            "http://127.0.0.1:"
            + srv.getAddress().getPort() + "/")).build();
        var nada = HttpResponse.BodyHandlers.discarding();

        for (int i = 0; i < 8; i++)
            HttpClient.newHttpClient().send(req, nada);
        System.out.println("cliente novo por chamada: "
            + portas.size() + " conexões");

        portas.clear();
        var http = HttpClient.newHttpClient();
        for (int i = 0; i < 8; i++) http.send(req, nada);
        System.out.println("um cliente compartilhado: "
            + portas.size() + " conexão");
        srv.stop(0);
    }
}
```

```output
cliente novo por chamada: 8 conexões
um cliente compartilhado: 1 conexão
```

```notes
14 = "Cada conexão TCP usa uma porta de origem diferente no cliente: contar portas é contar conexões."
25 = "A armadilha na prática: 8 clientes, 8 pools vazios, 8 conexões."
```

```rust name=conexoes.rs
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

fn servir(srv: TcpListener, conexoes: Arc<AtomicUsize>) {
    for s in srv.incoming() {
        conexoes.fetch_add(1, Ordering::SeqCst);
        thread::spawn(move || atender(s.unwrap()));
    }
}

fn atender(mut s: TcpStream) {
    let mut leitor = BufReader::new(s.try_clone().unwrap());
    let mut linha = String::new();
    while leitor.read_line(&mut linha).unwrap_or(0) > 0 {
        if linha == "\r\n" {
            s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n").unwrap();
        }
        linha.clear();
    }
}

struct Cliente {
    addr: SocketAddr,
    conexao: Option<BufReader<TcpStream>>, // o pool, de uma só
}

impl Cliente {
    fn novo(addr: SocketAddr) -> Cliente {
        Cliente { addr, conexao: None }
    }

    fn get(&mut self) {
        let addr = self.addr;
        let c = self.conexao.get_or_insert_with(|| {
            BufReader::new(TcpStream::connect(addr).unwrap())
        });
        c.get_mut().write_all(b"GET / HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
        let mut linha = String::new();
        while linha != "\r\n" {
            linha.clear();
            c.read_line(&mut linha).unwrap();
        }
    }
}

fn main() {
    let srv = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = srv.local_addr().unwrap();
    let conexoes = Arc::new(AtomicUsize::new(0));
    let contador = Arc::clone(&conexoes);
    thread::spawn(move || servir(srv, contador));

    for _ in 0..8 {
        Cliente::novo(addr).get();
    }
    let n = conexoes.swap(0, Ordering::SeqCst);
    println!("cliente novo por chamada: {n} conexões");

    let mut http = Cliente::novo(addr);
    for _ in 0..8 {
        http.get();
    }
    let n = conexoes.load(Ordering::SeqCst);
    println!("um cliente compartilhado: {n} conexão");
}
```

```output
cliente novo por chamada: 8 conexões
um cliente compartilhado: 1 conexão
```

```notes
9 = "O servidor conta cada conexão aceita: cada `TcpStream::connect` é uma conexão TCP nova."
57 = "A armadilha na prática: 8 clientes, 8 pools vazios, 8 conexões."
```

```python name=conexoes.py
import http.client
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

portas: set[int] = set()


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"  # mantém a conexão aberta

    def do_GET(self) -> None:
        portas.add(self.client_address[1])
        self.send_response(200)
        self.send_header("Content-Length", "0")
        self.end_headers()

    def log_message(self, *args: object) -> None:
        pass


def get(client: http.client.HTTPConnection) -> None:
    client.request("GET", "/")
    client.getresponse().read()


servidor = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
threading.Thread(target=servidor.serve_forever, daemon=True).start()

clientes = [http.client.HTTPConnection(*servidor.server_address) for _ in range(8)]
for cliente in clientes:
    get(cliente)
print(f"cliente novo por chamada: {len(portas)} conexões")

portas.clear()
compartilhado = http.client.HTTPConnection(*servidor.server_address)
for _ in range(8):
    get(compartilhado)
print(f"um cliente compartilhado: {len(portas)} conexão")
servidor.shutdown()
```

```output
cliente novo por chamada: 8 conexões
um cliente compartilhado: 1 conexão
```

```notes
9 = "O padrão é HTTP/1.0, que fecha a cada resposta. O keep-alive precisa de 1.1."
12 = "Cada conexão TCP usa uma porta de origem diferente no cliente: contar portas é contar conexões."
29 = "`HTTPConnection` é uma conexão: 8 objetos, 8 conexões, mesmo para o mesmo host."
```

```go name=conexoes.go
package main

import (
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"sync"
)

func buscar(c *http.Client, url string) {
	r, err := c.Get(url)
	if err != nil {
		panic(err)
	}
	io.Copy(io.Discard, r.Body) // leia tudo, ou nao reaproveita
	r.Body.Close()
}

func main() {
	var mu sync.Mutex
	portas := map[string]bool{}
	srv := httptest.NewServer(http.HandlerFunc(
		func(w http.ResponseWriter, r *http.Request) {
			mu.Lock()
			defer mu.Unlock()
			portas[r.RemoteAddr] = true
		}))
	defer srv.Close()

	for range 8 {
		buscar(&http.Client{Transport: &http.Transport{}}, srv.URL)
	}
	fmt.Println("transport novo por chamada:", len(portas), "conexoes")

	clear(portas)
	unico := &http.Client{Transport: &http.Transport{}}
	for range 8 {
		buscar(unico, srv.URL)
	}
	fmt.Println("um cliente compartilhado:", len(portas), "conexao")
}
```

```output
transport novo por chamada: 8 conexoes
um cliente compartilhado: 1 conexao
```

```notes
27 = "Cada conexão TCP usa uma porta de origem diferente no cliente: contar portas é contar conexões."
32 = "Um `Transport` novo é um pool novo e vazio: 8 chamadas, 8 conexões. Um `&http.Client{}` sem `Transport` dividiria o `http.DefaultTransport`."
37 = "Aqui as chamadas são em sequência."
```

```typescript name=conexoes.ts
import { once } from "node:events";
import { Agent, createServer, get } from "node:http";
import type { AddressInfo } from "node:net";

const portas = new Set<number | undefined>();
const servidor = createServer((pedido, resposta) => {
  portas.add(pedido.socket.remotePort);
  resposta.end("ok");
}).listen(0, "127.0.0.1");
await once(servidor, "listening");
const { port } = servidor.address() as AddressInfo;

function buscar(agent: Agent): Promise<void> {
  return new Promise((pronto, falhou) => {
    get({ port, host: "127.0.0.1", agent }, (resposta) => {
      resposta.resume(); // leia tudo, ou não reaproveita
      resposta.on("end", pronto);
    }).on("error", falhou);
  });
}

for (let i = 0; i < 8; i++) {
  const novo = new Agent({ keepAlive: true });
  await buscar(novo);
  novo.destroy();
}
console.log(`agent novo por chamada: ${portas.size} conexões`);

portas.clear();
const unico = new Agent({ keepAlive: true });
for (let i = 0; i < 8; i++) await buscar(unico);
console.log(`um agent compartilhado: ${portas.size} conexão`);

unico.destroy();
servidor.close();
```

```output
agent novo por chamada: 8 conexões
um agent compartilhado: 1 conexão
```

```notes
7 = "Cada conexão TCP usa uma porta de origem diferente no cliente: contar portas é contar conexões."
23 = "Um `Agent` novo é um pool novo e vazio: 8 chamadas, 8 conexões. Um `get` sem `agent` dividiria o `http.globalAgent`."
30 = "Aqui as chamadas são em sequência. Chamadas simultâneas abrem mais conexões, e `maxSockets` põe o teto por destino."
```

```kotlin name=conexoes.kt
import com.sun.net.httpserver.HttpServer
import java.net.*
import java.net.http.*
import java.util.concurrent.ConcurrentHashMap

fun main() {
    val portas = ConcurrentHashMap.newKeySet<Int>()
    val servidor = HttpServer.create(InetSocketAddress("127.0.0.1", 0), 0)
    servidor.createContext("/") {
        portas.add(it.remoteAddress.port)
        it.sendResponseHeaders(200, -1)
        it.close()
    }
    servidor.start()
    val url = "http://127.0.0.1:${servidor.address.port}/"
    val pedido = HttpRequest.newBuilder(URI.create(url)).build()
    val nada = HttpResponse.BodyHandlers.discarding()

    repeat(8) { HttpClient.newHttpClient().send(pedido, nada) }
    println("cliente novo por chamada: ${portas.size} conexões")

    portas.clear()
    val http = HttpClient.newHttpClient()
    repeat(8) { http.send(pedido, nada) }
    println("um cliente compartilhado: ${portas.size} conexão")
    servidor.stop(0)
}
```

```output
cliente novo por chamada: 8 conexões
um cliente compartilhado: 1 conexão
```

```notes
10 = "Cada conexão TCP usa uma porta de origem diferente no cliente: contar portas é contar conexões."
19 = "A armadilha na prática: 8 clientes, 8 pools vazios, 8 conexões."
```

```php name=conexoes.php
<?php

declare(strict_types=1);

/** @param resource $servidor */
function atender($servidor): void
{
    // uma conexão por vez, até o cliente fechar
    while ($conexao = stream_socket_accept($servidor)) {
        while (($linha = fgets($conexao)) !== false) {
            if ($linha === "\r\n") { // linha em branco: fim do pedido
                fwrite($conexao, "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok");
            }
        }
    }
}

function cliente(string $url): CurlHandle
{
    $http = curl_init($url) ?: throw new RuntimeException("sem curl");
    curl_setopt($http, CURLOPT_RETURNTRANSFER, true);
    return $http;
}

function get(CurlHandle $http): int
{
    curl_exec($http);
    return curl_getinfo($http, CURLINFO_NUM_CONNECTS);
}

$servidor = stream_socket_server("tcp://127.0.0.1:0")
    ?: throw new RuntimeException("sem servidor");
$url = "http://" . stream_socket_get_name($servidor, false) . "/";
$pid = pcntl_fork();
if ($pid === 0) {
    atender($servidor);
    exit(0);
}

$abertas = 0;
for ($i = 0; $i < 8; $i++) {
    $abertas += get(cliente($url));
}
echo "cliente novo por chamada: $abertas conexões\n";

$abertas = 0;
$compartilhado = cliente($url);
for ($i = 0; $i < 8; $i++) {
    $abertas += get($compartilhado);
}
echo "um cliente compartilhado: $abertas conexão\n";

posix_kill($pid, SIGKILL);
pcntl_waitpid($pid, $status);
```

```output
cliente novo por chamada: 8 conexões
um cliente compartilhado: 1 conexão
```

```notes
20 = "Um `CurlHandle` novo começa com o próprio cache de conexões vazio: 8 handles, 8 conexões."
28 = "Quantas conexões novas esta transferência precisou abrir. 0 quer dizer que reaproveitou uma."
47 = "No PHP-FPM o handle morre junto com a requisição. O PHP 8.5 traz `curl_share_init_persistent` para manter conexões entre requisições."
```

# Prazos e incidentes

- Todo cliente tem connect e read timeout abaixo do prazo de quem chama; sem eles, um parceiro lento prende as threads.
- Em Java é um RestClient @Bean, e a falha de rede chega como ResourceAccessException, separada de 4xx e 5xx.
- Retry só em pedido idempotente.

## incidente-1.log

{{quiz:c4-incident-1}}

## ClienteHttp.java

```java
import com.sun.net.httpserver.HttpServer;
import java.net.InetSocketAddress;
import java.net.http.HttpClient;
import java.time.Duration;
import java.util.concurrent.Executors;
import org.springframework.http.client.*;
import org.springframework.web.client.*;

public class ClienteHttp {
    // no Spring Boot: um @Bean, criado uma vez
    static RestClient frete(String url) {
        var http = HttpClient.newBuilder()
            .connectTimeout(Duration.ofSeconds(2))
            .build();
        var f = new JdkClientHttpRequestFactory(http);
        f.setReadTimeout(Duration.ofSeconds(1));
        return RestClient.builder()
            .baseUrl(url)
            .requestFactory(f)
            .build();
    }

    public static void main(String[] a)
            throws Exception {
        var srv = HttpServer.create(
            new InetSocketAddress("127.0.0.1", 0), 0);
        srv.createContext("/", t -> {
            if (t.getRequestURI().getPath()
                    .equals("/lento")) dormir(3000);
            byte[] b = "R$ 19,90".getBytes();
            t.sendResponseHeaders(200, b.length);
            t.getResponseBody().write(b);
            t.close();
        });
        srv.setExecutor(Executors
            .newVirtualThreadPerTaskExecutor());
        srv.start();
        var frete = frete("http://127.0.0.1:"
            + srv.getAddress().getPort());

        System.out.println("rápido: " + frete.get()
            .uri("/rapido").retrieve()
            .body(String.class));
        long t0 = System.nanoTime();
        try {
            frete.get().uri("/lento").retrieve()
                .body(String.class);
        } catch (ResourceAccessException e) {
            long s = Math.round(
                (System.nanoTime() - t0) / 1e9);
            System.out.println("lento: desistiu em "
                + s + " s");
            System.out.println("causa: " + e.getCause()
                .getClass().getSimpleName());
        }
        srv.stop(0);
    }

    static void dormir(int ms) {
        try { Thread.sleep(ms); }
        catch (InterruptedException e) {}
    }
}
```

```output
rápido: R$ 19,90
lento: desistiu em 1 s
causa: HttpTimeoutException
```

```notes
13 = "**Connect timeout**: limita abrir a conexão, o TCP e, em HTTPS, o TLS."
16 = "**Read timeout**: o prazo da resposta, contado até ler o corpo."
48 = "Falha de entrada e saída (timeout, refused, reset) chega aqui, com a causa dentro. Status 4xx e 5xx chegam como `RestClientResponseException`."
```

```rust name=cliente_http.rs
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

fn servir(srv: TcpListener) {
    for s in srv.incoming() {
        thread::spawn(move || atender(s.unwrap()));
    }
}

fn atender(mut s: TcpStream) {
    let mut leitor = BufReader::new(s.try_clone().unwrap());
    let mut linha = String::new();
    leitor.read_line(&mut linha).unwrap();
    if linha.contains("/lento") {
        thread::sleep(Duration::from_millis(3000));
    }
    let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\nR$ 19,90");
}

struct Frete {
    addr: SocketAddr,
}

impl Frete {
    fn get(&self, caminho: &str) -> io::Result<String> {
        let mut s = TcpStream::connect_timeout(&self.addr, Duration::from_secs(2))?;
        s.set_read_timeout(Some(Duration::from_secs(1)))?;
        write!(s, "GET {caminho} HTTP/1.1\r\nHost: frete\r\nConnection: close\r\n\r\n")?;
        let mut resposta = String::new();
        s.read_to_string(&mut resposta)?;
        Ok(resposta.rsplit("\r\n\r\n").next().unwrap().to_string())
    }
}

fn main() {
    let srv = TcpListener::bind("127.0.0.1:0").unwrap();
    let frete = Frete { addr: srv.local_addr().unwrap() };
    thread::spawn(move || servir(srv));

    println!("rápido: {}", frete.get("/rapido").unwrap());
    let t0 = Instant::now();
    if let Err(e) = frete.get("/lento") {
        let s = t0.elapsed().as_secs_f64().round();
        println!("lento: desistiu em {s} s");
        println!("causa: {:?}", e.kind());
    }
}
```

```output
rápido: R$ 19,90
lento: desistiu em 1 s
causa: WouldBlock
```

```notes
28 = "**Connect timeout**: limita o TCP e, em HTTPS, o TLS."
29 = "**Read timeout**: prazo de cada leitura. Em Unix estoura como `WouldBlock`; no Windows, `TimedOut`."
47 = "Falha de entrada e saída (timeout, refused, reset) chega como `io::Error`; o `ErrorKind` diz qual."
```

```python name=cliente_http.py
import http.client
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


class Frete:
    def __init__(self, host: str, port: int) -> None:
        self.host, self.port = host, port

    def get(self, path: str) -> str:
        conn = http.client.HTTPConnection(self.host, self.port, timeout=2)
        try:
            conn.connect()
            conn.sock.settimeout(1)
            conn.request("GET", path)
            return conn.getresponse().read().decode()
        finally:
            conn.close()


class Handler(BaseHTTPRequestHandler):
    def do_GET(self) -> None:
        if self.path == "/lento":
            time.sleep(3)
        body = b"R$ 19,90"
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args: object) -> None:
        pass


servidor = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
threading.Thread(target=servidor.serve_forever, daemon=True).start()
frete = Frete(*servidor.server_address)

print(f"rápido: {frete.get('/rapido')}")
t0 = time.monotonic()
try:
    frete.get("/lento")
except OSError as e:
    print(f"lento: desistiu em {round(time.monotonic() - t0)} s")
    print(f"causa: {type(e).__name__}")
```

```output
rápido: R$ 19,90
lento: desistiu em 1 s
causa: TimeoutError
```

```notes
12 = "**Connect timeout**: limita o TCP e, no HTTPS, o TLS."
15 = "**Read timeout**: o prazo de cada leitura bloqueante, não da resposta inteira."
44 = "4xx e 5xx não lançam exceção: confira `status`."
```

```go name=cliente_http.go
package main

import (
	"context"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"net/http/httptest"
	"time"
)

// num servico real: criado uma vez, na partida
func clienteDeFrete() *http.Client {
	discador := &net.Dialer{Timeout: 2 * time.Second}
	return &http.Client{
		Timeout: time.Second,
		Transport: &http.Transport{
			DialContext: discador.DialContext,
		},
	}
}

func buscar(c *http.Client, url string) (string, error) {
	r, err := c.Get(url)
	if err != nil {
		return "", err
	}
	defer r.Body.Close()
	b, err := io.ReadAll(r.Body)
	return string(b), err
}

func main() {
	srv := httptest.NewServer(http.HandlerFunc(
		func(w http.ResponseWriter, r *http.Request) {
			if r.URL.Path == "/lento" {
				select {
				case <-time.After(3 * time.Second):
				case <-r.Context().Done(): // o cliente saiu
					return
				}
			}
			io.WriteString(w, "R$ 19,90")
		}))
	defer srv.Close()
	frete := clienteDeFrete()

	preco, err := buscar(frete, srv.URL+"/rapido")
	if err != nil {
		panic(err)
	}
	fmt.Println("rapido:", preco)
	if _, err := buscar(frete, srv.URL+"/lento"); err != nil {
		var ne net.Error
		fmt.Println("lento: desistiu, limite", frete.Timeout)
		fmt.Println("timeout:", errors.As(err, &ne) && ne.Timeout())
		fmt.Println("prazo:",
			errors.Is(err, context.DeadlineExceeded))
	}
}
```

```output
rapido: R$ 19,90
lento: desistiu, limite 1s
timeout: true
prazo: true
```

```notes
16 = "**Connect timeout**: o discador limita abrir a conexão TCP. O handshake TLS tem o seu, `TLSHandshakeTimeout`."
18 = "**Prazo total**: `Client.Timeout` conta conectar, redirecionar e ler o corpo."
56 = "Um prazo vencido chega em `err` e responde como timeout e como `context.DeadlineExceeded`. Um 4xx ou 5xx não é erro: confira o `StatusCode`."
```

```typescript name=cliente_http.ts
import { once } from "node:events";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";

const limiteMs = 1000;

async function buscar(url: string): Promise<string> {
  const resposta = await fetch(url, {
    signal: AbortSignal.timeout(limiteMs),
  });
  if (!resposta.ok) throw new Error(`HTTP ${resposta.status}`);
  return resposta.text();
}

const servidor = createServer((pedido, resposta) => {
  const espera = pedido.url === "/lento" ? 3000 : 0;
  const timer = setTimeout(
    () => resposta.end("R$ 19,90"),
    espera,
  );
  resposta.on("close", () => clearTimeout(timer));
}).listen(0, "127.0.0.1");
await once(servidor, "listening");
const { port } = servidor.address() as AddressInfo;
const base = `http://127.0.0.1:${port}`;

console.log("rapido:", await buscar(`${base}/rapido`));
try {
  await buscar(`${base}/lento`);
} catch (erro) {
  console.log(`lento: desistiu, limite ${limiteMs} ms`);
  console.log("erro:", (erro as Error).name);
}
servidor.close();
```

```output
rapido: R$ 19,90
lento: desistiu, limite 1000 ms
erro: TimeoutError
```

```notes
8 = "**Connect timeout**: o `fetch` do Node já desiste de conectar em cerca de 10 s."
9 = "**Prazo total**: o sinal conta conectar, redirecionar e ler o corpo."
11 = "Um 4xx ou 5xx não rejeita a promise: confira `ok`. Um prazo vencido rejeita com `TimeoutError`."
```

```kotlin name=cliente_http.kt
import com.sun.net.httpserver.HttpServer
import java.net.*
import java.net.http.*
import java.time.Duration
import java.util.concurrent.Executors

// num serviço real: criado uma vez, na partida
val http: HttpClient = HttpClient.newBuilder()
    .connectTimeout(Duration.ofSeconds(2))
    .build()

fun cotar(url: String): String {
    val pedido = HttpRequest.newBuilder(URI.create(url))
        .timeout(Duration.ofSeconds(1))
        .build()
    val texto = HttpResponse.BodyHandlers.ofString()
    return http.send(pedido, texto).body()
}

fun main() {
    val servidor = HttpServer.create(
        InetSocketAddress("127.0.0.1", 0), 0)
    servidor.createContext("/") {
        val caminho = it.requestURI.path
        if (caminho == "/lento") Thread.sleep(3000)
        val bytes = "R$ 19.90".toByteArray()
        it.sendResponseHeaders(200, bytes.size.toLong())
        it.responseBody.flush() // os cabeçalhos saem já
        if (caminho == "/trava") Thread.sleep(2000)
        it.responseBody.write(bytes)
        it.close()
    }
    servidor.executor =
        Executors.newVirtualThreadPerTaskExecutor()
    servidor.start()
    val base = "http://127.0.0.1:${servidor.address.port}"

    println("rápido: ${cotar("$base/rapido")}")
    var t0 = System.nanoTime()
    fun segundos() = Math.round((System.nanoTime() - t0) / 1e9)
    try {
        cotar("$base/lento")
    } catch (e: HttpTimeoutException) {
        println("lento: desistiu depois de ${segundos()} s")
        println("erro: ${e.javaClass.simpleName}")
    }
    t0 = System.nanoTime()
    val tarde = cotar("$base/trava")
    println("corpo lento: $tarde depois de ${segundos()} s")
    servidor.stop(0)
}
```

```output
rápido: R$ 19.90
lento: desistiu depois de 1 s
erro: HttpTimeoutException
corpo lento: R$ 19.90 depois de 2 s
```

```notes
9 = "**Connect timeout**: limita abrir uma conexão nova, o TCP e, em HTTPS, o TLS. Uma conexão reaproveitada não passa por ele."
14 = "**Prazo da resposta**: conta até chegarem status e cabeçalhos, não o corpo. No JDK 25, travar depois não gera erro."
43 = "Um 4xx ou 5xx não lança: confira `statusCode()`."
```

```php name=cliente_http.php
<?php

declare(strict_types=1);

// num worker de longa duração: criado uma vez e reusado
function clienteFrete(): CurlHandle
{
    $http = curl_init() ?: throw new RuntimeException("sem curl");
    curl_setopt_array($http, [
        CURLOPT_RETURNTRANSFER => true,
        CURLOPT_CONNECTTIMEOUT_MS => 500,
        CURLOPT_TIMEOUT => 1,
    ]);
    return $http;
}

/** @param resource $servidor */
function atender($servidor): void
{
    while ($conexao = stream_socket_accept($servidor)) {
        $inicio = (string) fgets($conexao);
        while (!in_array(fgets($conexao), ["\r\n", false], true)) {
            // pula os cabeçalhos
        }
        if (str_contains($inicio, "/lento")) {
            sleep(3);
        }
        $corpo = 'R$ 19,90';
        fwrite($conexao, "HTTP/1.1 200 OK\r\nConnection: close\r\n"
            . "Content-Length: " . strlen($corpo) . "\r\n\r\n$corpo");
        fclose($conexao);
    }
}

$servidor = stream_socket_server("tcp://127.0.0.1:0")
    ?: throw new RuntimeException("sem servidor");
$base = "http://" . stream_socket_get_name($servidor, false);
$pid = pcntl_fork();
if ($pid === 0) {
    atender($servidor);
    exit(0);
}

$frete = clienteFrete();
curl_setopt($frete, CURLOPT_URL, "$base/rapido");
echo "rápido: ", curl_exec($frete), "\n";

curl_setopt($frete, CURLOPT_URL, "$base/lento");
$t0 = hrtime(true);
if (curl_exec($frete) === false) {
    echo "lento: desistiu depois de ", round((hrtime(true) - $t0) / 1e9), " s\n";
    echo "erro: ", curl_strerror(curl_errno($frete)), "\n";
}

posix_kill($pid, SIGKILL);
pcntl_waitpid($pid, $status);
```

```output
rápido: R$ 19,90
lento: desistiu depois de 1 s
erro: Timeout was reached
```

```notes
11 = "**Connect timeout**: limita a abertura da conexão: resolução do nome, TCP e, em HTTPS, TLS."
12 = "**Prazo total**: conta conectar, enviar e ler a resposta inteira."
50 = "Uma falha de rede devolve `false`, e o `curl_errno` diz qual. Um 4xx ou 5xx não é falha: confira `CURLINFO_RESPONSE_CODE`."
```

```panel
kind = "table"
title = "Os dois prazos"
caption = "O `/lento` leva 3 s; o read timeout de 1 s desiste em 1 s."
header = ["Prazo", "Sem ele"]
rows = [
  ["connect", "o SO desiste em ~2 min, reenviando SYN (synchronize, sincronizar); fetch do Node: ~10 s"],
  ["read", "espera minutos, ou para sempre"],
]
```

## incidente-2.log

{{quiz:c4-incident-2}}

# Mais fundo: o que o entrevistador cava

- Quem fecha primeiro deixa a porta de saída 60 s em TIME_WAIT: só ~470 conexões novas por segundo por destino. Quem corrige é o pool, não o kernel.
- O 0-RTT poupa a volta do TLS, mas aceita replay: só pedidos seguros, como GET.
- O HTTP/3 é descoberto, não negociado, cai para TCP se o UDP estiver bloqueado e, no HttpClient, só vale a partir do JDK 26, por opt-in.

## incidente-portas.log

{{quiz:c5-incident-1}}

## protocolos.md

```md
# 0-RTT, HTTP/3 e o que vai em claro
- **0-RTT**: quem volta ao servidor manda o pedido junto do 1º pacote do TLS 1.3.
- O risco é **replay**: o pedido pode ser repetido. Só pedidos seguros, como GET.
- O **HTTP/3** é descoberto, não negociado: `Alt-Svc: h3=":443"` na resposta ou um registro DNS HTTPS.
- Com UDP bloqueado na 443, o cliente volta ao TCP: o HTTP/2 precisa seguir funcionando.
- O HttpClient do JDK (Java Development Kit, Kit de Desenvolvimento Java) fala HTTP/3 só a partir do JDK 26; nas LTS (Long-Term Support, Suporte de Longo Prazo) 21 e 25, não.
- O **SNI** (Server Name Indication, Indicação do Nome do Servidor) vai sem cifra no 1º pacote: diz qual site do IP o cliente quer.
```

```notes
2 = "A chave vem do session ticket da conexão anterior, uma PSK (Pre-Shared Key, Chave Pré-Compartilhada). Sem ticket, não há 0-RTT; sobre TCP, o handshake do TCP continua."
4 = "O HTTP/2 é combinado dentro do TLS, pelo ALPN. O HTTP/3 roda em UDP, então o cliente precisa saber antes."
7 = "Quem está no meio vê só o IP, a porta e o SNI. É por ele que o servidor escolhe o certificado."
```

```panel
kind = "list"
title = "HTTP/2 em produção"
items = [
  "Atrás de balanceador **L4** (Layer 4, Camada 4), a conexão longa gruda num backend: pods novos ficam sem tráfego.",
  "Limite de ~100 streams por conexão: passou, o cliente enfileira ou abre outra.",
  "`server.http2.enabled=true` dá h2c, o HTTP/2 sem TLS, quando o TLS termina no proxy.",
  "Rapid Reset: o atacante abre e cancela streams sem parar. A defesa é manter o servidor atualizado.",
]
```
