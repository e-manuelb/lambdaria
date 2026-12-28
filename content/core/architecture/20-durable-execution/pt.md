+++
title = "Execução durável"
npc = "Dona Perpétua Retomada"
hello = [
  "O cartório daqui não perde processo: tudo o que aconteceu está no livro.",
  "Acabou a luz no meio? Abro o livro, releio e continuo da linha seguinte.",
]
after = "Memória de processo some com o processo. O que está no livro, não."

[techniques.record-then-replay]
name = "Registrar e reexecutar"
desc = "Cada passo concluído vai para um histórico; depois de uma queda, o código roda de novo e recebe o resultado gravado em vez de repetir o passo."

[techniques.keep-workflow-deterministic]
name = "Manter o workflow determinístico"
desc = "O código do workflow decide só com a entrada e o histórico; relógio, sorteio, rede e configuração passam por um passo gravado."

[techniques.make-activities-repeatable]
name = "Tornar a atividade repetível"
desc = "Uma atividade pode rodar de novo; mande ao outro serviço uma chave que identifique a operação de negócio."

[techniques.compensate-the-doubtful]
name = "Compensar também a dúvida"
desc = "Um passo que estourou o tempo pode ter acontecido; a compensação precisa alcançá-lo e aceitar não achar nada."
+++

# Um processo que sobrevive ao processo

- Um **workflow** é código de vários passos que termina mesmo que a máquina caia no meio.
- Cada efeito no mundo é uma **atividade**; o motor grava o resultado num histórico.
- Na retomada, o motor roda o workflow desde o começo e devolve os resultados gravados.

## ideia.md

```md
# O livro do cartório
- Matrícula em uma escola: criar conta, criar caixa de e-mail, mandar boas-vindas. Cair entre o 2º e o 3º passo deixa um aluno pela metade.
- Motores de **execução durável** (Temporal, Restate, Azure Durable Functions) guardam o andamento fora do seu processo.
- **Atividade**: o passo que fala com o mundo. **Workflow**: o código que decide a ordem.
- **Replay**: o motor executa o workflow de novo. Para cada atividade já no histórico, entrega o resultado sem chamá-la.
- O que se guarda é o histórico, não a pilha nem a thread.
- O histórico tem limite de tamanho: um laço muito longo recomeça numa execução nova, levando o estado.
```

```panel
kind = "flow"
title = "Retomada depois da queda"
steps = [
  "o worker morre",
  "outro worker pega a execução",
  "o workflow roda desde a primeira linha",
  "passos gravados devolvem o resultado",
  "o primeiro passo sem registro executa",
]
```

## Retomada.java

```java
import java.util.*;
import java.util.function.Supplier;

public class Retomada {
    static final List<String> historico = new ArrayList<>();
    static int posicao;

    static String passo(String nome, Supplier<String> atividade) {
        if (posicao < historico.size())
            return historico.get(posicao++);
        System.out.println("  executa " + nome);
        String resultado = atividade.get();
        historico.add(resultado);
        posicao++;
        return resultado;
    }

    static void matricular(boolean cai) {
        posicao = 0;
        String conta = passo("criar-conta", () -> "c-7");
        String caixa = passo("criar-caixa", () -> conta + "@escola");
        if (cai) throw new IllegalStateException("queda de energia");
        passo("boas-vindas", () -> "enviado a " + caixa);
    }

    public static void main(String[] args) {
        for (boolean cai : new boolean[] {true, false}) {
            System.out.println("inicio, gravados=" + historico.size());
            try {
                matricular(cai);
            } catch (IllegalStateException e) {
                System.out.println("  " + e.getMessage());
            }
        }
        System.out.println(historico);
    }
}
```

```output
inicio, gravados=0
  executa criar-conta
  executa criar-caixa
  queda de energia
inicio, gravados=2
  executa boas-vindas
[c-7, c-7@escola, enviado a c-7@escola]
```

```notes
10 = "Já gravado: devolve sem chamar a atividade."
22 = "A queda acontece depois de dois passos gravados."
```

```go name=retomada.go
package main

import (
	"errors"
	"fmt"
)

var (
	historico []string
	posicao   int
)

func passo(nome string, atividade func() string) string {
	if posicao < len(historico) {
		posicao++
		return historico[posicao-1]
	}
	fmt.Println("  executa", nome)
	resultado := atividade()
	historico = append(historico, resultado)
	posicao++
	return resultado
}

func matricular(cai bool) error {
	posicao = 0
	conta := passo("criar-conta", func() string { return "c-7" })
	caixa := passo("criar-caixa", func() string { return conta + "@escola" })
	if cai {
		return errors.New("queda de energia")
	}
	passo("boas-vindas", func() string { return "enviado a " + caixa })
	return nil
}

func main() {
	for _, cai := range []bool{true, false} {
		fmt.Printf("início, gravados=%d\n", len(historico))
		if err := matricular(cai); err != nil {
			fmt.Println(" ", err)
		}
	}
	fmt.Println(historico)
}
```

```output
início, gravados=0
  executa criar-conta
  executa criar-caixa
  queda de energia
início, gravados=2
  executa boas-vindas
[c-7 c-7@escola enviado a c-7@escola]
```

```notes
16 = "Já gravado: devolve sem chamar a atividade."
30 = "A queda acontece depois de dois passos gravados."
```

```python name=retomada.py
from collections.abc import Callable

historico: list[str] = []
posicao = 0


def passo(nome: str, atividade: Callable[[], str]) -> str:
    global posicao
    if posicao < len(historico):
        posicao += 1
        return historico[posicao - 1]
    print("  executa", nome)
    resultado = atividade()
    historico.append(resultado)
    posicao += 1
    return resultado


def matricular(cai: bool) -> None:
    global posicao
    posicao = 0
    conta = passo("criar-conta", lambda: "c-7")
    caixa = passo("criar-caixa", lambda: f"{conta}@escola")
    if cai:
        raise RuntimeError("queda de energia")
    passo("boas-vindas", lambda: f"enviado a {caixa}")


for cai in (True, False):
    print(f"inicio, gravados={len(historico)}")
    try:
        matricular(cai)
    except RuntimeError as erro:
        print(" ", erro)
print(historico)
```

```output
inicio, gravados=0
  executa criar-conta
  executa criar-caixa
  queda de energia
inicio, gravados=2
  executa boas-vindas
['c-7', 'c-7@escola', 'enviado a c-7@escola']
```

```notes
9 = "Já gravado: devolve sem chamar a atividade."
24 = "A queda acontece depois de dois passos gravados."
```

```typescript name=retomada.ts
const historico: string[] = [];
let posicao = 0;

function passo(nome: string, atividade: () => string): string {
  if (posicao < historico.length) {
    return historico[posicao++];
  }
  console.log(`  executa ${nome}`);
  const resultado = atividade();
  historico.push(resultado);
  posicao++;
  return resultado;
}

function matricular(cai: boolean): void {
  posicao = 0;
  const conta = passo("criar-conta", () => "c-7");
  const caixa = passo("criar-caixa", () => `${conta}@escola`);
  if (cai) throw new Error("queda de energia");
  passo("boas-vindas", () => `enviado a ${caixa}`);
}

for (const cai of [true, false]) {
  console.log(`início, gravados=${historico.length}`);
  try {
    matricular(cai);
  } catch (erro) {
    if (!(erro instanceof Error)) throw erro;
    console.log(`  ${erro.message}`);
  }
}
console.log(historico);
```

```output
início, gravados=0
  executa criar-conta
  executa criar-caixa
  queda de energia
início, gravados=2
  executa boas-vindas
[ 'c-7', 'c-7@escola', 'enviado a c-7@escola' ]
```

```notes
6 = "Já gravado: devolve sem chamar a atividade."
19 = "A queda acontece depois de dois passos gravados."
```

```kotlin name=retomada.kt
val historico = mutableListOf<String>()
var posicao = 0

fun passo(nome: String, atividade: () -> String): String {
    if (posicao < historico.size) return historico[posicao++]
    println("  executa $nome")
    return atividade().also {
        historico += it
        posicao++
    }
}

fun matricular(cai: Boolean) {
    posicao = 0
    val conta = passo("criar-conta") { "c-7" }
    val caixa = passo("criar-caixa") { "$conta@escola" }
    check(!cai) { "queda de energia" }
    passo("boas-vindas") { "enviado a $caixa" }
}

fun main() {
    for (cai in listOf(true, false)) {
        println("início, gravados=${historico.size}")
        try {
            matricular(cai)
        } catch (e: IllegalStateException) {
            println("  ${e.message}")
        }
    }
    println(historico)
}
```

```output
início, gravados=0
  executa criar-conta
  executa criar-caixa
  queda de energia
início, gravados=2
  executa boas-vindas
[c-7, c-7@escola, enviado a c-7@escola]
```

```notes
5 = "Já gravado: devolve sem chamar a atividade."
17 = "A queda acontece depois de dois passos gravados."
```

## incidente-onboarding.log

{{quiz:c1-incident-1}}

# O código que precisa se repetir igual

- O replay só funciona se o código pedir as mesmas atividades, na mesma ordem.
- Tudo o que pode mudar entre uma execução e outra entra por um passo gravado.
- Mudar o código com execuções abertas exige versão.

## ideia.md

```md
# O mesmo caminho, sempre
- O motor compara o que o código pede agora com o que o histórico registrou. Se divergir, a execução para de avançar com um erro de **não determinismo**.
- Fontes de divergência: relógio, sorteio, ids aleatórios, variável de ambiente, configuração, banco, rede, ordem entre threads.
- Regra: o workflow decide; quem olha para fora é uma atividade, ou a função do motor feita para isso (hora, sorteio, id).
- Mudança no código: acrescentar, tirar ou reordenar chamadas quebra o replay de quem já começou. Alguns motores oferecem marcas de **versão** no código; outros mantêm o código antigo atendendo as execuções antigas.
```

## Desvio.java

```java
import java.util.*;

public class Desvio {
    static String reexecuta(List<String> historico, List<String> pede) {
        for (int i = 0; i < historico.size(); i++) {
            if (!pede.get(i).equals(historico.get(i)))
                return "divergiu no passo " + (i + 1) + ": gravado "
                    + historico.get(i) + ", pedido " + pede.get(i);
        }
        return "ok";
    }

    static List<String> pedido(int hora) {
        String aviso = hora < 12 ? "aviso-manha" : "aviso-tarde";
        return List.of("reservar", aviso, "cobrar");
    }

    public static void main(String[] args) {
        var historico = List.of("reservar", "aviso-manha");
        System.out.println(reexecuta(historico, pedido(11)));
        System.out.println(reexecuta(historico, pedido(15)));
    }
}
```

```output
ok
divergiu no passo 2: gravado aviso-manha, pedido aviso-tarde
```

```notes
14 = "A hora do relógio escolhe a atividade: no replay da tarde, o caminho muda."
```

```go name=desvio.go
package main

import "fmt"

func reexecutar(historico, pede []string) string {
	for i := range historico {
		if pede[i] != historico[i] {
			return fmt.Sprintf("divergiu no passo %d: gravado %s, pedido %s",
				i+1, historico[i], pede[i])
		}
	}
	return "ok"
}

func pedido(hora int) []string {
	aviso := "aviso-tarde"
	if hora < 12 {
		aviso = "aviso-manha"
	}
	return []string{"reservar", aviso, "cobrar"}
}

func main() {
	historico := []string{"reservar", "aviso-manha"}
	fmt.Println(reexecutar(historico, pedido(11)))
	fmt.Println(reexecutar(historico, pedido(15)))
}
```

```output
ok
divergiu no passo 2: gravado aviso-manha, pedido aviso-tarde
```

```notes
17 = "A hora do relógio escolhe a atividade: no replay da tarde, o caminho muda."
```

```python name=desvio.py
def reexecuta(historico: list[str], pede: list[str]) -> str:
    for numero, gravado in enumerate(historico, start=1):
        pedido_agora = pede[numero - 1]
        if pedido_agora != gravado:
            return (
                f"divergiu no passo {numero}: "
                f"gravado {gravado}, pedido {pedido_agora}"
            )
    return "ok"


def pedido(hora: int) -> list[str]:
    aviso = "aviso-manha" if hora < 12 else "aviso-tarde"
    return ["reservar", aviso, "cobrar"]


historico = ["reservar", "aviso-manha"]
print(reexecuta(historico, pedido(11)))
print(reexecuta(historico, pedido(15)))
```

```output
ok
divergiu no passo 2: gravado aviso-manha, pedido aviso-tarde
```

```notes
13 = "A hora do relógio escolhe a atividade: no replay da tarde, o caminho muda."
```

```typescript name=desvio.ts
function reexecutar(historico: string[], pede: string[]): string {
  for (const [indice, gravado] of historico.entries()) {
    if (pede[indice] !== gravado) {
      return `divergiu no passo ${indice + 1}: `
        + `gravado ${gravado}, pedido ${pede[indice]}`;
    }
  }
  return "ok";
}

function pedido(hora: number): string[] {
  const aviso = hora < 12 ? "aviso-manha" : "aviso-tarde";
  return ["reservar", aviso, "cobrar"];
}

const historico = ["reservar", "aviso-manha"];
console.log(reexecutar(historico, pedido(11)));
console.log(reexecutar(historico, pedido(15)));
```

```output
ok
divergiu no passo 2: gravado aviso-manha, pedido aviso-tarde
```

```notes
12 = "A hora do relógio escolhe a atividade: no replay da tarde, o caminho muda."
```

```kotlin name=desvio.kt
fun reexecutar(historico: List<String>, pede: List<String>): String {
    val i = historico.indices.firstOrNull { pede[it] != historico[it] }
        ?: return "ok"
    return "divergiu no passo ${i + 1}: " +
        "gravado ${historico[i]}, pedido ${pede[i]}"
}

fun pedido(hora: Int): List<String> {
    val aviso = if (hora < 12) "aviso-manha" else "aviso-tarde"
    return listOf("reservar", aviso, "cobrar")
}

fun main() {
    val historico = listOf("reservar", "aviso-manha")
    println(reexecutar(historico, pedido(11)))
    println(reexecutar(historico, pedido(15)))
}
```

```output
ok
divergiu no passo 2: gravado aviso-manha, pedido aviso-tarde
```

```notes
9 = "A hora do relógio escolhe a atividade: no replay da tarde, o caminho muda."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-deploy.log

{{quiz:c2-incident-1}}

# Atividades rodam pelo menos uma vez

- A queda pode vir depois do efeito e antes do registro; então a atividade roda de novo.
- Cada atividade tem prazo e política de retry; a longa manda **heartbeat**.
- Esperas longas viram temporizadores do motor, não `sleep` na sua thread.

## ideia.md

```md
# O efeito aconteceu, o registro não
- Entre "o outro serviço fez" e "o histórico anotou" há uma fresta. Cair ali repete a atividade: é o **pelo menos uma vez** da entrega garantida.
- Passe ao serviço uma chave que identifique a **operação de negócio**, como no mestre de idempotência.
- Retry com backoff e erros que não se repetem: a política fica na atividade (ver Resiliência).
- Atividade longa manda **heartbeat**: um sinal de vida, com um prazo próprio entre uma batida e a seguinte.
- **Temporizador durável**: "espere 30 dias" é um registro no motor; nenhuma thread fica parada.
```

## JanelaDeFalha.java

```java
public class JanelaDeFalha {
    static int entregas;

    static boolean tentativa(int numero) {
        entregas++;                       // o efeito no mundo
        boolean registrou = numero > 1;   // a 1a cai antes de gravar
        System.out.println("tentativa " + numero
            + ": entregas=" + entregas + " gravado=" + registrou);
        return registrou;
    }

    public static void main(String[] args) {
        int numero = 1;
        while (!tentativa(numero)) numero++;
    }
}
```

```output
tentativa 1: entregas=1 gravado=false
tentativa 2: entregas=2 gravado=true
```

```notes
5 = "O efeito sai do seu processo antes de o motor saber."
```

```go name=janela_de_falha.go
package main

import "fmt"

var entregas int

func tentativa(numero int) bool {
	entregas++              // o efeito no mundo
	registrou := numero > 1 // a 1ª cai antes de gravar
	fmt.Printf("tentativa %d: entregas=%d gravado=%t\n",
		numero, entregas, registrou)
	return registrou
}

func main() {
	numero := 1
	for !tentativa(numero) {
		numero++
	}
}
```

```output
tentativa 1: entregas=1 gravado=false
tentativa 2: entregas=2 gravado=true
```

```notes
8 = "O efeito sai do seu processo antes de o motor saber."
```

```python name=janela_de_falha.py
from itertools import count

entregas = 0


def tentativa(numero: int) -> bool:
    global entregas
    entregas += 1            # o efeito no mundo
    registrou = numero > 1   # a 1a cai antes de gravar
    print(f"tentativa {numero}: entregas={entregas} gravado={registrou}")
    return registrou


for numero in count(1):
    if tentativa(numero):
        break
```

```output
tentativa 1: entregas=1 gravado=False
tentativa 2: entregas=2 gravado=True
```

```notes
8 = "O efeito sai do seu processo antes de o motor saber."
```

```typescript name=janela-de-falha.ts
let entregas = 0;

function tentativa(numero: number): boolean {
  entregas++; // o efeito no mundo
  const registrou = numero > 1; // a 1ª cai antes de gravar
  console.log(`tentativa ${numero}: entregas=${entregas} gravado=${registrou}`);
  return registrou;
}

let numero = 1;
while (!tentativa(numero)) numero++;
```

```output
tentativa 1: entregas=1 gravado=false
tentativa 2: entregas=2 gravado=true
```

```notes
4 = "O efeito sai do seu processo antes de o motor saber."
```

```kotlin name=janela_de_falha.kt
var entregas = 0

fun tentativa(numero: Int): Boolean {
    entregas++                       // o efeito no mundo
    val registrou = numero > 1       // a 1ª cai antes de gravar
    println("tentativa $numero: entregas=$entregas gravado=$registrou")
    return registrou
}

fun main() {
    generateSequence(1) { it + 1 }.first(::tentativa)
}
```

```output
tentativa 1: entregas=1 gravado=false
tentativa 2: entregas=2 gravado=true
```

```notes
4 = "O efeito sai do seu processo antes de o motor saber."
```

## incidente-video.log

{{quiz:c3-incident-1}}

# Workflow e saga

- Um workflow durável é um bom lugar para a saga orquestrada: o estado e os prazos já ficam guardados.
- A compensação continua sendo código seu, e não há isolamento.
- O motor tem custo, e nem todo fluxo paga por ele.

## ideia.md

```md
# O que o motor faz e o que continua com você
- Na saga escrita à mão, você guarda o passo atual numa tabela, relê, agenda prazos. O motor faz essa parte.
- Ele **não** inventa a compensação, não desfaz e-mail enviado e não esconde dos outros o estado intermediário (ver transações distribuídas).
- A compensação é uma lista no próprio workflow, desfeita do último passo para o primeiro.
- Uma atividade que desistiu por prazo pode ter feito o serviço. Falta de resposta não é "não".
- Custo: mais um sistema para operar, latência por passo gravado e as regras de determinismo.
```

```panel
kind = "table"
title = "Saga à mão ou workflow"
caption = "Quem faz o quê."
header = ["Tarefa", "À mão", "Workflow durável"]
rows = [
  ["lembrar o passo atual", "sua tabela", "o motor"],
  ["prazos e retries", "seu agendador", "o motor"],
  ["desfazer", "você", "você"],
]
```

## incidente-pedido.log

{{quiz:c4-incident-1}}
