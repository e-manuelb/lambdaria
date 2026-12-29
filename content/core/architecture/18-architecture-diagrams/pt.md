+++
title = "Diagramas de arquitetura: C4 e diagramas como código"
npc = "Cartógrafo Plínio Escala"
hello = [
  "Um mapa que mostra tudo não mostra nada. Um bom mapa escolhe a escala.",
  "Diga quem vai olhar o mapa, e eu digo até onde dar zoom.",
]
after = "Desenhe o nível de que o leitor precisa, rotule toda estrada e deixe o mapa no repositório."

[techniques.pick-the-level]
name = "Escolher o nível"
desc = "Escolha o nível de zoom por quem pergunta, e nunca misture níveis no mesmo desenho."

[techniques.name-and-label]
name = "Nomear e rotular cada seta"
desc = "Dê a cada caixa uma responsabilidade e um tipo, e a cada seta um verbo, para o diagrama dizer o que flui."

[techniques.model-in-the-repo]
name = "Manter o modelo no repositório"
desc = "Escreva o diagrama como texto junto do código, desenhe no build e revise como código."

[techniques.diagram-beside-the-adr]
name = "Diagrama ao lado do ADR"
desc = "O diagrama mostra a estrutura de agora, o ADR diz o porquê, e um aponta para o outro."

[techniques.trace-one-scenario]
name = "Seguir um cenário"
desc = "Use uma visão numerada de um cenário quando a pergunta é sobre a ordem, não sobre a estrutura."

[[further_reading]]
title = "The C4 Model"
author = "Simon Brown"
+++

# Quatro níveis de zoom

- O C4 desenha um sistema em quatro níveis de zoom: contexto, contêineres, componentes e código.
- Cada nível tem um público. Escolha o nível que responde à pergunta feita.
- Um contêiner é uma peça que roda ou guarda dados por conta própria, não um contêiner Docker.

## idea.md

```md
# Quatro níveis de zoom
- O **C4** desenha software em quatro níveis de zoom. Cada nível abre uma caixa do nível acima.
- **Contexto do sistema**: seu sistema é uma caixa, entre as pessoas e os outros sistemas ao redor. Sem tecnologia. Um leitor não técnico deve acompanhar.
- **Contêiner**: o interior do sistema. Um **contêiner** é qualquer coisa que roda ou guarda dados por conta própria: um app web, uma API, um banco, uma fila. Não é um contêiner Docker, embora um possa rodá-lo.
- **Componente**: o interior de um contêiner, em grupos de código, cada um com uma responsabilidade.
- **Código**: o interior de um componente, em geral classes. Raramente desenhado à mão.
- Desenhe o nível mais alto que responde à pergunta. Quem chega ao time precisa de contêineres. Um gerente que pergunta "quem depende de nós?" precisa do contexto.
- Não misture níveis num desenho. Uma tabela de banco não pertence a um diagrama de contexto.
- Exemplo: num sistema de empréstimo de biblioteca, o contexto mostra leitores, bibliotecários e uma biblioteca parceira. O nível de contêineres mostra o app do leitor, a API de empréstimos e o banco de empréstimos.
```

```panel
kind = "table"
title = "Os quatro níveis"
header = ["Nível", "Mostra", "Leitor"]
rows = [
  ["contexto", "o sistema, pessoas, outros sistemas", "qualquer pessoa"],
  ["contêiner", "apps, serviços, bancos, filas", "o time todo"],
  ["componente", "grupos de código num contêiner", "quem o desenvolve"],
  ["código", "classes dentro de um componente", "raramente preciso"],
]
```

## trap-level.txt

{{quiz:c1-trap-1}}

# Nomes e rótulos

- Uma caixa precisa de nome, tipo e uma linha dizendo o que faz.
- Uma seta precisa de um rótulo dizendo o que flui e, no nível de contêineres, a tecnologia.
- Título e legenda deixam o desenho legível sem o autor.

## idea.md

```md
# Nomes e rótulos
- Nomeie um componente pela **responsabilidade**: "Regras de empréstimo", "Avisador de atraso". "Gerente", "Ajudante" e "Utils" não dizem nada.
- Cada caixa leva três coisas: um **nome**, um **tipo** ("serviço", "banco") e uma linha do que faz.
- Uma seta sem rótulo esconde o que flui. Escreva a intenção ("lê empréstimos") e, no nível de contêineres, a tecnologia ("HTTPS", "SQL").
- Aponte cada seta no sentido em que a requisição vai, para o leitor poder segui-la.
- Um **título** nomeia o nível e o escopo: "Contêineres do sistema de empréstimos". Uma **legenda** explica formas, cores e estilos de linha.
- Se um desenho pede mais que uma dúzia de caixas, divida. Esse número é regra de bolso, não lei.
- O nível de **código** é opcional. Um diagrama de classes envelhece rápido, então gere-o a partir do código em vez de desenhá-lo.
```

```panel
kind = "table"
title = "Fraco e forte"
header = ["Fraco", "Forte"]
rows = [
  ["caixa: Gerente", "caixa: Avisador de atraso"],
  ["seta sem texto", "seta: lê empréstimos, SQL"],
  ["sem título", "Contêineres do sistema de empréstimos"],
]
```

## incident-arrows.txt

{{quiz:c2-incident-1}}

# Diagramas como código

- Um diagrama como código é texto no repositório, e uma ferramenta o desenha.
- Ele é revisado e versionado como código-fonte.
- Um modelo alimenta várias visões.

## idea.md

```md
# Diagramas como código
- Um **diagrama como código** é um arquivo de texto que uma ferramenta transforma em imagem. Mermaid, PlantUML e a DSL do Structurizr são escolhas comuns.
- Ele mora junto do código, então um pull request mostra a mudança como diff de texto.
- Uma imagem colada de um slide não tem diff e envelhece sem ninguém notar.
- Um **modelo** lista elementos e relações uma vez. As visões, como contexto e contêineres, saem desse modelo único.
- Um script pode conferir o modelo: no exemplo, um elemento desconhecido ou a falta de rótulo para o build.
- Desenhe no build, para a imagem publicada ser a do repositório.
- O custo: você controla menos o layout, e o time aprende uma sintaxe.
```

```panel
kind = "flow"
title = "Do texto à imagem"
steps = ["editar o modelo", "revisão do pull request", "build confere e desenha", "diagrama publicado"]
```

## DiagramaComoCodigo.java

```java
import java.util.*;

public class DiagramaComoCodigo {
    record Elemento(String id, String nome, String tipo) {}
    record Ligacao(String de, String para, String rotulo) {}

    // um modelo, desenhado como texto Mermaid; uma ligacao ruim para o build
    static String desenhar(List<Elemento> elementos, List<Ligacao> ligacoes) {
        Set<String> ids = new HashSet<>();
        StringBuilder saida = new StringBuilder("flowchart LR\n");
        for (Elemento e : elementos) {
            ids.add(e.id());
            saida.append("  " + e.id() + "[\"" + e.nome() + " (" + e.tipo() + ")\"]\n");
        }
        for (Ligacao l : ligacoes) {
            if (!ids.contains(l.de()) || !ids.contains(l.para()))
                throw new IllegalStateException("elemento desconhecido em " + l.de() + " -> " + l.para());
            if (l.rotulo().isBlank())
                throw new IllegalStateException("sem rotulo em " + l.de() + " -> " + l.para());
            saida.append("  " + l.de() + " -->|" + l.rotulo() + "| " + l.para() + "\n");
        }
        return saida.toString();
    }

    public static void main(String[] args) {
        List<Elemento> elementos = List.of(
            new Elemento("app", "App do leitor", "app web"),
            new Elemento("api", "API de emprestimos", "servico"),
            new Elemento("bd", "Banco de emprestimos", "banco de dados"));
        List<Ligacao> boas = List.of(
            new Ligacao("app", "api", "pede emprestimos, HTTPS"),
            new Ligacao("api", "bd", "le e grava emprestimos, SQL"));
        System.out.print(desenhar(elementos, boas));
        List<Ligacao> ruins = List.of(new Ligacao("app", "api", " "));
        try {
            desenhar(elementos, ruins);
        } catch (IllegalStateException e) {
            System.out.println("build parou: " + e.getMessage());
        }
    }
}
```

```output
flowchart LR
  app["App do leitor (app web)"]
  api["API de emprestimos (servico)"]
  bd["Banco de emprestimos (banco de dados)"]
  app -->|pede emprestimos, HTTPS| api
  api -->|le e grava emprestimos, SQL| bd
build parou: sem rotulo em app -> api
```

```notes
16 = "Uma ligação para um elemento que não está no modelo para o build."
18 = "Uma ligação sem rótulo também."
20 = "A linha Mermaid é gerada a partir do modelo, nunca digitada à mão."
```

```go name=diagrama_como_codigo.go
package main

import (
	"fmt"
	"strings"
)

type Elemento struct{ ID, Nome, Tipo string }
type Ligacao struct{ De, Para, Rotulo string }

// um modelo, desenhado como texto Mermaid; uma ligação ruim para o build
func desenhar(elementos []Elemento, ligacoes []Ligacao) (string, error) {
	ids := map[string]bool{}
	var saida strings.Builder
	saida.WriteString("flowchart LR\n")
	for _, e := range elementos {
		ids[e.ID] = true
		fmt.Fprintf(&saida, "  %s[\"%s (%s)\"]\n", e.ID, e.Nome, e.Tipo)
	}
	for _, l := range ligacoes {
		if !ids[l.De] || !ids[l.Para] {
			return "", fmt.Errorf("elemento desconhecido em %s -> %s", l.De, l.Para)
		}
		if strings.TrimSpace(l.Rotulo) == "" {
			return "", fmt.Errorf("sem rótulo em %s -> %s", l.De, l.Para)
		}
		fmt.Fprintf(&saida, "  %s -->|%s| %s\n", l.De, l.Rotulo, l.Para)
	}
	return saida.String(), nil
}

func main() {
	elementos := []Elemento{
		{"app", "App do leitor", "app web"},
		{"api", "API de empréstimos", "serviço"},
		{"bd", "Banco de empréstimos", "banco de dados"},
	}
	boas := []Ligacao{
		{"app", "api", "pede empréstimos, HTTPS"},
		{"api", "bd", "lê e grava empréstimos, SQL"},
	}
	diagrama, err := desenhar(elementos, boas)
	if err != nil {
		panic(err)
	}
	fmt.Print(diagrama)
	ruins := []Ligacao{{"app", "api", " "}}
	if _, err := desenhar(elementos, ruins); err != nil {
		fmt.Println("build parou:", err)
	}
}
```

```output
flowchart LR
  app["App do leitor (app web)"]
  api["API de empréstimos (serviço)"]
  bd["Banco de empréstimos (banco de dados)"]
  app -->|pede empréstimos, HTTPS| api
  api -->|lê e grava empréstimos, SQL| bd
build parou: sem rótulo em app -> api
```

```notes
22 = "Uma ligação para um elemento que não está no modelo para o build."
25 = "Uma ligação sem rótulo também."
27 = "A linha Mermaid é gerada a partir do modelo, nunca digitada à mão."
```

```python name=diagrama_como_codigo.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Elemento:
    id: str
    nome: str
    tipo: str


@dataclass(frozen=True)
class Ligacao:
    de: str
    para: str
    rotulo: str


# um modelo, desenhado como texto Mermaid; uma ligação ruim para o build
def desenhar(elementos: list[Elemento], ligacoes: list[Ligacao]) -> str:
    ids = {e.id for e in elementos}
    linhas = ["flowchart LR"]
    linhas += [f'  {e.id}["{e.nome} ({e.tipo})"]' for e in elementos]
    for ligacao in ligacoes:
        onde = f"{ligacao.de} -> {ligacao.para}"
        if not {ligacao.de, ligacao.para} <= ids:
            raise ValueError(f"elemento desconhecido em {onde}")
        if not ligacao.rotulo.strip():
            raise ValueError(f"sem rotulo em {onde}")
        linhas.append(f"  {ligacao.de} -->|{ligacao.rotulo}| {ligacao.para}")
    return "\n".join(linhas)


elementos = [
    Elemento("app", "App do leitor", "app web"),
    Elemento("api", "API de emprestimos", "servico"),
    Elemento("bd", "Banco de emprestimos", "banco de dados"),
]
boas = [
    Ligacao("app", "api", "pede emprestimos, HTTPS"),
    Ligacao("api", "bd", "le e grava emprestimos, SQL"),
]
print(desenhar(elementos, boas))
try:
    desenhar(elementos, [Ligacao("app", "api", " ")])
except ValueError as erro:
    print("build parou:", erro)
```

```output
flowchart LR
  app["App do leitor (app web)"]
  api["API de emprestimos (servico)"]
  bd["Banco de emprestimos (banco de dados)"]
  app -->|pede emprestimos, HTTPS| api
  api -->|le e grava emprestimos, SQL| bd
build parou: sem rotulo em app -> api
```

```notes
25 = "Uma ligação para um elemento que não está no modelo para o build."
27 = "Uma ligação sem rótulo também."
29 = "A linha Mermaid é gerada a partir do modelo, nunca digitada à mão."
```

```typescript name=diagrama-como-codigo.ts
type Caixa = { id: string; nome: string; tipo: string };
type Ligacao = { de: string; para: string; rotulo: string };

// um modelo, desenhado como texto Mermaid; uma ligação ruim para o build
function desenhar(caixas: Caixa[], ligacoes: Ligacao[]): string {
  const ids = new Set(caixas.map((caixa) => caixa.id));
  const linhas = ["flowchart LR"];
  for (const caixa of caixas) {
    linhas.push(`  ${caixa.id}["${caixa.nome} (${caixa.tipo})"]`);
  }
  for (const { de, para, rotulo } of ligacoes) {
    if (!ids.has(de) || !ids.has(para)) {
      throw new Error(`elemento desconhecido em ${de} -> ${para}`);
    }
    if (rotulo.trim() === "") {
      throw new Error(`sem rótulo em ${de} -> ${para}`);
    }
    linhas.push(`  ${de} -->|${rotulo}| ${para}`);
  }
  return linhas.join("\n");
}

const caixas: Caixa[] = [
  { id: "app", nome: "App do leitor", tipo: "app web" },
  { id: "api", nome: "API de empréstimos", tipo: "serviço" },
  { id: "bd", nome: "Banco de empréstimos", tipo: "banco de dados" },
];
const boas: Ligacao[] = [
  { de: "app", para: "api", rotulo: "pede empréstimos, HTTPS" },
  { de: "api", para: "bd", rotulo: "lê e grava empréstimos, SQL" },
];
console.log(desenhar(caixas, boas));
try {
  desenhar(caixas, [{ de: "app", para: "api", rotulo: " " }]);
} catch (erro) {
  if (!(erro instanceof Error)) throw erro;
  console.log(`build parou: ${erro.message}`);
}
```

```output
flowchart LR
  app["App do leitor (app web)"]
  api["API de empréstimos (serviço)"]
  bd["Banco de empréstimos (banco de dados)"]
  app -->|pede empréstimos, HTTPS| api
  api -->|lê e grava empréstimos, SQL| bd
build parou: sem rótulo em app -> api
```

```notes
12 = "Uma ligação para um elemento que não está no modelo para o build."
15 = "Uma ligação sem rótulo também."
18 = "A linha Mermaid é gerada a partir do modelo, nunca digitada à mão."
```

```kotlin name=diagrama_como_codigo.kt
data class Elemento(val id: String, val nome: String, val tipo: String)
data class Ligacao(val de: String, val para: String, val rotulo: String)

// um modelo, desenhado como texto Mermaid; uma ligação ruim para o build
fun desenhar(elementos: List<Elemento>, ligacoes: List<Ligacao>): String {
    val ids = elementos.map { it.id }.toSet()
    return buildString {
        appendLine("flowchart LR")
        for ((id, nome, tipo) in elementos) {
            appendLine("""  $id["$nome ($tipo)"]""")
        }
        for ((de, para, rotulo) in ligacoes) {
            check(de in ids && para in ids) {
                "elemento desconhecido em $de -> $para"
            }
            check(rotulo.isNotBlank()) { "sem rótulo em $de -> $para" }
            appendLine("  $de -->|$rotulo| $para")
        }
    }
}

fun main() {
    val elementos = listOf(
        Elemento("app", "App do leitor", "app web"),
        Elemento("api", "API de empréstimos", "serviço"),
        Elemento("bd", "Banco de empréstimos", "banco de dados"),
    )
    val boas = listOf(
        Ligacao("app", "api", "pede empréstimos, HTTPS"),
        Ligacao("api", "bd", "lê e grava empréstimos, SQL"),
    )
    print(desenhar(elementos, boas))
    try {
        desenhar(elementos, listOf(Ligacao("app", "api", " ")))
    } catch (e: IllegalStateException) {
        println("build parou: ${e.message}")
    }
}
```

```output
flowchart LR
  app["App do leitor (app web)"]
  api["API de empréstimos (serviço)"]
  bd["Banco de empréstimos (banco de dados)"]
  app -->|pede empréstimos, HTTPS| api
  api -->|lê e grava empréstimos, SQL| bd
build parou: sem rótulo em app -> api
```

```notes
13 = "Uma ligação para um elemento que não está no modelo para o build."
16 = "Uma ligação sem rótulo também."
17 = "A linha Mermaid é gerada a partir do modelo, nunca digitada à mão."
```

```csharp name=diagrama_como_codigo.cs
Elemento[] elementos =
[
    new("app", "App do leitor", "app web"),
    new("api", "API de empréstimos", "serviço"),
    new("bd", "Banco de empréstimos", "banco de dados"),
];
Ligacao[] boas =
[
    new("app", "api", "pede empréstimos, HTTPS"),
    new("api", "bd", "lê e grava empréstimos, SQL"),
];
Console.WriteLine(Diagrama.Desenhar(elementos, boas));
try
{
    Diagrama.Desenhar(elementos, [new("app", "api", " ")]);
}
catch (InvalidOperationException e)
{
    Console.WriteLine($"build parou: {e.Message}");
}

record Elemento(string Id, string Nome, string Tipo);
record Ligacao(string De, string Para, string Rotulo);

static class Diagrama
{
    // um modelo, desenhado em Mermaid; uma ligação ruim para o build
    public static string Desenhar(Elemento[] elementos, Ligacao[] ligacoes)
    {
        var ids = elementos.Select(e => e.Id).ToHashSet();
        List<string> linhas = ["flowchart LR"];
        foreach (var (id, nome, tipo) in elementos)
            linhas.Add($"  {id}[\"{nome} ({tipo})\"]");
        foreach (var (de, para, rotulo) in ligacoes)
        {
            if (!ids.Contains(de) || !ids.Contains(para))
                throw new InvalidOperationException(
                    $"elemento desconhecido em {de} -> {para}");
            if (string.IsNullOrWhiteSpace(rotulo))
                throw new InvalidOperationException(
                    $"sem rótulo em {de} -> {para}");
            linhas.Add($"  {de} -->|{rotulo}| {para}");
        }
        return string.Join('\n', linhas);
    }
}
```

```output
flowchart LR
  app["App do leitor (app web)"]
  api["API de empréstimos (serviço)"]
  bd["Banco de empréstimos (banco de dados)"]
  app -->|pede empréstimos, HTTPS| api
  api -->|lê e grava empréstimos, SQL| bd
build parou: sem rótulo em app -> api
```

```notes
36 = "Uma ligação para um elemento que não está no modelo para o build."
39 = "Uma ligação sem rótulo também."
42 = "A linha do Mermaid é gerada do modelo, nunca escrita à mão."
```

## incident-drift.txt

{{quiz:c3-incident-1}}

# Um diagrama e um ADR

- Um diagrama mostra a estrutura de agora. Um ADR diz por que ela é assim e o que se abriu mão.
- Um diagrama merece seu lugar quando responde a uma pergunta que alguém faz de verdade.
- Ligue um ao outro, e mude o diagrama no mesmo pull request do código.

## idea.md

```md
# Um diagrama e um ADR
- Um diagrama diz **o quê** é a estrutura hoje. Um **ADR** diz **por quê**, e do que o time abriu mão. Um não substitui o outro.
- Um diagrama **merece seu lugar** quando responde a uma pergunta que as pessoas fazem de verdade: integrar alguém ao time, revisar uma mudança que cruza fronteiras, achar quem sofre com uma queda.
- Um diagrama a que ninguém recorre custa manutenção e não devolve nada. Apague.
- Um ADR aceito nunca é editado: um novo o substitui. Um diagrama é o oposto: muda com o código e mostra só o presente.
- Ligue nos dois sentidos. O ADR nomeia a visão que afeta. A legenda do diagrama nomeia o número do ADR e a data ou o commit em que foi desenhado.
- Quando a estrutura muda, o código, o diagrama e o ADR vão no mesmo pull request.
- Um diagrama de proposta fica no design doc, marcado "proposto", e só troca o atual quando a mudança for ao ar.
```

```panel
kind = "table"
title = "Quem responde"
header = ["Pergunta", "Use"]
rows = [
  ["quem fala com quem hoje?", "diagrama"],
  ["por que escolhemos uma fila?", "ADR"],
  ["do que abrimos mão?", "ADR"],
  ["como o sistema está agora?", "diagrama"],
]
```

## incident-why.txt

{{quiz:c4-incident-1}}

# Extra: visões além dos quatro níveis

- Algumas perguntas são sobre ordem ou lugar, não sobre estrutura.
- Uma visão dinâmica numera os passos de um cenário. Uma visão de implantação mostra onde os contêineres rodam.
- Uma visão de panorama mostra todos os sistemas de uma organização.

## idea.md

```md
# Visões além dos quatro níveis
- **Visão dinâmica**: os passos de um cenário, numerados, sobre as mesmas caixas. Use quando a pergunta é "em que ordem?".
- **Visão de implantação**: onde cada contêiner roda, como em quais máquinas ou regiões. Use quando a pergunta é "onde?".
- **Panorama de sistemas**: o contexto de muitos sistemas num desenho só. Use quando a pergunta é "o que mais existe na empresa?".
- Todas reaproveitam os nomes do modelo estrutural. Uma caixa com nomes diferentes em duas visões confunde todo mundo.
- Mantenha cada visão num cenário ou num ambiente. Um desenho que tenta mostrar todos não mostra nenhum.
```

```panel
kind = "table"
title = "Qual visão"
header = ["Pergunta", "Visão"]
rows = [
  ["em que ordem as chamadas acontecem?", "dinâmica"],
  ["quais máquinas rodam a API?", "implantação"],
  ["quais sistemas existem na empresa?", "panorama"],
]
```
