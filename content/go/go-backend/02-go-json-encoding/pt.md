+++
title = "JSON com encoding/json"
npc = "Mestra Delfina Envelope"
hello = [
  "Tudo que viaja pelo cabo chega como texto. Meu ofício é abrir o envelope e conferir o que veio dentro.",
  "Um campo a mais ou a menos parece pouco, até o dia em que custa caro.",
]
after = "Selo conferido. Você sabe o que sai no JSON, o que é recusado na entrada e o que mudou na versão 2."

[techniques.reject-unknown-json-fields]
name = "Recusar campos JSON desconhecidos"
desc = "Use `DisallowUnknownFields` no `Decoder`: um nome errado vira erro 400 em vez de ser ignorado."

[techniques.omitzero-for-optional-fields]
name = "`omitzero` para campos opcionais"
desc = "`omitzero` omite o valor zero do tipo, inclusive structs como `time.Time`, que `omitempty` deixa passar."
+++

# Marshal e Unmarshal

- Só campos exportados.
- Tags dão o nome no JSON.
- `omitzero` trata structs.

## ideia.md

```md
# Marshal e Unmarshal
- `json.Marshal(v)` devolve bytes; `json.Unmarshal(b, &v)` preenche um ponteiro.
- Só campos exportados, os que começam com maiúscula, entram no JSON.
- A tag `json:"nome"` troca o nome no JSON; `json:"-"` exclui o campo.
- `omitempty` omite `false`, `0`, `""`, ponteiro nil e coleção vazia, mas não uma struct.
- `omitzero` omite o valor zero do tipo, até um `time.Time` zerado.
- Veja o post "JSON and Go".
```

```notes
3 = "A maiúscula é a regra de visibilidade do Go."
5 = "Uma struct nunca é vazia para `omitempty`."
```

## pedido_json.go

```go
package main

import (
	"encoding/json"
	"fmt"
)

type Pedido struct {
	ID    int      `json:"id"`
	Itens []string `json:"itens"`
	nota  string
	Senha string `json:"-"`
}

func main() {
	b, err := json.Marshal(Pedido{ID: 7, Itens: []string{"café"}, nota: "x", Senha: "s"})
	fmt.Println(string(b), err)

	var p Pedido
	err = json.Unmarshal([]byte(`{"id":9,"itens":["pão"]}`), &p)
	fmt.Println(p.ID, p.Itens, err)
}
```

```output
{"id":7,"itens":["café"]} <nil>
9 [pão] <nil>
```

```notes
11 = "Minúsculo: o pacote `json` não enxerga."
12 = "Nunca sai no JSON."
20 = "O `&` é obrigatório."
```

## omitir.go

```go
package main

import (
	"encoding/json"
	"fmt"
	"time"
)

type Entrega struct {
	Vazio  time.Time `json:"vazio,omitempty"`
	Zerado time.Time `json:"zerado,omitzero"`
	Nota   string    `json:"nota,omitempty"`
}

func main() {
	b, _ := json.Marshal(Entrega{})
	fmt.Println(string(b))
}
```

```output
{"vazio":"0001-01-01T00:00:00Z"}
```

```notes
10 = "`time.Time` é struct: `omitempty` não omite."
11 = "Aqui o valor zero some."
```

## armadilha_json.go

{{quiz:c1-trap-1}}

## incidente_datas.log

{{quiz:c1-incident-1}}

# Decodificar pedidos

- `Decoder` lê direto do corpo.
- Campos desconhecidos passam.
- Número em `any` vira `float64`.

## ideia.md

```md
# Decodificar pedidos
- `json.NewDecoder(r.Body).Decode(&v)` lê do fluxo um valor JSON para `v`.
- Por padrão, um campo desconhecido é ignorado e um campo ausente fica no valor zero.
- `dec.DisallowUnknownFields()` faz o nome errado virar erro.
- Sem maiúsculas exatas também casa: `Nome` aceita `"NOME"`.
- Ao decodificar em `any`, todo número vira `float64`, que guarda inteiros exatos só até 2^53.
- `dec.UseNumber()` mantém o texto em `json.Number`.
- Ausente, zero e `null` parecem iguais; um ponteiro os separa do zero.
```

```notes
3 = "É aqui que um erro de digitação passa batido."
6 = "2^53 é cerca de nove quatrilhões."
```

## ler_corpo.go

```go
package main

import (
	"encoding/json"
	"fmt"
	"strings"
)

type Conta struct {
	Nome  string `json:"nome"`
	Idade *int   `json:"idade"`
}

func ler(corpo string, rigoroso bool) {
	dec := json.NewDecoder(strings.NewReader(corpo))
	if rigoroso {
		dec.DisallowUnknownFields()
	}
	var c Conta
	err := dec.Decode(&c)
	fmt.Println(c.Nome, c.Idade != nil, err)
}

func main() {
	ler(`{"nome":"Rui","idad":30}`, false)
	ler(`{"nome":"Rui","idad":30}`, true)
}
```

```output
Rui false <nil>
Rui false json: unknown field "idad"
```

```notes
11 = "Ponteiro: nil quer dizer ausente."
17 = "Sem isto, o nome errado é ignorado."
```

## numeros.go

```go
package main

import (
	"encoding/json"
	"fmt"
	"strings"
)

func main() {
	const corpo = `{"id":9007199254740993}`

	var a map[string]any
	json.Unmarshal([]byte(corpo), &a)
	fmt.Printf("%T %.0f\n", a["id"], a["id"])

	dec := json.NewDecoder(strings.NewReader(corpo))
	dec.UseNumber()
	var b map[string]any
	dec.Decode(&b)
	fmt.Printf("%T %v\n", b["id"], b["id"])
}
```

```output
float64 9007199254740992
json.Number 9007199254740993
```

```notes
10 = "Um a mais que 2^53."
14 = "O último dígito se perde."
```

## incidente_campo.log

{{quiz:c2-incident-1}}

## incidente_id.log

{{quiz:c2-incident-2}}

# Formato próprio

- `MarshalJSON` escolhe o texto.
- `type` diz qual é a mensagem.
- `RawMessage` adia a leitura.

## ideia.md

```md
# Formato próprio
- Um tipo que implementa `MarshalJSON() ([]byte, error)` escolhe o próprio JSON.
- `UnmarshalJSON([]byte) error` faz o caminho de volta e precisa de receptor ponteiro (interface `json.Unmarshaler`).
- Para uma união de mensagens, ponha um campo `type` e o resto em `json.RawMessage`.
- Primeiro leia o `type`, depois decodifique o miolo no tipo certo.
- Um `type` desconhecido é um erro, não um valor vazio.
- A mesma ideia no Rust do Lambdaria: o envelope versionado em `crates/shared/src/protocol.rs`.
```

```notes
3 = "Com receptor de valor, a mudança se perde."
4 = "`RawMessage` guarda os bytes sem interpretar."
```

## mensagem.go

```go
package main

import (
	"encoding/json"
	"fmt"
)

type Envelope struct {
	Type string          `json:"type"`
	Data json.RawMessage `json:"data"`
}

type Fala struct {
	Texto string `json:"texto"`
}

func abrir(b []byte) (string, error) {
	var e Envelope
	if err := json.Unmarshal(b, &e); err != nil {
		return "", err
	}
	switch e.Type {
	case "fala":
		var f Fala
		err := json.Unmarshal(e.Data, &f)
		return f.Texto, err
	default:
		return "", fmt.Errorf("tipo desconhecido %q", e.Type)
	}
}

func main() {
	fmt.Println(abrir([]byte(`{"type":"fala","data":{"texto":"olá"}}`)))
	fmt.Println(abrir([]byte(`{"type":"voo","data":{}}`)))
}
```

```output
olá <nil>
 tipo desconhecido "voo"
```

```notes
10 = "Os bytes ficam guardados para depois."
22 = "A etiqueta decide o tipo."
```

# encoding/json no Go 1.27

- `json` roda sobre o v2.
- `json/v2` é mais rígido.
- Textos de erro podem mudar.

## ideia.md

```md
# encoding/json no Go 1.27
- No Go 1.27, `encoding/json` usa a implementação do `json/v2` por baixo, mantendo o comportamento antigo.
- Os textos de erro podem mudar, então não compare mensagens em testes.
- O pacote novo `encoding/json/v2` tem outros padrões.
- Ele recusa nomes repetidos no mesmo objeto; o `json` antigo fica com o último.
- Ele recusa UTF-8 inválido; o antigo troca pelo caractere de substituição.
- Um nome de campo só casa com maiúsculas e minúsculas idênticas.
- Veja "Go 1.27 Release Notes".
```

```notes
2 = "Mesmo comportamento, motor novo."
4 = "Duas leituras diferentes do mesmo corpo são um risco."
```

## duplicados.go

```go
package main

import (
	"encoding/json"
	jsonv2 "encoding/json/v2"
	"fmt"
)

type Saque struct {
	Valor int `json:"valor"`
}

func main() {
	b := []byte(`{"valor":10,"valor":9000}`)

	var a, c Saque
	errA := json.Unmarshal(b, &a)
	errC := jsonv2.Unmarshal(b, &c)
	fmt.Println("v1:", a.Valor, errA == nil)
	fmt.Println("v2:", c.Valor, errC == nil)
}
```

```output
v1: 9000 true
v2: 10 false
```

```notes
18 = "O v2 devolve erro aqui."
19 = "O antigo ficou com o último valor."
```

## utf8_invalido.go

```go
package main

import (
	"encoding/json"
	jsonv2 "encoding/json/v2"
	"fmt"
)

func main() {
	b := []byte("\"a\xffb\"")

	var a, c string
	errA := json.Unmarshal(b, &a)
	errC := jsonv2.Unmarshal(b, &c)
	fmt.Printf("v1: %q %v\n", a, errA == nil)
	fmt.Printf("v2: %q %v\n", c, errC == nil)
}
```

```output
v1: "a�b" true
v2: "" false
```

```notes
10 = "O byte `0xff` não é UTF-8 válido."
```

# Extra: validar e versionar

- Decodificar não valida.
- Campos novos são opcionais.
- Um `v` diz a versão.

## ideia.md

```md
# Extra: validar e versionar
- Um JSON bem formado ainda pode ter valor fora da regra: valide depois de decodificar.
- Junte os problemas num erro e responda 422 com eles.
- Para mudar o formato sem quebrar clientes antigos, só acrescente campos opcionais.
- Um campo de versão deixa o servidor tratar formatos antigos.
- Cliente antigo que ignora campos novos aguenta a evolução; o servidor rígido não.
```

## validar.go

```go
package main

import (
	"errors"
	"fmt"
)

type Reserva struct {
	Sala    string
	Pessoas int
}

func (r Reserva) Validar() error {
	var erros []error
	if r.Sala == "" {
		erros = append(erros, errors.New("sala obrigatória"))
	}
	if r.Pessoas < 1 {
		erros = append(erros, errors.New("pessoas deve ser ao menos 1"))
	}
	return errors.Join(erros...)
}

func main() {
	fmt.Println(Reserva{}.Validar())
	fmt.Println(Reserva{Sala: "A", Pessoas: 2}.Validar())
}
```

```output
sala obrigatória
pessoas deve ser ao menos 1
<nil>
```

```notes
21 = "Sem problemas, `Join` devolve nil."
```

## versoes.go

```go
package main

import (
	"encoding/json"
	"fmt"
)

type Aviso struct {
	V     int    `json:"v"`
	Texto string `json:"texto"`
	Cor   string `json:"cor,omitzero"`
}

func main() {
	var antigo Aviso
	json.Unmarshal([]byte(`{"v":1,"texto":"oi"}`), &antigo)
	b, _ := json.Marshal(antigo)
	fmt.Println(antigo.V, string(b))
}
```

```output
1 {"v":1,"texto":"oi"}
```

```notes
11 = "Campo novo da versão 2: opcional."
```
