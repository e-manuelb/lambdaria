+++
title = "O scheduler e as pilhas"
npc = "Mestra Iracema Fuso"
hello = [
  "Cem mil tarefas e uma dúzia de teares: quem decide qual fio corre agora?",
  "Antes de culpar o tear, leia o que cada fio está esperando.",
]
after = "Os fios estão no lugar. Você deixa o runtime escolher o número de teares, limita a recursão e lê um despejo pelo estado."

[techniques.read-the-goroutine-dump-by-state]
name = "Ler o despejo pelo estado"
desc = "Num despejo de goroutines, leia primeiro o estado entre colchetes e depois o quadro do topo de cada uma."

[techniques.leave-gomaxprocs-to-the-runtime]
name = "Deixar o GOMAXPROCS com o runtime"
desc = "Não fixe `GOMAXPROCS` à mão: desde o Go 1.25 o padrão acompanha o limite de CPU do contêiner."

[techniques.bound-recursion-depth]
name = "Limitar a profundidade da recursão"
desc = "A pilha cresce, mas tem teto: imponha um limite de profundidade ou detecte ciclos."
+++

# G, M e P

- G é a goroutine.
- M é a thread do sistema.
- P é a vaga para rodar Go.

## ideia.md

```md
# G, M e P
- Uma goroutine (G) roda sobre uma thread do sistema (M), e a thread precisa de um P para executar código Go.
- `GOMAXPROCS` é o número de Ps: quantas goroutines rodam Go ao mesmo tempo. Goroutines podem ser muitas, muito além disso.
- Desde o Go 1.25, o padrão respeita o limite de CPU do cgroup (o contêiner) e se atualiza se ele mudar.
- Definir a variável de ambiente ou chamar `runtime.GOMAXPROCS(n)` com `n` maior que zero desliga isso. `runtime.GOMAXPROCS(0)` só consulta; `runtime.SetDefaultGOMAXPROCS` volta ao padrão.
- `runtime.NumGoroutine` conta as goroutines que existem agora. Veja nos docs do Go, "Container-aware GOMAXPROCS".
- Compare com `crates/server/src/main.rs` do Lambdaria: `#[tokio::main]` cria threads de trabalho.
```

```panel
kind = "table"
title = "Quem é quem"
header = [
  "Letra",
  "O que é",
]
rows = [
  ["G", "a goroutine: código e pilha"],
  ["M", "uma thread do sistema operacional"],
  ["P", "a vaga com a fila de goroutines prontas"],
]
```

## repartir.go

```go
package main

import (
	"fmt"
	"runtime"
	"sync"
)

func main() {
	fmt.Println(runtime.NumGoroutine())
	liberar := make(chan struct{})
	var wg sync.WaitGroup
	for range 1000 {
		wg.Go(func() { <-liberar })
	}
	fmt.Println(runtime.NumGoroutine())
	close(liberar)
	wg.Wait()
}
```

```output
1
1001
```

```notes
10 = "Só a goroutine principal."
```

## incidente_estrangulado.log

{{quiz:c1-incident-1}}

## armadilha_procs.go

{{quiz:c1-trap-1}}

# Pilhas que crescem

- A pilha começa pequena.
- Cresce quando precisa.
- Tem um teto.

## ideia.md

```md
# Pilhas que crescem
- Cada goroutine nasce com uma pilha pequena, de poucos KB.
- Quando uma chamada não cabe, o runtime copia a pilha para um bloco maior. Por isso uma recursão funda funciona.
- O teto é de 1 GB em sistemas de 64 bits e pode ser mudado com `debug.SetMaxStack`.
- Passar do teto é um erro fatal, `stack overflow`: ele derruba o processo inteiro e `recover` não o pega.
```

```panel
kind = "table"
title = "Recursão"
header = [
  "Caso",
  "Resultado",
]
rows = [
  ["funda, mas finita", "a pilha cresce"],
  ["sem caso base ou com ciclo", "erro fatal"],
]
```

## fundo.go

```go
package main

import "fmt"

func somar(n int) int {
	if n == 0 {
		return 0
	}
	return n + somar(n-1)
}

func main() {
	fmt.Println(somar(1_000_000))
}
```

```output
500000500000
```

```notes
13 = "Um milhão de quadros, sem problema."
```

## limite_pilha.go

```go
package main

import (
	"fmt"
	"os"
	"os/exec"
	"runtime/debug"
	"strings"
)

func mergulhar(n int) int {
	return mergulhar(n+1) + 1
}

func main() {
	if os.Getenv("FILHO") == "1" {
		debug.SetMaxStack(64 << 10)
		fmt.Println(mergulhar(0))
		return
	}
	cmd := exec.Command(os.Args[0])
	cmd.Env = append(os.Environ(), "FILHO=1")
	saida, err := cmd.CombinedOutput()
	for linha := range strings.SplitSeq(string(saida), "\n") {
		if strings.Contains(linha, "stack exceeds") || linha == "fatal error: stack overflow" {
			fmt.Println("filho:", linha)
		}
	}
	fmt.Println("pai:", err)
}
```

```output
filho: runtime: goroutine stack exceeds 65536-byte limit
filho: fatal error: stack overflow
pai: exit status 2
```

```notes
17 = "Um teto de 64 KB, só para ver o erro cedo."
21 = "O erro fatal derruba o processo, então ele roda num filho."
```

## incidente_pilha.log

{{quiz:c2-incident-1}}

# Lendo um despejo

- Estado entre colchetes.
- Quadro do topo é onde está.
- `created by` diz quem criou.

## ideia.md

```md
# Lendo um despejo
- Quando o programa quebra, o runtime imprime as goroutines. Num pânico, sem `GOTRACEBACK=all` só aparece a goroutine que quebrou.
- Cada bloco começa com o número, o estado e, no Go 1.27, os rótulos postos com `pprof.Do`.
- O estado diz o que ela espera: `chan receive`, `chan send`, `sync.Mutex.Lock`, `sync.WaitGroup.Wait`.
- Se nada pode mais andar, o runtime para com um deadlock.
```

```panel
kind = "table"
title = "Estados comuns"
header = [
  "Estado",
  "Esperando",
]
rows = [
  ["chan receive", "um valor no canal"],
  ["chan send", "alguém receber"],
  ["sync.Mutex.Lock", "a trava ser solta"],
  ["select", "um dos casos"],
]
```

## travado.go

```go
package main

import (
	"context"
	"runtime/pprof"
	"sync"
)

func main() {
	var trava sync.Mutex
	trava.Lock()
	pedidos := make(chan int)
	var wg sync.WaitGroup
	rotulos := pprof.Labels("tarefa", "importar")
	pprof.Do(context.Background(), rotulos, func(context.Context) {
		wg.Go(func() { trava.Lock() })
		wg.Go(func() { <-pedidos })
	})
	wg.Wait()
}
```

```output
fatal error: all goroutines are asleep - deadlock!

goroutine N [sync.WaitGroup.Wait]:
sync.runtime_SemacquireWaitGroup(...)
	$GOROOT/src/runtime/sema.go:114 +0x0
sync.(*WaitGroup).Wait(...)
	$GOROOT/src/sync/waitgroup.go:206 +0x0
main.main()
	travado.go:19 +0x0

goroutine N [sync.Mutex.Lock] {tarefa: importar}:
internal/sync.runtime_SemacquireMutex(...)
	$GOROOT/src/runtime/sema.go:95 +0x0
internal/sync.(*Mutex).lockSlow(...)
	$GOROOT/src/internal/sync/mutex.go:149 +0x0
internal/sync.(*Mutex).Lock(...)
	$GOROOT/src/internal/sync/mutex.go:70
sync.(*Mutex).Lock(...)
	$GOROOT/src/sync/mutex.go:46
main.main.func1.1()
	travado.go:16 +0x0
sync.(*WaitGroup).Go.func1()
	$GOROOT/src/sync/waitgroup.go:258 +0x0
created by sync.(*WaitGroup).Go in goroutine N
	$GOROOT/src/sync/waitgroup.go:238 +0x0

goroutine N [chan receive] {tarefa: importar}:
main.main.func1.2()
	travado.go:17 +0x0
sync.(*WaitGroup).Go.func1()
	$GOROOT/src/sync/waitgroup.go:258 +0x0
created by sync.(*WaitGroup).Go in goroutine N
	$GOROOT/src/sync/waitgroup.go:238 +0x0
exit status 2
```

```notes
14 = "Os rótulos valem para as goroutines criadas dentro de Do."
19 = "A principal espera por duas que nunca terminam."
```

## incidente_envio.log

{{quiz:c3-incident-1}}

# Preempção e muitas goroutines

- O runtime interrompe laços.
- Chamadas bloqueantes liberam o P.
- Goroutine parada custa pouco.

## ideia.md

```md
# Preempção e muitas goroutines
- O Go preempta: mesmo um laço sem chamadas não prende um P para sempre.
- Numa chamada de sistema bloqueante, ou numa chamada cgo, a thread fica presa, mas o P passa para outra thread.
- Na rede, a goroutine só estaciona: nenhuma thread fica esperando por ela.
- Por isso cabem centenas de milhares de goroutines. Cada uma ainda segura sua pilha e o que ela referencia.
```

## vez.go

```go
package main

import (
	"fmt"
	"sync/atomic"
	"time"
)

func main() {
	var parar atomic.Bool
	feito := make(chan struct{})
	go func() {
		for !parar.Load() {
		}
		close(feito)
	}()
	time.Sleep(10 * time.Millisecond)
	parar.Store(true)
	<-feito
	fmt.Println("o laço parou")
}
```

```output
o laço parou
```

```notes
13 = "Um laço que não cede a vez por conta própria."
```

## muitas.go

```go
package main

import (
	"fmt"
	"runtime"
)

func main() {
	porta := make(chan struct{})
	for range 100_000 {
		go func() { <-porta }()
	}
	fmt.Println("goroutines:", runtime.NumGoroutine())
	close(porta)
}
```

```output
goroutines: 100001
```

```notes
10 = "Cem mil goroutines paradas."
```

# Extra: o trace de execução

- O trace mostra o tempo.
- O gravador guarda o passado.
- Ligue só quando precisar.

## ideia.md

```md
# Extra: o trace de execução
- O trace de execução registra quando cada goroutine rodou, bloqueou e foi acordada. `go test -trace` o grava e `go tool trace` o abre.
- O Go 1.25 trouxe o gravador de voo (`trace.FlightRecorder`): mantém na memória os últimos instantes e você os salva quando algo dá errado.
- Serve para latência que perfis de CPU não explicam, como goroutines esperando a vez.
```

## gravador.go

```go
package main

import (
	"bytes"
	"fmt"
	"runtime/trace"
)

func main() {
	gravador := trace.NewFlightRecorder(trace.FlightRecorderConfig{})
	if err := gravador.Start(); err != nil {
		fmt.Println(err)
		return
	}
	defer gravador.Stop()

	var janela bytes.Buffer
	if _, err := gravador.WriteTo(&janela); err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println("gravou:", janela.Len() > 0)
}
```

```output
gravou: true
```

```notes
18 = "Salva a janela quando você quiser."
```
