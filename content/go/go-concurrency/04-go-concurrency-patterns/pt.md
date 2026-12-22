+++
title = "Padrões de concorrência"
npc = "Mestra Otília Moinho"
hello = [
  "Uma goroutine é fácil. Um moinho tem muitas, e cada uma precisa saber o seu trabalho e a sua parada.",
  "Hoje damos forma a elas: grupos, linhas, equipes e portões.",
]
after = "Boa moagem. O trabalho tem limite, os erros são ouvidos, e nenhuma etapa fica com um valor na mão."

[techniques.bound-how-much-runs-at-once]
name = "Limite o que roda ao mesmo tempo"
desc = "Use um grupo fixo, `SetLimit` ou um semáforo. Uma goroutine é barata, mas o que ela usa não é."

[techniques.use-errgroup-for-goroutines-that-fail]
name = "errgroup para goroutines que falham"
desc = "O `errgroup` espera todas, devolve o primeiro erro e, com `WithContext`, avisa as outras para parar."

[techniques.drain-or-cancel-every-pipeline-stage]
name = "Esvazie ou cancele cada etapa"
desc = "Uma etapa que para de ler deixa a anterior presa. Consuma o resto, ou cancele o contexto que todas vigiam."
+++

# Grupos de trabalhadores

- Um número fixo de trabalhadores.
- Tarefas chegam por um canal.
- Feche-o para encerrar o grupo.

## ideia.md

```md
# Grupos de trabalhadores
- Um grupo de trabalhadores são `n` goroutines que percorrem o mesmo canal de tarefas com `range`.
- Cada tarefa vai para exatamente um trabalhador.
- O produtor fecha o canal de tarefas, e os laços terminam.
- Uma segunda goroutine espera os trabalhadores e então fecha os resultados.
- Os resultados chegam em qualquer ordem: ordene-os, ou dê a cada tarefa a sua posição.
- Iniciar uma goroutine por item não tem limite nenhum.
- Veja a documentação do Go, "Go Concurrency Patterns: Pipelines and cancellation".
```

```notes
2 = "Os trabalhadores, não as tarefas, dão o limite."
5 = "Fechar antes de terminarem daria panic."
```

## grupo_trabalho.go

```go
package main

import (
	"fmt"
	"slices"
	"sync"
)

func main() {
	tarefas := make(chan int)
	saida := make(chan int)
	var wg sync.WaitGroup
	for range 3 {
		wg.Go(func() {
			for j := range tarefas {
				saida <- j * j
			}
		})
	}
	go func() {
		for i := 1; i <= 6; i++ {
			tarefas <- i
		}
		close(tarefas)
	}()
	go func() {
		wg.Wait()
		close(saida)
	}()
	var quadrados []int
	for v := range saida {
		quadrados = append(quadrados, v)
	}
	slices.Sort(quadrados)
	fmt.Println(quadrados)
}
```

```output
[1 4 9 16 25 36]
```

```notes
13 = "Três trabalhadores, não importa quantas tarefas."
24 = "Encerra os trabalhadores."
34 = "A ordem de chegada não é fixa."
```

## grupo_posicoes.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	palavras := []string{"sal", "azeite", "pao", "figo"}
	tamanhos := make([]int, len(palavras))
	proximo := make(chan int)
	var wg sync.WaitGroup
	for range 2 {
		wg.Go(func() {
			for i := range proximo {
				tamanhos[i] = len(palavras[i])
			}
		})
	}
	for i := range palavras {
		proximo <- i
	}
	close(proximo)
	wg.Wait()
	fmt.Println(tamanhos)
}
```

```output
[3 6 3 4]
```

```notes
11 = "Envie índices, não valores."
16 = "Cada índice é usado uma vez."
```

## armadilha_sem_limite.go

{{quiz:c1-trap-1}}

# Linhas de etapas

- Etapas ligadas por canais.
- Cada etapa fecha a sua saída.
- Cancelar para a linha toda.

## ideia.md

```md
# Linhas de etapas
- Um pipeline é uma cadeia de etapas: cada uma lê um canal, trabalha e escreve em outro.
- A etapa é dona do canal de saída, então o fecha quando a entrada acaba.
- Várias etapas lendo um canal é fan-out; juntar as saídas é fan-in.
- Se um leitor para cedo, o escritor anterior bloqueia no próximo envio.
- Dê um contexto a cada etapa e coloque cada envio num `select` com `ctx.Done()`.
- Cancelar então libera todas. Esvaziar o canal também funciona quando ele acaba.
- Veja a documentação do Go, "Advanced Go Concurrency Patterns".
```

```notes
3 = "Quem escreve fecha, nunca quem lê."
5 = "Este é o vazamento típico de pipeline."
```

## linha_etapas.go

```go
package main

import "fmt"

func fonte(valores ...int) <-chan int {
	saida := make(chan int)
	go func() {
		defer close(saida)
		for _, n := range valores {
			saida <- n
		}
	}()
	return saida
}

func dobrar(entrada <-chan int) <-chan int {
	saida := make(chan int)
	go func() {
		defer close(saida)
		for n := range entrada {
			saida <- n * 2
		}
	}()
	return saida
}

func main() {
	soma := 0
	for v := range dobrar(fonte(1, 2, 3)) {
		soma += v
	}
	fmt.Println(soma)
}
```

```output
12
```

```notes
8 = "Cada etapa fecha a própria saída."
29 = "Etapas se compõem como funções."
```

## parar_cedo.go

```go
package main

import (
	"context"
	"fmt"
	"sync"
)

func contar(ctx context.Context, wg *sync.WaitGroup) <-chan int {
	saida := make(chan int)
	wg.Go(func() {
		defer close(saida)
		for i := 1; ; i++ {
			select {
			case saida <- i:
			case <-ctx.Done():
				return
			}
		}
	})
	return saida
}

func main() {
	ctx, cancel := context.WithCancel(context.Background())
	var wg sync.WaitGroup
	valores := contar(ctx, &wg)
	for range 3 {
		fmt.Println(<-valores)
	}
	cancel()
	wg.Wait()
	fmt.Println("etapa encerrada")
}
```

```output
1
2
3
etapa encerrada
```

```notes
16 = "A saída para um envio abandonado."
31 = "Avisa o produtor para parar."
```

## incidente_importacao.log

{{quiz:c2-incident-1}}

# errgroup

- Rode goroutines que podem falhar.
- `Wait` devolve o primeiro erro.
- `SetLimit` limita o trabalho.

## ideia.md

```md
# errgroup
- `golang.org/x/sync/errgroup` é um `WaitGroup` para funções que devolvem `error`.
- `g.Go(f)` inicia `f`, e `g.Wait()` devolve o primeiro erro não nulo.
- `g, ctx := errgroup.WithContext(parent)` cancela `ctx` quando uma função falha.
- As outras precisam observar o `ctx`, ou rodam até o fim de qualquer jeito.
- `g.SetLimit(n)` deixa rodar no máximo `n` funções; `g.Go` espera uma vaga.
- Um `errgroup.Group` no valor zero serve quando não se precisa de contexto.
- Veja a documentação de `golang.org/x/sync/errgroup`.
```

```notes
3 = "Os erros seguintes não são relatados."
6 = "O limite é sobre goroutines vivas."
```

## primeiro_erro.go

```go
package main

import (
	"context"
	"errors"
	"fmt"

	"golang.org/x/sync/errgroup"
)

func main() {
	g, ctx := errgroup.WithContext(context.Background())
	parou := false
	g.Go(func() error {
		return errors.New("espelho fora do ar")
	})
	g.Go(func() error {
		<-ctx.Done()
		parou = true
		return ctx.Err()
	})
	fmt.Println(g.Wait())
	fmt.Println(parou)
}
```

```output
espelho fora do ar
true
```

```notes
12 = "Uma falha cancela `ctx`."
18 = "Esta para por causa da outra."
22 = "O primeiro erro, não o cancelamento."
```

## definir_limite.go

```go
package main

import (
	"fmt"
	"sync/atomic"
	"time"

	"golang.org/x/sync/errgroup"
)

func main() {
	var g errgroup.Group
	g.SetLimit(2)
	var agora, pico atomic.Int64
	for range 6 {
		g.Go(func() error {
			n := agora.Add(1)
			for antigo := pico.Load(); n > antigo; antigo = pico.Load() {
				pico.CompareAndSwap(antigo, n)
			}
			time.Sleep(50 * time.Millisecond)
			agora.Add(-1)
			return nil
		})
	}
	fmt.Println(g.Wait(), pico.Load())
}
```

```output
<nil> 2
```

```notes
13 = "Nunca mais de duas ao mesmo tempo."
26 = "O maior número visto rodando."
```

## incidente_relatorio.log

{{quiz:c3-incident-1}}

# Semáforos e contrapressão

- Um semáforo conta vagas livres.
- Um canal com buffer serve.
- Cheio quer dizer que o produtor espera.

## ideia.md

```md
# Semáforos e contrapressão
- Um semáforo deixa até `n` goroutines passarem ao mesmo tempo.
- Com um canal: `vagas := make(chan struct{}, n)`, envie para ocupar uma vaga e receba para devolver.
- `golang.org/x/sync/semaphore` traz pesos: uma tarefa pesada pode ocupar mais de uma unidade.
- `Acquire(ctx, n)` espera e pode ser cancelado; `TryAcquire` volta na hora.
- Contrapressão: com a fila limitada e cheia, quem envia desacelera em vez de acumular.
- Defina o limite pelo que ele protege, como as conexões do banco.
- Veja a documentação de `golang.org/x/sync/semaphore`.
```

```notes
3 = "O tamanho do buffer é o limite."
6 = "Esperar é melhor do que ficar sem memória."
```

## portao_canal.go

```go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
	"time"
)

func main() {
	vagas := make(chan struct{}, 3)
	var agora, pico atomic.Int64
	var wg sync.WaitGroup
	for range 8 {
		vagas <- struct{}{}
		wg.Go(func() {
			defer func() { <-vagas }()
			n := agora.Add(1)
			for antigo := pico.Load(); n > antigo; antigo = pico.Load() {
				pico.CompareAndSwap(antigo, n)
			}
			time.Sleep(50 * time.Millisecond)
			agora.Add(-1)
		})
	}
	wg.Wait()
	fmt.Println(pico.Load())
}
```

```output
3
```

```notes
15 = "Ocupa uma vaga; espera se todas estiverem cheias."
17 = "Devolve em todo caminho."
```

## ponderado.go

```go
package main

import (
	"context"
	"fmt"

	"golang.org/x/sync/semaphore"
)

func main() {
	memoria := semaphore.NewWeighted(10)
	ctx := context.Background()
	if err := memoria.Acquire(ctx, 7); err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(memoria.TryAcquire(4))
	fmt.Println(memoria.TryAcquire(3))
	memoria.Release(7)
	fmt.Println(memoria.TryAcquire(4))
}
```

```output
false
true
true
```

```notes
13 = "Bloqueia até haver espaço."
17 = "Só restam 3 unidades."
```

## incidente_lote.log

{{quiz:c4-incident-1}}

# Extra: desligamento ordenado

- Pare de aceitar e então termine.
- Feche as tarefas e espere o grupo.
- Dê um prazo ao desligamento.

## ideia.md

```md
# Extra: desligamento ordenado
- O desligamento ordenado para o trabalho novo primeiro e deixa o que roda terminar.
- Num grupo: o produtor para e fecha o canal de tarefas, e os trabalhadores o esvaziam.
- Então `wg.Wait()` retorna quando a última tarefa acaba.
- Não espere para sempre: coloque um prazo na espera com um contexto.
- A ideia do `singleflight` (também em `x/sync`) é dividir uma chamada entre quem pede a mesma chave ao mesmo tempo.
- Veja a documentação do Go, "Advanced Go Concurrency Patterns".
- Compare as tarefas do Tokio e o `JoinSet`, no Rust.
```

```notes
3 = "Fechar a entrada é o sinal de parada."
5 = "Uma tarefa travada não pode impedir a saída."
```

## desligar.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	tarefas := make(chan int, 10)
	var wg sync.WaitGroup
	var mu sync.Mutex
	concluidas := 0
	wg.Go(func() {
		for range tarefas {
			mu.Lock()
			concluidas++
			mu.Unlock()
		}
	})
	for i := range 4 {
		tarefas <- i
	}
	close(tarefas)
	wg.Wait()
	fmt.Println("concluidas", concluidas)
}
```

```output
concluidas 4
```

```notes
23 = "Depois disto, nada de trabalho novo."
24 = "Tudo o que estava na fila ainda roda."
```

## esperar_com_prazo.go

```go
package main

import (
	"context"
	"fmt"
	"sync"
	"time"
)

func main() {
	var wg sync.WaitGroup
	wg.Go(func() { time.Sleep(2 * time.Second) })
	pronto := make(chan struct{})
	go func() {
		wg.Wait()
		close(pronto)
	}()
	ctx, cancel := context.WithTimeout(context.Background(), 50*time.Millisecond)
	defer cancel()
	select {
	case <-pronto:
		fmt.Println("saida limpa")
	case <-ctx.Done():
		fmt.Println("desisti:", ctx.Err())
	}
}
```

```output
desisti: context deadline exceeded
```

```notes
15 = "Transforma a espera num canal."
23 = "O prazo para desligar."
```
