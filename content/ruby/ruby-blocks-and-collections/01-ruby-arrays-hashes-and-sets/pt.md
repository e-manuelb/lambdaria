+++
title = "Arrays, hashes e sets"
npc = "Mestra Dalia Gaveta"
hello = [
  "Três gavetas: uma guarda a ordem, outra guarda nomes, a terceira só pergunta quem está dentro.",
  "Escolha a certa e metade dos bugs nem nasce.",
]
after = "Bem arrumado. Dê a cada chave a sua lista, exija o que precisa existir e use `Set` quando a pergunta for de pertencimento."

[techniques.block-for-mutable-hash-defaults]
name = "Um block para o padrão mutável de um hash"
desc = "Quando cada chave ausente precisa da sua própria lista ou hash, monte-a num block e guarde-a ali."

[techniques.fetch-and-dig-to-read-hashes]
name = "Ler hashes com `fetch` e `dig`"
desc = "`fetch` diz o que acontece quando a chave falta. `dig` percorre dados aninhados e para no `nil`."

[techniques.set-for-membership-tests]
name = "Um `Set` para pertencimento"
desc = "Quando a pergunta é se algo está no grupo, um `Set` responde sem percorrer o grupo todo."
+++

# Arrays

- Um array guarda itens em ordem.
- Os índices começam em 0 e podem ser negativos.
- As duas pontas crescem e encolhem.

## ideia.md

```md
# Arrays
- `[1, 2]` escreve um array. `%w[sal corda]` escreve um array de palavras.
- `a[0]` é o primeiro item e `a[-1]` é o último. Fora do array vem `nil`.
- `a[1..2]` pega um intervalo de posições. `a[1, 2]` pega um começo e um tamanho.
- `push` ou `<<` acrescenta no fim e `pop` tira dali. `unshift` acrescenta na frente e `shift` tira dali.
- `compact` descarta os `nil`. `flatten` abre arrays aninhados em qualquer profundidade; `flatten(1)` abre um nível só. Os dois montam um array novo.
- Veja a documentação do Ruby, "Array".
```

## fatias.rb

```ruby
carga = %w[sal corda breu cera]
p carga[0]
p carga[-1]
p carga[1..2]
p carga[1, 3]
p carga.first(2)
p carga.last(2)
p carga[9]
```

```output
"sal"
"cera"
["corda", "breu"]
["corda", "breu", "cera"]
["sal", "corda"]
["breu", "cera"]
nil
```

```notes
4 = "Posições de 1 a 2."
5 = "Começa em 1 e pega 3."
8 = "Fora do array: `nil`."
```

## pontas.rb

```ruby
fila = ["Bia"]
fila.push("Caio")
fila.unshift("Ada")
p fila
p fila.shift
p fila.pop
p fila

caixas = [1, nil, [2, [3]]]
p caixas.compact
p caixas.flatten
p caixas.flatten(1)
```

```output
["Ada", "Bia", "Caio"]
"Ada"
"Caio"
["Bia"]
[1, [2, [3]]]
[1, nil, 2, 3]
[1, nil, 2, [3]]
```

```notes
5 = "Tira da frente."
6 = "Tira do fim."
12 = "Abre só o primeiro nível."
```

## incidente-lotes.log

{{quiz:c1-incident-1}}

# Hashes

- Um hash liga chaves a valores.
- Ele lembra a ordem de inserção.
- Chave símbolo e chave texto diferem.

## ideia.md

```md
# Hashes
- `{ "vela" => 30 }` tem chave de texto. `{ vela: 30 }` tem chave de símbolo, `:vela`. Uma nunca acha a outra.
- As chaves saem na ordem em que entraram pela primeira vez.
- `h.fetch(chave, outro)` devolve `outro` quando a chave falta. Com um block, ele só roda nesse caso, recebe a chave e dá o resultado. Nenhum dos dois guarda nada.
- `h.dig(:a, :b)` percorre dados aninhados e devolve `nil` assim que um passo falta.
- `transform_values` monta um hash novo com as mesmas chaves. `to_h` com um block monta pares novos, e `merge` junta dois hashes: em chaves iguais, vence o argumento.
- Veja a documentação do Ruby, "Hash".
```

## chaves.rb

```ruby
passagens = { meia: 3 }
passagens[:inteira] = 6
p passagens
p passagens[:meia]
p passagens["meia"]
p passagens.fetch(:idoso) { "sem tarifa de #{it}" }
p(passagens.transform_values { it * 10 })
p(passagens.to_h { |tipo, valor| [tipo.to_s, valor] })
p passagens.merge({ inteira: 7 })
```

```output
{meia: 3, inteira: 6}
3
nil
"sem tarifa de idoso"
{meia: 30, inteira: 60}
{"meia" => 3, "inteira" => 6}
{meia: 3, inteira: 7}
```

```notes
5 = "Um texto não acha a chave símbolo."
6 = "O block roda porque a chave falta."
9 = "O hash passado ao `merge` vence."
```

## aninhado.rb

```ruby
porto = { cais: { norte: { fundo: 4 } } }
p porto.dig(:cais, :norte, :fundo)
p porto.dig(:cais, :sul, :fundo)
p porto[:cais][:norte]
```

```output
4
nil
{fundo: 4}
```

```notes
3 = "`sul` não existe, e o caminho para com `nil`."
```

## incidente-totais.log

{{quiz:c2-incident-1}}

# Valores padrão

- `Hash.new(0)` responde 0 a uma chave nova.
- Um objeto padrão é dividido por todas as chaves.
- Um block pode criar e guardar um novo.

## ideia.md

```md
# Valores padrão
- `Hash.new(0)` responde `0` a uma chave ausente. `conta[k] += 1` guarda então um número novo em `k`, o que serve para contadores.
- `Hash.new([])` responde o mesmo array para toda chave ausente. `<<` muda esse único array e não guarda chave alguma.
- `Hash.new { |hash, chave| hash[chave] = [] }` roda o block a cada chave ausente: um array novo, guardado nessa chave.
- A forma com block vale para todo valor que pode mudar: arrays, hashes e textos.
- Veja a documentação do Ruby, "Hash".
```

## padroes.rb

```ruby
soma = Hash.new(0)
soma["remo"] += 1
soma["remo"] += 1
p soma

vazio = []
comum = Hash.new(vazio)
comum[:ada] << "remo"
p comum[:bia]
p comum

separado = Hash.new { |hash, chave| hash[chave] = [] }
separado[:ada] << "remo"
p separado[:bia]
p separado
```

```output
{"remo" => 2}
["remo"]
{}
[]
{ada: ["remo"], bia: []}
```

```notes
8 = "Muda o próprio array padrão."
9 = "`bia` enxerga o que entrou para `ada`."
12 = "Um array novo por chave."
```

## armadilha-contas.rb

{{quiz:c3-trap-1}}

## incidente-carrinhos.log

{{quiz:c3-incident-1}}

# Sets

- Um `Set` guarda cada elemento uma vez.
- Ele responde depressa se algo está dentro.
- Elementos são comparados por `eql?` e `hash`.

## ideia.md

```md
# Sets
- `Set[1, 2]` lista os elementos. `lista.to_set` monta um set a partir de um array. No Ruby 4.0, `Set` já vem embutido.
- `<<` e `add` inserem; um elemento que já está lá não entra de novo.
- `include?` num array compara item por item. Um `Set` usa `hash` para pular ao lugar certo e `eql?` para confirmar, e o custo não cresce com o tamanho.
- Os elementos precisam responder `eql?` e `hash` de forma coerente, como no capítulo de classes.
- Veja a documentação do Ruby, "Set".
- Compare com Rust: o Lambdaria guarda um mapa e um conjunto ordenados em `crates/shared/src/progress.rs`.
```

## membros.rb

```ruby
selos = Set["azul", "verde"]
selos << "azul"
selos.add("ouro")
p selos
p selos.size
p selos.include?("verde")
letras = %w[a b a]
p letras.to_set
```

```output
Set["azul", "verde", "ouro"]
3
true
Set["a", "b"]
```

```notes
2 = "Já está lá: nada muda."
8 = "As repetições somem."
```

## contagem.rb

```ruby
class Etiqueta
  attr_reader :id

  @checagens = 0

  class << self
    attr_accessor :checagens
  end

  def initialize(id) = @id = id

  def ==(other)
    Etiqueta.checagens += 1
    id == other.id
  end
  alias eql? ==

  def hash = id.hash
end

etiquetas = (1..1000).map { Etiqueta.new(it) }
buscada = Etiqueta.new(1000)

etiquetas.include?(buscada)
p Etiqueta.checagens

grupo = etiquetas.to_set
Etiqueta.checagens = 0
grupo.include?(buscada)
p Etiqueta.checagens
```

```output
1000
1
```

```notes
16 = "`eql?` também conta as comparações."
24 = "O array anda item por item."
29 = "O set compara um item só."
```

## incidente-bloqueio.log

{{quiz:c4-incident-1}}

# Extra: coleções compartilhadas e congeladas

- Uma constante ainda muda por dentro.
- `Array.new(3, x)` repete um objeto.

## ideia.md

```md
# Coleções compartilhadas e congeladas
- Uma constante fixa o nome, não o objeto. Use `freeze` na coleção que ninguém deve mudar.
- `map` e `+` num array congelado devolvem arrays novos, que não são congelados.
- `Array.new(3, [])` põe um mesmo array em três lugares. `Array.new(3) { [] }` cria três.
- Veja a documentação do Ruby, "Array".
```

## compartilhado.rb

```ruby
juntos = Array.new(3, [])
juntos[0] << "x"
p juntos

separados = Array.new(3) { [] }
separados[0] << "x"
p separados

CAIS = %w[norte sul].freeze
p CAIS.frozen?
p CAIS.map(&:upcase).frozen?
```

```output
[["x"], ["x"], ["x"]]
[["x"], [], []]
true
false
```

```notes
2 = "Um array só, visto três vezes."
5 = "O block roda uma vez por lugar."
```
