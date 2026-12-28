+++
title = "Proxy reverso e balanceamento"
npc = "Mestre Berço"
hello = [
  "Três berços, um navio atrás do outro. Quem decide onde atraca sou eu.",
  "E o berço três tem guindaste velho. Mandar navio para lá só porque é a vez dele é pedir fila.",
]
after = "Olhe a fila antes de mandar. Rodízio cego afunda o cais."

[techniques.fewer-connections]
name = "Menos conexões"
desc = "Manda o pedido para a instância com menos requisições em andamento, e a lenta não acumula fila."

[techniques.trusted-proxy-forwarded]
name = "X-Forwarded do proxy confiável"
desc = "O proxy manda IP e esquema em X-Forwarded-*, e o Spring só confia neles vindos dos seus proxies."

[techniques.liveness-without-db]
name = "Liveness sem banco"
desc = "Liveness só pergunta se o processo travou; dependência externa vai, se for, no readiness."
+++

# Duas metades: o proxy conta, o Spring confia

- O Nginx termina o TLS e repassa ao Spring em HTTP puro, na rede interna.
- Para o Tomcat, quem conectou foi o Nginx, em http. IP do cliente, https e domínio só chegam em X-Forwarded-*.
- São duas metades: o Nginx manda os cabeçalhos e o Spring confia neles. Só uma das duas não muda nada.
- O 1º IP do X-Forwarded-For quem escreve é o cliente. Confio só em internal-proxies.

## ideia.md

```md
# O porteiro e as duas metades
- O **Nginx** fica na frente, como **proxy reverso**: termina o **TLS** (Transport Layer Security, Segurança da Camada de Transporte) e repassa ao Spring.
- Para o Tomcat, quem conectou foi o Nginx (10.0.0.5), em `http`.
- O **IP** (Internet Protocol, Protocolo de Internet) do cliente, o `https` e o domínio só chegam em `X-Forwarded-For`, `-Proto` e `-Host`.
- Metade 1: o Nginx manda (`proxy_set_header ... $scheme`).
- Metade 2: o Spring confia (`server.forward-headers-strategy=native`).
```

```notes
2 = "Proxy reverso trabalha para o servidor. O comum (forward) trabalha para o cliente."
4 = "O `$proxy_add_x_forwarded_for` só acrescenta ao **final** da lista o IP de quem conectou. O começo vem do cliente, que pode mandar o cabeçalho já preenchido."
6 = "Fora das nuvens que o Boot detecta, o padrão é NONE. A versão padronizada é o `Forwarded`, da RFC (Request for Comments, Pedido de Comentários) 7239."
```

```panel
kind = "table"
title = "O que o Spring vê"
header = ["Pergunta", "Sem as duas metades", "Com as duas"]
rows = [
  ["`getRemoteAddr()`", "10.0.0.5", "200.150.10.7"],
  ["`getScheme()`", "http", "https"],
  ["link montado pelo Spring", "http://10.0.1.11:8080/...", "https://api.loja.com.br/..."],
]
```

```panel
kind = "list"
title = "Em quem confiar"
items = [
  "O RemoteIpValve do Tomcat só aceita X-Forwarded-* de conexões vindas de IPs em `internal-proxies`. Liste só os seus proxies.",
  "Ele lê o X-Forwarded-For da direita para a esquerda e para no primeiro IP que não é de confiança.",
]
```

## incidente-login.log

{{quiz:c1-incident-1}}

## armadilha.java

{{quiz:c1-trap-1}}

# Duas metades: o proxy conta, o seu código confia {track=rust}

- O Nginx termina o TLS e repassa ao seu servidor Rust em HTTP puro: para ele, quem conectou foi o Nginx.
- IP do cliente e https só chegam em X-Forwarded-*. O Nginx manda, e o seu código decide se acredita.
- O 1º IP do X-Forwarded-For quem escreve é o cliente. Ando da direita para a esquerda e confio só nos proxies da minha lista.

## ideia.md

```md
# O porteiro e as duas metades
- O **Nginx** é o **proxy reverso**: termina o **TLS** (Transport Layer Security, Segurança da Camada de Transporte) e repassa ao seu servidor.
- Para o seu código, quem conectou foi o Nginx (10.0.0.5), em `http`: é o que o `peer_addr()` do socket mostra.
- O **IP** (Internet Protocol, Protocolo de Internet) do cliente e o `https` só chegam em `X-Forwarded-For` e `-Proto`.
- Metade 1: o Nginx manda (`proxy_set_header ... $scheme`).
- Metade 2: o seu código lê o cabeçalho, só se o `peer_addr()` está na lista de proxies.
```

```notes
2 = "Proxy reverso trabalha para o servidor. O comum (forward) trabalha para o cliente."
4 = "O `$proxy_add_x_forwarded_for` só acrescenta ao **final** da lista o IP de quem conectou. O começo vem do cliente."
```

```panel
kind = "list"
title = "Em quem confiar"
items = [
  "Compare o `peer_addr()` com a sua lista. Se ele não está nela, ignore todo X-Forwarded-*.",
  "Leia da direita para a esquerda e pare no primeiro IP que não é de confiança.",
]
```

## proxy_confiavel.rs

```rust
use std::net::IpAddr;

// os únicos proxies que podem falar por um cliente
const PROXIES: [&str; 2] = ["10.0.0.5", "10.0.0.6"];

fn confiavel(ip: IpAddr) -> bool {
    PROXIES.iter().any(|p| p.parse() == Ok(ip))
}

// socket: quem abriu a conexão. xff: o X-Forwarded-For.
fn ip_do_cliente(socket: IpAddr, xff: &str) -> IpAddr {
    if !confiavel(socket) {
        return socket; // não é proxy nosso: o cabeçalho é ficção
    }
    let mut atual = socket;
    for salto in xff.rsplit(',') { // da direita para a esquerda
        match salto.trim().parse() {
            Ok(ip) => atual = ip,
            Err(_) => break,
        }
        if !confiavel(atual) {
            break; // o 1º que não é nosso é o cliente
        }
    }
    atual
}

fn main() {
    let proxy: IpAddr = "10.0.0.5".parse().unwrap();
    let direto: IpAddr = "198.51.100.9".parse().unwrap();
    println!("um proxy: {}", ip_do_cliente(proxy, "200.150.10.7"));
    println!("cliente forjou: {}", ip_do_cliente(proxy, "1.2.3.4, 200.150.10.7"));
    println!("dois proxies: {}", ip_do_cliente(proxy, "200.150.10.7, 10.0.0.6"));
    println!("sem proxy: {}", ip_do_cliente(direto, "1.2.3.4"));
}
```

```output
um proxy: 200.150.10.7
cliente forjou: 200.150.10.7
dois proxies: 200.150.10.7
sem proxy: 198.51.100.9
```

```notes
13 = "Quem conectou não é um proxy seu: ignoro o cabeçalho inteiro."
16 = "O proxy mais próximo escreveu o último item. Os da esquerda vieram de antes, o cliente inclusive."
22 = "O 1º IP que não é de confiança é o cliente. O `1.2.3.4` forjado fica para trás."
```

## incidente-login.log

{{quiz:c1-incident-2}}

## armadilha.rs

{{quiz:c1-trap-2}}

# Duas metades: o proxy avisa, seu código confia {track=python}

- O Nginx termina o TLS e repassa ao seu servidor Python em HTTP puro. Para o seu código, quem conectou foi o Nginx.
- O IP do cliente e o https só chegam nos X-Forwarded-*. O Nginx os envia, e o seu código decide se acredita.
- O 1º IP do X-Forwarded-For é o cliente que escreve. Leio da direita para a esquerda e confio só nos proxies da minha lista.

## ideia.md

```md
# O porteiro e as duas metades
- O **Nginx** é o **reverse proxy**: termina o **TLS** (Transport Layer Security) e repassa ao seu servidor.
- Para o seu código, quem conectou foi o Nginx (10.0.0.5), em `http`: no FastAPI, é o `request.client.host`.
- O **IP** (Internet Protocol) do cliente e o `https` só chegam em `X-Forwarded-For` e `-Proto`.
- Metade 1: o Nginx envia (`proxy_set_header ... $scheme`).
- Metade 2: o servidor os lê, só dos proxies que você listou. No `uvicorn`, essa lista é o `--forwarded-allow-ips`.
```

```notes
2 = "O proxy reverso trabalha para o servidor. O proxy comum (forward), para o cliente."
4 = "`$proxy_add_x_forwarded_for` só acrescenta o IP de quem conectou ao **fim** da lista. O começo vem do cliente."
```

```panel
kind = "list"
title = "Em quem confiar"
items = [
  "Compare quem conectou com a sua lista. Se não estiver nela, ignore todos os X-Forwarded-*.",
  "Leia da direita para a esquerda e pare no primeiro IP não confiável.",
]
```

## proxy_confiavel.py

```python
from ipaddress import ip_address

# os únicos proxies que podem falar por um cliente
PROXIES = {ip_address("10.0.0.5"), ip_address("10.0.0.6")}


# par: quem abriu a conexão. xff: o X-Forwarded-For.
def ip_do_cliente(par: str, xff: str) -> str:
    atual = ip_address(par)
    if atual not in PROXIES:
        return str(atual)  # não é nosso proxy: o header é ficção
    for salto in reversed(xff.split(",")):  # da direita para a esquerda
        try:
            atual = ip_address(salto.strip())
        except ValueError:
            break
        if atual not in PROXIES:
            break  # o primeiro que não é nosso é o cliente
    return str(atual)


proxy, direto = "10.0.0.5", "198.51.100.9"
print("um proxy:", ip_do_cliente(proxy, "200.150.10.7"))
print("cliente forjou:", ip_do_cliente(proxy, "1.2.3.4, 200.150.10.7"))
print("dois proxies:", ip_do_cliente(proxy, "200.150.10.7, 10.0.0.6"))
print("sem proxy:", ip_do_cliente(direto, "1.2.3.4"))
```

```output
um proxy: 200.150.10.7
cliente forjou: 200.150.10.7
dois proxies: 200.150.10.7
sem proxy: 198.51.100.9
```

```notes
11 = "Quem conectou não é um proxy seu: ignoro o header inteiro."
12 = "O proxy mais próximo escreveu o último item. Os da esquerda vieram de antes, o cliente incluído."
18 = "O primeiro IP não confiável é o cliente. O `1.2.3.4` forjado fica para trás."
```

## incidente-login.log

{{quiz:c1-incident-3}}

## armadilha.py

{{quiz:c1-trap-3}}

# Duas metades: o proxy avisa, seu código confia {track=go}

- O Nginx termina o TLS e repassa ao seu servidor Go em HTTP puro. Para o seu código, quem conectou foi o Nginx.
- O IP do cliente e o https só chegam nos X-Forwarded-*. O Nginx os envia, e o seu código decide se acredita.
- Quem escreve o 1º IP do X-Forwarded-For é o cliente. Leio da direita para a esquerda e confio só nos proxies da minha lista.

## ideia.md

```md
# O porteiro e as duas metades
- O **Nginx** é o **proxy reverso**: termina o **TLS** (Transport Layer Security) e repassa ao seu servidor.
- Para o seu código, quem conectou foi o Nginx (10.0.0.5), em `http`: no Go, é o IP dentro de `r.RemoteAddr`.
- O **IP** (Internet Protocol) do cliente e o `https` só chegam no `X-Forwarded-For` e no `-Proto`.
- Metade 1: o Nginx envia (`proxy_set_header ... $scheme`).
- Metade 2: o seu handler lê, só quando o IP do `RemoteAddr` é um proxy da sua lista.
```

```notes
2 = "O proxy reverso trabalha para o servidor. O comum (forward) trabalha para o cliente."
4 = "`$proxy_add_x_forwarded_for` só acrescenta o IP de quem conectou ao **fim** da lista. O começo vem do cliente."
```

```panel
kind = "list"
title = "Em quem confiar"
items = [
  "Compare quem conectou com a sua lista. Se não estiver nela, ignore todo X-Forwarded-*.",
  "Leia da direita para a esquerda e pare no primeiro IP que não é de confiança.",
  "`r.Header.Get` devolve só a primeira linha do header: `r.Header.Values` devolve todas.",
]
```

## proxy_confiavel.go

```go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
	"net/netip"
	"slices"
	"strings"
)

// os unicos proxies que podem falar por um cliente
var proxies = []netip.Addr{
	netip.MustParseAddr("10.0.0.5"),
	netip.MustParseAddr("10.0.0.6"),
}

func ipDoCliente(r *http.Request) netip.Addr {
	par := netip.MustParseAddrPort(r.RemoteAddr)
	atual := par.Addr() // quem abriu a conexao
	if !slices.Contains(proxies, atual) {
		return atual // nao e nosso proxy: o header nao vale
	}
	xff := strings.Join(r.Header.Values("X-Forwarded-For"), ",")
	for _, salto := range slices.Backward(strings.Split(xff, ",")) {
		ip, err := netip.ParseAddr(strings.TrimSpace(salto))
		if err != nil {
			break
		}
		atual = ip
		if !slices.Contains(proxies, atual) {
			break // o primeiro que nao e nosso e o cliente
		}
	}
	return atual
}

func pedido(par, xff string) *http.Request {
	r := httptest.NewRequest("GET", "/entrar", nil)
	r.RemoteAddr = par + ":51000"
	r.Header.Set("X-Forwarded-For", xff)
	return r
}

func main() {
	proxy, direto := "10.0.0.5", "198.51.100.9"
	fmt.Println("um proxy:",
		ipDoCliente(pedido(proxy, "200.150.10.7")))
	fmt.Println("cliente forjou:",
		ipDoCliente(pedido(proxy, "1.2.3.4, 200.150.10.7")))
	fmt.Println("dois proxies:",
		ipDoCliente(pedido(proxy, "200.150.10.7, 10.0.0.6")))
	fmt.Println("sem proxy:",
		ipDoCliente(pedido(direto, "1.2.3.4")))
}
```

```output
um proxy: 200.150.10.7
cliente forjou: 200.150.10.7
dois proxies: 200.150.10.7
sem proxy: 198.51.100.9
```

```notes
22 = "Não é proxy seu: ignore o header."
25 = "O proxy mais próximo escreveu o último item."
```

## incidente-login.log

{{quiz:c1-incident-4}}

## armadilha.go

{{quiz:c1-trap-4}}

# Duas metades: o proxy avisa, seu código confia {track=js-ts}

- O Nginx termina o TLS e repassa ao seu servidor Node em HTTP puro. Para o seu código, quem conectou foi o Nginx.
- O IP do cliente e o https só chegam nos X-Forwarded-*. O Nginx os envia, e o seu código decide se acredita.
- Quem escreve o 1º IP do X-Forwarded-For é o cliente. Leio da direita para a esquerda e confio só nos proxies da minha lista.

## ideia.md

```md
# O porteiro e as duas metades
- O **Nginx** é o **proxy reverso**: termina o **TLS** (Transport Layer Security) e repassa ao seu servidor.
- Para o seu código, quem conectou foi o Nginx (10.0.0.5), em `http`: no Node, é o `req.socket.remoteAddress`.
- O **IP** (Internet Protocol) do cliente e o `https` só chegam no `X-Forwarded-For` e no `-Proto`.
- Metade 1: o Nginx envia (`proxy_set_header ... $scheme`).
- Metade 2: o seu handler lê, só quando o `remoteAddress` é um proxy da sua lista.
```

```notes
2 = "O proxy reverso trabalha para o servidor. O comum (forward) trabalha para o cliente."
5 = "`$proxy_add_x_forwarded_for` só acrescenta o IP de quem conectou ao **fim** da lista. O começo vem do cliente."
```

```panel
kind = "list"
title = "Em quem confiar"
items = [
  "Compare quem conectou com a sua lista. Se não estiver nela, ignore todo X-Forwarded-*.",
  "Leia da direita para a esquerda e pare no primeiro IP que não é de confiança.",
  "No Fastify, `trustProxy` aceita a lista dos seus proxies; `true` confia em qualquer um.",
]
```

## proxy_confiavel.ts

```typescript
import { isIP } from "node:net";

// os únicos proxies que podem falar por um cliente
const proxies = new Set(["10.0.0.5", "10.0.0.6"]);

// par: req.socket.remoteAddress, quem abriu a conexão
// xff: req.headers["x-forwarded-for"]
function ipDoCliente(par: string, xff = ""): string {
  if (!proxies.has(par)) {
    return par; // não é nosso proxy: o header não vale
  }
  let atual = par;
  for (const salto of xff.split(",").reverse()) {
    const ip = salto.trim();
    if (!isIP(ip)) break;
    atual = ip;
    if (!proxies.has(atual)) {
      break; // o primeiro que não é nosso é o cliente
    }
  }
  return atual;
}

const [proxy, direto] = ["10.0.0.5", "198.51.100.9"];
console.log("um proxy:", ipDoCliente(proxy, "200.150.10.7"));
console.log(
  "cliente forjou:",
  ipDoCliente(proxy, "1.2.3.4, 200.150.10.7"),
);
console.log(
  "dois proxies:",
  ipDoCliente(proxy, "200.150.10.7, 10.0.0.6"),
);
console.log("sem proxy:", ipDoCliente(direto, "1.2.3.4"));
```

```output
um proxy: 200.150.10.7
cliente forjou: 200.150.10.7
dois proxies: 200.150.10.7
sem proxy: 198.51.100.9
```

```notes
4 = "Num servidor que escuta em IPv4 e IPv6, o par chega como `::ffff:10.0.0.5`: a lista precisa casar com esse formato."
10 = "Não é proxy seu: ignore o header."
13 = "O proxy mais próximo escreveu o último item."
```

## armadilha.ts

{{quiz:c1-trap-5}}

## incidente-login.log

{{quiz:c1-incident-5}}

# Duas metades: o proxy conta, o seu código confia {track=kotlin}

- O Nginx termina o TLS e repassa ao seu servidor Kotlin em HTTP puro. Para o seu código, quem conectou foi o Nginx.
- O IP do cliente e o https só chegam nos X-Forwarded-*. O Nginx os envia, e o seu código decide se acredita.
- Quem escreve o 1º IP do X-Forwarded-For é o cliente. Leio da direita para a esquerda e confio só nos proxies da minha lista.

## ideia.md

```md
# O porteiro e as duas metades
- O **Nginx** é o **proxy reverso**: termina o **TLS** (Transport Layer Security) e repassa ao seu servidor.
- Para o seu código, quem conectou foi o Nginx (10.0.0.5), em `http`: no Ktor, é o `call.request.local.remoteAddress`.
- O **IP** (Internet Protocol) do cliente e o `https` só chegam no `X-Forwarded-For` e no `-Proto`.
- Metade 1: o Nginx envia (`proxy_set_header ... $scheme`).
- Metade 2: o seu código lê o header, só se o `remoteAddress` estiver na lista de proxies.
```

```notes
2 = "O proxy reverso trabalha para o servidor. O comum (forward) trabalha para o cliente."
5 = "`$proxy_add_x_forwarded_for` só acrescenta o IP de quem conectou ao **fim** da lista. O começo vem do cliente."
```

```panel
kind = "list"
title = "Em quem confiar"
items = [
  "Compare quem conectou com a sua lista. Se não estiver nela, ignore todo X-Forwarded-*.",
  "Leia da direita para a esquerda e pare no primeiro IP que não é de confiança.",
]
```

## proxy_confiavel.kt

```kotlin
// os únicos proxies que podem falar por um cliente
val proxies = setOf("10.0.0.5", "10.0.0.6")

// remoto: quem abriu a conexão. xff: o X-Forwarded-For
fun ipDoCliente(remoto: String, xff: String?): String {
    if (remoto !in proxies) return remoto // não é proxy nosso
    val saltos = xff.orEmpty().split(',')
        .map(String::trim)
        .filter(String::isNotEmpty)
    // da direita: o primeiro que não é nosso
    return saltos.lastOrNull { it !in proxies } ?: remoto
}

fun main() {
    val proxy = "10.0.0.5"
    val forjado = "1.2.3.4, 200.150.10.7"
    val cadeia = "200.150.10.7, 10.0.0.6"
    println("um proxy: ${ipDoCliente(proxy, "200.150.10.7")}")
    println("cliente forjou: ${ipDoCliente(proxy, forjado)}")
    println("dois proxies: ${ipDoCliente(proxy, cadeia)}")
    println("sem proxy: ${ipDoCliente("198.51.100.9", "1.2.3.4")}")
}
```

```output
um proxy: 200.150.10.7
cliente forjou: 200.150.10.7
dois proxies: 200.150.10.7
sem proxy: 198.51.100.9
```

```notes
6 = "Quem conectou não é um proxy seu: ignoro o header inteiro."
11 = "O proxy mais próximo escreveu o último item. O primeiro IP, da direita, que não é seu é o cliente, e o `1.2.3.4` forjado fica para trás."
```

## incidente-login.log

{{quiz:c1-incident-6}}

## armadilha.kt

{{quiz:c1-trap-6}}

# Duas metades: o proxy avisa, seu código confia {track=php}

- O Nginx termina o TLS e repassa por HTTP ao servidor do PHP. Para o seu código, quem conectou foi o Nginx.
- O IP do cliente e o https chegam em $_SERVER como HTTP_X_FORWARDED_FOR e HTTP_X_FORWARDED_PROTO.
- Quem escreve o 1º IP é o cliente. Leio da direita para a esquerda e confio só nos proxies da minha lista.

## ideia.md

```md
# O porteiro e as duas metades
- O **Nginx** é o **proxy reverso**: termina o **TLS** (Transport Layer Security) e repassa ao seu servidor.
- Para o PHP, `REMOTE_ADDR` é o Nginx (10.0.0.5), e `HTTPS` não vem definido.
- Cada cabeçalho do pedido vira uma entrada `HTTP_*` em `$_SERVER`, até os que o cliente inventar.
- Metade 1: o Nginx envia (`proxy_set_header ... $scheme`).
- Metade 2: o seu código lê o cabeçalho, só se `REMOTE_ADDR` estiver na lista de proxies.
- Com o Nginx da borda falando FastCGI com o PHP (`fastcgi_pass`), `REMOTE_ADDR` já é quem falou com ele.
```

```notes
2 = "O proxy reverso trabalha para o servidor. O comum (forward) trabalha para o cliente."
5 = "`$proxy_add_x_forwarded_for` só acrescenta o IP de quem conectou ao **fim** da lista. O começo vem do cliente."
```

```panel
kind = "list"
title = "Em quem confiar"
items = [
  "Compare `REMOTE_ADDR` com a sua lista. Se não estiver nela, ignore todo X-Forwarded-*.",
  "Leia da direita para a esquerda e pare no primeiro IP que não é de confiança.",
  "Frameworks fazem isso com a lista configurada: `framework.trusted_proxies` no Symfony, `trustProxies` no Laravel.",
]
```

## proxy_confiavel.php

```php
<?php

declare(strict_types=1);

// os únicos proxies que podem falar por um cliente
const PROXIES = ["10.0.0.5", "10.0.0.6"];

/** @param array<string, string> $servidor o $_SERVER do pedido */
function ipDoCliente(array $servidor): string
{
    $atual = $servidor["REMOTE_ADDR"]; // quem abriu a conexão
    if (!in_array($atual, PROXIES, true)) {
        return $atual; // não é nosso proxy: o cabeçalho não vale
    }
    $cadeia = explode(",", $servidor["HTTP_X_FORWARDED_FOR"] ?? "");
    foreach (array_reverse($cadeia) as $salto) {
        $ip = trim($salto);
        if (filter_var($ip, FILTER_VALIDATE_IP) === false) {
            break;
        }
        $atual = $ip;
        if (!in_array($atual, PROXIES, true)) {
            break; // o primeiro que não é nosso é o cliente
        }
    }
    return $atual;
}

/** @return array<string, string> */
function pedido(string $par, string $cadeia): array
{
    return ["REMOTE_ADDR" => $par, "HTTP_X_FORWARDED_FOR" => $cadeia];
}

$proxy = "10.0.0.5";
$direto = "198.51.100.9";
echo "um proxy: ",
    ipDoCliente(pedido($proxy, "200.150.10.7")), "\n";
echo "cliente forjou: ",
    ipDoCliente(pedido($proxy, "1.2.3.4, 200.150.10.7")), "\n";
echo "dois proxies: ",
    ipDoCliente(pedido($proxy, "200.150.10.7, 10.0.0.6")), "\n";
echo "sem proxy: ",
    ipDoCliente(pedido($direto, "1.2.3.4")), "\n";
```

```output
um proxy: 200.150.10.7
cliente forjou: 200.150.10.7
dois proxies: 200.150.10.7
sem proxy: 198.51.100.9
```

```notes
12 = "Quem não é proxy seu fala por si: o cabeçalho é ignorado."
16 = "Da direita para a esquerda: cada proxy acrescenta ao fim o IP de quem conectou a ele."
```


## armadilha.php

{{quiz:c1-trap-7}}

## incidente-login.log

{{quiz:c1-incident-7}}

# 502, 504, 499: quem escreveu o erro

- 500 é do Spring. 502 e 504 são escritos pelo proxy, e o motivo está no error.log do Nginx.
- 502: não veio resposta válida. 504: esperei e desisti. 499 só existe no log: o cliente desistiu.
- O timeout do proxy não cancela nada no Spring. Os prazos decrescem de fora para dentro.

## ideia.md

```md
# Quem escreveu o código
- **500** vem do Spring: o stack trace está no log dele.
- **502** e **504** vêm do proxy. O motivo está no `error.log`.
- 502: não veio resposta válida. 504: o proxy esperou e desistiu.
- O timeout do proxy não cancela nada: a thread e a conexão do banco seguem presas.
- Prazos decrescem de fora para dentro: cliente, proxy, app, banco.
- Trabalho longo demais vira **job assíncrono**: responde **202** (Accepted, Aceito) e o cliente consulta o status.
```

```notes
4 = "O padrão de cada timeout do Nginx é 60 s. O `proxy_read_timeout` conta entre duas leituras, não o total."
```

```panel
kind = "table"
title = "O error.log diz o motivo"
header = ["Mensagem", "Código", "Olhe"]
rows = [
  ["`Connection refused`", "502, na hora", "processo, deploy, OOM (Out Of Memory, Sem Memória)"],
  ["`prematurely closed connection`", "502", "crash ou kill no meio"],
  ["`timed out ... while reading response header`", "504", "endpoint ou dependência lenta"],
  ["`timed out ... while connecting`", "504", "máquina ou pod sumiu"],
  ["499 no access.log, error.log vazio", "499", "o cliente desistiu"],
]
```

## MiniProxy.java

```java
import com.sun.net.httpserver.*;
import java.io.IOException;
import java.net.*;
import java.net.http.*;
import java.time.Duration;
import java.net.http.HttpResponse.BodyHandlers;

public class MiniProxy {
    static HttpClient http = HttpClient.newHttpClient();

    static HttpServer servir(HttpHandler h)
            throws IOException {
        var s = HttpServer.create(
            new InetSocketAddress("127.0.0.1", 0), 0);
        s.createContext("/", h);
        s.start();
        return s;
    }

    static void resp(HttpExchange ex, int st, String c)
            throws IOException {
        byte[] b = c.getBytes();
        ex.sendResponseHeaders(st, b.length);
        ex.getResponseBody().write(b);
        ex.close();
    }

    static HttpResponse<String> enviar(HttpRequest q)
            throws Exception {
        return http.send(q, BodyHandlers.ofString());
    }

    static URI url(HttpServer s, String caminho) {
        return URI.create("http://127.0.0.1:"
            + s.getAddress().getPort() + caminho);
    }

    public static void main(String[] a) throws Exception {
        var app = servir(ex -> {
            var p = ex.getRequestURI().toString();
            var h = ex.getRequestHeaders();
            var ip = h.getFirst("X-Forwarded-For");
            var pr = h.getFirst("X-Forwarded-Proto");
            if (p.equals("/lento")) dormir(3000);
            resp(ex, 200,
                "app viu IP=" + ip + " proto=" + pr);
        });
        var proxy = servir(ex -> {
            var p = ex.getRequestURI().toString();
            var req = HttpRequest.newBuilder(url(app, p))
                .timeout(Duration.ofSeconds(1))
                .header("X-Forwarded-For", "200.150.10.7")
                .header("X-Forwarded-Proto", "https")
                .build();
            try {
                var r = enviar(req);
                resp(ex, r.statusCode(), r.body());
            } catch (HttpTimeoutException e) {
                resp(ex, 504, "Gateway Timeout");
            } catch (Exception e) {
                resp(ex, 502, "Bad Gateway: "
                    + e.getClass().getSimpleName());
            }
        });
        chamar(proxy, "/pedidos");
        chamar(proxy, "/lento");
        app.stop(0); // deploy, OOM, crash
        chamar(proxy, "/pedidos");
        proxy.stop(0);
    }

    static void chamar(HttpServer s, String c)
            throws Exception {
        var q = HttpRequest.newBuilder(url(s, c)).build();
        var r = enviar(q);
        System.out.println(c + " → "
            + r.statusCode() + " | " + r.body());
    }

    static void dormir(long ms) {
        try { Thread.sleep(ms); } catch (Exception e) {}
    }
}
```

```output
/pedidos → 200 | app viu IP=200.150.10.7 proto=https
/lento → 504 | Gateway Timeout
/pedidos → 502 | Bad Gateway: ConnectException
```

```notes
51 = "Papel do proxy_read_timeout: 1 s sem resposta e desiste."
58 = "Esperou e desistiu: 504. A app segue dormindo os 3 s."
60 = "Recusou ou caiu: 502."
67 = "Deploy, OOM, crash: ninguém escuta, e o refused vira 502."
```

```rust name=mini_proxy.rs
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

fn ler_pedido(s: &mut TcpStream) -> String {
    let (mut buf, mut b) = (Vec::new(), [0u8; 1]);
    while !buf.ends_with(b"\r\n\r\n") && s.read(&mut b).unwrap_or(0) > 0 {
        buf.push(b[0]);
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn resp(s: &mut TcpStream, st: u16, corpo: &str) {
    let r = format!("HTTP/1.1 {st} X\r\nConnection: close\r\n\r\n{corpo}");
    let _ = s.write_all(r.as_bytes());
}

fn cab<'a>(pedido: &'a str, nome: &str) -> &'a str {
    let alvo = format!("{}: ", nome.to_lowercase());
    pedido.lines().find(|l| l.to_lowercase().starts_with(&alvo))
        .map_or("?", |l| &l[alvo.len()..])
}

fn app(srv: TcpListener) {
    for s in srv.incoming().take(2) {
        thread::spawn(move || {
            let mut s = s.unwrap();
            let p = ler_pedido(&mut s);
            if p.starts_with("GET /lento") {
                thread::sleep(Duration::from_secs(3));
            }
            let (ip, pr) = (cab(&p, "X-Forwarded-For"), cab(&p, "X-Forwarded-Proto"));
            resp(&mut s, 200, &format!("app viu IP={ip} proto={pr}"));
        });
    }
} // o 2º pedido chegou: o listener cai aqui, como um deploy

fn encaminhar(caminho: &str, app: &str) -> (u16, String) {
    let q = format!("GET {caminho} HTTP/1.1\r\nX-Forwarded-For: 200.150.10.7\r\n\
                     X-Forwarded-Proto: https\r\nConnection: close\r\n\r\n");
    let mut s = match TcpStream::connect(app) {
        Ok(s) => s,
        Err(e) => return (502, format!("Bad Gateway: {:?}", e.kind())),
    };
    s.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
    s.write_all(q.as_bytes()).unwrap();
    let mut texto = String::new();
    match s.read_to_string(&mut texto) {
        Ok(_) => (200, texto.split("\r\n\r\n").nth(1).unwrap().to_string()),
        Err(e) if e.kind() == ErrorKind::WouldBlock => (504, "Gateway Timeout".into()),
        Err(e) => (502, format!("Bad Gateway: {:?}", e.kind())),
    }
}

fn chamar(proxy: &str, caminho: &str) {
    let mut s = TcpStream::connect(proxy).unwrap();
    write!(s, "GET {caminho} HTTP/1.1\r\n\r\n").unwrap();
    let mut t = String::new();
    s.read_to_string(&mut t).unwrap();
    let (cab, corpo) = t.split_once("\r\n\r\n").unwrap();
    let st = cab.split_whitespace().nth(1).unwrap();
    println!("{caminho} → {st} | {corpo}");
}

fn main() {
    let srv = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr_app = srv.local_addr().unwrap().to_string();
    let fim_app = thread::spawn(move || app(srv));

    let px = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr_px = px.local_addr().unwrap().to_string();
    thread::spawn(move || {
        for s in px.incoming() {
            let mut s = s.unwrap();
            let p = ler_pedido(&mut s);
            let caminho = p.split_whitespace().nth(1).unwrap().to_string();
            let (st, corpo) = encaminhar(&caminho, &addr_app);
            resp(&mut s, st, &corpo);
        }
    });

    chamar(&addr_px, "/pedidos");
    chamar(&addr_px, "/lento");
    fim_app.join().unwrap(); // deploy, OOM, crash
    chamar(&addr_px, "/pedidos");
}
```

```output
/pedidos → 200 | app viu IP=200.150.10.7 proto=https
/lento → 504 | Gateway Timeout
/pedidos → 502 | Bad Gateway: ConnectionRefused
```

```notes
44 = "Recusou ou caiu: 502."
46 = "Papel do proxy_read_timeout: 1 s sem resposta e desiste."
51 = "Esperou e desistiu: 504. A app segue dormindo os 3 s."
85 = "Deploy, OOM, crash: ninguém escuta, e o refused vira 502."
```

```python name=mini_proxy.py
import http.client
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


def serve(handle):
    class Handler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            status, text = handle(self.path, self.headers)
            body = text.encode()
            self.send_response(status)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *args: object) -> None:
            pass

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def send(server, path, headers={}, timeout=None) -> tuple[int, str]:
    host, port = server.server_address
    conn = http.client.HTTPConnection(host, port, timeout=timeout)
    try:
        conn.request("GET", path, headers=headers)
        response = conn.getresponse()
        return response.status, response.read().decode()
    finally:
        conn.close()


def app_handle(path, headers) -> tuple[int, str]:
    if path == "/lento":
        time.sleep(3)
    ip = headers["X-Forwarded-For"]
    proto = headers["X-Forwarded-Proto"]
    return 200, f"app viu IP={ip} proto={proto}"


def proxy_handle(path, headers) -> tuple[int, str]:
    forwarded = {"X-Forwarded-For": "200.150.10.7",
                 "X-Forwarded-Proto": "https"}
    try:
        return send(app, path, forwarded, timeout=1)
    except TimeoutError:
        return 504, "Gateway Timeout"
    except OSError as e:
        return 502, f"Bad Gateway: {type(e).__name__}"


def call(path: str) -> None:
    status, text = send(proxy, path)
    print(f"{path} → {status} | {text}")


app = serve(app_handle)
proxy = serve(proxy_handle)
call("/pedidos")
call("/lento")
app.shutdown()
app.server_close()  # deploy, OOM, crash
call("/pedidos")
proxy.shutdown()
```

```output
/pedidos → 200 | app viu IP=200.150.10.7 proto=https
/lento → 504 | Gateway Timeout
/pedidos → 502 | Bad Gateway: ConnectionRefusedError
```

```notes
48 = "O papel do proxy_read_timeout: 1 s sem resposta e ele desiste."
50 = "Esperou e desistiu: 504. A app segue dormindo 3 s."
52 = "Recusou ou caiu: 502."
65 = "Deploy, OOM, crash: ninguém escuta, e a recusa vira 502."
```

```go name=mini_proxy.go
package main

import (
	"errors"
	"fmt"
	"io"
	"log"
	"net"
	"net/http"
	"net/http/httptest"
	"net/http/httputil"
	"net/url"
	"time"
)

func app(w http.ResponseWriter, r *http.Request) {
	if r.URL.Path == "/lento" {
		select {
		case <-time.After(3 * time.Second):
		case <-r.Context().Done(): // o proxy desistiu
			return
		}
	}
	fmt.Fprintf(w, "app viu IP=%s proto=%s",
		r.Header.Get("X-Forwarded-For"),
		r.Header.Get("X-Forwarded-Proto"))
}

func falhou(w http.ResponseWriter, r *http.Request, err error) {
	var prazo net.Error
	if errors.As(err, &prazo) && prazo.Timeout() {
		w.WriteHeader(http.StatusGatewayTimeout)
		io.WriteString(w, "Gateway Timeout")
		return
	}
	var op *net.OpError
	w.WriteHeader(http.StatusBadGateway)
	if errors.As(err, &op) {
		fmt.Fprint(w, "Bad Gateway: ", op.Err)
	}
}

func chamar(base, caminho string) {
	r, err := http.Get(base + caminho)
	if err != nil {
		panic(err)
	}
	defer r.Body.Close()
	b, _ := io.ReadAll(r.Body)
	fmt.Printf("%s -> %d | %s\n", caminho, r.StatusCode, b)
}

func main() {
	interno := httptest.NewServer(http.HandlerFunc(app))
	destino, err := url.Parse(interno.URL)
	if err != nil {
		log.Fatal(err)
	}
	proxy := httptest.NewServer(&httputil.ReverseProxy{
		Rewrite: func(r *httputil.ProxyRequest) {
			r.SetURL(destino)
			r.Out.Header.Set("X-Forwarded-For", "200.150.10.7")
			r.Out.Header.Set("X-Forwarded-Proto", "https")
		},
		Transport: &http.Transport{
			ResponseHeaderTimeout: time.Second,
		},
		ErrorHandler: falhou,
	})
	defer proxy.Close()

	chamar(proxy.URL, "/pedidos")
	chamar(proxy.URL, "/lento")
	interno.Close() // deploy, OOM, crash
	chamar(proxy.URL, "/pedidos")
}
```

```output
/pedidos -> 200 | app viu IP=200.150.10.7 proto=https
/lento -> 504 | Gateway Timeout
/pedidos -> 502 | Bad Gateway: connect: connection refused
```

```notes
32 = "Desistiu de esperar: 504."
37 = "Recusou ou caiu: 502. Sem um `ErrorHandler`, o `ReverseProxy` responde 502 até num timeout."
```

```typescript name=mini_proxy.ts
import { once } from "node:events";
import { createServer, request, Server } from "node:http";
import type { AddressInfo } from "node:net";

async function subir(servidor: Server): Promise<number> {
  await once(servidor.listen(0, "127.0.0.1"), "listening");
  return (servidor.address() as AddressInfo).port;
}

const interno = createServer((pedido, resposta) => {
  const ip = pedido.headers["x-forwarded-for"];
  const proto = pedido.headers["x-forwarded-proto"];
  const espera = pedido.url === "/lento" ? 3000 : 0;
  const timer = setTimeout(
    () => resposta.end(`app viu IP=${ip} proto=${proto}`),
    espera,
  );
  resposta.on("close", () => clearTimeout(timer));
});
const destino = await subir(interno);

const proxy = createServer((pedido, resposta) => {
  const ida = request({
    host: "127.0.0.1",
    port: destino,
    path: pedido.url,
    agent: false, // uma conexão nova por pedido
    signal: AbortSignal.timeout(1000),
    headers: {
      "x-forwarded-for": "200.150.10.7",
      "x-forwarded-proto": "https",
    },
  });
  ida.on("response", (volta) => {
    resposta.writeHead(volta.statusCode!);
    volta.pipe(resposta);
  });
  ida.on("error", (erro: NodeJS.ErrnoException) => {
    if (erro.name === "AbortError") {
      resposta.writeHead(504).end("Gateway Timeout");
    } else {
      resposta.writeHead(502).end(`Bad Gateway: ${erro.code}`);
    }
  });
  ida.end();
});
const base = `http://127.0.0.1:${await subir(proxy)}`;

async function chamar(caminho: string): Promise<void> {
  const r = await fetch(base + caminho);
  console.log(`${caminho} -> ${r.status} | ${await r.text()}`);
}

await chamar("/pedidos");
await chamar("/lento");
interno.close(); // deploy, OOM, crash
await chamar("/pedidos");
proxy.close();
```

```output
/pedidos -> 200 | app viu IP=200.150.10.7 proto=https
/lento -> 504 | Gateway Timeout
/pedidos -> 502 | Bad Gateway: ECONNREFUSED
```

```notes
40 = "Desistiu de esperar: 504."
42 = "Recusou ou caiu: 502. A falha do `request` chega no evento `error`, e `code` diz o motivo."
```

```kotlin name=mini_proxy.kt
import com.sun.net.httpserver.*
import java.net.*
import java.net.http.*
import java.net.http.HttpResponse.BodyHandlers
import java.time.Duration

val http: HttpClient = HttpClient.newHttpClient()

fun servir(tratar: HttpExchange.() -> Unit): HttpServer =
    HttpServer.create(
        InetSocketAddress("127.0.0.1", 0), 0,
    ).apply {
        createContext("/") { it.tratar() }
        start()
    }

fun HttpExchange.responder(status: Int, texto: String) {
    val bytes = texto.toByteArray()
    sendResponseHeaders(status, bytes.size.toLong())
    responseBody.write(bytes)
    close()
}

fun HttpServer.url(caminho: String): URI =
    URI.create("http://127.0.0.1:${address.port}$caminho")

fun enviar(pedido: HttpRequest): HttpResponse<String> =
    http.send(pedido, BodyHandlers.ofString())

fun main() {
    val app = servir {
        val ip = requestHeaders.getFirst("X-Forwarded-For")
        val proto = requestHeaders.getFirst("X-Forwarded-Proto")
        if (requestURI.path == "/lento") Thread.sleep(3000)
        responder(200, "app viu IP=$ip proto=$proto")
    }
    val proxy = servir {
        val destino = app.url(requestURI.toString())
        val pedido = HttpRequest.newBuilder(destino)
            .timeout(Duration.ofSeconds(1))
            .header("X-Forwarded-For", "200.150.10.7")
            .header("X-Forwarded-Proto", "https")
            .build()
        try {
            val resposta = enviar(pedido)
            responder(resposta.statusCode(), resposta.body())
        } catch (e: HttpTimeoutException) {
            responder(504, "Gateway Timeout")
        } catch (e: Exception) {
            val tipo = e.javaClass.simpleName
            responder(502, "Bad Gateway: $tipo")
        }
    }
    fun chamar(caminho: String) {
        val uri = proxy.url(caminho)
        val r = enviar(HttpRequest.newBuilder(uri).build())
        println("$caminho → ${r.statusCode()} | ${r.body()}")
    }
    chamar("/pedidos")
    chamar("/lento")
    app.stop(0) // deploy, OOM, crash
    chamar("/pedidos")
    proxy.stop(0)
}
```

```output
/pedidos → 200 | app viu IP=200.150.10.7 proto=https
/lento → 504 | Gateway Timeout
/pedidos → 502 | Bad Gateway: ConnectException
```

```notes
40 = "Como o proxy_read_timeout: desiste após 1 s sem cabeçalhos."
48 = "Desistiu: 504. A app segue dormindo os seus 3 s."
51 = "Recusou ou caiu: 502."
61 = "Deploy, OOM, crash: ninguém escuta, e a recusa vira 502."
```

```php name=mini_proxy.php
<?php

declare(strict_types=1);

/** @return array{string, int} URL e pid do processo filho. */
function servir(Closure $tratar): array
{
    $servidor = stream_socket_server("tcp://127.0.0.1:0")
        ?: throw new RuntimeException("sem servidor");
    $url = "http://" . stream_socket_get_name($servidor, false);
    $pid = pcntl_fork();
    if ($pid === 0) {
        while ($conexao = stream_socket_accept($servidor, -1)) {
            [, $caminho] = explode(" ", (string) fgets($conexao));
            $cabecalhos = [];
            while (($linha = trim((string) fgets($conexao))) !== "") {
                [$nome, $valor] = explode(": ", $linha, 2);
                $cabecalhos[$nome] = $valor;
            }
            [$status, $corpo] = $tratar($caminho, $cabecalhos);
            fwrite($conexao, "HTTP/1.1 $status X\r\nConnection: close\r\n"
                . "Content-Length: " . strlen($corpo) . "\r\n\r\n$corpo");
            fclose($conexao);
        }
        exit;
    }
    fclose($servidor); // só o filho fica escutando
    return [$url, $pid];
}

/**
 * @param list<string> $cabecalhos
 * @return array<mixed>
 */
function enviar(string $url, array $cabecalhos = []): array
{
    $http = curl_init($url) ?: throw new RuntimeException("sem curl");
    curl_setopt_array($http, [
        CURLOPT_RETURNTRANSFER => true,
        CURLOPT_HTTPHEADER => $cabecalhos,
        CURLOPT_TIMEOUT => 1,
    ]);
    $corpo = curl_exec($http);
    return [curl_getinfo($http, CURLINFO_RESPONSE_CODE), $corpo, curl_errno($http)];
}

[$app, $pidApp] = servir(function (string $caminho, array $h): array {
    if ($caminho === "/lento") {
        sleep(3);
    }
    return [200, "app viu IP={$h['X-Forwarded-For']} proto={$h['X-Forwarded-Proto']}"];
});

[$proxy, $pidProxy] = servir(function (string $caminho) use ($app): array {
    [$status, $corpo, $erro] = enviar($app . $caminho, [
        "X-Forwarded-For: 200.150.10.7",
        "X-Forwarded-Proto: https",
    ]);
    return match ($erro) {
        0 => [$status, $corpo],
        CURLE_OPERATION_TIMEDOUT => [504, "Gateway Timeout"],
        default => [502, "Bad Gateway: " . curl_strerror($erro)],
    };
});

function chamar(string $proxy, string $caminho): void
{
    $http = curl_init($proxy . $caminho) ?: throw new RuntimeException("sem curl");
    curl_setopt($http, CURLOPT_RETURNTRANSFER, true);
    $corpo = curl_exec($http);
    $status = curl_getinfo($http, CURLINFO_RESPONSE_CODE);
    echo "$caminho → $status | $corpo\n";
}

chamar($proxy, "/pedidos");
chamar($proxy, "/lento");
posix_kill($pidApp, SIGKILL); // deploy, OOM, crash
pcntl_waitpid($pidApp, $fim);
chamar($proxy, "/pedidos");
posix_kill($pidProxy, SIGKILL);
pcntl_waitpid($pidProxy, $fim);
```

```output
/pedidos → 200 | app viu IP=200.150.10.7 proto=https
/lento → 504 | Gateway Timeout
/pedidos → 502 | Bad Gateway: Could not connect to server
```

```notes
11 = "`pcntl_fork`: dois processos (só CLI)."
41 = "O `proxy_read_timeout`."
61 = "Desistiu: 504, e a app segue dormindo."
77 = "Ninguém escuta: a recusa vira 502."
```

```panel
kind = "list"
track = "php"
title = "PHP atrás do Nginx"
items = [
  "Com FastCGI, o prazo é `fastcgi_read_timeout`.",
]
```

## incidente-relatorio.log

{{quiz:c2-incident-1}}

# Rodízio cego ou olhar a fila

- L4 escolhe a instância quando a conexão abre e só copia bytes. L7 lê cada requisição, e por isso decifra o TLS.
- Round robin não olha a carga: a instância lenta recebe a mesma fatia e a fila cresce. Least connections manda para quem tem menos em andamento.
- A média engana: olho o p99 (o tempo que 99% das requisições não passam) por instância.
- max_fails tira instância que falha, não a lenta.

## ideia.md

```md
# O fiscal de caixa
- O fiscal manda cada cliente ao próximo caixa, em rodízio. Se o caixa 3 é lento, a fila dele cresce.
- **L4** (Layer 4, Camada 4) escolhe a instância quando a conexão **TCP** (Transmission Control Protocol, Protocolo de Controle de Transmissão) abre e só copia bytes.
- **L7** (Layer 7, Camada 7) lê cada requisição: rota por caminho, retry, 502 e 504. Por isso decifra o TLS.
- **Round robin**: rodízio. **Least connections**: quem tem menos em andamento. **Hash**: o mesmo cliente na mesma instância.
- `max_fails=3`: 3 erros ou timeouts em 10 s tiram a instância da roda por 10 s. Resposta lenta dentro do prazo não é falha.
```

```notes
5 = "Hash prende o cliente: bom para cache local, ruim para equilíbrio. \"Em andamento\" é atendendo mais a fila."
```

```panel
kind = "bars"
title = "p99 da app-3, 5x mais lenta, carga 70%"
caption = "Capacidade da app-3: 16 req/s. Um terço do tráfego: 41 req/s."
unit = "ms"
items = [
  { label = "round robin", value = 97642.0, color = "erro", text = "97.642 ms" },
  { label = "least connections", value = 1243.0, color = "ok", text = "1.243 ms" },
]
```

## Balanceador.java

```java
import java.util.*;

public class Balanceador {
    // ticks para atender: a app-3 é 5x mais lenta
    static final int[] DURACAO = {1, 1, 5};

    public static void main(String[] args) {
        rodar("round robin   ", false);
        rodar("menos conexões", true);
    }

    static void rodar(String nome, boolean menos) {
        int[] livreEm = new int[3], qtd = new int[3];
        int[] pior = new int[3];
        List<List<Integer>> fins = List.of(
            new ArrayList<>(), new ArrayList<>(),
            new ArrayList<>());
        for (int t = 0; t < 60; t++) { // 1 pedido/tick
            int alvo = t % 3;          // a vez de cada um
            if (menos) for (int i = 0; i < 3; i++)
                if (ativas(fins.get(i), t)
                    < ativas(fins.get(alvo), t)) alvo = i;
            int fim = Math.max(t, livreEm[alvo])
                + DURACAO[alvo];
            livreEm[alvo] = fim;
            fins.get(alvo).add(fim);
            qtd[alvo]++;
            pior[alvo] = Math.max(pior[alvo], fim - t);
        }
        System.out.println(nome + "  pedidos "
            + Arrays.toString(qtd) + "  pior espera "
            + Arrays.toString(pior) + " ticks");
    }

    static long ativas(List<Integer> fins, int t) {
        return fins.stream().filter(f -> f > t).count();
    }
}
```

```output
round robin     pedidos [20, 20, 20]  pior espera [1, 1, 43] ticks
menos conexões  pedidos [30, 20, 10]  pior espera [1, 1, 5] ticks
```

```notes
19 = "Round robin: a vez de cada um, sem olhar a carga."
20 = "Least connections: troca para quem tem menos pedidos em andamento."
28 = "A pior espera da app-3 explode no rodízio: por isso se olha o p99, não a média."
```

```rust name=balanceador.rs
// ticks para atender: a app-3 é 5x mais lenta
const DURACAO: [usize; 3] = [1, 1, 5];

fn ativas(fins: &[usize], t: usize) -> usize {
    fins.iter().filter(|&&f| f > t).count()
}

fn rodar(nome: &str, menos: bool) {
    let (mut livre_em, mut qtd, mut pior) = ([0; 3], [0; 3], [0; 3]);
    let mut fins: [Vec<usize>; 3] = Default::default();
    for t in 0..60 { // 1 pedido/tick
        let mut alvo = t % 3; // a vez de cada um
        if menos {
            for i in 0..3 {
                if ativas(&fins[i], t) < ativas(&fins[alvo], t) {
                    alvo = i;
                }
            }
        }
        let fim = t.max(livre_em[alvo]) + DURACAO[alvo];
        livre_em[alvo] = fim;
        fins[alvo].push(fim);
        qtd[alvo] += 1;
        pior[alvo] = pior[alvo].max(fim - t);
    }
    println!("{nome}  pedidos {qtd:?}  pior espera {pior:?} ticks");
}

fn main() {
    rodar("round robin   ", false);
    rodar("menos conexões", true);
}
```

```output
round robin     pedidos [20, 20, 20]  pior espera [1, 1, 43] ticks
menos conexões  pedidos [30, 20, 10]  pior espera [1, 1, 5] ticks
```

```notes
12 = "Round robin: a vez de cada um, sem olhar a carga."
13 = "Least connections: troca para quem tem menos pedidos em andamento."
24 = "A pior espera da app-3 explode no rodízio: por isso se olha o p99, não a média."
```

```python name=balanceador.py
# ticks para atender: app-3 é 5x mais lento
DURACAO = [1, 1, 5]


def ativas(fins: list[int], t: int) -> int:
    return sum(fim > t for fim in fins)


def rodar(nome: str, menos: bool) -> None:
    livre_em, total, pior = [0] * 3, [0] * 3, [0] * 3
    fins: list[list[int]] = [[], [], []]
    for t in range(60):  # 1 pedido/tick
        alvo = t % 3  # a vez de cada um
        if menos:
            alvo = min([alvo, 0, 1, 2], key=lambda i: ativas(fins[i], t))
        fim = max(t, livre_em[alvo]) + DURACAO[alvo]
        livre_em[alvo] = fim
        fins[alvo].append(fim)
        total[alvo] += 1
        pior[alvo] = max(pior[alvo], fim - t)
    print(f"{nome}  pedidos {total}  pior espera {pior} ticks")


rodar("round robin     ", False)
rodar("menos conexões  ", True)
```

```output
round robin       pedidos [20, 20, 20]  pior espera [1, 1, 43] ticks
menos conexões    pedidos [30, 20, 10]  pior espera [1, 1, 5] ticks
```

```notes
13 = "Round robin: a vez de cada um, sem olhar a carga."
15 = "Least connections: troca para quem tem menos pedidos em andamento."
25 = "A pior espera do app-3 explode no revezamento: por isso se olha o p99, não a média."
```

```go name=balanceador.go
package main

import "fmt"

// ticks para atender: app-3 e 5x mais lento
var duracao = [3]int{1, 1, 5}

func ativas(fins []int, t int) (n int) {
	for _, fim := range fins {
		if fim > t {
			n++
		}
	}
	return n
}

func rodar(nome string, menos bool) {
	var livreEm, total, pior [3]int
	var fins [3][]int
	for t := range 60 { // 1 pedido/tick
		alvo := t % 3 // a vez de cada um
		if menos {
			for i := range 3 {
				if ativas(fins[i], t) < ativas(fins[alvo], t) {
					alvo = i
				}
			}
		}
		fim := max(t, livreEm[alvo]) + duracao[alvo]
		livreEm[alvo] = fim
		fins[alvo] = append(fins[alvo], fim)
		total[alvo]++
		pior[alvo] = max(pior[alvo], fim-t)
	}
	fmt.Println(nome, " pedidos", total,
		" pior espera", pior, "ticks")
}

func main() {
	rodar("round robin     ", false)
	rodar("menos conexoes  ", true)
}
```

```output
round robin       pedidos [20 20 20]  pior espera [1 1 43] ticks
menos conexoes    pedidos [30 20 10]  pior espera [1 1 5] ticks
```

```notes
21 = "Round robin: a vez de cada um, sem olhar a carga."
24 = "Least connections: troca para quem tem menos pedidos em andamento."
33 = "A pior espera do app-3 explode no rodízio: por isso se olha o p99, não a média."
```

```typescript name=balanceador.ts
// ticks para atender: app-3 é 5x mais lento
const duracao = [1, 1, 5];

function rodar(nome: string, menos: boolean): void {
  const fins: number[][] = [[], [], []];
  const livreEm = [0, 0, 0];
  const total = [0, 0, 0];
  const pior = [0, 0, 0];
  for (let t = 0; t < 60; t++) {
    // 1 pedido por tick
    let alvo = t % 3; // a vez de cada um
    if (menos) {
      const ativas = fins.map(
        (f) => f.filter((fim) => fim > t).length,
      );
      const minimo = Math.min(...ativas);
      if (ativas[alvo] > minimo) alvo = ativas.indexOf(minimo);
    }
    const fim = Math.max(t, livreEm[alvo]) + duracao[alvo];
    livreEm[alvo] = fim;
    fins[alvo].push(fim);
    total[alvo]++;
    pior[alvo] = Math.max(pior[alvo], fim - t);
  }
  const lista = (v: number[]) => `[${v.join(", ")}]`;
  console.log(
    `${nome} pedidos ${lista(total)}`,
    ` pior espera ${lista(pior)} ticks`,
  );
}

rodar("round robin    ", false);
rodar("menos conexões ", true);
```

```output
round robin     pedidos [20, 20, 20]  pior espera [1, 1, 43] ticks
menos conexões  pedidos [30, 20, 10]  pior espera [1, 1, 5] ticks
```

```notes
11 = "Round robin: a vez de cada um, sem olhar a carga."
17 = "Least connections: troca para quem tem menos pedidos em andamento."
23 = "A pior espera do app-3 explode no rodízio: por isso se olha o p99, não a média."
```

```kotlin name=balanceador.kt
// ticks para atender: a app-3 é 5x mais lenta
val duracao = intArrayOf(1, 1, 5)

fun rodar(nome: String, menos: Boolean) {
    val livreEm = IntArray(3)
    val pior = IntArray(3)
    val fins = List(3) { mutableListOf<Int>() }
    for (t in 0 until 60) { // 1 pedido por tick
        fun ativas(i: Int) = fins[i].count { it > t }
        val vez = t % 3    // a vez de cada um
        val alvo =
            if (!menos) vez
            else (listOf(vez) + (0..2)).minBy(::ativas)
        val fim = maxOf(t, livreEm[alvo]) + duracao[alvo]
        livreEm[alvo] = fim
        fins[alvo] += fim
        pior[alvo] = maxOf(pior[alvo], fim - t)
    }
    val qtd = fins.map { it.size }
    println("$nome  pedidos $qtd  " +
        "pior espera ${pior.toList()} ticks")
}

fun main() {
    rodar("round robin   ", menos = false)
    rodar("menos conexões", menos = true)
}
```

```output
round robin     pedidos [20, 20, 20]  pior espera [1, 1, 43] ticks
menos conexões  pedidos [30, 20, 10]  pior espera [1, 1, 5] ticks
```

```notes
10 = "Round robin: a vez de cada um, sem olhar a carga."
13 = "Menos conexões: troca para quem tem menos pedidos em andamento."
17 = "O pior caso da app-3 explode no rodízio: é por isso que se olha o p99, e não a média."
```

```php name=balanceador.php
<?php

declare(strict_types=1);

// ticks para atender: a app-3 é 5x mais lenta
const DURACAO = [1, 1, 5];

function rodar(string $nome, bool $menos): void
{
    $livreEm = $qtd = $pior = [0, 0, 0];
    $fins = [[], [], []];
    for ($t = 0; $t < 60; $t++) { // 1 pedido/tick
        $alvo = $t % 3;          // a vez de cada um
        if ($menos) {
            $ativas = array_map(
                fn (array $f): int => count(array_filter($f, fn (int $fim): bool => $fim > $t)),
                $fins,
            );
            foreach ($ativas as $i => $n) {
                if ($n < $ativas[$alvo]) {
                    $alvo = $i;
                }
            }
        }
        $fim = max($t, $livreEm[$alvo]) + DURACAO[$alvo];
        $livreEm[$alvo] = $fim;
        $fins[$alvo][] = $fim;
        $qtd[$alvo]++;
        $pior[$alvo] = max($pior[$alvo], $fim - $t);
    }
    echo $nome, "  pedidos [", implode(", ", $qtd),
        "]  pior espera [", implode(", ", $pior), "] ticks\n";
}

rodar("round robin   ", false);
rodar("menos conexões", true);
```

```output
round robin     pedidos [20, 20, 20]  pior espera [1, 1, 43] ticks
menos conexões  pedidos [30, 20, 10]  pior espera [1, 1, 5] ticks
```

```notes
13 = "Round robin: a vez de cada um, sem olhar a carga."
14 = "Menos conexões: troca para quem tem menos pedidos em andamento."
29 = "A pior espera da app-3 dispara no rodízio: por isso se olha o p99, não a média."
```

## upstream.conf

{{quiz:c3-trap-1}}

# Sair da roda sem derrubar ninguém

- O balanceador percebe a saída de dois jeitos: passivo (erros no tráfego real) ou ativo (chama um endpoint).
- Readiness: "posso receber tráfego?". Liveness: "estou travado, me reinicie?". Liveness nunca depende do banco.
- Deploy sem erro: sair da roda, drenar o que está em andamento, só então parar.

## ideia.md

```md
# Sair, drenar, parar
- **Passivo**: o balanceador conta falhas do tráfego real (`max_fails`). **Ativo**: chama um endpoint (no Nginx, só na versão comercial).
- **Readiness**: "posso receber tráfego?". **Liveness**: "estou travado, me reinicie?".
- Liveness nunca depende do banco: uma queda reinicia todos os pods juntos.
- Deploy: sair da roda, drenar o que está em andamento, parar.
```

```notes
3 = "O Spring Boot já monta o liveness sem indicadores externos. As probes ligam sozinhas no Kubernetes."
```

```panel
kind = "flow"
title = "A ordem do deploy"
steps = [
  "readiness falha / preStop sleep 10",
  "balanceador tira da roda",
  "SIGTERM (sinal de término): graceful termina o que está em curso",
  "processo para",
]
```

```panel
kind = "list"
track = "java"
title = "O essencial do YAML (YAML Não É Linguagem de Marcação)"
caption = "A corrida exata entre endpoints e SIGTERM está em Kubernetes além do básico."
items = [
  "`server.shutdown: graceful` (padrão desde o Boot 3.4)",
  "`spring.lifecycle.timeout-per-shutdown-phase: 20s`",
  "`readinessProbe` em `/actuator/health/readiness`",
  "`livenessProbe` em `/actuator/health/liveness`",
  "`terminationGracePeriodSeconds: 40`",
]
```

```panel
kind = "list"
track = "php"
title = "O essencial no PHP-FPM"
items = [
  "No PHP-FPM, o passo de parada do fluxo acima usa SIGQUIT, não SIGTERM.",
  "`process_control_timeout = 20s`: sem ele, o SIGQUIT não espera os pedidos em andamento.",
  "Pare com SIGQUIT (o `STOPSIGNAL` da imagem oficial); SIGTERM corta na hora.",
  "`readinessProbe` em `/health/ready`, `livenessProbe` em `/health/live`",
  "`terminationGracePeriodSeconds: 40`",
]
```

## incidente-deploy.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- L4 não escreve X-Forwarded-For: o IP do cliente volta pelo PROXY protocol, ligado nos dois lados.
- gRPC sobre HTTP/2 num L4 prende cada cliente a um pod. Hash consistente move só os vizinhos quando N muda.
- Retries multiplicam entre camadas: 3 × 3 × 3 = 27.

## incidente-grpc.log

{{quiz:c5-incident-1}}

## ip-e-tls.md

```md
# O IP e o TLS com um L4 na frente
- L4 não escreve `X-Forwarded-For`. O IP volta pelo **PROXY protocol**: um cabeçalho no início da conexão.
- **Passthrough** lê só o **SNI** (Server Name Indication, Indicação do Nome do Servidor) e perde tudo de L7.
- **Recriptografar** mantém o L7, mas `proxy_ssl_verify` e `proxy_ssl_server_name` vêm desligados.
```

```notes
2 = "v1 é texto: `PROXY TCP4 200.150.10.7 10.0.0.5 51234 443`. Ligar só no Nginx derruba até o health check."
4 = "Sem os dois, o Nginx aceita qualquer certificado. Para mTLS (mutual TLS, TLS mútuo), use `proxy_ssl_certificate`."
```

```panel
kind = "table"
title = "TLS até a aplicação"
header = ["Modelo", "O que se perde"]
rows = [
  ["Passthrough", "rota por caminho, rate limit por URL, log da requisição"],
  ["Recriptografar", "nada de L7, mas exige verificar o certificado"],
]
```

## HashAnel.java

```java
import java.util.*;

public class HashAnel {
    static long hash(String s) {
        long h = 0xcbf29ce484222325L; // FNV-1a
        for (char c : s.toCharArray()) {
            h ^= c;
            h *= 0x100000001b3L;
        }
        h ^= h >>> 33; // mistura os bits
        h *= 0xff51afd7ed558ccdL;
        return h ^ (h >>> 33);
    }

    static TreeMap<Long, Integer> montar(int n) {
        var anel = new TreeMap<Long, Integer>();
        for (int s = 0; s < n; s++)
            for (int v = 0; v < 100; v++) // virtuais
                anel.put(hash("srv" + s + "#" + v), s);
        return anel;
    }

    static int dono(TreeMap<Long, Integer> a, String k) {
        var e = a.ceilingEntry(hash(k));
        if (e == null) e = a.firstEntry(); // fecha o anel
        return e.getValue();
    }

    public static void main(String[] args) {
        var com3 = montar(3);
        var com4 = montar(4);
        int simples = 0, consistente = 0;
        for (int i = 0; i < 10_000; i++) {
            String k = "tenant-" + i;
            if (Math.floorMod(hash(k), 3)
                != Math.floorMod(hash(k), 4)) simples++;
            if (dono(com3, k) != dono(com4, k))
                consistente++;
        }
        System.out.println("hash % N: " + simples / 100
            + "% das chaves mudaram");
        System.out.println("anel: " + consistente / 100
            + "% mudaram");
    }
}
```

```output
hash % N: 74% das chaves mudaram
anel: 24% mudaram
```

```notes
18 = "Esse anel é o ketama do `hash $tenant consistent` do Nginx. O Maglev, do Envoy, espalha mais uniforme."
35 = "Com `hash % N`, passar de 3 para 4 servidores remapeia quase tudo: o deploy zera os caches."
37 = "No anel, só os vizinhos do novo servidor mudam. Um tenant gigante ainda sobrecarrega a instância dele: bounded load transborda."
```

```rust name=hash_anel.rs
use std::collections::BTreeMap;

fn hash(s: &str) -> i64 {
    let mut h: u64 = 0xcbf29ce484222325; // FNV-1a
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h ^= h >> 33; // mistura os bits
    h = h.wrapping_mul(0xff51afd7ed558ccd);
    (h ^ (h >> 33)) as i64
}

fn montar(n: usize) -> BTreeMap<i64, usize> {
    let mut anel = BTreeMap::new();
    for s in 0..n {
        for v in 0..100 { // virtuais
            anel.insert(hash(&format!("srv{s}#{v}")), s);
        }
    }
    anel
}

fn dono(a: &BTreeMap<i64, usize>, k: &str) -> usize {
    let mut depois = a.range(hash(k)..);
    let (_, s) = depois.next().or(a.iter().next()).unwrap(); // fecha o anel
    *s
}

fn main() {
    let (com3, com4) = (montar(3), montar(4));
    let (mut simples, mut consistente) = (0, 0);
    for i in 0..10_000 {
        let k = format!("tenant-{i}");
        if hash(&k).rem_euclid(3) != hash(&k).rem_euclid(4) {
            simples += 1;
        }
        if dono(&com3, &k) != dono(&com4, &k) {
            consistente += 1;
        }
    }
    println!("hash % N: {}% das chaves mudaram", simples / 100);
    println!("anel: {}% mudaram", consistente / 100);
}
```

```output
hash % N: 74% das chaves mudaram
anel: 24% mudaram
```

```notes
14 = "Esse anel é o ketama do `hash $tenant consistent` do Nginx. O Maglev, do Envoy, espalha mais uniforme."
35 = "Com `hash % N`, passar de 3 para 4 servidores remapeia quase tudo: o deploy zera os caches."
38 = "No anel, só os vizinhos do novo servidor mudam. Um tenant gigante ainda sobrecarrega a instância dele: bounded load transborda."
```

```python name=hash_anel.py
from bisect import bisect_left

MASCARA = 2**64 - 1  # int do Python não estoura


def hash_estavel(s: str) -> int:
    h = 0xCBF29CE484222325  # FNV-1a
    for byte in s.encode():
        h = ((h ^ byte) * 0x100000001B3) & MASCARA
    h = ((h ^ (h >> 33)) * 0xFF51AFD7ED558CCD) & MASCARA  # mistura
    return h ^ (h >> 33)


def montar(n: int) -> list[tuple[int, int]]:
    return sorted(
        (hash_estavel(f"srv{s}#{v}"), s)
        for s in range(n)
        for v in range(100)  # virtuais
    )


def dono(anel: list[tuple[int, int]], chave: str) -> int:
    i = bisect_left(anel, (hash_estavel(chave),))
    return anel[i % len(anel)][1]  # fecha o anel


com3, com4 = montar(3), montar(4)
simples = consistente = 0
for i in range(10_000):
    chave = f"tenant-{i}"
    simples += hash_estavel(chave) % 3 != hash_estavel(chave) % 4
    consistente += dono(com3, chave) != dono(com4, chave)
print(f"hash % N: {simples // 100}% das chaves mudaram")
print(f"anel: {consistente // 100}% mudaram")
```

```output
hash % N: 75% das chaves mudaram
anel: 24% mudaram
```

```notes
6 = "O `hash()` embutido de uma `str` muda a cada execução do Python: dois processos discordariam."
31 = "Com `hash % N`, ir de 3 para 4 servidores remapeia quase tudo: o deploy apaga os caches."
32 = "No anel, só mudam os vizinhos do servidor novo. Um tenant gigante ainda lota a instância: o bounded load transborda."
```

```go name=hash_anel.go
package main

import (
	"cmp"
	"fmt"
	"hash/fnv"
	"io"
	"slices"
)

func hash(s string) uint64 {
	f := fnv.New64a()
	io.WriteString(f, s)
	h := f.Sum64()
	h ^= h >> 33 // mistura os bits
	h *= 0xff51afd7ed558ccd
	return h ^ (h >> 33)
}

type ponto struct {
	em       uint64
	servidor int
}

func montar(n int) []ponto {
	var anel []ponto
	for s := range n {
		for v := range 100 { // virtuais
			chave := fmt.Sprintf("srv%d#%d", s, v)
			anel = append(anel, ponto{hash(chave), s})
		}
	}
	slices.SortFunc(anel, func(a, b ponto) int {
		return cmp.Compare(a.em, b.em)
	})
	return anel
}

func dono(anel []ponto, chave string) int {
	i, _ := slices.BinarySearchFunc(anel, hash(chave),
		func(p ponto, h uint64) int {
			return cmp.Compare(p.em, h)
		})
	return anel[i%len(anel)].servidor // fecha o anel
}

func main() {
	com3, com4 := montar(3), montar(4)
	simples, consistente := 0, 0
	for i := range 10_000 {
		chave := fmt.Sprintf("tenant-%d", i)
		if hash(chave)%3 != hash(chave)%4 {
			simples++
		}
		if dono(com3, chave) != dono(com4, chave) {
			consistente++
		}
	}
	fmt.Printf("hash %% N: %d%% das chaves mudaram\n", simples/100)
	fmt.Printf("anel: %d%% mudaram\n", consistente/100)
}
```

```output
hash % N: 75% das chaves mudaram
anel: 24% mudaram
```

```notes
11 = "`hash/maphash` usa uma semente aleatória: duas instâncias discordariam. `hash/fnv` dá o mesmo número em todo lugar."
44 = "No anel, só mudam os vizinhos do servidor novo. Um tenant gigante ainda sobrecarrega a instância dele: o bounded load transborda."
52 = "Com `hash % N`, ir de 3 para 4 servidores remapeia quase tudo: o deploy zera os caches."
```

```typescript name=hash_anel.ts
import { createHash } from "node:crypto";

// o mesmo número em qualquer processo
function hash(texto: string): number {
  const resumo = createHash("sha1").update(texto).digest();
  return resumo.readUInt32BE(0);
}

type Ponto = { em: number; servidor: number };

function montar(n: number): Ponto[] {
  const anel: Ponto[] = [];
  for (let s = 0; s < n; s++) {
    for (let v = 0; v < 100; v++) {
      anel.push({ em: hash(`srv${s}#${v}`), servidor: s });
    }
  }
  return anel.sort((a, b) => a.em - b.em);
}

// 1º ponto no sentido do relógio (busca binária)
function dono(anel: Ponto[], chave: string): number {
  const h = hash(chave);
  let [ini, fim] = [0, anel.length];
  while (ini < fim) {
    const meio = (ini + fim) >> 1;
    if (anel[meio].em < h) ini = meio + 1;
    else fim = meio;
  }
  return anel[ini % anel.length].servidor; // fecha o anel
}

const [com3, com4] = [montar(3), montar(4)];
let simples = 0;
let consistente = 0;
for (let i = 0; i < 10_000; i++) {
  const chave = `tenant-${i}`;
  if (hash(chave) % 3 !== hash(chave) % 4) simples++;
  if (dono(com3, chave) !== dono(com4, chave)) consistente++;
}
const pct = (n: number) => Math.floor(n / 100);
console.log(`hash % N: ${pct(simples)}% das chaves mudaram`);
console.log(`anel: ${pct(consistente)}% mudaram`);
```

```output
hash % N: 75% das chaves mudaram
anel: 26% mudaram
```

```notes
5 = "Um hash com semente aleatória faria duas instâncias discordarem. O SHA-1 (Secure Hash Algorithm) dá o mesmo número em todo lugar."
30 = "No anel, só mudam os vizinhos do servidor novo. Um tenant gigante ainda sobrecarrega a instância dele: o bounded load transborda."
38 = "Com `hash % N`, ir de 3 para 4 servidores remapeia quase tudo: o deploy zera os caches."
```

```kotlin name=hash_anel.kt
import java.util.TreeMap

fun hash(chave: String): Long {
    var h = 0xcbf29ce484222325uL // FNV-1a
    for (c in chave)
        h = (h xor c.code.toULong()) * 0x100000001b3uL
    h = h xor (h shr 33) // mistura os bits
    h *= 0xff51afd7ed558ccduL
    return (h xor (h shr 33)).toLong()
}

fun anel(servidores: Int) = TreeMap<Long, Int>().apply {
    for (s in 0 until servidores)
        repeat(100) { put(hash("srv$s#$it"), s) } // virtuais
}

fun TreeMap<Long, Int>.dono(chave: String): Int =
    (ceilingEntry(hash(chave)) ?: firstEntry()) // fecha o anel
        .value

fun main() {
    val com3 = anel(3)
    val com4 = anel(4)
    val chaves = List(10_000) { "tenant-$it" }
    val simples = chaves.count { hash(it).mod(3) != hash(it).mod(4) }
    val consistente = chaves.count {
        com3.dono(it) != com4.dono(it)
    }
    println("hash % N: ${simples / 100}% das chaves mudaram")
    println("anel: ${consistente / 100}% mudaram")
}
```

```output
hash % N: 74% das chaves mudaram
anel: 24% mudaram
```

```notes
14 = "Este anel é o ketama do `hash $tenant consistent` do Nginx. O Maglev, do Envoy, espalha mais parelho."
25 = "Com `hash % N`, ir de 3 para 4 servidores remapeia quase tudo: o deploy zera os caches."
26 = "No anel, só muda quem é vizinho do servidor novo. Tenant gigante ainda estoura a instância dele: o bounded load transborda."
```

```php name=hash_anel.php
<?php

declare(strict_types=1);

// 16 dígitos hex: mesma entrada, mesmo valor em todo processo
function espalhar(string $chave): string
{
    return hash("xxh64", $chave);
}

/** @return list<array{string, int}> */
function montar(int $n): array
{
    $anel = [];
    for ($s = 0; $s < $n; $s++) {
        for ($v = 0; $v < 100; $v++) { // virtuais
            $anel[] = [espalhar("srv$s#$v"), $s];
        }
    }
    usort($anel, fn (array $a, array $b): int => strcmp($a[0], $b[0]));
    return $anel;
}

/** @param list<array{string, int}> $anel */
function dono(array $anel, string $chave): int
{
    $ponto = espalhar($chave);
    $ini = 0;
    $fim = count($anel);
    while ($ini < $fim) { // 1º ponto do anel >= chave
        $meio = intdiv($ini + $fim, 2);
        if (strcmp($anel[$meio][0], $ponto) < 0) {
            $ini = $meio + 1;
        } else {
            $fim = $meio;
        }
    }
    return $anel[$ini % count($anel)][1]; // fecha o anel
}

$com3 = montar(3);
$com4 = montar(4);
$simples = $consistente = 0;
for ($i = 0; $i < 10_000; $i++) {
    $chave = "tenant-$i";
    $h = hexdec(substr(espalhar($chave), 0, 8));
    if ($h % 3 !== $h % 4) {
        $simples++;
    }
    if (dono($com3, $chave) !== dono($com4, $chave)) {
        $consistente++;
    }
}
echo "hash % N: ", intdiv($simples, 100), "% das chaves mudaram\n";
echo "anel: ", intdiv($consistente, 100), "% mudaram\n";
```

```output
hash % N: 74% das chaves mudaram
anel: 20% mudaram
```

```notes
17 = "Este anel é o ketama do `hash $tenant consistent` do Nginx. O Maglev, do Envoy, espalha mais uniforme."
47 = "Com `hash % N`, passar de 3 para 4 servidores muda o dono da maioria das chaves: o deploy zera os caches."
50 = "No anel, só mudam de dono as chaves que o servidor novo assume. Um tenant gigante ainda sobrecarrega a instância dele."
```

```panel
kind = "list"
title = "Afinidade e retry"
items = [
  "**Sticky session**: um cookie diz a instância. Serve para sessão guardada na memória, custa equilíbrio e perde a sessão se a instância morre.",
  "Retry em várias camadas multiplica: cliente, Nginx e serviço com 3 tentativas cada viram até 27 chamadas, justo com o sistema fraco.",
  "Espera exponencial com variação aleatória (**backoff com jitter**) evita que as tentativas cheguem todas juntas.",
]
```
