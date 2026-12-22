+++
title = "O coletor de lixo"
npc = "Mestra Zulmira Varal"
hello = [
  "A varredura não pergunta o que você ainda quer. Só pergunta o que ainda consegue alcançar.",
  "Dê ao coletor o tamanho da casa, e ele trabalha dentro dela.",
]
after = "Você sabe o que mantém um valor vivo, como avisar o limite ao runtime e quando soltar uma referência."

[techniques.set-gomemlimit-in-containers]
name = "Definir GOMEMLIMIT em contêineres"
desc = "Diga ao runtime quanto de memória ele pode usar, com folga abaixo do limite do contêiner."

[techniques.cache-with-weak-pointers]
name = "Cache com ponteiros fracos"
desc = "`weak.Pointer` lembra um valor sem impedir a coleta dele."

[techniques.prefer-addcleanup-over-finalizers]
name = "Preferir AddCleanup a finalizadores"
desc = "A limpeza recebe um argumento separado, sem trazer o objeto de volta."
+++

# Marcar e varrer

- O coletor parte das raízes.
- Marca o que alcança.
- Varre o resto.

## ideia.md

```md
# Marcar e varrer
- As raízes são as variáveis globais e as pilhas das goroutines.
- O coletor segue os ponteiros a partir delas e marca cada objeto que alcança.
- Na varredura, o que ficou sem marca volta a ser espaço livre.
- Quase todo o trabalho roda junto com o programa; há só paradas curtas.
- `runtime.GC` força uma coleta; `runtime.MemStats` conta as coletas.
- O coletor da JVM é geracional (veja `jvm-gc`); o do Go não separa os objetos por idade.
```

```panel
kind = "flow"
title = "Ciclo de coleta"
steps = [
  "Parte das raízes",
  "Marca o alcançável",
  "Varre o que sobrou",
]
```

## ciclo.go

```go
package main

import (
	"fmt"
	"runtime"
	"runtime/debug"
)

func main() {
	debug.SetGCPercent(-1)
	var antes, depois runtime.MemStats
	runtime.ReadMemStats(&antes)
	for range 3 {
		runtime.GC()
	}
	runtime.ReadMemStats(&depois)
	fmt.Println("coletas forcadas:", depois.NumForcedGC-antes.NumForcedGC)
}
```

```output
coletas forcadas: 3
```

```notes
10 = "Sem coletas automáticas durante o teste."
```

# Green Tea e o ritmo

- Green Tea é o padrão.
- GOGC define o ritmo.
- Mais folga, menos coletas.

## ideia.md

```md
# Green Tea e o ritmo
- Desde o Go 1.26 o coletor Green Tea é o padrão: ele varre objetos pequenos em blocos vizinhos, aproveitando melhor o cache.
- O ritmo decide quando coletar. Com `GOGC=100`, o alvo do heap é perto do dobro do que sobreviveu à última coleta.
- Alvo = vivo + vivo × GOGC / 100 (raízes entram na conta, mas pesam pouco).
- Com 10 MiB vivos e `GOGC=50`, a próxima coleta vem perto de 15 MiB.
- `GOGC=off` desliga o ritmo; `debug.SetGCPercent` muda o valor e devolve o anterior.
```

```panel
kind = "table"
title = "Efeito do GOGC"
header = [
  "GOGC",
  "Coletas",
  "Memória",
]
rows = [
  ["50", "mais", "menos"],
  ["100", "padrão", "padrão"],
  ["200", "menos", "mais"],
]
```

## alvo.go

```go
package main

import (
	"fmt"
	"runtime/debug"
)

func main() {
	anterior := debug.SetGCPercent(50)
	fmt.Println("alvo ao iniciar:", anterior)
	fmt.Println("antes de restaurar:", debug.SetGCPercent(anterior))
}
```

```output
alvo ao iniciar: 200
antes de restaurar: 50
```

```notes
9 = "O valor que veio do ambiente."
```

# GOMEMLIMIT

- Um teto para o runtime.
- O limite é macio.
- Deixe folga.

## ideia.md

```md
# GOMEMLIMIT
- `GOGC` olha só a proporção; não sabe o tamanho da máquina. Num contêiner, o dobro do vivo pode passar do limite, e o sistema mata o processo (saída 137).
- `GOMEMLIMIT` diz quanta memória o runtime pode usar. Perto dele, o coletor roda mais cedo.
- O limite é macio: se o vivo não couber, o runtime passa dele em vez de falhar, e o coletor pode gastar muita CPU.
- Deixe de 5 a 10% de folga abaixo do limite do contêiner; o que não é do Go também ocupa memória.
- Em código: `debug.SetMemoryLimit`; um valor negativo só consulta.
```

## limite.go

```go
package main

import (
	"fmt"
	"runtime/debug"
)

func main() {
	fmt.Println("limite em bytes:", debug.SetMemoryLimit(-1))
}
```

```output
limite em bytes: 67108864
```

```notes
9 = "Negativo: consulta sem mudar."
```

## incidente_oom.log

{{quiz:c3-incident-1}}

# Referências fracas e limpeza

- `weak.Pointer` não segura.
- `AddCleanup` limpa depois.
- `unique` junta iguais.

## ideia.md

```md
# Referências fracas e limpeza
- Um mapa que guarda ponteiros comuns mantém cada valor vivo. `weak.Make` cria um ponteiro fraco: `Value` devolve o ponteiro, ou `nil` depois que o valor foi coletado.
- Num cache assim, `nil` significa carregar de novo.
- `runtime.AddCleanup` agenda uma função para depois que o objeto morre. Ela recebe um argumento à parte, nunca o próprio objeto, e roda numa goroutine do runtime.
- O antigo `runtime.SetFinalizer` entrega o objeto, que pode voltar à vida; prefira `AddCleanup`. Nenhum dos dois garante hora: feche recursos com `defer`.
- `unique.Make` devolve um mesmo identificador para valores iguais, e solta o que ninguém usa.
- Em Rust, `Rc` conta donos e `Weak` observa sem ser dono; `weak.Pointer` faz o papel de `Weak`.
```

## fraco.go

```go
package main

import (
	"fmt"
	"runtime"
	"weak"
)

type Ficha struct {
	nome  string
	dados [64]byte
}

func main() {
	f := &Ficha{nome: "Ana"}
	fraco := weak.Make(f)
	fmt.Println("antes:", fraco.Value() != nil)
	runtime.KeepAlive(f)
	runtime.GC()
	fmt.Println("depois:", fraco.Value() != nil)
}
```

```output
antes: true
depois: false
```

```notes
18 = "Daqui em diante nada usa a ficha."
```

## limpeza.go

```go
package main

import (
	"fmt"
	"runtime"
	"time"
)

type Arquivo struct {
	nome  string
	dados [64]byte
}

func main() {
	feito := make(chan string, 1)
	abrir := func() {
		a := &Arquivo{nome: "diario"}
		runtime.AddCleanup(a, func(n string) { feito <- n }, a.nome)
	}
	abrir()
	runtime.GC()
	select {
	case n := <-feito:
		fmt.Println("limpeza de:", n)
	case <-time.After(5 * time.Second):
		fmt.Println("nada foi limpo")
	}
}
```

```output
limpeza de: diario
```

```notes
18 = "O argumento é só o nome, não o arquivo."
```

## incidente_cache.log

{{quiz:c4-incident-1}}

# Extra: vazamentos

- Vazar é reter sem querer.
- Mapa global que só cresce.
- Goroutine presa.

## ideia.md

```md
# Extra: vazamentos
- O coletor só libera o que ninguém alcança. Vazar, em Go, é continuar alcançando algo que não se usa mais.
- Um mapa global sem remoção cresce para sempre.
- Uma fatia pequena de um vetor grande mantém o vetor inteiro, e um pedaço de string mantém o texto inteiro; `slices.Clone` e `strings.Clone` copiam só o trecho.
- Uma goroutine presa num canal mantém tudo o que a sua pilha aponta.
- Se a limpeza do `AddCleanup` alcança o objeto, ele nunca morre. Capturar o próprio ponteiro causa pânico no Go 1.27; por outra estrutura, fica calado.
```

## trecho.go

```go
package main

import (
	"fmt"
	"slices"
)

var guardado = map[string][]byte{}

func main() {
	arquivo := make([]byte, 1<<20)
	guardado["visao"] = arquivo[:16]
	guardado["copia"] = slices.Clone(arquivo[:16])
	for _, k := range []string{"visao", "copia"} {
		fmt.Println(k, len(guardado[k]), cap(guardado[k]))
	}
}
```

```output
visao 16 1048576
copia 16 16
```

```notes
12 = "A visão tem 16 bytes, mas segura o vetor de 1 MiB."
13 = "A cópia tem só o que precisa."
```

## armadilha_titulo.go

{{quiz:c5-trap-1}}

## incidente_limpeza.log

{{quiz:c5-incident-1}}
