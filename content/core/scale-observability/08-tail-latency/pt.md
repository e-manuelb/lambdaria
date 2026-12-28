+++
title = "Latência de cauda"
npc = "Seu Quintino Cauda"
hello = [
  "Todo mundo olha o meio da fila. Eu fico no fim dela.",
  "Um chamado lento em cem parece pouco até a sua tela fazer cem chamados.",
]
after = "A cauda não some. Você decide quanto dela o usuário precisa sentir."

[techniques.count-the-fan-out]
name = "Contar o fan-out"
desc = "Uma resposta que espera n chamadas é lenta se qualquer uma for; calcule o percentil que cada dependência precisa cumprir."

[techniques.measure-from-the-due-time]
name = "Medir do horário marcado"
desc = "Meça desde quando a requisição deveria sair; quem espera a anterior acabar esconde as que ficaram na fila."

[techniques.hedge-after-p95]
name = "Mandar uma cópia atrasada"
desc = "Depois do p95 sem resposta, repita uma leitura em outra réplica, use a primeira que der certo e limite a fatia de cópias."

[techniques.spend-the-remaining-time]
name = "Gastar o tempo que sobra"
desc = "Passe adiante o prazo restante e devolva uma resposta parcial quando um pedaço opcional não chegar."
+++

# O raro vira comum

- Percentis e médias você viu em Logs, métricas e rastros. Aqui a questão é o que acontece quando uma resposta depende de muitas.
- Com **fan-out**, basta uma chamada lenta para a resposta inteira ser lenta.
- Quanto mais chamadas, mais alto precisa ser o percentil que você cuida em cada dependência.

## ideia.md

```md
# A tela espera a mais lenta
- Uma tela junta preço, estoque, frete e avaliações em paralelo. Ela termina quando a **última** chega.
- Se cada chamada é lenta 1 vez em 100 e elas são independentes, a chance de todas irem bem é 0,99 multiplicado por si mesmo, uma vez por chamada.
- Sequência ou paralelo, a lógica é a mesma: cada chamada é mais um bilhete da loteria ruim.
- Reduzir o número de chamadas (lote, agregação) baixa a chance sem acelerar nenhum serviço.
```

## Leque.java

```java
import java.util.Locale;

public class Leque {
    public static void main(String[] args) {
        Locale.setDefault(Locale.of("pt", "BR"));
        double rapida = 0.99;
        for (int n : new int[] {1, 10, 50, 100}) {
            double todas = Math.pow(rapida, n);
            System.out.printf("fan-out %3d: %.1f%% das telas lentas%n",
                n, 100 * (1 - todas));
        }
    }
}
```

```output
fan-out   1: 1,0% das telas lentas
fan-out  10: 9,6% das telas lentas
fan-out  50: 39,5% das telas lentas
fan-out 100: 63,4% das telas lentas
```

```notes
8 = "Todas rápidas: multiplique a chance de cada uma."
```

```python name=leque.py
DECIMAL = ","
rapida = 0.99
for n in (1, 10, 50, 100):
    todas = rapida**n
    parte = f"{100 * (1 - todas):.1f}".replace(".", DECIMAL)
    print(f"fan-out {n:3}: {parte}% das telas lentas")
```

```output
fan-out   1: 1,0% das telas lentas
fan-out  10: 9,6% das telas lentas
fan-out  50: 39,5% das telas lentas
fan-out 100: 63,4% das telas lentas
```

```notes
4 = "Todas rápidas: multiplique a chance de cada uma."
```

```go name=leque.go
package main

import (
	"fmt"
	"math"
	"strings"
)

const (
	rapida  = 0.99
	virgula = ","
)

func main() {
	for _, n := range []int{1, 10, 50, 100} {
		todas := math.Pow(rapida, float64(n))
		fatia := fmt.Sprintf("%.1f", 100*(1-todas))
		fatia = strings.Replace(fatia, ".", virgula, 1)
		fmt.Printf("fan-out %3d: %s%% das telas lentas\n", n, fatia)
	}
}
```

```output
fan-out   1: 1,0% das telas lentas
fan-out  10: 9,6% das telas lentas
fan-out  50: 39,5% das telas lentas
fan-out 100: 63,4% das telas lentas
```

```notes
16 = "Todas rápidas: multiplique a chance de cada uma."
```

```typescript name=leque.ts
const umaCasa = new Intl.NumberFormat("pt-BR", {
  minimumFractionDigits: 1,
  maximumFractionDigits: 1,
});
const rapida = 0.99;

for (const n of [1, 10, 50, 100]) {
  const todas = rapida ** n;
  const parte = umaCasa.format(100 * (1 - todas));
  const conta = String(n).padStart(3);
  console.log(`fan-out ${conta}: ${parte}% das telas lentas`);
}
```

```output
fan-out   1: 1,0% das telas lentas
fan-out  10: 9,6% das telas lentas
fan-out  50: 39,5% das telas lentas
fan-out 100: 63,4% das telas lentas
```

```notes
8 = "Todas rápidas: multiplique a chance de cada uma."
```

```kotlin name=leque.kt
import java.util.Locale
import kotlin.math.pow

fun main() {
    val rapida = 0.99
    for (n in listOf(1, 10, 50, 100)) {
        val todas = rapida.pow(n)
        val linha = "fan-out %3d: %.1f%% das telas lentas"
        println(linha.format(Locale.of("pt", "BR"), n, 100 * (1 - todas)))
    }
}
```

```output
fan-out   1: 1,0% das telas lentas
fan-out  10: 9,6% das telas lentas
fan-out  50: 39,5% das telas lentas
fan-out 100: 63,4% das telas lentas
```

```notes
7 = "Todas rápidas: multiplique a chance de cada uma."
```

```panel
kind = "bars"
title = "Telas lentas, com 1% de chamadas lentas"
unit = "%"
items = [
  { label = "1 chamada", value = 1.0, color = "ok", text = "1%" },
  { label = "10 chamadas", value = 9.6, color = "acento", text = "9,6%" },
  { label = "100 chamadas", value = 63.4, color = "erro", text = "63,4%" },
]
```

## incidente-vitrine.log

{{quiz:c1-incident-1}}

# De onde vem a cauda

- A cauda costuma vir de **esperar**, não de calcular: fila, pausa, disputa, cache frio.
- Perto da saturação, a fila cresce muito mais rápido que a carga.
- Um teste que só manda a próxima requisição depois da resposta esconde a espera.

## ideia.md

```md
# Onde o tempo se esconde
- **Fila**: com um atendente e chegadas aleatórias, a espera média cresce como u/(1−u), onde u é a ocupação. De 80% para 90%, ela mais que dobra.
- **Pausas**: coleta de lixo, compactação, checkpoint.
- **Disputa**: vizinho barulhento, lock, pool de conexões. **Frio**: cache vazio, conexão nova.
- **Omissão coordenada**: o gerador de carga fica preso na resposta lenta e deixa de enviar as que viriam. O relatório mostra uma amostra ruim onde houve cem usuários esperando.
```

## Omissao.java

```java
public class Omissao {
    public static void main(String[] args) {
        long livre = 0, atrasadas = 0, sentidas = 0;
        for (int i = 0; i < 1000; i++) {
            long marcada = i * 10L;           // uma a cada 10 ms
            long servico = i == 500 ? 1000 : 1;
            long inicio = Math.max(marcada, livre);
            livre = inicio + servico;
            if (servico > 100) atrasadas++;
            if (livre - marcada > 100) sentidas++;
        }
        System.out.println("lentas para o servidor: " + atrasadas);
        System.out.println("lentas para o usuario:  " + sentidas);
    }
}
```

```output
lentas para o servidor: 1
lentas para o usuario:  100
```

```notes
9 = "Contar só o tempo de serviço vê uma parada."
10 = "Contar desde o horário marcado vê a fila que ela criou."
```

```python name=omissao.py
livre = atrasadas = sentidas = 0
for i in range(1000):
    marcada = i * 10  # uma a cada 10 ms
    servico = 1000 if i == 500 else 1
    inicio = max(marcada, livre)
    livre = inicio + servico
    if servico > 100:
        atrasadas += 1
    if livre - marcada > 100:
        sentidas += 1
print(f"lentas para o servidor: {atrasadas}")
print(f"lentas para o usuário:  {sentidas}")
```

```output
lentas para o servidor: 1
lentas para o usuário:  100
```

```notes
7 = "Contar só o tempo de serviço vê uma parada."
9 = "Contar desde o horário marcado vê a fila que ela criou."
```

```go name=omissao.go
package main

import "fmt"

func main() {
	livre, atrasadas, sentidas := 0, 0, 0
	for i := range 1000 {
		marcada := i * 10 // uma a cada 10 ms
		servico := 1
		if i == 500 {
			servico = 1000
		}
		livre = max(marcada, livre) + servico
		if servico > 100 {
			atrasadas++
		}
		if livre-marcada > 100 {
			sentidas++
		}
	}
	fmt.Println("lentas para o servidor:", atrasadas)
	fmt.Println("lentas para o usuário: ", sentidas)
}
```

```output
lentas para o servidor: 1
lentas para o usuário:  100
```

```notes
14 = "Contar só o tempo de serviço vê uma parada."
17 = "Contar desde o horário marcado vê a fila que ela criou."
```

```typescript name=omissao.ts
let livre = 0;
let atrasadas = 0;
let sentidas = 0;
for (let i = 0; i < 1000; i++) {
  const marcada = i * 10; // uma a cada 10 ms
  const servico = i === 500 ? 1000 : 1;
  const inicio = Math.max(marcada, livre);
  livre = inicio + servico;
  if (servico > 100) atrasadas++;
  if (livre - marcada > 100) sentidas++;
}
console.log(`lentas para o servidor: ${atrasadas}`);
console.log(`lentas para o usuário:  ${sentidas}`);
```

```output
lentas para o servidor: 1
lentas para o usuário:  100
```

```notes
9 = "Contar só o tempo de serviço vê uma parada."
10 = "Contar desde o horário marcado vê a fila que ela criou."
```

```kotlin name=omissao.kt
fun main() {
    var livre = 0
    var atrasadas = 0
    var sentidas = 0
    for (i in 0..<1000) {
        val marcada = i * 10 // uma a cada 10 ms
        val servico = if (i == 500) 1000 else 1
        livre = maxOf(marcada, livre) + servico
        if (servico > 100) atrasadas++
        if (livre - marcada > 100) sentidas++
    }
    println("lentas para o servidor: $atrasadas")
    println("lentas para o usuário:  $sentidas")
}
```

```output
lentas para o servidor: 1
lentas para o usuário:  100
```

```notes
9 = "Contar só o tempo de serviço vê uma parada."
10 = "Contar desde o horário marcado vê a fila que ela criou."
```


## incidente-pausa.log

{{quiz:c2-incident-1}}

# Pedir duas vezes, com juízo

- Uma **requisição de reserva** (hedged request) repete a chamada em outra réplica quando a primeira demora.
- Ela só parte depois do p95, então pesa pouco.
- Vale para leitura idempotente, com um teto na fatia de cópias.

## ideia.md

```md
# Uma cópia da chamada
- Sem resposta depois do p95, mande a mesma leitura a **outra** réplica. Use a primeira que der certo e cancele a outra.
- Num dia normal, só cerca de 5 em cada 100 chamadas ganham cópia.
- **Teto**: limite as cópias a uma fatia do tráfego.
- Só repita o que pode rodar duas vezes. Uma escrita pede chave de idempotência.
- Antes de ligar a cópia, descubra por que aquelas chamadas demoram.
```

```panel
kind = "flow"
title = "Uma leitura com reserva"
steps = [
  "manda à réplica A",
  "passa o p95 sem resposta",
  "manda à réplica B",
  "fica a primeira que der certo",
  "cancela a outra",
]
```

## incidente-reserva.log

{{quiz:c3-incident-1}}

# Viver com o prazo

- Cada etapa recebe o **tempo que sobra**, não um prazo cheio.
- O que é opcional pode faltar na resposta.
- Percentis não se somam: meça de ponta a ponta.

## ideia.md

```md
# O orçamento de latência
- O usuário tem um prazo só. A etapa 3 precisa saber quanto as etapas 1 e 2 já gastaram. O **prazo propagado** (no gRPC, o deadline) leva isso adiante.
- Quando o prazo acaba, pare o trabalho: ninguém mais vai ler a resposta.
- **Resposta parcial**: recomendações atrasadas viram uma lista vazia; o preço, não.
- O p99 do total não é a soma dos p99 das etapas. Orçamento por etapa é um guia; o que vale é medir o pedido inteiro.
```

## incidente-prazo.log

{{quiz:c4-incident-1}}
