+++
title = "DDD estratégico: subdomínios, contextos e mapas"
npc = "Cartógrafa Cecília Divisa"
hello = [
  "Um mapa que pinta todos os campos da mesma cor não é mapa. É muro.",
  "Diga-me que terra faz a sua fortuna, qual só alimenta o seu povo e qual qualquer um compra. Depois traçamos as fronteiras.",
]
after = "Gaste os melhores onde está a fortuna, e ponha um tradutor em cada fronteira."

[techniques.classify-subdomains]
name = "Classifique os subdomínios"
desc = "Pergunte de cada área do negócio se ela diferencia a empresa (central), só a sustenta (de suporte) ou é resolvida igual em todo lugar (genérica), e gaste esforço nessa ordem."

[techniques.logic-by-subdomain]
name = "Padrão de lógica por subdomínio"
desc = "Escolha como escrever as regras a partir do subdomínio: compre o genérico, script ou active record para o de suporte, modelo de domínio para o central, event sourcing só quando o próprio histórico é a necessidade."

[techniques.cut-by-language]
name = "Corte onde a linguagem muda"
desc = "Trace um contexto delimitado em volta do lugar onde uma palavra tem um só sentido, e comece outro onde a mesma palavra quer dizer outra coisa."

[techniques.translate-at-the-border]
name = "Traduza na fronteira"
desc = "Ponha uma camada anticorrupção entre o seu modelo e um modelo alheio, para nomes e códigos de fora nunca entrarem no seu código."

[[further_reading]]
title = "Learning Domain-Driven Design"
author = "Vlad Khononov"
chapter = "os capítulos sobre analisar domínios de negócio, sobre contextos delimitados e sobre implementar a lógica de negócio"
+++

# Central, de suporte e genérico

- Uma empresa faz muitas coisas. Um subdomínio é uma área do negócio, vista pelo lado do problema.
- Central: o que diferencia a empresa e ganha clientes. De suporte: necessário, mas sem vantagem. Genérico: resolvido do mesmo jeito por todos.
- O tipo diz quanto esforço cada área merece e quem deve construí-la.

## idea.md

```md
# Central, de suporte e genérico
- Pense numa transportadora. Um **subdomínio** é uma área do que ela faz: planejar rotas, rastrear encomendas, cadastrar entregadores, enviar avisos, fazer login.
- Subdomínio **central** (core): a parte que diferencia a empresa. É difícil de copiar e muda muito, porque a empresa busca sempre um jeito melhor.
- Subdomínio **de suporte**: o negócio precisa dele, mas ele não dá vantagem. As regras são simples e o concorrente faz igual.
- Subdomínio **genérico**: um problema resolvido, igual em todo lugar. Login é um exemplo.
- Faça três perguntas: isso nos diferencia? quão complexo é? com que frequência muda?
- O tipo é do **negócio**, não do código. Um subdomínio pode mudar: o que era central vira genérico quando o mercado alcança.
- O central vai para os melhores, feito em casa. O de suporte pode ser simples, ou terceirizado. O genérico se compra ou se adota.
```

```notes
6 = "Uma área central é diferente e complexa ao mesmo tempo. Diferente mas fácil? Olhe de novo."
```

```panel
kind = "table"
title = "Subdomínios de uma transportadora"
header = ["Subdomínio", "Tipo", "Como obter"]
rows = [
  ["planejamento de rotas", "central", "melhor time, feito em casa"],
  ["cadastro de entregadores", "de suporte", "formulário simples, qualquer time"],
  ["login", "genérico", "adotar um serviço pronto"],
]
```

## trap-plan.txt

{{quiz:c1-trap-1}}

# Como escrever as regras

- A lógica de negócio deve seguir o subdomínio, não o hábito do time.
- Quatro padrões, do mais barato ao mais poderoso.

## idea.md

```md
# Como escrever as regras
- **Transaction script**: um procedimento por operação, da entrada ao banco em linha reta.
- **Active record**: um objeto que envolve uma linha e sabe se salvar. Guarda dados e validação leve. Bom para áreas de suporte que são quase só formulários.
- **Modelo de domínio**: agregados e objetos de valor que guardam as regras (veja DDD: domínio, agregados e contextos delimitados). Compensa onde as regras são muitas e mudam muito.
- **Modelo orientado a eventos** (event sourcing): o estado é a sequência de eventos que aconteceram. Só quando o próprio histórico é a necessidade: auditoria, viagem no tempo.
- **Árvore de decisão**: genérico, compre. De suporte com regras simples, um script. De suporte com mais estrutura, active record. Central, modelo de domínio. Central que precisa do histórico completo, orientado a eventos.
```

```notes
3 = "O active record é um degrau entre o script e o modelo de domínio, não um rival dele."
```

```panel
kind = "table"
title = "Padrão por subdomínio"
header = ["Subdomínio", "Padrão", "Por quê"]
rows = [
  ["genérico", "comprar ou adotar", "construir não dá vantagem"],
  ["de suporte, simples", "transaction script", "poucas regras, código reto"],
  ["de suporte, com estrutura", "active record", "linhas com regras leves"],
  ["central", "modelo de domínio", "as regras são muitas e mudam"],
  ["central, com histórico", "modelo orientado a eventos", "o passado é o produto"],
]
```

## PickPattern.java

```java
import java.util.*;

public class PickPattern {
    enum Kind { CORE, SUPPORTING, GENERIC }

    record Area(String name, Kind kind, boolean richRules,
                boolean needsHistory) {}

    // a árvore de decisão: o tipo do subdomínio vem primeiro
    static String pick(Area area) {
        if (area.kind() == Kind.GENERIC) {
            return "buy or adopt";
        }
        if (area.kind() == Kind.SUPPORTING) {
            return area.richRules() ? "active record" : "transaction script";
        }
        // central: o histórico completo decide entre os dois últimos
        return area.needsHistory() ? "event-sourced model" : "domain model";
    }

    public static void main(String[] args) {
        List<Area> areas = List.of(
            new Area("route planning", Kind.CORE, true, false),
            new Area("parcel custody", Kind.CORE, true, true),
            new Area("courier onboarding", Kind.SUPPORTING, false, false),
            new Area("delivery notices", Kind.SUPPORTING, true, false),
            new Area("login", Kind.GENERIC, true, false));
        for (Area area : areas) {
            System.out.printf("%-20s %-10s -> %s%n",
                area.name(), area.kind(), pick(area));
        }
    }
}
```

```output
route planning       CORE       -> domain model
parcel custody       CORE       -> event-sourced model
courier onboarding   SUPPORTING -> transaction script
delivery notices     SUPPORTING -> active record
login                GENERIC    -> buy or adopt
```

```notes
11 = "A primeira pergunta é o tipo. O tamanho das regras vem depois."
17 = "Só uma área central chega a esta linha. O histórico é a segunda pergunta, não a primeira."
```

```go name=escolher_padrao.go
package main

import "fmt"

type Tipo string

const (
	Central  Tipo = "central"
	Suporte  Tipo = "suporte"
	Generico Tipo = "genérico"
)

type Area struct {
	nome             string
	tipo             Tipo
	regrasRicas      bool
	precisaHistorico bool
}

// a árvore de decisão: o tipo do subdomínio vem primeiro
func escolher(a Area) string {
	switch a.tipo {
	case Generico:
		return "comprar ou adotar"
	case Suporte:
		if a.regrasRicas {
			return "active record"
		}
		return "transaction script"
	}
	// central: o histórico completo decide entre os dois últimos
	if a.precisaHistorico {
		return "modelo orientado a eventos"
	}
	return "modelo de domínio"
}

func main() {
	areas := []Area{
		{"planejar rotas", Central, true, false},
		{"custódia do pacote", Central, true, true},
		{"cadastro de entregador", Suporte, false, false},
		{"avisos de entrega", Suporte, true, false},
		{"login", Generico, true, false},
	}
	for _, a := range areas {
		fmt.Printf("%-22s %-10s -> %s\n", a.nome, a.tipo, escolher(a))
	}
}
```

```output
planejar rotas         central    -> modelo de domínio
custódia do pacote     central    -> modelo orientado a eventos
cadastro de entregador suporte    -> transaction script
avisos de entrega      suporte    -> active record
login                  genérico   -> comprar ou adotar
```

```notes
22 = "O tipo é a primeira pergunta."
32 = "Só área central chega aqui, e então pesa o histórico."
```

```python name=escolher_padrao.py
from dataclasses import dataclass
from enum import Enum


class Tipo(Enum):
    CENTRAL = "central"
    SUPORTE = "suporte"
    GENERICO = "genérico"


@dataclass(frozen=True)
class Area:
    nome: str
    tipo: Tipo
    regras_ricas: bool
    precisa_historico: bool


# a árvore de decisão: o tipo do subdomínio vem primeiro
def escolher(area: Area) -> str:
    match area.tipo:
        case Tipo.GENERICO:
            return "comprar ou adotar"
        case Tipo.SUPORTE:
            return ("active record" if area.regras_ricas
                    else "transaction script")
        case Tipo.CENTRAL:
            # central: o histórico completo decide entre os dois últimos
            return ("modelo orientado a eventos" if area.precisa_historico
                    else "modelo de domínio")


areas = [
    Area("planejar rotas", Tipo.CENTRAL, True, False),
    Area("custódia do pacote", Tipo.CENTRAL, True, True),
    Area("cadastro de entregador", Tipo.SUPORTE, False, False),
    Area("avisos de entrega", Tipo.SUPORTE, True, False),
    Area("login", Tipo.GENERICO, True, False),
]
for area in areas:
    print(f"{area.nome:<22} {area.tipo.value:<8} -> {escolher(area)}")
```

```output
planejar rotas         central  -> modelo de domínio
custódia do pacote     central  -> modelo orientado a eventos
cadastro de entregador suporte  -> transaction script
avisos de entrega      suporte  -> active record
login                  genérico -> comprar ou adotar
```

```notes
21 = "O tipo é a primeira pergunta."
27 = "Só área central chega aqui, e então pesa o histórico."
```

```typescript name=escolher-padrao.ts
type Tipo = "central" | "suporte" | "genérico";

type Area = {
  nome: string;
  tipo: Tipo;
  regrasRicas: boolean;
  precisaHistorico: boolean;
};

// a árvore de decisão: o tipo do subdomínio vem primeiro
function escolher(area: Area): string {
  switch (area.tipo) {
    case "genérico":
      return "comprar ou adotar";
    case "suporte":
      return area.regrasRicas ? "active record" : "transaction script";
    case "central":
      // central: o histórico completo decide entre os dois últimos
      return area.precisaHistorico
        ? "modelo orientado a eventos"
        : "modelo de domínio";
  }
}

function area(nome: string, tipo: Tipo, regrasRicas: boolean, precisaHistorico = false): Area {
  return { nome, tipo, regrasRicas, precisaHistorico };
}

const areas = [
  area("planejar rotas", "central", true),
  area("custódia do pacote", "central", true, true),
  area("cadastro de entregador", "suporte", false),
  area("avisos de entrega", "suporte", true),
  area("login", "genérico", true),
];
for (const a of areas) {
  console.log(`${a.nome.padEnd(22)} ${a.tipo.padEnd(8)} -> ${escolher(a)}`);
}
```

```output
planejar rotas         central  -> modelo de domínio
custódia do pacote     central  -> modelo orientado a eventos
cadastro de entregador suporte  -> transaction script
avisos de entrega      suporte  -> active record
login                  genérico -> comprar ou adotar
```

```notes
12 = "O tipo é a primeira pergunta."
17 = "Só área central chega aqui, e então pesa o histórico."
```

```kotlin name=escolher_padrao.kt
enum class Tipo { CENTRAL, SUPORTE, GENERICO }

data class Area(
    val nome: String,
    val tipo: Tipo,
    val regrasRicas: Boolean,
    val precisaHistorico: Boolean,
)

// a árvore de decisão: o tipo do subdomínio vem primeiro
fun escolher(area: Area): String {
    if (area.tipo == Tipo.GENERICO) {
        return "comprar ou adotar"
    }
    if (area.tipo == Tipo.SUPORTE) {
        return if (area.regrasRicas) "active record" else "transaction script"
    }
    // central: o histórico completo decide entre os dois últimos
    return if (area.precisaHistorico) "modelo orientado a eventos" else "modelo de domínio"
}

fun main() {
    val areas = listOf(
        Area("planejar rotas", Tipo.CENTRAL, true, false),
        Area("custódia do pacote", Tipo.CENTRAL, true, true),
        Area("cadastro de entregador", Tipo.SUPORTE, false, false),
        Area("avisos de entrega", Tipo.SUPORTE, true, false),
        Area("login", Tipo.GENERICO, true, false),
    )
    for (area in areas) {
        println("%-22s %-10s -> %s".format(area.nome, area.tipo, escolher(area)))
    }
}
```

```output
planejar rotas         CENTRAL    -> modelo de domínio
custódia do pacote     CENTRAL    -> modelo orientado a eventos
cadastro de entregador SUPORTE    -> transaction script
avisos de entrega      SUPORTE    -> active record
login                  GENERICO   -> comprar ou adotar
```

```notes
12 = "A primeira pergunta é o tipo. O tamanho das regras vem depois."
19 = "Só uma área central chega a esta linha. O histórico é a segunda pergunta, não a primeira."
```

## incident-pricing.txt

{{quiz:c2-incident-1}}

# Contextos delimitados

- Um contexto delimitado é uma fronteira na solução onde um modelo e uma linguagem valem.
- Um subdomínio é parte do problema. Um contexto é parte da resposta. Mire um contexto por subdomínio, mas eles não precisam coincidir.
- Ache a fronteira onde uma palavra muda de sentido, não onde aparece um substantivo.

## idea.md

```md
# Contextos delimitados
- Na transportadora, **rota** quer dizer duas coisas. Para o despacho, é a lista ordenada de paradas de uma van. Para a precificação, é uma linha numa tabela de tarifas.
- Uma classe `Route` para as duas não agrada ninguém: toda mudança de um time arrisca o outro.
- Um **contexto delimitado** é a fronteira dentro da qual um modelo e uma linguagem são consistentes. O despacho tem a sua `Route`. A precificação tem a dela.
- Subdomínio é o lado do **problema** (o que o negócio faz). Contexto é o lado da **solução** (o modelo que construímos). O ideal é um contexto por subdomínio.
- Sinais de fronteira: a mesma palavra com outro sentido, outro grupo de especialistas, outro ritmo de mudança.
- Não faça contextos o menor possível. Um contexto partido em dois precisa de tradução entre as próprias metades.
- A fronteira é uma decisão de projeto. Escrevê-la é o primeiro passo para guardá-la.
```

```notes
2 = "Mesma palavra, outro modelo: a fronteira passa entre eles."
```

## SharedParcel.java

{{quiz:c3-trap-1}}

# Mapa de contextos e seus padrões

- Um mapa de contextos mostra cada contexto e o tipo de relação entre eles.
- O padrão descreve quanto poder cada lado tem e quem se adapta.

## idea.md

```md
# Mapa de contextos e seus padrões
- Um **mapa de contextos** desenha os contextos e, em cada linha, o **tipo de relação**. O upstream fornece. O downstream depende e sofre as mudanças.
- **Cliente-fornecedor**: o time downstream é cliente. O time upstream planeja em torno das necessidades dele e os dois negociam.
- **Conformista**: o downstream não tem voz e adota o modelo do upstream como está. Barato agora, e prende o seu modelo a um modelo alheio.
- **Camada anticorrupção**: o downstream constrói um tradutor, e o modelo alheio nunca entra no seu código.
- **Serviço aberto** (open host): o upstream oferece uma interface estável para muitos times downstream, em vez de um acordo para cada um.
- **Linguagem publicada**: o formato de troca é documentado e compartilhado: um esquema ou um contrato de mensagem que os outros podem ler.
```

```notes
5 = "O tradutor compensa quando o modelo alheio é bagunçado ou muda contra a sua vontade."
```

```panel
kind = "table"
title = "Quem se adapta"
header = ["Padrão", "Quem se adapta", "Use quando"]
rows = [
  ["cliente-fornecedor", "o upstream planeja para o downstream", "os dois times cooperam"],
  ["conformista", "o downstream adota o modelo do upstream", "sem poder, e o modelo é bom"],
  ["camada anticorrupção", "o downstream traduz", "o modelo alheio é pobre ou instável"],
  ["serviço aberto + linguagem publicada", "o upstream publica um contrato", "muitos consumidores"],
]
```

## AntiCorruption.java

```java
import java.util.*;

public class AntiCorruption {
    // modelo do upstream: o feed de uma transportadora antiga, como chega
    record CarrierRow(String code, String grams) {}

    // o nosso modelo, com as nossas palavras
    enum Stage { PICKED_UP, IN_TRANSIT, DELIVERED }

    record Parcel(Stage stage, double kilos) {}

    // a camada anticorrupção: a única classe que conhece o feed
    static class CarrierTranslator {
        Parcel translate(CarrierRow row) {
            Stage stage = switch (row.code()) {
                case "07" -> Stage.PICKED_UP;
                case "12", "13" -> Stage.IN_TRANSIT;
                case "40" -> Stage.DELIVERED;
                default -> throw new IllegalArgumentException(
                    "unknown carrier code " + row.code());
            };
            return new Parcel(stage, Integer.parseInt(row.grams()) / 1000.0);
        }
    }

    public static void main(String[] args) {
        CarrierTranslator layer = new CarrierTranslator();
        List<CarrierRow> feed = List.of(
            new CarrierRow("07", "2300"),
            new CarrierRow("13", "850"),
            new CarrierRow("99", "400"),
            new CarrierRow("40", "2300"));
        for (CarrierRow row : feed) {
            try {
                System.out.println(layer.translate(row));
            } catch (IllegalArgumentException e) {
                System.out.println("rejected at the border: " + e.getMessage());
            }
        }
    }
}
```

```output
Parcel[stage=PICKED_UP, kilos=2.3]
Parcel[stage=IN_TRANSIT, kilos=0.85]
rejected at the border: unknown carrier code 99
Parcel[stage=DELIVERED, kilos=2.3]
```

```notes
12 = "Esta é a única classe que conhece os códigos de fora."
19 = "Um código desconhecido para na fronteira em vez de virar um status errado lá dentro."
22 = "As unidades mudam aqui também: gramas entram, quilos saem."
```

```go name=anticorrupcao.go
package main

import (
	"fmt"
	"strconv"
)

// modelo do upstream: o feed de uma transportadora antiga, como chega
type LinhaTransportadora struct {
	Codigo string
	Gramas string
}

// o nosso modelo, com as nossas palavras
type Etapa string

const (
	Coletado   Etapa = "COLETADO"
	EmTransito Etapa = "EM_TRANSITO"
	Entregue   Etapa = "ENTREGUE"
)

type Pacote struct {
	Etapa  Etapa
	Quilos float64
}

// a camada anticorrupção: o único trecho que conhece o feed
var etapas = map[string]Etapa{
	"07": Coletado,
	"12": EmTransito,
	"13": EmTransito,
	"40": Entregue,
}

func traduzir(l LinhaTransportadora) (Pacote, error) {
	etapa, ok := etapas[l.Codigo]
	if !ok {
		return Pacote{}, fmt.Errorf("código desconhecido %s", l.Codigo)
	}
	gramas, err := strconv.Atoi(l.Gramas)
	if err != nil {
		return Pacote{}, err
	}
	return Pacote{etapa, float64(gramas) / 1000}, nil
}

func main() {
	remessas := []LinhaTransportadora{
		{"07", "2300"},
		{"13", "850"},
		{"99", "400"},
		{"40", "2300"},
	}
	for _, l := range remessas {
		pacote, err := traduzir(l)
		if err != nil {
			fmt.Println("barrado na fronteira:", err)
			continue
		}
		fmt.Println(pacote.Etapa, pacote.Quilos, "kg")
	}
}
```

```output
COLETADO 2.3 kg
EM_TRANSITO 0.85 kg
barrado na fronteira: código desconhecido 99
ENTREGUE 2.3 kg
```

```notes
29 = "Este é o único trecho que conhece os códigos de fora."
38 = "Um código desconhecido para na fronteira em vez de virar um status errado lá dentro."
45 = "As unidades mudam aqui também: gramas entram, quilos saem."
```

```python name=anticorrupcao.py
from dataclasses import dataclass
from enum import Enum, auto


# modelo do upstream: o feed de uma transportadora antiga, como chega
@dataclass(frozen=True)
class LinhaTransportadora:
    codigo: str
    gramas: str


# o nosso modelo, com as nossas palavras
class Etapa(Enum):
    COLETADO = auto()
    EM_TRANSITO = auto()
    ENTREGUE = auto()


@dataclass(frozen=True)
class Pacote:
    etapa: Etapa
    quilos: float


# a camada anticorrupção: a única classe que conhece o feed
class Tradutor:
    ETAPAS = {
        "07": Etapa.COLETADO,
        "12": Etapa.EM_TRANSITO,
        "13": Etapa.EM_TRANSITO,
        "40": Etapa.ENTREGUE,
    }

    def traduzir(self, linha: LinhaTransportadora) -> Pacote:
        etapa = self.ETAPAS.get(linha.codigo)
        if etapa is None:
            raise ValueError(f"código desconhecido {linha.codigo}")
        return Pacote(etapa, int(linha.gramas) / 1000)


camada = Tradutor()
remessas = [
    LinhaTransportadora("07", "2300"),
    LinhaTransportadora("13", "850"),
    LinhaTransportadora("99", "400"),
    LinhaTransportadora("40", "2300"),
]
for linha in remessas:
    try:
        pacote = camada.traduzir(linha)
        print(f"{pacote.etapa.name} {pacote.quilos} kg")
    except ValueError as erro:
        print(f"barrado na fronteira: {erro}")
```

```output
COLETADO 2.3 kg
EM_TRANSITO 0.85 kg
barrado na fronteira: código desconhecido 99
ENTREGUE 2.3 kg
```

```notes
26 = "Esta é a única classe que conhece os códigos de fora."
37 = "Um código desconhecido para na fronteira em vez de virar um status errado lá dentro."
38 = "As unidades mudam aqui também: gramas entram, quilos saem."
```

```typescript name=anticorrupcao.ts
// modelo do upstream: o feed de uma transportadora antiga, como chega
type LinhaTransportadora = { codigo: string; gramas: string };

// o nosso modelo, com as nossas palavras
type Etapa = "COLETADO" | "EM_TRANSITO" | "ENTREGUE";
type Pacote = { etapa: Etapa; quilos: number };

// a camada anticorrupção: o único trecho que conhece o feed
const ETAPAS = new Map<string, Etapa>([
  ["07", "COLETADO"],
  ["12", "EM_TRANSITO"],
  ["13", "EM_TRANSITO"],
  ["40", "ENTREGUE"],
]);

function traduzir(linha: LinhaTransportadora): Pacote {
  const etapa = ETAPAS.get(linha.codigo);
  if (etapa === undefined) {
    throw new Error(`código desconhecido ${linha.codigo}`);
  }
  return { etapa, quilos: Number(linha.gramas) / 1000 };
}

const remessas: LinhaTransportadora[] = [
  { codigo: "07", gramas: "2300" },
  { codigo: "13", gramas: "850" },
  { codigo: "99", gramas: "400" },
  { codigo: "40", gramas: "2300" },
];
for (const linha of remessas) {
  try {
    const pacote = traduzir(linha);
    console.log(`${pacote.etapa} ${pacote.quilos} kg`);
  } catch (erro) {
    if (!(erro instanceof Error)) throw erro;
    console.log(`barrado na fronteira: ${erro.message}`);
  }
}
```

```output
COLETADO 2.3 kg
EM_TRANSITO 0.85 kg
barrado na fronteira: código desconhecido 99
ENTREGUE 2.3 kg
```

```notes
9 = "Só esta tabela e `traduzir` conhecem os códigos de fora."
19 = "Um código desconhecido para na fronteira em vez de virar um status errado lá dentro."
21 = "As unidades mudam aqui também: gramas entram, quilos saem."
```

```kotlin name=anticorrupcao.kt
// modelo do upstream: o feed de uma transportadora antiga, como chega
data class LinhaTransportadora(val codigo: String, val gramas: String)

// o nosso modelo, com as nossas palavras
enum class Etapa { COLETADO, EM_TRANSITO, ENTREGUE }

data class Pacote(val etapa: Etapa, val quilos: Double)

// a camada anticorrupção: a única classe que conhece o feed
class TradutorTransportadora {
    fun traduzir(linha: LinhaTransportadora): Pacote {
        val etapa = when (linha.codigo) {
            "07" -> Etapa.COLETADO
            "12", "13" -> Etapa.EM_TRANSITO
            "40" -> Etapa.ENTREGUE
            else -> throw IllegalArgumentException(
                "código desconhecido ${linha.codigo}")
        }
        return Pacote(etapa, linha.gramas.toInt() / 1000.0)
    }
}

fun main() {
    val camada = TradutorTransportadora()
    val remessas = listOf(
        LinhaTransportadora("07", "2300"),
        LinhaTransportadora("13", "850"),
        LinhaTransportadora("99", "400"),
        LinhaTransportadora("40", "2300"),
    )
    for (linha in remessas) {
        try {
            println(camada.traduzir(linha))
        } catch (e: IllegalArgumentException) {
            println("barrado na fronteira: ${e.message}")
        }
    }
}
```

```output
Pacote(etapa=COLETADO, quilos=2.3)
Pacote(etapa=EM_TRANSITO, quilos=0.85)
barrado na fronteira: código desconhecido 99
Pacote(etapa=ENTREGUE, quilos=2.3)
```

```notes
10 = "Esta é a única classe que conhece os códigos de fora."
16 = "Um código desconhecido para na fronteira, em vez de virar um status errado lá dentro."
19 = "As unidades também mudam aqui: entram gramas, saem quilos."
```

## incident-vendor.txt

{{quiz:c4-incident-1}}

# Mais fundo: de contextos a serviços

- Um contexto é uma fronteira do modelo. Um serviço é uma fronteira de implantação. São decisões diferentes.
- Comece com o contexto como módulo. Vire serviço só quando um motor pedir.
- Nunca parta um contexto em dois serviços, e nunca deixe um serviço mexer nos dados de outro.

## idea.md

```md
# De contextos a serviços
- Um contexto delimitado diz onde um modelo mora. Um **serviço** diz o que é implantado e escalado sozinho.
- Um contexto pode ser, primeiro, um **módulo** de um monólito. A fronteira já existe, e as chamadas são baratas.
- Vire serviço quando um motor pedir: escala diferente, um time que quer a própria entrega, uma falha que não pode se espalhar.
- **Regra prática**: um serviço nunca é menor que um contexto. Dois serviços para um modelo precisam de chamadas constantes e dados compartilhados: um monólito distribuído.
- Um serviço pode abrigar dois contextos pequenos que mudam juntos. Não pode deixar um alcançar as tabelas do outro.
- A integração entre contextos segue o mapa: eventos, uma API de serviço aberto, ou um tradutor na fronteira.
- Cada fronteira de serviço traz latência, versões e falhas. O mapa de contextos diz onde cortar, e os motores dizem quando.
```

```notes
5 = "Cortar dentro de um contexto põe as chamadas internas dele na rede."
```

```panel
kind = "flow"
title = "De uma fronteira a uma implantação"
steps = ["subdomínio", "contexto delimitado", "módulo num monólito", "serviço, se um motor pedir"]
```

## incident-split.txt

{{quiz:c5-incident-1}}
