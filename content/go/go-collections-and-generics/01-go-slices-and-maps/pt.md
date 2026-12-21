+++
title = "Slices e maps"
npc = "Mestra Quitéria Fatiadora"
hello = [
  "Entre. Um slice é uma janela pequena para um array, e duas janelas podem olhar para a mesma parede.",
  "Saiba quem compartilha o quê, nunca confie na ordem de um map, e suas listas deixam de surpreender.",
]
after = "Muito bem. Copie o que você entrega, crie o map antes de escrever nele e ordene as chaves quando a ordem importar."

[techniques.copy-before-handing-out-a-subslice]
name = "Copiar antes de entregar um sub-slice"
desc = "Um sub-slice compartilha o array de fundo, então um `append` ou uma escrita posterior pode mudar o original. Devolva `slices.Clone(s[a:b])`, ou limite com `s[a:b:b]` quando basta barrar os appends."

[techniques.initialize-map-before-writing]
name = "Criar o map antes de escrever nele"
desc = "Um map nil pode ser lido, mas escrever nele dá panic. Crie com `make` ou com um literal, por exemplo no construtor da struct que o guarda."

[techniques.never-trust-map-order]
name = "Nunca confiar na ordem de um map"
desc = "O `range` sobre um map visita as chaves em ordem aleatória. Quando a ordem importa, percorra `slices.Sorted(maps.Keys(m))`."
+++

# Arrays e slices

- Um array tem tamanho fixo, que faz parte do tipo.
- Um slice é uma janela para um array: ponteiro, tamanho, capacidade.
- O `make` pode definir a capacidade de saída.

## ideia.md

```md
# Arrays e slices
- Um array como `[3]int` tem tamanho fixo, e o tamanho faz parte do tipo. Atribuir um array copia todos os elementos.
- Um slice, escrito `[]int`, é um valor pequeno com três partes: um ponteiro para um array, um tamanho e uma capacidade.
- `len(s)` é quantos elementos o slice mostra. `cap(s)` é quantos cabem do primeiro elemento dele até o fim do array.
- Copiar um slice copia essas três partes, não os elementos.
- `make([]int, 0, 100)` dá tamanho 0 e capacidade 100: espaço para acrescentar sem mudar de lugar.
- `s[a:b]` é uma nova janela para o mesmo array, do índice `a` até antes de `b`.
- Veja a documentação do Go, "Go Slices: usage and internals".
```

```notes
3 = "Três campos pequenos, qualquer que seja o tamanho dos dados."
4 = "A capacidade é o espaço que resta no array de fundo."
6 = "Peça o espaço quando souber o tamanho."
```

## tamanho_capacidade.go

```go
package main

import "fmt"

func main() {
	semana := [5]int{1, 2, 3, 4, 5}
	meio := semana[1:3]
	fmt.Println(meio, len(meio), cap(meio))
	caixa := make([]string, 0, 10)
	fmt.Println(len(caixa), cap(caixa))
}
```

```output
[2 3] 2 4
0 10
```

```notes
7 = "Uma janela para dois elementos de `semana`."
8 = "A capacidade vai até o fim do array."
9 = "Vazio, com espaço para dez."
```

## copia_array_e_slice.go

```go
package main

import "fmt"

func main() {
	a := [3]int{1, 2, 3}
	b := a
	b[0] = 9
	fmt.Println(a, b)
	s := []int{1, 2, 3}
	t := s
	t[0] = 9
	fmt.Println(s, t)
}
```

```output
[1 2 3] [9 2 3]
[9 2 3] [9 2 3]
```

```notes
7 = "O array inteiro é copiado."
11 = "Só ponteiro, tamanho e capacidade são copiados."
13 = "Os dois veem a escrita."
```

# Append e compartilhamento

- O `append` devolve um slice: guarde o resultado.
- Com capacidade sobrando, ele escreve no array compartilhado.
- Sem ela, muda para um array novo e maior.

## ideia.md

```md
# Append e compartilhamento
- `s = append(s, v)` acrescenta um elemento e devolve um slice. Sempre atribua o resultado.
- Se a capacidade basta, o `append` escreve no mesmo array, e todo slice que olha para lá enxerga.
- Se não basta, o `append` aloca um array maior, copia os elementos, e o slice novo deixa de compartilhar.
- A expressão de slice completa `s[a:b:c]` também define a capacidade, como `c - a`. Com `s[a:b:b]`, o próximo `append` tem de mudar de lugar.
- `slices.Clone(s)` dá uma cópia independente, e `copy(dst, src)` copia tantos elementos quantos o menor dos dois comporta.
- Veja a documentação do Go, "Go Slices: usage and internals".
```

```notes
3 = "Uma escrita no espaço sobrando cai no array compartilhado."
4 = "Depois da mudança, os dois slices ficam separados."
5 = "Três índices: início, fim e limite da capacidade."
```

## append_compartilhado.go

```go
package main

import "fmt"

func main() {
	base := []int{1, 2, 3, 4}
	inicio := base[:2]
	inicio = append(inicio, 99)
	fmt.Println(base, inicio)
	seguro := base[:2:2]
	seguro = append(seguro, 7)
	fmt.Println(base, seguro)
}
```

```output
[1 2 99 4] [1 2 99]
[1 2 99 4] [1 2 7]
```

```notes
8 = "Há espaço sobrando, então 99 sobrescreve `base[2]`."
10 = "Capacidade 2: não sobra espaço."
11 = "Este `append` muda para um array novo."
```

## clone_e_copy.go

```go
package main

import (
	"fmt"
	"slices"
)

func main() {
	pedidos := []string{"cha", "arroz", "sal"}
	meus := slices.Clone(pedidos)
	meus[0] = "cafe"
	fmt.Println(pedidos, meus)
	dois := make([]string, 2)
	n := copy(dois, pedidos)
	fmt.Println(n, dois)
}
```

```output
[cha arroz sal] [cafe arroz sal]
2 [cha arroz]
```

```notes
10 = "Um array novo, com os mesmos elementos."
14 = "O `copy` diz quantos moveu."
```

## armadilha_dois_primeiros.go

{{quiz:c2-trap-1}}

# Maps

- Um map liga chaves a valores.
- Um map nil pode ser lido, não escrito.
- A ordem do `range` é aleatória.

## ideia.md

```md
# Maps
- Crie um map com `make(map[string]int)` ou com um literal. O valor zero é `nil`: ler é seguro, escrever dá panic.
- `v, ok := m[k]` separa uma chave ausente de um zero guardado. Sozinha, uma chave que falta dá o valor zero.
- `delete(m, k)` remove uma chave, e `clear(m)` remove todas.
- As chaves precisam ser comparáveis com `==`: números, strings, ponteiros, arrays e structs de campos comparáveis. Um slice, um map ou uma função não podem ser chave.
- A ordem do `range` sobre um map é aleatória de propósito. Para uma ordem fixa, percorra `slices.Sorted(maps.Keys(m))`.
- `fmt.Println` imprime o map ordenado por chave, o que pode esconder o problema.
- Veja a documentação do Go, "Go maps in action".
```

```notes
2 = "Um map declarado sem `make` é `nil`."
6 = "Nunca dependa da ordem que você viu hoje."
7 = "A impressão é ordenada, o laço não."
```

## basico_de_map.go

```go
package main

import (
	"fmt"
	"maps"
	"slices"
)

func main() {
	estoque := map[string]int{"corda": 3, "lampada": 0, "machado": 5}
	n, ok := estoque["lampada"]
	fmt.Println(n, ok)
	_, ok = estoque["mapa"]
	fmt.Println(ok)
	delete(estoque, "machado")
	for _, nome := range slices.Sorted(maps.Keys(estoque)) {
		fmt.Println(nome, estoque[nome])
	}
	clear(estoque)
	fmt.Println(len(estoque))
}
```

```output
0 true
false
corda 3
lampada 0
0
```

```notes
11 = "Zero guardado: `ok` é true."
13 = "Chave ausente: `ok` é false."
16 = "Chaves ordenadas dão a mesma ordem em toda execução."
19 = "O `clear` esvazia o map."
```

## map_nil.go

```go
package main

import "fmt"

func main() {
	var pontos map[string]int
	fmt.Println(pontos["ana"], len(pontos))
	pontos["ana"] = 10
}
```

```output
0 0
panic: assignment to entry in nil map

goroutine N [running]:
main.main()
	map_nil.go:8 +0x0
exit status 2
```

```notes
6 = "Declarado, nunca criado."
7 = "Ler é seguro."
8 = "Escrever dá panic."
```

## incidente_relatorio.log

{{quiz:c3-incident-1}}

## incidente_inicio.log

{{quiz:c3-incident-2}}

# Os pacotes slices e maps

- `slices` e `maps` substituem muitos laços.
- `Sort`, `Index`, `Contains`, `BinarySearch`, `Compact`.
- `maps.Clone` copia um map.

## ideia.md

```md
# Os pacotes slices e maps
- `slices.Sort(s)` ordena no lugar. `slices.Index(s, v)` dá a primeira posição, ou -1, e `slices.Contains(s, v)` responde sim ou não.
- `slices.BinarySearch(s, v)` exige um slice ordenado. Devolve uma posição e se `v` está lá.
- `slices.Compact(s)` remove só vizinhos repetidos, então ordene antes para tirar todas as repetições. Devolve um slice mais curto: guarde o resultado.
- `maps.Clone(m)` copia o próprio map. Valores que são slices ou ponteiros continuam compartilhados.
- `maps.Keys` e `maps.Values` alimentam o `slices.Sorted`.
- Veja a documentação do Go, "Robust generic functions on slices", e os pacotes `slices` e `maps`.
```

```notes
3 = "Num slice fora de ordem a resposta não é confiável."
4 = "Só vizinhos."
5 = "A cópia tem um nível de profundidade."
```

## ordenar_e_buscar.go

```go
package main

import (
	"fmt"
	"slices"
)

func main() {
	ids := []int{40, 10, 30, 10, 20}
	fmt.Println(slices.Index(ids, 30), slices.Contains(ids, 99))
	slices.Sort(ids)
	ids = slices.Compact(ids)
	fmt.Println(ids)
	pos, achou := slices.BinarySearch(ids, 30)
	fmt.Println(pos, achou)
}
```

```output
2 false
[10 20 30 40]
2 true
```

```notes
11 = "Ordena o slice no lugar."
12 = "Guarde o slice mais curto que volta."
14 = "Funciona porque o slice está ordenado."
```

## clonar_map.go

```go
package main

import (
	"fmt"
	"maps"
)

func main() {
	times := map[string][]string{"azul": {"ana"}}
	outro := maps.Clone(times)
	outro["verde"] = []string{"bia"}
	outro["azul"][0] = "zeca"
	fmt.Println(times)
	fmt.Println(outro)
}
```

```output
map[azul:[zeca]]
map[azul:[zeca] verde:[bia]]
```

```notes
11 = "Uma chave nova fica só na cópia."
12 = "O slice de dentro continua compartilhado."
```

# Extra: dentro do map

- Desde o Go 1.24, maps usam Swiss tables.
- Apagar chaves não encolhe um map.
- Para devolver memória, crie um map novo.

## ideia.md

```md
# Dentro do map
- Desde o Go 1.24 o map da linguagem é baseado em Swiss tables: as vagas ficam em grupos pequenos, e uma palavra compacta de controle deixa conferir várias de uma vez.
- Um map cresce conforme você acrescenta chaves.
- Ele não encolhe: depois de `delete` ou `clear`, a tabela mantém o tamanho e fica pronta para chaves novas.
- Para soltar a memória de um map que já foi enorme, crie um map novo, copie para ele o que sobrou e abandone o antigo.
- `make(map[K]V, n)` dimensiona o map de saída, quando você sabe `n`.
- Veja a documentação do Go, "Faster Go maps with Swiss Tables".
```

```notes
2 = "O Go 1.24 mudou o interior, não o jeito de usar."
4 = "O espaço fica guardado para depois."
5 = "A tabela antiga vai para o coletor de lixo."
```

## memoria_do_map.go

```go
package main

import (
	"fmt"
	"runtime"
)

func heapMB() uint64 {
	runtime.GC()
	var st runtime.MemStats
	runtime.ReadMemStats(&st)
	return st.HeapAlloc >> 20
}

func main() {
	vistos := make(map[int][64]byte)
	for i := range 100000 {
		vistos[i] = [64]byte{}
	}
	clear(vistos)
	fmt.Println("retido apos clear:", heapMB() > 4)
	runtime.KeepAlive(vistos)
	vistos = make(map[int][64]byte)
	fmt.Println("retido apos map novo:", heapMB() > 4)
	runtime.KeepAlive(vistos)
}
```

```output
retido apos clear: true
retido apos map novo: false
```

```notes
20 = "Nenhuma chave, mas a tabela continua lá."
22 = "Mantém o map antigo vivo até aqui."
23 = "A tabela antiga não tem mais usuários."
```

## incidente_memoria.log

{{quiz:c5-incident-1}}
