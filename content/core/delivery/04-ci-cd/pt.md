+++
title = "CI/CD"
npc = "Seu Correia"
hello = [
  "Na minha esteira nada pula etapa: solda, teste, lacre, pátio.",
  "E a carga que chega ao navio é a mesma que foi conferida no pátio.",
]
after = "Carga nova vai ao navio aos poucos. Balançou, volta para o pátio."

[techniques.build-once]
name = "Build once, deploy many"
desc = "Construa a imagem uma vez, no commit, e promova o mesmo digest de staging até produção."

[techniques.expand-contract]
name = "Expand/contract no banco"
desc = "Primeiro acrescenta, depois migra, só no fim remove: o esquema serve às duas versões durante o deploy."

[techniques.canary-baseline]
name = "Canary contra a estável"
desc = "Compare o erro do canary com o da estável no mesmo intervalo, com amostra mínima, e não com um limite fixo."
+++

# A esteira e o pacote único

- CI integra pouco e sempre: cada push roda build e testes. Entrega contínua termina num botão humano; implantação contínua não tem botão.
- Build once, deploy many: a imagem nasce uma vez, e o mesmo digest passa por staging e produção.
- Reconstruir para produção, ou usar a tag latest, é rodar um artefato que ninguém testou.

## ideia.md

```md
# A esteira leva um pacote só
- **CI** (Continuous Integration, Integração Contínua): integrar na main com frequência. Cada push roda build e testes.
- **Entrega contínua** termina num botão humano. **Implantação contínua** não tem botão. A sigla **CD** (Continuous Delivery ou Deployment, Entrega ou Implantação Contínua) serve para as duas.
- **Build once, deploy many**: a imagem nasce uma vez, no commit. O mesmo digest vai para staging e produção.
- Entre ambientes muda só a configuração, vinda de fora da imagem.
```

```notes
2 = "Pipeline de 40 minutos faz o time juntar mudanças grandes. Mantenha a esteira rápida."
4 = "Tag é nome que se move: `latest` muda a cada build e cada nó baixa a da hora em que sobe. O digest, hash do conteúdo, não muda."
```

```panel
kind = "flow"
title = "O pipeline de um serviço web"
caption = "Testcontainers no lugar do H2 ou do SQLite é assunto do mestre de testes."
steps = [
  "build",
  "testes",
  "análise",
  "imagem",
  "staging",
  "aprovação",
  "produção",
]
```

## Esteira.java

```java
import java.security.MessageDigest;
import java.util.*;

public class Esteira {
    static String digest(String s) throws Exception {
        var md = MessageDigest.getInstance("SHA-256");
        byte[] h = md.digest(s.getBytes("UTF-8"));
        return "sha256:" + HexFormat.of()
            .formatHex(h, 0, 6);
    }

    static void rodar(String commit, Set<String> falha)
            throws Exception {
        System.out.println("== commit " + commit);
        // build once: a imagem nasce uma vez só
        String img = "pedidos@" + digest(commit);
        for (String etapa : List.of("build",
                "testes", "imagem", "staging",
                "smoke", "producao")) {
            if (falha.contains(etapa)) {
                System.out.println("  X " + etapa
                    + ": esteira para aqui");
                return;
            }
            boolean deploy = etapa.equals("staging")
                || etapa.equals("producao");
            System.out.println("  ok " + etapa
                + (deploy ? " <- " + img : ""));
        }
    }

    public static void main(String[] a)
            throws Exception {
        rodar("a1b2c3d", Set.of());
        rodar("e4f5a6b", Set.of("testes"));
    }
}
```

```output
== commit a1b2c3d
  ok build
  ok testes
  ok imagem
  ok staging <- pedidos@sha256:c660617cef9b
  ok smoke
  ok producao <- pedidos@sha256:c660617cef9b
== commit e4f5a6b
  ok build
  X testes: esteira para aqui
```

```notes
16 = "A imagem nasce uma vez, antes de qualquer ambiente. O digest vem do commit."
28 = "Staging e produção recebem o MESMO digest: o que foi testado é o que vai para o ar."
```

```kotlin name=esteira.kt
import java.security.MessageDigest

fun digest(s: String): String {
    val md = MessageDigest.getInstance("SHA-256")
    val h = md.digest(s.toByteArray())
    return "sha256:" + h.toHexString(0, 6)
}

fun rodar(commit: String, falha: Set<String>) {
    println("== commit $commit")
    // build once: a imagem nasce uma vez só
    val img = "pedidos@" + digest(commit)
    for (etapa in listOf("build", "testes", "imagem",
            "staging", "smoke", "producao")) {
        if (etapa in falha) {
            println("  X $etapa: esteira para aqui")
            return
        }
        val deploy = etapa == "staging" || etapa == "producao"
        println("  ok $etapa" + if (deploy) " <- $img" else "")
    }
}

fun main() {
    rodar("a1b2c3d", emptySet())
    rodar("e4f5a6b", setOf("testes"))
}
```

```output
== commit a1b2c3d
  ok build
  ok testes
  ok imagem
  ok staging <- pedidos@sha256:c660617cef9b
  ok smoke
  ok producao <- pedidos@sha256:c660617cef9b
== commit e4f5a6b
  ok build
  X testes: esteira para aqui
```

```notes
12 = "A imagem nasce uma vez, antes de qualquer ambiente. O digest vem do commit."
20 = "Staging e produção recebem o MESMO digest: o que foi testado é o que vai para o ar."
```

```python name=esteira.py
from hashlib import sha256

ETAPAS = ["build", "testes", "imagem",
          "staging", "smoke", "producao"]


def digest(commit: str) -> str:
    return "sha256:" + sha256(commit.encode()).hexdigest()[:12]


def rodar(commit: str, falha: set[str]) -> None:
    print("== commit", commit)
    # build once: a imagem nasce uma vez só
    imagem = f"pedidos@{digest(commit)}"
    for etapa in ETAPAS:
        if etapa in falha:
            print(f"  X {etapa}: esteira para aqui")
            return
        deploy = etapa in ("staging", "producao")
        print(f"  ok {etapa}" + (f" <- {imagem}" if deploy else ""))


rodar("a1b2c3d", set())
rodar("e4f5a6b", {"testes"})
```

```output
== commit a1b2c3d
  ok build
  ok testes
  ok imagem
  ok staging <- pedidos@sha256:c660617cef9b
  ok smoke
  ok producao <- pedidos@sha256:c660617cef9b
== commit e4f5a6b
  ok build
  X testes: esteira para aqui
```

```notes
14 = "A imagem nasce uma vez, antes de qualquer ambiente. O digest vem do commit."
19 = "Staging e produção recebem o MESMO digest: o que foi testado é o que vai para o ar."
```

```go name=esteira.go
package main

import (
	"crypto/sha256"
	"fmt"
)

func digest(commit string) string {
	h := sha256.Sum256([]byte(commit))
	return fmt.Sprintf("sha256:%x", h[:6])
}

func rodar(commit string, falha string) {
	fmt.Println("== commit", commit)
	// build once: a imagem nasce uma vez só
	imagem := "pedidos@" + digest(commit)
	for _, etapa := range []string{"build", "testes",
		"imagem", "staging", "smoke", "producao"} {
		if etapa == falha {
			fmt.Printf("  X %s: esteira para aqui\n", etapa)
			return
		}
		sufixo := ""
		if etapa == "staging" || etapa == "producao" {
			sufixo = " <- " + imagem
		}
		fmt.Println("  ok " + etapa + sufixo)
	}
}

func main() {
	rodar("a1b2c3d", "")
	rodar("e4f5a6b", "testes")
}
```

```output
== commit a1b2c3d
  ok build
  ok testes
  ok imagem
  ok staging <- pedidos@sha256:c660617cef9b
  ok smoke
  ok producao <- pedidos@sha256:c660617cef9b
== commit e4f5a6b
  ok build
  X testes: esteira para aqui
```

```notes
16 = "A imagem nasce uma vez, antes de qualquer ambiente. O digest vem do commit."
25 = "Staging e produção recebem o MESMO digest: o que foi testado é o que vai para o ar."
```

```typescript name=esteira.ts
import { createHash } from "node:crypto";

const ETAPAS = ["build", "testes", "imagem",
  "staging", "smoke", "producao"];

function digest(commit: string): string {
  const hex = createHash("sha256").update(commit).digest("hex");
  return `sha256:${hex.slice(0, 12)}`;
}

function rodar(commit: string, falha: Set<string>): void {
  console.log(`== commit ${commit}`);
  // build once: a imagem nasce uma vez só
  const imagem = `pedidos@${digest(commit)}`;
  for (const etapa of ETAPAS) {
    if (falha.has(etapa)) {
      console.log(`  X ${etapa}: esteira para aqui`);
      return;
    }
    const deploy = etapa === "staging" || etapa === "producao";
    console.log(`  ok ${etapa}` + (deploy ? ` <- ${imagem}` : ""));
  }
}

rodar("a1b2c3d", new Set());
rodar("e4f5a6b", new Set(["testes"]));
```

```output
== commit a1b2c3d
  ok build
  ok testes
  ok imagem
  ok staging <- pedidos@sha256:c660617cef9b
  ok smoke
  ok producao <- pedidos@sha256:c660617cef9b
== commit e4f5a6b
  ok build
  X testes: esteira para aqui
```

```notes
14 = "A imagem nasce uma vez, antes de qualquer ambiente. O digest vem do commit."
21 = "Staging e produção recebem o MESMO digest: o que foi testado é o que vai ao ar."
```

```cpp name=esteira.cpp
#include <array>
#include <bit>
#include <cstdint>
#include <format>
#include <print>
#include <set>
#include <string>

// SHA-256 feito a mao (a std nao tem); vale ate 55 bytes
std::string digest(const std::string& s) {
    std::array<std::uint32_t, 64> k{
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2};
    std::array<std::uint8_t, 64> m{};
    for (std::size_t i = 0; i < s.size(); i++)
        m[i] = static_cast<std::uint8_t>(s[i]);
    m[s.size()] = 0x80;
    m[62] = static_cast<std::uint8_t>(s.size() * 8 >> 8);
    m[63] = static_cast<std::uint8_t>(s.size() * 8);

    std::uint32_t w[64]{};
    for (int i = 0; i < 64; i++)
        w[i / 4] = w[i / 4] << 8 | m[i];
    for (int i = 16; i < 64; i++) {
        auto s0 = std::rotr(w[i - 15], 7) ^ std::rotr(w[i - 15], 18) ^ (w[i - 15] >> 3);
        auto s1 = std::rotr(w[i - 2], 17) ^ std::rotr(w[i - 2], 19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16] + s0 + w[i - 7] + s1;
    }
    std::uint32_t a = 0x6a09e667, b = 0xbb67ae85, c = 0x3c6ef372, d = 0xa54ff53a;
    std::uint32_t e = 0x510e527f, f = 0x9b05688c, g = 0x1f83d9ab, h = 0x5be0cd19;
    std::uint32_t h0 = a, h1 = b;
    for (int i = 0; i < 64; i++) {
        auto t1 = h + (std::rotr(e, 6) ^ std::rotr(e, 11) ^ std::rotr(e, 25)) +
                  ((e & f) ^ (~e & g)) + k[i] + w[i];
        auto t2 =
            (std::rotr(a, 2) ^ std::rotr(a, 13) ^ std::rotr(a, 22)) + ((a & b) ^ (a & c) ^ (b & c));
        h = g, g = f, f = e, e = d + t1, d = c, c = b, b = a, a = t1 + t2;
    }
    return std::format("sha256:{:08x}{:04x}", h0 + a, (h1 + b) >> 16);
}

void rodar(const std::string& commit, const std::set<std::string>& falham) {
    std::println("== commit {}", commit);
    // build once: a imagem nasce uma vez so
    std::string img = "pedidos@" + digest(commit);
    for (std::string etapa : {"build", "testes", "imagem", "staging", "smoke", "producao"}) {
        if (falham.contains(etapa)) {
            std::println("  X {}: esteira para aqui", etapa);
            return;
        }
        bool deploy = etapa == "staging" || etapa == "producao";
        std::println("  ok {}{}", etapa, deploy ? " <- " + img : "");
    }
}

int main() {
    rodar("a1b2c3d", {});
    rodar("e4f5a6b", {"testes"});
}
```

```output
== commit a1b2c3d
  ok build
  ok testes
  ok imagem
  ok staging <- pedidos@sha256:c660617cef9b
  ok smoke
  ok producao <- pedidos@sha256:c660617cef9b
== commit e4f5a6b
  ok build
  X testes: esteira para aqui
```

```notes
53 = "A imagem nasce uma vez, antes de qualquer ambiente. O digest vem do commit."
60 = "Staging e produção recebem o MESMO digest: o que foi testado é o que vai para o ar."
```

## incidente-commit.log

{{quiz:c1-incident-1}}

# Quem vê a versão nova primeiro

- Rolling é o padrão do Kubernetes: as duas versões atendem juntas, e voltar é outro rolling.
- Blue-green vira e volta trocando a rota, em segundos, pelo dobro de capacidade.
- Canary expõe uma fração e compara com a estável do mesmo intervalo, nunca com um limite fixo. O rollback é peso 0%.

## ideia.md

```md
# Quem vê a versão nova primeiro
- **Recreate**: derruba tudo e sobe. Tem queda.
- **Rolling**: troca os pods aos poucos. As duas versões atendem juntas.
- **Blue-green**: dois ambientes, e a virada é a rota. Volta em segundos, custa o dobro.
- **Canary**: uma fração do tráfego, comparada com a estável.
- A escolha é o tamanho do estrago contra a velocidade da virada.
```

```notes
4 = "Blue-green e canary costumam dividir o mesmo banco. Guarde isso para o capítulo 3."
```

```panel
kind = "table"
title = "Estratégias"
header = ["Estratégia", "Quem vê", "Rollback"]
rows = [
  ["Recreate", "todos, depois de uma queda", "outro deploy, com outra queda"],
  ["Rolling", "fatia crescente", "outro rolling, no mesmo tempo"],
  ["Blue-green", "todos, na virada", "rota de volta, em segundos"],
  ["Canary", "fração escolhida", "peso volta a 0%"],
]
```

## AnaliseCanary.java

```java
import java.util.List;
import java.util.Locale;

public class AnaliseCanary {
    record Janela(int peso, long reqE, long errE,
                  long reqC, long errC) {}

    static final long AMOSTRA_MINIMA = 500;
    static final double MARGEM = 0.01;
    static final int FALHAS_TOLERADAS = 1;

    static String avaliar(Janela j) {
        if (j.reqC() < AMOSTRA_MINIMA)
            return "INCONCLUSIVO";
        double estavel = (double) j.errE() / j.reqE();
        double canary = (double) j.errC() / j.reqC();
        return canary <= estavel + MARGEM
            ? "PASSOU" : "FALHOU";
    }

    static void executar(String nome, List<Janela> js) {
        System.out.println("== " + nome);
        int falhas = 0;
        for (var j : js) {
            var v = avaliar(j);
            System.out.printf(Locale.ROOT,
                "peso %2d%% | estável %.2f%% | "
                + "canary %.2f%% (%d req) -> %s%n",
                j.peso(), 100.0 * j.errE() / j.reqE(),
                100.0 * j.errC() / j.reqC(),
                j.reqC(), v);
            if (v.equals("FALHOU")
                    && ++falhas > FALHAS_TOLERADAS) {
                System.out.println("ROLLBACK: peso 0%");
                return;
            }
            if (v.equals("PASSOU")) falhas = 0;
        }
        System.out.println("PROMOVIDO");
    }

    public static void main(String[] a) {
        executar("bug que só aparece com carga", List.of(
            new Janela(5, 19_000, 95, 1_000, 7),
            new Janela(25, 15_000, 75, 5_000, 160),
            new Janela(25, 15_000, 78, 5_000, 410),
            new Janela(50, 10_000, 50, 10_000, 1_200)));
        executar("madrugada com pouco tráfego", List.of(
            new Janela(5, 2_280, 11, 120, 3),
            new Janela(5, 11_400, 57, 600, 3)));
    }
}
```

```output
== bug que só aparece com carga
peso  5% | estável 0.50% | canary 0.70% (1000 req) -> PASSOU
peso 25% | estável 0.50% | canary 3.20% (5000 req) -> FALHOU
peso 25% | estável 0.52% | canary 8.20% (5000 req) -> FALHOU
ROLLBACK: peso 0%
== madrugada com pouco tráfego
peso  5% | estável 0.48% | canary 2.50% (120 req) -> INCONCLUSIVO
peso  5% | estável 0.50% | canary 0.50% (600 req) -> PASSOU
PROMOVIDO
```

```notes
13 = "Com 120 requisições, 1 erro vale quase 1 ponto percentual. Amostra pequena engana."
17 = "Compara com a estável do mesmo intervalo: banco lento para todos não é culpa do canary."
34 = "A estável nunca saiu do ar. Rollback é só roteamento."
45 = "O pool pequeno só estoura com carga: a 5% passa, a 25% falha. Por isso o peso sobe em etapas."
```

```kotlin name=analise_canary.kt
import java.util.Locale

data class Janela(val peso: Int, val reqE: Long, val errE: Long,
    val reqC: Long, val errC: Long)

const val AMOSTRA_MINIMA = 500L
const val MARGEM = 0.01
const val FALHAS_TOLERADAS = 1

fun avaliar(j: Janela): String {
    if (j.reqC < AMOSTRA_MINIMA) return "INCONCLUSIVO"
    val estavel = j.errE.toDouble() / j.reqE
    val canary = j.errC.toDouble() / j.reqC
    return if (canary <= estavel + MARGEM) "PASSOU" else "FALHOU"
}

fun executar(nome: String, js: List<Janela>) {
    println("== $nome")
    var falhas = 0
    for (j in js) {
        val v = avaliar(j)
        println("peso %2d%% | estável %.2f%% | canary %.2f%% (%d req) -> %s"
            .format(Locale.ROOT, j.peso, 100.0 * j.errE / j.reqE,
                100.0 * j.errC / j.reqC, j.reqC, v))
        if (v == "FALHOU" && ++falhas > FALHAS_TOLERADAS) {
            println("ROLLBACK: peso 0%")
            return
        }
        if (v == "PASSOU") falhas = 0
    }
    println("PROMOVIDO")
}

fun main() {
    executar("bug que só aparece com carga", listOf(
        Janela(5, 19_000, 95, 1_000, 7),
        Janela(25, 15_000, 75, 5_000, 160),
        Janela(25, 15_000, 78, 5_000, 410),
        Janela(50, 10_000, 50, 10_000, 1_200)))
    executar("madrugada com pouco tráfego", listOf(
        Janela(5, 2_280, 11, 120, 3),
        Janela(5, 11_400, 57, 600, 3)))
}
```

```output
== bug que só aparece com carga
peso  5% | estável 0.50% | canary 0.70% (1000 req) -> PASSOU
peso 25% | estável 0.50% | canary 3.20% (5000 req) -> FALHOU
peso 25% | estável 0.52% | canary 8.20% (5000 req) -> FALHOU
ROLLBACK: peso 0%
== madrugada com pouco tráfego
peso  5% | estável 0.48% | canary 2.50% (120 req) -> INCONCLUSIVO
peso  5% | estável 0.50% | canary 0.50% (600 req) -> PASSOU
PROMOVIDO
```

```notes
6 = "Com 120 requisições, 1 erro vale quase 1 ponto percentual. Amostra pequena engana."
14 = "Compara com a estável do mesmo intervalo: banco lento para todos não é culpa do canary."
26 = "A estável nunca saiu do ar. Rollback é só roteamento."
37 = "O pool pequeno só estoura com carga: a 5% passa, a 25% falha. Por isso o peso sobe em etapas."
```

```python name=analise_canary.py
from typing import NamedTuple


class Janela(NamedTuple):
    peso: int
    req_e: int  # estável
    err_e: int
    req_c: int  # canary
    err_c: int


AMOSTRA_MINIMA = 500
MARGEM = 0.01
FALHAS_TOLERADAS = 1


def avaliar(j: Janela) -> str:
    if j.req_c < AMOSTRA_MINIMA:
        return "INCONCLUSIVO"
    ok = j.err_c / j.req_c <= j.err_e / j.req_e + MARGEM
    return "PASSOU" if ok else "FALHOU"


def executar(nome: str, janelas: list[Janela]) -> None:
    print("==", nome)
    falhas = 0
    for j in janelas:
        v = avaliar(j)
        print(f"peso {j.peso:2}% | "
              f"estável {j.err_e / j.req_e:.2%} | "
              f"canary {j.err_c / j.req_c:.2%} "
              f"({j.req_c} req) -> {v}")
        if v == "FALHOU":
            falhas += 1
            if falhas > FALHAS_TOLERADAS:
                print("ROLLBACK: peso 0%")
                return
        elif v == "PASSOU":
            falhas = 0
    print("PROMOVIDO")


executar("bug que só aparece com carga", [
    Janela(5, 19_000, 95, 1_000, 7),
    Janela(25, 15_000, 75, 5_000, 160),
    Janela(25, 15_000, 78, 5_000, 410),
    Janela(50, 10_000, 50, 10_000, 1_200)])
executar("madrugada com pouco tráfego", [
    Janela(5, 2_280, 11, 120, 3),
    Janela(5, 11_400, 57, 600, 3)])
```

```output
== bug que só aparece com carga
peso  5% | estável 0.50% | canary 0.70% (1000 req) -> PASSOU
peso 25% | estável 0.50% | canary 3.20% (5000 req) -> FALHOU
peso 25% | estável 0.52% | canary 8.20% (5000 req) -> FALHOU
ROLLBACK: peso 0%
== madrugada com pouco tráfego
peso  5% | estável 0.48% | canary 2.50% (120 req) -> INCONCLUSIVO
peso  5% | estável 0.50% | canary 0.50% (600 req) -> PASSOU
PROMOVIDO
```

```notes
12 = "Com 120 requisições, 1 erro vale quase 1 ponto percentual. Amostra pequena engana."
20 = "Compara com a estável do mesmo intervalo: banco lento para todos não é culpa do canary."
36 = "A estável nunca saiu do ar. Rollback é só roteamento."
45 = "O pool pequeno só estoura com carga: a 5% passa, a 25% falha. Por isso o peso sobe em etapas."
```

```go name=analise_canary.go
package main

import "fmt"

type Janela struct {
	peso       int
	reqE, errE int // estável
	reqC, errC int // canary
}

const (
	amostraMinima   = 500
	margem          = 0.01
	falhasToleradas = 1
)

func taxa(erros, total int) float64 {
	return float64(erros) / float64(total)
}

func avaliar(j Janela) string {
	if j.reqC < amostraMinima {
		return "INCONCLUSIVO"
	}
	if taxa(j.errC, j.reqC) <= taxa(j.errE, j.reqE)+margem {
		return "PASSOU"
	}
	return "FALHOU"
}

func executar(nome string, janelas []Janela) {
	fmt.Println("==", nome)
	falhas := 0
	for _, j := range janelas {
		v := avaliar(j)
		fmt.Printf("peso %2d%% | estável %.2f%% | "+
			"canary %.2f%% (%d req) -> %s\n",
			j.peso, 100*taxa(j.errE, j.reqE),
			100*taxa(j.errC, j.reqC), j.reqC, v)
		switch v {
		case "FALHOU":
			falhas++
			if falhas > falhasToleradas {
				fmt.Println("ROLLBACK: peso 0%")
				return
			}
		case "PASSOU":
			falhas = 0
		}
	}
	fmt.Println("PROMOVIDO")
}

func main() {
	executar("bug que só aparece com carga", []Janela{
		{5, 19_000, 95, 1_000, 7},
		{25, 15_000, 75, 5_000, 160},
		{25, 15_000, 78, 5_000, 410},
		{50, 10_000, 50, 10_000, 1_200}})
	executar("madrugada com pouco tráfego", []Janela{
		{5, 2_280, 11, 120, 3},
		{5, 11_400, 57, 600, 3}})
}
```

```output
== bug que só aparece com carga
peso  5% | estável 0.50% | canary 0.70% (1000 req) -> PASSOU
peso 25% | estável 0.50% | canary 3.20% (5000 req) -> FALHOU
peso 25% | estável 0.52% | canary 8.20% (5000 req) -> FALHOU
ROLLBACK: peso 0%
== madrugada com pouco tráfego
peso  5% | estável 0.48% | canary 2.50% (120 req) -> INCONCLUSIVO
peso  5% | estável 0.50% | canary 0.50% (600 req) -> PASSOU
PROMOVIDO
```

```notes
12 = "Com 120 requisições, 1 erro vale quase 1 ponto percentual. Amostra pequena engana."
25 = "Compara com a estável do mesmo intervalo: banco lento para todos não é culpa do canary."
44 = "A estável nunca saiu do ar. Rollback é só roteamento."
57 = "O pool pequeno só estoura com carga: a 5% passa, a 25% falha. Por isso o peso sobe em etapas."
```

```typescript name=analise_canary.ts
type Janela = {
  peso: number;
  reqE: number; errE: number; // estável
  reqC: number; errC: number; // canary
};

const AMOSTRA_MINIMA = 500;
const MARGEM = 0.01;
const FALHAS_TOLERADAS = 1;

function avaliar(j: Janela): "PASSOU" | "FALHOU" | "INCONCLUSIVO" {
  if (j.reqC < AMOSTRA_MINIMA) return "INCONCLUSIVO";
  const ok = j.errC / j.reqC <= j.errE / j.reqE + MARGEM;
  return ok ? "PASSOU" : "FALHOU";
}

const porcento = (erros: number, total: number): string =>
  `${((100 * erros) / total).toFixed(2)}%`;

function executar(nome: string, janelas: Janela[]): void {
  console.log(`== ${nome}`);
  let falhas = 0;
  for (const j of janelas) {
    const v = avaliar(j);
    console.log(`peso ${String(j.peso).padStart(2)}% | ` +
      `estável ${porcento(j.errE, j.reqE)} | ` +
      `canary ${porcento(j.errC, j.reqC)} (${j.reqC} req) -> ${v}`);
    if (v === "FALHOU" && ++falhas > FALHAS_TOLERADAS) {
      console.log("ROLLBACK: peso 0%");
      return;
    }
    if (v === "PASSOU") falhas = 0;
  }
  console.log("PROMOVIDO");
}

const em = (peso: number, reqE: number, errE: number,
  reqC: number, errC: number): Janela =>
  ({ peso, reqE, errE, reqC, errC });

executar("bug que só aparece com carga", [
  em(5, 19_000, 95, 1_000, 7),
  em(25, 15_000, 75, 5_000, 160),
  em(25, 15_000, 78, 5_000, 410),
  em(50, 10_000, 50, 10_000, 1_200),
]);
executar("madrugada com pouco tráfego", [
  em(5, 2_280, 11, 120, 3),
  em(5, 11_400, 57, 600, 3),
]);
```

```output
== bug que só aparece com carga
peso  5% | estável 0.50% | canary 0.70% (1000 req) -> PASSOU
peso 25% | estável 0.50% | canary 3.20% (5000 req) -> FALHOU
peso 25% | estável 0.52% | canary 8.20% (5000 req) -> FALHOU
ROLLBACK: peso 0%
== madrugada com pouco tráfego
peso  5% | estável 0.48% | canary 2.50% (120 req) -> INCONCLUSIVO
peso  5% | estável 0.50% | canary 0.50% (600 req) -> PASSOU
PROMOVIDO
```

```notes
12 = "Com 120 requisições, 1 erro é quase 1 ponto. Amostra pequena engana."
13 = "Comparação no mesmo intervalo: um banco lento para todos não é culpa do canary."
29 = "A versão estável nunca saiu do ar. Rollback é só roteamento."
43 = "O pool pequeno só estoura com carga: 5% passa, 25% falha. Por isso o peso sobe em degraus."
```

```cpp name=analise_canary.cpp
#include <print>
#include <string>
#include <vector>

struct Janela {
    int peso;
    long req_s, err_s, req_c, err_c;
};

const long AMOSTRA_MINIMA = 500;
const double MARGEM = 0.01;
const int FALHAS_TOLERADAS = 1;

double taxa(long err, long req) { return static_cast<double>(err) / req; }

std::string avaliar(const Janela& w) {
    if (w.req_c < AMOSTRA_MINIMA)
        return "INCONCLUSIVO";
    double estavel = taxa(w.err_s, w.req_s);
    double canary = taxa(w.err_c, w.req_c);
    return canary <= estavel + MARGEM ? "PASSOU" : "FALHOU";
}

void executar(const std::string& nome, const std::vector<Janela>& janelas) {
    std::println("== {}", nome);
    int falhas = 0;
    for (const auto& w : janelas) {
        std::string v = avaliar(w);
        std::println("peso {:2}% | estavel {:.2f}% | canary {:.2f}% ({} req) -> {}", w.peso,
                     100 * taxa(w.err_s, w.req_s), 100 * taxa(w.err_c, w.req_c), w.req_c, v);
        if (v == "FALHOU" && ++falhas > FALHAS_TOLERADAS) {
            std::println("ROLLBACK: peso 0%");
            return;
        }
        if (v == "PASSOU")
            falhas = 0;
    }
    std::println("PROMOVIDO");
}

int main() {
    executar("bug que so aparece com carga", {{5, 19'000, 95, 1'000, 7},
                                              {25, 15'000, 75, 5'000, 160},
                                              {25, 15'000, 78, 5'000, 410},
                                              {50, 10'000, 50, 10'000, 1'200}});
    executar("madrugada com pouco trafego", {{5, 2'280, 11, 120, 3}, {5, 11'400, 57, 600, 3}});
}
```

```output
== bug que so aparece com carga
peso  5% | estavel 0.50% | canary 0.70% (1000 req) -> PASSOU
peso 25% | estavel 0.50% | canary 3.20% (5000 req) -> FALHOU
peso 25% | estavel 0.52% | canary 8.20% (5000 req) -> FALHOU
ROLLBACK: peso 0%
== madrugada com pouco trafego
peso  5% | estavel 0.48% | canary 2.50% (120 req) -> INCONCLUSIVO
peso  5% | estavel 0.50% | canary 0.50% (600 req) -> PASSOU
PROMOVIDO
```

```notes
17 = "Com 120 requisições, 1 erro vale quase 1 ponto percentual. Amostra pequena engana."
19 = "Compara com a estável do mesmo intervalo: banco lento para todos não é culpa do canary."
32 = "A estável nunca saiu do ar. Rollback é só roteamento."
43 = "O pool pequeno só estoura com carga: a 5% passa, a 25% falha. Por isso o peso sobe em etapas."
```

```panel
kind = "list"
title = "No cluster"
items = [
  "Argo Rollouts ou Flagger fazem isso com queries no Prometheus.",
  "Olhe também a latência p99 e uma métrica de negócio: um bug pode devolver 200 com valor errado.",
]
```

## incidente-limite-fixo.log

{{quiz:c2-incident-1}}

# Rollback volta o código, não o banco

- Durante o rolling e o canary, versão nova e antiga leem o mesmo banco ao mesmo tempo.
- Voltar a imagem não volta o banco: uma migration destrutiva quebra a versão antiga, e o Flyway não a desfaz.
- Expand/contract: acrescenta, grava nas duas, preenche, troca as leituras e só numa release posterior remove.

## V23__release.sql

{{quiz:c3-trap-1}}

## ideia.md

```md
# O banco é um só para as duas versões
- No rolling e no canary, versão nova e antiga leem o mesmo banco ao mesmo tempo.
- O **Flyway** não desfaz migration: rollback de imagem com migration destrutiva quebra a versão antiga.
- O **Alembic** tem `downgrade`, mas ele não traz de volta os dados que um `DROP` apagou.
- **Expand/contract**: acrescenta a coluna nova, grava nas duas, faz o **backfill** (preencher os dados antigos) em lotes e troca as leituras.
- Só numa release posterior remove a coluna antiga. O passo destrutivo vem por último e sozinho.
```

```notes
5 = "`cpf` passa a aceitar null já no 1º passo, para os INSERTs da v3 não quebrarem."
```

```panel
kind = "flow"
title = "Renomear cpf para documento"
steps = [
  "expand",
  "v2 grava nas duas",
  "backfill em lotes",
  "v3 lê só documento",
  "contract",
]
```

## ExpandContract.java

```java
import java.util.*;

public class ExpandContract {
    static final Map<String, Set<String>> USA = Map.of(
        "v1", Set.of("cpf"),
        "v2", Set.of("cpf", "documento"),
        "v3", Set.of("documento"));

    record Passo(String nome, Set<String> esquema,
            List<String> rodando, String volta) {}

    static boolean serve(Passo p, String v) {
        return p.esquema().containsAll(USA.get(v));
    }

    static void rodar(String nome, List<Passo> ps) {
        System.out.println(nome);
        for (var p : ps) {
            var quebram = p.rodando().stream()
                .filter(v -> !serve(p, v)).toList();
            System.out.println("  " + p.nome()
                + ": quebram " + quebram
                + " | volta p/ " + p.volta() + ": "
                + (serve(p, p.volta())
                    ? "ok" : "QUEBRA"));
        }
    }

    public static void main(String[] a) {
        var cd = Set.of("cpf", "documento");
        var d = Set.of("documento");
        rodar("tudo de uma vez", List.of(
            new Passo("RENAME cpf p/ documento", d,
                List.of("v1", "v3"), "v1")));
        rodar("expand/contract", List.of(
            new Passo("ADD documento", cd,
                List.of("v1"), "v1"),
            new Passo("deploy v2", cd,
                List.of("v1", "v2"), "v1"),
            new Passo("deploy v3", cd,
                List.of("v2", "v3"), "v2"),
            new Passo("DROP cpf", d,
                List.of("v3"), "v2")));
    }
}
```

```output
tudo de uma vez
  RENAME cpf p/ documento: quebram [v1] | volta p/ v1: QUEBRA
expand/contract
  ADD documento: quebram [] | volta p/ v1: ok
  deploy v2: quebram [] | volta p/ v1: ok
  deploy v3: quebram [] | volta p/ v2: ok
  DROP cpf: quebram [] | volta p/ v2: QUEBRA
```

```notes
13 = "O esquema serve à versão se tiver todas as colunas que ela usa."
42 = "O passo destrutivo vem por último e sozinho: aqui o rollback para a v2 já não existe."
```

```kotlin name=expand_contract.kt
val usa = mapOf(
    "v1" to setOf("cpf"),
    "v2" to setOf("cpf", "documento"),
    "v3" to setOf("documento"))

data class Passo(val nome: String, val esquema: Set<String>,
    val rodando: List<String>, val volta: String)

fun serve(p: Passo, v: String) =
    p.esquema.containsAll(usa.getValue(v))

fun rodar(nome: String, ps: List<Passo>) {
    println(nome)
    for (p in ps) {
        val quebram = p.rodando.filterNot { serve(p, it) }
        println("  ${p.nome}: quebram $quebram | volta p/ ${p.volta}: " +
            if (serve(p, p.volta)) "ok" else "QUEBRA")
    }
}

fun main() {
    val cd = setOf("cpf", "documento")
    val d = setOf("documento")
    rodar("tudo de uma vez", listOf(
        Passo("RENAME cpf p/ documento", d,
            listOf("v1", "v3"), "v1")))
    rodar("expand/contract", listOf(
        Passo("ADD documento", cd, listOf("v1"), "v1"),
        Passo("deploy v2", cd, listOf("v1", "v2"), "v1"),
        Passo("deploy v3", cd, listOf("v2", "v3"), "v2"),
        Passo("DROP cpf", d, listOf("v3"), "v2")))
}
```

```output
tudo de uma vez
  RENAME cpf p/ documento: quebram [v1] | volta p/ v1: QUEBRA
expand/contract
  ADD documento: quebram [] | volta p/ v1: ok
  deploy v2: quebram [] | volta p/ v1: ok
  deploy v3: quebram [] | volta p/ v2: ok
  DROP cpf: quebram [] | volta p/ v2: QUEBRA
```

```notes
10 = "O esquema serve à versão se tiver todas as colunas que ela usa."
31 = "O passo destrutivo vem por último e sozinho: aqui o rollback para a v2 já não existe."
```

```python name=expand_contract.py
from typing import NamedTuple

USA = {
    "v1": {"cpf"},
    "v2": {"cpf", "documento"},
    "v3": {"documento"},
}


class Passo(NamedTuple):
    nome: str
    esquema: set[str]
    rodando: list[str]
    volta: str


def serve(passo: Passo, versao: str) -> bool:
    return USA[versao] <= passo.esquema


def rodar(nome: str, passos: list[Passo]) -> None:
    print(nome)
    for p in passos:
        quebram = [v for v in p.rodando if not serve(p, v)]
        fim = "ok" if serve(p, p.volta) else "QUEBRA"
        print(f"  {p.nome}: quebram {quebram} "
              f"| volta p/ {p.volta}: {fim}")


duas = {"cpf", "documento"}
novo = {"documento"}
rodar("tudo de uma vez", [
    Passo("RENAME cpf p/ documento", novo, ["v1", "v3"], "v1")])
rodar("expand/contract", [
    Passo("ADD documento", duas, ["v1"], "v1"),
    Passo("deploy v2", duas, ["v1", "v2"], "v1"),
    Passo("deploy v3", duas, ["v2", "v3"], "v2"),
    Passo("DROP cpf", novo, ["v3"], "v2")])
```

```output
tudo de uma vez
  RENAME cpf p/ documento: quebram ['v1'] | volta p/ v1: QUEBRA
expand/contract
  ADD documento: quebram [] | volta p/ v1: ok
  deploy v2: quebram [] | volta p/ v1: ok
  deploy v3: quebram [] | volta p/ v2: ok
  DROP cpf: quebram [] | volta p/ v2: QUEBRA
```

```notes
18 = "O esquema serve à versão se tiver todas as colunas que ela usa."
38 = "O passo destrutivo vem por último e sozinho: aqui o rollback para a v2 já não existe."
```

```go name=expand_contract.go
package main

import (
	"fmt"
	"slices"
)

var usa = map[string][]string{
	"v1": {"cpf"},
	"v2": {"cpf", "documento"},
	"v3": {"documento"},
}

type Passo struct {
	nome    string
	esquema []string
	rodando []string
	volta   string
}

func serve(p Passo, versao string) bool {
	for _, coluna := range usa[versao] {
		if !slices.Contains(p.esquema, coluna) {
			return false
		}
	}
	return true
}

func rodar(nome string, passos []Passo) {
	fmt.Println(nome)
	for _, p := range passos {
		var quebram []string
		for _, v := range p.rodando {
			if !serve(p, v) {
				quebram = append(quebram, v)
			}
		}
		fim := "QUEBRA"
		if serve(p, p.volta) {
			fim = "ok"
		}
		fmt.Printf("  %s: quebram %v | volta p/ %s: %s\n",
			p.nome, quebram, p.volta, fim)
	}
}

func main() {
	duas := []string{"cpf", "documento"}
	novo := []string{"documento"}
	rodar("tudo de uma vez", []Passo{
		{"RENAME cpf p/ documento", novo,
			[]string{"v1", "v3"}, "v1"}})
	rodar("expand/contract", []Passo{
		{"ADD documento", duas, []string{"v1"}, "v1"},
		{"deploy v2", duas, []string{"v1", "v2"}, "v1"},
		{"deploy v3", duas, []string{"v2", "v3"}, "v2"},
		{"DROP cpf", novo, []string{"v3"}, "v2"}})
}
```

```output
tudo de uma vez
  RENAME cpf p/ documento: quebram [v1] | volta p/ v1: QUEBRA
expand/contract
  ADD documento: quebram [] | volta p/ v1: ok
  deploy v2: quebram [] | volta p/ v1: ok
  deploy v3: quebram [] | volta p/ v2: ok
  DROP cpf: quebram [] | volta p/ v2: QUEBRA
```

```notes
21 = "O esquema serve à versão se tiver todas as colunas que ela usa."
58 = "O passo destrutivo vem por último e sozinho: aqui o rollback para a v2 já não existe."
```

```typescript name=expand_contract.ts
const USA = {
  v1: ["cpf"],
  v2: ["cpf", "documento"],
  v3: ["documento"],
};
type Versao = keyof typeof USA;

type Passo = {
  nome: string;
  esquema: Set<string>;
  rodando: Versao[];
  volta: Versao;
};

function serve(p: Passo, v: Versao): boolean {
  return USA[v].every((coluna) => p.esquema.has(coluna));
}

function rodar(titulo: string, passos: Passo[]): void {
  console.log(titulo);
  for (const p of passos) {
    const quebram = p.rodando.filter((v) => !serve(p, v));
    const fim = serve(p, p.volta) ? "ok" : "QUEBRA";
    console.log(`  ${p.nome}: quebram [${quebram.join(", ")}]` +
      ` | volta p/ ${p.volta}: ${fim}`);
  }
}

const passo = (nome: string, esquema: Set<string>,
  rodando: Versao[], volta: Versao): Passo =>
  ({ nome, esquema, rodando, volta });

const duas = new Set(["cpf", "documento"]);
const nova = new Set(["documento"]);
rodar("tudo de uma vez", [
  passo("RENAME cpf p/ documento", nova, ["v1", "v3"], "v1"),
]);
rodar("expand/contract", [
  passo("ADD documento", duas, ["v1"], "v1"),
  passo("deploy v2", duas, ["v1", "v2"], "v1"),
  passo("deploy v3", duas, ["v2", "v3"], "v2"),
  passo("DROP cpf", nova, ["v3"], "v2"),
]);
```

```output
tudo de uma vez
  RENAME cpf p/ documento: quebram [v1] | volta p/ v1: QUEBRA
expand/contract
  ADD documento: quebram [] | volta p/ v1: ok
  deploy v2: quebram [] | volta p/ v1: ok
  deploy v3: quebram [] | volta p/ v2: ok
  DROP cpf: quebram [] | volta p/ v2: QUEBRA
```

```notes
16 = "O esquema atende a versão se tem todas as colunas que ela usa."
42 = "O passo destrutivo vem por último e sozinho: aqui o rollback para a v2 já não existe."
```

```cpp name=expand_contract.cpp
#include <algorithm>
#include <map>
#include <print>
#include <set>
#include <string>
#include <vector>

using Colunas = std::set<std::string>;

const std::map<std::string, Colunas> USA{
    {"v1", {"cpf"}}, {"v2", {"cpf", "documento"}}, {"v3", {"documento"}}};

struct Passo {
    std::string nome;
    Colunas esquema;
    std::vector<std::string> rodando;
    std::string volta;
};

bool serve(const Passo& p, const std::string& v) {
    return std::ranges::includes(p.esquema, USA.at(v));
}

void rodar(const std::string& nome, const std::vector<Passo>& passos) {
    std::println("{}", nome);
    for (const auto& p : passos) {
        std::vector<std::string> quebram;
        for (const auto& v : p.rodando)
            if (!serve(p, v))
                quebram.push_back(v);
        std::println("  {}: quebram {::} | volta p/ {}: {}", p.nome, quebram, p.volta,
                     serve(p, p.volta) ? "ok" : "QUEBRA");
    }
}

int main() {
    Colunas cd{"cpf", "documento"};
    Colunas d{"documento"};
    rodar("tudo de uma vez", {{"RENAME cpf p/ documento", d, {"v1", "v3"}, "v1"}});
    rodar("expand/contract", {{"ADD documento", cd, {"v1"}, "v1"},
                              {"deploy v2", cd, {"v1", "v2"}, "v1"},
                              {"deploy v3", cd, {"v2", "v3"}, "v2"},
                              {"DROP cpf", d, {"v3"}, "v2"}});
}
```

```output
tudo de uma vez
  RENAME cpf p/ documento: quebram [v1] | volta p/ v1: QUEBRA
expand/contract
  ADD documento: quebram [] | volta p/ v1: ok
  deploy v2: quebram [] | volta p/ v1: ok
  deploy v3: quebram [] | volta p/ v2: ok
  DROP cpf: quebram [] | volta p/ v2: QUEBRA
```

```notes
21 = "O esquema serve à versão se tiver todas as colunas que ela usa."
43 = "O passo destrutivo vem por último e sozinho: aqui o rollback para a v2 já não existe."
```

# Implantar não é liberar

- Feature flag separa implantar (o código está em produção) de liberar (o cliente vê). Desligar a flag é mais rápido que qualquer rollback.
- O balde vem do nome da flag e do id do cliente: subir de 10% para 50% só acrescenta clientes.
- Flag desconhecida é desligada. Flag de liberação tem dono e prazo, e sai do código depois do 100%.

## ideia.md

```md
# Implantar não é liberar
- Uma **feature flag** é o disjuntor: o código novo vai para produção desligado.
- **Implantar**: o código está lá. **Liberar**: o cliente vê.
- **Kill switch**: zerar a flag em operação, sem build nem deploy.
- Flag é dívida: cada flag dobra os caminhos do código.
```

```notes
5 = "Knight Capital, 2012: código antigo reativado por um deploy incorreto, US$ 460 milhões em 45 minutos. Lição: remover flags e código morto."
```

```panel
kind = "table"
title = "Dois tipos de flag"
header = ["Flag", "Vida"]
rows = [
  ["de liberação", "some depois do 100%"],
  ["de operação (kill switch)", "pode ficar, com dono e teste dos dois lados"],
]
```

## FeatureFlags.java

```java
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.zip.CRC32;

public class FeatureFlags {
    // flag -> % liberado (vem de um serviço de flags)
    static final Map<String, Integer> pct =
        new ConcurrentHashMap<>();

    // balde 0 a 99: depende da flag e do cliente
    static int balde(String flag, String cli) {
        var crc = new CRC32();
        crc.update((flag + ":" + cli).getBytes());
        return (int) (crc.getValue() % 100);
    }

    static boolean ligada(String flag, String cli) {
        int p = pct.getOrDefault(flag, 0);
        return balde(flag, cli) < p;
    }

    static int ligados(String flag) {
        int n = 0;
        for (int i = 1; i <= 10_000; i++)
            if (ligada(flag, "cliente-" + i)) n++;
        return n;
    }

    public static void main(String[] a) {
        var f = "pix-parcelado";
        pct.put(f, 10);
        System.out.println("10%: " + ligados(f)
            + " de 10000");
        var antes = new boolean[10_001];
        for (int i = 1; i <= 10_000; i++)
            antes[i] = ligada(f, "cliente-" + i);
        pct.put(f, 50);
        int perderam = 0;
        for (int i = 1; i <= 10_000; i++)
            if (antes[i] && !ligada(f, "cliente-" + i))
                perderam++;
        System.out.println("50%: " + ligados(f)
            + " de 10000, perderam: " + perderam);
        var c = "cliente-42";
        System.out.println(c + " no balde "
            + balde(f, c) + ": " + ligada(f, c));
        pct.put(f, 0);
        System.out.println("kill switch: " + ligados(f));
        System.out.println("flag que não existe: "
            + ligada("flag-esquecida", c));
    }
}
```

```output
10%: 981 de 10000
50%: 5008 de 10000, perderam: 0
cliente-42 no balde 50: false
kill switch: 0
flag que não existe: false
```

```notes
13 = "O nome da flag espalha o risco entre os clientes. Sem ele, os mesmos 10% recebem todas as novidades primeiro."
18 = "Flag desconhecida é desligada: padrão seguro."
47 = "Nenhum build, nenhum deploy: só zerar o percentual."
```

```kotlin name=feature_flags.kt
import java.util.concurrent.ConcurrentHashMap
import java.util.zip.CRC32

// flag -> % liberado (vem de um serviço de flags)
val pct = ConcurrentHashMap<String, Int>()

// balde 0 a 99: depende da flag e do cliente
fun balde(flag: String, cli: String): Int {
    val crc = CRC32()
    crc.update("$flag:$cli".toByteArray())
    return (crc.value % 100).toInt()
}

fun ligada(flag: String, cli: String) =
    balde(flag, cli) < pct.getOrDefault(flag, 0)

fun ligados(flag: String) =
    (1..10_000).count { ligada(flag, "cliente-$it") }

fun main() {
    val f = "pix-parcelado"
    pct[f] = 10
    println("10%: ${ligados(f)} de 10000")
    val antes = (1..10_000).filter { ligada(f, "cliente-$it") }
    pct[f] = 50
    val perderam = antes.count { !ligada(f, "cliente-$it") }
    println("50%: ${ligados(f)} de 10000, perderam: $perderam")
    val c = "cliente-42"
    println("$c no balde ${balde(f, c)}: ${ligada(f, c)}")
    pct[f] = 0
    println("kill switch: ${ligados(f)}")
    println("flag que não existe: ${ligada("flag-esquecida", c)}")
}
```

```output
10%: 981 de 10000
50%: 5008 de 10000, perderam: 0
cliente-42 no balde 50: false
kill switch: 0
flag que não existe: false
```

```notes
10 = "O nome da flag espalha o risco entre os clientes. Sem ele, os mesmos 10% recebem todas as novidades primeiro."
15 = "Flag desconhecida é desligada: padrão seguro."
30 = "Nenhum build, nenhum deploy: só zerar o percentual."
```

```python name=feature_flags.py
from zlib import crc32

# flag -> % liberado (vem de um serviço de flags)
pct: dict[str, int] = {}


# balde 0 a 99: depende da flag e do cliente
def balde(flag: str, cliente: str) -> int:
    return crc32(f"{flag}:{cliente}".encode()) % 100


def ligada(flag: str, cliente: str) -> bool:
    return balde(flag, cliente) < pct.get(flag, 0)


def ligados(flag: str) -> set[int]:
    return {i for i in range(1, 10_001)
            if ligada(flag, f"cliente-{i}")}


flag = "pix-parcelado"
pct[flag] = 10
antes = ligados(flag)
print(f"10%: {len(antes)} de 10000")
pct[flag] = 50
depois = ligados(flag)
print(f"50%: {len(depois)} de 10000, perderam: {len(antes - depois)}")
c = "cliente-42"
print(f"{c} no balde {balde(flag, c)}: {ligada(flag, c)}")
pct[flag] = 0
print("kill switch:", len(ligados(flag)))
print("flag que não existe:", ligada("flag-esquecida", c))
```

```output
10%: 981 de 10000
50%: 5008 de 10000, perderam: 0
cliente-42 no balde 50: False
kill switch: 0
flag que não existe: False
```

```notes
9 = "O nome da flag espalha o risco entre os clientes. Sem ele, os mesmos 10% recebem todas as novidades primeiro."
13 = "Flag desconhecida é desligada: padrão seguro."
30 = "Nenhum build, nenhum deploy: só zerar o percentual."
```

```go name=feature_flags.go
package main

import (
	"fmt"
	"hash/crc32"
	"sync"
)

// flag -> % liberado (vem de um serviço de flags)
var pct sync.Map

// balde 0 a 99: depende da flag e do cliente
func balde(flag, cliente string) int {
	soma := crc32.ChecksumIEEE([]byte(flag + ":" + cliente))
	return int(soma % 100)
}

func ligada(flag, cliente string) bool {
	p, ok := pct.Load(flag)
	return ok && balde(flag, cliente) < p.(int)
}

func ligados(flag string) map[int]bool {
	quem := map[int]bool{}
	for i := 1; i <= 10_000; i++ {
		if ligada(flag, fmt.Sprintf("cliente-%d", i)) {
			quem[i] = true
		}
	}
	return quem
}

func main() {
	flag := "pix-parcelado"
	pct.Store(flag, 10)
	antes := ligados(flag)
	fmt.Printf("10%%: %d de 10000\n", len(antes))
	pct.Store(flag, 50)
	depois := ligados(flag)
	perderam := 0
	for i := range antes {
		if !depois[i] {
			perderam++
		}
	}
	fmt.Printf("50%%: %d de 10000, perderam: %d\n",
		len(depois), perderam)
	c := "cliente-42"
	fmt.Printf("%s no balde %d: %t\n",
		c, balde(flag, c), ligada(flag, c))
	pct.Store(flag, 0)
	fmt.Println("kill switch:", len(ligados(flag)))
	fmt.Println("flag que não existe:",
		ligada("flag-esquecida", c))
}
```

```output
10%: 981 de 10000
50%: 5008 de 10000, perderam: 0
cliente-42 no balde 50: false
kill switch: 0
flag que não existe: false
```

```notes
14 = "O nome da flag espalha o risco entre os clientes. Sem ele, os mesmos 10% recebem todas as novidades primeiro."
20 = "Flag desconhecida é desligada: padrão seguro."
51 = "Nenhum build, nenhum deploy: só zerar o percentual."
```

```typescript name=feature_flags.ts
import { crc32 } from "node:zlib";

// flag -> % liberado (vem de um serviço de flags)
const pct = new Map<string, number>();

// balde 0 a 99: depende da flag e do cliente
function balde(flag: string, cli: string): number {
  return crc32(`${flag}:${cli}`) % 100;
}

function ligada(flag: string, cli: string): boolean {
  return balde(flag, cli) < (pct.get(flag) ?? 0);
}

const clientes = Array.from({ length: 10_000 },
  (_, i) => `cliente-${i + 1}`);

function alcancados(flag: string): string[] {
  return clientes.filter((cli) => ligada(flag, cli));
}

const f = "pix-parcelado";
pct.set(f, 10);
const antes = alcancados(f);
console.log(`10%: ${antes.length} de 10000`);
pct.set(f, 50);
const perderam = antes.filter((cli) => !ligada(f, cli)).length;
console.log(`50%: ${alcancados(f).length} de 10000, ` +
  `perderam: ${perderam}`);
const c = "cliente-42";
console.log(`${c} no balde ${balde(f, c)}: ${ligada(f, c)}`);
pct.set(f, 0);
console.log(`kill switch: ${alcancados(f).length}`);
const fantasma = ligada("flag-esquecida", c);
console.log(`flag que não existe: ${fantasma}`);
```

```output
10%: 981 de 10000
50%: 5008 de 10000, perderam: 0
cliente-42 no balde 50: false
kill switch: 0
flag que não existe: false
```

```notes
8 = "O nome da flag espalha o risco entre os clientes. Sem ele, os mesmos 10% recebem toda novidade primeiro."
12 = "Flag desconhecida fica desligada: um padrão seguro."
32 = "Sem build nem deploy: basta zerar o percentual."
```

```cpp name=feature_flags.cpp
#include <cstdint>
#include <map>
#include <print>
#include <string>
#include <vector>

// flag -> % liberado (vem de um servico de flags)
std::map<std::string, int> pct;

// CRC-32 feito a mao (o mesmo do zip)
std::uint32_t crc32(const std::string& s) {
    std::uint32_t crc = 0xFFFFFFFF;
    for (unsigned char byte : s) {
        crc ^= byte;
        for (int i = 0; i < 8; i++)
            crc = crc >> 1 ^ (crc & 1 ? 0xEDB88320 : 0);
    }
    return ~crc;
}

// balde 0 a 99: depende da flag e do cliente
int balde(const std::string& flag, const std::string& cli) {
    return static_cast<int>(crc32(flag + ":" + cli) % 100);
}

bool ligada(const std::string& flag, const std::string& cli) {
    auto it = pct.find(flag);
    int p = it == pct.end() ? 0 : it->second;
    return balde(flag, cli) < p;
}

int ligados(const std::string& flag) {
    int n = 0;
    for (int i = 1; i <= 10'000; i++)
        if (ligada(flag, "cliente-" + std::to_string(i)))
            n++;
    return n;
}

int main() {
    std::string f = "pix-parcelado"; // Pix: pagamento instantaneo
    pct[f] = 10;
    std::println("10%: {} de 10000", ligados(f));
    std::vector<bool> antes(10'001);
    for (int i = 1; i <= 10'000; i++)
        antes[i] = ligada(f, "cliente-" + std::to_string(i));
    pct[f] = 50;
    int perderam = 0;
    for (int i = 1; i <= 10'000; i++)
        if (antes[i] && !ligada(f, "cliente-" + std::to_string(i)))
            perderam++;
    std::println("50%: {} de 10000, perderam: {}", ligados(f), perderam);
    std::string c = "cliente-42";
    std::println("{} no balde {}: {}", c, balde(f, c), ligada(f, c));
    pct[f] = 0;
    std::println("kill switch: {}", ligados(f));
    std::println("flag que nao existe: {}", ligada("flag-esquecida", c));
}
```

```output
10%: 981 de 10000
50%: 5008 de 10000, perderam: 0
cliente-42 no balde 50: false
kill switch: 0
flag que nao existe: false
```

```notes
23 = "O nome da flag espalha o risco entre os clientes. Sem ele, os mesmos 10% recebem todas as novidades primeiro."
28 = "Flag desconhecida é desligada: padrão seguro."
55 = "Nenhum build, nenhum deploy: só zerar o percentual."
```

## armadilha.java

{{quiz:c4-trap-1}}

# Lançamento escuro e um repositório ou vários

- Lançamento escuro (dark launch): o caminho novo roda com tráfego real, a resposta é comparada e jogada fora, sem efeito colateral.
- É fazer deploy sem release; a execução em paralelo leva essa comparação até o caminho antigo poder sair.
- Monorepo faz uma mudança entre projetos num commit; multirepo separa os times e versiona o que compartilham. Nenhum publica dois serviços juntos.

## ideia.md

```md
# Ensaio de luz apagada
O cozinheiro novo faz o mesmo pedido no fundo; o cliente recebe o prato do antigo.
- A resposta antiga vai para o cliente; a nova só é **comparada**.
- Nada de gravação, e-mail ou cobrança no caminho escuro, senão acontecem duas vezes.
- Custa carga extra: amostre se precisar.
- **Monorepo**: um commit muda a biblioteca e quem a usa; o CI precisa construir só o que mudou.
- **Multirepo**: cada time tem o seu ritmo; a biblioteca comum sai com versão.
- De um jeito ou de outro, antigo e novo convivem durante a publicação.
```

```panel
kind = "table"
title = "Jeitos de testar código novo"
header = ["Técnica", "Quem vê a resposta nova"]
rows = [
  ["Lançamento escuro", "ninguém"],
  ["Canary", "uma fatia dos clientes"],
  ["Release por flag", "quem você escolher"],
]
```

## LancamentoEscuro.java

```java
import java.util.*;

public class LancamentoEscuro {
    static int freteAntigo(int gramas) {
        return gramas <= 1000 ? 1500 : 2500;
    }

    static int freteNovo(int gramas) {
        return gramas < 1000 ? 1500 : 2500;
    }

    public static void main(String[] args) {
        int diferencas = 0;
        var exibidos = new ArrayList<Integer>();
        for (int gramas : new int[] {300, 1000, 1800}) {
            int frete = freteAntigo(gramas);
            int escuro = freteNovo(gramas); // ninguém vê
            if (escuro != frete) {
                diferencas++;
                System.out.println("difere em "
                    + gramas + " g: antigo " + frete
                    + ", novo " + escuro);
            }
            exibidos.add(frete);
        }
        System.out.println("cliente viu: " + exibidos);
        System.out.println("diferenças: " + diferencas);
    }
}
```

```output
difere em 1000 g: antigo 1500, novo 2500
cliente viu: [1500, 1500, 2500]
diferenças: 1
```

```notes
17 = "O resultado novo é calculado e nunca devolvido."
```

```kotlin name=lancamento_escuro.kt
fun freteAntigo(gramas: Int) =
    if (gramas <= 1000) 1500 else 2500

fun freteNovo(gramas: Int) =
    if (gramas < 1000) 1500 else 2500

fun main() {
    var diferencas = 0
    val exibidos = mutableListOf<Int>()
    for (gramas in listOf(300, 1000, 1800)) {
        val frete = freteAntigo(gramas)
        val escuro = freteNovo(gramas) // ninguém vê
        if (escuro != frete) {
            diferencas++
            println("difere em $gramas g: antigo $frete, novo $escuro")
        }
        exibidos.add(frete)
    }
    println("cliente viu: $exibidos")
    println("diferenças: $diferencas")
}
```

```output
difere em 1000 g: antigo 1500, novo 2500
cliente viu: [1500, 1500, 2500]
diferenças: 1
```

```notes
12 = "O resultado novo é calculado e nunca devolvido."
```

```python name=lancamento_escuro.py
def frete_antigo(gramas: int) -> int:
    return 1500 if gramas <= 1000 else 2500


def frete_novo(gramas: int) -> int:
    return 1500 if gramas < 1000 else 2500


diferencas = 0
exibidos = []
for gramas in (300, 1000, 1800):
    frete = frete_antigo(gramas)
    escuro = frete_novo(gramas)  # ninguém vê
    if escuro != frete:
        diferencas += 1
        print(f"difere em {gramas} g: antigo {frete}, novo {escuro}")
    exibidos.append(frete)
print("cliente viu:", exibidos)
print("diferenças:", diferencas)
```

```output
difere em 1000 g: antigo 1500, novo 2500
cliente viu: [1500, 1500, 2500]
diferenças: 1
```

```notes
13 = "O resultado novo é calculado e nunca devolvido."
```

```go name=lancamento_escuro.go
package main

import "fmt"

func freteAntigo(gramas int) int {
	if gramas <= 1000 {
		return 1500
	}
	return 2500
}

func freteNovo(gramas int) int {
	if gramas < 1000 {
		return 1500
	}
	return 2500
}

func main() {
	diferencas := 0
	var exibidos []int
	for _, gramas := range []int{300, 1000, 1800} {
		frete := freteAntigo(gramas)
		escuro := freteNovo(gramas) // ninguém vê
		if escuro != frete {
			diferencas++
			fmt.Printf("difere em %d g: antigo %d, novo %d\n",
				gramas, frete, escuro)
		}
		exibidos = append(exibidos, frete)
	}
	fmt.Println("cliente viu:", exibidos)
	fmt.Println("diferenças:", diferencas)
}
```

```output
difere em 1000 g: antigo 1500, novo 2500
cliente viu: [1500 1500 2500]
diferenças: 1
```

```notes
24 = "O resultado novo é calculado e nunca devolvido."
```

```typescript name=lancamento_escuro.ts
function freteAntigo(gramas: number): number {
  return gramas <= 1000 ? 1500 : 2500;
}

function freteNovo(gramas: number): number {
  return gramas < 1000 ? 1500 : 2500;
}

let diferencas = 0;
const exibidos: number[] = [];
for (const gramas of [300, 1000, 1800]) {
  const frete = freteAntigo(gramas);
  const escuro = freteNovo(gramas); // ninguém vê
  if (escuro !== frete) {
    diferencas++;
    console.log(`difere em ${gramas} g: ` +
      `antigo ${frete}, novo ${escuro}`);
  }
  exibidos.push(frete);
}
console.log(`cliente viu: [${exibidos.join(", ")}]`);
console.log(`diferenças: ${diferencas}`);
```

```output
difere em 1000 g: antigo 1500, novo 2500
cliente viu: [1500, 1500, 2500]
diferenças: 1
```

```notes
13 = "O resultado novo é calculado e nunca é devolvido."
```

```cpp name=lancamento_escuro.cpp
#include <print>
#include <vector>

int frete_antigo(int gramas) { return gramas <= 1000 ? 1500 : 2500; }

int frete_novo(int gramas) { return gramas < 1000 ? 1500 : 2500; }

int main() {
    int diferencas = 0;
    std::vector<int> exibidos;
    for (int gramas : {300, 1000, 1800}) {
        int frete = frete_antigo(gramas);
        int escuro = frete_novo(gramas); // ninguem ve
        if (escuro != frete) {
            diferencas++;
            std::println("difere em {} g: antigo {}, novo {}", gramas, frete, escuro);
        }
        exibidos.push_back(frete);
    }
    std::println("cliente viu: {}", exibidos);
    std::println("diferencas: {}", diferencas);
}
```

```output
difere em 1000 g: antigo 1500, novo 2500
cliente viu: [1500, 1500, 2500]
diferencas: 1
```

```notes
18 = "O resultado novo é calculado e nunca devolvido."
```

## armadilha-escuro.java

{{quiz:c5-trap-1}}

# Mais fundo: o que o entrevistador cava

- Flyway na subida de cada pod amarra a migration ao startup. Prefiro um Job antes do rollout, com spring.flyway.enabled=false na app.
- Todo ALTER TABLE pede lock exclusivo e entra na fila: lock_timeout curto e retry. Índice grande é CREATE INDEX CONCURRENTLY, sozinho no arquivo.
- No GitOps, o rollback é git revert. Para a nuvem, OIDC com sub exato, sem chave guardada.

## incidente-oidc.log

{{quiz:c5-incident-1}}

## gitops.md

```md
# GitOps, DORA e identidade sem chave
- No **GitOps**, o CI abre um PR no repositório de configuração e o **Argo CD** puxa o estado para o cluster. O CI não guarda credencial do cluster.
- Rollback é `git revert`. Com `selfHeal` ligado (vem desligado), o `kubectl rollout undo` é desfeito.
- Para saber se a entrega melhorou, use as métricas **DORA** (DevOps Research and Assessment, Pesquisa e Avaliação de DevOps).
- Para a nuvem, **OIDC** (OpenID Connect) troca um token curto por credencial temporária. A trust policy confere o `sub` exato.
```

```panel
kind = "table"
title = "Métricas DORA"
caption = "Frequência sozinha engana: infla com deploys vazios."
header = ["Grupo", "Métrica"]
rows = [
  ["vazão", "change lead time, deployment frequency, failed deployment recovery time"],
  ["instabilidade", "change fail rate, deployment rework rate"],
]
```

## incidente-sync.log

{{quiz:c5-incident-2}}
