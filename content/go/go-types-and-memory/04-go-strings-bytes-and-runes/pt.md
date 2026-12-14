+++
title = "Strings, bytes e runas"
npc = "Mestre Rune Vidal"
hello = [
  "Ah, um viajante das palavras. Cuidado: o que parece uma letra na página pode ser dois bytes na memória.",
  "Aprenda o que uma string guarda de verdade, e você vai parar de cortar nomes ao meio.",
]
after = "Muito bem. Conte runas quando quiser dizer caracteres, corte só nas fronteiras de runa e monte strings longas com um Builder."

[techniques.count-runes-not-bytes]
name = "Conte runas, não bytes"
desc = "`len` conta bytes. Quando você quer dizer caracteres, conte runas com `utf8.RuneCountInString` ou percorra com `range`, e faça um limite de caracteres ser um limite de runas."

[techniques.cut-on-rune-boundaries]
name = "Corte nas fronteiras de runa"
desc = "Fatiar uma string por índice de byte pode partir ao meio um caractere de vários bytes. Converta para runas, ou use um auxiliar que respeite as fronteiras, antes de cortar um texto que alguém vai ler."

[techniques.build-with-strings-builder]
name = "Monte com strings.Builder"
desc = "Usar `+=` num laço copia a string inteira a cada volta. Junte os pedaços num `strings.Builder` e chame `String` uma vez no fim."
+++

# Uma string é feita de bytes

- Uma string é uma sequência de bytes só de leitura.
- `len` conta esses bytes, e indexar dá um byte.
- Você não pode mudar um byte dentro de uma string.

## ideia.md

```md
# Uma string é feita de bytes
- Uma string do Go é uma sequência imutável de bytes. Costuma guardar texto em UTF-8, mas a linguagem não exige.
- `len(s)` é o número de bytes, e `s[i]` é o byte na posição `i`, um número de 0 a 255.
- O texto `café` tem quatro caracteres, mas o `é` ocupa dois bytes em UTF-8, então `len` diz 5.
- `%x` imprime os bytes de uma string em hexadecimal, o que mostra o que está guardado de verdade.
- Atribuir a `s[i]` é erro de compilação: uma string não muda no lugar. Funções como `strings.ToUpper` devolvem uma string nova, então use o resultado.
- Veja o post do blog do Go sobre strings e as seções da especificação "String types" e "Conversions".
```

```notes
4 = "Quatro caracteres, cinco bytes."
5 = "Um jeito de olhar os bytes de verdade."
6 = "Um resultado descartado não muda nada."
```

## tamanho_bytes.go

```go
package main

import "fmt"

func main() {
	s := "café"
	fmt.Println(len(s), s[0], s[3])
	fmt.Printf("%x\n", s)
}
```

```output
5 99 195
636166c3a9
```

```notes
6 = "Uma string com um caractere de dois bytes."
7 = "`len` conta bytes, e `s[3]` é o primeiro byte do é."
8 = "A visão em hexadecimal dos cinco bytes."
```

## imutavel.go

```go
package main

import "fmt"

func main() {
	s := "go"
	s[0] = 'G'
	fmt.Println(s)
}
```

```output
# command-line-arguments
./imutavel.go:7:2: cannot assign to s[0] (neither addressable nor a map index expression)
```

```notes
7 = "Você não pode atribuir a um byte de uma string."
```

# Runas e UTF-8

- Uma runa é um ponto de código Unicode, guardado num int32.
- `range` numa string percorre runas, não bytes.
- Fatiar por índice de byte pode partir um caractere ao meio.

## ideia.md

```md
# Runas e UTF-8
- Uma `rune` é um ponto de código Unicode, um apelido de `int32`. `'é'` é uma runa, e `"é"` é uma string.
- `for i, r := range s` percorre as runas de `s`. `i` é a posição em bytes onde a runa começa, então pula mais de um para caracteres largos.
- `utf8.RuneCountInString(s)` conta caracteres, e `len([]rune(s))` também, mas monta um slice.
- `s[a:b]` fatia por posição em bytes. Se `a` ou `b` cai no meio de um caractere, o pedaço não é um texto válido.
- Para cortar por caracteres, converta para `[]rune`, corte e converta de volta.
- Veja a documentação de `unicode/utf8` e o post do blog do Go sobre strings.
```

```notes
3 = "O índice é onde cada runa começa, em bytes."
4 = "A função do pacote evita montar um slice."
5 = "Fatiar conta bytes, não caracteres."
```

## runas.go

```go
package main

import (
	"fmt"
	"unicode/utf8"
)

func main() {
	s := "café"
	fmt.Println(len(s), utf8.RuneCountInString(s), len([]rune(s)))
	for i, r := range s {
		fmt.Println(i, string(r), r)
	}
}
```

```output
5 4 4
0 c 99
1 a 97
2 f 102
3 é 233
```

```notes
10 = "Bytes, e depois runas contadas de dois jeitos."
11 = "`i` é o índice em bytes e `r` é a runa."
```

## cortar_texto.go

```go
package main

import "fmt"

func primeiros(s string, n int) string {
	r := []rune(s)
	if len(r) <= n {
		return s
	}
	return string(r[:n])
}

func main() {
	s := "São Paulo"
	fmt.Printf("%q\n", s[:2])
	fmt.Println(primeiros(s, 3))
}
```

```output
"S\xc3"
São
```

```notes
6 = "Converte para runas, e o corte conta caracteres."
15 = "Dois bytes caem no meio do ã."
16 = "Três caracteres, inteiros."
```

## armadilha_inicial.go

{{quiz:c2-trap-1}}

## incidente_nome_cortado.log

{{quiz:c2-incident-1}}

# Montando strings

- `[]byte(s)` e `string(b)` copiam os dados.
- `strings.Builder` acrescenta sem copiar o texto todo a cada vez.
- `bytes.Buffer` faz o mesmo para bytes, e também lê.

## ideia.md

```md
# Montando strings
- `[]byte(s)` cria um slice novo com uma cópia dos bytes, e `string(b)` cria uma string nova a partir de um slice. Mudar `b` depois não muda a string.
- `s += x` monta uma string nova com todos os bytes das duas partes. Num laço, a cópia soma até o quadrado do tamanho.
- Um `strings.Builder` mantém um buffer que cresce. `WriteString`, `WriteByte` e `WriteRune` acrescentam, e `String()` devolve o resultado sem uma cópia final.
- `fmt.Fprintf(&sb, ...)` escreve num Builder, pois um ponteiro para ele é um `io.Writer`.
- Um `bytes.Buffer` é a mesma ideia para bytes, e também pode ser lido de volta.
- Um Builder não deve ser copiado depois do primeiro uso. Mantenha-o como variável local ou atrás de um ponteiro.
- Veja a documentação de `strings.Builder` e `bytes.Buffer`.
```

```notes
2 = "Cada conversão aloca uma cópia."
3 = "O custo do `+=` cresce a cada volta."
4 = "Um buffer que cresce, uma string no fim."
7 = "Copiar um Builder já usado dá pânico."
```

## construtor.go

```go
package main

import (
	"fmt"
	"strings"
)

func main() {
	var sb strings.Builder
	for i := 0; i < 3; i++ {
		fmt.Fprintf(&sb, "n%d;", i)
	}
	fmt.Println(sb.String(), sb.Len())
}
```

```output
n0;n1;n2; 9
```

```notes
9 = "Um Builder zero já está pronto para usar."
11 = "`&sb` é um `io.Writer`."
13 = "`Len` é em bytes."
```

## converter.go

```go
package main

import (
	"bytes"
	"fmt"
)

func main() {
	s := "go"
	b := []byte(s)
	b[0] = 'G'
	var buf bytes.Buffer
	buf.Write(b)
	buf.WriteString("!")
	fmt.Println(s, string(b), buf.String())
}
```

```output
go Go Go!
```

```notes
10 = "Uma cópia dos bytes."
11 = "Muda a cópia, não `s`."
14 = "Um Buffer aceita bytes e strings."
```

## incidente_laco_concat.log

{{quiz:c3-incident-1}}

# O pacote strings

- `Split` e `Fields` cortam o texto de jeitos diferentes.
- `Cut` divide uma vez em torno de um separador.
- Comparar texto pede mais cuidado do que `==`.

## ideia.md

```md
# O pacote strings
- `strings.Split(s, ",")` corta em toda vírgula e mantém os pedaços vazios. `strings.Fields(s)` corta em torno de sequências de espaço e descarta os vazios.
- `strings.Cut(s, "=")` divide em torno do primeiro separador e diz também se o achou. `strings.CutLast` faz o mesmo em torno do último, a partir do Go 1.27.
- `strings.TrimSpace` tira o espaço das duas pontas.
- `==` compara bytes. `strings.EqualFold` ignora a caixa numa comparação de texto.
- `strings.NewReplacer` faz várias trocas numa só passada.
- Veja a documentação do pacote `strings`.
```

```notes
2 = "Pedaços vazios sobrevivem no `Split`."
3 = "Pede o Go 1.27 para a forma do último separador."
5 = "Use para nomes e e-mails."
```

## dividir_campos.go

```go
package main

import (
	"fmt"
	"strings"
)

func main() {
	linha := "  ana,  bo ,cy  "
	fmt.Printf("%q\n", strings.Split(linha, ","))
	fmt.Printf("%q\n", strings.Fields(linha))
	chave, resto, achou := strings.Cut("chave=valor=mais", "=")
	fmt.Println(chave, resto, achou)
	fmt.Println(strings.EqualFold("Go", "GO"), strings.TrimSpace(" x "))
}
```

```output
["  ana" "  bo " "cy  "]
["ana," "bo" ",cy"]
chave valor=mais true
true x
```

```notes
10 = "Corta em toda vírgula."
11 = "Corta em torno do espaço, então as vírgulas ficam."
12 = "Corta uma vez, no primeiro `=`."
14 = "Uma comparação que ignora a caixa."
```

## substituidor.go

```go
package main

import (
	"fmt"
	"strings"
)

func main() {
	r := strings.NewReplacer("<", "&lt;", ">", "&gt;")
	fmt.Println(r.Replace("<b>go</b>"))
	pasta, arquivo, ok := strings.CutLast("a/b/c.txt", "/")
	fmt.Println(pasta, arquivo, ok)
}
```

```output
&lt;b&gt;go&lt;/b&gt;
a/b c.txt true
```

```notes
9 = "Pares de texto velho e novo, aplicados numa passada."
11 = "Divide na última barra (Go 1.27)."
```

## incidente_login_caixa.log

{{quiz:c4-incident-1}}

# Extra: texto inválido e classes Unicode

- Uma string pode guardar bytes que não são UTF-8 válido.
- `range` mostra cada byte ruim como U+FFFD.
- O pacote `unicode` classifica runas.

## ideia.md

```md
# Texto inválido e classes Unicode
- Texto vindo de arquivos, redes ou sistemas antigos pode ter bytes que não são UTF-8 válido. `utf8.ValidString` avisa.
- `range` numa string entrega o caractere de substituição U+FFFD, número 65533, para cada byte ruim, e avança um byte.
- `strings.ToValidUTF8` troca cada sequência de bytes ruins por uma string à sua escolha.
- O pacote `unicode` tem `IsLetter`, `IsDigit`, `IsUpper` e mais, e eles trabalham com runas, então cobrem mais do que ASCII.
- `strings.ToUpper` e `ToLower` também seguem o Unicode, e `é` vira `É`.
- Duas grafias do mesmo texto visível podem diferir, como `é` numa runa ou como `e` mais um acento. O módulo `golang.org/x/text/unicode/norm` normaliza as duas, e é um download à parte.
```

```notes
3 = "Cada byte ruim vira uma runa de substituição."
5 = "As classes trabalham com runas, não bytes."
6 = "A troca de caixa conhece o Unicode."
```

## invalido.go

```go
package main

import (
	"fmt"
	"strings"
	"unicode/utf8"
)

func main() {
	s := "a\xffb"
	fmt.Println(utf8.ValidString(s), len(s))
	for i, r := range s {
		fmt.Println(i, r)
	}
	fmt.Println(strings.ToValidUTF8(s, "?"))
}
```

```output
false 3
0 97
1 65533
2 98
a?b
```

```notes
10 = "`\\xff` é um byte que nunca é UTF-8 válido."
12 = "O byte ruim aparece como 65533."
15 = "Troca o byte ruim por uma interrogação."
```

## classes_unicode.go

```go
package main

import (
	"fmt"
	"strings"
	"unicode"
)

func main() {
	for _, r := range "a1 Z!" {
		fmt.Println(string(r), unicode.IsLetter(r), unicode.IsDigit(r), unicode.IsUpper(r))
	}
	fmt.Println(strings.ToUpper("café"))
}
```

```output
a true false false
1 false true false
  false false false
Z true false true
! false false false
CAFÉ
```

```notes
11 = "Três perguntas feitas a cada runa."
13 = "A troca de caixa alcança o é."
```
