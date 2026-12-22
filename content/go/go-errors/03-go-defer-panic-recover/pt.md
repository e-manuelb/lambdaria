+++
title = "Defer, panic e recover"
npc = "Mestre Baltazar Adiado"
hello = [
  "Tudo o que abrir, diga na hora como vai fechar. Eu executo quando você sair, por qualquer porta.",
  "E quando o chão ceder, saiba qual de vocês ainda consegue segurar a queda.",
]
after = "Muito bem. Adie a limpeza, guarde o panic para bugs e ponha um `recover` em toda goroutine que não pode derrubar a casa."

[techniques.close-each-resource-in-its-own-function]
name = "Feche cada recurso em sua própria função"
desc = "Uma chamada adiada espera a função retornar, não o laço dar a volta. Mova o corpo do laço para uma função, para cada item ser fechado antes de o próximo abrir."

[techniques.check-the-close-error-of-a-written-file]
name = "Confira o erro do Close depois de escrever"
desc = "Uma escrita pode só falhar quando o arquivo é fechado. Devolva esse erro, por exemplo atribuindo a um resultado nomeado na função adiada."

[techniques.recover-in-every-goroutine]
name = "Faça recover dentro de cada goroutine"
desc = "Um `recover` só pega o panic da própria goroutine. Adie-o no começo de toda goroutine que não pode derrubar o programa."
+++

# Defer

- `defer` executa uma chamada quando a função retorna.
- A última adiada roda primeiro.
- Os argumentos são avaliados na hora.

## ideia.md

```md
# Defer
- `defer f()` agenda a chamada para quando a função em volta retornar.
- Ela roda em toda saída: um `return` no meio, a última linha ou um panic.
- As chamadas adiadas rodam na ordem inversa: a última adiada roda primeiro.
- Os argumentos são avaliados quando a linha do `defer` roda, não quando a chamada acontece.
- Para ler os valores finais, adie uma função literal e use as variáveis dentro dela.
- Uma função literal adiada também pode ler e mudar resultados nomeados.
- Veja a especificação do Go, "Defer statements".
```

```notes
4 = "A limpeza escrita ao lado da abertura."
6 = "Argumentos agora, chamada depois."
7 = "A closure olha a própria variável."
```

## ordem_do_defer.go

```go
package main

import "fmt"

func visitar() {
	fmt.Println("entrar no salao")
	defer fmt.Println("sair do salao")
	fmt.Println("entrar no cofre")
	defer fmt.Println("sair do cofre")
	fmt.Println("contar as moedas")
}

func main() {
	visitar()
}
```

```output
entrar no salao
entrar no cofre
contar as moedas
sair do cofre
sair do salao
```

```notes
7 = "Adiada primeiro, roda por último."
9 = "Adiada por último, roda primeiro."
```

## valores_do_defer.go

```go
package main

import "fmt"

func main() {
	visitantes := 1
	defer fmt.Println("argumento:", visitantes)
	defer func() {
		fmt.Println("closure:", visitantes)
	}()
	visitantes = 30
	fmt.Println("agora:", visitantes)
}
```

```output
agora: 30
closure: 30
argumento: 1
```

```notes
7 = "O valor é copiado aqui."
8 = "A variável é lida no fim."
```

## incidente_latencia.log

{{quiz:c1-incident-1}}

# Fechando o que se abre

- `defer f.Close()` logo após abrir.
- Confira o erro ao fechar um arquivo escrito.
- O laço não executa os defers.

## ideia.md

```md
# Fechando o que se abre
- Abra, confira o erro e só então escreva `defer f.Close()`. Na falha não há o que fechar.
- Num arquivo que você só lê, ignorar o erro do `Close` costuma ser aceitável.
- Num arquivo que você escreveu, a última falha pode aparecer só no `Close`, então devolva-a.
- Com um resultado nomeado `(err error)`, a função adiada pode preenchê-lo, sem esconder um erro anterior.
- O `defer` espera a função, não o bloco. Num laço, todos os arquivos ficam abertos até o fim.
- Ponha o corpo do laço numa função própria e cada volta fecha o que abriu.
- Veja a documentação do Go, "Defer, Panic, and Recover".
```

```notes
3 = "Primeiro confira, depois adie."
6 = "Preserve o primeiro erro, se houver."
8 = "Uma função por recurso."
```

## resultado_do_close.go

```go
package main

import (
	"errors"
	"fmt"
)

type disco struct{}

func (disco) Write(linha string) error { return nil }
func (disco) Close() error             { return errors.New("descarga falhou") }

func salvar() (err error) {
	d := disco{}
	defer func() {
		if cerr := d.Close(); err == nil {
			err = cerr
		}
	}()
	return d.Write("total: 90")
}

func main() {
	fmt.Println(salvar())
}
```

```output
descarga falhou
```

```notes
13 = "Um resultado nomeado."
16 = "Só preenche um resultado vazio."
```

## defer_no_laco.go

```go
package main

import "fmt"

func abrir(nome string) func() {
	fmt.Println("abre", nome)
	return func() { fmt.Println("fecha", nome) }
}

func guardarTodos() {
	for _, nome := range []string{"a", "b"} {
		fechar := abrir(nome)
		defer fechar()
	}
}

func umPorVez() {
	for _, nome := range []string{"a", "b"} {
		func() {
			fechar := abrir(nome)
			defer fechar()
		}()
	}
}

func main() {
	guardarTodos()
	fmt.Println("---")
	umPorVez()
}
```

```output
abre a
abre b
fecha b
fecha a
---
abre a
fecha a
abre b
fecha b
```

```notes
10 = "Fecha só quando a função termina."
22 = "A função de dentro retorna a cada volta."
```

## incidente_arquivos.log

{{quiz:c2-incident-1}}

# Panic e recover

- `panic` é para bugs, não falhas esperadas.
- `recover` funciona numa função adiada.
- Uma fronteira pode torná-lo um erro.

## ideia.md

```md
# Panic e recover
- Um `panic` indica um estado que deveria ser impossível, como um caso faltando.
- Entrada ruim ou arquivo ausente são esperados: devolva um `error` para eles.
- Sem captura, o programa imprime a mensagem e a pilha de chamadas e sai com status 2.
- As chamadas adiadas de cada função ainda rodam enquanto o panic sobe.
- `recover()` o para, mas só quando chamado por uma função adiada. Fora dela devolve `nil`.
- Na borda de um pacote ou pedido, preencha um resultado nomeado com um `error`, para quem chama ver uma falha comum.
- Veja a especificação do Go, "Handling panics".
```

```notes
3 = "Panic não é o jeito Go de relatar falhas."
6 = "Fora de um defer não faz nada."
7 = "Uma fronteira, um `recover`."
```

## panic_sem_captura.go

```go
package main

import "fmt"

func sentar(mesa int) string {
	defer fmt.Println("saindo do lugar")
	if mesa > 3 {
		panic("mesa inexistente")
	}
	return "sentado"
}

func main() {
	fmt.Println(sentar(2))
	fmt.Println(sentar(9))
}
```

```output
saindo do lugar
sentado
saindo do lugar
panic: mesa inexistente

goroutine N [running]:
main.sentar(...)
	panic_sem_captura.go:8 +0x0
main.main()
	panic_sem_captura.go:15 +0x0
exit status 2
```

```notes
8 = "Desempilha, rodando as chamadas adiadas."
15 = "Nada o captura aqui."
```

## fronteira_com_recover.go

```go
package main

import "fmt"

func escolher(lista []string, i int) (item string, err error) {
	defer func() {
		if r := recover(); r != nil {
			err = fmt.Errorf("escolher %d: %v", i, r)
		}
	}()
	return lista[i], nil
}

func main() {
	bolsa := []string{"corda", "mapa"}
	fmt.Println(escolher(bolsa, 1))
	fmt.Println(escolher(bolsa, 5))
}
```

```output
mapa <nil>
 escolher 5: runtime error: index out of range [5] with length 2
```

```notes
7 = "Captura o panic desta função."
8 = "O panic vira um erro devolvido."
```

## armadilha_guarda.go

{{quiz:c3-trap-1}}

# Goroutines e logs

- Um panic em qualquer goroutine encerra o programa.
- O `recover` fica na própria goroutine.
- Registre erros com `log/slog`.

## ideia.md

```md
# Goroutines e logs
- `go f()` executa `f` numa nova goroutine. A ilha 5 trata delas.
- Um panic que ninguém recupera naquela goroutine derruba o programa inteiro.
- Um `recover` no `main` não ajuda: ele só vê panics da própria goroutine.
- Adie o `recover` como primeira coisa dentro de cada goroutine que não pode derrubar o programa.
- O `net/http` recupera panics na goroutine que atende um pedido, não nas que o seu handler cria.
- O `log/slog` escreve uma mensagem e pares de nome e valor, como `"err", err`.
- Veja a documentação de `log/slog`.
```

```notes
4 = "Cada goroutine precisa da própria rede."
6 = "O servidor protege só a própria goroutine."
7 = "Nomes deixam o log pesquisável."
```

## recover_no_worker.go

```go
package main

import (
	"fmt"
	"sync"
)

func entregar(caixa int, wg *sync.WaitGroup) {
	defer wg.Done()
	defer func() {
		if r := recover(); r != nil {
			fmt.Println("caixa", caixa, "falhou:", r)
		}
	}()
	if caixa == 2 {
		panic("etiqueta rasgada")
	}
	fmt.Println("caixa", caixa, "entregue")
}

func main() {
	var wg sync.WaitGroup
	for caixa := range 3 {
		wg.Add(1)
		go entregar(caixa+1, &wg)
		wg.Wait()
	}
}
```

```output
caixa 1 entregue
caixa 2 falhou: etiqueta rasgada
caixa 3 entregue
```

```notes
11 = "Dentro da goroutine que pode entrar em panic."
26 = "Espera esta antes da próxima."
```

## registrar_erro.go

```go
package main

import (
	"errors"
	"log/slog"
	"os"
)

func main() {
	opcoes := &slog.HandlerOptions{
		ReplaceAttr: func(grupos []string, a slog.Attr) slog.Attr {
			if a.Key == slog.TimeKey {
				return slog.Attr{}
			}
			return a
		},
	}
	logger := slog.New(slog.NewTextHandler(os.Stdout, opcoes))
	err := errors.New("disco cheio")
	logger.Error("falha ao salvar", "usuario", 7, "err", err)
}
```

```output
level=ERROR msg="falha ao salvar" usuario=7 err="disco cheio"
```

```notes
12 = "Remove a hora para a linha ficar estável."
20 = "A mensagem e depois pares nome e valor."
```

## incidente_queda.log

{{quiz:c4-incident-1}}

# Extra: outras saídas

- `os.Exit` encerra na hora.
- `runtime.Goexit` roda os defers.
- O `errgroup` reúne erros de goroutines.

## ideia.md

```md
# Extra: outras saídas
- `os.Exit` para o processo imediatamente: as chamadas adiadas não rodam.
- `log.Fatal` imprime e depois chama `os.Exit(1)`, então também os pula.
- Por isso deixe essas chamadas no `main`, com o trabalho numa função que devolve `error`.
- `runtime.Goexit` encerra só a goroutine atual e roda antes as chamadas adiadas dela.
- O `t.FailNow` dos testes é feito com ele.
- Para várias goroutines que podem falhar, o módulo `golang.org/x/sync` oferece o `errgroup`.
- Ele espera todas e devolve o primeiro erro. A ilha 5 mostra.
```

```notes
3 = "Nenhuma limpeza acontece depois."
5 = "Primeiro a limpeza, depois o `main` decide."
6 = "Sai, mas com educação."
```

## exit_pula.go

```go
package main

import (
	"fmt"
	"os"
)

func executar() (codigo int) {
	defer fmt.Println("lampiao apagado")
	fmt.Println("trabalho")
	return 1
}

func main() {
	codigo := executar()
	defer fmt.Println("nunca aparece")
	os.Exit(codigo)
}
```

```output
trabalho
lampiao apagado
exit status 1
```

```notes
11 = "A chamada adiada roda no retorno."
17 = "O defer de cima nunca roda."
```

## saida_goexit.go

```go
package main

import (
	"fmt"
	"runtime"
)

func parar() {
	runtime.Goexit()
}

func main() {
	fim := make(chan struct{})
	go func() {
		defer close(fim)
		defer fmt.Println("limpeza feita")
		parar()
		fmt.Println("nao chega aqui")
	}()
	<-fim
	fmt.Println("main segue")
}
```

```output
limpeza feita
main segue
```

```notes
9 = "Encerra só esta goroutine."
20 = "Espera ela terminar."
```
