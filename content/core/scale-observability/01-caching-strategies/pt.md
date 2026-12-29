+++
title = "Estratégias de cache"
npc = "Plantonista Jandira Pico"
hello = [
  "No plantão, ninguém desce até a turbina a cada pergunta.",
  "A gente anota o valor e confia nele por um tempo. O perigo é a anotação vencer ao meio-dia em ponto.",
]
after = "Agora o ponteiro do banco não dispara quando a chave quente vence."

[techniques.single-flight]
name = "Single-flight na recarga"
desc = "Quando a chave quente vence, só uma requisição vai ao banco; as outras esperam o mesmo resultado (em Java, o mesmo CompletableFuture)."

[techniques.delete-on-write]
name = "Apagar a chave na escrita"
desc = "Grava no banco e apaga a chave do cache; reescrever o valor deixa a escrita mais velha vencer a corrida."

[techniques.negative-cache]
name = "Cache negativo curto"
desc = "Guarda por pouco tempo que o id não existe, senão toda busca por ele atravessa o cache até o banco."
+++

# Cópia com prazo de validade

- Cache-aside: leio do cache; no miss, busco no banco e gravo com TTL. O banco segue como fonte da verdade.
- O TTL é o atraso máximo que o negócio aceita; apagar a chave na escrita encurta isso.
- O banco sente os misses: de 90% para 99% de acerto, a carga cai 10 vezes.
- Caffeine é cópia por instância, sem rede. Redis é uma cópia só, a uma ida pela rede.

## ideia.md

```md
# Cópia com prazo de validade
- **Cache-aside**: a aplicação manda. Olha o cache; achou, responde (acerto).
- Não achou (**miss**)? Busca no banco, grava com **TTL** (Time To Live, Tempo de Vida) e responde.
- O cache só guarda o que alguém já pediu. O banco segue como fonte da verdade.
- Mudou o preço? O TTL é o único limite. Ou a escrita **apaga a chave**, e o próximo leitor busca o novo.
- É a folha de preços no balcão da padaria: vale até o meio-dia.
- **O banco sente os misses, não os acertos.**
```

```notes
3 = "TTL = atraso máximo que o negócio aceita, não um número mágico."
7 = "Com 10.000 leituras/s, cada ponto de acerto a mais tira carga do banco."
```

```panel
kind = "flow"
title = "Uma leitura no cache-aside"
steps = [
  "GET produto:42",
  "miss",
  "SELECT no banco",
  "SET produto:42 ... EX 300",
  "responde",
]
```

```panel
kind = "bars"
title = "10.000 leituras/s: o que chega ao banco"
caption = "Nove pontos dividem a carga por dez."
unit = "leituras/s"
items = [
  { label = "90% de acerto", value = 1000.0, color = "erro", text = "1.000" },
  { label = "99% de acerto", value = 100.0, color = "ok", text = "100" },
]
```

## CacheAside.java

```java
import java.util.*;

public class CacheAside {
    record Entrada(String valor, long venceEm) {}
    static Map<String, Entrada> cache = new HashMap<>();
    static String banco = "19.90";
    static long agora = 0; // segundos "de mentira"

    static String ler(String id, long ttl) {
        var e = cache.get(id);
        if (e != null && agora < e.venceEm())
            return e.valor() + " (cache)";
        cache.put(id, new Entrada(banco, agora + ttl));
        return banco + " (banco)";
    }

    static void passo(long t, String nota) {
        agora = t;
        System.out.println("t=" + t + "s  "
            + ler("42", 60) + nota);
    }

    public static void main(String[] args) {
        passo(0, "");
        passo(10, "");
        banco = "21.90"; // ninguém apagou a chave
        passo(30, "  <- dado velho");
        passo(61, "");
        banco = "18.90";
        cache.remove("42"); // a escrita apaga a chave
        passo(70, "  <- invalidado");
    }
}
```

```output
t=0s  19.90 (banco)
t=10s  19.90 (cache)
t=30s  19.90 (cache)  <- dado velho
t=61s  21.90 (banco)
t=70s  18.90 (banco)  <- invalidado
```

```notes
26 = "Mudou o banco e ninguém apagou a chave: o TTL é o único limite do dado velho."
30 = "Invalidação: o próximo leitor dá miss e busca o valor novo."
```

```python name=cache_aside.py
from typing import NamedTuple


class Entrada(NamedTuple):
    valor: str
    vence_em: int


cache: dict[str, Entrada] = {}
banco = {"42": "19.90"}
agora = 0  # segundos "de mentira"


def ler(item_id: str, ttl: int = 60) -> str:
    entrada = cache.get(item_id)
    if entrada and agora < entrada.vence_em:
        return f"{entrada.valor} (cache)"
    valor = banco[item_id]
    cache[item_id] = Entrada(valor, agora + ttl)
    return f"{valor} (banco)"


def passo(t: int, nota: str = "") -> None:
    global agora
    agora = t
    print(f"t={t}s  {ler('42')}{nota}")


passo(0)
passo(10)
banco["42"] = "21.90"  # ninguém apagou a chave
passo(30, "  <- dado velho")
passo(61)
banco["42"] = "18.90"
del cache["42"]  # a escrita apaga a chave
passo(70, "  <- invalidado")
```

```output
t=0s  19.90 (banco)
t=10s  19.90 (cache)
t=30s  19.90 (cache)  <- dado velho
t=61s  21.90 (banco)
t=70s  18.90 (banco)  <- invalidado
```

```notes
31 = "Mudou o banco e ninguém apagou a chave: o TTL é o único limite do dado velho."
35 = "Invalidação: o próximo leitor dá miss e busca o valor novo."
```

```go name=cache_aside.go
package main

import "fmt"

type entrada struct {
	valor   string
	venceEm int
}

var (
	cache = map[string]entrada{}
	banco = "19.90"
	agora int // segundos "de mentira"
)

func ler(id string, ttl int) string {
	if e, ok := cache[id]; ok && agora < e.venceEm {
		return e.valor + " (cache)"
	}
	cache[id] = entrada{banco, agora + ttl}
	return banco + " (banco)"
}

func passo(t int, nota string) {
	agora = t
	fmt.Printf("t=%ds  %s%s\n", t, ler("42", 60), nota)
}

func main() {
	passo(0, "")
	passo(10, "")
	banco = "21.90" // ninguem apagou a chave
	passo(30, "  <- dado velho")
	passo(61, "")
	banco = "18.90"
	delete(cache, "42") // a escrita apaga a chave
	passo(70, "  <- invalidado")
}
```

```output
t=0s  19.90 (banco)
t=10s  19.90 (cache)
t=30s  19.90 (cache)  <- dado velho
t=61s  21.90 (banco)
t=70s  18.90 (banco)  <- invalidado
```

```notes
32 = "O banco mudou e ninguém apagou a chave: o TTL é o único limite do dado velho."
36 = "Invalidação: o próximo leitor dá miss e busca o valor novo."
```

```typescript name=cache-ao-lado.ts
type Entrada = { valor: string; venceEm: number };

const cache = new Map<string, Entrada>();
let banco = "19.90";
let agora = 0; // segundos "de mentira"

function ler(id: string, ttl = 60): string {
  const entrada = cache.get(id);
  if (entrada && agora < entrada.venceEm) {
    return `${entrada.valor} (cache)`;
  }
  cache.set(id, { valor: banco, venceEm: agora + ttl });
  return `${banco} (banco)`;
}

function passo(t: number, nota = ""): void {
  agora = t;
  console.log(`t=${t}s  ${ler("42")}${nota}`);
}

passo(0);
passo(10);
banco = "21.90"; // ninguém apagou a chave
passo(30, "  <- dado velho");
passo(61);
banco = "18.90";
cache.delete("42"); // a escrita apaga a chave
passo(70, "  <- invalidado");
```

```output
t=0s  19.90 (banco)
t=10s  19.90 (cache)
t=30s  19.90 (cache)  <- dado velho
t=61s  21.90 (banco)
t=70s  18.90 (banco)  <- invalidado
```

```notes
23 = "Mudou o banco e ninguém apagou a chave: o TTL é o único limite do dado velho."
27 = "Invalidação: o próximo leitor dá miss e busca o valor novo."
```

```kotlin name=cacheAoLado.kt
data class Entrada(val valor: String, val venceEm: Int)

val cache = mutableMapOf<String, Entrada>()
var banco = "19.90"
var agora = 0 // segundos "de mentira"

fun ler(id: String, ttl: Int = 60): String {
    cache[id]?.takeIf { agora < it.venceEm }
        ?.let { return "${it.valor} (cache)" }
    cache[id] = Entrada(banco, agora + ttl)
    return "$banco (banco)"
}

fun passo(t: Int, nota: String = "") {
    agora = t
    println("t=${t}s  ${ler("42")}$nota")
}

fun main() {
    passo(0)
    passo(10)
    banco = "21.90" // ninguém apagou a chave
    passo(30, "  <- dado velho")
    passo(61)
    banco = "18.90"
    cache.remove("42") // a escrita apaga a chave
    passo(70, "  <- invalidado")
}
```

```output
t=0s  19.90 (banco)
t=10s  19.90 (cache)
t=30s  19.90 (cache)  <- dado velho
t=61s  21.90 (banco)
t=70s  18.90 (banco)  <- invalidado
```

```notes
22 = "Mudou o banco e ninguém apagou a chave: o TTL é o único limite do dado velho."
26 = "Invalidação: o próximo leitor dá miss e busca o valor novo."
```

```cpp name=cache_ao_lado.cpp
#include <print>
#include <string>
#include <unordered_map>

struct Entrada {
    std::string valor;
    int expira_em;
};

std::unordered_map<std::string, Entrada> cache;
std::string banco = "19.90";
int agora = 0; // segundos "de mentira"

std::string ler(const std::string& id, int ttl) {
    if (auto e = cache.find(id); e != cache.end() && agora < e->second.expira_em) {
        return e->second.valor + " (cache)";
    }
    cache[id] = {banco, agora + ttl};
    return banco + " (banco)";
}

void passo(int t, const std::string& nota = "") {
    agora = t;
    std::println("t={}s  {}{}", t, ler("42", 60), nota);
}

int main() {
    passo(0);
    passo(10);
    banco = "21.90"; // ninguem apagou a chave
    passo(30, "  <- dado velho");
    passo(61);
    banco = "18.90";
    cache.erase("42"); // a escrita apaga a chave
    passo(70, "  <- invalidado");
}
```

```output
t=0s  19.90 (banco)
t=10s  19.90 (cache)
t=30s  19.90 (cache)  <- dado velho
t=61s  21.90 (banco)
t=70s  18.90 (banco)  <- invalidado
```

```notes
15 = "O banco mudou e ninguém apagou a chave: o TTL é o único limite do dado velho."
34 = "Invalidação: o próximo leitor erra o cache e busca o valor novo."
```

```ruby name=cache_ao_lado.rb
Entrada = Struct.new(:valor, :vence_em)

class Precos
  attr_reader :cache, :banco

  def initialize
    @cache = {}
    @banco = { "42" => "19.90" }
  end

  def ler(id, agora, ttl: 60)
    entrada = cache[id]
    return "#{entrada.valor} (cache)" if entrada && agora < entrada.vence_em

    cache[id] = Entrada.new(banco[id], agora + ttl)
    "#{banco[id]} (banco)"
  end

  def passo(agora, nota = "")
    puts "t=#{agora}s  #{ler("42", agora)}#{nota}"
  end
end

precos = Precos.new
precos.passo(0)
precos.passo(10)
precos.banco["42"] = "21.90" # ninguém apagou a chave
precos.passo(30, "  <- dado velho")
precos.passo(61)
precos.banco["42"] = "18.90"
precos.cache.delete("42") # a escrita apaga a chave
precos.passo(70, "  <- invalidado")
```

```output
t=0s  19.90 (banco)
t=10s  19.90 (cache)
t=30s  19.90 (cache)  <- dado velho
t=61s  21.90 (banco)
t=70s  18.90 (banco)  <- invalidado
```

```notes
27 = "Mudou o banco e ninguém apagou a chave: o TTL é o único limite do dado velho."
31 = "Invalidação: o próximo leitor dá miss e busca o valor novo."
```

```panel
kind = "table"
title = "Onde mora o cache"
header = ["", "Caffeine", "Redis"]
rows = [
  ["Onde", "dentro da JVM (Java Virtual Machine, Máquina Virtual Java)", "processo à parte"],
  ["Custo", "sem rede", "uma ida pela rede"],
  ["Cópias", "uma por instância", "uma só, compartilhada"],
]
```

## incidente-promocao.log

{{quiz:c1-incident-1}}

# Quando a chave quente vence

- Chave quente que vence manda toda requisição ao banco: taxa × tempo da consulta. 2.000 req/s × 100 ms = 200 consultas iguais.
- Single-flight: só um recalcula, os outros esperam. Na instância, um CompletableFuture por chave; entre instâncias, SET NX PX.
- Jitter espalha vencimentos, servir velho troca atraso por zero pico, e cache negativo barra id que não existe.

## ideia.md

```md
# Estampida: todo mundo ao banco ao mesmo tempo
- A chave quente vence ou é apagada. Até a 1ª recarga terminar, **toda** requisição dá miss.
- A conta: **taxa × tempo da consulta**. 2.000 req/s × 100 ms = 200 consultas iguais.
- **Single-flight**: só uma recalcula; as outras esperam o mesmo resultado.
- **Servir velho** enquanto recalcula: segundos de dado velho no lugar de um pico.
- **Jitter**: TTL com variação aleatória, para chaves criadas juntas não vencerem juntas.
- **Cache negativo**: guarda por pouco tempo que o id não existe.
```

```notes
4 = "@Cacheable(sync = true) só segura com cache local (Caffeine). Com o RedisCacheManager padrão, desde o Spring Data Redis 3.4, não sincroniza nada."
```

```panel
kind = "table"
title = "Cada defesa, o seu problema"
header = ["Defesa", "Problema"]
rows = [
  ["single-flight", "muitos recalculam a mesma chave"],
  ["servir velho e recalcular", "pico na hora que vence"],
  ["TTL com jitter", "milhares de chaves vencendo juntas"],
  ["cache negativo", "id inexistente atravessa o cache"],
]
```

## Estampida.java

```java
import java.util.*;

public class Estampida {
    record Entrada(String valor, long venceEm) {}
    static final long TTL = 60_000, BANCO = 100;
    static Map<String, Entrada> cache =
        new HashMap<>();
    static Map<String, Long> prontoEm =
        new HashMap<>();
    static int consultas;

    // relógio simulado: t em ms
    static void ler(String k, long t, boolean sf) {
        Long p = prontoEm.get(k);
        if (p != null && t >= p) { // voltou do banco
            cache.put(k, new Entrada("9,90", p + TTL));
            prontoEm.remove(k);
        }
        Entrada e = cache.get(k);
        if (e != null && t < e.venceEm()) return;
        // single-flight: espera a recarga em voo
        if (sf && prontoEm.containsKey(k)) return;
        consultas++; // vai ao banco (100 ms)
        prontoEm.putIfAbsent(k, t + BANCO);
    }

    public static void main(String[] args) {
        for (boolean sf : new boolean[] {false, true}) {
            cache.clear(); prontoEm.clear();
            consultas = 0;
            // 1.000 req/s; a chave quente venceu
            for (long t = 0; t < 1000; t++)
                ler("vitrine", t, sf);
            String modo = sf ? "single-flight"
                : "sem proteção";
            System.out.println(modo
                + ": idas ao banco = " + consultas);
        }
    }
}
```

```output
sem proteção: idas ao banco = 100
single-flight: idas ao banco = 1
```

```notes
22 = "Quem chega durante a recarga espera, não vai ao banco."
23 = "1.000 req/s × 100 ms = 100 idas sem proteção."
24 = "Com um CompletableFuture por chave, o computeIfAbsent do ConcurrentHashMap roda a função só se a chave falta: quem chega depois recebe o mesmo future."
```

```python name=estampida.py
import asyncio

consultas = 0
em_voo: dict[str, asyncio.Task] = {}


async def consultar() -> str:
    global consultas
    consultas += 1
    await asyncio.sleep(0.1)  # o banco leva 100 ms
    return "9.90"


async def ler(chave: str, single_flight: bool) -> str:
    if not single_flight:
        return await consultar()
    tarefa = em_voo.get(chave)
    if tarefa is None:  # primeiro a chegar: recarrega
        tarefa = asyncio.create_task(consultar())
        em_voo[chave] = tarefa
        tarefa.add_done_callback(lambda _: em_voo.pop(chave))
    return await tarefa


async def main() -> None:
    global consultas
    for single_flight in (False, True):
        consultas = 0
        # a chave quente venceu: 100 requisições antes da recarga
        await asyncio.gather(
            *(ler("vitrine", single_flight) for _ in range(100))
        )
        modo = "single-flight" if single_flight else "sem proteção"
        print(f"{modo}: idas ao banco = {consultas}")


asyncio.run(main())
```

```output
sem proteção: idas ao banco = 100
single-flight: idas ao banco = 1
```

```notes
17 = "Sem await entre o get e guardar a tarefa: um só event loop dispensa lock."
19 = "Isto vale para um processo. Entre workers e instâncias, SET NX PX no Redis."
22 = "Quem chega depois aguarda a mesma tarefa."
```

```go name=estampida.go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"

	"golang.org/x/sync/singleflight"
)

var consultas atomic.Int64

// o banco so responde quando liberar for fechado
func consultar(liberar <-chan struct{}) string {
	consultas.Add(1)
	<-liberar
	return "9.90"
}

func main() {
	liberar := make(chan struct{})
	var wg sync.WaitGroup
	for range 100 { // a chave quente venceu: 100 pedidos
		wg.Go(func() { consultar(liberar) })
	}
	close(liberar)
	wg.Wait()
	fmt.Println("sem protecao: idas ao banco =", consultas.Load())

	consultas.Store(0)
	liberar = make(chan struct{})
	var grupo singleflight.Group
	var respostas []<-chan singleflight.Result
	for range 100 {
		ch := grupo.DoChan("vitrine", func() (any, error) {
			return consultar(liberar), nil
		})
		respostas = append(respostas, ch)
	}
	close(liberar) // o banco responde
	for _, ch := range respostas {
		<-ch
	}
	fmt.Println("single-flight: idas ao banco =", consultas.Load())
}
```

```output
sem protecao: idas ao banco = 100
single-flight: idas ao banco = 1
```

```notes
24 = "Cada requisição consulta sozinha."
35 = "O DoChan registra antes de voltar; as seguintes dividem. Só num processo."
```

```typescript name=estampida.ts
import { setTimeout as esperar } from "node:timers/promises";

let consultas = 0;
const emVoo = new Map<string, Promise<string>>();

async function consultar(): Promise<string> {
  consultas++;
  await esperar(100); // o banco leva 100 ms
  return "9.90";
}

function ler(chave: string, singleFlight: boolean): Promise<string> {
  if (!singleFlight) return consultar();
  let pendente = emVoo.get(chave);
  if (!pendente) { // primeiro a chegar: recarrega
    pendente = consultar().finally(() => emVoo.delete(chave));
    emVoo.set(chave, pendente);
  }
  return pendente;
}

for (const singleFlight of [false, true]) {
  consultas = 0;
  // a chave quente venceu: 100 pedidos antes da recarga
  await Promise.all(
    Array.from({ length: 100 }, () => ler("vitrine", singleFlight)),
  );
  const modo = singleFlight ? "single-flight" : "sem proteção";
  console.log(`${modo}: idas ao banco = ${consultas}`);
}
```

```output
sem proteção: idas ao banco = 100
single-flight: idas ao banco = 1
```

```notes
15 = "Entre o get e o set não há await: numa só thread, ninguém se mete no meio."
19 = "Quem chega depois recebe a mesma promise. Vale para um processo; entre instâncias, SET NX PX no Redis."
```

```kotlin name=estampida.kt
import kotlinx.coroutines.*

var consultas = 0
val emVoo = mutableMapOf<String, Deferred<String>>()

suspend fun consultar(): String {
    consultas++
    delay(100) // o banco leva 100 ms
    return "9.90"
}

fun CoroutineScope.ler(
    chave: String,
    singleFlight: Boolean,
): Deferred<String> {
    if (!singleFlight) return async { consultar() }
    return emVoo.getOrPut(chave) { // primeiro a chegar
        async { consultar() }.also { recarga ->
            recarga.invokeOnCompletion { emVoo.remove(chave) }
        }
    }
}

fun main() = runBlocking {
    for (singleFlight in listOf(false, true)) {
        consultas = 0
        // a chave quente venceu: 100 pedidos antes da recarga
        List(100) { ler("vitrine", singleFlight) }.awaitAll()
        val modo =
            if (singleFlight) "single-flight" else "sem proteção"
        println("$modo: idas ao banco = $consultas")
    }
}
```

```output
sem proteção: idas ao banco = 100
single-flight: idas ao banco = 1
```

```notes
17 = "Aqui há uma thread só (runBlocking). Com várias, este mapa não basta."
28 = "1.000 req/s × 100 ms = 100 idas sem proteção."
```

```cpp name=estampida.cpp
#include <atomic>
#include <chrono>
#include <future>
#include <mutex>
#include <print>
#include <string>
#include <unordered_map>
#include <vector>

std::atomic<int> consultas = 0;
std::mutex trava;
std::unordered_map<std::string, std::shared_future<std::string>> em_voo;

// o banco so responde quando liberar ficar pronto
std::string buscar(std::shared_future<void> liberar) {
    ++consultas;
    liberar.wait();
    return "9.90";
}

std::shared_future<std::string> ler(const std::string& chave, std::shared_future<void> liberar) {
    std::lock_guard tranca(trava);
    auto& voo = em_voo[chave];
    if (!voo.valid() || voo.wait_for(std::chrono::seconds(0)) ==
                            std::future_status::ready) { // o primeiro a chegar: dispara a recarga
        voo = std::async(std::launch::async, buscar, liberar).share();
    }
    return voo;
}

int main() {
    for (bool single_flight : {false, true}) {
        consultas = 0;
        std::promise<void> liberar;
        auto pronto = liberar.get_future().share();
        std::vector<std::shared_future<std::string>> lista;
        for (int i = 0; i < 100; ++i) { // a chave quente expirou: 100 pedidos
            lista.push_back(single_flight ? ler("vitrine", pronto)
                                          : std::async(std::launch::async, buscar, pronto).share());
        }
        liberar.set_value(); // o banco responde
        for (auto& resposta : lista) {
            resposta.wait();
        }
        const auto modo = single_flight ? "single-flight" : "sem protecao";
        std::println("{}: idas ao banco = {}", modo, consultas.load());
    }
}
```

```output
sem protecao: idas ao banco = 100
single-flight: idas ao banco = 1
```

```notes
23 = "O operator[] deixa um future vazio para chave nova; o mutex faz conferir e disparar virarem um passo só."
41 = "Os 100 pedidos chegam antes de o banco responder."
```

```ruby name=estampida.rb
class Vitrine
  attr_reader :consultas

  def initialize(single_flight)
    @single_flight = single_flight
    @consultas = 0
    @trava = Mutex.new
    @em_voo = {}
  end

  def consultar
    @trava.synchronize { @consultas += 1 }
    sleep 0.5 # o banco está lento
    "9.90"
  end

  def ler(chave)
    return consultar unless @single_flight

    voo = @trava.synchronize do
      @em_voo[chave] ||= Thread.new do
        consultar
      ensure
        @trava.synchronize { @em_voo.delete(chave) }
      end
    end
    voo.value
  end
end

[false, true].each do |single_flight|
  vitrine = Vitrine.new(single_flight)
  # a chave quente venceu: 100 requisições antes da recarga
  100.times.map { Thread.new { vitrine.ler("vitrine") } }.each(&:join)
  modo = single_flight ? "single-flight" : "sem proteção"
  puts "#{modo}: idas ao banco = #{vitrine.consultas}"
end
```

```output
sem proteção: idas ao banco = 100
single-flight: idas ao banco = 1
```

```notes
21 = "Só o primeiro cria a Thread. O Concurrent::Map#compute_if_absent faz igual."
24 = "O ensure tira a entrada: sem cache eterno."
13 = "sleep solta o GVL (Global VM Lock): as outras dão miss enquanto isso."
```

## incidente-jitter.log

{{quiz:c2-incident-1}}

# Escrever sem deixar velho

- Na escrita, gravo no banco e apago a chave: reescrever o cache deixa a escrita mais velha vencer a corrida.
- Com @CacheEvict dentro de @Transactional, o evict espera o commit (transactionAware), senão um leitor regrava o valor velho.
- Write-through grava nos dois antes de responder. Write-behind grava só no cache e perde a fila se ele cair: nunca para dinheiro.

## ideia.md

```md
# A leitura é igual; a escrita muda
- **Cache-aside + DEL**: grava no banco e apaga a chave. O cache só esfria.
- **Write-through**: grava no cache e no banco antes de responder. Leitura sempre fresca, escrita mais lenta.
- **Write-behind**: grava só no cache; o banco recebe depois, em lote. Rápido, mas a fila some se o cache cair.
- **Apagar > reescrever**: com duas escritas juntas, a mais velha pode chegar por último e ficar até o TTL.
- É o caderno de fiado (cache) e o livro-caixa (banco).
```

```notes
2 = "O DEL não fecha tudo: quem leu o velho antes do UPDATE e grava depois do DEL o deixa até o TTL. Raro; o TTL é a rede."
```

```panel
kind = "table"
title = "Caderno de fiado e livro-caixa"
header = ["Estratégia", "A escrita espera", "Se o cache cair", "Serve para"]
rows = [
  ["cache-aside + DEL", "o banco (2 idas)", "só esfria", "quase tudo"],
  ["write-through", "cache e banco", "nada se perde", "leitura que não pode errar"],
  ["write-behind", "só o cache", "a fila some", "contador, métrica"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-commit.log

{{quiz:c3-incident-1}}

# O @Cacheable por dentro

- @Cacheable funciona por um proxy na frente do bean: chamada via this passa reto, sem erro nem aviso.
- Zero acertos? Confiro a chamada interna, depois @EnableCaching, método visível, chave estável e TTL.
- A correção é mover o método para outro bean; um teste que conta idas ao repositório pega isso no 1º dia.

## ProxyDeCache.java

```java
import java.lang.reflect.Proxy;
import java.util.HashMap;
import java.util.Map;

public class ProxyDeCache {
    interface Catalogo {
        String preco(long id); // @Cacheable
        String carrinho(long... ids);
    }

    static class CatalogoImpl implements Catalogo {
        int idas = 0;
        public String preco(long id) {
            idas++; // a parte cara: SELECT no banco
            return "R$ " + (10 + id) + ",90";
        }
        public String carrinho(long... ids) {
            var sb = new StringBuilder();
            for (long id : ids)
                sb.append(this.preco(id)).append(" ");
            return sb.toString();
        }
    }

    // o que o Spring gera: um objeto na frente do bean
    static Catalogo comCache(CatalogoImpl alvo) {
        Map<Object, Object> cache = new HashMap<>();
        return (Catalogo) Proxy.newProxyInstance(
            Catalogo.class.getClassLoader(),
            new Class<?>[] {Catalogo.class},
            (proxy, m, args) -> {
                if (!m.getName().equals("preco"))
                    return m.invoke(alvo, args);
                return cache.computeIfAbsent(args[0],
                    k -> alvo.preco((Long) k));
            });
    }

    public static void main(String[] args) {
        var real = new CatalogoImpl();
        var bean = comCache(real); // o injetado
        bean.preco(1); bean.preco(1); bean.preco(1);
        System.out.println("3 chamadas de fora: idas = "
            + real.idas);
        real.idas = 0;
        bean.carrinho(1, 1, 1);
        System.out.println("carrinho(1, 1, 1): idas = "
            + real.idas + "  <- via this");
    }
}
```

```output
3 chamadas de fora: idas = 1
carrinho(1, 1, 1): idas = 3  <- via this
```

```notes
20 = "this é o objeto real, não o proxy. O proxy é AOP (Aspect-Oriented Programming, Programação Orientada a Aspectos), e o @Transactional é aplicado pelo mesmo mecanismo."
28 = "É o que o Spring gera: por interface aqui, por subclasse (CGLIB, Code Generation Library, Biblioteca de Geração de Código) no Boot."
```

```panel
kind = "list"
title = "Zero acertos: a ordem da checagem"
items = [
  "Chamada interna via `this`.",
  "`@EnableCaching` ligado.",
  "Método `public` (Spring 6: protected e package-private também; `private` e `final` nunca).",
  "Chave sem parte mutável ou aleatória.",
  "Valor `null` ou exceção não grava (`disableCachingNullValues`).",
  "TTL e remoção no Redis.",
]
```

## incidente-zero-hits.log

{{quiz:c4-incident-1}}

# O @lru_cache por dentro {track=python}

- O @lru_cache troca a função por um wrapper que guarda resultados num dict com os argumentos como chave, um dict por processo.
- Num método, self é um dos argumentos. Não há TTL: a entrada sai por maxsize ou cache_clear().
- Um acerto devolve o próprio objeto guardado. Confiro com cache_info() antes de confiar no cache.

## frete.py

```python
from functools import lru_cache


@lru_cache(maxsize=128)
def frete(cep: str, peso: int) -> int:
    print(f"  calculando {cep} {peso}")
    return 10 + peso


print(frete("50000", 2))
print(frete("50000", 2))
print(frete("50000", peso=2))  # outra chave
info = frete.cache_info()
print(f"hits={info.hits} misses={info.misses}")
frete.cache_clear()
print(f"currsize={frete.cache_info().currsize}")
```

```output
  calculando 50000 2
12
12
  calculando 50000 2
12
hits=1 misses=2
currsize=0
```

```notes
4 = "maxsize=128 é também o padrão: passou disso, sai a entrada usada há mais tempo. @cache não tem limite."
12 = "A chave segue o jeito que a chamada foi escrita: posicional e por nome são duas entradas."
```

```panel
kind = "list"
title = "Zero acertos: o que conferir"
items = [
  "Os argumentos que formam a chave.",
  "Quanto tempo vive o objeto em self.",
  "Quantos processos atendem as requisições.",
]
```

## incidente-cotacao.log

{{quiz:c4-incident-2}}

# O wrapper de cache por dentro {track=go}

- Go não tem anotação de cache: cache é um tipo que eu escrevo em volta da chamada.
- O embedding promove métodos, sem despacho virtual: Carrinho segue chamando o Preco de Catalogo, nunca o de ComCache.
- Para corrigir, o carrinho recebe uma interface pequena, e eu entrego o wrapper.
- Um wrapper também pode ser uma função que recebe uma função e devolve outra do mesmo tipo, e wrappers se empilham.

## cache_embutido.go

```go
package main

import "fmt"

type Catalogo struct {
	idas int
}

func (c *Catalogo) Preco(id int) string {
	c.idas++ // a parte cara: SELECT no banco
	return fmt.Sprintf("R$ %d.90", 10+id)
}

func (c *Catalogo) Carrinho(ids ...int) []string {
	var linhas []string
	for _, id := range ids {
		linhas = append(linhas, c.Preco(id))
	}
	return linhas
}

// ComCache embute o catalogo e redefine Preco
type ComCache struct {
	*Catalogo
	precos map[int]string
}

func (c ComCache) Preco(id int) string {
	if p, ok := c.precos[id]; ok {
		return p
	}
	p := c.Catalogo.Preco(id)
	c.precos[id] = p
	return p
}

func main() {
	interno := &Catalogo{}
	comCache := ComCache{interno, map[int]string{}}
	comCache.Preco(1)
	comCache.Preco(1)
	comCache.Preco(1)
	fmt.Println("3 chamadas de fora: idas =", interno.idas)
	interno.idas = 0
	comCache.Carrinho(1, 1, 1)
	fmt.Println("Carrinho(1, 1, 1): idas =", interno.idas, " <- Preco de dentro")
}
```

```output
3 chamadas de fora: idas = 1
Carrinho(1, 1, 1): idas = 3  <- Preco de dentro
```

```notes
24 = "ComCache ganha Carrinho do ponteiro embutido, e parece herança."
17 = "Aqui c é um *Catalogo: ele não sabe de ComCache, e a chamada pula o cache."
```

```panel
kind = "list"
title = "Zero hits: o que conferir"
items = [
  "Que tipo quem chama tem em mãos: o wrapper ou o de dentro.",
  "Que receptor cada chamada interna usa.",
  "Se o wrapper é criado uma vez e compartilhado.",
]
```

## incidente-pagina-traduzida.log

{{quiz:c4-incident-3}}

# O memoizar por dentro {track=js-ts}

- O JS não traz anotação de cache: memoizar é uma função que recebe uma função e devolve outra, com um Map numa closure, um por processo. Só quem chama a função devolvida passa pelo cache.
- O Map compara chaves que são objetos pela referência, não pelo conteúdo.
- O Map guarda exatamente o que a função devolveu; o wrapper não olha o que há dentro.
- Sem TTL nem limite: quem quiser isso escreve no wrapper.

## memoizar.ts

```typescript
function memoizar<V>(fn: (id: number) => V): (id: number) => V {
  const guardado = new Map<number, V>(); // um Map por wrapper
  return (id) => {
    if (!guardado.has(id)) guardado.set(id, fn(id));
    return guardado.get(id)!;
  };
}

let idas = 0;

function preco(id: number): string {
  idas++; // a parte cara: SELECT no banco
  return `R$ ${10 + id},90`;
}

const precoComCache = memoizar(preco);

function carrinho(...ids: number[]): string[] {
  return ids.map((id) => preco(id));
}

precoComCache(1);
precoComCache(1);
precoComCache(1);
console.log(`3 chamadas de fora: idas = ${idas}`);
idas = 0;
carrinho(1, 1, 1);
console.log(`carrinho(1, 1, 1): idas = ${idas}  <- chama preco`);
```

```output
3 chamadas de fora: idas = 1
carrinho(1, 1, 1): idas = 3  <- chama preco
```

```notes
16 = "precoComCache é outra função: preco continua a mesma."
19 = "Esta chamada vai direto ao preco, por fora do wrapper."
```

## incidente-tarifa.log

{{quiz:c4-incident-4}}

# O cache por delegação {track=kotlin}

- `by` gera os membros que a classe não sobrescreve: cada um só repassa a chamada ao objeto de dentro.
- Dentro do objeto de dentro, this é ele mesmo: a chamada interna não passa pelo preco() com cache.
- Chame pelo wrapper, ou sobrescreva também o membro que usa o outro.
- A chave do mapa é comparada por equals e hashCode. Resultado null pede atenção.

## cacheDelegado.kt

```kotlin
interface Catalogo {
    fun preco(id: Int): String
    fun carrinho(vararg ids: Int): List<String>
}

class CatalogoBanco : Catalogo {
    var idas = 0

    override fun preco(id: Int): String {
        idas++ // a parte cara: SELECT no banco
        return "R$ ${10 + id},90"
    }

    override fun carrinho(vararg ids: Int) =
        ids.map { preco(it) } // o mesmo que this.preco(it)
}

class ComCache(private val alvo: Catalogo) : Catalogo by alvo {
    private val precos = mutableMapOf<Int, String>()

    override fun preco(id: Int) =
        precos.getOrPut(id) { alvo.preco(id) }
}

fun main() {
    val real = CatalogoBanco()
    val catalogo: Catalogo = ComCache(real)
    repeat(3) { catalogo.preco(1) }
    println("3 chamadas de fora: idas = ${real.idas}")
    real.idas = 0
    catalogo.carrinho(1, 1, 1)
    println("carrinho(1, 1, 1): idas = ${real.idas}  <- via this")
}
```

```output
3 chamadas de fora: idas = 1
carrinho(1, 1, 1): idas = 3  <- via this
```

```notes
18 = "carrinho() não foi sobrescrito: o compilador gera um repasse para alvo.carrinho()."
15 = "Aqui this é o objeto de dentro, não o ComCache."
```

```panel
kind = "list"
title = "Zero acertos: o que conferir"
items = [
  "Quem chama: de fora, pelo wrapper, ou de dentro, via `this`.",
  "O membro chamado está sobrescrito no wrapper, ou só repassado.",
  "A chave: o que o mapa compara.",
  "Resultado `null`: o que o cache faz com ele.",
  "TTL e remoção: o `mutableMapOf` não faz nenhum dos dois sozinho.",
]
```

## incidente-tarifa-rota.log

{{quiz:c4-incident-5}}

# Um decorator de cache escrito à mão {track=c-cpp}

- Aqui o cache é um tipo derivado do catálogo: o preco() dele consulta um mapa antes de pedir à base.
- Uma função não virtual é escolhida pelo tipo estático: o código dentro da base roda a versão da base, mesmo num objeto derivado.
- Um mapa calcula o hash e compara as chaves como o tipo declarado manda, não como você as lê num log.
- O std::unordered_map não expira nem remove nada sozinho. Um teste que conta idas ao banco mostra o que o cache poupa de verdade.

## cache_decorado.cpp

```cpp
#include <print>
#include <string>
#include <unordered_map>
#include <vector>

struct Catalogo {
    int idas = 0;

    std::string preco(int id) {
        ++idas; // a parte cara: SELECT no banco
        return "R$ " + std::to_string(10 + id) + ",90";
    }

    std::vector<std::string> carrinho(const std::vector<int>& ids) {
        std::vector<std::string> linhas;
        for (int id : ids) {
            linhas.push_back(preco(id));
        }
        return linhas;
    }
};

// mesmo nome, mas Catalogo::preco nao e virtual
struct ComCache : Catalogo {
    std::unordered_map<int, std::string> precos;

    std::string preco(int id) {
        auto [entrada, nova] = precos.try_emplace(id);
        if (nova) {
            entrada->second = Catalogo::preco(id);
        }
        return entrada->second;
    }
};

int main() {
    ComCache com_cache;
    com_cache.preco(1);
    com_cache.preco(1);
    com_cache.preco(1);
    std::println("3 chamadas de fora: idas = {}", com_cache.idas);
    com_cache.idas = 0;
    com_cache.carrinho({1, 1, 1});
    std::println("carrinho(1, 1, 1): idas = {}  <- Catalogo::preco", com_cache.idas);
}
```

```output
3 chamadas de fora: idas = 1
carrinho(1, 1, 1): idas = 3  <- Catalogo::preco
```

```notes
17 = "Aqui preco é Catalogo::preco: a base não sabe nada da derivada."
28 = "O try_emplace só insere em chave nova e avisa se inseriu."
```

```panel
kind = "list"
title = "Zero hits: o que conferir"
items = [
  "Quem chama: de fora, pelo tipo com cache, ou de dentro da base.",
  "Se o membro chamado é `virtual` e o derivado diz `override`.",
  "O tipo da chave: o que o mapa compara.",
  "Expiração e remoção: o `std::unordered_map` não faz nenhuma.",
]
```

## incidente-frete.log

{{quiz:c4-incident-6}}

# Quem passa pelo cache {track=ruby}

- Um SimpleDelegator é outro objeto na frente: só quem chama por ele passa pelo que ele redefine.
- Um módulo com prepend entra antes da classe na busca do método: a chamada em self também passa por ele, e super chega ao original.
- O `||=` recalcula quando o valor guardado é nil ou false.
- O cache vive num @ivar: dura o que o objeto dura, e cada processo tem o seu.

## cache_delegado.rb

```ruby
require "delegate"

class Catalogo
  attr_accessor :idas

  def initialize
    @idas = 0
  end

  def preco(id)
    @idas += 1 # a parte cara: SELECT no banco
    "R$ #{10 + id},90"
  end

  def carrinho(*ids) = ids.map { preco(it) }
end

class ComCache < SimpleDelegator
  def preco(id)
    @precos ||= {}
    @precos[id] ||= __getobj__.preco(id)
  end
end

module CacheDePreco
  def preco(id)
    @precos ||= {}
    @precos[id] ||= super
  end
end

class CatalogoComModulo < Catalogo
  prepend CacheDePreco
end

[ComCache.new(Catalogo.new), CatalogoComModulo.new].each do |catalogo|
  puts catalogo.class.name
  3.times { catalogo.preco(1) }
  puts "  3 chamadas de fora: idas = #{catalogo.idas}"
  catalogo.idas = 0
  catalogo.carrinho(2, 2, 2)
  puts "  carrinho(2, 2, 2): idas = #{catalogo.idas}"
end
```

```output
ComCache
  3 chamadas de fora: idas = 1
  carrinho(2, 2, 2): idas = 3
CatalogoComModulo
  3 chamadas de fora: idas = 1
  carrinho(2, 2, 2): idas = 1
```

```notes
15 = "Dentro do Catalogo, self é o próprio Catalogo: o SimpleDelegator não fica no caminho."
33 = "Em CatalogoComModulo.ancestors, CacheDePreco vem antes de CatalogoComModulo e de Catalogo."
```

```panel
kind = "list"
title = "Zero acertos: o que conferir"
items = [
  "Quem chama: de fora, pelo wrapper, ou de dentro, em `self`.",
  "Quanto tempo vive o objeto que guarda o `@precos`.",
  "O tipo da chave: `1` e `\"1\"` são chaves diferentes num Hash.",
]
```

## incidente-acertos.log

{{quiz:c4-incident-7}}

# Memória cheia e a thread única

- O Redis vem sem limite e com noeviction: para cache, defino maxmemory e allkeys-lru ou allkeys-lfu, e ponho TTL em toda chave.
- LRU perde as quentes numa varredura; LFU resiste e esquece aos poucos.
- Uma thread executa os comandos: cada um é atômico, e um lento (KEYS *) trava todos. Uso SCAN.
- Cache é otimização: erro de cache vira ida ao banco, não 500.

## RemocaoLruLfu.java

```java
import java.util.*;

public class RemocaoLruLfu {
    // LRU: accessOrder=true move a chave lida para o fim
    static class Lru<K, V> extends LinkedHashMap<K, V> {
        final int cap;
        final List<K> saiu = new ArrayList<>();
        Lru(int cap) {
            super(16, 0.75f, true);
            this.cap = cap;
        }
        @Override
        protected boolean removeEldestEntry(
                Map.Entry<K, V> velha) {
            boolean tira = size() > cap;
            if (tira) saiu.add(velha.getKey());
            return tira;
        }
    }

    // LFU ingênuo: tira a menos usada
    static class Lfu<K> {
        final int cap;
        final Map<K, Integer> usos =
            new LinkedHashMap<>();
        final List<K> saiu = new ArrayList<>();
        Lfu(int cap) { this.cap = cap; }
        boolean acessar(K k) {
            if (usos.containsKey(k)) {
                usos.merge(k, 1, Integer::sum);
                return true;
            }
            if (usos.size() == cap) {
                K v = Collections.min(usos.entrySet(),
                    Map.Entry.comparingByValue())
                    .getKey();
                usos.remove(v);
                saiu.add(v);
            }
            usos.put(k, 1);
            return false;
        }
    }

    public static void main(String[] args) {
        // A e B vendem mais; um relatório lê C, D, E, F
        String seq = "A B A B A B C D E F A B";
        var lru = new Lru<String, String>(4);
        var lfu = new Lfu<String>(4);
        int hl = 0, hf = 0;
        for (String k : seq.split(" ")) {
            if (lru.get(k) != null) hl++;
            else lru.put(k, "dados de " + k);
            if (lfu.acessar(k)) hf++;
        }
        System.out.println("LRU: " + hl
            + " acertos; saíram " + lru.saiu);
        System.out.println("LFU: " + hf
            + " acertos; saíram " + lfu.saiu);
    }
}
```

```output
LRU: 4 acertos; saíram [A, B, C, D]
LFU: 6 acertos; saíram [C, D]
```

```notes
9 = "true = ordem de acesso: get move a chave para o fim."
13 = "LRU em poucas linhas: pergunta comum em entrevista de código."
```

```python name=remocao_lru_lfu.py
from collections import OrderedDict


class Lru:  # move_to_end marca a chave usada agora
    def __init__(self, cap: int):
        self.cap = cap
        self.dados: OrderedDict[str, None] = OrderedDict()
        self.saiu: list[str] = []

    def acessar(self, key: str) -> bool:
        if key in self.dados:
            self.dados.move_to_end(key)
            return True
        self.dados[key] = None
        if len(self.dados) > self.cap:
            velha, _ = self.dados.popitem(last=False)
            self.saiu.append(velha)
        return False


class Lfu:  # ingênuo: tira a menos usada
    def __init__(self, cap: int):
        self.cap = cap
        self.usos: dict[str, int] = {}
        self.saiu: list[str] = []

    def acessar(self, key: str) -> bool:
        if key in self.usos:
            self.usos[key] += 1
            return True
        if len(self.usos) == self.cap:
            vitima = min(self.usos, key=self.usos.get)
            del self.usos[vitima]
            self.saiu.append(vitima)
        self.usos[key] = 1
        return False


# A e B vendem mais; um relatório lê C, D, E, F
seq = "A B A B A B C D E F A B".split()
for name, cache in (("LRU", Lru(4)), ("LFU", Lfu(4))):
    hits = sum(cache.acessar(k) for k in seq)
    print(f"{name}: {hits} acertos; saíram {cache.saiu}")
```

```output
LRU: 4 acertos; saíram ['A', 'B', 'C', 'D']
LFU: 6 acertos; saíram ['C', 'D']
```

```notes
16 = "last=False tira da frente: a chave usada há mais tempo."
32 = "min percorre todas as chaves, O(n). Serve para a aula, não para um cache grande."
```

```go name=remocao_lru_lfu.go
package main

import (
	"container/list"
	"fmt"
	"slices"
	"strings"
)

// LRU: a frente da lista guarda a chave recem usada
type lru struct {
	capacidade int
	ordem      *list.List
	itens      map[string]*list.Element
	removidas  []string
}

func (c *lru) acessar(chave string) bool {
	if e, ok := c.itens[chave]; ok {
		c.ordem.MoveToFront(e)
		return true
	}
	c.itens[chave] = c.ordem.PushFront(chave)
	if c.ordem.Len() > c.capacidade {
		velha := c.ordem.Remove(c.ordem.Back()).(string)
		delete(c.itens, velha)
		c.removidas = append(c.removidas, velha)
	}
	return false
}

// LFU ingenuo: remove a menos usada
type lfu struct {
	capacidade int
	chaves     []string // ordem de chegada, para empates
	usos       map[string]int
	removidas  []string
}

func (c *lfu) acessar(chave string) bool {
	if _, ok := c.usos[chave]; ok {
		c.usos[chave]++
		return true
	}
	if len(c.usos) == c.capacidade {
		vitima := slices.MinFunc(c.chaves, func(a, b string) int {
			return c.usos[a] - c.usos[b]
		})
		i := slices.Index(c.chaves, vitima)
		c.chaves = slices.Delete(c.chaves, i, i+1)
		delete(c.usos, vitima)
		c.removidas = append(c.removidas, vitima)
	}
	c.chaves = append(c.chaves, chave)
	c.usos[chave] = 1
	return false
}

func main() {
	// A e B vendem mais; um relatorio le C, D, E, F
	seq := strings.Fields("A B A B A B C D E F A B")
	recente := &lru{capacidade: 4, ordem: list.New(),
		itens: map[string]*list.Element{}}
	frequente := &lfu{capacidade: 4, usos: map[string]int{}}
	acertosRecente, acertosFrequente := 0, 0
	for _, k := range seq {
		if recente.acessar(k) {
			acertosRecente++
		}
		if frequente.acessar(k) {
			acertosFrequente++
		}
	}
	fmt.Println("LRU:", acertosRecente, "acertos; removidas", recente.removidas)
	fmt.Println("LFU:", acertosFrequente, "acertos; removidas", frequente.removidas)
}
```

```output
LRU: 4 acertos; removidas [A B C D]
LFU: 6 acertos; removidas [C D]
```

```notes
20 = "A chave recém-usada vai para a frente; o fim da lista é o que o LRU remove."
46 = "O MinFunc percorre todas as chaves, O(n). Serve na aula, não num cache grande."
```

```typescript name=remocao-lru-lfu.ts
class Lru { // o Map guarda a ordem de inserção
  readonly dados = new Map<string, true>();
  readonly saiu: string[] = [];
  readonly capacidade: number;
  constructor(capacidade: number) { this.capacidade = capacidade; }

  acessar(chave: string): boolean {
    const achou = this.dados.delete(chave);
    this.dados.set(chave, true); // volta para o fim
    if (this.dados.size > this.capacidade) {
      const [velha] = this.dados.keys();
      this.dados.delete(velha!);
      this.saiu.push(velha!);
    }
    return achou;
  }
}

class Lfu { // ingênuo: tira a menos usada
  readonly usos = new Map<string, number>();
  readonly saiu: string[] = [];
  readonly capacidade: number;
  constructor(capacidade: number) { this.capacidade = capacidade; }

  acessar(chave: string): boolean {
    const usos = this.usos.get(chave);
    if (usos !== undefined) {
      this.usos.set(chave, usos + 1);
      return true;
    }
    if (this.usos.size === this.capacidade) {
      const [vitima] = [...this.usos].sort((a, b) => a[1] - b[1])[0]!;
      this.usos.delete(vitima);
      this.saiu.push(vitima);
    }
    this.usos.set(chave, 1);
    return false;
  }
}

// A e B vendem mais; um relatório lê C, D, E, F
const seq = "A B A B A B C D E F A B".split(" ");
for (const [nome, cache] of [["LRU", new Lru(4)], ["LFU", new Lfu(4)]] as const) {
  const acertos = seq.filter((chave) => cache.acessar(chave)).length;
  console.log(`${nome}: ${acertos} acertos; saíram [${cache.saiu.join(", ")}]`);
}
```

```output
LRU: 4 acertos; saíram [A, B, C, D]
LFU: 6 acertos; saíram [C, D]
```

```notes
9 = "Apagar e gravar de novo leva a chave para o fim: o Map guarda a ordem de inserção."
32 = "O sort copia e ordena todas as chaves. Serve para a aula, não para um cache grande."
```

```kotlin name=remocaoLruLfu.kt
// LRU: accessOrder = true move a chave lida para o fim
class Lru(private val cap: Int) :
    LinkedHashMap<String, Unit>(16, 0.75f, true) {
    val sairam = mutableListOf<String>()

    fun acessar(chave: String): Boolean {
        if (get(chave) != null) return true
        put(chave, Unit)
        return false
    }

    override fun removeEldestEntry(
        velha: MutableMap.MutableEntry<String, Unit>,
    ) = (size > cap).also { if (it) sairam += velha.key }
}

// LFU ingênuo: tira a menos usada
class Lfu(private val cap: Int) {
    private val usos = mutableMapOf<String, Int>()
    val sairam = mutableListOf<String>()

    fun acessar(chave: String): Boolean {
        usos[chave]?.let {
            usos[chave] = it + 1
            return true
        }
        if (usos.size == cap) {
            val vitima = usos.minBy { it.value }.key
            usos -= vitima
            sairam += vitima
        }
        usos[chave] = 1
        return false
    }
}

fun main() {
    // A e B vendem mais; um relatório lê C, D, E, F
    val sequencia = "A B A B A B C D E F A B".split(" ")
    val lru = Lru(4)
    val lfu = Lfu(4)
    val acertosLru = sequencia.count { lru.acessar(it) }
    val acertosLfu = sequencia.count { lfu.acessar(it) }
    println("LRU: $acertosLru acertos; saíram ${lru.sairam}")
    println("LFU: $acertosLfu acertos; saíram ${lfu.sairam}")
}
```

```output
LRU: 4 acertos; saíram [A, B, C, D]
LFU: 6 acertos; saíram [C, D]
```

```notes
3 = "true = ordem de acesso: get move a chave para o fim."
14 = "LRU em poucas linhas: pergunta comum em entrevista de código."
```

```cpp name=remocao_lru_lfu.cpp
#include <algorithm>
#include <cstddef>
#include <list>
#include <print>
#include <string_view>
#include <unordered_map>
#include <vector>

struct Lru { // a frente da lista tem a chave recem-usada
    std::size_t capacidade;
    std::list<char> ordem{};
    std::unordered_map<char, std::list<char>::iterator> onde{};
    std::vector<char> removidos{};

    bool acessar(char chave) {
        if (auto it = onde.find(chave); it != onde.end()) {
            ordem.splice(ordem.begin(), ordem, it->second);
            return true;
        }
        ordem.push_front(chave);
        onde[chave] = ordem.begin();
        if (ordem.size() > capacidade) {
            removidos.push_back(ordem.back());
            onde.erase(ordem.back());
            ordem.pop_back();
        }
        return false;
    }
};

struct Uso {
    char chave;
    int vezes;
};

struct Lfu { // ingenuo: remove o menos usado
    std::size_t capacidade;
    std::vector<Uso> usos{}; // ordem de chegada, para empates
    std::vector<char> removidos{};

    bool acessar(char chave) {
        if (auto it = std::ranges::find(usos, chave, &Uso::chave); it != usos.end()) {
            ++it->vezes;
            return true;
        }
        if (usos.size() == capacidade) {
            auto vitima = std::ranges::min_element(usos, {}, &Uso::vezes);
            removidos.push_back(vitima->chave);
            usos.erase(vitima);
        }
        usos.push_back({chave, 1});
        return false;
    }
};

int main() {
    // A e B vendem mais; um relatorio le C, D, E, F
    constexpr std::string_view sequencia = "ABABABCDEFAB";
    Lru lru{.capacidade = 4};
    Lfu lfu{.capacidade = 4};
    int acertos_lru = 0;
    int acertos_lfu = 0;
    for (char chave : sequencia) {
        acertos_lru += lru.acessar(chave);
        acertos_lfu += lfu.acessar(chave);
    }
    std::println("LRU: {} acertos; removidos {}", acertos_lru, lru.removidos);
    std::println("LFU: {} acertos; removidos {}", acertos_lfu, lfu.removidos);
}
```

```output
LRU: 4 acertos; removidos ['A', 'B', 'C', 'D']
LFU: 6 acertos; removidos ['C', 'D']
```

```notes
17 = "O splice leva o nó para a frente sem copiar, e o iterator guardado continua válido."
47 = "O min_element devolve o primeiro menor: entre contagens iguais, sai a chegada mais antiga."
```

```ruby name=remocao_lru_lfu.rb
class Lru
  attr_reader :saiu

  def initialize(cap)
    @cap = cap
    @dados = {} # o Hash guarda a ordem de inserção
    @saiu = []
  end

  def acessar(chave)
    achou = @dados.delete(chave)
    @dados[chave] = true # volta para o fim
    @saiu << @dados.shift.first if @dados.size > @cap
    achou
  end
end

# LFU ingênuo: tira a menos usada
class Lfu
  attr_reader :saiu

  def initialize(cap)
    @cap = cap
    @usos = {}
    @saiu = []
  end

  def acessar(chave)
    achou = @usos.key?(chave)
    if !achou && @usos.size == @cap
      vitima, = @usos.min_by { |_, vezes| vezes }
      @usos.delete(vitima)
      @saiu << vitima
    end
    @usos[chave] = @usos.fetch(chave, 0) + 1
    achou
  end
end

# A e B vendem mais; um relatório lê C, D, E, F
sequencia = "A B A B A B C D E F A B".split
{ "LRU" => Lru.new(4), "LFU" => Lfu.new(4) }.each do |nome, cache|
  acertos = sequencia.count { cache.acessar(it) }
  puts "#{nome}: #{acertos} acertos; saíram #{cache.saiu.join(", ")}"
end
```

```output
LRU: 4 acertos; saíram A, B, C, D
LFU: 6 acertos; saíram C, D
```

```notes
11 = "Apagar e inserir de novo leva a chave lida para o fim da ordem do Hash."
13 = "shift tira o par mais antigo: LRU com o que o Hash já garante."
```

```panel
kind = "table"
title = "redis.conf de cache"
caption = "O LRU (Least Recently Used, Menos Usada Recentemente) do Redis é aproximado: sorteia 5 chaves e tira a mais antiga."
header = ["Linha", "Efeito"]
rows = [
  ["`maxmemory 2gb`", "põe o limite (o padrão é sem limite)"],
  ["`maxmemory-policy allkeys-lfu`", "remove a menos usada (LFU, Least Frequently Used, Menos Frequentemente Usada)"],
  ["`volatile-*`", "só remove chave com TTL"],
  ["sem policy: `noeviction`", "o padrão: no limite, recusa escrita com erro"],
]
```

```panel
kind = "text"
title = "A thread única"
lines = [
  "Uma thread executa os comandos, um de cada vez: cada um é atômico sem lock.",
  "Um comando lento trava todos os clientes. `KEYS *` varre a base inteira; `SCAN` anda em pedaços.",
]
```

## incidente-oom.log

{{quiz:c5-incident-1}}

# Mais fundo: o que o entrevistador cava

- Lock entre instâncias: SET NX PX com token; a liberação confere o token numa operação atômica no servidor.
- Lock com prazo serve para eficiência; para correção, fencing token ou o banco garantindo.
- Caffeine na frente do Redis multiplica as cópias: TTL local curto, e pub/sub só como aviso.
- No Redis Cluster uma chave mora num nó só: chave quente não escala com mais nós.

## lock.md

```md
# Lock no Redis: três peças
- `SET lock:k <token> NX PX 10000`.
- **NX**: só um ganha. **PX**: solta sozinho se o dono morrer. **Token**: um UUID (Universally Unique Identifier, Identificador Único Universal) diz quem pegou.
- Liberar com `DEL` puro apaga o lock de outro. `GET` + `DEL` no cliente deixa uma janela.
- O prazo é o limite: uma pausa de GC (Garbage Collector, Coletor de Lixo) de 15 s passa dos 10 s, e dois viram donos.
- Recalcular cache: trabalho em dobro. Cobrar um lote: precisa de **fencing token** ou do banco garantindo.
```

```notes
4 = "Redis 8.4: DELEX lock:k IFEQ token. Valkey 9: DELIFEQ lock:k token. Antes deles, script Lua."
```

```panel
kind = "flow"
title = "O fencing token barra o dono velho"
caption = "Redlock (maioria de 5 nós) não dá fencing token; o debate está em Consistência e consenso."
steps = [
  "A pega o lock (token 33)",
  "A para 15 s",
  "lock de 10 s vence",
  "B pega (token 34)",
  "A acorda e escreve",
]
```

## incidente-replica.log

{{quiz:c6-incident-1}}

## incidente-chave-quente.log

{{quiz:c6-incident-2}}
