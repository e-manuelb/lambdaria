+++
title = "DNS, domínios e hospedagem"
npc = "Dona Lúmen"
hello = [
  "Psiu, fala baixo que o farol está respondendo.",
  "Todo barco me pergunta o caminho. Eu anoto a resposta com prazo de validade.",
]
after = "Prazo vencido, pergunta de novo. Prazo eterno, barco perdido."

[techniques.lower-ttl-first]
name = "Baixar o TTL antes"
desc = "Dias antes da migração, TTL de 60 s; espere o antigo vencer e só então troque o IP."

[techniques.jvm-dns-ttl]
name = "TTL da JVM sob controle"
desc = "networkaddress.cache.ttl curto, até 60 s, nunca -1; falhas ficam 10 s em cache."

[techniques.alias-at-apex]
name = "ALIAS no apex"
desc = "O domínio raiz não aceita CNAME; use ALIAS ou CNAME flattening do provedor."
+++

# Do nome ao IP, com prazo de validade

- A resposta vem de uma cadeia: stub, recursivo, raiz, TLD, autoritativo. Só o autoritativo tem a resposta oficial.
- Toda resposta, até os encaminhamentos, fica em cache pelo TTL. Por isso quase nada sobe até a raiz.
- O DNS não avisa de mudança: tudo vence por expiração. "Propagação" é cache vencendo.

## ideia.md

```md
# Do nome ao IP, com prazo de validade
- O **DNS** (Domain Name System, Sistema de Nomes de Domínio) troca um nome por um **IP** (Internet Protocol, Protocolo de Internet).
- Sua app pergunta ao **stub resolver** do sistema operacional.
- Ele pergunta ao **recursivo**, que percorre a árvore: raiz, **TLD** (Top-Level Domain, Domínio de Topo) e autoritativo.
- A raiz conhece os TLDs. O TLD conhece o autoritativo. Só o autoritativo sabe a resposta oficial.
- Cada resposta traz um **TTL** (Time To Live, Tempo de Vida) e fica em cache, como o post-it da telefonista.
- Ninguém avisa de mudança: tudo vence por expiração.
```

```notes
3 = "`/etc/resolv.conf` diz qual recursivo perguntar."
4 = "O do provedor, o da VPC (Virtual Private Cloud, Nuvem Privada Virtual) ou um público como 8.8.8.8."
```

```panel
kind = "table"
title = "TTLs reais de cada salto"
caption = "Saída real do dig +trace, out/2026."
header = ["Quem respondeu", "O que guardou", "TTL"]
rows = [
  ["raiz", "NS (Name Server, Servidor de Nomes) de `br.`", "172.800 s"],
  ["`.br`", "NS do domínio", "3.600 s"],
  ["autoritativo", "o registro final", "60 s"],
]
```

## Resolvedor.java

```java
import java.util.*;

public class Resolvedor {
    record Resposta(String valor, long venceEm) {}
    // a quem pergunta, o que guarda e o TTL (s)
    static String[][] arvore = {
        {"raiz", "NS de br.", "a.dns.br", "172800"},
        {".br", "NS de lojaexemplo", "ns1.prov", "3600"},
        {"autoritativo", "A api", "203.0.113.20", "60"},
    };
    static Map<String, Resposta> cache = new HashMap<>();

    static String resolver(long agora) {
        List<String> perguntou = new ArrayList<>();
        String valor = null;
        for (String[] nivel : arvore) {
            Resposta r = cache.get(nivel[1]);
            if (r == null || agora >= r.venceEm()) {
                perguntou.add(nivel[0]);
                long ttl = Long.parseLong(nivel[3]);
                r = new Resposta(nivel[2], agora + ttl);
                cache.put(nivel[1], r);
            }
            valor = r.valor();
        }
        String quem = perguntou.isEmpty()
            ? "ninguém (cache)" : perguntou.toString();
        return valor + "  perguntou a " + quem;
    }

    public static void main(String[] args) {
        for (long t : new long[] {0, 30, 61, 4000}) {
            System.out.printf("t=%4ds  %s%n",
                t, resolver(t));
        }
    }
}
```

```output
t=   0s  203.0.113.20  perguntou a [raiz, .br, autoritativo]
t=  30s  203.0.113.20  perguntou a ninguém (cache)
t=  61s  203.0.113.20  perguntou a [autoritativo]
t=4000s  203.0.113.20  perguntou a [.br, autoritativo]
```

```notes
6 = "Cada linha é um encaminhamento. O resolvedor guarda até os encaminhamentos."
8 = "O NS do .br venceu em 3.600 s. O da raiz dura 2 dias: em t=4000 ela segue em cache."
```

```rust name=resolvedor.rs
use std::collections::HashMap;

struct Resposta {
    valor: &'static str,
    vence_em: u64,
}

// a quem pergunta, o que guarda, a resposta e o TTL (s)
const ARVORE: [(&str, &str, &str, u64); 3] = [
    ("raiz", "NS de br.", "a.dns.br", 172800),
    (".br", "NS de lojaexemplo", "ns1.prov", 3600),
    ("autoritativo", "A api", "203.0.113.20", 60),
];

fn resolver(cache: &mut HashMap<&str, Resposta>, agora: u64) -> String {
    let mut perguntou = Vec::new();
    let mut valor = "";
    for (quem, chave, resposta, ttl) in ARVORE {
        if cache.get(chave).is_none_or(|r| agora >= r.vence_em) {
            perguntou.push(quem);
            cache.insert(chave, Resposta { valor: resposta, vence_em: agora + ttl });
        }
        valor = cache[chave].valor;
    }
    let quem = if perguntou.is_empty() {
        "ninguém (cache)".to_string()
    } else {
        format!("[{}]", perguntou.join(", "))
    };
    format!("{valor}  perguntou a {quem}")
}

fn main() {
    let mut cache = HashMap::new();
    for t in [0, 30, 61, 4000] {
        println!("t={t:4}s  {}", resolver(&mut cache, t));
    }
}
```

```output
t=   0s  203.0.113.20  perguntou a [raiz, .br, autoritativo]
t=  30s  203.0.113.20  perguntou a ninguém (cache)
t=  61s  203.0.113.20  perguntou a [autoritativo]
t=4000s  203.0.113.20  perguntou a [.br, autoritativo]
```

```notes
11 = "O NS do .br venceu em 3.600 s. O da raiz dura 2 dias: em t=4000 ela segue em cache."
18 = "Cada iteração é um encaminhamento. O resolvedor guarda até os encaminhamentos."
```

```python name=resolvedor.py
ARVORE = [
    # a quem pergunta, o que guarda, a resposta e o TTL (s)
    ("raiz", "NS de br.", "a.dns.br", 172800),
    (".br", "NS de lojaexemplo", "ns1.prov", 3600),
    ("autoritativo", "A api", "203.0.113.20", 60),
]

Cache = dict[str, tuple[str, int]]  # chave -> (resposta, vence em)


def resolver(cache: Cache, agora: int) -> str:
    perguntou = []
    valor = ""
    for quem, chave, resposta, ttl in ARVORE:
        if chave not in cache or agora >= cache[chave][1]:
            perguntou.append(quem)
            cache[chave] = (resposta, agora + ttl)
        valor = cache[chave][0]
    quem = f"[{', '.join(perguntou)}]" if perguntou else "ninguém (cache)"
    return f"{valor}  perguntou a {quem}"


cache: Cache = {}
for t in (0, 30, 61, 4000):
    print(f"t={t:4}s  {resolver(cache, t)}")
```

```output
t=   0s  203.0.113.20  perguntou a [raiz, .br, autoritativo]
t=  30s  203.0.113.20  perguntou a ninguém (cache)
t=  61s  203.0.113.20  perguntou a [autoritativo]
t=4000s  203.0.113.20  perguntou a [.br, autoritativo]
```

```notes
15 = "Cada nível é guardado à parte, com o próprio TTL: em t=61 só o registro A venceu."
```

```go name=resolvedor.go
package main

import (
	"fmt"
	"strings"
)

type resposta struct {
	valor   string
	venceEm int64
}

// a quem pergunta, o que guarda, a resposta e o TTL (s)
var arvore = []struct {
	quem, chave, valor string
	ttl                int64
}{
	{"raiz", "NS de br.", "a.dns.br", 172800},
	{".br", "NS de lojaexemplo", "ns1.prov", 3600},
	{"autoritativo", "A api", "203.0.113.20", 60},
}

var cache = map[string]resposta{}

func resolver(agora int64) string {
	var perguntados []string
	var valor string
	for _, nivel := range arvore {
		r, ok := cache[nivel.chave]
		if !ok || agora >= r.venceEm {
			perguntados = append(perguntados, nivel.quem)
			r = resposta{nivel.valor, agora + nivel.ttl}
			cache[nivel.chave] = r
		}
		valor = r.valor
	}
	quem := "ninguem (cache)"
	if len(perguntados) > 0 {
		quem = "[" + strings.Join(perguntados, ", ") + "]"
	}
	return valor + "  perguntou a " + quem
}

func main() {
	for _, t := range []int64{0, 30, 61, 4000} {
		fmt.Printf("t=%4ds  %s\n", t, resolver(t))
	}
}
```

```output
t=   0s  203.0.113.20  perguntou a [raiz, .br, autoritativo]
t=  30s  203.0.113.20  perguntou a ninguem (cache)
t=  61s  203.0.113.20  perguntou a [autoritativo]
t=4000s  203.0.113.20  perguntou a [.br, autoritativo]
```

```notes
18 = "Cada linha é uma indicação. O recursivo guarda até as indicações."
19 = "O NS do .br venceu aos 3.600 s. O da raiz vale 2 dias: em t=4000 ainda está no cache."
```

```typescript name=resolvedor.ts
type Resposta = { valor: string; venceEm: number };

// a quem pergunta, o que guarda, a resposta e o TTL (s)
const arvore = [
  ["raiz", "NS de br.", "a.dns.br", 172800],
  [".br", "NS de lojaexemplo", "ns1.prov", 3600],
  ["autoritativo", "A api", "203.0.113.20", 60],
] as const;

const cache = new Map<string, Resposta>();

function resolver(agora: number): string {
  const perguntados: string[] = [];
  let valor = "";
  for (const [quem, chave, resposta, ttl] of arvore) {
    let guardada = cache.get(chave);
    if (!guardada || agora >= guardada.venceEm) {
      perguntados.push(quem);
      guardada = { valor: resposta, venceEm: agora + ttl };
      cache.set(chave, guardada);
    }
    valor = guardada.valor;
  }
  const a = perguntados.length
    ? `[${perguntados.join(", ")}]`
    : "ninguém (cache)";
  return `${valor}  perguntou a ${a}`;
}

for (const t of [0, 30, 61, 4000]) {
  console.log(`t=${String(t).padStart(4)}s  ${resolver(t)}`);
}
```

```output
t=   0s  203.0.113.20  perguntou a [raiz, .br, autoritativo]
t=  30s  203.0.113.20  perguntou a ninguém (cache)
t=  61s  203.0.113.20  perguntou a [autoritativo]
t=4000s  203.0.113.20  perguntou a [.br, autoritativo]
```

```notes
5 = "Cada linha é uma indicação. O recursivo guarda até as indicações."
6 = "O NS do .br venceu aos 3.600 s. O da raiz vale 2 dias: em t=4000 ainda está no cache."
```

```kotlin name=resolvedor.kt
data class Nivel(val quem: String, val chave: String,
    val resposta: String, val ttl: Long)

data class Resposta(val valor: String, val venceEm: Long)

// a quem pergunta, o que guarda, a resposta e o TTL (s)
val arvore = listOf(
    Nivel("raiz", "NS de br.", "a.dns.br", 172800),
    Nivel(".br", "NS de lojaexemplo", "ns1.prov", 3600),
    Nivel("autoritativo", "A api", "203.0.113.20", 60),
)

fun resolver(cache: MutableMap<String, Resposta>, agora: Long): String {
    val perguntou = mutableListOf<String>()
    var valor = ""
    for ((quem, chave, resposta, ttl) in arvore) {
        var achada = cache[chave]
        if (achada == null || agora >= achada.venceEm) {
            perguntou += quem
            achada = Resposta(resposta, agora + ttl)
            cache[chave] = achada
        }
        valor = achada.valor
    }
    val quem =
        if (perguntou.isEmpty()) "ninguém (cache)" else "$perguntou"
    return "$valor  perguntou a $quem"
}

fun main() {
    val cache = mutableMapOf<String, Resposta>()
    for (t in listOf(0, 30, 61, 4000)) {
        val linha = resolver(cache, t.toLong())
        println("t=${"%4d".format(t)}s  $linha")
    }
}
```

```output
t=   0s  203.0.113.20  perguntou a [raiz, .br, autoritativo]
t=  30s  203.0.113.20  perguntou a ninguém (cache)
t=  61s  203.0.113.20  perguntou a [autoritativo]
t=4000s  203.0.113.20  perguntou a [.br, autoritativo]
```

```notes
7 = "Cada linha é uma indicação. O resolvedor guarda até as indicações."
9 = "O NS do .br venceu aos 3.600 s. O da raiz dura 2 dias: em t=4000 ainda está no cache."
```

```php name=resolvedor.php
<?php

declare(strict_types=1);

// a quem pergunta, o que guarda e o TTL (s)
const ARVORE = [
    ["raiz", "NS de br.", "a.dns.br", 172800],
    [".br", "NS de lojaexemplo", "ns1.prov", 3600],
    ["autoritativo", "A api", "203.0.113.20", 60],
];

/** @param array<string, array{string, int}> $cache */
function resolver(array &$cache, int $agora): string
{
    $perguntou = [];
    $valor = "";
    foreach (ARVORE as [$quem, $chave, $resposta, $ttl]) {
        if (!isset($cache[$chave]) || $agora >= $cache[$chave][1]) {
            $perguntou[] = $quem;
            $cache[$chave] = [$resposta, $agora + $ttl];
        }
        $valor = $cache[$chave][0];
    }
    $lista = $perguntou
        ? "[" . implode(", ", $perguntou) . "]"
        : "ninguém (cache)";
    return "$valor  perguntou a $lista";
}

$cache = [];
foreach ([0, 30, 61, 4000] as $t) {
    printf("t=%4ds  %s\n", $t, resolver($cache, $t));
}
```

```output
t=   0s  203.0.113.20  perguntou a [raiz, .br, autoritativo]
t=  30s  203.0.113.20  perguntou a ninguém (cache)
t=  61s  203.0.113.20  perguntou a [autoritativo]
t=4000s  203.0.113.20  perguntou a [.br, autoritativo]
```

```notes
18 = "Só pergunta o que ainda não sabe ou o que já venceu: cada resposta tem o próprio prazo."
20 = "Cada linha é um encaminhamento, e o resolvedor também o guarda."
```

```panel
kind = "list"
title = "Meça na sua máquina"
items = [
  "`dig +trace +nodnssec www.mercadolivre.com.br`",
  "`dig www.registro.br +noall +answer` duas vezes: o TTL diminui.",
]
```

# Os caches que seguram o IP velho

- A JVM ignora o TTL do registro: guarda 30 s os acertos e 10 s as falhas. Com -1, para sempre.
- Pior caso de IP velho depois da troca: TTL do registro + prazo da JVM.
- DNS só é consultado ao abrir conexão: o pool segue no IP antigo até a conexão morrer.

## ideia.md

```md
# Quem guarda o IP velho
- Há camadas de cache: **JVM** (Java Virtual Machine, Máquina Virtual Java), sistema operacional e resolvedor.
- As que respeitam o TTL vencem juntas: o resolvedor repassa o TTL já descontado.
- A JVM **ignora o TTL**: 30 s para acertos, 10 s para falhas, e `-1` é para sempre.
- O pool nem pergunta ao DNS: só consulta ao abrir conexão nova.
```

```notes
4 = "O security manager (que vira -1) foi desligado de vez no Java 24, mas imagens antigas ainda herdam -1."
5 = "Conexão aberta só volta ao DNS quando morre ou é reciclada: no HikariCP, pelo `maxLifetime` (30 min por padrão)."
```

```panel
kind = "flow"
title = "Quem guarda a resposta"
caption = "Pior caso: TTL do registro + prazo da JVM."
steps = [
  "App",
  "Cache da JVM",
  "Sistema operacional",
  "Resolvedor",
  "Autoritativo",
]
```

## CacheDeDns.java

```java
public class CacheDeDns {
    record Entrada(String ip, long venceEm) {}

    static String autoritativo = "203.0.113.10";
    static final long TTL_REGISTRO = 300; // do dono
    static final long TTL_JVM = 30; // ignora o registro
    static Entrada resolvedor, jvm;

    static String faltam(Entrada e, long t) {
        return ", faltam " + (e.venceEm() - t) + " s";
    }

    static String resolver(long t) {
        if (jvm != null && t < jvm.venceEm())
            return jvm.ip() + " ← cache da JVM"
                + faltam(jvm, t);
        String de = "cache do resolvedor";
        if (resolvedor != null
            && t < resolvedor.venceEm())
            de += faltam(resolvedor, t);
        else {
            resolvedor = new Entrada(autoritativo,
                t + TTL_REGISTRO);
            de = "perguntou ao autoritativo";
        }
        jvm = new Entrada(resolvedor.ip(), t + TTL_JVM);
        return resolvedor.ip() + " ← " + de;
    }

    public static void main(String[] args) {
        long[] ts = {0, 20, 40, 100, 295, 310, 330};
        long viu = -1;
        for (long t : ts) {
            if (t == 100) {
                autoritativo = "198.51.100.20";
                System.out.println("--- IP trocado ---");
            }
            String r = resolver(t);
            if (t >= 100 && viu < 0
                && r.startsWith(autoritativo)) viu = t;
            System.out.printf("t=%3ds  %s%n", t, r);
        }
        System.out.println("IP novo em t=" + viu + "s");
        System.out.println("Pior caso: "
            + (TTL_REGISTRO + TTL_JVM) + " s");
    }
}
```

```output
t=  0s  203.0.113.10 ← perguntou ao autoritativo
t= 20s  203.0.113.10 ← cache da JVM, faltam 10 s
t= 40s  203.0.113.10 ← cache do resolvedor, faltam 260 s
--- IP trocado ---
t=100s  203.0.113.10 ← cache do resolvedor, faltam 200 s
t=295s  203.0.113.10 ← cache do resolvedor, faltam 5 s
t=310s  203.0.113.10 ← cache da JVM, faltam 15 s
t=330s  198.51.100.20 ← perguntou ao autoritativo
IP novo em t=330s
Pior caso: 330 s
```

```notes
6 = "Prazo próprio da JVM, não o do registro."
26 = "Em t=295 a JVM guardou o IP velho que o resolvedor ainda dava. Em t=310 o resolvedor já tem o novo; a JVM, não."
```

```panel
kind = "list"
title = "Como configurar no Spring Boot"
items = [
  "`Security.setProperty(\"networkaddress.cache.ttl\", \"10\")` antes do `SpringApplication.run`.",
  "Ou no contêiner: `JAVA_TOOL_OPTIONS=\"-Dsun.net.inetaddr.ttl=10\"`.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-failover-banco.log

{{quiz:c2-incident-1}}

# Cache de DNS em Rust {track=rust}

- A biblioteca padrão pergunta ao sistema a cada chamada, não guarda nada e esconde o TTL.
- Cache existe onde você o põe: uma biblioteca de DNS ou o seu código.
- A política é sua: seguir o TTL que resta, impor um teto, guardar falha por segundos.

## ideia.md

```md
# Quem guarda o IP velho num serviço Rust
- `ToSocketAddrs` (usado pelo `TcpStream::connect("host:porta")`) pergunta ao **sistema operacional** a cada chamada. A biblioteca padrão **não tem cache de DNS** e esconde o **TTL**.
- O sistema e o resolvedor respeitam o TTL, como em qualquer linguagem.
- O processo só tem o cache que **sua biblioteca ou seu código** trazem.
- O **pool** de um cliente HTTP guarda conexões, não nomes: o DNS só é perguntado ao abrir uma.
- Um `SocketAddr` é só um número: nada nele diz quando perguntar de novo.
```

```notes
4 = "No `hickory-resolver`: `positive_max_ttl`, e `negative_max_ttl` para falhas."
5 = "O `reqwest` guarda uma conexão ociosa por 90 s por padrão. Conexão ocupada nunca fica ociosa."
```

## cache_de_dns.rs

```rust
const TTL_REGISTRO: u64 = 300; // do dono
const TTL_MAX: u64 = 60; // teto nosso, o registro pode dizer mais

struct Entrada {
    ip: &'static str,
    vence_em: u64,
}

impl Entrada {
    fn faltam(&self, t: u64) -> String {
        format!(", faltam {} s", self.vence_em - t)
    }
}

struct Dns {
    autoritativo: &'static str,
    resolvedor: Option<Entrada>,
    app: Option<Entrada>,
}

impl Dns {
    fn resolver(&mut self, t: u64) -> String {
        if let Some(e) = self.app.as_ref().filter(|e| t < e.vence_em) {
            return format!("{} ← cache da app{}", e.ip, e.faltam(t));
        }
        let de = match self.resolvedor.as_ref().filter(|e| t < e.vence_em) {
            Some(e) => format!("cache do resolvedor{}", e.faltam(t)),
            None => {
                let ip = self.autoritativo;
                self.resolvedor = Some(Entrada { ip, vence_em: t + TTL_REGISTRO });
                "perguntou ao autoritativo".to_string()
            }
        };
        let r = self.resolvedor.as_ref().unwrap();
        // guarda o que resta do TTL, até o teto
        let ttl = (r.vence_em - t).min(TTL_MAX);
        self.app = Some(Entrada { ip: r.ip, vence_em: t + ttl });
        format!("{} ← {de}", r.ip)
    }
}

fn main() {
    let mut dns = Dns { autoritativo: "203.0.113.10", resolvedor: None, app: None };
    let mut viu = None;
    for t in [0, 20, 40, 100, 295, 310, 330] {
        if t == 100 {
            dns.autoritativo = "198.51.100.20";
            println!("--- IP trocado ---");
        }
        let r = dns.resolver(t);
        if t >= 100 && viu.is_none() && r.starts_with(dns.autoritativo) {
            viu = Some(t);
        }
        println!("t={t:3}s  {r}");
    }
    println!("IP novo em t={}s", viu.unwrap());
    println!("Pior caso: {TTL_REGISTRO} s");
}
```

```output
t=  0s  203.0.113.10 ← perguntou ao autoritativo
t= 20s  203.0.113.10 ← cache da app, faltam 40 s
t= 40s  203.0.113.10 ← cache da app, faltam 20 s
--- IP trocado ---
t=100s  203.0.113.10 ← cache do resolvedor, faltam 200 s
t=295s  203.0.113.10 ← cache do resolvedor, faltam 5 s
t=310s  198.51.100.20 ← perguntou ao autoritativo
t=330s  198.51.100.20 ← cache da app, faltam 40 s
IP novo em t=310s
Pior caso: 300 s
```

```notes
2 = "Nosso limite de confiança numa resposta, como o `positive_max_ttl` do `hickory-resolver`."
36 = "A app guarda o TTL que resta, não um novo: vence junto com a cópia do resolvedor."
45 = "Em t=295 o IP velho tem 5 s. Em t=310 ambas venceram."
```

```panel
kind = "list"
title = "Onde configurar"
items = [
  "`hickory-resolver`: `ResolverOpts` com `positive_max_ttl` e `negative_max_ttl`.",
  "`reqwest`: `pool_idle_timeout`; recrie o cliente de tempos em tempos.",
]
```

## armadilha.rs

{{quiz:c2-trap-2}}

## incidente-failover-banco.log

{{quiz:c2-incident-2}}

# Cache de DNS em Python {track=python}

- A biblioteca padrão pergunta ao sistema toda vez e esconde o TTL.
- Cache, só o que você puser.
- Siga o TTL que resta e ponha um teto.

## ideia.md

```md
# Quem guarda o IP velho num serviço Python
- `socket.getaddrinfo` pergunta ao **sistema operacional**. Sem **cache de DNS** nem **TTL** à vista.
- O sistema e o recursivo respeitam o TTL.
- O processo só tem o cache que você trouxer.
- O **pool** (`httpx.Client`) guarda conexões, não nomes.
- Um IP é só uma string, sem prazo.
```

```notes
4 = "O `dnspython` pode guardar pelo TTL."
5 = "Conexão ocupada nunca fica ociosa."
```

## cache_de_dns.py

```python
TTL_DO_REGISTRO = 300  # definido pelo dono
TTL_MAXIMO = 60  # nosso teto, o registro pode dizer mais


class Dns:
    def __init__(self, autoritativo: str) -> None:
        self.autoritativo = autoritativo
        self.recursivo = ("", 0)  # ip, vence em
        self.app = ("", 0)

    def resolver(self, t: int) -> tuple[str, str]:
        ip, vence_em = self.app
        if t < vence_em:
            return ip, f"cache do app, faltam {vence_em - t} s"
        ip, vence_em = self.recursivo
        if t < vence_em:
            origem = f"cache do recursivo, faltam {vence_em - t} s"
        else:
            ip, vence_em = self.autoritativo, t + TTL_DO_REGISTRO
            self.recursivo = (ip, vence_em)
            origem = "perguntou ao autoritativo"
        # guarda o que resta do TTL, até o teto
        self.app = (ip, t + min(vence_em - t, TTL_MAXIMO))
        return ip, origem


dns = Dns("203.0.113.10")
visto = None
for t in (0, 20, 40, 100, 295, 310, 330):
    if t == 100:
        dns.autoritativo = "198.51.100.20"
        print("--- o IP mudou ---")
    ip, origem = dns.resolver(t)
    if visto is None and ip == "198.51.100.20":
        visto = t
    print(f"t={t:3}s  {ip} ← {origem}")
print(f"IP novo em t={visto}s")
print(f"Pior caso: {TTL_DO_REGISTRO} s")
```

```output
t=  0s  203.0.113.10 ← perguntou ao autoritativo
t= 20s  203.0.113.10 ← cache do app, faltam 40 s
t= 40s  203.0.113.10 ← cache do app, faltam 20 s
--- o IP mudou ---
t=100s  203.0.113.10 ← cache do recursivo, faltam 200 s
t=295s  203.0.113.10 ← cache do recursivo, faltam 5 s
t=310s  198.51.100.20 ← perguntou ao autoritativo
t=330s  198.51.100.20 ← cache do app, faltam 40 s
IP novo em t=310s
Pior caso: 300 s
```

```notes
2 = "Nosso teto de confiança."
23 = "Guarda o TTL que resta: vence junto com o recursivo."
38 = "Em t=310 as duas cópias venceram."
```

## armadilha.py

{{quiz:c2-trap-3}}

## incidente-failover-banco.log

{{quiz:c2-incident-3}}

# Cache de DNS em Go {track=go}

- O pacote `net` do Go não guarda cache de DNS.
- Conexão no pool não consulta o nome de novo.
- Se fizer cache, ponha um teto e deixe a entrada velha morrer.

## ideia.md

```md
# Quem guarda o IP velho num serviço Go
- `LookupHost`, do `net.Resolver`, sempre pergunta: sem **cache de DNS**, sem **TTL** visível.
- O sistema operacional e o recursivo podem guardar, e respeitam o TTL.
- O processo só tem o cache que você trouxer.
- `http.Transport` guarda conexões, não nomes: o DNS só é consultado quando ele disca.
```

```notes
2 = "O **TTL** (Time To Live, Tempo de Vida) diz por quanto tempo a resposta pode ficar guardada."
5 = "`http.DefaultTransport` fecha conexões paradas há 90 s."
```

```panel
kind = "list"
title = "Onde ajustar"
items = [
  "`http.Transport`: `IdleConnTimeout`, `CloseIdleConnections`.",
  "`net.Resolver`: `PreferGo` e `Dial` escolhem o servidor DNS.",
]
```

## cache_de_dns.go

```go
package main

import "fmt"

const (
	ttlDoRegistro = 300 // definido pelo dono
	ttlMaximo     = 60  // nosso teto, o registro pode dizer mais
)

type entrada struct {
	ip      string
	venceEm int
}

type dns struct {
	autoritativo   string
	recursivo, app entrada
}

func (d *dns) resolver(t int) (string, string) {
	if t < d.app.venceEm {
		return d.app.ip, fmt.Sprintf("cache do app, faltam %d s",
			d.app.venceEm-t)
	}
	origem := "perguntou ao autoritativo"
	if t < d.recursivo.venceEm {
		origem = fmt.Sprintf("cache do recursivo, faltam %d s",
			d.recursivo.venceEm-t)
	} else {
		d.recursivo = entrada{d.autoritativo, t + ttlDoRegistro}
	}
	// guarda o que resta do TTL, ate o teto
	resta := min(d.recursivo.venceEm-t, ttlMaximo)
	d.app = entrada{d.recursivo.ip, t + resta}
	return d.app.ip, origem
}

func main() {
	d := &dns{autoritativo: "203.0.113.10"}
	visto := -1
	for _, t := range []int{0, 20, 40, 100, 295, 310, 330} {
		if t == 100 {
			d.autoritativo = "198.51.100.20"
			fmt.Println("--- o IP mudou ---")
		}
		ip, origem := d.resolver(t)
		if visto < 0 && ip == "198.51.100.20" {
			visto = t
		}
		fmt.Printf("t=%3ds  %s <- %s\n", t, ip, origem)
	}
	fmt.Printf("IP novo em t=%ds\n", visto)
	fmt.Printf("Pior caso: %d s\n", ttlDoRegistro)
}
```

```output
t=  0s  203.0.113.10 <- perguntou ao autoritativo
t= 20s  203.0.113.10 <- cache do app, faltam 40 s
t= 40s  203.0.113.10 <- cache do app, faltam 20 s
--- o IP mudou ---
t=100s  203.0.113.10 <- cache do recursivo, faltam 200 s
t=295s  203.0.113.10 <- cache do recursivo, faltam 5 s
t=310s  198.51.100.20 <- perguntou ao autoritativo
t=330s  198.51.100.20 <- cache do app, faltam 40 s
IP novo em t=310s
Pior caso: 300 s
```

```notes
33 = "Guarda só o TTL que resta."
```

## armadilha.go

{{quiz:c2-trap-4}}

## incidente-failover-banco.log

{{quiz:c2-incident-4}}

# Cache de DNS em TypeScript {track=js-ts}

- O `dns.lookup` do Node não guarda cache: cada chamada pergunta ao sistema.
- Conexão no pool não consulta o nome de novo.
- Se fizer cache, ponha um teto e deixe a entrada velha morrer.

## ideia.md

```md
# Quem guarda o IP velho num serviço Node
- `http`, `net` e `fetch` usam o `dns.lookup`, que sempre pergunta ao sistema: sem **cache de DNS**, sem **TTL** visível.
- O sistema operacional e o recursivo podem guardar, e respeitam o TTL.
- `dns.resolve4` fala direto com o servidor DNS e, com `{ ttl: true }`, mostra o TTL.
- O `Agent` guarda conexões, não nomes: o DNS só é consultado quando ele abre uma.
```

```notes
2 = "O **TTL** (Time To Live, Tempo de Vida) diz por quanto tempo a resposta pode ficar guardada."
5 = "O `http.globalAgent` fecha conexões paradas há 5 s."
```

```panel
kind = "list"
title = "Onde ajustar"
items = [
  "`Agent`: `keepAlive`, `maxFreeSockets`, `destroy()`.",
  "`lookup`: opção de `http.request` e `net.connect`, onde entra o seu cache.",
  "`dns.Resolver`: `setServers` escolhe o servidor DNS.",
]
```

## cache_de_dns.ts

```typescript
const ttlDoRegistro = 300; // definido pelo dono
const ttlMaximo = 60; // nosso teto, o registro pode dizer mais

type Entrada = { ip: string; venceEm: number };

let autoritativo = "203.0.113.10";
let recursivo: Entrada = { ip: "", venceEm: 0 };
let app: Entrada = { ip: "", venceEm: 0 };

function resolver(t: number): [string, string] {
  if (t < app.venceEm) {
    const falta = app.venceEm - t;
    return [app.ip, `cache do app, faltam ${falta} s`];
  }
  let origem = "perguntou ao autoritativo";
  if (t < recursivo.venceEm) {
    const falta = recursivo.venceEm - t;
    origem = `cache do recursivo, faltam ${falta} s`;
  } else {
    const venceEm = t + ttlDoRegistro;
    recursivo = { ip: autoritativo, venceEm };
  }
  // guarda o que resta do TTL, até o teto
  const resta = Math.min(recursivo.venceEm - t, ttlMaximo);
  app = { ip: recursivo.ip, venceEm: t + resta };
  return [app.ip, origem];
}

let visto: number | undefined;
for (const t of [0, 20, 40, 100, 295, 310, 330]) {
  if (t === 100) {
    autoritativo = "198.51.100.20";
    console.log("--- o IP mudou ---");
  }
  const [ip, origem] = resolver(t);
  if (ip === "198.51.100.20") visto ??= t;
  const hora = String(t).padStart(3);
  console.log(`t=${hora}s  ${ip} <- ${origem}`);
}
console.log(`IP novo em t=${visto}s`);
console.log(`Pior caso: ${ttlDoRegistro} s`);
```

```output
t=  0s  203.0.113.10 <- perguntou ao autoritativo
t= 20s  203.0.113.10 <- cache do app, faltam 40 s
t= 40s  203.0.113.10 <- cache do app, faltam 20 s
--- o IP mudou ---
t=100s  203.0.113.10 <- cache do recursivo, faltam 200 s
t=295s  203.0.113.10 <- cache do recursivo, faltam 5 s
t=310s  198.51.100.20 <- perguntou ao autoritativo
t=330s  198.51.100.20 <- cache do app, faltam 40 s
IP novo em t=310s
Pior caso: 300 s
```

```notes
24 = "Guarda só o TTL que resta."
```

## armadilha.ts

{{quiz:c2-trap-5}}

## incidente-failover-banco.log

{{quiz:c2-incident-5}}

# Cache de DNS em Kotlin {track=kotlin}

- Kotlin usa o cache da JVM: 30 s para acertos, 10 s para falhas.
- Configure o prazo antes da 1ª consulta.
- Conexão já aberta não consulta o nome de novo.

## ideia.md

```md
# Quem guarda o IP velho num serviço Kotlin
- Kotlin resolve nomes com `InetAddress`, que tem **cache** próprio.
- Esse cache ignora o **TTL** (Time To Live, tempo de vida) do registro: 30 s para acertos, 10 s para falhas, e `-1` é para sempre.
- Para mudar o prazo, defina `networkaddress.cache.ttl` antes da 1ª consulta.
- Quando o nome não está no cache, `getByName` bloqueia a thread, mesmo em `Dispatchers.Default`.
- `Socket.connect` usa um `InetSocketAddress` (host e porta) para conectar.
```

```notes
4 = "O security manager, que virava -1, foi desativado de vez no Java 24."
```

## cache_de_dns.kt

```kotlin
import java.io.File
import java.net.InetAddress
import java.security.Security

const val NOME = "api.example.com"

fun main() {
    // um "DNS" só nosso: a JVM lê os nomes deste arquivo
    val zona = File.createTempFile("zona", ".txt")
    zona.deleteOnExit()
    zona.writeText("203.0.113.10 $NOME\n")
    System.setProperty("jdk.net.hosts.file", zona.path)
    // antes da 1ª consulta; o padrão é 30 s
    Security.setProperty("networkaddress.cache.ttl", "2")

    fun mostrar(momento: String) {
        val ip = InetAddress.getByName(NOME).hostAddress
        println("$momento: $ip")
    }

    mostrar("1ª consulta")
    zona.writeText("198.51.100.20 $NOME\n")
    println("--- IP trocado ---")
    mostrar("logo depois")
    Thread.sleep(3000)
    mostrar("3 s depois")
}
```

```output
1ª consulta: 203.0.113.10
--- IP trocado ---
logo depois: 203.0.113.10
3 s depois: 198.51.100.20
```

```notes
12 = "Propriedade de teste da JDK, fora de produção."
14 = "Lida no 1º uso do cache. Mudar depois não tem efeito."
```

```panel
kind = "list"
title = "Como configurar o prazo"
items = [
  "No contêiner: `JAVA_TOOL_OPTIONS=\"-Dsun.net.inetaddr.ttl=10\"`.",
]
```

## armadilha.kt

{{quiz:c2-trap-6}}

## incidente-failover-banco.log

{{quiz:c2-incident-6}}

# Cache de DNS em PHP {track=php}

- No PHP-FPM, o handle do curl e o cache de DNS dele morrem com a requisição.
- Num worker que reusa o handle, o cache dura 120 s, sem olhar o TTL.
- Conexão aberta não consulta o nome.

## ideia.md

```md
# Quem guarda o IP velho num serviço PHP
- O PHP não tem cache de DNS próprio: resolve o sistema, ou o libcurl.
- `curl_init('https://api.example.com')` dá um handle, com o cache dele.
- O prazo no PHP é 120 s (no curl puro, 60), e não o **TTL** (Time To Live, tempo de vida).
- `curl_share_init_persistent` (PHP 8.5) cria um compartilhamento que passa da requisição.
- `CURLOPT_MAXAGE_CONN` limita o tempo parada; `CURLOPT_MAXLIFETIME_CONN`, a idade da conexão.
```

```notes
2 = "`dns_get_record` devolve o TTL."
4 = "`CURLOPT_DNS_CACHE_TIMEOUT` muda o prazo; `-1` é para sempre."
```

## cache_de_dns.php

```php
<?php

declare(strict_types=1);

const TTL_DO_REGISTRO = 300; // definido pelo dono
const TTL_DO_CURL = 120;     // padrão no PHP, ignora o registro

final class Dns
{
    public string $autoritativo = "203.0.113.10";
    /** @var array{string, int} */
    private array $recursivo = ["", 0];
    /** @var array{string, int} */
    private array $curl = ["", 0];

    public function resolver(int $t): string
    {
        [$ip, $venceEm] = $this->curl;
        if ($t < $venceEm) {
            return "$ip <- cache do curl, faltam " . $venceEm - $t . " s";
        }
        $origem = "perguntou ao autoritativo";
        [$ip, $venceEm] = $this->recursivo;
        if ($t < $venceEm) {
            $origem = "cache do recursivo, faltam " . $venceEm - $t . " s";
        } else {
            $this->recursivo = [$this->autoritativo, $t + TTL_DO_REGISTRO];
        }
        $this->curl = [$this->recursivo[0], $t + TTL_DO_CURL];
        return "{$this->curl[0]} <- $origem";
    }
}

$dns = new Dns();
$visto = null;
foreach ([0, 20, 130, 200, 260, 310, 380] as $t) {
    if ($t === 200) {
        $dns->autoritativo = "198.51.100.20";
        echo "--- o IP mudou ---\n";
    }
    $resposta = $dns->resolver($t);
    if (str_starts_with($resposta, "198.51.100.20")) {
        $visto ??= $t;
    }
    printf("t=%3ds  %s\n", $t, $resposta);
}
echo "IP novo em t={$visto}s\n";
echo "Pior caso: ", TTL_DO_REGISTRO + TTL_DO_CURL, " s\n";
```

```output
t=  0s  203.0.113.10 <- perguntou ao autoritativo
t= 20s  203.0.113.10 <- cache do curl, faltam 100 s
t=130s  203.0.113.10 <- cache do recursivo, faltam 170 s
--- o IP mudou ---
t=200s  203.0.113.10 <- cache do curl, faltam 50 s
t=260s  203.0.113.10 <- cache do recursivo, faltam 40 s
t=310s  203.0.113.10 <- cache do curl, faltam 70 s
t=380s  198.51.100.20 <- perguntou ao autoritativo
IP novo em t=380s
Pior caso: 420 s
```

```notes
6 = "O curl do PHP usa 120 s."
27 = "O recursivo respeita o TTL do dono."
```


## armadilha.php

{{quiz:c2-trap-7}}

## incidente-failover-banco.log

{{quiz:c2-incident-7}}

# Registros e a migração sem susto

- Registrador e TLD dizem quem responde pelo domínio. Da zona para baixo, é tudo seu.
- CNAME não convive com outro registro, e o apex tem SOA e NS: no apex, ALIAS ou CNAME flattening.
- Migração sem susto: baixar o TTL dias antes, trocar, manter o servidor antigo até zerar, subir o TTL.

## ideia.md

```md
# Ler o domínio da direita para a esquerda
- Em `lojaexemplo.com.br`, **br** é o TLD e **lojaexemplo** é o nome que você alugou.
- O **registrador** diz ao TLD quais NS respondem por ele. Daí para baixo (api., www.) é a sua **zona**.
- **CNAME** (Canonical Name, Nome Canônico) aponta um nome para outro e custa uma resolução a mais.
- Nome com CNAME não pode ter outro registro. O apex tem **SOA** (Start of Authority, Início de Autoridade) e NS: sem CNAME no apex.
```

```notes
4 = "O ALIAS do Route 53 e o flattening da Cloudflare resolvem o destino no provedor e devolvem um A."
```

```panel
kind = "table"
title = "Registros da zona"
header = ["Tipo", "Para que serve", "Exemplo"]
rows = [
  ["A / AAAA", "nome para IPv4 / IPv6", "`api 300 IN A 203.0.113.10`"],
  ["CNAME", "apelido para outro nome", "`www 300 IN CNAME lojaexemplo.netlify.app.`"],
  ["MX", "e-mail do domínio (Mail Exchange, Troca de Correio)", "`@ 3600 IN MX 10 mx.provedor.com.`"],
  ["TXT", "texto livre: verificação, SPF, DKIM", "`@ 3600 IN TXT \"v=spf1 ...\"`"],
  ["NS", "quem responde pela zona", "`@ 3600 IN NS ns1.provedor-dns.net.`"],
]
```

## incidente-migracao.log

{{quiz:c3-incident-1}}

# Onde o serviço mora

- Hospedar é decidir quem cuida de cada camada: sistema, Java, rede, TLS, deploy e escala.
- VPS é barata mas a operação é sua. PaaS entrega o resto pronto, com custo e limites. IaaS e Kubernetes compensam com muitos serviços e time de plataforma.
- Num PaaS o Spring escuta a porta de PORT: server.port=${PORT:8080}.

## ideia.md

```md
# Quem cuida de quê
- Hospedar é decidir quem cuida de sistema, Java, rede, **TLS** (Transport Layer Security, Segurança da Camada de Transporte), deploy e escala.
- **VPS** (Virtual Private Server, Servidor Privado Virtual): você cuida de tudo acima da máquina.
- **PaaS** (Platform as a Service, Plataforma como Serviço): você entrega o jar ou a imagem.
- **IaaS** (Infrastructure as a Service, Infraestrutura como Serviço): você monta as peças.
- Escolha por critério: time, número de serviços, custo de operar, controle.
```

```panel
kind = "table"
title = "Quem cuida de quê"
header = ["Modelo", "Você cuida de", "Cuidado com"]
rows = [
  ["VPS", "sistema, Java, proxy, TLS, backup", "patch e disco são seus; escalar é manual"],
  ["PaaS", "código e configuração", "custo cresce com a escala; limites de rede e tempo"],
  ["IaaS + gerenciados", "arquitetura, rede, automação", "muitas peças; custo difícil de prever"],
  ["Kubernetes gerenciado", "manifests, imagens, operação", "curva de aprendizado"],
  ["Serverless", "só a função", "cold start da JVM e limite de duração"],
]
```

```panel
kind = "list"
track = "php"
title = "PHP num PaaS"
items = [
  "O PHP-FPM fala FastCGI, não HTTP: um servidor web (Nginx, Caddy, FrankenPHP) recebe os pedidos na frente.",
  "É esse servidor que a plataforma enxerga: a configuração dele decide onde escutar.",
]
```

## incidente-deploy-paas.log

{{quiz:c4-incident-1}}

# Mais fundo: DNS como roteador e no Kubernetes

- Failover por DNS soma detecção, TTL, cache da JVM e pools.
- DNS é balanceador ruim: pesos dividem resolvedores, não requisições.
- No Kubernetes, ndots:5 multiplica consultas, e headless service entrega um registro por pod.

## incidente-failover-regiao.log

{{quiz:c5-incident-1}}

## roteamento.md

```md
# Quem decide para onde vai o tráfego
- **Pesos** 50/50 dividem resolvedores, não requisições. O DNS não sabe a carga.
- **Geo e latência** decidem na resposta, pelo lugar do resolvedor.
- **Anycast** decide na rede: o mesmo IP é anunciado por **BGP** (Border Gateway Protocol, Protocolo de Roteamento de Borda) em vários lugares, sem esperar TTL. **CDNs** (Content Delivery Network, Rede de Distribuição de Conteúdo) usam.
- O registro **HTTPS** (**SVCB**, Service Binding, Vínculo de Serviço) traz o **ALPN** (Application-Layer Protocol Negotiation, Negociação de Protocolo da Camada de Aplicação): o cliente tenta HTTP/3 já na 1ª conexão.
```

```notes
4 = "O Global Accelerator do dig do cap. 1 é anycast na frente de endpoints regionais."
5 = "O modo alias (prioridade 0) funciona no apex, onde o CNAME do cap. 3 não pode."
```

```panel
kind = "table"
title = "Onde a decisão é tomada"
header = ["Mecanismo", "Decide"]
rows = [
  ["Geo / latência", "no autoritativo, pelo resolvedor"],
  ["Anycast", "no roteamento: mesmo IP em vários lugares"],
]
```

```panel
kind = "list"
track = "php"
title = "No PHP"
items = [
  "Não há cache da JVM: num worker que reusa o handle, conte o cache do curl (120 s por padrão).",
  "Conexão aberta segue no IP antigo até fechar.",
]
```

## incidente-ndots.log

{{quiz:c5-incident-2}}
