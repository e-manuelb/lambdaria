+++
title = "Goroutines e sync"
npc = "Mestra Ione Tecelã"
hello = [
  "Começar trabalhos ao mesmo tempo é uma palavra em Go. Saber quando terminaram é o ofício de verdade.",
  "Tudo o que duas mãos tocam precisa ter dono.",
]
after = "Muito bem. Agora toda goroutine tem quem a espere, e todo valor compartilhado tem um guarda."

[techniques.wait-for-every-goroutine-you-start]
name = "Espere toda goroutine que iniciar"
desc = "Uma goroutine que ninguém espera pode nunca terminar. Conte-a com um `WaitGroup`, ou receba o resultado, antes de sair."

[techniques.run-tests-with-race-detector]
name = "Rode os testes com o detector de corrida"
desc = "Rode `go test -race` no CI. Ele aponta acesso sem sincronia enquanto o código roda, mesmo quando o resultado parece certo."

[techniques.guard-shared-data-with-a-mutex]
name = "O mutex protege o dado, não o código"
desc = "Defina qual dado a trava protege e pegue-a em todo caminho que lê ou escreve esse dado."
+++

# Começar e esperar

- `go f()` inicia uma goroutine.
- `main` não espera por ela.
- `sync.WaitGroup` faz a espera.

## ideia.md

```md
# Começar e esperar
- `go f()` roda `f` numa nova goroutine e volta na hora.
- Quando `main` retorna, o programa termina, e as goroutines ainda rodando são descartadas.
- `sync.WaitGroup` conta o trabalho: `Add` antes do `go`, `Done` ao terminar, `Wait` para bloquear até zerar.
- Desde o Go 1.25, `wg.Go(f)` faz o `Add` e o `Done` por você.
- A ordem em que as goroutines rodam não é fixa.
- Dê a cada goroutine a sua posição num slice e imprima depois do `Wait`.
- Veja a documentação de `sync` e as "Go 1.25 Release Notes".
```

```notes
3 = "Sair de `main` encerra tudo."
5 = "Uma chamada em vez de três."
7 = "Duas goroutines nunca escrevem na mesma posição."
```

## sem_espera.go

```go
package main

import (
	"fmt"
	"time"
)

func main() {
	go func() {
		time.Sleep(time.Second)
		fmt.Println("relatorio enviado")
	}()
	fmt.Println("main terminou")
}
```

```output
main terminou
```

```notes
9 = "Iniciada e esquecida."
13 = "O programa acaba aqui."
```

## grupo_espera.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	palavras := []string{"ipe", "cedro", "jatoba"}
	tamanhos := make([]int, len(palavras))
	var wg sync.WaitGroup
	for i, w := range palavras {
		wg.Go(func() {
			tamanhos[i] = len(w)
		})
	}
	wg.Wait()
	fmt.Println(tamanhos)
}
```

```output
[3 5 6]
```

```notes
13 = "Go 1.25: inicia e conta."
14 = "Cada uma tem a sua posição."
17 = "Nada é lido antes disto."
```

## armadilha_add.go

{{quiz:c1-trap-1}}

# Corridas de dados

- Duas goroutines, uma variável.
- Pelo menos uma escreve.
- O detector de corrida acha.

## ideia.md

```md
# Corridas de dados
- Corrida de dados: duas goroutines mexem na mesma memória sem sincronia, e uma escreve.
- `n++` são três passos: ler, somar, escrever. Duas goroutines podem ler o mesmo valor antigo.
- Aí uma atualização se perde. Não acontece toda vez, então uma lição não consegue imprimir isso.
- Um programa com corrida pode fazer coisa pior do que perder uma contagem.
- `go test -race` e `go run -race` vigiam os acessos à memória enquanto o código roda.
- O detector só vê o código que de fato rodou, então os testes precisam passar por ele.
- Um map escrito por duas goroutines pode derrubar o processo com um erro fatal.
- Veja a documentação do Go, "Data Race Detector".
```

```notes
3 = "Ler, somar, escrever: três passos."
6 = "Rode no CI, não só na sua máquina."
7 = "Sem execução, sem relatório."
```

## conta_corrida.go

```go
package main

import (
	"fmt"
	"sync"
	"time"
)

func main() {
	var wg sync.WaitGroup
	acessos := 0
	wg.Go(func() {
		acessos++
	})
	wg.Go(func() {
		time.Sleep(100 * time.Millisecond)
		acessos++
	})
	wg.Wait()
	fmt.Println("fim", acessos > 0)
}
```

```output
fim true
==================
WARNING: DATA RACE
Read at 0x0 by goroutine N:
  main.main.func2()
      conta_corrida.go:17 +0x0

Previous write at 0x0 by goroutine N:
  main.main.func1()
      conta_corrida.go:13 +0x0

Goroutine 8 (running) created at:
  sync.(*WaitGroup).Go()
      $GOROOT/src/sync/waitgroup.go:238 +0x0

Goroutine 7 (finished) created at:
  sync.(*WaitGroup).Go()
      $GOROOT/src/sync/waitgroup.go:238 +0x0
==================
Found 1 data race(s)
exit status 66
```

```notes
16 = "Uma pausa não é sincronia."
19 = "Esperar não tira a corrida entre elas."
```

## posicoes_proprias.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	var wg sync.WaitGroup
	contagens := make([]int, 2)
	for i := range 2 {
		wg.Go(func() {
			for range 1000 {
				contagens[i]++
			}
		})
	}
	wg.Wait()
	fmt.Println(contagens[0] + contagens[1])
}
```

```output
2000
```

```notes
14 = "Posição própria, sem compartilhar."
19 = "Somado só depois do `Wait`."
```

## incidente_visitas.log

{{quiz:c2-incident-1}}

# Mutex e atômicos

- `sync.Mutex` deixa uma goroutine entrar.
- `sync.RWMutex` deixa vários leitores.
- Tipos atômicos servem para um valor só.

## ideia.md

```md
# Mutex e atômicos
- Um `sync.Mutex` tem `Lock` e `Unlock`, além de `TryLock`, que não espera. Enquanto um o segura, os outros esperam.
- Escreva `defer mu.Unlock()` logo após o `Lock`, para todo retorno soltá-lo.
- Um mutex protege dados: deixe os dois lado a lado numa struct.
- Leituras também precisam da trava.
- Os mutexes do Go não são reentrantes: travar duas vezes na mesma goroutine bloqueia para sempre.
- `sync.RWMutex` permite vários com `RLock`, ou um escritor.
- `atomic.Int64` oferece `Add` e `Load` seguros para um número, sem trava.
- Veja a documentação de `sync` e `sync/atomic`.
```

```notes
4 = "A trava e os dados andam juntos."
6 = "Um método que trava não pode chamar outro que trava."
```

## placar_seguro.go

```go
package main

import (
	"fmt"
	"sync"
)

type Placar struct {
	mu        sync.Mutex
	contagens map[string]int
}

func (t *Placar) Somar(k string) {
	t.mu.Lock()
	defer t.mu.Unlock()
	t.contagens[k]++
}

func main() {
	t := &Placar{contagens: map[string]int{}}
	var wg sync.WaitGroup
	for range 100 {
		wg.Go(func() { t.Somar("voto") })
	}
	wg.Wait()
	fmt.Println(t.contagens["voto"])
}
```

```output
100
```

```notes
9 = "Ela guarda o map logo abaixo."
13 = "Receptor ponteiro: o mutex nunca é copiado."
15 = "Solta em todo caminho."
```

## acessos_atomicos.go

```go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
)

func main() {
	var acessos atomic.Int64
	var wg sync.WaitGroup
	for range 500 {
		wg.Go(func() { acessos.Add(1) })
	}
	wg.Wait()
	fmt.Println(acessos.Load())
}
```

```output
500
```

```notes
10 = "Um tipo cujo valor zero já serve."
16 = "Leia pelo mesmo tipo."
```

## incidente_trava.log

{{quiz:c3-incident-1}}

# Rodar uma vez só

- `sync.Once` roda uma função uma vez.
- `sync.OnceValue` guarda o resultado.
- Mutex e map costumam ser mais claros.

## ideia.md

```md
# Rodar uma vez só
- `once.Do(f)` roda `f` na primeira chamada. As seguintes esperam por ela e não fazem nada.
- Isso dá preparação tardia segura sem sua própria flag e trava.
- `sync.OnceValue(f)` devolve uma função que calcula uma vez e depois repete o valor.
- `sync.Map` serve a chaves escritas uma vez e lidas muito, ou goroutines em chaves separadas.
- Os valores são `any`, então você perde os tipos de um map comum.
- Para a maior parte do código, um map comum ao lado de um mutex é mais fácil de ler.
- Veja a documentação de `sync`.
```

```notes
2 = "Quem chega primeiro faz o trabalho."
7 = "Comece pelo simples."
```

## carregar_uma_vez.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	taxas := sync.OnceValue(func() int {
		fmt.Println("carregando taxas")
		return 7
	})
	var wg sync.WaitGroup
	for range 3 {
		wg.Go(func() { taxas() })
	}
	wg.Wait()
	fmt.Println(taxas())
}
```

```output
carregando taxas
7
```

```notes
9 = "Nada roda ainda."
10 = "Impresso uma única vez."
18 = "O valor guardado."
```

## mapa_vistos.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	var vistos sync.Map
	_, existia := vistos.LoadOrStore("ana", 1)
	fmt.Println(existia)
	_, existia = vistos.LoadOrStore("ana", 2)
	fmt.Println(existia)
	v, ok := vistos.Load("ana")
	fmt.Println(v, ok)
}
```

```output
false
true
1 true
```

```notes
10 = "Gravado agora: `false`."
12 = "Já existia: o valor antigo fica."
```

## incidente_preparo.log

{{quiz:c4-incident-1}}

# Extra: o modelo de memória

- Uma escrita não é visível por sorte.
- A sincronia ordena os eventos.
- Passar o dado pode substituir compartilhá-lo.

## ideia.md

```md
# Extra: o modelo de memória
- O modelo de memória do Go diz quando uma goroutine com certeza enxerga as escritas de outra.
- A ideia central é "acontece antes": um evento de sincronia ordena o que veio antes e depois dele.
- Um envio num canal acontece antes de o recebimento correspondente terminar.
- `Unlock` acontece antes de o próximo `Lock` retornar, e `Done` antes de `Wait` retornar.
- Uma flag numa variável comum não promete nada: esperar nela em laço pode nunca acabar.
- O Go também sugere passar dados por canais em vez de compartilhar variáveis.
- Veja a documentação do Go, "The Go Memory Model" e "Share Memory By Communicating".
- No Lambdaria, uma tarefa é dona de cada sala: `crates/server/src/room.rs`. Compare com `rust-threads-send-sync`.
```

```notes
6 = "Sem sincronia, sem promessa."
7 = "Entregue o valor e a posse."
```

## publica_e_le.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	var wg sync.WaitGroup
	var preco int
	wg.Go(func() {
		preco = 42
	})
	wg.Wait()
	fmt.Println(preco)
}
```

```output
42
```

```notes
12 = "Escrito pela goroutine."
14 = "A escrita é visível daqui em diante."
```

## entrega.go

```go
package main

import "fmt"

func main() {
	resultados := make(chan []string)
	go func() {
		lista := []string{"prego", "corda"}
		resultados <- lista
	}()
	fmt.Println(<-resultados)
}
```

```output
[prego corda]
```

```notes
9 = "A goroutine para de usá-la aqui."
11 = "Quem recebe passa a ser o dono."
```
