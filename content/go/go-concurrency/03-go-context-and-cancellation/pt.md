+++
title = "Contexto, cancelamento e vazamentos"
npc = "Mestra Sefa Ampulheta"
hello = [
  "Trabalho que ninguém mais quer deve parar. Um `Context` é o jeito de avisar.",
  "Passe-o adiante, escute-o, e nada fica para trás depois que você sai.",
]
after = "Na hora certa. Toda chamada tem um limite, toda goroutine tem uma saída, e todo cancel é chamado."

[techniques.always-call-cancel]
name = "Sempre chame cancel"
desc = "Escreva `defer cancel()` logo depois de criar o contexto. Isso libera o timer e os filhos mesmo quando o trabalho acaba cedo."

[techniques.stop-goroutines-on-ctx-done]
name = "Vigie ctx.Done onde for bloquear"
desc = "Uma goroutine que pode esperar precisa de saída: um `select` com `ctx.Done()` ao lado de cada envio ou recebimento."

[techniques.set-a-timeout-on-every-remote-call]
name = "Prazo em toda chamada remota"
desc = "Uma dependência pode nunca responder. Derive um contexto com `WithTimeout` para cada chamada, a partir do contexto da requisição."
+++

# Passar o contexto

- `ctx` é o primeiro parâmetro.
- `WithCancel` cria um sinal de parada.
- `defer cancel()` o libera.

## ideia.md

```md
# Passar o contexto
- Um `context.Context` leva um sinal de cancelamento, um prazo e valores da requisição.
- Por convenção é o primeiro parâmetro, chamado `ctx`, e não se guarda numa struct.
- `context.Background()` é a raiz, usada no `main`, em testes e na inicialização.
- `ctx, cancel := context.WithCancel(parent)` cria um filho que você pode parar.
- Cancelar o pai cancela todos os filhos. Cancelar um filho não mexe no pai.
- `ctx.Done()` é um canal fechado no cancelamento, e `ctx.Err()` diz o motivo.
- Chamar `cancel` mais de uma vez é seguro, e o `go vet` avisa quando nunca é chamado.
- Veja a documentação do Go, "Go Concurrency Patterns: Context".
```

```notes
3 = "Quem lê espera encontrá-lo ali."
6 = "A árvore tem um só sentido."
```

## parar_trabalhador.go

```go
package main

import (
	"context"
	"fmt"
	"sync"
)

func trabalhar(ctx context.Context) {
	<-ctx.Done()
	fmt.Println("trabalhador:", ctx.Err())
}

func main() {
	ctx, cancel := context.WithCancel(context.Background())
	var wg sync.WaitGroup
	wg.Go(func() { trabalhar(ctx) })
	cancel()
	wg.Wait()
}
```

```output
trabalhador: context canceled
```

```notes
10 = "Bloqueia até alguém cancelar."
18 = "Este é o sinal de parada."
```

## saudar_visita.go

```go
package main

import (
	"context"
	"fmt"
)

func saudar(ctx context.Context, nome string) error {
	if err := ctx.Err(); err != nil {
		return err
	}
	fmt.Println("ola", nome)
	return nil
}

func main() {
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	fmt.Println(saudar(ctx, "Davi"))
	cancel()
	fmt.Println(saudar(ctx, "Lia"))
}
```

```output
ola Davi
<nil>
context canceled
```

```notes
8 = "O contexto vem primeiro."
18 = "Libere em todo caminho."
```

## incidente_abandonadas.log

{{quiz:c1-incident-1}}

# Prazos e causas

- `WithTimeout` limita quanto tempo.
- `ctx.Err` diz por que acabou.
- A causa pode dizer mais.

## ideia.md

```md
# Prazos e causas
- `context.WithTimeout(ctx, d)` cancela sozinho depois de `d`. `WithDeadline` recebe um instante.
- Um filho não vive mais que o pai: vale o limite que vier primeiro.
- Passado o limite, `ctx.Err()` é `context.DeadlineExceeded`; após `cancel`, `context.Canceled`.
- `WithCancelCause` deixa quem cancela dar um erro, lido com `context.Cause(ctx)`.
- `ctx.Err()` continua dizendo `context.Canceled` nesse caso.
- Um limite só vale se o código chamado observa o contexto.
- Chame `cancel` mesmo quando o trabalho acaba antes do limite: ele libera o timer.
- Veja a documentação de `context`.
```

```notes
4 = "Dois erros, dois motivos."
7 = "Nada é parado à força."
```

## chamada_lenta.go

```go
package main

import (
	"context"
	"errors"
	"fmt"
	"time"
)

func buscar(ctx context.Context) error {
	select {
	case <-time.After(2 * time.Second):
		return nil
	case <-ctx.Done():
		return ctx.Err()
	}
}

func main() {
	ctx, cancel := context.WithTimeout(context.Background(), 50*time.Millisecond)
	defer cancel()
	err := buscar(ctx)
	fmt.Println(err)
	fmt.Println(errors.Is(err, context.DeadlineExceeded))
}
```

```output
context deadline exceeded
true
```

```notes
14 = "O limite vence os 2 s de trabalho."
20 = "Bem abaixo do trabalho, então o resultado é estável."
```

## dar_motivo.go

```go
package main

import (
	"context"
	"errors"
	"fmt"
)

var errCota = errors.New("cota esgotada")

func main() {
	ctx, cancel := context.WithCancelCause(context.Background())
	cancel(errCota)
	fmt.Println(ctx.Err())
	fmt.Println(context.Cause(ctx))
}
```

```output
context canceled
cota esgotada
```

```notes
13 = "O motivo viaja com o cancelamento."
14 = "Continua o genérico."
```

## armadilha_cancel.go

{{quiz:c2-trap-1}}

## incidente_pagamento.log

{{quiz:c2-incident-1}}

# Vazamentos de goroutine

- Goroutine bloqueada fica para sempre.
- `runtime.NumGoroutine` as conta.
- `ctx.Done` dá uma saída.

## ideia.md

```md
# Vazamentos de goroutine
- Vazamento de goroutine: uma goroutine que nunca vai terminar, pois nada a acorda.
- O caso comum é um envio sem receptor, depois que quem chamou desistiu.
- Cada uma mantém a pilha e tudo o que referencia, então a memória cresce.
- `runtime.NumGoroutine()` conta as vivas: um número que só sobe é um alerta.
- Onde ela puder esperar, ponha `case <-ctx.Done():` num `select`.
- Um buffer de um também deixa uma única resposta ser enviada sem receptor.
- Veja a documentação do Go, "Go Concurrency Patterns: Pipelines and cancellation".
- No Lambdaria, `crates/server/src/limit.rs` guarda os limites do servidor.
```

```notes
3 = "O receptor foi embora, o remetente fica."
6 = "Todo ponto de espera precisa de saída."
```

## envio_vazado.go

```go
package main

import (
	"fmt"
	"runtime"
)

func perguntar() {
	resposta := make(chan int)
	go func() {
		resposta <- 1
	}()
}

func main() {
	antes := runtime.NumGoroutine()
	perguntar()
	fmt.Println(runtime.NumGoroutine() - antes)
}
```

```output
1
```

```notes
8 = "A função voltou; a goroutine não."
11 = "Ninguém vai receber isto."
```

## envia_ou_sai.go

```go
package main

import (
	"context"
	"fmt"
	"sync"
)

func main() {
	ctx, cancel := context.WithCancel(context.Background())
	resultados := make(chan int)
	var wg sync.WaitGroup
	wg.Go(func() {
		select {
		case resultados <- 1:
			fmt.Println("enviado")
		case <-ctx.Done():
			fmt.Println("desistiu:", ctx.Err())
		}
	})
	cancel()
	wg.Wait()
}
```

```output
desistiu: context canceled
```

```notes
15 = "Ninguém recebe, então isto fica bloqueado."
17 = "A saída."
```

## incidente_goroutines.log

{{quiz:c3-incident-1}}

# Achar vazamentos e AfterFunc

- O Go 1.27 traz um perfil de vazamento.
- Ele lista as goroutines presas.
- `AfterFunc` reage ao cancelamento.

## ideia.md

```md
# Achar vazamentos e AfterFunc
- Desde o Go 1.27, o `runtime/pprof` tem um perfil chamado `goroutineleak`.
- Ele aponta goroutines bloqueadas em canais ou travas que nada mais alcança.
- `Lookup("goroutineleak").WriteTo(w, 1)` roda a detecção e escreve as pilhas.
- Leia `Count()` depois dessa chamada: antes dela, nada foi detectado.
- Ele não vê o vazamento quando algo ainda referencia o canal.
- `context.AfterFunc(ctx, f)` roda `f` numa goroutine própria quando `ctx` termina.
- A função `stop` devolve `true` só se impediu `f` de rodar.
- Veja as "Go 1.27 Release Notes".
```

```notes
5 = "A detecção ocorre quando o perfil é escrito."
8 = "Use para desfazer o registro."
```

## perfil_vazamento.go

```go
package main

import (
	"fmt"
	"io"
	"runtime/pprof"
	"time"
)

func iniciar() {
	ch := make(chan int)
	go func() { ch <- 1 }()
}

func main() {
	iniciar()
	time.Sleep(100 * time.Millisecond)
	p := pprof.Lookup("goroutineleak")
	p.WriteTo(io.Discard, 0)
	fmt.Println(p.Count())
}
```

```output
1
```

```notes
12 = "Bloqueada, sem como ser alcançada."
19 = "Roda a detecção."
20 = "Uma goroutine vazada."
```

## depois_de.go

```go
package main

import (
	"context"
	"fmt"
)

func main() {
	ctx, cancel := context.WithCancel(context.Background())
	pronto := make(chan struct{})
	desfazer := context.AfterFunc(ctx, func() {
		fmt.Println("fechando o portao")
		close(pronto)
	})
	cancel()
	<-pronto
	fmt.Println(desfazer())
}
```

```output
fechando o portao
false
```

```notes
11 = "Nada roda ainda."
17 = "`false`: a função já rodou."
```

## relatorio_vazamento.txt

```text
goroutineleak profile: total 1
1 @ 0x0 0x0 0x0 0x0 0x0
#	0x0	main.iniciar.func1+0x0	perfil_vazamento.go:12
```

# Extra: valores no contexto

- Valores são para dados da requisição.
- Não são parâmetros.
- `WithoutCancel` desprende o trabalho.

## ideia.md

```md
# Extra: valores no contexto
- `context.WithValue(ctx, key, v)` devolve um filho que leva `v`.
- Use para dados que atravessam camadas, como um id de requisição, não para as entradas de uma função.
- `Value` devolve `any`, então se faz asserção de tipo, e uma chave ausente dá `nil`.
- Declare seu próprio tipo de chave, para outros pacotes não colidirem com o seu.
- `context.WithoutCancel(ctx)` mantém os valores, mas nunca é cancelado.
- Use em trabalho que precisa terminar após a requisição, como um registro de auditoria, e dê a ele um limite próprio.
- Veja a documentação de `context`.
```

```notes
3 = "Entradas escondidas deixam o código difícil de seguir."
5 = "O tipo faz parte da chave."
```

## id_requisicao.go

```go
package main

import (
	"context"
	"fmt"
)

type chaveID struct{}

func main() {
	ctx := context.WithValue(context.Background(), chaveID{}, "r-81")
	id, ok := ctx.Value(chaveID{}).(string)
	fmt.Println(id, ok)
	id, ok = ctx.Value("chaveID").(string)
	fmt.Printf("%q %v\n", id, ok)
}
```

```output
r-81 true
"" false
```

```notes
8 = "Um tipo privado: sem colisões."
14 = "Uma string é outra chave."
```

## desprendido.go

```go
package main

import (
	"context"
	"fmt"
)

func main() {
	ctx, cancel := context.WithCancel(context.Background())
	auditoria := context.WithoutCancel(ctx)
	cancel()
	fmt.Println(ctx.Err())
	fmt.Println(auditoria.Err())
}
```

```output
context canceled
<nil>
```

```notes
10 = "Mantém valores, larga o sinal."
13 = "Nunca cancelado."
```
