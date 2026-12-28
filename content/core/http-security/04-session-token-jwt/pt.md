+++
title = "Sessão, token e JWT"
npc = "Selador Teobaldo"
hello = [
  "Selador real, às ordens. Mostre o seu salvo-conduto.",
  "Qualquer um lê o que está escrito nele. Falsificar o meu selo, ninguém.",
]
after = "Selo bom não é cancelável. Por isso o meu vale só até a troca da guarda."

[techniques.fixed-algorithm]
name = "Algoritmo fixo no servidor"
desc = "O verificador usa o algoritmo da sua configuração, nunca o alg do header: none e troca de algoritmo morrem ali."

[techniques.short-access-token]
name = "Access curto, refresh revogável"
desc = "O JWT de acesso do usuário vence em 5 a 15 minutos, e o refresh token fica no servidor: bloqueou a conta, revoga o refresh e a sessão cai."

[techniques.shared-session]
name = "Sessão num lugar comum"
desc = "Com várias réplicas, a sessão vai para um armazenamento que todas leem (Spring Session com Redis), não para a memória de uma."
+++

# Onde mora a prova do login

- Depois do login, ou o servidor guarda o estado e me dá um id (sessão), ou me dá um token assinado que carrega o estado (JWT).
- Sessão em memória quebra com réplicas: cada heap só conhece os logins que nasceram nele. A correção é Spring Session com Redis.
- A pergunta que decide: onde mora o estado e quanto custa revogar.

## ideia.md

```md
# Onde mora a prova do login
- **Basic** manda usuário e senha em toda requisição **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto). Base64 não esconde nada.
- **Sessão**: um id aleatório no cookie. O estado fica no servidor.
- **Token opaco**: um bearer aleatório que o servidor consulta.
- **JWT** (JSON Web Token, Token Web em JSON): o estado vai dentro do token, assinado.
**Onde mora o estado, e quanto custa revogar?**
```

```notes
2 = "Basic sobrevive entre sistemas internos, sempre sobre **HTTPS** (HTTP Secure, HTTP Seguro), em uma **API** (Application Programming Interface, Interface de Programação de Aplicações)."
3 = "Autenticação é quem você é. Autorização é o que você pode fazer."
```

```panel
kind = "table"
title = "Os quatro esquemas"
header = ["Esquema", "Onde fica o estado", "Revogar"]
rows = [
  ["Basic", "em lugar nenhum: a senha vai toda vez", "trocar a senha"],
  ["Sessão", "no servidor (memória, Redis)", "na hora: apaga o registro"],
  ["Token opaco", "no servidor, consultado a cada uso", "na hora: apaga o registro"],
  ["JWT", "dentro do token", "só no `exp`, sem estado extra"],
]
```

## SessaoEmTresInstancias.java

```java
import java.util.*;

public class SessaoEmTresInstancias {
    record Inst(String nome, Map<String, String> mem) {}

    interface Estrategia {
        String login(Inst i, String usuario);
        Optional<String> quemE(Inst i, String cred);
        void logout(Inst i, String cred);
    }

    // em memória: só a réplica do login conhece
    static class EmMemoria implements Estrategia {
        public String login(Inst i, String u) {
            i.mem().put("JSESSIONID=s1", u);
            return "JSESSIONID=s1";
        }
        public Optional<String> quemE(Inst i, String c) {
            return Optional.ofNullable(i.mem().get(c));
        }
        public void logout(Inst i, String c) {
            i.mem().remove(c);
        }
    }

    // o que o Spring Session com Redis faz
    static class Compartilhada implements Estrategia {
        final Map<String, String> redis = new HashMap<>();
        public String login(Inst i, String u) {
            redis.put("SESSION=r1", u);
            return "SESSION=r1";
        }
        public Optional<String> quemE(Inst i, String c) {
            return Optional.ofNullable(redis.get(c));
        }
        public void logout(Inst i, String c) {
            redis.remove(c);
        }
    }

    // token: ninguém guarda nada, todos têm a chave
    static class TokenAssinado implements Estrategia {
        static String sel(String u) {
            return Integer.toHexString(
                (u + "chave").hashCode());
        }
        public String login(Inst i, String u) {
            return u + "." + sel(u);
        }
        public Optional<String> quemE(Inst i, String c) {
            String[] p = c.split("\\.");
            return p[1].equals(sel(p[0]))
                ? Optional.of(p[0]) : Optional.empty();
        }
        public void logout(Inst i, String c) { }
    }

    static void rodar(String titulo, Estrategia e) {
        var pool = List.of(
            new Inst("A", new HashMap<>()),
            new Inst("B", new HashMap<>()),
            new Inst("C", new HashMap<>()));
        String ordem = "ABCBA"; // o balanceador
        System.out.println("== " + titulo);
        String c = e.login(pool.get(0), "ana");
        System.out.println("login  A  " + c);
        for (int k = 1; k < 5; k++) {
            var i = pool.get(ordem.charAt(k) - 'A');
            if (k == 3) {
                e.logout(i, c);
                System.out.println("logout " + i.nome());
                continue;
            }
            String r = e.quemE(i, c)
                .map(u -> "200 " + u).orElse("401");
            System.out.println("GET    "
                + i.nome() + "  " + r);
        }
    }

    public static void main(String[] args) {
        rodar("memória", new EmMemoria());
        rodar("Redis", new Compartilhada());
        rodar("token", new TokenAssinado());
    }
}
```

```output
== memória
login  A  JSESSIONID=s1
GET    B  401
GET    C  401
logout B
GET    A  200 ana
== Redis
login  A  SESSION=r1
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  401
== token
login  A  ana.c26962f7
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  200 ana
```

```notes
4 = "É o HttpSession padrão do Tomcat: mora no heap da réplica. Reiniciou a réplica, a sessão some junto."
45 = "hashCode no lugar da assinatura só para caber; o cap. 2 assina de verdade."
55 = "Nada para apagar: o cap. 3 resolve isso."
```

```python name=sessao_instancias.py
from dataclasses import dataclass, field
from hashlib import sha256


@dataclass
class Inst:
    nome: str
    mem: dict[str, str] = field(default_factory=dict)


# em memória: só a réplica do login conhece
class EmMemoria:
    def login(self, i: Inst, u: str) -> str:
        i.mem["session=s1"] = u
        return "session=s1"

    def quem_e(self, i: Inst, c: str) -> str | None:
        return i.mem.get(c)

    def logout(self, i: Inst, c: str) -> None:
        i.mem.pop(c, None)


# um só armazém para as réplicas, como o Redis
class Compartilhada:
    def __init__(self) -> None:
        self.redis: dict[str, str] = {}

    def login(self, i: Inst, u: str) -> str:
        self.redis["session=r1"] = u
        return "session=r1"

    def quem_e(self, i: Inst, c: str) -> str | None:
        return self.redis.get(c)

    def logout(self, i: Inst, c: str) -> None:
        self.redis.pop(c, None)


# token: ninguém guarda nada, todos têm a chave
class TokenAssinado:
    def selo(self, u: str) -> str:
        dados = (u + "chave").encode()
        return sha256(dados).hexdigest()[:8]

    def login(self, i: Inst, u: str) -> str:
        return f"{u}.{self.selo(u)}"

    def quem_e(self, i: Inst, c: str) -> str | None:
        u, _, s = c.partition(".")
        return u if s == self.selo(u) else None

    def logout(self, i: Inst, c: str) -> None:
        pass


def rodar(titulo: str, e) -> None:
    pool = {n: Inst(n) for n in "ABC"}
    ordem = "ABCBA"  # o balanceador
    print("==", titulo)
    c = e.login(pool["A"], "ana")
    print("login  A ", c)
    for k in range(1, 5):
        i = pool[ordem[k]]
        if k == 3:
            e.logout(i, c)
            print("logout", i.nome)
            continue
        u = e.quem_e(i, c)
        r = f"200 {u}" if u else "401"
        print("GET   ", i.nome, "", r)


rodar("memória", EmMemoria())
rodar("Redis", Compartilhada())
rodar("token", TokenAssinado())
```

```output
== memória
login  A  session=s1
GET    B  401
GET    C  401
logout B
GET    A  200 ana
== Redis
login  A  session=r1
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  401
== token
login  A  ana.67abaac0
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  200 ana
```

```notes
14 = "Um dict neste processo é o começo comum: mora na memória da réplica. Reiniciou a réplica, a sessão some junto."
44 = "SHA-256 cortado no lugar da assinatura só para caber; o cap. 2 assina de verdade. O hash() de str mudaria a cada processo."
54 = "Nada para apagar: o cap. 3 resolve isso."
```

```go name=sessao_instancias.go
package main

import (
	"fmt"
	"hash/fnv"
	"strings"
)

type Inst struct {
	nome string
	mem  map[string]string
}

type Estrategia interface {
	login(i Inst, usuario string) string
	quemE(i Inst, cred string) (string, bool)
	logout(i Inst, cred string)
}

// em memória: só a réplica do login conhece
type EmMemoria struct{}

func (EmMemoria) login(i Inst, u string) string {
	i.mem["SESSION=s1"] = u
	return "SESSION=s1"
}
func (EmMemoria) quemE(i Inst, c string) (string, bool) {
	u, ok := i.mem[c]
	return u, ok
}
func (EmMemoria) logout(i Inst, c string) {
	delete(i.mem, c)
}

// um só armazém para as réplicas, como o Redis
type Compartilhada struct{ redis map[string]string }

func (s Compartilhada) login(i Inst, u string) string {
	s.redis["SESSION=r1"] = u
	return "SESSION=r1"
}
func (s Compartilhada) quemE(i Inst, c string) (string, bool) {
	u, ok := s.redis[c]
	return u, ok
}
func (s Compartilhada) logout(i Inst, c string) {
	delete(s.redis, c)
}

// token: ninguém guarda nada, todos têm a chave
type TokenAssinado struct{}

func selo(u string) string {
	h := fnv.New32a()
	h.Write([]byte(u + "chave"))
	return fmt.Sprintf("%x", h.Sum32())
}
func (TokenAssinado) login(i Inst, u string) string {
	return u + "." + selo(u)
}
func (TokenAssinado) quemE(i Inst, c string) (string, bool) {
	u, s, _ := strings.Cut(c, ".")
	return u, s == selo(u)
}
func (TokenAssinado) logout(Inst, string) {}

func rodar(titulo string, s Estrategia) {
	pool := []Inst{
		{"A", map[string]string{}},
		{"B", map[string]string{}},
		{"C", map[string]string{}},
	}
	ordem := "ABCBA" // o balanceador
	fmt.Println("==", titulo)
	c := s.login(pool[0], "ana")
	fmt.Println("login  A ", c)
	for k := 1; k < 5; k++ {
		i := pool[ordem[k]-'A']
		if k == 3 {
			s.logout(i, c)
			fmt.Println("logout", i.nome)
			continue
		}
		r := "401"
		if u, ok := s.quemE(i, c); ok {
			r = "200 " + u
		}
		fmt.Println("GET   ", i.nome, "", r)
	}
}

func main() {
	rodar("memória", EmMemoria{})
	rodar("Redis", Compartilhada{map[string]string{}})
	rodar("token", TokenAssinado{})
}
```

```output
== memória
login  A  SESSION=s1
GET    B  401
GET    C  401
logout B
GET    A  200 ana
== Redis
login  A  SESSION=r1
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  401
== token
login  A  ana.11ac331c
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  200 ana
```

```notes
21 = "Um map neste processo é o começo comum: mora na memória da réplica. Reiniciou a réplica, a sessão some junto."
54 = "Um hash FNV no lugar da assinatura só para caber; o cap. 2 assina de verdade."
65 = "Nada para apagar: o cap. 3 resolve isso."
```

```typescript name=sessao-em-tres-instancias.ts
import { createHmac, timingSafeEqual }
  from "node:crypto";

type Inst = { nome: string; mem: Map<string, string> };
type Estrategia = {
  login(i: Inst, usuario: string): string;
  quemE(i: Inst, cred: string): string | undefined;
  logout(i: Inst, cred: string): void;
};

// em memória: só a réplica do login conhece
const emMemoria: Estrategia = {
  login(i, usuario) {
    i.mem.set("sid=s1", usuario);
    return "sid=s1";
  },
  quemE: (i, cred) => i.mem.get(cred),
  logout: (i, cred) => void i.mem.delete(cred),
};

// o que um store de sessão no Redis faz
const redis = new Map<string, string>();
const compartilhada: Estrategia = {
  login(_i, usuario) {
    redis.set("sid=r1", usuario);
    return "sid=r1";
  },
  quemE: (_i, cred) => redis.get(cred),
  logout: (_i, cred) => void redis.delete(cred),
};

// token: ninguém guarda, todos têm a chave
const assinar = (usuario: string) =>
  createHmac("sha256", "chave")
    .update(usuario).digest("base64url");
const tokenAssinado: Estrategia = {
  login: (_i, u) => `${u}.${assinar(u)}`,
  quemE(_i, cred) {
    const [u = "", mac = ""] = cred.split(".");
    const veio = Buffer.from(mac);
    const certa = Buffer.from(assinar(u));
    return veio.length === certa.length
      && timingSafeEqual(veio, certa) ? u : undefined;
  },
  logout() {},
};

function rodar(titulo: string, e: Estrategia): void {
  const pool = ["A", "B", "C"].map((nome): Inst =>
    ({ nome, mem: new Map() }));
  const ordem = [0, 1, 2, 1, 0]; // o balanceador
  console.log(`== ${titulo}`);
  const cred = e.login(pool[0]!, "ana");
  console.log(`login  A  ${cred.slice(0, 12)}`); // corte
  for (let k = 1; k < 5; k++) {
    const i = pool[ordem[k]!]!;
    if (k === 3) {
      e.logout(i, cred);
      console.log(`logout ${i.nome}`);
      continue;
    }
    const u = e.quemE(i, cred);
    console.log(`GET    ${i.nome}  `
      + (u ? `200 ${u}` : "401"));
  }
}

rodar("memória", emMemoria);
rodar("Redis", compartilhada);
rodar("token", tokenAssinado);
```

```output
== memória
login  A  sid=s1
GET    B  401
GET    C  401
logout B
GET    A  200 ana
== Redis
login  A  sid=r1
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  401
== token
login  A  ana.a1ZdDfhN
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  200 ana
```

```notes
11 = "Sessão guardada na memória do processo mora só naquela réplica. Reiniciou a réplica, a sessão some junto."
34 = "Um HMAC com chave de brinquedo, só para caber; o cap. 2 monta o JWT de verdade."
45 = "Nada para apagar: o cap. 3 resolve isso."
```

```kotlin name=sessao_instancias.kt
class Inst(val nome: String) {
    val mem = mutableMapOf<String, String>()
}

interface Estrategia {
    fun login(i: Inst, usuario: String): String
    fun quemE(i: Inst, cred: String): String?
    fun logout(i: Inst, cred: String) {}
}

// em memória: só a réplica do login conhece
class EmMemoria : Estrategia {
    override fun login(i: Inst, usuario: String) =
        "SESSION=s1".also { i.mem[it] = usuario }

    override fun quemE(i: Inst, cred: String) =
        i.mem[cred]

    override fun logout(i: Inst, cred: String) {
        i.mem -= cred
    }
}

// um armazenamento fora das réplicas, como o Redis
class Compartilhada : Estrategia {
    private val redis = mutableMapOf<String, String>()

    override fun login(i: Inst, usuario: String) =
        "SESSION=r1".also { redis[it] = usuario }

    override fun quemE(i: Inst, cred: String) =
        redis[cred]

    override fun logout(i: Inst, cred: String) {
        redis -= cred
    }
}

// token: ninguém guarda nada, todos têm a chave
class TokenAssinado : Estrategia {
    private fun selo(u: String) =
        (u + "chave").hashCode().toUInt().toString(16)

    override fun login(i: Inst, usuario: String) =
        "$usuario.${selo(usuario)}"

    override fun quemE(i: Inst, cred: String): String? {
        val (u, s) = cred.split('.')
        return u.takeIf { s == selo(u) }
    }
}

fun rodar(titulo: String, e: Estrategia) {
    val pool = listOf("A", "B", "C").map(::Inst)
    val ordem = "ABCBA" // o balanceador
    println("== $titulo")
    val c = e.login(pool[0], "ana")
    println("login  A  $c")
    for (k in 1..4) {
        val i = pool[ordem[k] - 'A']
        if (k == 3) {
            e.logout(i, c)
            println("logout ${i.nome}")
            continue
        }
        val r = e.quemE(i, c)?.let { "200 $it" } ?: "401"
        println("GET    ${i.nome}  $r")
    }
}

fun main() {
    rodar("memória", EmMemoria())
    rodar("Redis", Compartilhada())
    rodar("token", TokenAssinado())
}
```

```output
== memória
login  A  SESSION=s1
GET    B  401
GET    C  401
logout B
GET    A  200 ana
== Redis
login  A  SESSION=r1
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  401
== token
login  A  ana.c26962f7
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  200 ana
```

```notes
2 = "Como o `SessionStorageMemory` do Ktor: vive no heap da réplica. Reiniciou a réplica, a sessão some junto."
40 = "Não há o que apagar no logout: o cap. 3 resolve isso."
42 = "hashCode no lugar de uma assinatura só para encurtar; o cap. 2 assina de verdade."
```

```ruby name=sessao_instancias.rb
require "digest"

class Inst
  attr_reader :nome, :mem

  def initialize(nome)
    @nome = nome
    @mem = {} # o heap deste processo
  end
end

# em memória: só a réplica do login conhece
class EmMemoria
  def login(inst, usuario)
    inst.mem["SESSION=s1"] = usuario
    "SESSION=s1"
  end

  def quem_e(inst, cred) = inst.mem[cred]

  def logout(inst, cred) = inst.mem.delete(cred)
end

# um armazenamento fora das réplicas, como o Redis
class Compartilhada
  def initialize = @redis = {}

  def login(_inst, usuario)
    @redis["SESSION=r1"] = usuario
    "SESSION=r1"
  end

  def quem_e(_inst, cred) = @redis[cred]

  def logout(_inst, cred) = @redis.delete(cred)
end

# token: ninguém guarda nada, todos têm a chave
class TokenAssinado
  def login(_inst, usuario)
    "#{usuario}.#{selo(usuario)}"
  end

  def quem_e(_inst, cred)
    usuario, recebido = cred.split(".")
    usuario if recebido == selo(usuario)
  end

  def logout(_inst, _cred) = nil

  private

  def selo(usuario)
    Digest::SHA256.hexdigest("#{usuario}chave")[0, 8]
  end
end

def atender(inst, estrategia, cred)
  usuario = estrategia.quem_e(inst, cred)
  puts "GET    #{inst.nome}  #{usuario ? "200 #{usuario}" : "401"}"
end

def rodar(titulo, estrategia)
  pool = %w[A B C].map { Inst.new(it) }
  puts "== #{titulo}"
  cred = estrategia.login(pool[0], "ana")
  puts "login  A  #{cred}"
  # o balanceador: B, C, B, A
  pool.values_at(1, 2).each { atender(it, estrategia, cred) }
  estrategia.logout(pool[1], cred)
  puts "logout B"
  atender(pool[0], estrategia, cred)
end

rodar("memória", EmMemoria.new)
rodar("Redis", Compartilhada.new)
rodar("token", TokenAssinado.new)
```

```output
== memória
login  A  SESSION=s1
GET    B  401
GET    C  401
logout B
GET    A  200 ana
== Redis
login  A  SESSION=r1
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  401
== token
login  A  ana.67abaac0
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  200 ana
```

```notes
8 = "Como o `:memory_store` do Rails: vive no heap de um processo, e cada worker do Puma tem o seu. Reiniciou o processo, a sessão some junto."
49 = "Não há o que apagar no logout: o cap. 3 resolve isso."
54 = "Um SHA-256 cortado no lugar de uma assinatura só para encurtar; o cap. 2 assina de verdade."
```

## incidente-escalar.log

{{quiz:c1-incident-1}}

# Lido por todos, forjado por ninguém

- O JWT é header.payload.assinatura; header e payload são base64url: qualquer um lê, nada sensível ali.
- A assinatura cobre header e payload: mudar um byte e ela não bate.
- O servidor fixa o algoritmo e confere a assinatura antes das claims.
- HS256 assina e verifica com a mesma chave; no RS256, só o emissor assina.

## ideia.md

```md
# Lido por todos, forjado por ninguém
- O JWT tem três pedaços separados por ponto: `header.payload.assinatura`.
- Header e payload são **base64url**: codificação, não cifra.
- A assinatura é um **HMAC** (Hash-based Message Authentication Code, Código de Autenticação de Mensagem Baseado em Hash): o hash **SHA** (Secure Hash Algorithm, Algoritmo de Hash Seguro) do conteúdo, misturado com a chave.
- Ordem de validação: algoritmo da configuração, assinatura, `exp` e `nbf`, `iss`, `aud`.
- No **HS256** (HMAC with SHA-256, HMAC com SHA-256), a chave tem 256 bits aleatórios. Sem ela, o serviço falha na subida.
```

```notes
2 = "Claims registradas: `sub` (quem), `iat` (emitido), `exp` (vence), `jti` (id do token, usado no cap. 3)."
3 = "Precisa esconder? O **JWE** (JSON Web Encryption, Criptografia Web em JSON) cifra, mas é raro: deixe dado sensível fora do token."
6 = "Com um token válido, testam-se chaves fora da API, sem requisição: chave curta ou de exemplo cai num dicionário."
```

```panel
kind = "flow"
title = "O que o servidor confere, em ordem"
steps = [
  "formato",
  "alg",
  "assinatura",
  "exp e nbf",
  "iss",
  "aud",
]
```

## Jwt.java

```java
import static java.nio.charset.StandardCharsets.UTF_8;

import java.security.MessageDigest;
import java.util.Base64;
import javax.crypto.Mac;
import javax.crypto.spec.SecretKeySpec;

public class Jwt {
    static final byte[] CHAVE = // 256 bits
        "segredo-de-exemplo-com-32-bytes!"
            .getBytes(UTF_8);
    static final Base64.Encoder B64 =
        Base64.getUrlEncoder().withoutPadding();

    static String b64(String json) {
        return B64.encodeToString(json.getBytes(UTF_8));
    }

    static String hmac(String dados)
            throws Exception {
        Mac mac = Mac.getInstance("HmacSHA256");
        mac.init(new SecretKeySpec(CHAVE, "HmacSHA256"));
        return B64.encodeToString(
            mac.doFinal(dados.getBytes(UTF_8)));
    }

    static boolean confere(String jwt)
            throws Exception {
        int i = jwt.lastIndexOf('.');
        String esperada = hmac(jwt.substring(0, i));
        return MessageDigest.isEqual(
            esperada.getBytes(UTF_8),
            jwt.substring(i + 1).getBytes(UTF_8));
    }

    public static void main(String[] args)
            throws Exception {
        String h = b64("{\"alg\":\"HS256\"}");
        String p = b64("{\"sub\":\"ana\","
            + "\"papel\":\"cliente\"}");
        String jwt = h + "." + p + "."
            + hmac(h + "." + p);
        for (String parte : jwt.split("\\."))
            System.out.println(parte);
        System.out.println("original: "
            + confere(jwt));

        String admin = b64("{\"sub\":\"ana\","
            + "\"papel\":\"admin\"}");
        System.out.println("virou admin: "
            + confere(jwt.replace(p, admin)));
    }
}
```

```output
eyJhbGciOiJIUzI1NiJ9
eyJzdWIiOiJhbmEiLCJwYXBlbCI6ImNsaWVudGUifQ
3gmuNgtaypk4nSqEaQZj8QQ_0jIoeFOfLS0TMaI7TBA
original: true
virou admin: false
```

```notes
30 = "Conferir é refazer a assinatura com a mesma chave: quem confere sabe assinar. No **RS256** (RSA with SHA-256, RSA com SHA-256), a privada assina e a pública confere."
31 = "Compara em tempo constante: não vaza quantos bytes bateram."
51 = "O atacante troca o payload e mantém a assinatura antiga: não tem a chave."
```

```python name=jwt_hs256.py
import hashlib
import hmac
from base64 import urlsafe_b64encode

CHAVE = b"segredo-de-exemplo-com-32-bytes!"  # 256 bits


def b64(dados: bytes) -> str:
    return urlsafe_b64encode(dados).decode().rstrip("=")


def assinar(dados: str) -> str:
    mac = hmac.new(CHAVE, dados.encode(),
                   hashlib.sha256)
    return b64(mac.digest())


def confere(jwt: str) -> bool:
    dados, _, assinatura = jwt.rpartition(".")
    esperada = assinar(dados)
    return hmac.compare_digest(esperada, assinatura)


h = b64(b'{"alg":"HS256"}')
p = b64(b'{"sub":"ana","papel":"cliente"}')
jwt = f"{h}.{p}.{assinar(f'{h}.{p}')}"
for parte in jwt.split("."):
    print(parte)
print("original:", confere(jwt))

admin = b64(b'{"sub":"ana","papel":"admin"}')
print("virou admin:", confere(jwt.replace(p, admin)))
```

```output
eyJhbGciOiJIUzI1NiJ9
eyJzdWIiOiJhbmEiLCJwYXBlbCI6ImNsaWVudGUifQ
3gmuNgtaypk4nSqEaQZj8QQ_0jIoeFOfLS0TMaI7TBA
original: True
virou admin: False
```

```notes
20 = "Conferir é refazer a assinatura com a mesma chave: quem confere sabe assinar. No **RS256** (RSA with SHA-256, RSA com SHA-256), a privada assina e a pública confere."
21 = "Compara em tempo constante: não vaza quantos bytes bateram."
31 = "O atacante troca o payload e mantém a assinatura antiga: não tem a chave."
```

```go name=jwt.go
package main

import (
	"crypto/hmac"
	"crypto/sha256"
	"encoding/base64"
	"fmt"
	"strings"
)

var chave = []byte( // 256 bits
	"segredo-de-exemplo-com-32-bytes!")

var b64 = base64.RawURLEncoding

func enc(json string) string {
	return b64.EncodeToString([]byte(json))
}

func assinar(dados string) string {
	mac := hmac.New(sha256.New, chave)
	mac.Write([]byte(dados))
	return b64.EncodeToString(mac.Sum(nil))
}

func confere(jwt string) bool {
	i := strings.LastIndexByte(jwt, '.')
	esperada := assinar(jwt[:i])
	return hmac.Equal(
		[]byte(esperada),
		[]byte(jwt[i+1:]))
}

func main() {
	h := enc(`{"alg":"HS256"}`)
	p := enc(`{"sub":"ana","papel":"cliente"}`)
	jwt := h + "." + p + "." + assinar(h+"."+p)
	for _, parte := range strings.Split(jwt, ".") {
		fmt.Println(parte)
	}
	fmt.Println("original:", confere(jwt))

	admin := enc(`{"sub":"ana","papel":"admin"}`)
	forjado := strings.Replace(jwt, p, admin, 1)
	fmt.Println("virou admin:", confere(forjado))
}
```

```output
eyJhbGciOiJIUzI1NiJ9
eyJzdWIiOiJhbmEiLCJwYXBlbCI6ImNsaWVudGUifQ
3gmuNgtaypk4nSqEaQZj8QQ_0jIoeFOfLS0TMaI7TBA
original: true
virou admin: false
```

```notes
26 = "Conferir é refazer a assinatura com a mesma chave: quem confere sabe assinar. No **RS256** (RSA with SHA-256, RSA com SHA-256), a privada assina e a pública confere."
29 = "Compara em tempo constante: não vaza quantos bytes bateram."
44 = "O atacante troca o payload e mantém a assinatura antiga: não tem a chave."
```

```typescript name=jwt.ts
import { createHmac, timingSafeEqual }
  from "node:crypto";

// 256 bits
const CHAVE = "segredo-de-exemplo-com-32-bytes!";

const b64 = (json: object): string =>
  Buffer.from(JSON.stringify(json))
    .toString("base64url");

const hmac = (dados: string): string =>
  createHmac("sha256", CHAVE).update(dados)
    .digest("base64url");

function confere(jwt: string): boolean {
  const i = jwt.lastIndexOf(".");
  const certa = Buffer.from(hmac(jwt.slice(0, i)));
  const veio = Buffer.from(jwt.slice(i + 1));
  return certa.length === veio.length
    && timingSafeEqual(certa, veio);
}

const h = b64({ alg: "HS256" });
const p = b64({ sub: "ana", papel: "cliente" });
const jwt = `${h}.${p}.${hmac(`${h}.${p}`)}`;
for (const parte of jwt.split("."))
  console.log(parte);
console.log(`original: ${confere(jwt)}`);

const admin = b64({ sub: "ana", papel: "admin" });
console.log(`virou admin: `
  + `${confere(jwt.replace(p, admin))}`);
```

```output
eyJhbGciOiJIUzI1NiJ9
eyJzdWIiOiJhbmEiLCJwYXBlbCI6ImNsaWVudGUifQ
3gmuNgtaypk4nSqEaQZj8QQ_0jIoeFOfLS0TMaI7TBA
original: true
virou admin: false
```

```notes
17 = "Conferir é refazer a assinatura com a mesma chave: quem confere sabe assinar. No **RS256** (RSA with SHA-256, RSA com SHA-256), a privada assina e a pública confere."
20 = "Compara em tempo constante: não vaza quantos bytes bateram."
30 = "O atacante troca o payload e mantém a assinatura antiga: não tem a chave."
```

```kotlin name=jwt.kt
import java.security.MessageDigest
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec
import kotlin.io.encoding.Base64

val CHAVE = // 256 bits
    "segredo-de-exemplo-com-32-bytes!"
        .encodeToByteArray()
val B64 = Base64.UrlSafe
    .withPadding(Base64.PaddingOption.ABSENT)

fun b64(json: String) =
    B64.encode(json.encodeToByteArray())

fun hmac(dados: String): String {
    val mac = Mac.getInstance("HmacSHA256")
    mac.init(SecretKeySpec(CHAVE, "HmacSHA256"))
    return B64.encode(
        mac.doFinal(dados.encodeToByteArray()))
}

fun confere(jwt: String): Boolean {
    val esperada = hmac(jwt.substringBeforeLast('.'))
    return MessageDigest.isEqual(
        esperada.encodeToByteArray(),
        jwt.substringAfterLast('.').encodeToByteArray(),
    )
}

fun main() {
    val h = b64("""{"alg":"HS256"}""")
    val p = b64("""{"sub":"ana","papel":"cliente"}""")
    val jwt = "$h.$p.${hmac("$h.$p")}"
    jwt.split('.').forEach(::println)
    println("original: ${confere(jwt)}")

    val admin = b64("""{"sub":"ana","papel":"admin"}""")
    println("virou admin: " +
        confere(jwt.replace(p, admin)))
}
```

```output
eyJhbGciOiJIUzI1NiJ9
eyJzdWIiOiJhbmEiLCJwYXBlbCI6ImNsaWVudGUifQ
3gmuNgtaypk4nSqEaQZj8QQ_0jIoeFOfLS0TMaI7TBA
original: true
virou admin: false
```

```notes
22 = "Conferir é refazer a assinatura com a mesma chave: quem confere pode assinar. No **RS256** (RSA com SHA-256), a privada assina e a pública confere."
24 = "Compara em tempo constante: não vaza quantos bytes bateram."
39 = "O atacante troca o payload e mantém a assinatura antiga: ele não tem a chave."
```

```ruby name=jwt.rb
require "openssl"

CHAVE = "segredo-de-exemplo-com-32-bytes!".freeze # 256 bits

def b64(bytes)
  [bytes].pack("m0").tr("+/", "-_").delete("=")
end

def hmac(dados)
  b64(OpenSSL::HMAC.digest("SHA256", CHAVE, dados))
end

def confere?(jwt)
  dados, _, assinatura = jwt.rpartition(".")
  OpenSSL.secure_compare(hmac(dados), assinatura)
end

h = b64('{"alg":"HS256"}')
pl = b64('{"sub":"ana","papel":"cliente"}')
jwt = "#{h}.#{pl}.#{hmac("#{h}.#{pl}")}"
puts jwt.split(".")
puts "original: #{confere?(jwt)}"

admin = b64('{"sub":"ana","papel":"admin"}')
puts "virou admin: #{confere?(jwt.sub(pl, admin))}"
```

```output
eyJhbGciOiJIUzI1NiJ9
eyJzdWIiOiJhbmEiLCJwYXBlbCI6ImNsaWVudGUifQ
3gmuNgtaypk4nSqEaQZj8QQ_0jIoeFOfLS0TMaI7TBA
original: true
virou admin: false
```

```notes
13 = "Conferir refaz a assinatura: quem confere pode assinar. No **RS256** (RSA com SHA-256), a privada assina, a pública confere."
15 = "Compara em tempo constante: não vaza quantos bytes bateram."
25 = "O atacante troca o payload, mas não tem a chave."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-homolog.log

{{quiz:c2-incident-1}}

# Revogar o bilhete que ninguém guardou

- Logout num JWT sem estado não revoga nada: a cópia vale até o exp. Por isso o access token dura de 5 a 15 minutos.
- O refresh token, de vida longa, é opaco, fica no servidor só como hash e é a parte revogável.
- Na rotação, um refresh velho que reaparece é cópia, e a família inteira cai.
- Revogar antes do exp traz estado de volta: lista de bloqueio por jti ou versão por usuário.

## incidente-pix.log

{{quiz:c3-incident-1}}

## ideia.md

```md
# Access curto, refresh que se revoga
- **Access token**: o JWT de 5 a 15 minutos que chega na API.
- **Refresh token**: vida longa, só serve para pedir um access novo.
- O refresh é **opaco** (256 bits aleatórios), e o banco guarda só o hash.
- **Rotação**: cada uso devolve um refresh novo e marca o velho como usado. Todos são da mesma **família**.
- Um refresh velho que reaparece é cópia: **a família inteira cai.**
```

```notes
2 = "Claim é foto da emissão: papel removido agora vale até o exp. Regra de dado (dono da conta 43) se confere no banco."
5 = "Duas abas renovando juntas parecem reuso: muitos sistemas aceitam o refresh anterior por poucos segundos."
```

```panel
kind = "table"
title = "Como revogar um JWT"
header = ["Jeito", "Custo"]
rows = [
  ["Expiração curta", "sem estado, mas o bloqueio demora até o exp"],
  ["Lista de bloqueio por `jti`", "uma consulta por requisição; **TTL** (Time To Live, Tempo de Vida) = o que falta do exp"],
  ["Versão por usuário", "uma consulta por requisição; sobe a versão e todos os tokens velhos caem"],
  ["Trocar a chave", "desloga todo mundo"],
]
```

## RefreshRotacao.java

```java
import java.security.*;
import java.util.*;

public class RefreshRotacao {
    record Reg(String familia, boolean usado) {}
    static Map<String, Reg> banco = new HashMap<>();
    static Set<String> revogadas = new HashSet<>();

    static String sha256(String s) throws Exception {
        var d = MessageDigest.getInstance("SHA-256")
            .digest(s.getBytes());
        return HexFormat.of().formatHex(d);
    }

    static String emitir(String fam) throws Exception {
        var b = new byte[32]; // 256 bits aleatórios
        new SecureRandom().nextBytes(b);
        String refresh =
            HexFormat.of().formatHex(b);
        banco.put(sha256(refresh),
            new Reg(fam, false));
        return refresh;
    }

    static String renovar(String refresh)
            throws Exception {
        String hash = sha256(refresh);
        Reg r = banco.get(hash);
        if (revogadas.contains(r.familia())) {
            System.out.println(
                "negado: sessão revogada");
            return null;
        }
        if (r.usado()) {
            revogadas.add(r.familia());
            System.out.println(
                "reuso: família revogada");
            return null;
        }
        banco.put(hash,
            new Reg(r.familia(), true));
        System.out.println("renovado: refresh novo");
        return emitir(r.familia());
    }

    public static void main(String[] a)
            throws Exception {
        String r1 = emitir("familia-1");
        System.out.println("login: emite r1");
        String r2 = renovar(r1); // o usuário
        renovar(r1); // atacante, com a cópia
        renovar(r2); // o usuário, de novo
    }
}
```

```output
login: emite r1
renovado: refresh novo
reuso: família revogada
negado: sessão revogada
```

```notes
20 = "Vazou o banco, não vazam refresh tokens: só o hash fica guardado, como senha."
40 = "No banco é UPDATE ... SET usado = true WHERE hash = ? AND usado = false: com dois pedidos juntos, só um leva."
```

```python name=refresh_rotacao.py
import secrets
from dataclasses import dataclass
from hashlib import sha256


@dataclass
class Reg:
    familia: str
    usado: bool = False


banco: dict[str, Reg] = {}
revogadas: set[str] = set()


def resumo_de(s: str) -> str:
    return sha256(s.encode()).hexdigest()


def emitir(fam: str) -> str:
    refresh = secrets.token_hex(32)  # 256 bits
    banco[resumo_de(refresh)] = Reg(fam)
    return refresh


def renovar(refresh: str) -> str | None:
    r = banco[resumo_de(refresh)]
    if r.familia in revogadas:
        print("negado: sessão revogada")
        return None
    if r.usado:
        revogadas.add(r.familia)
        print("reuso: família revogada")
        return None
    r.usado = True
    print("renovado: refresh novo")
    return emitir(r.familia)


r1 = emitir("familia-1")
print("login: emite r1")
r2 = renovar(r1)  # o usuário
renovar(r1)  # atacante, com a cópia
renovar(r2)  # o usuário, de novo
```

```output
login: emite r1
renovado: refresh novo
reuso: família revogada
negado: sessão revogada
```

```notes
22 = "Vazou o banco, não vazam refresh tokens: só o hash fica guardado, como senha."
35 = "No banco é UPDATE ... SET usado = true WHERE hash = ? AND usado = false: com dois pedidos juntos, só um leva."
```

```go name=refresh_rotacao.go
package main

import (
	"crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"fmt"
)

type Reg struct {
	familia string
	usado   bool
}

var banco = map[string]Reg{}
var revogadas = map[string]bool{}

func resumoDe(s string) string {
	return fmt.Sprintf("%x", sha256.Sum256([]byte(s)))
}

func emitir(fam string) string {
	b := make([]byte, 32) // 256 bits aleatórios
	rand.Read(b)
	refresh := hex.EncodeToString(b)
	banco[resumoDe(refresh)] = Reg{fam, false}
	return refresh
}

func renovar(refresh string) string {
	hash := resumoDe(refresh)
	r := banco[hash]
	if revogadas[r.familia] {
		fmt.Println("negado: sessão revogada")
		return ""
	}
	if r.usado {
		revogadas[r.familia] = true
		fmt.Println("reuso: família revogada")
		return ""
	}
	banco[hash] = Reg{r.familia, true}
	fmt.Println("renovado: refresh novo")
	return emitir(r.familia)
}

func main() {
	r1 := emitir("familia-1")
	fmt.Println("login: emite r1")
	r2 := renovar(r1) // o usuário
	renovar(r1)       // atacante, com a cópia
	renovar(r2)       // o usuário, de novo
}
```

```output
login: emite r1
renovado: refresh novo
reuso: família revogada
negado: sessão revogada
```

```notes
26 = "Vazou o banco, não vazam refresh tokens: só o hash fica guardado, como senha."
42 = "No banco é UPDATE ... SET usado = true WHERE hash = ? AND usado = false: com dois pedidos juntos, só um leva."
```

```typescript name=refresh-rotacao.ts
import { createHash, randomBytes } from "node:crypto";

type Reg = { familia: string; usado: boolean };
const banco = new Map<string, Reg>();
const revogadas = new Set<string>();

const sha256 = (s: string): string =>
  createHash("sha256").update(s).digest("hex");

function emitir(familia: string): string {
  // 256 bits aleatórios
  const refresh = randomBytes(32).toString("hex");
  banco.set(sha256(refresh), { familia, usado: false });
  return refresh;
}

function renovar(refresh: string): string {
  const hash = sha256(refresh);
  const r = banco.get(hash)!;
  if (revogadas.has(r.familia)) {
    console.log("negado: sessão revogada");
    return "";
  }
  if (r.usado) {
    revogadas.add(r.familia);
    console.log("reuso: família revogada");
    return "";
  }
  banco.set(hash, { ...r, usado: true });
  console.log("renovado: refresh novo");
  return emitir(r.familia);
}

const r1 = emitir("familia-1");
console.log("login: emite r1");
const r2 = renovar(r1); // o usuário
renovar(r1); // atacante, com a cópia
renovar(r2); // o usuário, de novo
```

```output
login: emite r1
renovado: refresh novo
reuso: família revogada
negado: sessão revogada
```

```notes
13 = "Vazou o banco, não vazam refresh tokens: só o hash fica guardado, como senha."
29 = "No banco é UPDATE ... SET usado = true WHERE hash = ? AND usado = false: com dois pedidos juntos, só um leva."
```

```kotlin name=refresh_rotacao.kt
import java.security.MessageDigest
import java.security.SecureRandom

data class Reg(val familia: String, val usado: Boolean)

val banco = mutableMapOf<String, Reg>()
val revogadas = mutableSetOf<String>()

fun sha256(s: String) =
    MessageDigest.getInstance("SHA-256")
        .digest(s.encodeToByteArray()).toHexString()

fun emitir(familia: String): String {
    val bytes = ByteArray(32) // 256 bits aleatórios
    SecureRandom().nextBytes(bytes)
    val refresh = bytes.toHexString()
    banco[sha256(refresh)] = Reg(familia, false)
    return refresh
}

fun renovar(refresh: String): String? {
    val hash = sha256(refresh)
    val r = banco.getValue(hash)
    if (r.familia in revogadas) {
        println("negado: sessão revogada")
        return null
    }
    if (r.usado) {
        revogadas += r.familia
        println("reuso: família revogada")
        return null
    }
    banco[hash] = r.copy(usado = true)
    println("renovado: refresh novo")
    return emitir(r.familia)
}

fun main() {
    val r1 = emitir("familia-1")
    println("login: emite r1")
    val r2 = checkNotNull(renovar(r1)) // o usuário
    renovar(r1) // atacante, com a cópia
    renovar(r2) // o usuário, de novo
}
```

```output
login: emite r1
renovado: refresh novo
reuso: família revogada
negado: sessão revogada
```

```notes
17 = "Se o banco vazar, os refresh não vazam: só o hash é guardado, como senha."
33 = "No banco é UPDATE ... SET usado = true WHERE hash = ? AND usado = false: com duas requisições simultâneas, só uma ganha."
```

```ruby name=refresh_rotacao.rb
require "digest"
require "securerandom"

Reg = Data.define(:familia, :usado)

class Cofre
  def initialize
    @banco = {}
    @revogadas = Set.new
  end

  def emitir(familia)
    refresh = SecureRandom.hex(32) # 256 bits
    @banco[sha256(refresh)] = Reg.new(familia, false)
    refresh
  end

  def renovar(refresh)
    hash = sha256(refresh)
    reg = @banco.fetch(hash)
    return puts "negado: sessão revogada" if @revogadas.include?(reg.familia)
    return revogar(reg.familia) if reg.usado

    @banco[hash] = reg.with(usado: true)
    puts "renovado: refresh novo"
    emitir(reg.familia)
  end

  private

  def sha256(texto) = Digest::SHA256.hexdigest(texto)

  def revogar(familia)
    @revogadas << familia
    puts "reuso: família revogada"
  end
end

cofre = Cofre.new
r1 = cofre.emitir("familia-1")
puts "login: emite r1"
r2 = cofre.renovar(r1) # o usuário
cofre.renovar(r1) # atacante, com a cópia
cofre.renovar(r2) # o usuário, de novo
```

```output
login: emite r1
renovado: refresh novo
reuso: família revogada
negado: sessão revogada
```

```notes
14 = "Se o banco vazar, os refresh não vazam: só o hash é guardado, como senha."
24 = "No banco é UPDATE ... SET usado = true WHERE hash = ? AND usado = false: com duas requisições simultâneas, só uma ganha."
```

# Cookie, header e o navegador

- O navegador manda o cookie sozinho, por isso o cookie traz CSRF. O cabeçalho Authorization ele não inventa.
- Cookie de sessão sai com HttpOnly, Secure e SameSite=Lax.
- csrf(c -> c.disable()) só em API que autentica por Bearer e é STATELESS.
- Token em localStorage é lido por qualquer script da página: no navegador, prefiro BFF com cookie HttpOnly.

## ideia.md

```md
# O navegador manda o cookie sozinho
- Cookie é automático: outro site dispara a requisição levando a sua sessão. É o **CSRF** (Cross-Site Request Forgery, Falsificação de Requisição entre Sites).
- O Bearer no `Authorization` não vai sozinho: o código escolhe mandar.
- Token no `localStorage` + **XSS** (Cross-Site Scripting, Script entre Sites) = token levado embora.
- A **SPA** (Single-Page Application, Aplicação de Página Única) fala com um **BFF** (Backend for Frontend, Backend para o Frontend): ele guarda os tokens e entrega ao navegador só um cookie HttpOnly.
```

```notes
2 = "SameSite olha o site, não a origem: app.exemplo.com e blog.exemplo.com são o mesmo site, e Lax deixa passar navegação GET."
4 = "XSS com HttpOnly ainda age como o usuário com a página aberta, mas não leva a credencial embora."
```

```panel
kind = "table"
title = "Atributos do cookie de sessão"
header = ["Atributo", "O que faz"]
rows = [
  ["`HttpOnly`", "esconde o cookie do JavaScript: XSS não lê"],
  ["`Secure`", "só manda em HTTPS"],
  ["`SameSite=Lax`", "não vai em requisição de outro site, exceto navegação GET; corta a maior parte do CSRF"],
  ["`SameSite=Strict`", "nunca vai de outro site: quem chega por link externo aparece deslogado"],
  ["`SameSite=None`", "vai sempre e exige Secure; só para iframe ou login único"],
]
```

## incidente-xss.text

{{quiz:c4-incident-1}}

## SecurityConfig.java

{{quiz:c4-trap-1}}

# Mais fundo: o que o entrevistador cava

- Troca de chave: publicar, esperar mais que o cache, assinar com a nova e aposentar a velha só depois do último exp.
- Tudo no header é do atacante até a assinatura: alg, kid, jku e x5u ficam presos à configuração.
- Revogar e lançar exceção num @Transactional desfaz a revogação no rollback.
- O timeout de sessão do Boot é ocioso, não absoluto; maximumSessions com réplicas precisa de registro compartilhado.

## incidente-rotacao.log

{{quiz:c5-incident-1}}

## header-atacante.md

```md
# O header é do atacante
- Até a assinatura conferir, tudo no header é entrada do atacante.
- `alg`: trocar RS256 por HS256 e usar a chave pública como segredo do HMAC. É a confusão de algoritmo.
- `kid` usado para montar caminho ou **SQL** (Structured Query Language, Linguagem de Consulta Estruturada) já deu path traversal e SQL injection.
- `jku` e `x5u` apontam a **URL** (Uniform Resource Locator, Localizador Uniforme de Recursos) com a chave do atacante.
- Regra: algoritmo e fonte de chaves vêm da configuração (**RFC** (Request for Comments, Pedido de Comentários) 8725). O NimbusJwtDecoder já faz isso.
```

```notes
6 = "Vazou a chave privada? Tirar do JWKS não revoga: cada serviço confia na cópia em cache até vencer. Cache de minutos e jeito de forçar refresh."
```

```panel
kind = "table"
title = "O que o atacante mexe no header"
header = ["Campo", "Ataque", "Defesa"]
rows = [
  ["`alg`", "none, ou RS256 virando HS256 com a chave pública", "algoritmo fixo na configuração"],
  ["`kid`", "caminho de arquivo ou SQL montado com o valor", "resolver só dentro do seu conjunto de chaves"],
  ["`jku`, `x5u`", "URL com a chave do atacante", "ignorar, ou lista de URLs permitidas"],
]
```

## RenovarRefresh.java

{{quiz:c5-trap-1}}
