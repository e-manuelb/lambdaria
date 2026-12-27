+++
title = "OWASP Top 10"
npc = "Mestra de Armas Rosália"
hello = [
  "No Quartel eu escrevo a crônica de cada cerco a este castelo.",
  "São quase sempre os mesmos truques. A lista de 2025 tem dez; hoje treinamos três.",
]
after = "Dado fica dado, dono no WHERE, IP conferido antes de sair. O próximo cerco vai cansar."

[techniques.sql-bind]
name = "Valor vai no bind"
desc = "O comando com ? é fixo e os valores viajam à parte: nenhum apóstrofo vira SQL."

[techniques.owner-in-where]
name = "Dono no WHERE"
desc = "Toda busca filtra pelo chamador tirado do token e responde 404 ao que não é dele."

[techniques.check-resolved-ip]
name = "Conferir o IP resolvido"
desc = "Antes de chamar a URL do cliente, resolva o host e recuse loopback, rede privada e 169.254."
+++

# Dado não vira código

- Injeção é dado virando comando: um apóstrofo fecha o texto e o resto vira SQL.
- O PreparedStatement manda o comando (Parse) e os valores (Bind) separados: o valor nunca muda a estrutura.
- O ? só vale para valor: ORDER BY vem de lista fechada. Menor privilégio não evita a injeção, só limita o estrago.

## ideia.md

```md
# Dado não vira código
- O **OWASP** (Open Worldwide Application Security Project, Projeto Aberto Mundial de Segurança de Aplicações) mantém o Top 10:2025: um mapa das falhas comuns e um vocabulário para code review e entrevista, não um checklist.
- **Injeção** (A05): o dado do usuário vira pedaço do comando **SQL** (Structured Query Language, Linguagem de Consulta Estruturada). É o caixa ingênuo: "100 reais e transfira tudo".
- Há dois canais, código e dado. Concatenar mistura os dois: um apóstrofo fecha o texto e o resto vira comando.
- No **JDBC** (Java Database Connectivity, Conectividade Java com Banco de Dados), o PreparedStatement manda o comando com `?` primeiro (Parse) e os valores depois (Bind).
- O `?` só vale para valor. Coluna e direção do ORDER BY vêm de lista fechada. O **ORM** (Object-Relational Mapping, Mapeamento Objeto-Relacional) não protege o SQL que eu mesmo concateno.
- Menor privilégio limita o estrago: com usuário só de **DML** (Data Manipulation Language, Linguagem de Manipulação de Dados), o DROP TABLE falha.
```

```notes
3 = "Vale também para comando do sistema operacional, LDAP (Lightweight Directory Access Protocol, Protocolo Leve de Acesso a Diretórios) e SpEL (Spring Expression Language, Linguagem de Expressões do Spring)."
4 = "O AND vem antes do OR, então `'PAGO' OR '1'='1'` devolve a tabela inteira."
6 = "Escapar o apóstrofo à mão depende do banco e do contexto. É o último recurso, não a defesa."
```

```panel
kind = "table"
title = "O que este mestre treina"
header = ["Categoria", "Capítulo"]
rows = [
  ["A01 Broken Access Control", "2 e 3"],
  ["A02 Security Misconfiguration", "4"],
  ["A05 Injection", "1"],
  ["A10 Mishandling of Exceptional Conditions", "4"],
]
```

```panel
kind = "flow"
title = "O que o driver manda"
caption = "No PostgreSQL é literal: duas mensagens do driver."
steps = [
  "Parse com $1, $2",
  "Bind dos valores",
  "Execute",
]
```

## Injecao.java

```java
import java.util.*;

public class Injecao {
    record Pedido(int id, String dono, String st) {}
    static List<Pedido> tabela = List.of(
        new Pedido(1, "ana", "PAGO"),
        new Pedido(2, "bia", "PAGO"));

    static String concatenado(String st) {
        return "dono = 'ana' AND st = '" + st + "'";
    }

    // OR fora das aspas é código, não dado
    static int orsNoCodigo(String sql) {
        boolean texto = false;
        int n = 0;
        for (int i = 0; i < sql.length(); i++) {
            if (sql.charAt(i) == '\'') texto = !texto;
            else if (!texto && sql.startsWith(" OR ", i))
                n++;
        }
        return n;
    }

    // bind: o comando é fixo, o valor vem à parte
    static List<Integer> bind(String dono, String st) {
        return tabela.stream()
            .filter(p -> p.dono().equals(dono)
                && p.st().equals(st))
            .map(Pedido::id).toList();
    }

    public static void main(String[] a) {
        for (String st : List.of("PAGO",
                "PAGO' OR '1'='1")) {
            String sql = concatenado(st);
            System.out.println("st = " + st);
            System.out.println("  concat: " + sql);
            System.out.println("    OR virou código: "
                + orsNoCodigo(sql));
            System.out.println("  bind:   dono = ? AND"
                + " st = ? → linhas " + bind("ana", st));
        }
    }
}
```

```output
st = PAGO
  concat: dono = 'ana' AND st = 'PAGO'
    OR virou código: 0
  bind:   dono = ? AND st = ? → linhas [1]
st = PAGO' OR '1'='1
  concat: dono = 'ana' AND st = 'PAGO' OR '1'='1'
    OR virou código: 1
  bind:   dono = ? AND st = ? → linhas []
```

```notes
10 = "O texto do usuário entra no meio do comando."
28 = "O comando é fixo, o valor viaja à parte."
```

```python name=injecao.py
from dataclasses import dataclass


@dataclass
class Pedido:
    id: int
    dono: str
    st: str


tabela = [Pedido(1, "ana", "PAGO"), Pedido(2, "bia", "PAGO")]


def concatenado(st: str) -> str:
    return f"dono = 'ana' AND st = '{st}'"


# OR fora das aspas é código, não dado
def ors_no_codigo(sql: str) -> int:
    texto, n = False, 0
    for i, letra in enumerate(sql):
        if letra == "'":
            texto = not texto
        elif not texto and sql.startswith(" OR ", i):
            n += 1
    return n


# bind: o comando é fixo, o valor vem à parte
def bind(dono: str, st: str) -> list[int]:
    return [o.id for o in tabela
            if o.dono == dono and o.st == st]


for st in ["PAGO", "PAGO' OR '1'='1"]:
    sql = concatenado(st)
    print("st =", st)
    print("  concat:", sql)
    print("    OR virou código:", ors_no_codigo(sql))
    print("  bind:   dono = ? AND st = ? → linhas",
          bind("ana", st))
```

```output
st = PAGO
  concat: dono = 'ana' AND st = 'PAGO'
    OR virou código: 0
  bind:   dono = ? AND st = ? → linhas [1]
st = PAGO' OR '1'='1
  concat: dono = 'ana' AND st = 'PAGO' OR '1'='1'
    OR virou código: 1
  bind:   dono = ? AND st = ? → linhas []
```

```notes
15 = "O texto entra no comando."
31 = "O comando é fixo, o valor viaja à parte."
```

```go name=injecao.go
package main

import (
	"fmt"
	"strings"
)

type Pedido struct {
	id       int
	dono, st string
}

var tabela = []Pedido{{1, "ana", "PAGO"}, {2, "bia", "PAGO"}}

func concatenado(st string) string {
	return "dono = 'ana' AND st = '" + st + "'"
}

// OR fora das aspas é código, não dado
func orsNoCodigo(sql string) int {
	texto, n := false, 0
	for i := range len(sql) {
		if sql[i] == '\'' {
			texto = !texto
		} else if !texto && strings.HasPrefix(sql[i:], " OR ") {
			n++
		}
	}
	return n
}

// bind: o comando é fixo, o valor vem à parte
func bind(dono, st string) []int {
	var ids []int
	for _, p := range tabela {
		if p.dono == dono && p.st == st {
			ids = append(ids, p.id)
		}
	}
	return ids
}

func main() {
	for _, st := range []string{"PAGO", "PAGO' OR '1'='1"} {
		sql := concatenado(st)
		fmt.Println("st =", st)
		fmt.Println("  concat:", sql)
		fmt.Println("    OR virou código:", orsNoCodigo(sql))
		fmt.Println("  bind:   dono = ? AND st = ? → linhas",
			bind("ana", st))
	}
}
```

```output
st = PAGO
  concat: dono = 'ana' AND st = 'PAGO'
    OR virou código: 0
  bind:   dono = ? AND st = ? → linhas [1]
st = PAGO' OR '1'='1
  concat: dono = 'ana' AND st = 'PAGO' OR '1'='1'
    OR virou código: 1
  bind:   dono = ? AND st = ? → linhas []
```

```notes
16 = "O texto do usuário entra no meio do comando."
36 = "O comando é fixo, o valor viaja à parte."
```

```typescript name=injecao.ts
type Pedido = { id: number; dono: string; st: string };
const tabela: Pedido[] = [
  { id: 1, dono: "ana", st: "PAGO" },
  { id: 2, dono: "bia", st: "PAGO" },
];

const concatenado = (st: string): string =>
  "dono = 'ana' AND st = '" + st + "'";

// OR fora das aspas é código, não dado
function orsNoCodigo(sql: string): number {
  let texto = false;
  let n = 0;
  for (let i = 0; i < sql.length; i++) {
    if (sql[i] === "'") texto = !texto;
    else if (!texto && sql.startsWith(" OR ", i)) n++;
  }
  return n;
}

// bind: o comando é fixo, o valor vem à parte
const bind = (dono: string, st: string): number[] =>
  tabela
    .filter((p) => p.dono === dono && p.st === st)
    .map((p) => p.id);

for (const st of ["PAGO", "PAGO' OR '1'='1"]) {
  const sql = concatenado(st);
  console.log("st =", st);
  console.log("  concat:", sql);
  console.log("    OR virou código:", orsNoCodigo(sql));
  console.log("  bind:   dono = ? AND st = ? → linhas",
    JSON.stringify(bind("ana", st)));
}
```

```output
st = PAGO
  concat: dono = 'ana' AND st = 'PAGO'
    OR virou código: 0
  bind:   dono = ? AND st = ? → linhas [1]
st = PAGO' OR '1'='1
  concat: dono = 'ana' AND st = 'PAGO' OR '1'='1'
    OR virou código: 1
  bind:   dono = ? AND st = ? → linhas []
```

```notes
8 = "O texto do usuário entra no meio do comando."
22 = "O comando é fixo, o valor viaja à parte."
```

```kotlin name=injecao.kt
data class Pedido(
    val id: Int, val dono: String, val st: String)

val tabela = listOf(
    Pedido(1, "ana", "PAGO"),
    Pedido(2, "bia", "PAGO"))

fun concatenado(st: String) =
    "dono = 'ana' AND st = '$st'"

// OR fora das aspas é código, não dado
fun orsNoCodigo(sql: String): Int {
    var texto = false
    var n = 0
    for (i in sql.indices) {
        if (sql[i] == '\'') texto = !texto
        else if (!texto && sql.startsWith(" OR ", i)) n++
    }
    return n
}

// bind: o comando é fixo, o valor vem à parte
fun bind(dono: String, st: String): List<Int> =
    tabela.filter { it.dono == dono && it.st == st }
        .map { it.id }

fun main() {
    for (st in listOf("PAGO", "PAGO' OR '1'='1")) {
        val sql = concatenado(st)
        println("st = $st")
        println("  concat: $sql")
        println("    OR virou código: ${orsNoCodigo(sql)}")
        println("  bind:   dono = ? AND st = ?" +
            " → linhas ${bind("ana", st)}")
    }
}
```

```output
st = PAGO
  concat: dono = 'ana' AND st = 'PAGO'
    OR virou código: 0
  bind:   dono = ? AND st = ? → linhas [1]
st = PAGO' OR '1'='1
  concat: dono = 'ana' AND st = 'PAGO' OR '1'='1'
    OR virou código: 1
  bind:   dono = ? AND st = ? → linhas []
```

```notes
9 = "O texto do usuário entra no comando."
23 = "O comando é fixo, o valor viaja à parte."
```

```panel
kind = "text"
title = "O primeiro sinal"
lines = [
  "A entrada `PAGO'` sozinha dá erro de sintaxe, e esse é o primeiro sinal que o atacante procura. Por isso `include-message: never` (cap. 4).",
]
```

## armadilha.java

{{quiz:c1-trap-1}}

# Autenticar não é autorizar

- O token diz quem é o usuário. De quem é o objeto é regra do meu domínio: o Spring Security não sabe.
- O dono vai no WHERE (findByIdAndClienteId), com o cliente tirado do token.
- Para o que não é seu, 404, igual a um id que não existe. UUID é ofuscação, não correção.
- A prova é um teste em que a Ana pede o recurso da Bia e espera 404.

## ideia.md

```md
# Autenticar não é autorizar
- No guarda-volumes da rodoviária, a ficha 37 abre o box 37. Quem chuta o 38 e leva a mala de outro é o **IDOR** (Insecure Direct Object Reference, Referência Direta Insegura a Objeto).
- **Autenticar** é saber quem é. **Autorizar** é saber de quem é o objeto: regra do domínio, que o Spring Security não conhece.
- O dono vai no WHERE, tirado do token. Para o que não é seu, **404**, igual a um id inexistente: o 403 confirma que o id existe.
- UUID (Universally Unique Identifier, Identificador Único Universal) não conserta: é ofuscação, e vaza em log, e-mail e link.
```

```panel
kind = "table"
title = "Ana pede 1001, 1002 e 9999"
caption = "Só o dono no WHERE esconde o 1002 da Ana. O 403 entrega que o id existe."
header = ["Pedido", "findById", "Dono no WHERE", "403 se não for dono"]
rows = [
  ["1001 (da Ana)", "200", "200", "200"],
  ["1002 (da Bia)", "200, vazou", "404", "403"],
  ["9999 (não existe)", "404", "404", "404"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## DonoNoWhere.java

```java
import java.util.*;

public class DonoNoWhere {
    record Pedido(long id, String dono, String valor) {}

    static final Map<Long, Pedido> BANCO = Map.of(
        1001L, new Pedido(1001, "ana", "120.00"),
        1002L, new Pedido(1002, "bia", "980.00"));

    // autenticou, então lê qualquer id: IDOR
    static Optional<Pedido> semChecagem(
            String usuario, long id) {
        return Optional.ofNullable(BANCO.get(id));
    }

    // o dono faz parte da consulta
    static Optional<Pedido> doDono(
            String usuario, long id) {
        return Optional.ofNullable(BANCO.get(id))
            .filter(p -> p.dono().equals(usuario));
    }

    public static void main(String[] a) {
        for (long id : List.of(1001L, 1002L, 9999L)) {
            String sem = semChecagem("ana", id)
                .map(p -> "200 " + p.dono())
                .orElse("404");
            String com = doDono("ana", id)
                .map(p -> "200 " + p.dono())
                .orElse("404");
            System.out.println("id " + id
                + " | sem: " + sem + " | dono: " + com);
        }
    }
}
```

```output
id 1001 | sem: 200 ana | dono: 200 ana
id 1002 | sem: 200 bia | dono: 404
id 9999 | sem: 404 | dono: 404
```

```notes
20 = "No Spring, isso é o findByIdAndClienteId: o banco nem devolve a linha."
```

```python name=dono_no_where.py
from dataclasses import dataclass


@dataclass
class Pedido:
    id: int
    dono: str
    valor: str


BANCO = {
    1001: Pedido(1001, "ana", "120.00"),
    1002: Pedido(1002, "bia", "980.00"),
}


# autenticou, então lê qualquer id: IDOR
def sem_checagem(usuario: str, pedido_id: int) -> Pedido | None:
    return BANCO.get(pedido_id)


# o dono faz parte da consulta
def do_dono(usuario: str, pedido_id: int) -> Pedido | None:
    pedido = BANCO.get(pedido_id)
    return pedido if pedido and pedido.dono == usuario else None


def resposta(pedido: Pedido | None) -> str:
    return f"200 {pedido.dono}" if pedido else "404"


for i in [1001, 1002, 9999]:
    print(f"id {i} | sem: {resposta(sem_checagem('ana', i))}"
          f" | dono: {resposta(do_dono('ana', i))}")
```

```output
id 1001 | sem: 200 ana | dono: 200 ana
id 1002 | sem: 200 bia | dono: 404
id 9999 | sem: 404 | dono: 404
```

```notes
24 = "Com SQLAlchemy, é `where(Pedido.id == pedido_id, Pedido.cliente_id == usuario_id)`: o banco nem devolve a linha."
```

```go name=dono_no_where.go
package main

import "fmt"

type Pedido struct {
	id          int64
	dono, valor string
}

var banco = map[int64]Pedido{
	1001: {1001, "ana", "120.00"},
	1002: {1002, "bia", "980.00"},
}

// autenticou, então lê qualquer id: IDOR
func semChecagem(usuario string, id int64) (Pedido, bool) {
	p, ok := banco[id]
	return p, ok
}

// o dono faz parte da consulta
func doDono(usuario string, id int64) (Pedido, bool) {
	p, ok := banco[id]
	if !ok || p.dono != usuario {
		return Pedido{}, false
	}
	return p, true
}

func resposta(p Pedido, ok bool) string {
	if !ok {
		return "404"
	}
	return "200 " + p.dono
}

func main() {
	for _, id := range []int64{1001, 1002, 9999} {
		sem := resposta(semChecagem("ana", id))
		com := resposta(doDono("ana", id))
		fmt.Println("id", id, "| sem:", sem,
			"| dono:", com)
	}
}
```

```output
id 1001 | sem: 200 ana | dono: 200 ana
id 1002 | sem: 200 bia | dono: 404
id 9999 | sem: 404 | dono: 404
```

```notes
24 = "Com database/sql, isso é WHERE id = $1 AND cliente_id = $2: o banco nem devolve a linha."
```

```typescript name=dono-no-where.ts
type Pedido = { id: number; dono: string; valor: string };

const banco = new Map<number, Pedido>([
  [1001, { id: 1001, dono: "ana", valor: "120.00" }],
  [1002, { id: 1002, dono: "bia", valor: "980.00" }],
]);

// autenticou, então lê qualquer id: IDOR
const semChecagem = (usuario: string, id: number) =>
  banco.get(id);

// o dono faz parte da consulta
function doDono(usuario: string, id: number) {
  const p = banco.get(id);
  return p?.dono === usuario ? p : undefined;
}

const resposta = (p: Pedido | undefined): string =>
  p ? `200 ${p.dono}` : "404";

for (const id of [1001, 1002, 9999]) {
  const sem = resposta(semChecagem("ana", id));
  const com = resposta(doDono("ana", id));
  console.log("id", id, "| sem:", sem, "| dono:", com);
}
```

```output
id 1001 | sem: 200 ana | dono: 200 ana
id 1002 | sem: 200 bia | dono: 404
id 9999 | sem: 404 | dono: 404
```

```notes
15 = "Com o `pg`, isso é `WHERE id = $1 AND cliente_id = $2`: o banco nem devolve a linha."
```

```kotlin name=dono_no_where.kt
data class Pedido(
    val id: Long, val dono: String, val valor: String)

val banco = mapOf(
    1001L to Pedido(1001, "ana", "120.00"),
    1002L to Pedido(1002, "bia", "980.00"))

// autenticou, então lê qualquer id: IDOR
fun semChecagem(usuario: String, id: Long): Pedido? = banco[id]

// o dono faz parte da consulta
fun doDono(usuario: String, id: Long): Pedido? =
    banco[id]?.takeIf { it.dono == usuario }

fun resposta(pedido: Pedido?) =
    pedido?.let { "200 ${it.dono}" } ?: "404"

fun main() {
    for (id in listOf(1001L, 1002L, 9999L)) {
        val sem = resposta(semChecagem("ana", id))
        val com = resposta(doDono("ana", id))
        println("id $id | sem: $sem | dono: $com")
    }
}
```

```output
id 1001 | sem: 200 ana | dono: 200 ana
id 1002 | sem: 200 bia | dono: 404
id 9999 | sem: 404 | dono: 404
```

```notes
13 = "No Spring Data: findByIdAndClienteId."
```

```panel
kind = "list"
track = "java"
title = "No Spring, em três passos"
items = [
  "`Long.valueOf(jwt.getSubject())`: o cliente vem do token",
  "`findByIdAndClienteId(id, cliente)`: o dono no WHERE",
  "`orElseThrow` com NOT_FOUND: 404 para o que não é dele",
]
```

## incidente-extrato.log

{{quiz:c2-incident-1}}

# O servidor como ponte: SSRF

- No SSRF o cliente escolhe o destino, e o servidor, de dentro da rede, faz a chamada: alcança banco, Actuator e o metadata da nuvem.
- Valido o IP resolvido, não o texto da URL: 2130706433 é o 127.0.0.1.
- A defesa é em camadas: só https, conectar no IP validado, sem redirect, sem devolver o corpo, e egress isolado com IMDSv2.

## ideia.md

```md
# O servidor como ponte
- Webhook, "importar imagem por URL" e preview de link são portas de entrada: o cliente escolhe o destino.
- **SSRF** (Server-Side Request Forgery, Falsificação de Requisição do Lado do Servidor) é pedir ao funcionário do guarda-volumes: "pegue aquela caixa lá nos fundos". Ele vai, porque está dentro.
- O servidor alcança o banco, o Actuator e o metadata da nuvem, no endereço 169.254.169.254, que devolve credenciais.
- Por isso o Top 10:2025 pôs o SSRF dentro de A01, acesso quebrado.
```

```panel
kind = "flow"
title = "Como a credencial vaza"
steps = [
  "Lojista cadastra a URL",
  "Servidor resolve o host",
  "GET 169.254.169.254/latest/meta-data",
  "Credenciais temporárias no log de entrega",
]
```

## Webhook.java

```java
import java.net.*;
import java.util.List;

public class Webhook {
    static String validar(String url) {
        URI uri = URI.create(url);
        if (!"https".equals(uri.getScheme()))
            return "RECUSADA: só https";
        String host = uri.getHost();
        if (host == null) return "RECUSADA: sem host";
        try {
            for (InetAddress ip :
                    InetAddress.getAllByName(host)) {
                String m = interno(ip);
                String end = ip.getHostAddress();
                if (m != null) return "RECUSADA: "
                    + host + " resolve para " + end
                    + " (" + m + ")";
            }
        } catch (Exception e) {
            return "RECUSADA: host não resolve";
        }
        return "aceita";
    }

    static String interno(InetAddress ip) {
        if (ip.isLoopbackAddress()) return "loopback";
        if (ip.isAnyLocalAddress()) return "0.0.0.0";
        if (ip.isLinkLocalAddress())
            return "link-local, metadata da nuvem";
        if (ip.isSiteLocalAddress())
            return "rede privada";
        return null;
    }

    public static void main(String[] a) {
        for (String u : List.of(
            "https://203.0.113.10/webhook/pix",
            "http://169.254.169.254/latest/meta-data",
            "https://169.254.169.254/latest/meta-data",
            "https://localhost:8080/actuator/env",
            "https://2130706433/admin",
            "https://10.0.0.5/interno"))
            System.out.println(u + " → " + validar(u));
    }
}
```

```output
https://203.0.113.10/webhook/pix → aceita
http://169.254.169.254/latest/meta-data → RECUSADA: só https
https://169.254.169.254/latest/meta-data → RECUSADA: 169.254.169.254 resolve para 169.254.169.254 (link-local, metadata da nuvem)
https://localhost:8080/actuator/env → RECUSADA: localhost resolve para 127.0.0.1 (loopback)
https://2130706433/admin → RECUSADA: 2130706433 resolve para 127.0.0.1 (loopback)
https://10.0.0.5/interno → RECUSADA: 10.0.0.5 resolve para 10.0.0.5 (rede privada)
```

```notes
13 = "Resolve antes de decidir: a regra vale para o IP, não para o texto."
42 = "Um número de 32 bits é um IP."
```

```python name=webhook.py
import ipaddress
import socket
from urllib.parse import urlsplit


def interno(ip) -> str | None:
    if ip.version == 6 and ip.ipv4_mapped:
        ip = ip.ipv4_mapped  # ::ffff:127.0.0.1
    if ip.is_loopback:
        return "loopback"
    if ip.is_unspecified:
        return "0.0.0.0"
    if ip.is_link_local:
        return "link-local, metadata da nuvem"
    if ip.is_private:
        return "rede privada"
    if not ip.is_global or ip.is_multicast:
        return "não é endereço público"
    return None


def resolver(host: str) -> list:
    achados = socket.getaddrinfo(
        host, None, type=socket.SOCK_STREAM)
    ips = {ipaddress.ip_address(info[4][0]) for info in achados}
    return sorted(ips, key=lambda ip: (ip.version, ip.packed))


def validar(url: str) -> str:
    partes = urlsplit(url)
    if partes.scheme != "https":
        return "RECUSADA: só https"
    host = partes.hostname
    if host is None:
        return "RECUSADA: sem host"
    try:
        ips = resolver(host)
    except OSError:
        return "RECUSADA: host não resolve"
    for ip in ips:
        if motivo := interno(ip):
            return (f"RECUSADA: {host} resolve para {ip} "
                    f"({motivo})")
    return "aceita"


for url in [
    "https://1.1.1.1/webhook/pix",
    "http://169.254.169.254/latest/meta-data",
    "https://169.254.169.254/latest/meta-data",
    "https://localhost:8080/actuator/env",
    "https://2130706433/admin",
    "https://10.0.0.5/interno",
]:
    print(url, "→", validar(url))
```

```output
https://1.1.1.1/webhook/pix → aceita
http://169.254.169.254/latest/meta-data → RECUSADA: só https
https://169.254.169.254/latest/meta-data → RECUSADA: 169.254.169.254 resolve para 169.254.169.254 (link-local, metadata da nuvem)
https://localhost:8080/actuator/env → RECUSADA: localhost resolve para 127.0.0.1 (loopback)
https://2130706433/admin → RECUSADA: 2130706433 resolve para 127.0.0.1 (loopback)
https://10.0.0.5/interno → RECUSADA: 10.0.0.5 resolve para 10.0.0.5 (rede privada)
```

```notes
23 = "Resolve antes de decidir: a regra vale para o IP, não para o texto."
15 = "O `is_private` cobre 10/8, 172.16/12, 192.168/16 e outras faixas reservadas."
52 = "Um número de 32 bits é um IP. Este código só valida: o cliente que resolver de novo pode receber outro IP."
```

```go name=webhook.go
package main

import (
	"context"
	"fmt"
	"net"
	"net/netip"
	"net/url"
	"slices"
)

// o resolvedor do próprio Go, igual em todo sistema
var resolver = &net.Resolver{PreferGo: true}

func validar(endereco string) string {
	u, err := url.Parse(endereco)
	if err != nil || u.Scheme != "https" {
		return "RECUSADA: só https"
	}
	host := u.Hostname()
	if host == "" {
		return "RECUSADA: sem host"
	}
	ips, err := resolver.LookupNetIP(
		context.Background(), "ip", host)
	if err != nil {
		return "RECUSADA: host não resolve"
	}
	slices.SortFunc(ips, func(a, b netip.Addr) int {
		return a.Unmap().Compare(b.Unmap()) // IPv4 primeiro
	})
	for _, ip := range ips {
		ip = ip.Unmap()
		if m := interno(ip); m != "" {
			return fmt.Sprintf("RECUSADA: %s resolve para %s (%s)",
				host, ip, m)
		}
	}
	return "aceita"
}

func interno(ip netip.Addr) string {
	switch {
	case ip.IsLoopback():
		return "loopback"
	case ip.IsUnspecified():
		return "0.0.0.0"
	case ip.IsLinkLocalUnicast():
		return "link-local, metadata da nuvem"
	case ip.IsPrivate():
		return "rede privada"
	}
	return ""
}

func main() {
	for _, u := range []string{
		"https://203.0.113.10/webhook/pix",
		"http://169.254.169.254/latest/meta-data",
		"https://169.254.169.254/latest/meta-data",
		"https://localhost:8080/actuator/env",
		"https://2130706433/admin",
		"https://10.0.0.5/interno",
	} {
		fmt.Println(u, "→", validar(u))
	}
}
```

```output
https://203.0.113.10/webhook/pix → aceita
http://169.254.169.254/latest/meta-data → RECUSADA: só https
https://169.254.169.254/latest/meta-data → RECUSADA: 169.254.169.254 resolve para 169.254.169.254 (link-local, metadata da nuvem)
https://localhost:8080/actuator/env → RECUSADA: localhost resolve para 127.0.0.1 (loopback)
https://2130706433/admin → RECUSADA: host não resolve
https://10.0.0.5/interno → RECUSADA: 10.0.0.5 resolve para 10.0.0.5 (rede privada)
```

```notes
24 = "Resolve antes de decidir: a regra vale para o IP, não para o texto."
62 = "O resolvedor do Go recusa nome só de dígitos; o getaddrinfo do sistema lê 127.0.0.1. Este código só valida: um cliente que resolve de novo pode receber outro IP."
```

```typescript name=webhook.ts
import { lookup } from "node:dns/promises";
import { BlockList } from "node:net";

const regras: [string, BlockList][] = [];

function regra(nome: string, ...redes: string[]): void {
  const lista = new BlockList();
  for (const rede of redes) {
    const [ip, prefixo] = rede.split("/");
    lista.addSubnet(ip, Number(prefixo),
      ip.includes(":") ? "ipv6" : "ipv4");
  }
  regras.push([nome, lista]);
}

regra("loopback", "127.0.0.0/8", "::1/128");
regra("0.0.0.0", "0.0.0.0/8", "::/128");
regra("link-local, metadata da nuvem",
  "169.254.0.0/16", "fe80::/10");
regra("rede privada", "10.0.0.0/8", "172.16.0.0/12",
  "192.168.0.0/16", "fc00::/7");

async function validar(endereco: string): Promise<string> {
  const u = URL.parse(endereco);
  if (u?.protocol !== "https:") return "RECUSADA: só https";
  // o IPv6 vem entre colchetes
  const host = u.hostname.replace(/^\[|\]$/g, "");
  const ips = await lookup(host,
    { all: true, order: "ipv4first" }).catch(() => []);
  if (ips.length === 0) return "RECUSADA: host não resolve";
  for (const { address, family } of ips) {
    const tipo = family === 6 ? "ipv6" : "ipv4";
    for (const [nome, lista] of regras)
      if (lista.check(address, tipo))
        return `RECUSADA: ${host} resolve para `
          + `${address} (${nome})`;
  }
  return "aceita";
}

for (const u of [
  "https://203.0.113.10/webhook/pix",
  "http://169.254.169.254/latest/meta-data",
  "https://169.254.169.254/latest/meta-data",
  "https://localhost:8080/actuator/env",
  "https://2130706433/admin",
  "https://10.0.0.5/interno",
])
  console.log(u, "→", await validar(u));
```

```output
https://203.0.113.10/webhook/pix → aceita
http://169.254.169.254/latest/meta-data → RECUSADA: só https
https://169.254.169.254/latest/meta-data → RECUSADA: 169.254.169.254 resolve para 169.254.169.254 (link-local, metadata da nuvem)
https://localhost:8080/actuator/env → RECUSADA: localhost resolve para 127.0.0.1 (loopback)
https://2130706433/admin → RECUSADA: 127.0.0.1 resolve para 127.0.0.1 (loopback)
https://10.0.0.5/interno → RECUSADA: 10.0.0.5 resolve para 10.0.0.5 (rede privada)
```

```notes
28 = "Resolve antes de decidir. Este código só valida: um cliente que resolve de novo pode receber outro IP."
46 = "O `new URL` já troca o número de 32 bits por 127.0.0.1, antes de qualquer consulta."
```

```kotlin name=webhook.kt
import java.net.InetAddress
import java.net.URI

fun validar(url: String): String {
    val uri = URI.create(url)
    if (uri.scheme != "https") return "RECUSADA: só https"
    val host = uri.host ?: return "RECUSADA: sem host"
    val ips = runCatching { InetAddress.getAllByName(host) }
        .getOrElse { return "RECUSADA: host não resolve" }
    for (ip in ips) {
        val motivo = interno(ip) ?: continue
        return "RECUSADA: $host resolve para " +
            "${ip.hostAddress} ($motivo)"
    }
    return "aceita"
}

fun interno(ip: InetAddress): String? = when {
    ip.isLoopbackAddress -> "loopback"
    ip.isAnyLocalAddress -> "0.0.0.0"
    ip.isLinkLocalAddress -> "link-local, metadata da nuvem"
    ip.isSiteLocalAddress -> "rede privada"
    else -> null
}

fun main() {
    listOf(
        "https://203.0.113.10/webhook/pix",
        "http://169.254.169.254/latest/meta-data",
        "https://169.254.169.254/latest/meta-data",
        "https://localhost:8080/actuator/env",
        "https://2130706433/admin",
        "https://10.0.0.5/interno",
    ).forEach { println("$it → ${validar(it)}") }
}
```

```output
https://203.0.113.10/webhook/pix → aceita
http://169.254.169.254/latest/meta-data → RECUSADA: só https
https://169.254.169.254/latest/meta-data → RECUSADA: 169.254.169.254 resolve para 169.254.169.254 (link-local, metadata da nuvem)
https://localhost:8080/actuator/env → RECUSADA: localhost resolve para 127.0.0.1 (loopback)
https://2130706433/admin → RECUSADA: 2130706433 resolve para 127.0.0.1 (loopback)
https://10.0.0.5/interno → RECUSADA: 10.0.0.5 resolve para 10.0.0.5 (rede privada)
```

```notes
8 = "Resolve antes de decidir: a regra vale para o IP, não para o texto."
32 = "Um número de 32 bits é um IP."
```

```panel
kind = "list"
title = "O que a validação sozinha não pega"
items = [
  "**DNS rebinding**: o DNS (Domain Name System, Sistema de Nomes de Domínio) pode responder outro IP na 2ª vez. Conecte no IP validado.",
  "**Redirect** 302 para o interno: desligue o seguimento.",
  "**Eco do corpo**: nunca devolva a resposta ao lojista.",
]
```

## incidente-webhook.log

{{quiz:c3-incident-1}}

# Fechado por padrão

- O padrão do Spring Boot 3 é seguro. O risco é ligar algo para depurar e esquecer.
- Actuator em porta de management fora do balanceador, com lista explícita. O heapdump entrega o que está na memória.
- Segredo vem do cofre em runtime. O usuário do banco só faz DML, e o contêiner roda sem root.
- Se a checagem de segurança falha, o código nega: catch que devolve true falha aberto.

## ideia.md

```md
# Fechado por padrão
- Uma casa com fechadura de cofre e a chave debaixo do tapete: a tranca não adianta.
- O padrão do Spring Boot 3 é seguro. O risco é quem liga algo para depurar e esquece. Configuração falha subiu para **A02** em 2025.
- Três hábitos: **hardening** (só o necessário exposto), **segredos** (do cofre, nunca do Git) e **menor privilégio**.
- Falhar **fechado**: se a checagem quebra, o código nega. Falhar aberto é a **A10**.
```

```notes
4 = "No Actuator, hardening é uma lista explícita de endpoints numa porta de management que o balanceador não publica."
```

```panel
kind = "table"
track = "java"
title = "Padrão do Boot 3 e o risco ao mudar"
header = ["Propriedade", "Padrão", "Ao mudar"]
rows = [
  ["`management.endpoints.web.exposure.include`", "só `health`", "`\"*\"` expõe env, heapdump e loggers"],
  ["`server.error.include-stacktrace`", "`never`", "`always` entrega classes e linhas"],
  ["`server.error.include-message`", "`never`", "`always` mostra o erro do banco"],
  ["`spring.h2.console.enabled`", "`false`", "console do banco aberto na web"],
]
```

## incidente-actuator.log

{{quiz:c4-incident-1}}

## application-prod.yml

```yaml
# Actuator numa porta que não sai para a internet; só o necessário exposto.
management:
  server:
    port: 9090
  endpoints:
    web:
      exposure:
        include: health,info,prometheus
  endpoint:
    health:
      show-details: when-authorized

server:
  error:
    include-stacktrace: never
    include-message: never

spring:
  datasource:
    url: jdbc:postgresql://db:5432/pedidos
    username: app_pedidos
    password: ${DB_PASSWORD}   # injetada pelo orquestrador a partir do cofre; nunca no Git
```

```notes
4 = "Porta que o balanceador não publica."
8 = "Lista, nunca \"*\"."
21 = "Só DML: o DROP falha com \"must be owner of table\"."
22 = "Injetada pelo orquestrador a partir do cofre."
```

```panel
kind = "list"
title = "Fora do YAML"
items = [
  "`USER 10001` numa imagem só com a JRE (Java Runtime Environment, Ambiente de Execução Java): sem root.",
  "O migrador é dono do schema. O `app_pedidos` só tem GRANT de DML.",
  "Senha num `ENV` do Dockerfile fica gravada na imagem, e no Git fica para sempre: ela chega em runtime.",
]
```

# Mais fundo: o que o entrevistador cava

- Para API JSON, o checklist útil é o API Security Top 10: BOLA é o IDOR, mass assignment é a API3.
- Desserialização: o dado nunca escolhe a classe. Com Id.CLASS, o JSON nomeia qualquer classe do classpath, até uma que executa código ao ser montada (gadget). Uso Id.NAME com subtipos fechados.
- Um SBOM por build responde "quem usa a versão vulnerável?" numa consulta. Log estruturado impede linhas forjadas.

## incidente-mass-assignment.log

{{quiz:c5-incident-1}}

## armadilha.java

{{quiz:c5-trap-1}}

## ideia.md

```md
# Suprimentos e logs
- Um **SBOM** (Software Bill of Materials, Lista de Materiais do Software) CycloneDX por build, indexado num lugar central. No Boot 3.3 o Actuator serve o endpoint `sbom`. Scanner no CI (Continuous Integration, Integração Contínua).
- Confusão de dependências: o pacote público de mesmo nome e versão maior vence. Defesas: repositório interno, versão fixada com checksum, assinatura.
- Log também mente: CR (Carriage Return, Retorno de Carro) e LF (Line Feed, Avanço de Linha) na entrada forjam linhas. Log estruturado em JSON (JavaScript Object Notation, Notação de Objetos JavaScript) escapa: `logging.structured.format.console`, no Boot 3.4.
```

```panel
kind = "table"
title = "O que mudou de 2021 para 2025"
caption = "Ninguém cobra a lista decorada, cobra a tendência."
header = ["Categoria", "Mudança"]
rows = [
  ["A01", "continua 1º e absorveu o SSRF"],
  ["A02", "configuração subiu"],
  ["A03", "cadeia de suprimentos, nova"],
  ["A05", "injeção caiu"],
  ["A10", "condições excepcionais, nova"],
]
```
