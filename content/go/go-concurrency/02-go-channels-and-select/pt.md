+++
title = "Canais e select"
npc = "Mestre Bastião Barqueiro"
hello = [
  "Um canal é uma balsa entre goroutines: um lado carrega, o outro descarrega.",
  "Aprenda quem espera em cada margem e nenhum barco vai encalhar.",
]
after = "Boa travessia. Enviar, receber, fechar e selecionar: você sabe qual lado espera, e por quanto tempo."

[techniques.only-the-sender-closes-a-channel]
name = "Só quem envia fecha o canal"
desc = "Fechar quer dizer \"não há mais valores\", e só quem envia sabe disso. Com vários remetentes, um dono fecha depois que todos terminam."

[techniques.know-who-drains-a-buffer]
name = "Buffer não é fila que se esquece"
desc = "O buffer só adia o bloqueio. Garanta que alguém continue recebendo, ou decida o que fazer quando ele encher."

[techniques.block-in-select-without-a-busy-default]
name = "Bloqueie no select em vez de girar"
desc = "Um caso `default` faz o `select` voltar na hora. Num laço, tire-o para a goroutine dormir até algo acontecer."
+++

# Canais sem buffer

- `make(chan int)` cria um canal.
- `ch <- v` envia, `<-ch` recebe.
- Cada lado espera o outro.

## ideia.md

```md
# Canais sem buffer
- Um canal leva valores de um tipo de uma goroutine a outra.
- `ch := make(chan string)` cria um canal sem buffer: ele não guarda nada.
- Um envio `ch <- v` bloqueia até outra goroutine estar pronta para receber.
- Um recebimento `<-ch` bloqueia até outra goroutine enviar.
- Assim a entrega também sincroniza: as duas goroutines se encontram naquele ponto.
- Um envio e um recebimento na mesma goroutine, um depois do outro, nunca se encontram.
- Veja a especificação do Go, "Channel types" e "Send statements".
```

```notes
4 = "Sem receptor, sem avanço."
6 = "Um encontro, não uma caixa de correio."
```

## entrega.go

```go
package main

import "fmt"

func main() {
	pacotes := make(chan string)
	go func() {
		pacotes <- "mapa"
	}()
	recebido := <-pacotes
	fmt.Println("recebi", recebido)
}
```

```output
recebi mapa
```

```notes
8 = "Espera até `main` receber."
10 = "Espera até o valor chegar."
```

## sinal_fim.go

```go
package main

import "fmt"

func main() {
	pronto := make(chan struct{})
	var soma int
	go func() {
		for i := range 4 {
			soma += i
		}
		close(pronto)
	}()
	<-pronto
	fmt.Println(soma)
}
```

```output
6
```

```notes
6 = "Um canal que não leva dado, só um sinal."
14 = "A escrita em `total` é visível daqui."
```

# Buffer, close e range

- O buffer deixa o envio adiantar.
- `close` diz que não vêm mais valores.
- `range` lê até o canal fechar.

## ideia.md

```md
# Buffer, close e range
- `make(chan int, 3)` guarda até três valores: o envio só bloqueia quando está cheio.
- `close(ch)` é a promessa de que nada mais será enviado.
- `for v := range ch` recebe até o canal estar fechado e vazio.
- `v, ok := <-ch` dá `ok == false` quando o canal está fechado e esvaziado.
- Um recebimento num canal fechado nunca bloqueia: dá o valor zero.
- `chan<- T` só permite envio, `<-chan T` só recebimento, e o compilador cobra.
- Fechar é tarefa de quem envia: um canal só de recepção não pode ser fechado.
- Veja a documentação da função embutida `close`.
```

```notes
3 = "É um sinal, não uma limpeza: canal sem uso não precisa de close."
7 = "A direção mostra quem pode fazer o quê."
```

## esvaziar.go

```go
package main

import "fmt"

func produzir(saida chan<- int) {
	defer close(saida)
	for i := range 4 {
		saida <- i * i
	}
}

func main() {
	ch := make(chan int, 2)
	go produzir(ch)
	for v := range ch {
		fmt.Println(v)
	}
}
```

```output
0
1
4
9
```

```notes
5 = "Esta função só consegue enviar."
6 = "Fechado por quem envia, uma vez."
15 = "Termina quando o canal fecha."
```

## recebe_fechado.go

```go
package main

import "fmt"

func main() {
	ch := make(chan string, 2)
	ch <- "trigo"
	close(ch)
	for range 3 {
		v, ok := <-ch
		fmt.Printf("%q %v\n", v, ok)
	}
}
```

```output
"trigo" true
"" false
"" false
```

```notes
8 = "O valor no buffer continua lá."
10 = "`false` só depois de o buffer esvaziar."
```

## incidente_logs.log

{{quiz:c2-incident-1}}

# select

- `select` espera em vários canais.
- `default` significa não esperar.
- Um canal nil nunca está pronto.

## ideia.md

```md
# select
- `select` bloqueia até um de seus casos poder seguir e roda esse.
- Se vários estão prontos, ele escolhe um ao acaso.
- Um caso `default` roda quando nada está pronto, então o `select` nunca espera.
- `default` dentro de um laço pode ocupar um núcleo do processador sem fazer nada.
- Enviar e receber num canal nil bloqueiam para sempre, então atribuir nil desliga um caso.
- `time.After(d)` devolve um canal que entrega uma vez depois de `d`; `time.NewTicker` repete.
- Desde o Go 1.23 os canais de timer não têm buffer, e o Go 1.27 não tem outro modo.
- Veja a especificação do Go, "Select statements".
```

```notes
4 = "Use para tentar sem esperar."
6 = "Um interruptor que o código aciona."
```

## tentar_receber.go

```go
package main

import (
	"fmt"
	"time"
)

func main() {
	ch := make(chan string)
	select {
	case v := <-ch:
		fmt.Println(v)
	default:
		fmt.Println("nada pronto")
	}
	select {
	case v := <-ch:
		fmt.Println(v)
	case <-time.After(50 * time.Millisecond):
		fmt.Println("desisti de esperar")
	}
}
```

```output
nada pronto
desisti de esperar
```

```notes
13 = "Ninguém envia, então isto roda na hora."
19 = "Um caso que fica pronto depois."
```

## duas_fontes.go

```go
package main

import "fmt"

func emitir(n int) <-chan int {
	ch := make(chan int)
	go func() {
		defer close(ch)
		for i := range n {
			ch <- i + 1
		}
	}()
	return ch
}

func main() {
	a, b := emitir(3), emitir(4)
	soma := 0
	for a != nil || b != nil {
		select {
		case v, ok := <-a:
			if !ok {
				a = nil
				continue
			}
			soma += v
		case v, ok := <-b:
			if !ok {
				b = nil
				continue
			}
			soma += v
		}
	}
	fmt.Println(soma)
}
```

```output
16
```

```notes
23 = "Uma fonte fechada venceria sempre, então desligue-a."
35 = "Uma soma, pois a ordem de chegada varia."
```

## incidente_cpu.log

{{quiz:c3-incident-1}}

# Deadlocks e canais fechados

- Todas dormindo: o runtime para.
- Enviar em canal fechado entra em panic.
- Fechar duas vezes também.

## ideia.md

```md
# Deadlocks e canais fechados
- Se toda goroutine está bloqueada em canal ou trava, o runtime encerra com `fatal error: all goroutines are asleep - deadlock!`.
- Ele não pega um deadlock parcial: outras goroutines ainda rodando o escondem.
- Enviar num canal fechado entra em panic, e fechar um canal fechado ou nil também.
- Por isso, só o lado que envia deve fechar, e só uma vez.
- Com vários remetentes, espere todos e depois feche num só lugar.
- Veja a documentação de `close` e a especificação do Go, "Send statements".
```

```notes
3 = "Um servidor com um timer ativo nunca avisa."
5 = "Quem recebe não sabe se vem mais."
```

## travado.go

```go
package main

func main() {
	ch := make(chan int)
	ch <- 1
}
```

```output
fatal error: all goroutines are asleep - deadlock!

goroutine N [chan send]:
main.main()
	travado.go:5 +0x0
exit status 2
```

```notes
5 = "Não há outra goroutine para receber."
```

## envio_fechado.go

```go
package main

import "fmt"

func main() {
	ch := make(chan int, 1)
	close(ch)
	fmt.Println("fechado")
	ch <- 1
}
```

```output
fechado
panic: send on closed channel

goroutine N [running]:
main.main()
	envio_fechado.go:9 +0x0
exit status 2
```

```notes
7 = "Depois disto, nenhum envio é permitido."
9 = "Entra em panic mesmo com espaço no buffer."
```

## armadilha_fechar.go

{{quiz:c4-trap-1}}

## incidente_desligamento.log

{{quiz:c4-incident-1}}

# Extra: canal ou mutex?

- Canais movem dados e sinais.
- Mutex guarda estado.
- Escolha o mais simples.

## ideia.md

```md
# Extra: canal ou mutex?
- Use canal para entregar um valor a outra goroutine, ou para avisar que algo aconteceu.
- Use mutex quando as goroutines só leem e atualizam o mesmo estado.
- Um canal usado como trava esconde a intenção e é fácil de errar.
- Concorrência é sobre estrutura; paralelismo é sobre rodar no mesmo instante.
- Uma goroutine pode ser dona de um valor e atender pedidos por um canal.
- Veja a documentação do Go, "Effective Go" e "Concurrency is not parallelism".
- No Lambdaria, `crates/server/src/ws.rs` usa canais do Tokio e `tokio::select!`. Compare com `rust-channels`.
```

```notes
3 = "Estado simples, trava simples."
6 = "Sem trava, pois só o dono mexe no valor."
```

## goroutine_dona.go

```go
package main

import "fmt"

type pedido struct {
	soma     int
	resposta chan int
}

func main() {
	pedidos := make(chan pedido)
	go func() {
		estoque := 0
		for a := range pedidos {
			estoque += a.soma
			a.resposta <- estoque
		}
	}()
	r := make(chan int)
	pedidos <- pedido{soma: 5, resposta: r}
	fmt.Println(<-r)
	pedidos <- pedido{soma: -2, resposta: r}
	fmt.Println(<-r)
	close(pedidos)
}
```

```output
5
3
```

```notes
13 = "Só esta goroutine mexe nele."
16 = "A resposta volta pelo pedido."
```

## catraca.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	var mu sync.Mutex
	var wg sync.WaitGroup
	visitantes := 0
	for range 50 {
		wg.Go(func() {
			mu.Lock()
			defer mu.Unlock()
			visitantes++
		})
	}
	wg.Wait()
	fmt.Println(visitantes)
}
```

```output
50
```

```notes
14 = "Poucas linhas, uma trava: aqui é mais claro que um canal."
```
