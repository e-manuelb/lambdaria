+++
title = "Valores e ponteiros"
npc = "Mestre Tavares Aponta"
hello = [
  "Bem-vindo. Antes de tudo, saiba disto: em Go você entrega uma cópia, a menos que entregue um endereço.",
  "Aprenda qual das duas está dando, e metade das surpresas desta ilha nunca acontece com você.",
]
after = "Muito bem. Passe um ponteiro quando a função precisar mudar o seu valor, olhe antes de seguir um e fique com valores simples quando nada é compartilhado."

[techniques.pass-a-pointer-to-mutate]
name = "Passar um ponteiro para alterar"
desc = "Uma função recebe uma cópia de cada argumento. Para deixá-la mudar o valor de quem chama, passe o endereço com `&x` e receba `*T` como parâmetro."

[techniques.check-nil-before-dereference]
name = "Conferir nil antes de seguir o ponteiro"
desc = "Um ponteiro nil não aponta para nada, e ler através dele dá panic. Quando uma função pode devolver `nil`, teste `p != nil` antes de usar `p.Campo` ou `*p`."

[techniques.pointer-only-when-it-must-share]
name = "Ponteiro só quando precisa compartilhar"
desc = "Use ponteiro para alterar, para um valor que pode faltar ou para uma struct grande que você mediu. Valores pequenos viajam como cópias, e maps e slices já compartilham."
+++

# Tudo é cópia

- Go passa todo argumento por valor.
- Uma struct ou um array entregue a uma função é copiado.
- Mudar a cópia deixa o original em paz.

## ideia.md

```md
# Tudo é cópia
- Go passa todo argumento por valor: a função recebe a sua própria cópia do que você entrega.
- Uma struct é copiada inteira. Uma função que muda um campo da cópia deixa a struct de quem chamou como estava.
- Um array como `[3]int` também é um valor, e é copiado elemento por elemento. Slices são outra história (ilha 3).
- `b := a` copia do mesmo jeito, então `a` e `b` são dois valores separados daí em diante.
- Um método é uma função com um parâmetro a mais escrito antes do nome, o receptor: `func (p Jogador) Renomear()`. O receptor é copiado como qualquer outro argumento. O próximo mestre ensina métodos.
- Veja a especificação do Go, "Calls", sobre como os parâmetros são inicializados, e a documentação do Go, "Effective Go", sobre ponteiros versus valores.
```

```notes
2 = "A cópia é privada da função."
3 = "Uma cópia da struct inteira, não um elo para ela."
6 = "O receptor é só um parâmetro num lugar especial."
```

## copia_struct.go

```go
package main

import "fmt"

type Jogador struct {
	Nome string
	Vida int
}

func curar(j Jogador) {
	j.Vida += 50
	fmt.Println("dentro de curar:", j.Vida)
}

func main() {
	heroi := Jogador{Nome: "Mira", Vida: 30}
	curar(heroi)
	fmt.Println("depois de curar:", heroi.Vida)
	gemeo := heroi
	gemeo.Vida = 1
	fmt.Println(heroi.Vida, gemeo.Vida)
}
```

```output
dentro de curar: 80
depois de curar: 30
30 1
```

```notes
10 = "`j` é uma cópia do que quem chamou passou."
11 = "Só a cópia muda."
17 = "A chamada entrega a `curar` uma cópia de `heroi`."
19 = "`gemeo` é outra cópia."
```

## copia_array.go

```go
package main

import "fmt"

func zerar3(a [3]int) {
	a[0] = 0
	a[1] = 0
	a[2] = 0
	fmt.Println("dentro:", a)
}

func main() {
	pontos := [3]int{7, 8, 9}
	zerar3(pontos)
	fmt.Println("fora:", pontos)
}
```

```output
dentro: [0 0 0]
fora: [7 8 9]
```

```notes
5 = "O parâmetro é um array inteiro, copiado na chamada."
15 = "O array de quem chamou ainda tem os seus números."
```

## incidente_config.log

{{quiz:c1-incident-1}}

## armadilha_receptor.go

{{quiz:c1-trap-1}}

# Ponteiros

- `&x` é o endereço de `x`, e `*p` segue um ponteiro.
- Uma função que recebe `*T` pode mudar o valor de quem chama.
- `new` cria uma variável e devolve o endereço dela.

## ideia.md

```md
# Ponteiros
- `&x` é o endereço da variável `x`. Uma variável que guarda um endereço tem um tipo ponteiro: o endereço de um `int` é um `*int`.
- `*p` segue o ponteiro: lê a variável para a qual `p` aponta, e `*p = 20` escreve nela.
- Uma função que recebe `*Jogador` pode mudar a struct de quem chama: quem chama escreve `curar(&heroi)`.
- Num ponteiro para struct, `p.Vida` é abreviação de `(*p).Vida`: o Go segue o ponteiro por você.
- Dois ponteiros são iguais quando apontam para a mesma variável, não quando os valores coincidem.
- `new(T)` cria uma variável do tipo `T` com o valor zero e devolve o endereço dela. Desde o Go 1.26, `new` também aceita uma expressão: `new(7)` cria um `int` que começa em 7.
- Veja a especificação do Go, "Address operators" e "Allocation", e a documentação do Go, "Go 1.26 Release Notes".
```

```notes
3 = "O mesmo `*` escreve tipos e segue ponteiros."
5 = "Não existe `->` em Go: o ponto serve para os dois."
6 = "A igualdade de ponteiros compara lugares."
7 = "`new(7)` pede Go 1.26 ou mais novo."
```

## ponteiro_basico.go

```go
package main

import "fmt"

func main() {
	x := 10
	p := &x
	*p = 20
	fmt.Println(x, *p)
	q := &x
	fmt.Println(p == q)
	y := 20
	fmt.Println(p == &y)
}
```

```output
20 20
true
false
```

```notes
7 = "`p` guarda o endereço de `x`."
8 = "Escrever através de `p` muda `x`."
11 = "Mesma variável, então os ponteiros são iguais."
13 = "`y` guarda o mesmo número, mas mora em outro lugar."
```

## mudar_por_ponteiro.go

```go
package main

import "fmt"

type Jogador struct {
	Nome string
	Vida int
}

func curar(j *Jogador) {
	j.Vida += 50
}

func main() {
	heroi := Jogador{Nome: "Mira", Vida: 30}
	curar(&heroi)
	fmt.Println(heroi.Vida)
	contagem := new(int)
	*contagem += 3
	fmt.Println(*contagem)
	nivel := new(7)
	fmt.Println(*nivel)
}
```

```output
80
3
7
```

```notes
10 = "O parâmetro é um ponteiro para um `Jogador`."
11 = "Segue o ponteiro: a struct de quem chama muda."
16 = "Quem chama passa o endereço."
18 = "`new(int)` começa em zero."
21 = "Uma forma do Go 1.26: um `int` novo que começa em 7."
```

# Um ponteiro nil

- Um ponteiro que não aponta para nada é `nil`.
- Ler através dele dá panic e para o programa.
- Teste `p != nil` antes de seguir um ponteiro.

## ideia.md

```md
# Um ponteiro nil
- O valor zero de um ponteiro é `nil`: ele não aponta para nada.
- Seguir um ponteiro nil, com `p.Vida` ou `*p`, dá panic em tempo de execução com "invalid memory address or nil pointer dereference". O programa para com código de saída 2, e `go run` acrescenta a linha `exit status 2`.
- O panic imprime uma pilha: leia o primeiro quadro depois de `goroutine N [running]:` para achar a linha que caiu.
- Uma função que devolve um ponteiro costuma devolver `nil` para "não achei", e quem chama precisa testar.
- `if p != nil { ... }` é a guarda. Escreva onde o ponteiro pode faltar, não em todo lugar.
- Um ponteiro que ninguém define fica `nil`, e o compilador não avisa.
- Veja a especificação do Go, "Run-time panics", e a documentação do Go, "Effective Go", sobre ponteiros.
```

```notes
3 = "O compilador não sabe quais ponteiros serão nil."
4 = "Leia a pilha de cima para baixo."
6 = "Guarde na fronteira por onde o `nil` pode chegar."
```

## panico_nil.go

```go
package main

import "fmt"

type Jogador struct {
	Nome string
	Vida int
}

func buscar(jogadores map[string]*Jogador, nome string) *Jogador {
	return jogadores[nome]
}

func main() {
	jogadores := map[string]*Jogador{"mira": {Nome: "Mira", Vida: 30}}
	fmt.Println(buscar(jogadores, "mira").Vida)
	fmt.Println(buscar(jogadores, "zed").Vida)
}
```

```output
30
panic: runtime error: invalid memory address or nil pointer dereference
[signal SIGSEGV: segmentation violation code=0x0 addr=0x0 pc=0x0]

goroutine N [running]:
main.main()
	panico_nil.go:17 +0x0
exit status 2
```

```notes
11 = "Um nome ausente dá o valor zero do tipo: `nil`."
16 = "Tudo certo: o jogador existe."
17 = "Não há jogador `zed`: esta linha dá panic."
```

## confere_nil.go

```go
package main

import "fmt"

type Jogador struct {
	Nome string
	Vida int
}

func descrever(j *Jogador) string {
	if j == nil {
		return "ninguem"
	}
	return fmt.Sprint(j.Nome, " tem ", j.Vida, " de vida")
}

func main() {
	var ausente *Jogador
	fmt.Println(descrever(ausente))
	fmt.Println(descrever(&Jogador{Nome: "Mira", Vida: 30}))
}
```

```output
ninguem
Mira tem 30 de vida
```

```notes
11 = "A guarda vem primeiro."
12 = "Não há o que seguir, então a função responde sem isso."
18 = "Um ponteiro declarado sem valor é `nil`."
```

## incidente_nil.log

{{quiz:c3-incident-1}}

# Quando usar ponteiro

- Use para alterar, para dizer "sem valor" ou para uma struct grande.
- Valores pequenos viajam melhor como cópias.
- Maps e slices já compartilham o conteúdo.

## ideia.md

```md
# Quando usar ponteiro
- Use ponteiro quando a função precisa mudar o valor de quem chama. Esse é o primeiro e o melhor motivo.
- Use quando "sem valor" precisa ser diferente do valor zero: um `*int` que é `nil` quer dizer não definido, enquanto `0` é um número de verdade.
- Use para uma struct grande, quando copiá-la sem parar é um custo que você mediu. Uma struct de poucos campos é barata de copiar.
- Não use para valores pequenos como `int`, `bool` ou uma struct curta: a cópia custa o mesmo, e ninguém consegue mudá-la de longe.
- Um map já aponta para os seus dados, então uma função que escreve num map muda o map de quem chama. Os elementos de um slice são compartilhados do mesmo modo (a ilha 3 mostra o resto).
- Na dúvida, comece com um valor simples e passe a ponteiro quando precisar compartilhar.
- Veja a documentação do Go, "Effective Go", sobre ponteiros versus valores.
```

```notes
3 = "Zero e ausente são fatos diferentes."
4 = "Meça antes de decidir."
6 = "Uma escrita no map é vista por todos que o seguram."
```

## campo_opcional.go

```go
package main

import "fmt"

type Ajustes struct {
	Nome   string
	Volume *int
}

func mostrar(a Ajustes) {
	if a.Volume == nil {
		fmt.Println(a.Nome, "volume: nao definido")
		return
	}
	fmt.Println(a.Nome, "volume:", *a.Volume)
}

func main() {
	mudo := 0
	mostrar(Ajustes{Nome: "padrao"})
	mostrar(Ajustes{Nome: "mudo", Volume: &mudo})
	mostrar(Ajustes{Nome: "alto", Volume: new(11)})
}
```

```output
padrao volume: nao definido
mudo volume: 0
alto volume: 11
```

```notes
7 = "Um campo ponteiro pode dizer \"não definido\"."
11 = "`nil` quer dizer que o jogador nunca escolheu um volume."
21 = "Um `0` de verdade, que não é o mesmo que não definido."
```

## compartilhado.go

```go
package main

import "fmt"

func reabastecer(estoque map[string]int) {
	estoque["corda"] = 10
}

func subir(niveis []int) {
	niveis[0] = 99
}

func main() {
	estoque := map[string]int{"corda": 1}
	reabastecer(estoque)
	fmt.Println(estoque["corda"])
	niveis := []int{1, 2, 3}
	subir(niveis)
	fmt.Println(niveis)
}
```

```output
10
[99 2 3]
```

```notes
6 = "Uma escrita num map que quem chama também segura."
10 = "Uma escrita num elemento do slice: quem chama vê."
```

## incidente_tentativas.log

{{quiz:c4-incident-1}}

# Extra: pilha e heap

- Uma variável local normalmente mora no quadro da função.
- Se o endereço dela sobrevive à chamada, o compilador a move para o heap.
- Por isso devolver `&local` é seguro em Go.

## ideia.md

```md
# Pilha e heap
- Uma variável local normalmente mora no quadro da função, na pilha, e o quadro some quando a função retorna.
- Em outras linguagens devolver o endereço de uma variável local é um bug. Em Go é seguro: o compilador vê que o endereço sobrevive à chamada e põe a variável no heap, onde o coletor de lixo cuida dela.
- Você nunca escolhe entre pilha e heap: o compilador decide, num passo chamado análise de escape.
- Cada chamada cria a sua própria variável, então duas chamadas dão dois ponteiros diferentes.
- A ilha 8 mostra como ver a decisão e quanto ela custa.
- Veja a documentação do Go, "Go FAQ", a pergunta sobre alocação na pilha ou no heap.
```

```notes
3 = "O coletor a libera quando ninguém aponta para ela."
4 = "Análise de escape é o nome da decisão do compilador."
```

## devolve_local.go

```go
package main

import "fmt"

type Contador struct{ N int }

func novoContador(inicio int) *Contador {
	c := Contador{N: inicio}
	return &c
}

func main() {
	a := novoContador(1)
	b := novoContador(100)
	a.N++
	fmt.Println(a.N, b.N, a == b)
}
```

```output
2 100 false
```

```notes
8 = "`c` é uma variável local."
9 = "O endereço dela sai da função, e tudo bem."
14 = "Duas chamadas, dois contadores separados."
```
