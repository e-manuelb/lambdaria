+++
title = "Chat em tempo real"
npc = "Zelador Adamastor Interfone"
hello = [
  "Este prédio tem dez milhões de interfones ligados ao mesmo tempo.",
  "Quem numera os recados sou eu, da zeladoria. Relógio de morador não manda aqui.",
]
after = "Recado com número não se perde nem fura a fila."

[techniques.server-sequence]
name = "Sequência do dono da conversa"
desc = "Um escritor único por conversa numera as mensagens; o relógio do celular serve só para exibir."

[techniques.cursor-per-device]
name = "Cursor por aparelho"
desc = "Entregue e lido são \"até a seq X\" por aparelho; o lido de um aparelho vai como evento aos outros."

[techniques.gateway-presence-lease]
name = "Presença pelo gateway"
desc = "O gateway marca online e offline pela conexão e renova um lease só dele, em vez de um heartbeat por usuário."
+++

# O limite é a conexão aberta

- Chat é limitado por conexão, não por mensagem: 46 mil mensagens/s cabem em poucos nós, 10 milhões de conexões viram ~100 gateways com estado.
- WebSocket, porque envio e recebimento vão na mesma conexão.
- Presença barata: um lease por gateway, não um heartbeat por usuário.

## ideia.md

```md
# Chat: o número que manda é o de conexões
- 50 milhões de usuários por dia, 40 mensagens cada: ~23 mil/s, 46 mil no pico.
- 20% online ao mesmo tempo são 10 milhões de conexões. Com 100 mil por gateway, uns 100 servidores **com estado**.
- Gravar 46 mil mensagens/s cabe em poucos nós. Segurar 10 milhões de conexões, não.
- Por isso **WebSocket**: um upgrade do **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto), com envio e recebimento na mesma conexão.
- O **SSE** (Server-Sent Events, Eventos Enviados pelo Servidor) só recebe, e o envio iria por POST separado.
```

```notes
2 = "Um ano de mensagens, a 200 bytes e com 3 réplicas, passa de 400 TB: particione o armazenamento desde o início."
5 = "O **RFC** (Request for Comments, Pedido de Comentários) 6455 define esse upgrade."
```

```panel
kind = "table"
title = "Como o servidor fala primeiro"
header = ["Técnica", "Para chat"]
rows = [
  ["Polling", "atraso de até N s e muito pedido vazio"],
  ["Long polling", "funciona, mas reabre uma requisição a cada mensagem"],
  ["SSE", "bom para receber; o envio vai por POST"],
  ["WebSocket", "o padrão: tudo na mesma conexão"],
]
```

## Capacidade.java

```java
public class Capacidade {
    public static void main(String[] args) {
        long ativos = 50_000_000L;
        long porUsuario = 40; // mensagens por dia
        long media = ativos * porUsuario / 86_400;
        long pico = media * 2;
        long online = ativos / 5; // 20% online
        long gateways = online / 100_000;
        System.out.println("msgs/s: media " + media
            + ", pico " + pico);
        System.out.println(online + " conexoes, "
            + gateways + " gateways");
        // heartbeat por usuario: online / intervalo
        System.out.println("heartbeat 30 s: "
            + online / 30 + " escritas/s");
        System.out.println("heartbeat 5 s: "
            + online / 5 + " escritas/s");
        // lease: uma escrita por gateway e intervalo
        System.out.println("lease por gateway: "
            + gateways / 30 + " escritas/s");
    }
}
```

```output
msgs/s: media 23148, pico 46296
10000000 conexoes, 100 gateways
heartbeat 30 s: 333333 escritas/s
heartbeat 5 s: 2000000 escritas/s
lease por gateway: 3 escritas/s
```

```notes
18 = "O gateway já sabe que a conexão vive pelo ping/pong do WebSocket: não precisa de escrita por usuário."
19 = "Se o gateway morre, o lease expira e todos os usuários dele ficam offline de uma vez."
```

```python name=capacidade.py
ativos = 50_000_000
por_usuario = 40  # mensagens por dia
media = ativos * por_usuario // 86_400
pico = media * 2
online = ativos // 5  # 20% online
gateways = online // 100_000
print(f"msgs/s: média {media}, pico {pico}")
print(f"{online} conexões, {gateways} gateways")
# heartbeat por usuário: online / intervalo
print(f"heartbeat 30 s: {online // 30} escritas/s")
print(f"heartbeat 5 s: {online // 5} escritas/s")
# lease: uma escrita por gateway e intervalo
print(f"lease por gateway: {gateways // 30} escritas/s")
```

```output
msgs/s: média 23148, pico 46296
10000000 conexões, 100 gateways
heartbeat 30 s: 333333 escritas/s
heartbeat 5 s: 2000000 escritas/s
lease por gateway: 3 escritas/s
```

```notes
10 = "O gateway já sabe que a conexão vive pelo ping/pong do WebSocket: não precisa de escrita por usuário."
13 = "Se o gateway morre, o lease expira e todos os usuários dele ficam offline de uma vez."
```

```typescript name=capacidade.ts
const ativos = 50_000_000;
const porUsuario = 40; // mensagens por dia
const media = Math.floor((ativos * porUsuario) / 86_400);
const pico = media * 2;
const online = ativos / 5; // 20% online
const gateways = online / 100_000;
console.log(`msgs/s: média ${media}, pico ${pico}`);
console.log(
  `${online} conexões, ${gateways} gateways`,
);

// heartbeat por usuário: online / intervalo
const porSegundo = (segundos: number, emissores: number): number =>
  Math.floor(emissores / segundos);
for (const s of [30, 5]) {
  console.log(
    `heartbeat ${s} s: ${porSegundo(s, online)} escritas/s`,
  );
}
// lease: uma escrita por gateway e intervalo
console.log(
  `lease por gateway: ${porSegundo(30, gateways)} escritas/s`,
);
```

```output
msgs/s: média 23148, pico 46296
10000000 conexões, 100 gateways
heartbeat 30 s: 333333 escritas/s
heartbeat 5 s: 2000000 escritas/s
lease por gateway: 3 escritas/s
```

```notes
15 = "O gateway já sabe que a conexão vive pelo ping/pong do WebSocket: não precisa de escrita por usuário."
22 = "Se o gateway morre, o lease expira e todos os usuários dele ficam offline de uma vez."
```

```kotlin name=capacidade.kt
fun main() {
    val ativos = 50_000_000L
    val porUsuario = 40 // mensagens por dia
    val media = ativos * porUsuario / 86_400
    val pico = media * 2
    val online = ativos / 5 // 20% online
    val gateways = online / 100_000
    println("msgs/s: média $media, pico $pico")
    println("$online conexões, $gateways gateways")
    // heartbeat por usuário: online / intervalo
    println("heartbeat 30 s: ${online / 30} escritas/s")
    println("heartbeat 5 s: ${online / 5} escritas/s")
    // lease: uma escrita por gateway e intervalo
    println("lease por gateway: ${gateways / 30} escritas/s")
}
```

```output
msgs/s: média 23148, pico 46296
10000000 conexões, 100 gateways
heartbeat 30 s: 333333 escritas/s
heartbeat 5 s: 2000000 escritas/s
lease por gateway: 3 escritas/s
```

```notes
11 = "O gateway já sabe que a conexão vive pelo ping/pong do WebSocket: não precisa de escrita por usuário."
14 = "Se o gateway morre, o lease expira e todos os usuários dele ficam offline de uma vez."
```

```go name=capacidade.go
package main

import "fmt"

func main() {
	ativos := 50_000_000
	porUsuario := 40 // mensagens por dia
	media := ativos * porUsuario / 86_400
	pico := media * 2
	online := ativos / 5 // 20% online
	gateways := online / 100_000
	fmt.Printf("msgs/s: media %d, pico %d\n", media, pico)
	fmt.Printf("%d conexoes, %d gateways\n",
		online, gateways)
	// heartbeat por usuário: online / intervalo
	fmt.Printf("heartbeat 30 s: %d escritas/s\n",
		online/30)
	fmt.Printf("heartbeat 5 s: %d escritas/s\n",
		online/5)
	// lease: uma escrita por gateway e intervalo
	fmt.Printf("lease por gateway: %d escritas/s\n",
		gateways/30)
}
```

```output
msgs/s: media 23148, pico 46296
10000000 conexoes, 100 gateways
heartbeat 30 s: 333333 escritas/s
heartbeat 5 s: 2000000 escritas/s
lease por gateway: 3 escritas/s
```

```notes
19 = "O gateway já sabe que a conexão vive pelo ping/pong do WebSocket: não precisa de escrita por usuário."
22 = "Se o gateway morre, o lease expira e todos os usuários dele ficam offline de uma vez."
```

```ruby name=capacidade.rb
ativos = 50_000_000
por_usuario = 40 # mensagens por dia
media = ativos * por_usuario / 86_400
pico = media * 2
online = ativos / 5 # 20% online
gateways = online / 100_000
puts "msgs/s: média #{media}, pico #{pico}"
puts "#{online} conexões, #{gateways} gateways"
# heartbeat por usuário: online / intervalo
[30, 5].each do |segundos|
  puts "heartbeat #{segundos} s: #{online / segundos} escritas/s"
end
# lease: uma escrita por gateway e intervalo
puts "lease por gateway: #{gateways / 30} escritas/s"
```

```output
msgs/s: média 23148, pico 46296
10000000 conexões, 100 gateways
heartbeat 30 s: 333333 escritas/s
heartbeat 5 s: 2000000 escritas/s
lease por gateway: 3 escritas/s
```

```notes
10 = "O gateway já sabe que a conexão vive pelo ping/pong do WebSocket: não precisa de escrita por usuário."
14 = "Se o gateway morre, o lease expira e todos os usuários dele ficam offline de uma vez."
```

```csharp name=capacidade.cs
const long Ativos = 50_000_000;
const long PorUsuario = 40; // mensagens por dia

var media = Ativos * PorUsuario / 86_400;
var pico = media * 2;
var online = Ativos / 5; // 20% online
var gateways = online / 100_000;
Console.WriteLine($"msgs/s: média {media}, pico {pico}");
Console.WriteLine(
    $"{online} conexões, {gateways} gateways");

// heartbeat por usuário: online / intervalo
foreach (var segundos in (int[])[30, 5])
{
    Console.WriteLine(
        $"heartbeat {segundos} s: {online / segundos} escritas/s");
}

// lease: uma escrita por gateway e intervalo
Console.WriteLine(
    $"lease por gateway: {gateways / 30} escritas/s");
```

```output
msgs/s: média 23148, pico 46296
10000000 conexões, 100 gateways
heartbeat 30 s: 333333 escritas/s
heartbeat 5 s: 2000000 escritas/s
lease por gateway: 3 escritas/s
```

```notes
13 = "O gateway já sabe que a conexão vive pelo ping/pong do WebSocket: não precisa de escrita por usuário."
21 = "Se o gateway morre, o lease expira e todos os usuários dele ficam offline de uma vez."
```

```panel
kind = "bars"
title = "Escritas de presença por segundo"
caption = "Presença é best effort: não vale consistência forte."
unit = "escritas/s"
items = [
  { label = "heartbeat 5 s", value = 2000000.0, color = "erro", text = "2 milhões" },
  { label = "heartbeat 30 s", value = 333333.0, color = "num", text = "333 mil" },
  { label = "lease por gateway", value = 3.0, color = "ok", text = "3" },
]
```

# Em qual gateway está o aparelho

- O gateway só segura conexões; o serviço de chat grava, numera e publica para o gateway do destinatário, achado no registro de sessões.
- Sem conexão aberta, vai push. No Spring, vários pods pedem broker externo ou pub/sub por gateway.
- Gateway caiu: os clientes reconectam com backoff e jitter, sincronizam desde a última seq e as entradas do registro expiram pelo TTL (Time To Live, Tempo de Vida).

## ideia.md

```md
# O gateway só segura conexões
- O serviço de chat grava, numera e publica para o gateway onde o destinatário está, achado num registro de sessões (aparelho → gateway) no Redis.
- É a divisão do Slack: Gateway Servers com as conexões, Channel Servers com o estado das conversas, num sistema em Java.
- Sem conexão aberta, a mensagem espera no servidor e o destinatário recebe um push.
- A mensagem é gravada uma vez e entregue N vezes.
- Gateway caiu: as conexões morrem com ele. Os clientes reconectam em outros, com backoff e jitter, e pedem o que perderam desde o último número visto.
```

```notes
3 = "O balanceador precisa ser de camada 7, com upgrade de WebSocket e timeout ocioso acima do heartbeat (como no Arquipélago)."
```

```panel
kind = "flow"
title = "A mensagem de A até B"
steps = [
  "Celular A",
  "Gateway 1",
  "Serviço de chat",
  "pub/sub",
  "Gateway 7",
  "push",
]
```

## incidente-broker.log

{{quiz:c2-incident-1}}

# A ordem vem do servidor

- A ordem é por conversa: um dono único numera 1, 2, 3 ao gravar. O relógio do celular só exibe.
- O id gerado no aparelho torna o reenvio idempotente: devolve a mesma seq.
- Quem recebe mostra pela seq, segura o que chega depois de um buraco e, se ele não fecha, pede tudo depois da última seq vista.

## ideia.md

```md
# A ordem vem do servidor
- Cada conversa tem um dono que numera as mensagens. Como cartas numeradas: chegou a 14 sem a 13, espera e pede.
- O id gerado no aparelho torna o envio idempotente: o reenvio devolve a mesma seq.
- No destinatário, o adiantado espera num buffer e o buraco que não fecha vira "depois da seq X".
- Na troca de dono, o novo lê a última seq gravada, e uma época barra o dono antigo.
```

```notes
2 = "O banco não numera: o Cassandra não tem sequência monotônica. Alternativa simples: INCR no Redis por conversa, aceitando buracos."
5 = "É o fencing do Arquipélago: gravação com época velha é recusada."
```

## armadilha.java

{{quiz:c3-trap-1}}

## OrdemMensagens.java

```java
import java.util.*;

public class OrdemMensagens {
    record Msg(long seq, String id, String txt) {}

    static class Conversa {
        final List<Msg> log = new ArrayList<>();
        final Map<String, Msg> porId = new HashMap<>();

        Msg receber(String id, String txt) {
            return porId.computeIfAbsent(id, k -> {
                var m = new Msg(log.size() + 1, id, txt);
                log.add(m);
                return m;
            });
        }

        List<Msg> desde(long seq) {
            return log.stream()
                .filter(m -> m.seq() > seq).toList();
        }
    }

    static class Tela {
        final List<String> mostra = new ArrayList<>();
        final TreeMap<Long, Msg> espera = new TreeMap<>();
        long ultima = 0;

        void chegou(Msg m) {
            if (m.seq() <= ultima) return;
            espera.put(m.seq(), m);
            while (espera.containsKey(ultima + 1)) {
                var p = espera.remove(ultima + 1);
                mostra.add(p.seq() + ":" + p.txt());
                ultima = p.seq();
            }
        }
    }

    public static void main(String[] args) {
        var c = new Conversa();
        var b = new Tela();
        var m1 = c.receber("a-1", "oi");
        var re = c.receber("a-1", "oi"); // reenvio
        System.out.println("reenvio: seq " + re.seq()
            + ", log " + c.log.size());
        b.chegou(m1);
        var m2 = c.receber("a-2", "tudo bem?");
        var m3 = c.receber("a-3", "almoco?");
        b.chegou(m3); // adiantada
        System.out.println("buraco: " + b.mostra
            + " espera " + b.espera.keySet());
        b.chegou(m2);
        b.chegou(m3); // duplicada
        System.out.println(b.mostra);
        c.receber("a-4", "12h30"); // B estava offline
        for (var m : c.desde(b.ultima)) b.chegou(m);
        System.out.println("sync: " + b.mostra);
    }
}
```

```output
reenvio: seq 1, log 1
buraco: [1:oi] espera [3]
[1:oi, 2:tudo bem?, 3:almoco?]
sync: [1:oi, 2:tudo bem?, 3:almoco?, 4:12h30]
```

```notes
11 = "Mesmo id de cliente, mesma seq: o reenvio não cria mensagem."
18 = "É o mesmo pedido de quem volta do túnel: tudo depois da última seq vista."
32 = "Mostra só o que fecha o buraco; o resto fica esperando."
```

```python name=ordem_mensagens.py
from dataclasses import dataclass, field


@dataclass(frozen=True)
class Msg:
    seq: int
    id: str
    txt: str


@dataclass
class Conversa:
    log: list[Msg] = field(default_factory=list)
    por_id: dict[str, Msg] = field(default_factory=dict)

    def receber(self, id: str, txt: str) -> Msg:
        if id not in self.por_id:
            m = Msg(len(self.log) + 1, id, txt)
            self.log.append(m)
            self.por_id[id] = m
        return self.por_id[id]

    def desde(self, seq: int) -> list[Msg]:
        return [m for m in self.log if m.seq > seq]


@dataclass
class Tela:
    mostra: list[str] = field(default_factory=list)
    espera: dict[int, Msg] = field(default_factory=dict)
    ultima: int = 0

    def chegou(self, m: Msg) -> None:
        if m.seq <= self.ultima:
            return
        self.espera[m.seq] = m
        while self.ultima + 1 in self.espera:
            p = self.espera.pop(self.ultima + 1)
            self.mostra.append(f"{p.seq}:{p.txt}")
            self.ultima = p.seq


c, b = Conversa(), Tela()
m1 = c.receber("a-1", "oi")
re = c.receber("a-1", "oi")  # reenvio
print(f"reenvio: seq {re.seq}, log {len(c.log)}")
b.chegou(m1)
m2 = c.receber("a-2", "tudo bem?")
m3 = c.receber("a-3", "almoço?")
b.chegou(m3)  # adiantada
print(f"buraco: {b.mostra} espera {list(b.espera)}")
b.chegou(m2)
b.chegou(m3)  # duplicada
print(b.mostra)
c.receber("a-4", "12h30")  # B estava offline
for m in c.desde(b.ultima):
    b.chegou(m)
print(f"sync: {b.mostra}")
```

```output
reenvio: seq 1, log 1
buraco: ['1:oi'] espera [3]
['1:oi', '2:tudo bem?', '3:almoço?']
sync: ['1:oi', '2:tudo bem?', '3:almoço?', '4:12h30']
```

```notes
17 = "Mesmo id de cliente, mesma seq: o reenvio não cria mensagem."
23 = "É o mesmo pedido de quem volta do túnel: tudo depois da última seq vista."
37 = "Mostra só o que fecha o buraco; o resto fica esperando."
```

```typescript name=ordem-mensagens.ts
type Msg = { seq: number; id: string; txt: string };

class Conversa {
  readonly log: Msg[] = [];
  readonly porId = new Map<string, Msg>();

  receber(id: string, txt: string): Msg {
    return this.porId.getOrInsertComputed(id, () => {
      const m = { seq: this.log.length + 1, id, txt };
      this.log.push(m);
      return m;
    });
  }

  desde(seq: number): Msg[] {
    return this.log.filter((m) => m.seq > seq);
  }
}

class Tela {
  readonly mostra: string[] = [];
  readonly espera = new Map<number, Msg>();
  ultima = 0;

  chegou(m: Msg): void {
    if (m.seq <= this.ultima) return;
    this.espera.set(m.seq, m);
    let p: Msg | undefined;
    while ((p = this.espera.get(this.ultima + 1))) {
      this.espera.delete(p.seq);
      this.mostra.push(`${p.seq}:${p.txt}`);
      this.ultima = p.seq;
    }
  }
}

const c = new Conversa();
const b = new Tela();
const m1 = c.receber("a-1", "oi");
const re = c.receber("a-1", "oi"); // reenvio
console.log(`reenvio: seq ${re.seq}, log ${c.log.length}`);
b.chegou(m1);
const m2 = c.receber("a-2", "tudo bem?");
const m3 = c.receber("a-3", "almoço?");
b.chegou(m3); // adiantada
const presas = [...b.espera.keys()].join(", ");
console.log(
  `buraco: ${b.mostra.join(", ")}; espera ${presas}`,
);
b.chegou(m2);
b.chegou(m3); // duplicada
console.log(b.mostra.join(" | "));
c.receber("a-4", "12h30"); // B estava offline
for (const m of c.desde(b.ultima)) b.chegou(m);
console.log(`sync: ${b.mostra.join(" | ")}`);
```

```output
reenvio: seq 1, log 1
buraco: 1:oi; espera 3
1:oi | 2:tudo bem? | 3:almoço?
sync: 1:oi | 2:tudo bem? | 3:almoço? | 4:12h30
```

```notes
8 = "Mesmo id de cliente, mesma seq: o reenvio não cria mensagem."
16 = "É o mesmo pedido de quem volta do túnel: tudo depois da última seq vista."
29 = "Mostra só o que fecha o buraco; o resto fica esperando."
```

```kotlin name=ordemMensagens.kt
data class Msg(val seq: Long, val id: String, val txt: String)

class Conversa {
    val log = mutableListOf<Msg>()
    private val porId = mutableMapOf<String, Msg>()

    fun receber(id: String, txt: String): Msg =
        porId.getOrPut(id) {
            Msg(log.size + 1L, id, txt).also { log += it }
        }

    fun desde(seq: Long) = log.filter { it.seq > seq }
}

class Tela {
    val mostra = mutableListOf<String>()
    val espera = sortedMapOf<Long, Msg>()
    var ultima = 0L

    fun chegou(m: Msg) {
        if (m.seq <= ultima) return
        espera[m.seq] = m
        while (true) {
            val p = espera.remove(ultima + 1) ?: break
            mostra += "${p.seq}:${p.txt}"
            ultima = p.seq
        }
    }
}

fun main() {
    val c = Conversa()
    val b = Tela()
    val m1 = c.receber("a-1", "oi")
    val re = c.receber("a-1", "oi") // reenvio
    println("reenvio: seq ${re.seq}, log ${c.log.size}")
    b.chegou(m1)
    val m2 = c.receber("a-2", "tudo bem?")
    val m3 = c.receber("a-3", "almoço?")
    b.chegou(m3) // adiantada
    println("buraco: ${b.mostra} espera ${b.espera.keys}")
    b.chegou(m2)
    b.chegou(m3) // duplicada
    println(b.mostra)
    c.receber("a-4", "12h30") // B estava offline
    c.desde(b.ultima).forEach(b::chegou)
    println("sync: ${b.mostra}")
}
```

```output
reenvio: seq 1, log 1
buraco: [1:oi] espera [3]
[1:oi, 2:tudo bem?, 3:almoço?]
sync: [1:oi, 2:tudo bem?, 3:almoço?, 4:12h30]
```

```notes
8 = "Mesmo id de cliente, mesma seq: o reenvio não cria mensagem."
12 = "É o mesmo pedido de quem volta do túnel: tudo depois da última seq vista."
24 = "Mostra só o que fecha o buraco; o resto fica esperando."
```

```go name=ordem_mensagens.go
package main

import (
	"fmt"
	"maps"
	"slices"
	"strings"
)

type msg struct {
	seq     int
	id, txt string
}

type conversa struct {
	log   []msg
	porID map[string]msg
}

func (c *conversa) receber(id, txt string) msg {
	if antiga, vista := c.porID[id]; vista {
		return antiga
	}
	m := msg{len(c.log) + 1, id, txt}
	c.log = append(c.log, m)
	c.porID[id] = m
	return m
}

func (c *conversa) desde(seq int) []msg {
	return c.log[seq:] // a seq n está no índice n-1
}

type tela struct {
	mostra []string
	espera map[int]msg
	ultima int
}

func (t *tela) chegou(m msg) {
	if m.seq <= t.ultima {
		return
	}
	t.espera[m.seq] = m
	for {
		p, ok := t.espera[t.ultima+1]
		if !ok {
			return
		}
		delete(t.espera, p.seq)
		t.mostra = append(t.mostra,
			fmt.Sprintf("%d:%s", p.seq, p.txt))
		t.ultima = p.seq
	}
}

func (t *tela) String() string {
	return "[" + strings.Join(t.mostra, ", ") + "]"
}

func main() {
	c := &conversa{porID: map[string]msg{}}
	b := &tela{espera: map[int]msg{}}
	m1 := c.receber("a-1", "oi")
	re := c.receber("a-1", "oi") // reenvio
	fmt.Printf("reenvio: seq %d, log %d\n",
		re.seq, len(c.log))
	b.chegou(m1)
	m2 := c.receber("a-2", "tudo bem?")
	m3 := c.receber("a-3", "almoco?")
	b.chegou(m3) // adiantada
	fmt.Println("buraco:", b, "espera",
		slices.Sorted(maps.Keys(b.espera)))
	b.chegou(m2)
	b.chegou(m3) // duplicada
	fmt.Println(b)
	c.receber("a-4", "12h30") // B estava offline
	for _, m := range c.desde(b.ultima) {
		b.chegou(m)
	}
	fmt.Println("sync:", b)
}
```

```output
reenvio: seq 1, log 1
buraco: [1:oi] espera [3]
[1:oi, 2:tudo bem?, 3:almoco?]
sync: [1:oi, 2:tudo bem?, 3:almoco?, 4:12h30]
```

```notes
21 = "Mesmo id de cliente, mesma seq: o reenvio não cria mensagem."
31 = "É o mesmo pedido de quem volta do túnel: tudo depois da última seq vista."
45 = "Mostra só o que fecha o buraco; o resto fica esperando."
```

```ruby name=ordem_mensagens.rb
Msg = Data.define(:seq, :id, :texto)

class Conversa
  attr_reader :log

  def initialize
    @log = []
    @por_id = {}
  end

  def receber(id, texto)
    @por_id[id] ||=
      (@log << Msg.new(@log.size + 1, id, texto)).last
  end

  # seq n está no índice n - 1
  def desde(seq) = @log.drop(seq)
end

class Tela
  attr_reader :mostra, :espera, :ultima

  def initialize
    @mostra = []
    @espera = {}
    @ultima = 0
  end

  def chegou(msg)
    return if msg.seq <= @ultima

    @espera[msg.seq] = msg
    while (p = @espera.delete(@ultima + 1))
      @mostra << "#{p.seq}:#{p.texto}"
      @ultima = p.seq
    end
  end
end

c = Conversa.new
b = Tela.new
m1 = c.receber("a-1", "oi")
re = c.receber("a-1", "oi") # reenvio
puts "reenvio: seq #{re.seq}, log #{c.log.size}"
b.chegou(m1)
m2 = c.receber("a-2", "tudo bem?")
m3 = c.receber("a-3", "almoço?")
b.chegou(m3) # adiantada
puts "buraco: #{b.mostra} espera #{b.espera.keys}"
b.chegou(m2)
b.chegou(m3) # duplicada
puts b.mostra.inspect
c.receber("a-4", "12h30") # B estava offline
c.desde(b.ultima).each { b.chegou(it) }
puts "sync: #{b.mostra}"
```

```output
reenvio: seq 1, log 1
buraco: ["1:oi"] espera [3]
["1:oi", "2:tudo bem?", "3:almoço?"]
sync: ["1:oi", "2:tudo bem?", "3:almoço?", "4:12h30"]
```

```notes
12 = "Mesmo id de cliente, mesma seq: o reenvio não cria mensagem."
17 = "É o mesmo pedido de quem volta do túnel: tudo depois da última seq vista."
33 = "Mostra só o que fecha o buraco; o resto fica esperando."
```

```csharp name=ordem_mensagens.cs
var conversa = new Conversa();
var tela = new Tela();
var m1 = conversa.Receber("a-1", "oi");
var repetida = conversa.Receber("a-1", "oi"); // reenvio
Console.WriteLine(
    $"reenvio: seq {repetida.Seq}, log {conversa.Total}");

tela.Chegou(m1);
var m2 = conversa.Receber("a-2", "tudo bem?");
var m3 = conversa.Receber("a-3", "almoço?");
tela.Chegou(m3); // adiantada
Console.WriteLine($"buraco: {tela} espera " +
    $"[{string.Join(", ", tela.Espera.Keys)}]");
tela.Chegou(m2);
tela.Chegou(m3); // duplicada
Console.WriteLine(tela);

conversa.Receber("a-4", "12h30"); // B estava offline
foreach (var m in conversa.Desde(tela.Ultima))
{
    tela.Chegou(m);
}
Console.WriteLine($"sync: {tela}");

record Msg(long Seq, string Id, string Texto);

class Conversa
{
    private readonly List<Msg> _log = [];
    private readonly Dictionary<string, Msg> _porId = [];

    public int Total => _log.Count;

    public Msg Receber(string id, string texto)
    {
        if (!_porId.TryGetValue(id, out var msg))
        {
            msg = new Msg(_log.Count + 1, id, texto);
            _porId.Add(id, msg);
            _log.Add(msg);
        }
        return msg;
    }

    public IEnumerable<Msg> Desde(long seq) =>
        _log.Where(m => m.Seq > seq);
}

class Tela
{
    private readonly List<string> _mostra = [];
    public SortedDictionary<long, Msg> Espera { get; } = [];
    public long Ultima { get; private set; }

    public void Chegou(Msg msg)
    {
        if (msg.Seq <= Ultima)
        {
            return;
        }
        Espera[msg.Seq] = msg;
        while (Espera.Remove(Ultima + 1, out var proxima))
        {
            _mostra.Add($"{proxima.Seq}:{proxima.Texto}");
            Ultima = proxima.Seq;
        }
    }

    public override string ToString() =>
        $"[{string.Join(", ", _mostra)}]";
}
```

```output
reenvio: seq 1, log 1
buraco: [1:oi] espera [3]
[1:oi, 2:tudo bem?, 3:almoço?]
sync: [1:oi, 2:tudo bem?, 3:almoço?, 4:12h30]
```

```notes
4 = "Mesmo id de cliente, mesma seq: o reenvio não cria mensagem."
19 = "É o mesmo pedido de quem volta do túnel: tudo depois da última seq vista."
62 = "Mostra só o que fecha o buraco; o resto fica esperando."
```

# Histórico e vistos por aparelho

- O histórico é wide-column: partição por conversa e bucket de tempo, ordenado pela seq. "Depois da seq X" vira leitura de faixa numa partição só.
- Os vistos são cursores "até a seq X" por aparelho: ✓✓ quando um aparelho confirmou.
- O cursor de leitura vai como evento aos outros aparelhos, e o notebook limpa o contador de não lidas.

## ideia.md

```md
# Histórico por conversa, vistos por aparelho
- Banco **wide-column** (de colunas largas): partição por conversa e bucket de tempo, seq decrescente.
- O bucket impede que uma conversa muito ativa vire uma partição sem limite.
- Vistos são cursores "até a seq X", não um por mensagem. ✓ gravou, ✓✓ um aparelho confirmou, lido quando algum aparelho leu.
- O dedupe por id de cliente mora numa tabela com TTL de 1 dia, consultada só pelo dono: o **CQL** (Cassandra Query Language, Linguagem de Consulta do Cassandra) não tem UNIQUE.
```

```notes
2 = "O Discord rodou esse modelo em Cassandra com 177 nós e migrou para ScyllaDB."
```

```panel
kind = "table"
title = "O que cada parte da chave faz"
header = ["Parte", "Para quê"]
rows = [
  ["`conversation_id`", "tudo da conversa junto"],
  ["`bucket`", "corta partições gigantes"],
  ["`seq DESC`", "as mais recentes primeiro"],
]
```

## Cursores.java

```java
import java.util.*;

public class Cursores {
    public static void main(String[] args) {
        // cursores de B, por aparelho
        var entregue = new TreeMap<String, Long>(
            Map.of("celular", 2L, "notebook", 0L));
        System.out.println("entregue: " + entregue);
        System.out.println("A ve ✓✓ ate a seq "
            + Collections.max(entregue.values()));
        var lido = new TreeMap<>(entregue);
        // celular leu: o cursor vai ao notebook
        lido.put("notebook", lido.get("celular"));
        System.out.println("lido: " + lido);
    }
}
```

```output
entregue: {celular=2, notebook=0}
A ve ✓✓ ate a seq 2
lido: {celular=2, notebook=2}
```

```notes
10 = "Basta um aparelho ter confirmado: o ✓✓ vai até o maior cursor."
13 = "O cursor de leitura vira evento para os outros aparelhos e cancela pushes pendentes."
```

```python name=cursores.py
# cursores de B, por aparelho
entregue = {"celular": 2, "notebook": 0}
print(f"entregue: {entregue}")
print(f"A vê ✓✓ até a seq {max(entregue.values())}")
lido = dict(entregue)
# o celular leu: o cursor vai ao notebook
lido["notebook"] = lido["celular"]
print(f"lido: {lido}")
```

```output
entregue: {'celular': 2, 'notebook': 0}
A vê ✓✓ até a seq 2
lido: {'celular': 2, 'notebook': 2}
```

```notes
4 = "Basta um aparelho ter confirmado: o ✓✓ vai até o maior cursor."
7 = "O cursor de leitura vira evento para os outros aparelhos e cancela pushes pendentes."
```

```typescript name=cursores.ts
// cursores de B, por aparelho
const entregue = { celular: 2, notebook: 0 };
console.log("entregue:", entregue);
const maior = Math.max(...Object.values(entregue));
console.log(`A vê ✓✓ até a seq ${maior}`);
const lido = { ...entregue };
// o celular leu: o cursor vai ao notebook
lido.notebook = lido.celular;
console.log("lido:", lido);
```

```output
entregue: { celular: 2, notebook: 0 }
A vê ✓✓ até a seq 2
lido: { celular: 2, notebook: 2 }
```

```notes
4 = "Basta um aparelho ter confirmado: o ✓✓ vai até o maior cursor."
8 = "O cursor de leitura vira evento para os outros aparelhos e cancela pushes pendentes."
```

```kotlin name=cursores.kt
fun main() {
    // cursores de B, por aparelho
    val entregue = sortedMapOf(
        "celular" to 2L, "notebook" to 0L)
    println("entregue: $entregue")
    println("A vê ✓✓ até a seq ${entregue.values.max()}")
    val lido = entregue.toSortedMap()
    // celular leu: o cursor vai ao notebook
    lido["notebook"] = lido.getValue("celular")
    println("lido: $lido")
}
```

```output
entregue: {celular=2, notebook=0}
A vê ✓✓ até a seq 2
lido: {celular=2, notebook=2}
```

```notes
6 = "Basta um aparelho ter confirmado: o ✓✓ vai até o maior cursor."
9 = "O cursor de leitura vira evento para os outros aparelhos e cancela pushes pendentes."
```

```go name=cursores.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

func main() {
	// cursores de B, por aparelho
	entregue := map[string]int{
		"celular": 2, "notebook": 0}
	fmt.Println("entregue:", entregue)
	fmt.Println("A ve ✓✓ ate a seq",
		slices.Max(slices.Collect(
			maps.Values(entregue))))
	lido := maps.Clone(entregue)
	// celular leu: o cursor vai ao notebook
	lido["notebook"] = lido["celular"]
	fmt.Println("lido:", lido)
}
```

```output
entregue: map[celular:2 notebook:0]
A ve ✓✓ ate a seq 2
lido: map[celular:2 notebook:2]
```

```notes
15 = "Basta um aparelho ter confirmado: o ✓✓ vai até o maior cursor."
19 = "O cursor de leitura vira evento para os outros aparelhos e cancela pushes pendentes."
```

```ruby name=cursores.rb
# cursores de B, por aparelho
entregue = { "celular" => 2, "notebook" => 0 }
puts "entregue: #{entregue}"
puts "A vê ✓✓ até a seq #{entregue.values.max}"
lido = entregue.dup
# celular leu: o cursor vai ao notebook
lido["notebook"] = lido["celular"]
puts "lido: #{lido}"
```

```output
entregue: {"celular" => 2, "notebook" => 0}
A vê ✓✓ até a seq 2
lido: {"celular" => 2, "notebook" => 2}
```

```notes
4 = "Basta um aparelho ter confirmado: o ✓✓ vai até o maior cursor."
7 = "O cursor de leitura vira evento para os outros aparelhos e cancela pushes pendentes."
```

```csharp name=cursores.cs
// cursores de B, por aparelho
var entregue = new SortedDictionary<string, long>
{
    ["celular"] = 2,
    ["notebook"] = 0,
};
Console.WriteLine($"entregue: {Formatar(entregue)}");
Console.WriteLine(
    $"A vê ✓✓ até a seq {entregue.Values.Max()}");

var lido = new SortedDictionary<string, long>(entregue);
// celular leu: o cursor vai ao notebook
lido["notebook"] = lido["celular"];
Console.WriteLine($"lido: {Formatar(lido)}");

static string Formatar(SortedDictionary<string, long> cursores)
{
    var pares = cursores.Select(c => $"{c.Key}={c.Value}");
    return $"{{{string.Join(", ", pares)}}}";
}
```

```output
entregue: {celular=2, notebook=0}
A vê ✓✓ até a seq 2
lido: {celular=2, notebook=2}
```

```notes
9 = "Basta um aparelho ter confirmado: o ✓✓ vai até o maior cursor."
13 = "O cursor de leitura vira evento para os outros aparelhos e cancela pushes pendentes."
```

# Mais fundo: o que o entrevistador cava

- Sincronização em dois níveis: um cursor de inbox por usuário diz quais conversas mudaram; o de cada conversa diz o que buscar.
- Com E2E só o corpo é cifrado: o envelope segue legível, então dedupe, ordem e sincronização continuam.
- Presença calma: publique só transições, para quem está olhando, com período de tolerância antes de publicar offline.

## incidente-reconexao.log

{{quiz:c5-incident-1}}

## e2e.md

```md
# E2E: o servidor vira roteador de texto cifrado
- **E2E** (end-to-end encryption, criptografia de ponta a ponta) cifra só o corpo. O **envelope** (conversa, aparelhos, id de cliente, seq) segue legível.
- O **TLS** (Transport Layer Security, Segurança da Camada de Transporte) só protege até o servidor, que lê tudo.
- Perdem-se busca, moderação e prévia de link no servidor, e os metadados ainda vazam.
- O fan-out passa ao cliente: uma cifra por aparelho. Grupos grandes usam Sender Keys.
- Aparelho novo: outro aparelho transfere o histórico, ou começa vazio. É decisão de produto.
```

```notes
4 = "O sealed sender do Signal esconde o remetente do servidor."
```

```panel
kind = "table"
title = "Signal Protocol, em 3 linhas"
header = ["Peça", "Serve para"]
rows = [
  ["prekeys", "abrir sessão com quem está offline"],
  ["Double Ratchet", "forward secrecy: chave nova a cada mensagem"],
  ["Sender Keys", "cifrar uma vez para um grupo"],
]
```
