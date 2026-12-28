+++
title = "Terraform e infraestrutura como código"
npc = "Seu Nanquim"
hello = [
  "Aqui nada se ergue sem planta, e nada se demole sem eu ver o risco.",
  "Antes de cada obra, comparo a planta com o que já está de pé no pátio.",
]
after = "Leia a planta inteira. Um -/+ num banco é uma demolição."

[techniques.read-the-plan]
name = "Ler o -/+ do plan"
desc = "Revise o plan, não só o diff do HCL, e bloqueie no pipeline qualquer destroy em produção sem aprovação."

[techniques.moved-block]
name = "Bloco moved"
desc = "Renomeou recurso ou módulo? moved { from, to } muda só o endereço no state, sem destruir nada na nuvem."

[techniques.state-lock]
name = "State remoto com trava"
desc = "State num backend compartilhado, criptografado e com lock, para dois applies não apagarem o trabalho um do outro."
+++

# Planta, caderno e terreno: state e plan

- Declaro o que quero; o Terraform compara código, state e nuvem real e calcula só o que falta.
- O state liga endereço a identificador real. No plan: + cria, ~ altera, -/+ recria, - destrói.
- Drift é a nuvem diferente do código. O plan agendado detecta, e a causa é escrita na console.

## ideia.md

```md
# A lista, o caderno e a conta
- O código é a **lista**, o state é o **caderno** do que já existe, o plan é a **conta** do que falta.
- Você declara o que quer em **HCL** (HashiCorp Configuration Language, Linguagem de Configuração da HashiCorp). Cada recurso vem de um provider, como o da **AWS** (Amazon Web Services, Serviços Web da Amazon).
- O **state** liga o endereço ao identificador real, com os atributos: `aws_db_instance.pagamentos` → `db-ABC123`.
- O fluxo: refresh (a nuvem atualiza o state), diff, plan, apply, state gravado.
- No plan: **+** cria, **~** altera no lugar, **-/+** destrói e recria, **-** destrói.
```

```notes
4 = "O state guarda atributos, inclusive senhas: por isso ele é sensível."
5 = "Um grafo de dependências decide a ordem e o que roda em paralelo."
```

```panel
kind = "flow"
title = "Um plan, passo a passo"
steps = [
  "código HCL",
  "refresh",
  "diff",
  "plan",
  "apply",
]
```

## Plan.java

```java
import java.util.*;

public class Plan {
    // atributos que não mudam no lugar (ForceNew)
    static Set<String> FORCE_NEW =
        Set.of("availability_zone", "bucket");

    // compara o state (tem) com o código (quer)
    static String acao(Map<String, String> tem,
                       Map<String, String> quer) {
        if (tem == null) return "+   criar";
        if (quer == null) return "-   destruir";
        String acao = "    nada a fazer";
        for (var e : quer.entrySet()) {
            if (e.getValue().equals(tem.get(e.getKey())))
                continue;
            if (FORCE_NEW.contains(e.getKey()))
                return "-/+ recriar (" + e.getKey() + ")";
            acao = "~   alterar " + e.getKey();
        }
        return acao;
    }

    static Map<String, String> db(String cls, String az) {
        return new TreeMap<>(Map.of("instance_class",
            cls, "availability_zone", az));
    }

    static void caso(String nome,
                     Map<String, String> tem,
                     Map<String, String> quer) {
        System.out.printf("%-14s %s%n",
            nome, acao(tem, quer));
    }

    public static void main(String[] args) {
        var st = db("db.t3.medium", "eu-west-1a");
        caso("igual:", st,
            db("db.t3.medium", "eu-west-1a"));
        caso("classe maior:", st,
            db("db.r6g.large", "eu-west-1a"));
        caso("outra zona:", st,
            db("db.t3.medium", "eu-west-1b"));
        // renomeado no código, sem bloco moved:
        caso("nome antigo:", st, null);
        caso("nome novo:", null, st);
    }
}
```

```output
igual:             nada a fazer
classe maior:  ~   alterar instance_class
outra zona:    -/+ recriar (availability_zone)
nome antigo:   -   destruir
nome novo:     +   criar
```

```notes
5 = "Atributo que não muda num recurso existente, como a zona de um banco. O provider marca \"forces replacement\"."
42 = "Mesma mudança de código, efeito oposto ao da classe: um banco novo nasce vazio."
45 = "Renomear no código vira destruir o antigo e criar o novo. O capítulo 2 conserta isto."
```

```python name=plan.py
# atributos que não mudam no lugar (ForceNew)
FORCE_NEW = {"availability_zone", "bucket"}


# compara o state (tem) com o código (quer)
def acao(tem: dict | None, quer: dict | None) -> str:
    if tem is None:
        return "+   criar"
    if quer is None:
        return "-   destruir"
    resultado = "    nada a fazer"
    for chave, valor in quer.items():
        if tem.get(chave) == valor:
            continue
        if chave in FORCE_NEW:
            return f"-/+ recriar ({chave})"
        resultado = f"~   alterar {chave}"
    return resultado


def db(classe: str, az: str) -> dict:
    return {"availability_zone": az,
            "instance_class": classe}


def caso(nome: str, tem: dict | None,
         quer: dict | None) -> None:
    print(f"{nome:<14} {acao(tem, quer)}")


st = db("db.t3.medium", "eu-west-1a")
caso("igual:", st,
     db("db.t3.medium", "eu-west-1a"))
caso("classe maior:", st,
     db("db.r6g.large", "eu-west-1a"))
caso("outra zona:", st,
     db("db.t3.medium", "eu-west-1b"))
# renomeado no código, sem bloco moved:
caso("nome antigo:", st, None)
caso("nome novo:", None, st)
```

```output
igual:             nada a fazer
classe maior:  ~   alterar instance_class
outra zona:    -/+ recriar (availability_zone)
nome antigo:   -   destruir
nome novo:     +   criar
```

```notes
2 = "Atributo que não muda num recurso existente, como a zona de um banco. O provider marca \"forces replacement\"."
37 = "Mesma mudança de código, efeito oposto ao da classe: um banco novo nasce vazio."
40 = "Renomear no código vira destruir o antigo e criar o novo. O capítulo 2 conserta isto."
```

```go name=plan.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

// atributos que não mudam no lugar (ForceNew)
var forceNew = []string{"availability_zone", "bucket"}

// compara o state (tem) com o código (quer)
func acao(tem, quer map[string]string) string {
	if tem == nil {
		return "+   criar"
	}
	if quer == nil {
		return "-   destruir"
	}
	saida := "    nada a fazer"
	for _, chave := range slices.Sorted(maps.Keys(quer)) {
		if quer[chave] == tem[chave] {
			continue
		}
		if slices.Contains(forceNew, chave) {
			return "-/+ recriar (" + chave + ")"
		}
		saida = "~   alterar " + chave
	}
	return saida
}

func db(classe, az string) map[string]string {
	return map[string]string{
		"instance_class": classe, "availability_zone": az}
}

func caso(nome string, tem, quer map[string]string) {
	fmt.Printf("%-14s %s\n", nome, acao(tem, quer))
}

func main() {
	st := db("db.t3.medium", "eu-west-1a")
	caso("igual:", st,
		db("db.t3.medium", "eu-west-1a"))
	caso("classe maior:", st,
		db("db.r6g.large", "eu-west-1a"))
	caso("outra zona:", st,
		db("db.t3.medium", "eu-west-1b"))
	// renomeado no código, sem bloco moved:
	caso("nome antigo:", st, nil)
	caso("nome novo:", nil, st)
}
```

```output
igual:             nada a fazer
classe maior:  ~   alterar instance_class
outra zona:    -/+ recriar (availability_zone)
nome antigo:   -   destruir
nome novo:     +   criar
```

```notes
10 = "Atributo que não muda num recurso existente, como a zona de um banco. O provider marca \"forces replacement\"."
48 = "Mesma mudança de código, efeito oposto ao da classe: um banco novo nasce vazio."
50 = "Renomear no código vira destruir o antigo e criar o novo. O capítulo 2 conserta isto."
```

```typescript name=plan.ts
// atributos que não mudam no lugar (ForceNew)
const FORCE_NEW = new Set(["availability_zone", "bucket"]);

type Atributos = Record<string, string>;

// compara o state (tem) com o código (quer)
function acao(tem: Atributos | null, quer: Atributos | null) {
  if (tem === null) return "+   criar";
  if (quer === null) return "-   destruir";
  let resultado = "    nada a fazer";
  for (const [chave, valor] of Object.entries(quer)) {
    if (tem[chave] === valor) continue;
    if (FORCE_NEW.has(chave)) return `-/+ recriar (${chave})`;
    resultado = `~   alterar ${chave}`;
  }
  return resultado;
}

const db = (classe: string, az: string): Atributos =>
  ({ availability_zone: az, instance_class: classe });

function caso(nome: string, tem: Atributos | null,
              quer: Atributos | null): void {
  console.log(`${nome.padEnd(14)} ${acao(tem, quer)}`);
}

const st = db("db.t3.medium", "eu-west-1a");
caso("igual:", st, db("db.t3.medium", "eu-west-1a"));
caso("classe maior:", st, db("db.r6g.large", "eu-west-1a"));
caso("outra zona:", st, db("db.t3.medium", "eu-west-1b"));
// renomeado no código, sem bloco moved:
caso("nome antigo:", st, null);
caso("nome novo:", null, st);
```

```output
igual:             nada a fazer
classe maior:  ~   alterar instance_class
outra zona:    -/+ recriar (availability_zone)
nome antigo:   -   destruir
nome novo:     +   criar
```

```notes
2 = "Alguns atributos, como a zona de um banco, não mudam num recurso existente. O provider marca isso como \"forces replacement\"."
30 = "O mesmo tipo de edição no código que a classe, com o efeito oposto: o banco novo nasce vazio."
32 = "Renomear no código vira destruir um e criar outro. O capítulo 2 resolve isso."
```

```kotlin name=plan.kt
// atributos que não mudam no lugar (ForceNew)
val forceNew = setOf("availability_zone", "bucket")

// compara o state (tem) com o código (quer)
fun acao(tem: Map<String, String>?,
         quer: Map<String, String>?): String {
    if (tem == null) return "+   criar"
    if (quer == null) return "-   destruir"
    val mudou = quer.keys.filter { quer[it] != tem[it] }
    val fixo = mudou.firstOrNull { it in forceNew }
    return when {
        fixo != null -> "-/+ recriar ($fixo)"
        mudou.isNotEmpty() -> "~   alterar ${mudou.last()}"
        else -> "    nada a fazer"
    }
}

fun db(cls: String, az: String) = sortedMapOf(
    "instance_class" to cls, "availability_zone" to az)

fun caso(nome: String, tem: Map<String, String>?,
         quer: Map<String, String>?) =
    println("%-14s %s".format(nome, acao(tem, quer)))

fun main() {
    val st = db("db.t3.medium", "eu-west-1a")
    caso("igual:", st, db("db.t3.medium", "eu-west-1a"))
    caso("classe maior:", st,
        db("db.r6g.large", "eu-west-1a"))
    caso("outra zona:", st,
        db("db.t3.medium", "eu-west-1b"))
    // renomeado no código, sem bloco moved:
    caso("nome antigo:", st, null)
    caso("nome novo:", null, st)
}
```

```output
igual:             nada a fazer
classe maior:  ~   alterar instance_class
outra zona:    -/+ recriar (availability_zone)
nome antigo:   -   destruir
nome novo:     +   criar
```

```notes
2 = "Atributo que não muda num recurso existente, como a zona de um banco. O provider marca \"forces replacement\"."
30 = "Mesma mudança de código, efeito oposto ao da classe: um banco novo nasce vazio."
33 = "Renomear no código vira destruir o antigo e criar o novo. O capítulo 2 conserta isto."
```

```ruby name=plan.rb
# atributos que não mudam no lugar (ForceNew)
FORCE_NEW = %w[availability_zone bucket].freeze

# compara o state (tem) com o código (quer)
def acao(tem, quer)
  return "+   criar" unless tem
  return "-   destruir" unless quer

  mudou = quer.keys.reject { |chave| quer[chave] == tem[chave] }
  trava = mudou.find { |chave| FORCE_NEW.include?(chave) }
  return "-/+ recriar (#{trava})" if trava
  return "    nada a fazer" if mudou.empty?

  "~   alterar #{mudou.last}"
end

def db(classe, zona)
  { "availability_zone" => zona, "instance_class" => classe }
end

def caso(nome, tem, quer)
  puts "#{nome.ljust(14)} #{acao(tem, quer)}"
end

st = db("db.t3.medium", "eu-west-1a")
caso("igual:", st, db("db.t3.medium", "eu-west-1a"))
caso("classe maior:", st, db("db.r6g.large", "eu-west-1a"))
caso("outra zona:", st, db("db.t3.medium", "eu-west-1b"))
# renomeado no código, sem bloco moved:
caso("nome antigo:", st, nil)
caso("nome novo:", nil, st)
```

```output
igual:             nada a fazer
classe maior:  ~   alterar instance_class
outra zona:    -/+ recriar (availability_zone)
nome antigo:   -   destruir
nome novo:     +   criar
```

```notes
2 = "Atributo que não muda num recurso existente, como a zona de um banco. O provider marca \"forces replacement\"."
27 = "Mesma mudança de código, efeito oposto ao da classe: um banco novo nasce vazio."
30 = "Renomear no código vira destruir o antigo e criar o novo. O capítulo 2 conserta isto."
```

```csharp name=Plan.cs
// atributos que não mudam no lugar (ForceNew)
HashSet<string> forcaNovo = ["availability_zone", "bucket"];

var atual = Banco("db.t3.medium", "eu-west-1a");
Cenario("igual:", atual, Banco("db.t3.medium", "eu-west-1a"));
Cenario("classe maior:", atual,
    Banco("db.r6g.large", "eu-west-1a"));
Cenario("outra zona:", atual,
    Banco("db.t3.medium", "eu-west-1b"));
// renomeado no código, sem bloco moved:
Cenario("nome antigo:", atual, null);
Cenario("nome novo:", null, atual);

// compara o state (tem) com o código (quer)
string Acao(IDictionary<string, string>? tem,
            IDictionary<string, string>? quer)
{
    if (tem is null) return "+   criar";
    if (quer is null) return "-   destruir";
    var mudados = quer.Keys
        .Where(chave => quer[chave] != tem[chave]).ToList();
    if (mudados.Find(forcaNovo.Contains) is { } culpado)
        return $"-/+ recriar ({culpado})";
    return mudados is [var primeiro, ..]
        ? $"~   alterar {primeiro}" : "    nada a fazer";
}

static SortedDictionary<string, string> Banco(
    string classe, string zona) => new()
    {
        ["instance_class"] = classe,
        ["availability_zone"] = zona,
    };

void Cenario(string nome, IDictionary<string, string>? tem,
             IDictionary<string, string>? quer) =>
    Console.WriteLine($"{nome,-14} {Acao(tem, quer)}");
```

```output
igual:             nada a fazer
classe maior:  ~   alterar instance_class
outra zona:    -/+ recriar (availability_zone)
nome antigo:   -   destruir
nome novo:     +   criar
```

```notes
2 = "Atributo que não muda num recurso existente, como a zona de um banco. O provider marca \"forces replacement\"."
8 = "Mesma mudança de código, efeito oposto ao da classe: um banco novo nasce vazio."
11 = "Renomear no código vira destruir o antigo e criar o novo. O capítulo 2 conserta isto."
```

```cpp name=plan.cpp
#include <map>
#include <optional>
#include <print>
#include <set>
#include <string>
#include <string_view>

using Resource = std::map<std::string, std::string>;

// atributos que não mudam no lugar (ForceNew)
const std::set<std::string> force_new{"availability_zone", "bucket"};

// compara o state (tem) com o código (quer)
std::string action(const std::optional<Resource>& have, const std::optional<Resource>& want) {
    if (!have) {
        return "+   criar";
    }
    if (!want) {
        return "-   destruir";
    }
    std::string result = "    nada a fazer";
    for (const auto& [key, value] : *want) {
        if (have->contains(key) && have->at(key) == value) {
            continue;
        }
        if (force_new.contains(key)) {
            return "-/+ recriar (" + key + ")";
        }
        result = "~   alterar " + key;
    }
    return result;
}

Resource db(const std::string& size, const std::string& zone) {
    return {{"instance_class", size}, {"availability_zone", zone}};
}

void scenario(std::string_view name, const std::optional<Resource>& have,
              const std::optional<Resource>& want) {
    std::println("{:<14} {}", name, action(have, want));
}

int main() {
    auto state = db("db.t3.medium", "eu-west-1a");
    scenario("igual:", state, db("db.t3.medium", "eu-west-1a"));
    scenario("classe maior:", state, db("db.r6g.large", "eu-west-1a"));
    scenario("outra zona:", state, db("db.t3.medium", "eu-west-1b"));
    // renomeado no código, sem bloco moved:
    scenario("nome antigo:", state, std::nullopt);
    scenario("nome novo:", std::nullopt, state);
}
```

```output
igual:             nada a fazer
classe maior:  ~   alterar instance_class
outra zona:    -/+ recriar (availability_zone)
nome antigo:   -   destruir
nome novo:     +   criar
```

```notes
11 = "Atributo que não muda num recurso existente, como a zona de um banco. O provider marca \"forces replacement\"."
14 = "`std::optional` diz que o recurso pode não existir: um lado vazio significa criar ou destruir."
47 = "Mesma mudança de código, efeito oposto ao da classe: um banco novo nasce vazio."
49 = "Renomear no código vira destruir o antigo e criar o novo. O capítulo 2 conserta isto."
```

```panel
kind = "table"
title = "Os símbolos num banco"
caption = "Um -/+ aparece como 1 to add e 1 to destroy, com 0 to change."
header = ["Símbolo", "Efeito", "Risco"]
rows = [
  ["+", "cria", "banco novo, vazio"],
  ["~", "altera no lugar", "baixo: os dados ficam"],
  ["-/+", "destrói e recria", "perde os dados"],
  ["-", "destrói", "perde os dados"],
]
```

## incidente-drift.log

{{quiz:c1-incident-1}}

# O que demole sem avisar: renomear e proteger

- Endereço novo é recurso novo: renomear um recurso ou módulo vira destruir o antigo e criar o novo.
- O bloco moved diz "é o mesmo recurso" e mexe só no state. Depois dele, o plan do banco mostra zero mudanças.
- Recurso com dados tem camadas: prevent_destroy, deletion_protection, regra no pipeline e revisor que lê o plan.

## ideia.md

```md
# O endereço é a identidade
- O endereço é `[module.nome.]tipo.nome`. O nome na nuvem, como o identifier do banco, não é endereço.
- Endereço novo é recurso novo: renomear vira destruir e criar.
- O bloco **moved** diz "é o mesmo recurso" e mexe só no state. Vai no código, revisado no **PR** (Pull Request, Pedido de Mesclagem) e aplicado em cada ambiente.
- Recurso com dados tem camadas de proteção: `prevent_destroy`, `deletion_protection`, regra no pipeline e quem lê o plan.
```

```notes
4 = "Depois do moved, se o plan ainda mostra -/+, algum atributo ForceNew também mudou."
5 = "O prevent_destroy faz o plan falhar. O deletion_protection é da AWS e barra até quem apaga pela console."
```

```panel
kind = "text"
title = "O bloco moved"
caption = "Depois dele, o plan do banco mostra zero mudanças."
lines = [
  "`from = module.pagamentos.aws_db_instance.this`",
  "`to   = module.payments.aws_db_instance.this`",
]
```

## plan-rename.txt

{{quiz:c2-incident-1}}

## armadilha.java

{{quiz:c2-trap-1}}

# Em time: um caderno, uma caneta

- O state fica num backend remoto com criptografia, versionamento e trava, nunca no laptop nem no Git.
- Sem trava, dois applies partem do mesmo state e a última escrita vence: o recurso do outro fica órfão. O import traz o objeto de volta ao state.
- Mudança em time: PR com plan comentado, apply pelo pipeline com credencial curta. Segredo fora do código.

## ideia.md

```md
# Um caderno, uma caneta
- O state fica num **backend remoto**: **S3** (Simple Storage Service, Serviço de Armazenamento Simples), com `encrypt`, versionamento e trava. Nunca no laptop nem no Git.
- A trava é o `use_lockfile` (Terraform 1.10+). Sem ela, a última escrita vence.
- O fluxo: PR, fmt e validate, plan comentado, merge, apply pelo pipeline.
- O pipeline usa credencial curta via **OIDC** (OpenID Connect, Conexão OpenID), sem chave permanente de prod.
- Segredo não vai no código nem no tfvars: o serviço gera e guarda, e a aplicação lê na subida.
```

```notes
3 = "O arquivo .tflock é gravado com escrita condicional: só um consegue criá-lo."
4 = "tflint, Checkov e Trivy pegam configuração insegura antes do plan."
```

```panel
kind = "flow"
title = "Mudança em time"
caption = "Ninguém precisa de credencial permanente de prod na própria máquina."
steps = [
  "PR",
  "fmt + validate",
  "plan",
  "revisão",
  "merge",
  "apply",
]
```

## Trava.java

```java
import java.util.*;
import java.util.concurrent.atomic.AtomicBoolean;

public class Trava {
    record State(int v, List<String> itens) {}
    static State state;
    static List<String> nuvem;
    static AtomicBoolean trava = new AtomicBoolean();

    static void zera() {
        state = new State(1, List.of("db", "api"));
        nuvem = new ArrayList<>(state.itens());
        trava.set(false);
    }

    // apply: cria na nuvem e grava um state novo
    static void apply(State lido, String novo) {
        nuvem.add(novo);
        var itens = new ArrayList<>(lido.itens());
        itens.add(novo);
        state = new State(lido.v() + 1, itens);
    }

    static void mostra(String t) {
        var orfaos = new ArrayList<>(nuvem);
        orfaos.removeAll(state.itens());
        System.out.println(t + state.itens()
            + " órfãos: " + orfaos);
    }

    public static void main(String[] args) {
        zera(); // sem trava: os dois leem a v1
        var ana = state;
        var bruno = state;
        apply(ana, "fila");
        apply(bruno, "bucket"); // grava por cima
        mostra("sem trava: ");

        zera(); // com trava: Ana pega primeiro
        trava.compareAndSet(false, true);
        ana = state;
        if (!trava.compareAndSet(false, true))
            System.out.println(
                "Bruno: Error acquiring the state lock");
        apply(ana, "fila");
        trava.set(false); // Ana soltou
        trava.compareAndSet(false, true);
        apply(state, "bucket"); // relê a v2
        mostra("com trava: ");
    }
}
```

```output
sem trava: [db, api, bucket] órfãos: [fila]
Bruno: Error acquiring the state lock
com trava: [db, api, fila, bucket] órfãos: []
```

```notes
26 = "Órfão: existe na nuvem e não no state. O refresh só atualiza o que o state conhece; o bloco import liga endereço a ID real."
36 = "A última escrita vence: lost update, como duas transações sem @Version no JPA (Java Persistence API, API de Persistência Java)."
42 = "O Terraform também não enfileira: falha, e quem rodou roda de novo, já com o state novo."
```

```python name=trava.py
import threading

state = {}
nuvem = []
trava = threading.Lock()


def zera() -> None:
    state.update(v=1, itens=["db", "api"])
    nuvem[:] = state["itens"]


# apply: cria na nuvem e grava um state novo
def apply(lido: dict, novo: str) -> None:
    nuvem.append(novo)
    state.update(v=lido["v"] + 1,
                 itens=lido["itens"] + [novo])


def mostra(titulo: str) -> None:
    orfaos = [x for x in nuvem
              if x not in state["itens"]]
    print(f"{titulo}{state['itens']} órfãos: {orfaos}")


zera()  # sem trava: os dois leem a v1
ana = dict(state)
bruno = dict(state)
apply(ana, "fila")
apply(bruno, "bucket")  # grava por cima
mostra("sem trava: ")

zera()  # com trava: Ana pega primeiro
trava.acquire()
ana = dict(state)
if not trava.acquire(blocking=False):
    print("Bruno: Error acquiring the state lock")
apply(ana, "fila")
trava.release()  # Ana soltou
trava.acquire()
apply(dict(state), "bucket")  # relê a v2
mostra("com trava: ")
```

```output
sem trava: ['db', 'api', 'bucket'] órfãos: ['fila']
Bruno: Error acquiring the state lock
com trava: ['db', 'api', 'fila', 'bucket'] órfãos: []
```

```notes
21 = "Órfão: existe na nuvem e não no state. O refresh só atualiza o que o state conhece; o bloco import liga endereço a ID real."
30 = "A última escrita vence: lost update, como duas sessões do SQLAlchemy gravando a mesma linha sem `version_id_col`."
36 = "O Terraform também não enfileira: falha, e quem rodou roda de novo, já com o state novo."
```

```go name=trava.go
package main

import (
	"fmt"
	"slices"
	"sync"
)

type State struct {
	v     int
	itens []string
}

var (
	state State
	nuvem []string
	trava sync.Mutex
)

func zera() {
	state = State{1, []string{"db", "api"}}
	nuvem = slices.Clone(state.itens)
}

// apply: cria na nuvem e grava um state novo
func apply(lido State, novo string) {
	nuvem = append(nuvem, novo)
	itens := append(slices.Clone(lido.itens), novo)
	state = State{lido.v + 1, itens}
}

func mostra(titulo string) {
	var orfaos []string
	for _, item := range nuvem {
		if !slices.Contains(state.itens, item) {
			orfaos = append(orfaos, item)
		}
	}
	fmt.Println(titulo, state.itens, "órfãos:", orfaos)
}

func main() {
	zera() // sem trava: os dois leem a v1
	ana := state
	bruno := state
	apply(ana, "fila")
	apply(bruno, "bucket") // grava por cima
	mostra("sem trava:")

	zera() // com trava: Ana pega primeiro
	trava.Lock()
	ana = state
	if !trava.TryLock() {
		fmt.Println("Bruno: Error acquiring the state lock")
	}
	apply(ana, "fila")
	trava.Unlock() // Ana soltou
	trava.Lock()
	apply(state, "bucket") // relê a v2
	trava.Unlock()
	mostra("com trava:")
}
```

```output
sem trava: [db api bucket] órfãos: [fila]
Bruno: Error acquiring the state lock
com trava: [db api fila bucket] órfãos: []
```

```notes
33 = "Órfão: existe na nuvem e não no state. O refresh só atualiza o que o state conhece; o bloco import liga endereço a ID real."
47 = "A última escrita vence: lost update, como dois UPDATEs sem coluna de versão."
53 = "`TryLock` não espera. O Terraform, por padrão, também não enfileira: falha, e quem rodou roda de novo, já com o state novo."
```

```typescript name=trava.ts
import { setImmediate } from "node:timers/promises";

let state = { v: 1, itens: ["db", "api"] };
let nuvem: string[] = [];
let dono = "";

function zera(): void {
  state = { v: 1, itens: ["db", "api"] };
  nuvem = [...state.itens];
}

// apply: lê, cria na nuvem, grava um state novo
async function apply(novo: string): Promise<void> {
  const lido = state;
  await setImmediate(); // a nuvem demora um pouco
  nuvem.push(novo);
  state = { v: lido.v + 1, itens: [...lido.itens, novo] };
}

async function comTrava(quem: string, novo: string) {
  if (dono !== "") {
    console.log(`${quem}: Error acquiring the state lock`);
    return;
  }
  dono = quem;
  await apply(novo);
  dono = "";
}

function mostra(titulo: string): void {
  const orfaos = nuvem.filter((x) => !state.itens.includes(x));
  console.log(`${titulo} [${state.itens.join(" ")}] ` +
    `órfãos: [${orfaos.join(" ")}]`);
}

zera(); // sem trava: os dois leem a v1, a última escrita vence
await Promise.all([apply("fila"), apply("bucket")]);
mostra("sem trava:");

zera(); // com trava: Ana pega primeiro
await Promise.all(
  [comTrava("Ana", "fila"), comTrava("Bruno", "bucket")]);
await comTrava("Bruno", "bucket"); // roda de novo, lê a v2
mostra("com trava:");
```

```output
sem trava: [db api bucket] órfãos: [fila]
Bruno: Error acquiring the state lock
com trava: [db api fila bucket] órfãos: []
```

```notes
16 = "Um órfão existe na nuvem e não no state. O refresh só revê o que o state conhece; o bloco import liga um endereço a um ID real."
17 = "A última escrita vence: quem leu a v1 passa por cima do que o outro gravou."
21 = "O Terraform não faz fila por padrão: ele falha, e quem perdeu roda de novo com o state novo."
```

```kotlin name=trava.kt
import java.util.concurrent.atomic.AtomicBoolean

data class State(val v: Int, val itens: List<String>)

var state = State(1, listOf("db", "api"))
var nuvem = mutableListOf<String>()
val trava = AtomicBoolean()

fun zera() {
    state = State(1, listOf("db", "api"))
    nuvem = state.itens.toMutableList()
    trava.set(false)
}

// aplica: cria na nuvem e grava um state novo
fun aplica(lido: State, novo: String) {
    nuvem += novo
    state = State(lido.v + 1, lido.itens + novo)
}

fun mostra(t: String) {
    val orfaos = nuvem - state.itens.toSet()
    println("$t${state.itens} órfãos: $orfaos")
}

fun main() {
    zera() // sem trava: os dois leem a v1
    var ana = state
    val bruno = state
    aplica(ana, "fila")
    aplica(bruno, "bucket") // grava por cima
    mostra("sem trava: ")

    zera() // com trava: Ana pega primeiro
    trava.compareAndSet(false, true)
    ana = state
    if (!trava.compareAndSet(false, true))
        println("Bruno: Error acquiring the state lock")
    aplica(ana, "fila")
    trava.set(false) // Ana soltou
    trava.compareAndSet(false, true)
    aplica(state, "bucket") // relê a v2
    mostra("com trava: ")
}
```

```output
sem trava: [db, api, bucket] órfãos: [fila]
Bruno: Error acquiring the state lock
com trava: [db, api, fila, bucket] órfãos: []
```

```notes
22 = "Órfão: existe na nuvem e não no state. O refresh só atualiza o que o state conhece; o bloco import liga endereço a ID real."
31 = "A última escrita vence: lost update, como duas transações sem @Version no JPA (Java Persistence API, API de Persistência Java)."
37 = "O Terraform também não enfileira por padrão: falha, e quem perdeu roda de novo, já com o state novo."
```

```ruby name=trava.rb
Estado = Data.define(:versao, :itens)

# apply: cria na nuvem e grava um state novo
def apply(mundo, lido, novo)
  mundo[:nuvem] << novo
  mundo[:state] = Estado.new(lido.versao + 1, lido.itens + [novo])
end

def mostra(mundo, titulo)
  itens = mundo[:state].itens
  orfaos = mundo[:nuvem] - itens
  puts "#{titulo}[#{itens.join(", ")}] órfãos: [#{orfaos.join(", ")}]"
end

def zerado
  { state: Estado.new(1, %w[db api]), nuvem: %w[db api] }
end

mundo = zerado # sem trava: os dois leem a v1
ana = mundo[:state]
bruno = mundo[:state]
apply(mundo, ana, "fila")
apply(mundo, bruno, "bucket") # grava por cima
mostra(mundo, "sem trava: ")

mundo = zerado # com trava: Ana pega primeiro
trava = Mutex.new
trava.lock
ana = mundo[:state]
puts "Bruno: Error acquiring the state lock" unless trava.try_lock
apply(mundo, ana, "fila")
trava.unlock # Ana soltou
trava.synchronize do
  apply(mundo, mundo[:state], "bucket") # relê a v2
end
mostra(mundo, "com trava: ")
```

```output
sem trava: [db, api, bucket] órfãos: [fila]
Bruno: Error acquiring the state lock
com trava: [db, api, fila, bucket] órfãos: []
```

```notes
11 = "Órfão: existe na nuvem e não no state. O refresh só atualiza o que o state conhece; o bloco import liga endereço a ID real."
23 = "A última escrita vence: lost update, como dois saves do Active Record sem `lock_version`."
30 = "O Terraform também não enfileira por padrão: falha, e quem perdeu roda de novo, já com o state novo."
```

```csharp name=Trava.cs
Estado estado;
List<string> nuvem;
var dono = 0; // 0: a trava está livre

Zerar(); // sem trava: os dois leem a v1
var ana = estado;
var bruno = estado;
Aplicar(ana, "fila");
Aplicar(bruno, "bucket"); // sobrescreve
Mostrar("sem trava: ");

Zerar(); // com trava: a Ana pega primeiro
TentarTravar();
ana = estado;
if (!TentarTravar())
    Console.WriteLine("Bruno: Error acquiring the state lock");
Aplicar(ana, "fila");
Destravar(); // a Ana soltou
TentarTravar();
Aplicar(estado, "bucket"); // relê a v2
Mostrar("com trava: ");

void Zerar()
{
    estado = new(1, ["db", "api"]);
    nuvem = [.. estado.Itens];
    Destravar();
}

bool TentarTravar() =>
    Interlocked.CompareExchange(ref dono, 1, 0) == 0;

void Destravar() => Volatile.Write(ref dono, 0);

// apply: cria na nuvem e grava um state novo
void Aplicar(Estado lido, string novo)
{
    nuvem.Add(novo);
    estado = new(lido.Versao + 1, [.. lido.Itens, novo]);
}

void Mostrar(string titulo)
{
    var orfaos = nuvem.Except(estado.Itens);
    Console.WriteLine(
        $"{titulo}[{string.Join(", ", estado.Itens)}] "
        + $"órfãos: [{string.Join(", ", orfaos)}]");
}

record Estado(int Versao, string[] Itens);
```

```output
sem trava: [db, api, bucket] órfãos: [fila]
Bruno: Error acquiring the state lock
com trava: [db, api, fila, bucket] órfãos: []
```

```notes
9 = "A última escrita vence: lost update, como dois saves do EF Core sem token de concorrência."
16 = "O Terraform também não enfileira por padrão: falha, e quem perdeu roda de novo, já com o state novo."
44 = "Órfão: existe na nuvem e não no state. O refresh só atualiza o que o state conhece; o bloco import liga endereço a ID real."
```

```cpp name=trava.cpp
#include <algorithm>
#include <atomic>
#include <print>
#include <string>
#include <string_view>
#include <vector>

struct State {
    int version;
    std::vector<std::string> items;
};

State state;
std::vector<std::string> cloud;
std::atomic<bool> locked;

void reset() {
    state = {1, {"db", "api"}};
    cloud = state.items;
    locked = false;
}

bool try_lock() {
    bool expected = false;
    return locked.compare_exchange_strong(expected, true);
}

// apply: cria na nuvem e grava um state novo
void apply(const State& seen, const std::string& added) {
    cloud.push_back(added);
    State next{seen.version + 1, seen.items};
    next.items.push_back(added);
    state = next;
}

void show(std::string_view title) {
    std::vector<std::string> orphans;
    for (const auto& item : cloud) {
        if (!std::ranges::contains(state.items, item)) {
            orphans.push_back(item);
        }
    }
    std::println("{}[{:n:}] órfãos: [{:n:}]", title, state.items, orphans);
}

int main() {
    reset(); // sem trava: os dois leem a v1
    State ana = state;
    State bruno = state;
    apply(ana, "fila");
    apply(bruno, "bucket"); // grava por cima
    show("sem trava: ");

    reset(); // com trava: Ana pega primeiro
    try_lock();
    ana = state;
    if (!try_lock()) {
        std::println("Bruno: Error acquiring the state lock");
    }
    apply(ana, "fila");
    locked = false; // Ana soltou
    try_lock();
    apply(state, "bucket"); // relê a v2
    show("com trava: ");
}
```

```output
sem trava: [db, api, bucket] órfãos: [fila]
Bruno: Error acquiring the state lock
com trava: [db, api, fila, bucket] órfãos: []
```

```notes
25 = "`compare_exchange_strong` pega a trava só se estiver livre, num passo atômico. Não espera: devolve false."
30 = "Órfão: existe na nuvem e não no state. O refresh só atualiza o que o state conhece; o bloco import liga endereço a ID real."
51 = "A última escrita vence: lost update, como duas transações sem coluna de versão."
57 = "Por padrão o Terraform também não enfileira: falha, e quem rodou roda de novo, já com o state novo."
```

## incidente-orfao.log

{{quiz:c3-incident-1}}

# Mais fundo: o que o entrevistador cava

- Recurso com estado muda por migração planejada: réplica na zona nova, sincronizar, trocar numa janela e remover o antigo por último.
- Dez serviços e três ambientes: módulos versionados, uma raiz e um state por ambiente e por camada.
- O moved é o caminho de time; o state mv é conserto pontual, à mão.

## plan-zona.txt

{{quiz:c4-incident-1}}

## estrutura.md

```md
# Dez serviços, três ambientes
- **Módulo**: pacote com variáveis e outputs, versionado como biblioteca. Ex.: serviço, fila, alarmes e role de **IAM** (Identity and Access Management, Gerenciamento de Identidade e Acesso).
- Uma **raiz** por ambiente e por camada (rede, dados, cada serviço), cada uma com seu state. As diferenças vão em variáveis.
- State pequeno: plan rápido e raio de impacto pequeno.
- Pastas em vez de workspaces, quando os ambientes diferem muito.
- **CDK** (Cloud Development Kit, Kit de Desenvolvimento de Nuvem) e Pulumi: infra em linguagem de programação, Java inclusive. Mais poder de abstração; mais fácil escrever algo difícil de revisar.
```

```notes
3 = "Terraform para cluster, rede, bancos e IAM. Os manifests dos serviços ficam com Helm e GitOps, fora do state."
5 = "Workspaces dividem o mesmo código, com states separados: servem a ambientes quase iguais. Se prod difere muito, pastas com raízes próprias mostram a diferença no PR."
```

```ruby name=estrutura.md
# Dez serviços, três ambientes
- **Módulo**: pacote com variáveis e outputs, versionado como biblioteca. Ex.: serviço, fila, alarmes e role de **IAM** (Identity and Access Management, Gerenciamento de Identidade e Acesso).
- Uma **raiz** por ambiente e por camada (rede, dados, cada serviço), cada uma com seu state. As diferenças vão em variáveis.
- State pequeno: plan rápido e raio de impacto pequeno.
- Pastas em vez de workspaces, quando os ambientes diferem muito.
- **CDK** (Cloud Development Kit, Kit de Desenvolvimento de Nuvem) e Pulumi: infra em linguagem de programação, sem suporte oficial a Ruby. Um script pode gerar arquivos `.tf.json`: mais poder de abstração; mais fácil escrever algo difícil de revisar.
```

```notes
3 = "Terraform para cluster, rede, bancos e IAM. Os manifests dos serviços ficam com Helm e GitOps, fora do state."
5 = "Workspaces separam o mesmo código, com states separados: servem a ambientes quase idênticos. Se prod difere muito, pastas com raízes próprias deixam a diferença visível no PR."
```

```panel
kind = "table"
title = "moved × state mv"
header = ["", "moved", "state mv"]
rows = [
  ["onde fica", "no código, revisado no PR", "comando à mão"],
  ["quando age", "no próximo plan, em cada ambiente", "na hora, só no state em que rodou"],
  ["bom para", "fluxo de time e pipeline", "conserto pontual"],
]
```
