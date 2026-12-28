+++
title = "Arquitetura orientada a eventos"
npc = "Pregoeiro Aristeu"
hello = [
  "Eu grito o que aconteceu, e quem quiser que escute.",
  "Mas grito com os detalhes. Senão a ilha inteira vem me perguntar.",
]
after = "Notícia velha chegou tarde? Olhe o número da versão."

[techniques.state-in-event]
name = "Dados no evento"
desc = "O evento leva os campos que os consumidores usam, e ninguém precisa chamar o produtor de volta."

[techniques.field-with-default]
name = "Campo novo com padrão"
desc = "No schema do evento, campo novo entra com valor default, e mensagens antigas continuam legíveis."

[techniques.newer-version-only]
name = "Cópia local só aceita versão maior"
desc = "No consumidor de um tópico, quando um evento velho chega depois do novo (DLT, reprocessamento): a cópia local só troca por um evento de versão maior. Não ajuda quando o próprio dono do dado escreve duas vezes."
+++

# O que vai dentro do evento

- "Orientado a eventos" esconde três estilos: notificação leva só o id, transferência de estado leva os dados que o consumidor usa, event sourcing faz dos eventos a fonte da verdade.
- Na notificação, o produtor segue no caminho crítico: cada evento vira uma chamada de volta por consumidor, e se ele cai, todos param.
- Na transferência de estado, cada consumidor guarda a sua cópia e funciona com o produtor fora do ar. O preço: cópias eventualmente consistentes e um contrato mais largo.
- Para dados de cliente que muitos serviços leem, escolho transferência de estado. Event sourcing, só quando o histórico é o próprio negócio.

## ideia.md

```md
# O que vai dentro do evento
O porteiro pode avisar "chegou encomenda" (você desce para ver), mandar a foto da caixa (você decide sem descer) ou manter o livro de entradas (a história inteira).
- **Notificação**: tipo e id. Quem precisa dos dados chama o produtor de volta.
- **Transferência de estado**: os dados que os consumidores usam. Cada um guarda a sua cópia.
- **Event sourcing**: os eventos são a fonte da verdade, e o estado é recalculado a partir deles.
Na notificação, o produtor **continua no caminho crítico** de todos.
```

```notes
4 = "Com a versão, o consumidor ignora evento velho que chega atrasado."
5 = "Event sourcing e CQRS (Command Query Responsibility Segregation, Separação de Responsabilidade entre Comando e Consulta) ficam com o mestre de transações distribuídas."
```

```panel
kind = "table"
title = "Três coisas chamadas \"evento\""
header = ["Estilo", "O que vai no evento", "Ganha", "Paga"]
rows = [
  ["Notificação", "tipo e id", "evento pequeno, dado fresco na fonte", "chamadas de volta; produtor precisa estar no ar"],
  ["Transferência de estado", "os dados que os consumidores usam", "consumidor autônomo e rápido", "cópias eventualmente consistentes; contrato mais largo"],
  ["Event sourcing", "cada fato, como fonte da verdade", "histórico completo, visões novas", "versionar eventos para sempre"],
]
```

## NotificacaoVsEstado.java

```java
import java.util.*;

public class NotificacaoVsEstado {
    // o serviço de cadastro, dono dos dados
    static class Cadastro {
        Map<String, String> cidades = new HashMap<>();
        boolean noAr = true;
        int chamadas = 0;

        String buscarPorApi(String id) {
            chamadas++; // como um GET /clientes/{id}
            if (!noAr) throw new IllegalStateException(
                "cadastro fora do ar");
            return cidades.get(id);
        }
    }

    record ClienteAlterado(String clienteId) {}
    record ClienteComDados(String clienteId,
                           String cidade) {}

    static Cadastro cad = new Cadastro();
    static Map<String, String> copia = new HashMap<>();

    static String porNotificacao(ClienteAlterado e) {
        try {
            return "recalcula frete para "
                + cad.buscarPorApi(e.clienteId());
        } catch (IllegalStateException ex) {
            return "FALHOU (" + ex.getMessage() + ")";
        }
    }

    static String porEstado(ClienteComDados e) {
        copia.put(e.clienteId(), e.cidade());
        return "recalcula frete para "
            + copia.get(e.clienteId()) + " (cópia local)";
    }

    public static void main(String[] args) {
        var out = System.out;
        cad.cidades.put("c-1", "Recife");
        for (int i = 0; i < 3; i++)
            porNotificacao(new ClienteAlterado("c-1"));
        out.println("chamadas de volta ao cadastro: "
            + cad.chamadas);

        cad.noAr = false;
        out.println("cadastro fora do ar:");
        out.println("  notificação: " + porNotificacao(
            new ClienteAlterado("c-2")));
        out.println("  estado: " + porEstado(
            new ClienteComDados("c-2", "Porto Alegre")));
    }
}
```

```output
chamadas de volta ao cadastro: 3
cadastro fora do ar:
  notificação: FALHOU (cadastro fora do ar)
  estado: recalcula frete para Porto Alegre (cópia local)
```

```notes
11 = "Como um GET no HTTP (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto): uma chamada de volta por evento, por consumidor."
19 = "Só os campos que o frete usa, não a tabela inteira."
```

```kotlin name=notificacao_vs_estado.kt
// o serviço de cadastro, dono dos dados
class Cadastro {
    val cidades = mutableMapOf<String, String>()
    var noAr = true
    var chamadas = 0
        private set

    fun buscarPorApi(id: String): String {
        chamadas++ // como um GET /clientes/{id}
        check(noAr) { "cadastro fora do ar" }
        return cidades.getValue(id)
    }
}

data class ClienteAlterado(val clienteId: String)
data class ClienteComDados(
    val clienteId: String,
    val cidade: String,
)

val cad = Cadastro()
val copia = mutableMapOf<String, String>()

fun porNotificacao(e: ClienteAlterado): String = try {
    "recalcula frete para ${cad.buscarPorApi(e.clienteId)}"
} catch (ex: IllegalStateException) {
    "FALHOU (${ex.message})"
}

fun porEstado(e: ClienteComDados): String {
    copia[e.clienteId] = e.cidade
    return "recalcula frete para " +
        "${copia[e.clienteId]} (cópia local)"
}

fun main() {
    cad.cidades["c-1"] = "Recife"
    repeat(3) { porNotificacao(ClienteAlterado("c-1")) }
    println("chamadas de volta ao cadastro: ${cad.chamadas}")

    cad.noAr = false
    println("cadastro fora do ar:")
    println("  notificação: " +
        porNotificacao(ClienteAlterado("c-2")))
    println("  estado: " + porEstado(
        ClienteComDados("c-2", "Porto Alegre")))
}
```

```output
chamadas de volta ao cadastro: 3
cadastro fora do ar:
  notificação: FALHOU (cadastro fora do ar)
  estado: recalcula frete para Porto Alegre (cópia local)
```

```notes
9 = "Como um GET no HTTP (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto): uma chamada de volta por evento, por consumidor."
18 = "Só os campos que o frete usa, não a tabela inteira."
```

```python name=notificacao_vs_estado.py
from dataclasses import dataclass


# o serviço de cadastro, dono dos dados
class Cadastro:
    def __init__(self) -> None:
        self.cidades: dict[str, str] = {}
        self.no_ar = True
        self.chamadas = 0

    def buscar_por_api(self, id_cliente: str) -> str | None:
        self.chamadas += 1  # como um GET /clientes/{id}
        if not self.no_ar:
            raise ConnectionError("cadastro fora do ar")
        return self.cidades.get(id_cliente)


@dataclass(frozen=True)
class ClienteAlterado:
    cliente_id: str


@dataclass(frozen=True)
class ClienteComDados:
    cliente_id: str
    cidade: str


cad = Cadastro()
copia: dict[str, str] = {}


def por_notificacao(e: ClienteAlterado) -> str:
    try:
        cidade = cad.buscar_por_api(e.cliente_id)
        return f"recalcula frete para {cidade}"
    except ConnectionError as ex:
        return f"FALHOU ({ex})"


def por_estado(e: ClienteComDados) -> str:
    copia[e.cliente_id] = e.cidade
    return (
        "recalcula frete para "
        f"{copia[e.cliente_id]} (cópia local)"
    )


cad.cidades["c-1"] = "Recife"
for _ in range(3):
    por_notificacao(ClienteAlterado("c-1"))
print(f"chamadas de volta ao cadastro: {cad.chamadas}")

cad.no_ar = False
print("cadastro fora do ar:")
print(
    "  notificação: "
    + por_notificacao(ClienteAlterado("c-2"))
)
print(
    "  estado: "
    + por_estado(ClienteComDados("c-2", "Porto Alegre"))
)
```

```output
chamadas de volta ao cadastro: 3
cadastro fora do ar:
  notificação: FALHOU (cadastro fora do ar)
  estado: recalcula frete para Porto Alegre (cópia local)
```

```notes
12 = "Como um GET no HTTP (Hypertext Transfer Protocol): uma chamada de volta por evento, por consumidor."
42 = "Só os campos que o frete usa, não a tabela inteira."
```


```go name=notificacao_vs_estado.go
package main

import (
	"errors"
	"fmt"
)

// o serviço de cadastro, dono do dado
type cadastro struct {
	cidades  map[string]string
	noAr     bool
	chamadas int
}

func (c *cadastro) buscarPorAPI(id string) (string, error) {
	c.chamadas++ // como um GET /clientes/{id}
	if !c.noAr {
		return "", errors.New("cadastro fora do ar")
	}
	return c.cidades[id], nil
}

type clienteAtualizado struct{ clienteID string }
type clienteComDados struct{ clienteID, cidade string }

var cad = &cadastro{cidades: map[string]string{}, noAr: true}
var copia = map[string]string{}

func porNotificacao(e clienteAtualizado) string {
	cidade, err := cad.buscarPorAPI(e.clienteID)
	if err != nil {
		return "FALHOU (" + err.Error() + ")"
	}
	return "recalcula o frete para " + cidade
}

func porEstado(e clienteComDados) string {
	copia[e.clienteID] = e.cidade
	return "recalcula o frete para " +
		copia[e.clienteID] + " (cópia local)"
}

func main() {
	cad.cidades["c-1"] = "Recife"
	for range 3 {
		porNotificacao(clienteAtualizado{"c-1"})
	}
	fmt.Println("chamadas de volta ao cadastro:", cad.chamadas)

	cad.noAr = false
	fmt.Println("cadastro fora do ar:")
	fmt.Println("  notificação:",
		porNotificacao(clienteAtualizado{"c-2"}))
	fmt.Println("  estado:",
		porEstado(clienteComDados{"c-2", "Porto Alegre"}))
}
```

```output
chamadas de volta ao cadastro: 3
cadastro fora do ar:
  notificação: FALHOU (cadastro fora do ar)
  estado: recalcula o frete para Porto Alegre (cópia local)
```

```notes
16 = "Como um GET em HTTP (Hypertext Transfer Protocol): uma chamada de volta por evento, por consumidor."
24 = "Só os campos que o frete usa, não a tabela inteira."
```

```typescript name=notificacao-vs-estado.ts
// o serviço de cadastro, dono dos dados
const cadastro = {
  cidades: new Map<string, string>(),
  noAr: true,
  chamadas: 0,
  buscarPorApi(id: string): string | undefined {
    this.chamadas++; // como um GET /clientes/{id}
    if (!this.noAr)
      throw new Error("cadastro fora do ar");
    return this.cidades.get(id);
  },
};

type ClienteAlterado = { clienteId: string };
type ClienteComDados =
  { clienteId: string; cidade: string };

const copia = new Map<string, string>();

function porNotificacao(e: ClienteAlterado) {
  try {
    return "recalcula frete para "
      + cadastro.buscarPorApi(e.clienteId);
  } catch (erro) {
    return `FALHOU (${(erro as Error).message})`;
  }
}

function porEstado(e: ClienteComDados) {
  copia.set(e.clienteId, e.cidade);
  return "recalcula frete para "
    + copia.get(e.clienteId) + " (cópia local)";
}

cadastro.cidades.set("c-1", "Recife");
for (let i = 0; i < 3; i++)
  porNotificacao({ clienteId: "c-1" });
console.log("chamadas de volta ao cadastro: "
  + cadastro.chamadas);

cadastro.noAr = false;
console.log("cadastro fora do ar:");
console.log("  notificação: "
  + porNotificacao({ clienteId: "c-2" }));
console.log("  estado: " + porEstado(
  { clienteId: "c-2", cidade: "Porto Alegre" }));
```

```output
chamadas de volta ao cadastro: 3
cadastro fora do ar:
  notificação: FALHOU (cadastro fora do ar)
  estado: recalcula frete para Porto Alegre (cópia local)
```

```notes
7 = "Como um GET no HTTP (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto): uma chamada de volta por evento, por consumidor."
30 = "Só os campos que o frete usa, não a tabela inteira."
```

```php name=notificacao_vs_estado.php
<?php
declare(strict_types=1);

// o serviço de cadastro, dono dos dados
final class Cadastro
{
    /** @var array<string, string> */
    public array $cidades = [];
    public bool $noAr = true;
    public int $chamadas = 0;

    public function buscarPorApi(string $id): string
    {
        $this->chamadas++; // como um GET /clientes/{id}
        if (!$this->noAr) {
            throw new RuntimeException('cadastro fora do ar');
        }
        return $this->cidades[$id];
    }
}

final readonly class ClienteAlterado
{
    public function __construct(public string $clienteId) {}
}

final readonly class ClienteComDados
{
    public function __construct(
        public string $clienteId,
        public string $cidade,
    ) {}
}

final class Frete
{
    /** @var array<string, string> */
    private array $copia = [];

    public function __construct(private Cadastro $cad) {}

    public function porNotificacao(ClienteAlterado $e): string
    {
        try {
            return 'recalcula frete para '
                . $this->cad->buscarPorApi($e->clienteId);
        } catch (RuntimeException $ex) {
            return "FALHOU ({$ex->getMessage()})";
        }
    }

    public function porEstado(ClienteComDados $e): string
    {
        $this->copia[$e->clienteId] = $e->cidade;
        return 'recalcula frete para '
            . $this->copia[$e->clienteId] . ' (cópia local)';
    }
}

$cad = new Cadastro();
$frete = new Frete($cad);
$cad->cidades['c-1'] = 'Recife';
for ($i = 0; $i < 3; $i++) {
    $frete->porNotificacao(new ClienteAlterado('c-1'));
}
echo "chamadas de volta ao cadastro: {$cad->chamadas}\n";

$cad->noAr = false;
echo "cadastro fora do ar:\n";
echo '  notificação: ', $frete->porNotificacao(
    new ClienteAlterado('c-2')), "\n";
echo '  estado: ', $frete->porEstado(
    new ClienteComDados('c-2', 'Porto Alegre')), "\n";
```

```output
chamadas de volta ao cadastro: 3
cadastro fora do ar:
  notificação: FALHOU (cadastro fora do ar)
  estado: recalcula frete para Porto Alegre (cópia local)
```

```notes
14 = "Como um GET no HTTP (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto): uma chamada de volta por evento, por consumidor."
31 = "Só os campos que o frete usa, não a tabela inteira."
```

## incidente-cadastro.log

{{quiz:c1-incident-1}}

# Repetido e fora de ordem

- O Kafka só garante ordem dentro de uma partição. A chave do evento é o id da entidade, para tudo de um pedido cair na mesma partição.
- Mesmo com a chave certa, o consumidor confere a versão ou a transição de estado: retry e reprocessamento trazem evento velho depois do novo.
- A entrega é pelo menos uma vez. Todo evento tem um id único, e o consumidor grava os ids processados na mesma transação do efeito.
- Gravar status é idempotente por natureza. Cobrar, gerar comissão e mandar e-mail não são.

## ideia.md

```md
# Repetido e fora de ordem
Cartas do mesmo dia chegam em dias diferentes, e "cancelei" pode chegar antes de "assinei". Por isso contrato tem número de protocolo.
- **Ordem só dentro da partição**, e a partição sai da chave. **Chave = id da entidade.**
- O consumidor **confere a versão ou a transição**, em vez de confiar na ordem.
- Entrega **pelo menos uma vez**: depois de um rebalance, o que não foi confirmado volta.
- Cada evento tem **id único**, gravado na **mesma transação** do efeito.
```

```notes
3 = "A regra da chave e a deduplicação em detalhe estão nos mestres de Kafka e de entrega garantida."
```

```panel
kind = "flow"
title = "A versão protege a cópia"
steps = [
  "evento v2 aplicado",
  "v1 reentregue",
  "cópia fica com v2",
]
```

## OrdemEIdempotencia.java

```java
import java.util.*;

public class OrdemEIdempotencia {
    record Evento(String id, String pedido,
                  String tipo) {}
    static final int PARTICOES = 3;
    // o status exigido antes de cada transição
    static final Map<String, String> ANTES = Map.of(
        "CRIADO", "-", "PAGO", "CRIADO",
        "ENVIADO", "PAGO");

    // a partição de número maior é lida primeiro:
    // consumidores andam em ritmos diferentes
    static List<Evento> ler(List<Evento> evs,
                            boolean chavePedido) {
        var parts = new ArrayList<List<Evento>>();
        for (int i = 0; i < PARTICOES; i++)
            parts.add(new ArrayList<>());
        for (Evento e : evs) {
            String chave = chavePedido
                ? e.pedido() : e.id();
            int p = Math.floorMod(chave.hashCode(),
                PARTICOES);
            parts.get(p).add(e);
        }
        var lidos = new ArrayList<Evento>();
        for (int p = PARTICOES - 1; p >= 0; p--)
            lidos.addAll(parts.get(p));
        return lidos;
    }

    static String aplicar(List<Evento> lidos,
                          boolean deduplicar) {
        String status = "-";
        int comissoes = 0, recusados = 0;
        Set<String> processados = new HashSet<>();
        for (Evento e : lidos) {
            if (deduplicar && !processados.add(e.id()))
                continue;
            String t = e.tipo();
            // repetir o status atual é aceito
            if (!ANTES.get(t).equals(status)
                    && !t.equals(status)) {
                recusados++;
                continue;
            }
            status = t;
            if (t.equals("PAGO")) comissoes++;
        }
        return "status = " + status + ", comissões = "
            + comissoes + ", recusados = " + recusados;
    }

    static String tipos(List<Evento> l) {
        return l.stream().map(Evento::tipo)
            .toList().toString();
    }

    public static void main(String[] args) {
        var out = System.out;
        var fluxo = List.of(
            new Evento("ev-1", "pedido-7", "CRIADO"),
            new Evento("ev-2", "pedido-7", "PAGO"),
            new Evento("ev-3", "pedido-7", "ENVIADO"));
        var errado = ler(fluxo, false);
        out.println("chave = id do evento: "
            + tipos(errado));
        out.println("  " + aplicar(errado, true));
        var certo = ler(fluxo, true);
        out.println("chave = id do pedido: "
            + tipos(certo));
        out.println("  " + aplicar(certo, true));

        // rebalance: o PAGO chega de novo
        var repetido = new ArrayList<>(certo);
        repetido.add(1, fluxo.get(1));
        out.println("PAGO duas vezes, sem deduplicar:");
        out.println("  " + aplicar(repetido, false));
        out.println("PAGO duas vezes, deduplicando:");
        out.println("  " + aplicar(repetido, true));
    }
}
```

```output
chave = id do evento: [PAGO, CRIADO, ENVIADO]
  status = CRIADO, comissões = 0, recusados = 2
chave = id do pedido: [CRIADO, PAGO, ENVIADO]
  status = ENVIADO, comissões = 1, recusados = 0
PAGO duas vezes, sem deduplicar:
  status = ENVIADO, comissões = 2, recusados = 0
PAGO duas vezes, deduplicando:
  status = ENVIADO, comissões = 1, recusados = 0
```

```notes
20 = "A chave errada: o id do evento espalha o mesmo pedido por partições. Publicar sem chave dá no mesmo."
36 = "Em produção: tabela com chave única, na mesma transação da comissão. Um Set em memória some no restart."
```

```kotlin name=ordem_e_idempotencia.kt
data class Evento(
    val id: String, val pedido: String, val tipo: String)

const val PARTICOES = 3
// o status exigido antes de cada transição
val ANTES = mapOf(
    "CRIADO" to "-", "PAGO" to "CRIADO",
    "ENVIADO" to "PAGO")

// a partição de número maior é lida primeiro:
// consumidores andam em ritmos diferentes
fun ler(evs: List<Evento>, chavePedido: Boolean) =
    evs.groupBy {
        val chave = if (chavePedido) it.pedido else it.id
        chave.hashCode().mod(PARTICOES)
    }.toSortedMap(reverseOrder()).values.flatten()

fun aplicar(
    lidos: List<Evento>, deduplicar: Boolean,
): String {
    var status = "-"
    var comissoes = 0
    var recusados = 0
    val processados = mutableSetOf<String>()
    for (e in lidos) {
        if (deduplicar && !processados.add(e.id)) continue
        val t = e.tipo
        // repetir o status atual é aceito
        if (ANTES[t] != status && t != status) {
            recusados++
            continue
        }
        status = t
        if (t == "PAGO") comissoes++
    }
    return "status = $status, comissões = " +
        "$comissoes, recusados = $recusados"
}

fun tipos(l: List<Evento>) = l.map { it.tipo }

fun main() {
    val fluxo = listOf(
        Evento("ev-1", "pedido-7", "CRIADO"),
        Evento("ev-2", "pedido-7", "PAGO"),
        Evento("ev-3", "pedido-7", "ENVIADO"))
    val errado = ler(fluxo, chavePedido = false)
    println("chave = id do evento: ${tipos(errado)}")
    println("  " + aplicar(errado, true))
    val certo = ler(fluxo, chavePedido = true)
    println("chave = id do pedido: ${tipos(certo)}")
    println("  " + aplicar(certo, true))

    // rebalance: o PAGO chega de novo
    val repetido = certo.toMutableList()
    repetido.add(1, fluxo[1])
    println("PAGO duas vezes, sem deduplicar:")
    println("  " + aplicar(repetido, false))
    println("PAGO duas vezes, deduplicando:")
    println("  " + aplicar(repetido, true))
}
```

```output
chave = id do evento: [PAGO, CRIADO, ENVIADO]
  status = CRIADO, comissões = 0, recusados = 2
chave = id do pedido: [CRIADO, PAGO, ENVIADO]
  status = ENVIADO, comissões = 1, recusados = 0
PAGO duas vezes, sem deduplicar:
  status = ENVIADO, comissões = 2, recusados = 0
PAGO duas vezes, deduplicando:
  status = ENVIADO, comissões = 1, recusados = 0
```

```notes
14 = "A chave errada: o id do evento espalha o mesmo pedido por partições. Publicar sem chave dá no mesmo."
24 = "Em produção: tabela com chave única, na mesma transação da comissão. Um Set em memória some no restart."
```

```python name=ordem_e_idempotencia.py
import zlib
from dataclasses import dataclass


@dataclass(frozen=True)
class Evento:
    id: str
    pedido: str
    tipo: str


PARTICOES = 3
# o status exigido antes de cada transição
ANTES = {
    "CRIADO": "-",
    "PAGO": "CRIADO",
    "ENVIADO": "PAGO",
}


# a partição de número maior é lida primeiro:
# consumidores andam em ritmos diferentes
def ler(
    evs: list[Evento], chave_pedido: bool
) -> list[Evento]:
    partes: list[list[Evento]] = [
        [] for _ in range(PARTICOES)
    ]
    for e in evs:
        chave = e.pedido if chave_pedido else e.id
        p = zlib.crc32(chave.encode()) % PARTICOES
        partes[p].append(e)
    return [e for parte in reversed(partes) for e in parte]


def aplicar(lidos: list[Evento], deduplicar: bool) -> str:
    status = "-"
    comissoes = recusados = 0
    processados: set[str] = set()
    for e in lidos:
        if deduplicar:
            if e.id in processados:
                continue
            processados.add(e.id)
        t = e.tipo
        # repetir o status atual é aceito
        if ANTES[t] != status and t != status:
            recusados += 1
            continue
        status = t
        if t == "PAGO":
            comissoes += 1
    return (
        f"status = {status}, comissões = {comissoes}, "
        f"recusados = {recusados}"
    )


def tipos(evs: list[Evento]) -> list[str]:
    return [e.tipo for e in evs]


stream = [
    Evento("ev-1", "pedido-7", "CRIADO"),
    Evento("ev-2", "pedido-7", "PAGO"),
    Evento("ev-3", "pedido-7", "ENVIADO"),
]
errado = ler(stream, False)
print(f"chave = id do evento: {tipos(errado)}")
print("  " + aplicar(errado, True))
certo = ler(stream, True)
print(f"chave = id do pedido: {tipos(certo)}")
print("  " + aplicar(certo, True))

# rebalance: o PAGO chega de novo
repetido = list(certo)
repetido.insert(1, stream[1])
print("PAGO duas vezes, sem deduplicar:")
print("  " + aplicar(repetido, False))
print("PAGO duas vezes, deduplicando:")
print("  " + aplicar(repetido, True))
```

```output
chave = id do evento: ['PAGO', 'CRIADO', 'ENVIADO']
  status = CRIADO, comissões = 0, recusados = 2
chave = id do pedido: ['CRIADO', 'PAGO', 'ENVIADO']
  status = ENVIADO, comissões = 1, recusados = 0
PAGO duas vezes, sem deduplicar:
  status = ENVIADO, comissões = 2, recusados = 0
PAGO duas vezes, deduplicando:
  status = ENVIADO, comissões = 1, recusados = 0
```

```notes
30 = "A chave errada: o id do evento espalha o mesmo pedido entre partições. Sem chave, o produtor também espalha os registros."
31 = "`crc32` em vez de `hash()`: o `hash()` de uma string muda de um processo para outro."
39 = "Em produção: tabela com chave única, na mesma transação da comissão. Um Set em memória some no restart."
```


```go name=ordem_e_idempotencia.go
package main

import (
	"fmt"
	"slices"
)

type evento struct{ id, pedido, tipo string }

const particoes = 3

// o status exigido antes de cada transição
var antes = map[string]string{
	"CRIADO": "-", "PAGO": "CRIADO", "ENVIADO": "PAGO",
}

// um hash simples e estável da chave
func hash(s string) (h uint32) {
	for _, b := range []byte(s) {
		h = 31*h + uint32(b)
	}
	return h
}

// a partição de número maior é lida primeiro:
// consumidores andam em ritmos diferentes
func ler(evs []evento, chaveDoPedido bool) []evento {
	var partes [particoes][]evento
	for _, e := range evs {
		chave := e.id
		if chaveDoPedido {
			chave = e.pedido
		}
		p := hash(chave) % particoes
		partes[p] = append(partes[p], e)
	}
	var consumidos []evento
	for _, p := range slices.Backward(partes[:]) {
		consumidos = append(consumidos, p...)
	}
	return consumidos
}

func aplicar(consumidos []evento, deduplica bool) string {
	status := "-"
	comissoes, recusados := 0, 0
	vistos := map[string]bool{}
	for _, e := range consumidos {
		if deduplica && vistos[e.id] {
			continue
		}
		vistos[e.id] = true
		// repetir o status atual é aceito
		if antes[e.tipo] != status && e.tipo != status {
			recusados++
			continue
		}
		status = e.tipo
		if e.tipo == "PAGO" {
			comissoes++
		}
	}
	return fmt.Sprintf("status = %s, comissões = %d, recusados = %d",
		status, comissoes, recusados)
}

func tipos(evs []evento) (saida []string) {
	for _, e := range evs {
		saida = append(saida, e.tipo)
	}
	return saida
}

func main() {
	fluxo := []evento{
		{"ev-1", "pedido-7", "CRIADO"},
		{"ev-2", "pedido-7", "PAGO"},
		{"ev-3", "pedido-7", "ENVIADO"},
	}
	errado := ler(fluxo, false)
	fmt.Println("chave = id do evento:", tipos(errado))
	fmt.Println(" ", aplicar(errado, true))
	certo := ler(fluxo, true)
	fmt.Println("chave = id do pedido:", tipos(certo))
	fmt.Println(" ", aplicar(certo, true))

	// rebalance: o PAGO chega de novo
	repetidos := slices.Insert(slices.Clone(certo), 1, fluxo[1])
	fmt.Println("PAGO duas vezes, sem deduplicar:")
	fmt.Println(" ", aplicar(repetidos, false))
	fmt.Println("PAGO duas vezes, deduplicando:")
	fmt.Println(" ", aplicar(repetidos, true))
}
```

```output
chave = id do evento: [PAGO CRIADO ENVIADO]
  status = CRIADO, comissões = 0, recusados = 2
chave = id do pedido: [CRIADO PAGO ENVIADO]
  status = ENVIADO, comissões = 1, recusados = 0
PAGO duas vezes, sem deduplicar:
  status = ENVIADO, comissões = 2, recusados = 0
PAGO duas vezes, deduplicando:
  status = ENVIADO, comissões = 1, recusados = 0
```

```notes
30 = "A chave errada: o id do evento espalha o mesmo pedido pelas partições. Publicar sem chave dá no mesmo."
52 = "Em produção: tabela com chave única, na mesma transação da comissão. Um map em memória some ao reiniciar."
```

```typescript name=ordem-e-idempotencia.ts
type Evento = { id: string; pedido: string; tipo: string };
const PARTICOES = 3;
// o status exigido antes de cada transição
const ANTES: Record<string, string> = {
  CRIADO: "-", PAGO: "CRIADO", ENVIADO: "PAGO",
};

// mesma chave, mesmo hash, mesma partição
function particaoDe(chave: string) {
  let hash = 0;
  for (const letra of chave)
    hash = (Math.imul(31, hash) + letra.charCodeAt(0)) | 0;
  return ((hash % PARTICOES) + PARTICOES) % PARTICOES;
}

// a partição de número maior é lida primeiro:
// consumidores andam em ritmos diferentes
function ler(eventos: Evento[], chavePedido: boolean) {
  const partes = Array.from(
    { length: PARTICOES }, (): Evento[] => []);
  for (const e of eventos) {
    const chave = chavePedido
      ? e.pedido : e.id;
    partes[particaoDe(chave)].push(e);
  }
  return partes.reverse().flat();
}

function aplicar(lidos: Evento[], deduplicar: boolean) {
  let status = "-";
  let comissoes = 0, recusados = 0;
  const processados = new Set<string>();
  for (const e of lidos) {
    if (deduplicar && processados.has(e.id)) continue;
    processados.add(e.id);
    const t = e.tipo;
    // repetir o status atual é aceito
    if (ANTES[t] !== status && t !== status) {
      recusados++;
      continue;
    }
    status = t;
    if (t === "PAGO") comissoes++;
  }
  return `status = ${status}, comissões = `
    + `${comissoes}, recusados = ${recusados}`;
}

const tipos = (eventos: Evento[]) =>
  `[${eventos.map((e) => e.tipo).join(", ")}]`;

const fluxo: Evento[] = [
  { id: "ev-1", pedido: "pedido-7", tipo: "CRIADO" },
  { id: "ev-2", pedido: "pedido-7", tipo: "PAGO" },
  { id: "ev-3", pedido: "pedido-7", tipo: "ENVIADO" },
];
const errado = ler(fluxo, false);
console.log(`chave = id do evento: ${tipos(errado)}`);
console.log(`  ${aplicar(errado, true)}`);
const certo = ler(fluxo, true);
console.log(`chave = id do pedido: ${tipos(certo)}`);
console.log(`  ${aplicar(certo, true)}`);

// rebalance: o PAGO chega de novo
const repetido = certo.toSpliced(1, 0, fluxo[1]);
console.log("PAGO duas vezes, sem deduplicar:");
console.log(`  ${aplicar(repetido, false)}`);
console.log("PAGO duas vezes, deduplicando:");
console.log(`  ${aplicar(repetido, true)}`);
```

```output
chave = id do evento: [PAGO, CRIADO, ENVIADO]
  status = CRIADO, comissões = 0, recusados = 2
chave = id do pedido: [CRIADO, PAGO, ENVIADO]
  status = ENVIADO, comissões = 1, recusados = 0
PAGO duas vezes, sem deduplicar:
  status = ENVIADO, comissões = 2, recusados = 0
PAGO duas vezes, deduplicando:
  status = ENVIADO, comissões = 1, recusados = 0
```

```notes
22 = "A chave errada: o id do evento espalha o mesmo pedido por partições. Publicar sem chave dá no mesmo."
32 = "Em produção: tabela com chave única, na mesma transação da comissão. Um Set em memória some no restart."
```

```php name=ordem_e_idempotencia.php
<?php
declare(strict_types=1);

final readonly class Evento
{
    public function __construct(
        public string $id,
        public string $pedido,
        public string $tipo,
    ) {}
}

const PARTICOES = 3;
// o status exigido antes de cada transição
const ANTES = [
    'CRIADO' => '-', 'PAGO' => 'CRIADO', 'ENVIADO' => 'PAGO',
];

// a partição de número maior é lida primeiro:
// consumidores andam em ritmos diferentes
/**
 * @param list<Evento> $eventos
 * @return list<Evento>
 */
function ler(array $eventos, bool $chavePedido): array
{
    $parts = array_fill(0, PARTICOES, []);
    foreach ($eventos as $e) {
        $chave = $chavePedido ? $e->pedido : $e->id;
        $parts[crc32($chave) % PARTICOES][] = $e;
    }
    return array_merge(...array_reverse($parts));
}

/** @param list<Evento> $lidos */
function aplicar(array $lidos, bool $deduplicar): string
{
    $status = '-';
    $comissoes = 0;
    $recusados = 0;
    $processados = [];
    foreach ($lidos as $e) {
        if ($deduplicar && isset($processados[$e->id])) {
            continue;
        }
        $processados[$e->id] = true;
        $t = $e->tipo;
        // repetir o status atual é aceito
        if (ANTES[$t] !== $status && $t !== $status) {
            $recusados++;
            continue;
        }
        $status = $t;
        if ($t === 'PAGO') {
            $comissoes++;
        }
    }
    return "status = $status, comissões = $comissoes, "
        . "recusados = $recusados";
}

/** @param list<Evento> $eventos */
function tipos(array $eventos): string
{
    return '[' . implode(', ', array_column($eventos, 'tipo')) . ']';
}

$fluxo = [
    new Evento('ev-1', 'pedido-7', 'CRIADO'),
    new Evento('ev-2', 'pedido-7', 'PAGO'),
    new Evento('ev-3', 'pedido-7', 'ENVIADO'),
];
$errado = ler($fluxo, false);
echo 'chave = id do evento: ', tipos($errado), "\n";
echo '  ', aplicar($errado, true), "\n";
$certo = ler($fluxo, true);
echo 'chave = id do pedido: ', tipos($certo), "\n";
echo '  ', aplicar($certo, true), "\n";

// rebalance: o PAGO chega de novo
$repetido = $certo;
array_splice($repetido, 1, 0, [$fluxo[1]]);
echo "PAGO duas vezes, sem deduplicar:\n";
echo '  ', aplicar($repetido, false), "\n";
echo "PAGO duas vezes, deduplicando:\n";
echo '  ', aplicar($repetido, true), "\n";
```

```output
chave = id do evento: [PAGO, CRIADO, ENVIADO]
  status = CRIADO, comissões = 0, recusados = 2
chave = id do pedido: [CRIADO, PAGO, ENVIADO]
  status = ENVIADO, comissões = 1, recusados = 0
PAGO duas vezes, sem deduplicar:
  status = ENVIADO, comissões = 2, recusados = 0
PAGO duas vezes, deduplicando:
  status = ENVIADO, comissões = 1, recusados = 0
```

```notes
29 = "A chave errada: o id do evento espalha o mesmo pedido por partições. Publicar sem chave dá no mesmo."
46 = "Em produção: tabela com chave única, na mesma transação da comissão. Um array em memória some quando o processo termina."
```

## armadilha.java

{{quiz:c2-trap-1}}

# O evento é um contrato

- Evento de domínio é interno; evento de integração é contrato público, lido por outros times. Nunca publico a classe interna.
- Mensagens antigas são relidas: o schema registry recusa a versão que fere a regra do tópico.
- BACKWARD, o padrão, protege o consumidor novo lendo dado velho: campo novo pede padrão, mas remover passa. Se produtores removem campos, FORWARD ou FULL.
- Registro o schema no CI, para o incompatível quebrar o build. Mudança sem compatibilidade vira versão nova, em paralelo.
- O dono do schema é o produtor, dono do fato. Consumidor não molda o evento.

## ideia.md

```md
# O evento é um contrato
- **Evento de domínio** é interno e muda com o código. **Evento de integração** vai para o broker: é **contrato público**.
- Mensagens antigas ficam no tópico e são relidas. O **schema registry** recusa a versão que fere a regra.
- Campo novo entra **com padrão**. Renomear é adicionar o novo e aposentar o velho.
- Outro tipo ou outro significado: **versão nova do evento, em paralelo**.
```

```notes
2 = "Entidade do banco também é interna: segue a refatoração."
3 = "Tópico com retenção longa: use a variante _TRANSITIVE, que confere contra todas as versões."
```

```panel
kind = "table"
title = "Os modos de compatibilidade"
header = ["Modo", "Garante", "Quem atualiza primeiro"]
rows = [
  ["BACKWARD (padrão)", "leitor novo lê dado velho", "consumidores"],
  ["FORWARD", "leitor velho lê dado novo", "produtores"],
  ["FULL", "os dois sentidos", "qualquer ordem"],
]
```

## Compat.java

```java
import java.util.*;

public class Compat {
    // schema: campo -> tem valor padrão?
    static boolean le(Map<String, Boolean> leitor,
                      Map<String, Boolean> dado) {
        for (var c : leitor.entrySet())
            if (!dado.containsKey(c.getKey())
                    && !c.getValue()) return false;
        return true;
    }

    static String checar(String modo,
            Map<String, Boolean> velho,
            Map<String, Boolean> novo) {
        boolean ok = switch (modo) {
            // leitor novo, dado velho
            case "BACKWARD" -> le(novo, velho);
            // leitor velho, dado novo
            case "FORWARD" -> le(velho, novo);
            default -> le(novo, velho)
                && le(velho, novo); // FULL
        };
        return ok ? "aceito" : "recusado";
    }

    public static void main(String[] a) {
        var out = System.out;
        var v1 = Map.of("pedidoId", false,
            "cupom", false);
        var comPadrao = Map.of("pedidoId", false,
            "cupom", false, "canal", true);
        var semPadrao = Map.of("pedidoId", false,
            "cupom", false, "canal", false);
        var semCupom = Map.of("pedidoId", false);

        out.println("BACKWARD + canal com padrão: "
            + checar("BACKWARD", v1, comPadrao));
        out.println("BACKWARD + canal sem padrão: "
            + checar("BACKWARD", v1, semPadrao));
        out.println("BACKWARD + remover cupom: "
            + checar("BACKWARD", v1, semCupom)
            + (le(v1, semCupom) ? ""
                : " (consumidor antigo quebra)"));
        out.println("FORWARD + remover cupom"
            + " sem padrão: "
            + checar("FORWARD", v1, semCupom));
    }
}
```

```output
BACKWARD + canal com padrão: aceito
BACKWARD + canal sem padrão: recusado
BACKWARD + remover cupom: aceito (consumidor antigo quebra)
FORWARD + remover cupom sem padrão: recusado
```

```notes
4 = "Simplificado: o registry real também confere tipos."
13 = "Rode a checagem no CI (Continuous Integration, Integração Contínua), com `auto.register.schemas: false` na aplicação: o incompatível quebra o build."
```

```kotlin name=compat.kt
// schema: campo -> tem valor padrão?
typealias Schema = Map<String, Boolean>

fun le(leitor: Schema, dado: Schema) = leitor.all {
    (campo, padrao) -> campo in dado || padrao
}

fun checar(modo: String, velho: Schema, novo: Schema): String {
    val ok = when (modo) {
        // leitor novo, dado velho
        "BACKWARD" -> le(novo, velho)
        // leitor velho, dado novo
        "FORWARD" -> le(velho, novo)
        else -> le(novo, velho) && le(velho, novo) // FULL
    }
    return if (ok) "aceito" else "recusado"
}

fun main() {
    val v1 = mapOf("pedidoId" to false, "cupom" to false)
    val comPadrao = v1 + ("canal" to true)
    val semPadrao = v1 + ("canal" to false)
    val semCupom = v1 - "cupom"

    println("BACKWARD + canal com padrão: " +
        checar("BACKWARD", v1, comPadrao))
    println("BACKWARD + canal sem padrão: " +
        checar("BACKWARD", v1, semPadrao))
    val quebra = if (le(v1, semCupom)) ""
        else " (consumidor antigo quebra)"
    println("BACKWARD + remover cupom: " +
        checar("BACKWARD", v1, semCupom) + quebra)
    println("FORWARD + remover cupom sem padrão: " +
        checar("FORWARD", v1, semCupom))
}
```

```output
BACKWARD + canal com padrão: aceito
BACKWARD + canal sem padrão: recusado
BACKWARD + remover cupom: aceito (consumidor antigo quebra)
FORWARD + remover cupom sem padrão: recusado
```

```notes
4 = "Simplificado: o registry real também confere tipos."
8 = "Rode a checagem no CI (Continuous Integration, Integração Contínua), com `auto.register.schemas: false` na aplicação: o incompatível quebra o build."
```

```python name=compat.py
# schema: campo -> tem valor padrão?
def le(
    leitor: dict[str, bool], dado: dict[str, bool]
) -> bool:
    return all(
        f in dado or padrao
        for f, padrao in leitor.items()
    )


def checar(
    modo: str, velho: dict[str, bool], novo: dict[str, bool]
) -> str:
    match modo:
        case "BACKWARD":  # leitor novo, dado velho
            ok = le(novo, velho)
        case "FORWARD":  # leitor velho, dado novo
            ok = le(velho, novo)
        case _:  # FULL
            ok = le(novo, velho) and le(velho, novo)
    return "aceito" if ok else "recusado"


v1 = {"pedidoId": False, "cupom": False}
com_padrao = {**v1, "canal": True}
sem_padrao = {**v1, "canal": False}
sem_cupom = {"pedidoId": False}

print(
    "BACKWARD + canal com padrão: "
    + checar("BACKWARD", v1, com_padrao)
)
print(
    "BACKWARD + canal sem padrão: "
    + checar("BACKWARD", v1, sem_padrao)
)
print(
    "BACKWARD + remover cupom: "
    + checar("BACKWARD", v1, sem_cupom)
    + (
        ""
        if le(v1, sem_cupom)
        else " (consumidor antigo quebra)"
    )
)
print(
    "FORWARD + remover cupom sem padrão: "
    + checar("FORWARD", v1, sem_cupom)
)
```

```output
BACKWARD + canal com padrão: aceito
BACKWARD + canal sem padrão: recusado
BACKWARD + remover cupom: aceito (consumidor antigo quebra)
FORWARD + remover cupom sem padrão: recusado
```

```notes
2 = "Simplificado: o registry real também confere tipos."
11 = "Rode a checagem no CI (Continuous Integration, Integração Contínua), com `auto.register.schemas: false` na aplicação: o incompatível quebra o build."
```


```go name=compat.go
package main

import "fmt"

// esquema: campo -> tem valor padrão?
type esquema map[string]bool

func le(leitor, dado esquema) bool {
	for campo, temPadrao := range leitor {
		if _, achou := dado[campo]; !achou && !temPadrao {
			return false
		}
	}
	return true
}

func conferir(modo string, velho, novo esquema) string {
	var ok bool
	switch modo {
	case "BACKWARD": // leitor novo, dado velho
		ok = le(novo, velho)
	case "FORWARD": // leitor velho, dado novo
		ok = le(velho, novo)
	default: // FULL
		ok = le(novo, velho) && le(velho, novo)
	}
	if ok {
		return "aceito"
	}
	return "recusado"
}

func main() {
	v1 := esquema{"pedidoId": false, "cupom": false}
	comPadrao := esquema{"pedidoId": false, "cupom": false,
		"canal": true}
	semPadrao := esquema{"pedidoId": false, "cupom": false,
		"canal": false}
	semCupom := esquema{"pedidoId": false}

	fmt.Println("BACKWARD + canal com padrão:",
		conferir("BACKWARD", v1, comPadrao))
	fmt.Println("BACKWARD + canal sem padrão:",
		conferir("BACKWARD", v1, semPadrao))
	aviso := ""
	if !le(v1, semCupom) {
		aviso = " (consumidor velho quebra)"
	}
	fmt.Println("BACKWARD + remover cupom:",
		conferir("BACKWARD", v1, semCupom)+aviso)
	fmt.Println("FORWARD + remover cupom sem padrão:",
		conferir("FORWARD", v1, semCupom))
}
```

```output
BACKWARD + canal com padrão: aceito
BACKWARD + canal sem padrão: recusado
BACKWARD + remover cupom: aceito (consumidor velho quebra)
FORWARD + remover cupom sem padrão: recusado
```

```notes
6 = "Simplificado: o registry real também confere tipos."
17 = "Rode no CI (Continuous Integration), com o registro automático de esquema desligado na aplicação: incompatível quebra o build."
```

```typescript name=compat.ts
// schema: campo -> tem valor padrão?
// simplificado: os tipos ficam de fora
type Schema = Record<string, boolean>;

const le = (leitor: Schema, dado: Schema) =>
  Object.entries(leitor).every(
    ([campo, temPadrao]) => campo in dado || temPadrao);

type Modo = "BACKWARD" | "FORWARD" | "FULL";

function checar(modo: Modo, velho: Schema, novo: Schema) {
  const ok = {
    // leitor novo, dado velho
    BACKWARD: le(novo, velho),
    // leitor velho, dado novo
    FORWARD: le(velho, novo),
    FULL: le(novo, velho) && le(velho, novo),
  }[modo];
  return ok ? "aceito" : "recusado";
}

const v1 = { pedidoId: false, cupom: false };
const comPadrao = { ...v1, canal: true };
const semPadrao = { ...v1, canal: false };
const semCupom = { pedidoId: false };

console.log("BACKWARD + canal com padrão: "
  + checar("BACKWARD", v1, comPadrao));
console.log("BACKWARD + canal sem padrão: "
  + checar("BACKWARD", v1, semPadrao));
console.log("BACKWARD + remover cupom: "
  + checar("BACKWARD", v1, semCupom)
  + (le(v1, semCupom) ? ""
    : " (consumidor antigo quebra)"));
console.log("FORWARD + remover cupom"
  + " sem padrão: "
  + checar("FORWARD", v1, semCupom));
```

```output
BACKWARD + canal com padrão: aceito
BACKWARD + canal sem padrão: recusado
BACKWARD + remover cupom: aceito (consumidor antigo quebra)
FORWARD + remover cupom sem padrão: recusado
```

```notes
3 = "Simplificado: o registry real também confere tipos."
11 = "Rode a checagem no CI (Continuous Integration, Integração Contínua), sem autorregistro de schema: o incompatível quebra o build."
```

```php name=compat.php
<?php
declare(strict_types=1);

// schema: campo -> tem valor padrão?
/**
 * @param array<string, bool> $leitor
 * @param array<string, bool> $dado
 */
function le(array $leitor, array $dado): bool
{
    foreach ($leitor as $campo => $temPadrao) {
        if (!array_key_exists($campo, $dado) && !$temPadrao) {
            return false;
        }
    }
    return true;
}

/**
 * @param array<string, bool> $velho
 * @param array<string, bool> $novo
 */
function checar(string $modo, array $velho, array $novo): string
{
    $ok = match ($modo) {
        // leitor novo, dado velho
        'BACKWARD' => le($novo, $velho),
        // leitor velho, dado novo
        'FORWARD' => le($velho, $novo),
        default => le($novo, $velho)
            && le($velho, $novo), // FULL
    };
    return $ok ? 'aceito' : 'recusado';
}

$v1 = ['pedidoId' => false, 'cupom' => false];
$comPadrao = $v1 + ['canal' => true];
$semPadrao = $v1 + ['canal' => false];
$semCupom = ['pedidoId' => false];

echo 'BACKWARD + canal com padrão: ',
    checar('BACKWARD', $v1, $comPadrao), "\n";
echo 'BACKWARD + canal sem padrão: ',
    checar('BACKWARD', $v1, $semPadrao), "\n";
echo 'BACKWARD + remover cupom: ',
    checar('BACKWARD', $v1, $semCupom),
    le($v1, $semCupom) ? '' : ' (consumidor antigo quebra)', "\n";
echo 'FORWARD + remover cupom sem padrão: ',
    checar('FORWARD', $v1, $semCupom), "\n";
```

```output
BACKWARD + canal com padrão: aceito
BACKWARD + canal sem padrão: recusado
BACKWARD + remover cupom: aceito (consumidor antigo quebra)
FORWARD + remover cupom sem padrão: recusado
```

```notes
9 = "Simplificado: o registry real também confere tipos."
23 = "Rode a checagem no CI (Continuous Integration, Integração Contínua), com o registro automático de schemas desligado na aplicação: o incompatível quebra o build."
```

## incidente-cupom.log

{{quiz:c3-incident-1}}

# Coreografia ou orquestração

- Na coreografia, cada serviço publica o que fez e assina o que interessa. Um passo novo que só reage é um consumidor novo, sem mexer em ninguém.
- O preço: o fluxo não está escrito em lugar nenhum, a falha é silenciosa (só aparece como lag) e ninguém diz em que passo está o cliente 123.
- Na orquestração, um componente manda comandos e guarda estado, timeout e retry por instância. O preço: ele conhece todos os participantes.
- Orquestração para processo com dono claro e passos dependentes; eventos para avisar o resto da empresa. E um id de correlação em todo evento.

## ideia.md

```md
# Coreografia ou orquestração
Na quadrilha de festa junina, cada um reage à música e ninguém manda. Na obra, o mestre de obras diz quem entra e quando.
- **Coreografia**: cada serviço publica o que fez e assina o que interessa. Passo novo que só reage = consumidor novo.
- O preço: o fluxo **não está escrito em lugar nenhum**, e a falha é silenciosa.
- **Orquestração**: um componente manda comandos e guarda **estado, timeout e retry** por instância. O preço: conhece todos.
- Na prática, misture: orquestração no processo com dono claro, eventos para avisar o resto da empresa.
```

```notes
5 = "Saga e compensação ficam com o mestre de transações distribuídas. Aqui o foco é visibilidade e dono do fluxo."
```

```panel
kind = "table"
title = "Lado a lado"
header = ["", "Coreografia", "Orquestração"]
rows = [
  ["Onde o fluxo está escrito", "espalhado nas assinaturas", "no orquestrador"],
  ["Quem percebe a falha", "o alerta de lag, se existir", "o orquestrador, no timeout"],
  ["Incluir um passo", "só o consumidor novo", "o serviço novo e o orquestrador"],
  ["Quem conhece quem", "cada um, o evento anterior", "o orquestrador conhece todos"],
]
```

## Onboarding.java

```java
import java.util.*;

public class Onboarding {
    static Set<String> foraDoAr = Set.of("antifraude");

    // coreografia: serviço -> evento que assina
    static Map<String, String> assina = Map.of(
        "antifraude", "ClienteCadastrado",
        "contas", "ClienteAprovado",
        "boas-vindas", "ContaAberta");
    static Map<String, List<String>> filas =
        new TreeMap<>();
    static int erros = 0;

    static void publicar(String evento, String corr) {
        // o broker aceita: quem publica não vê erro
        for (var s : assina.entrySet())
            if (s.getValue().equals(evento)
                    && foraDoAr.contains(s.getKey()))
                filas.computeIfAbsent(s.getKey(),
                    k -> new ArrayList<>())
                    .add(evento + " " + corr);
    }

    // orquestração: o fluxo escrito num lugar só
    static List<String> passos = List.of(
        "antifraude", "contas", "boas-vindas");

    static String orquestrar(String cliente) {
        for (String p : passos)
            if (foraDoAr.contains(p))
                return cliente + " parado em " + p
                    + ": timeout 30 s, retry 1/3";
        return cliente + " concluído";
    }

    static <V> Set<String> mudou(Map<String, V> a,
                                 Map<String, V> d) {
        var s = new TreeSet<String>();
        for (var k : d.keySet())
            if (!d.get(k).equals(a.get(k))) s.add(k);
        return s;
    }

    public static void main(String[] x) {
        var out = System.out;
        publicar("ClienteCadastrado", "onb-123");
        out.println("coreografia:");
        out.println("  erros vistos: " + erros);
        out.println("  onde está o 123? ninguém sabe");
        out.println("  fila: " + filas);
        out.println("orquestração:");
        out.println("  " + orquestrar("123"));

        var cor = new TreeMap<>(assina);
        cor.put("crm", "ClienteAprovado");
        var orq = Map.of("orquestrador", passos);
        var orq2 = Map.of(
            "orquestrador", List.of("antifraude",
                "crm", "contas", "boas-vindas"),
            "crm", List.of("CriarLead"));
        out.println("incluir o CRM, quem muda:");
        out.println("  coreografia: "
            + mudou(assina, cor));
        out.println("  orquestração: "
            + mudou(orq, orq2));
    }
}
```

```output
coreografia:
  erros vistos: 0
  onde está o 123? ninguém sabe
  fila: {antifraude=[ClienteCadastrado onb-123]}
orquestração:
  123 parado em antifraude: timeout 30 s, retry 1/3
incluir o CRM, quem muda:
  coreografia: [crm]
  orquestração: [crm, orquestrador]
```

```notes
47 = "O id de correlação vai em todo evento: é ele que deixa o trace atravessar o broker."
51 = "Ninguém recebe erro: a mensagem só espera. O sinal é o consumer lag, se houver alerta."
56 = "CRM (Customer Relationship Management, Gestão de Relacionamento com o Cliente): o passo novo cria o lead quando o cliente é aprovado."
```

```kotlin name=onboarding.kt
val foraDoAr = setOf("antifraude")

// coreografia: serviço -> evento que assina
val assina = mapOf(
    "antifraude" to "ClienteCadastrado",
    "contas" to "ClienteAprovado",
    "boas-vindas" to "ContaAberta")
val filas = sortedMapOf<String, MutableList<String>>()
var erros = 0

fun publicar(evento: String, corr: String) {
    // o broker aceita: quem publica não vê erro
    assina.filter { (s, e) -> e == evento && s in foraDoAr }
        .keys.forEach {
            filas.getOrPut(it) { mutableListOf() }
                .add("$evento $corr")
        }
}

// orquestração: o fluxo escrito num lugar só
val passos = listOf("antifraude", "contas", "boas-vindas")

fun orquestrar(cliente: String): String {
    val p = passos.firstOrNull { it in foraDoAr }
        ?: return "$cliente concluído"
    return "$cliente parado em $p: timeout 30 s, retry 1/3"
}

fun <V> mudou(a: Map<String, V>, d: Map<String, V>) =
    d.keys.filter { d[it] != a[it] }.sorted()

fun main() {
    publicar("ClienteCadastrado", "onb-123")
    println("coreografia:")
    println("  erros vistos: $erros")
    println("  onde está o 123? ninguém sabe")
    println("  fila: $filas")
    println("orquestração:")
    println("  " + orquestrar("123"))

    val cor = assina + ("crm" to "ClienteAprovado")
    val orq = mapOf("orquestrador" to passos)
    val orq2 = mapOf(
        "orquestrador" to listOf("antifraude",
            "crm", "contas", "boas-vindas"),
        "crm" to listOf("CriarLead"))
    println("incluir o CRM, quem muda:")
    println("  coreografia: ${mudou(assina, cor)}")
    println("  orquestração: ${mudou(orq, orq2)}")
}
```

```output
coreografia:
  erros vistos: 0
  onde está o 123? ninguém sabe
  fila: {antifraude=[ClienteCadastrado onb-123]}
orquestração:
  123 parado em antifraude: timeout 30 s, retry 1/3
incluir o CRM, quem muda:
  coreografia: [crm]
  orquestração: [crm, orquestrador]
```

```notes
16 = "O id de correlação vai em todo evento: é ele que deixa o trace atravessar o broker."
14 = "Ninguém recebe erro: a mensagem só espera. O sinal é o consumer lag, se houver alerta."
41 = "CRM (Customer Relationship Management, Gestão de Relacionamento com o Cliente): o passo novo cria o lead quando o cliente é aprovado."
```

```python name=onboarding.py
from collections.abc import Mapping

fora_do_ar = {"antifraude"}

# coreografia: serviço -> evento que assina
assina = {
    "antifraude": "ClienteCadastrado",
    "contas": "ClienteAprovado",
    "boas-vindas": "ContaAberta",
}
filas: dict[str, list[str]] = {}
erros = 0


def publicar(evento: str, corr: str) -> None:
    # o broker aceita: quem publica não vê erro
    for servico, quer in assina.items():
        if quer == evento and servico in fora_do_ar:
            filas.setdefault(servico, []).append(
                f"{evento} {corr}"
            )


# orquestração: o fluxo escrito num lugar só
passos = ["antifraude", "contas", "boas-vindas"]


def orquestrar(cliente: str) -> str:
    for p in passos:
        if p in fora_do_ar:
            return (
                f"{cliente} parado em {p}: "
                "timeout 30 s, retry 1/3"
            )
    return f"{cliente} concluído"


def mudou(
    a: Mapping[str, object], d: Mapping[str, object]
) -> list[str]:
    return sorted(k for k in d if d[k] != a.get(k))


publicar("ClienteCadastrado", "onb-123")
print("coreografia:")
print(f"  erros vistos: {erros}")
print("  onde está o 123? ninguém sabe")
print(f"  fila: {filas}")
print("orquestração:")
print("  " + orquestrar("123"))

coreo = {**assina, "crm": "ClienteAprovado"}
orq = {"orquestrador": passos}
orq2 = {
    "orquestrador": [
        "antifraude",
        "crm",
        "contas",
        "boas-vindas",
    ],
    "crm": ["CriarLead"],
}
print("incluir o CRM, quem muda:")
print(f"  coreografia: {mudou(assina, coreo)}")
print(f"  orquestração: {mudou(orq, orq2)}")
```

```output
coreografia:
  erros vistos: 0
  onde está o 123? ninguém sabe
  fila: {'antifraude': ['ClienteCadastrado onb-123']}
orquestração:
  123 parado em antifraude: timeout 30 s, retry 1/3
incluir o CRM, quem muda:
  coreografia: ['crm']
  orquestração: ['crm', 'orquestrador']
```

```notes
19 = "O id de correlação vai em todo evento: é ele que deixa o trace atravessar o broker."
46 = "Ninguém recebe erro: a mensagem só espera. O sinal é o consumer lag, se houver alerta."
52 = "CRM (Customer Relationship Management, Gestão de Relacionamento com o Cliente): o passo novo cria o lead quando o cliente é aprovado."
```


```go name=onboarding.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

var foraDoAr = map[string]bool{"antifraude": true}

// coreografia: serviço -> evento que assina
var assina = map[string]string{
	"antifraude":  "ClienteCadastrado",
	"contas":      "ClienteAprovado",
	"boas-vindas": "ContaAberta",
}
var filas = map[string][]string{}
var errosVistos = 0

func publicar(evento, corr string) {
	// o broker aceita: quem publica não vê erro
	for servico, esperado := range assina {
		if esperado == evento && foraDoAr[servico] {
			filas[servico] = append(filas[servico], evento+" "+corr)
		}
	}
}

// orquestração: o fluxo escrito num lugar só
var passos = []string{"antifraude", "contas", "boas-vindas"}

func orquestrar(cliente string) string {
	for _, p := range passos {
		if foraDoAr[p] {
			return cliente + " parado em " + p +
				": timeout 30 s, retry 1/3"
		}
	}
	return cliente + " concluído"
}

func mudaram[V any](a, d map[string]V) (s []string) {
	for _, k := range slices.Sorted(maps.Keys(d)) {
		if fmt.Sprint(d[k]) != fmt.Sprint(a[k]) {
			s = append(s, k)
		}
	}
	return s
}

func main() {
	publicar("ClienteCadastrado", "onb-123")
	fmt.Println("coreografia:")
	fmt.Println("  erros vistos:", errosVistos)
	fmt.Println("  onde está o 123? ninguém sabe")
	fmt.Println("  fila:", filas)
	fmt.Println("orquestração:")
	fmt.Println(" ", orquestrar("123"))

	coreo := maps.Clone(assina)
	coreo["crm"] = "ClienteAprovado"
	orq := map[string][]string{"orquestrador": passos}
	orq2 := map[string][]string{
		"orquestrador": {"antifraude", "crm", "contas", "boas-vindas"},
		"crm":          {"CriarLead"},
	}
	fmt.Println("entrando o CRM, quem muda:")
	fmt.Println("  coreografia:", mudaram(assina, coreo))
	fmt.Println("  orquestração:", mudaram(orq, orq2))
}
```

```output
coreografia:
  erros vistos: 0
  onde está o 123? ninguém sabe
  fila: map[antifraude:[ClienteCadastrado onb-123]]
orquestração:
  123 parado em antifraude: timeout 30 s, retry 1/3
entrando o CRM, quem muda:
  coreografia: [crm]
  orquestração: [crm orquestrador]
```

```notes
52 = "O id de correlação vai em todo evento: é o que deixa o trace cruzar o broker."
54 = "Ninguém recebe erro: a mensagem só espera. O sinal é o lag do consumidor, se houver alerta."
61 = "CRM (Customer Relationship Management): o passo novo cria o lead quando o cliente é aprovado."
```

```typescript name=onboarding.ts
const foraDoAr = new Set(["antifraude"]);
type Fluxo = Record<string, string | string[]>;

// coreografia: serviço -> evento que assina
const assina = {
  antifraude: "ClienteCadastrado",
  contas: "ClienteAprovado",
  "boas-vindas": "ContaAberta",
};
const filas = new Map<string, string[]>();
let erros = 0;

function publicar(evento: string, correlacao: string) {
  // o broker aceita: quem publica não vê erro
  for (const [servico, quer] of Object.entries(assina))
    if (quer === evento && foraDoAr.has(servico))
      filas.set(servico, [...(filas.get(servico) ?? []),
        `${evento} ${correlacao}`]);
}

// orquestração: o fluxo escrito num lugar só
const passos = ["antifraude", "contas", "boas-vindas"];

function orquestrar(cliente: string) {
  for (const passo of passos)
    if (foraDoAr.has(passo))
      return `${cliente} parado em ${passo}`
        + ": timeout 30 s, retry 1/3";
  return `${cliente} concluído`;
}

const mudou = (antes: Fluxo, depois: Fluxo) =>
  Object.keys(depois)
    .filter((k) => String(depois[k]) !== String(antes[k]))
    .sort()
    .join(", ");

publicar("ClienteCadastrado", "onb-123");
console.log("coreografia:");
console.log(`  erros vistos: ${erros}`);
console.log("  onde está o 123? ninguém sabe");
for (const [servico, espera] of filas)
  console.log(`  fila: ${servico} [${espera}]`);
console.log("orquestração:");
console.log(`  ${orquestrar("123")}`);

const cor = { ...assina, crm: "ClienteAprovado" };
const orq = { orquestrador: passos };
const orq2 = {
  orquestrador: ["antifraude",
    "crm", "contas", "boas-vindas"],
  crm: ["CriarLead"],
};
console.log("incluir o CRM, quem muda:");
console.log("  coreografia: "
  + `[${mudou(assina, cor)}]`);
console.log("  orquestração: "
  + `[${mudou(orq, orq2)}]`);
```

```output
coreografia:
  erros vistos: 0
  onde está o 123? ninguém sabe
  fila: antifraude [ClienteCadastrado onb-123]
orquestração:
  123 parado em antifraude: timeout 30 s, retry 1/3
incluir o CRM, quem muda:
  coreografia: [crm]
  orquestração: [crm, orquestrador]
```

```notes
17 = "Ninguém recebe erro: a mensagem só espera. O sinal é o consumer lag, se houver alerta."
18 = "O id de correlação vai em todo evento: é ele que deixa o trace atravessar o broker."
52 = "CRM (Customer Relationship Management, Gestão de Relacionamento com o Cliente): o passo novo cria o lead quando o cliente é aprovado."
```

```php name=onboarding.php
<?php
declare(strict_types=1);

const FORA_DO_AR = ['antifraude'];
// coreografia: serviço -> evento que assina
const ASSINA = [
    'antifraude' => 'ClienteCadastrado',
    'contas' => 'ClienteAprovado',
    'boas-vindas' => 'ContaAberta',
];
// orquestração: o fluxo escrito num lugar só
const PASSOS = ['antifraude', 'contas', 'boas-vindas'];

/** @param array<string, list<string>> $filas */
function publicar(string $evento, string $corr, array &$filas): void
{
    // o broker aceita: quem publica não vê erro
    foreach (ASSINA as $servico => $esperado) {
        if ($esperado === $evento && in_array($servico, FORA_DO_AR, true)) {
            $filas[$servico][] = "$evento $corr";
        }
    }
}

function orquestrar(string $cliente): string
{
    foreach (PASSOS as $passo) {
        if (in_array($passo, FORA_DO_AR, true)) {
            return "$cliente parado em $passo"
                . ': timeout 30 s, retry 1/3';
        }
    }
    return "$cliente concluído";
}

/**
 * @param array<string, mixed> $antes
 * @param array<string, mixed> $depois
 */
function mudou(array $antes, array $depois): string
{
    $nomes = [];
    foreach ($depois as $nome => $valor) {
        if (($antes[$nome] ?? null) !== $valor) {
            $nomes[] = $nome;
        }
    }
    sort($nomes);
    return '[' . implode(', ', $nomes) . ']';
}

$filas = [];
$erros = 0;
publicar('ClienteCadastrado', 'onb-123', $filas);
echo "coreografia:\n";
echo "  erros vistos: $erros\n";
echo "  onde está o 123? ninguém sabe\n";
foreach ($filas as $servico => $paradas) {
    echo "  fila: $servico = [", implode(', ', $paradas), "]\n";
}
echo "orquestração:\n";
echo '  ', orquestrar('123'), "\n";

$cor = ASSINA + ['crm' => 'ClienteAprovado'];
$orq = ['orquestrador' => PASSOS];
$orq2 = [
    'orquestrador' => ['antifraude', 'crm', 'contas', 'boas-vindas'],
    'crm' => ['CriarLead'],
];
echo "incluir o CRM, quem muda:\n";
echo '  coreografia: ', mudou(ASSINA, $cor), "\n";
echo '  orquestração: ', mudou($orq, $orq2), "\n";
```

```output
coreografia:
  erros vistos: 0
  onde está o 123? ninguém sabe
  fila: antifraude = [ClienteCadastrado onb-123]
orquestração:
  123 parado em antifraude: timeout 30 s, retry 1/3
incluir o CRM, quem muda:
  coreografia: [crm]
  orquestração: [crm, orquestrador]
```

```notes
54 = "O id de correlação vai em todo evento: é ele que deixa o trace atravessar o broker."
58 = "Ninguém recebe erro: a mensagem só espera. O sinal é o consumer lag, se houver alerta."
64 = "CRM (Customer Relationship Management, Gestão de Relacionamento com o Cliente): o passo novo cria o lead quando o cliente é aprovado."
```

## ticket-onboarding.txt

{{quiz:c4-incident-1}}

# Comando, evento, consulta e um só escritor

- Um comando pede a um dono que faça algo e pode ser recusado; um evento conta um fato que já aconteceu; uma consulta pergunta e não muda nada.
- Um só escritor: cada dado tem um serviço que o altera e publica os seus eventos, numerados numa única sequência.
- Quem quer mudar manda um comando ao dono.

## ideia.md

```md
# Pedir, contar ou olhar
"Feche a janela" é um pedido. "A janela foi fechada" é notícia. "Está aberta?" é só olhar.
- **Comando**: no imperativo (`ReservarAssento`), um destinatário, pode dizer não.
- **Evento**: no passado (`AssentoReservado`), quantos leitores houver, ninguém recusa.
- **Consulta**: devolve dados, sem efeito colateral.
- **Um só escritor**: o preço tem um dono. Dois escritores são dois contadores de versão que não se comparam.
- Um comando escondido em evento (`EnvieEmailPorFavor`) amarra quem publica a um leitor.
```

```panel
kind = "table"
title = "Três tipos de mensagem"
header = ["Tipo", "Nome", "Quem responde"]
rows = [
  ["Comando", "imperativo", "um dono, pode recusar"],
  ["Evento", "passado", "ninguém precisa"],
  ["Consulta", "pergunta", "devolve dados"],
]
```

## UmSoEscritor.java

```java
import java.util.*;

public class UmSoEscritor {
    record PrecoMudou(int versao, int centavos) {}

    static int copia(List<PrecoMudou> eventos) {
        int versao = 0, centavos = 0;
        for (var e : eventos)
            if (e.versao() > versao) {
                versao = e.versao();
                centavos = e.centavos();
            }
        return centavos;
    }

    public static void main(String[] args) {
        // dois escritores, cada um com o seu contador
        var catalogo = new PrecoMudou(2, 900);
        var promo = new PrecoMudou(2, 700);
        System.out.println("dois escritores:");
        System.out.println("  busca:    "
            + copia(List.of(catalogo, promo)));
        System.out.println("  carrinho: "
            + copia(List.of(promo, catalogo)));

        // um escritor: a promoção manda um comando
        var primeiro = new PrecoMudou(2, 900);
        var segundo = new PrecoMudou(3, 700);
        System.out.println("um só escritor:");
        System.out.println("  busca:    "
            + copia(List.of(primeiro, segundo)));
        System.out.println("  carrinho: "
            + copia(List.of(segundo, primeiro)));
    }
}
```

```output
dois escritores:
  busca:    900
  carrinho: 700
um só escritor:
  busca:    700
  carrinho: 700
```

```notes
19 = "Os dois dizem versão 2, então cada cópia fica com o que chegou primeiro."
28 = "Um dono numera 2 e depois 3: toda cópia termina igual."
```

```kotlin name=um_so_escritor.kt
data class PrecoMudou(val versao: Int, val centavos: Int)

fun copia(eventos: List<PrecoMudou>) = eventos
    .fold(PrecoMudou(0, 0)) { atual, e ->
        if (e.versao > atual.versao) e else atual
    }.centavos

fun main() {
    // dois escritores, cada um com o seu contador
    val catalogo = PrecoMudou(2, 900)
    val promo = PrecoMudou(2, 700)
    println("dois escritores:")
    println("  busca:    ${copia(listOf(catalogo, promo))}")
    println("  carrinho: ${copia(listOf(promo, catalogo))}")

    // um escritor: a promoção manda um comando
    val primeiro = PrecoMudou(2, 900)
    val segundo = PrecoMudou(3, 700)
    println("um só escritor:")
    println("  busca:    ${copia(listOf(primeiro, segundo))}")
    println("  carrinho: ${copia(listOf(segundo, primeiro))}")
}
```

```output
dois escritores:
  busca:    900
  carrinho: 700
um só escritor:
  busca:    700
  carrinho: 700
```

```notes
11 = "Os dois dizem versão 2, então cada cópia fica com o que chegou primeiro."
18 = "Um dono numera 2 e depois 3: toda cópia termina igual."
```

```python name=um_so_escritor.py
from dataclasses import dataclass


@dataclass(frozen=True)
class PrecoMudou:
    versao: int
    centavos: int


def copia(eventos: list[PrecoMudou]) -> int:
    versao, centavos = 0, 0
    for e in eventos:
        if e.versao > versao:
            versao, centavos = e.versao, e.centavos
    return centavos


# dois escritores, cada um com o seu contador
catalogo = PrecoMudou(2, 900)
promo = PrecoMudou(2, 700)
print("dois escritores:")
print(f"  busca:    {copia([catalogo, promo])}")
print(f"  carrinho: {copia([promo, catalogo])}")

# um escritor: a promoção manda um comando
primeiro = PrecoMudou(2, 900)
segundo = PrecoMudou(3, 700)
print("um só escritor:")
print(f"  busca:    {copia([primeiro, segundo])}")
print(f"  carrinho: {copia([segundo, primeiro])}")
```

```output
dois escritores:
  busca:    900
  carrinho: 700
um só escritor:
  busca:    700
  carrinho: 700
```

```notes
20 = "Os dois dizem versão 2, então cada cópia fica com o que chegou primeiro."
27 = "Um dono numera 2 e depois 3: toda cópia termina igual."
```


```go name=um_so_escritor.go
package main

import "fmt"

type precoMudou struct{ versao, centavos int }

func ultimo(eventos ...precoMudou) int {
	versao, centavos := 0, 0
	for _, e := range eventos {
		if e.versao > versao {
			versao = e.versao
			centavos = e.centavos
		}
	}
	return centavos
}

func main() {
	// dois escritores, cada um com o seu contador
	catalogo := precoMudou{2, 900}
	promo := precoMudou{2, 700}
	fmt.Println("dois escritores:")
	fmt.Println("  busca:   ", ultimo(catalogo, promo))
	fmt.Println("  carrinho:", ultimo(promo, catalogo))

	// um escritor: a promo manda um comando para ele
	primeiro := precoMudou{2, 900}
	segundo := precoMudou{3, 700}
	fmt.Println("um só escritor:")
	fmt.Println("  busca:   ", ultimo(primeiro, segundo))
	fmt.Println("  carrinho:", ultimo(segundo, primeiro))
}
```

```output
dois escritores:
  busca:    900
  carrinho: 700
um só escritor:
  busca:    700
  carrinho: 700
```

```notes
21 = "As duas dizem versão 2, então cada cópia fica com a que chegou antes."
28 = "Um dono numera 2 e depois 3: todas as cópias terminam iguais."
```

```typescript name=um-so-escritor.ts
type PrecoMudou = { versao: number; centavos: number };

function copia(eventos: PrecoMudou[]) {
  let versao = 0, centavos = 0;
  for (const e of eventos)
    if (e.versao > versao)
      ({ versao, centavos } = e);
  return centavos;
}

// dois escritores, cada um com o seu contador
const catalogo = { versao: 2, centavos: 900 };
const promo = { versao: 2, centavos: 700 };
console.log("dois escritores:");
console.log(`  busca:    ${copia([catalogo, promo])}`);
console.log(`  carrinho: ${copia([promo, catalogo])}`);

// um escritor: a promoção manda um comando
const primeiro = { versao: 2, centavos: 900 };
const segundo = { versao: 3, centavos: 700 };
console.log("um só escritor:");
console.log(`  busca:    ${copia([primeiro, segundo])}`);
console.log(`  carrinho: ${copia([segundo, primeiro])}`);
```

```output
dois escritores:
  busca:    900
  carrinho: 700
um só escritor:
  busca:    700
  carrinho: 700
```

```notes
13 = "Os dois dizem versão 2, então cada cópia fica com o que chegou primeiro."
20 = "Um dono numera 2 e depois 3: toda cópia termina igual."
```

```php name=um_so_escritor.php
<?php
declare(strict_types=1);

final readonly class PrecoMudou
{
    public function __construct(
        public int $versao,
        public int $centavos,
    ) {}
}

function copiaDe(PrecoMudou ...$eventos): int
{
    $versao = 0;
    $centavos = 0;
    foreach ($eventos as $e) {
        if ($e->versao > $versao) {
            $versao = $e->versao;
            $centavos = $e->centavos;
        }
    }
    return $centavos;
}

// dois escritores, cada um com o seu contador
$catalogo = new PrecoMudou(2, 900);
$promo = new PrecoMudou(2, 700);
echo "dois escritores:\n";
echo '  busca:    ', copiaDe($catalogo, $promo), "\n";
echo '  carrinho: ', copiaDe($promo, $catalogo), "\n";

// um escritor: a promoção manda um comando
$primeiro = new PrecoMudou(2, 900);
$segundo = new PrecoMudou(3, 700);
echo "um só escritor:\n";
echo '  busca:    ', copiaDe($primeiro, $segundo), "\n";
echo '  carrinho: ', copiaDe($segundo, $primeiro), "\n";
```

```output
dois escritores:
  busca:    900
  carrinho: 700
um só escritor:
  busca:    700
  carrinho: 700
```

```notes
27 = "Os dois dizem versão 2, então cada cópia fica com o que chegou primeiro."
34 = "Um dono numera 2 e depois 3: toda cópia termina igual."
```

## armadilha-comando.java

{{quiz:c5-trap-1}}

# Mais fundo: o que o entrevistador cava

- Lag crescendo numa partição só, com a mesma exceção: mensagem envenenada retentada no lugar. ErrorHandlingDeserializer mais DefaultErrorHandler com DeadLetterPublishingRecoverer mandam o registro para a DLT, e a partição anda.
- @RetryableTopic não trava a partição, mas quebra a ordem da chave. Em tópico sensível à ordem, mantenho o retry bloqueante ou tolero reordenação pela versão.
- Duplicatas depois de todo deploy vêm de rebalance. Static membership, assignor cooperativo (ou o protocolo do Kafka 4) e desligamento gracioso reduzem, mas não zeram.
- Para o estado atual sem a história inteira: tópico compactado, chave = id, registro com o estado completo, tombstone para apagar, e o serviço novo lê desde o começo.
- Envelope CloudEvents: id, source, type e specversion padronizados; source + id é chave natural de deduplicação.

## incidente-particao7.log

{{quiz:c5-incident-1}}

## estado-atual.md

```md
# Dono, envelope e estado atual
- Dono do schema: o **produtor**, dono do fato. O consumidor se protege com o registry e com testes de contrato que rodam no pipeline do produtor.
- **Tópico compactado** (`cleanup.policy=compact`), com chave = id do cliente.
- Cada registro traz o **estado completo**; a compactação guarda pelo menos o mais novo de cada chave.
- Apagar é publicar um **tombstone**: valor null.
- O serviço novo lê **desde o começo** e depois segue consumindo.
- A compactação roda em segundo plano: o leitor tolera versões velhas da mesma chave.
```

```panel
kind = "text"
title = "Envelope CloudEvents"
caption = "Especificação da CNCF (Cloud Native Computing Foundation, Fundação de Computação Nativa em Nuvem). A spec exige source + id único por evento."
lines = [
  "`\"specversion\": \"1.0\",`",
  "`\"id\": \"ev-9f2c\",`",
  "`\"source\": \"/pedidos\",`",
  "`\"type\": \"br.com.loja.pedido.pago.v1\",`",
  "`\"subject\": \"pedido-7\",`",
  "`\"data\": { \"pedidoId\": \"pedido-7\", \"valorCentavos\": 15990 }`",
]
```
