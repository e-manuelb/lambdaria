+++
title = "Fluxo de controle e pattern matching"
npc = "Mestre Teo Encruzilhada"
hello = [
  "Todo cais se bifurca em algum ponto. Escolha o caminho pelo valor, ou pelo formato.",
  "Vamos ramificar, repetir e desmontar dados com `case`/`in`.",
]
after = "Boa rota. Case o formato que você espera, fixe o que já sabe e não deixe chave obrigatória passar como `nil`."

[techniques.case-in-to-match-a-hash-shape]
name = "`case`/`in` em vez de `if` aninhado num hash"
desc = "Um padrão declara chaves, tipos e valores num lugar só e dá nome às partes de que você precisa. O que não encaixa vai para o `else`."

[techniques.pin-existing-value-in-a-pattern]
name = "Fixe a variável com `^`"
desc = "Um nome solto num padrão recebe um valor. Para comparar com o que a variável já guarda, escreva `^nome`."

[techniques.fetch-when-a-key-must-exist]
name = "`fetch` quando a chave tem de existir"
desc = "Sem valor padrão, `hash[chave]` responde `nil` para uma chave que falta e o programa segue. `hash.fetch(chave)` levanta `KeyError` ali mesmo."
+++

# Escolhendo o caminho

- `if` e `unless` testam uma condição.
- `case`/`when` compara com `===`.
- Os dois devolvem um valor.

## ideia.md

```md
# Escolhendo o caminho
- `if ... elsif ... else ... end` roda o primeiro ramo cuja condição é verdadeira. `unless` é o inverso do `if`.
- Um modificador vai depois do comando: `puts "atrasado" if demorou`. Guarde para linhas curtas.
- `case valor` com `when x` pergunta `x === valor`. Uma classe casa com suas instâncias, um intervalo com o que está dentro dele e uma expressão regular (padrão de texto entre barras) com o texto que se encaixa.
- `if` e `case` são expressões: o valor deles pode ser guardado.
- Sem ramo que case e sem `else`, o `case`/`when` dá `nil` e nada falha.
- Veja a documentação do Ruby, "Control Expressions".
```

## condicoes.rb

```ruby
def estado(vento)
  if vento > 40
    "fechado"
  elsif vento > 25
    "cuidado"
  else
    "aberto"
  end
end

puts estado(32)
puts "lanternas apagadas" unless estado(32) == "cuidado"
puts "rizar as velas" if estado(32) == "cuidado"
```

```output
cuidado
rizar as velas
```

```notes
2 = "O valor do `if` inteiro é o resultado do método."
12 = "Condição verdadeira: o `unless` pula."
```

## escolher.rb

```ruby
def descrever(valor)
  case valor
  when Integer then "um numero"
  when 1.5..9.5 then "um decimal pequeno"
  when /^A/ then "comeca com A"
  when String then "algum texto"
  end
end

p descrever(4)
p descrever(2.5)
p descrever("Ada")
p descrever("remo")
p descrever(:remo)
```

```output
"um numero"
"um decimal pequeno"
"comeca com A"
"algum texto"
nil
```

```notes
3 = "`Integer === 4` é verdadeiro."
5 = "`^` numa expressão regular é o começo da linha."
14 = "Nada casa e não há `else`."
```

## incidente-cancela.log

{{quiz:c1-incident-1}}

# Repetindo

- `while` e `until` seguem uma condição.
- `loop` roda até um `break`.
- `next` pula para a próxima volta.

## ideia.md

```md
# Repetindo
- `while condicao` ... `end` repete enquanto ela é verdadeira; `until`, enquanto é falsa. Depois de um comando, como modificadores, eles repetem esse comando.
- `loop do ... end` repete sem parar. `break` sai, e `break valor` dá um resultado ao laço.
- `next` abandona a volta atual e começa a seguinte.
- `1..5` é um intervalo que inclui o 5; `1...5` deixa o 5 de fora. `1..` não tem fim.
- Em Ruby se repete mais com iteradores como `each` e `times` do que com `while`. A terceira ilha trata deles.
- Veja a documentação do Ruby, "Control Expressions" e "Range".
```

## lacos.rb

```ruby
mare = 0
while mare < 6
  mare += 2
  puts "mare #{mare}"
end
tentativas = 0
achado = loop do
  tentativas += 1
  next if tentativas.odd?

  break tentativas * 10 if tentativas >= 4
end
p achado
```

```output
mare 2
mare 4
mare 6
40
```

```notes
9 = "Voltas ímpares param aqui."
11 = "`break` com valor: ele vira `achado`."
```

## faixas.rb

```ruby
p (1..5).to_a
p (1...5).to_a
(1..).each do |numero|
  break if numero > 3

  puts "boia #{numero}"
end
```

```output
[1, 2, 3, 4, 5]
[1, 2, 3, 4]
boia 1
boia 2
boia 3
```

```notes
2 = "Três pontos: o fim fica de fora."
3 = "Um intervalo sem fim precisa de uma saída."
```

# Casando formatos

- `case`/`in` olha o formato dos dados.
- Um nome no padrão recebe um valor.
- Sem casar e sem `else`, levanta erro.

## ideia.md

```md
# Casando formatos
- `in [a, b]` casa um array de dois; `in [primeiro, *resto]` pega os demais; `in [*, "x", *]` (padrão de busca) procura um item em qualquer posição.
- `in { tipo: "caixa", peso: Integer }` casa um hash com essas chaves e valores; outras chaves são permitidas.
- `peso:` sozinho liga o valor a uma variável `peso`. `=> nome` liga a parte que o padrão casou.
- Um nome solto sempre casa e recebe o valor. `^nome` (o pin) compara com a variável.
- `in padrao if condicao` acrescenta uma guarda.
- Sem `in` que case e sem `else`, é levantado `NoMatchingPatternError`. O `case`/`when` só daria `nil`.
- Veja a documentação do Ruby, "Pattern matching".
```

## padroes.rb

```ruby
def separar(item)
  case item
  in { tipo: "caixa", peso: Integer => quilos } if quilos > 50
    "caixa pesada, #{quilos} kg"
  in { tipo: "caixa" }
    "caixa"
  in [primeiro, *resto]
    "lista iniciada por #{primeiro}, mais #{resto.size}"
  else
    "desconhecido"
  end
end

puts separar({ tipo: "caixa", peso: 80, cor: "vermelha" })
puts separar({ tipo: "caixa", peso: 12 })
puts separar([7, 8, 9])
puts separar(3)
carga = ["vela", "sinalizador", 2]
case carga
in [*, "sinalizador", *] then puts "sinalizador achado"
end
```

```output
caixa pesada, 80 kg
caixa
lista iniciada por 7, mais 2
desconhecido
sinalizador achado
```

```notes
3 = "Tipo, nome e guarda numa linha."
7 = "Cabeça e cauda de um array."
20 = "Padrão de busca: em qualquer posição."
```

## fixar.rb

```ruby
casa = "norte"
porto = "sul"
case porto
in casa
  puts "ligado: #{casa}"
end

casa = "norte"
case porto
in ^casa
  puts "porto de casa"
else
  puts "longe de #{casa}"
end
```

```output
ligado: sul
longe de norte
```

```notes
4 = "Nome solto: casa com qualquer coisa e fica com ela."
10 = "O pin compara com `\"norte\"`."
```

## sem_padrao.rb

```ruby
sinal = { cor: "roxo" }
case sinal
in { cor: "verde" }
  puts "siga"
in { cor: "vermelho" }
  puts "pare"
end
```

```output
sem_padrao.rb:2:in '<main>': {cor: "roxo"} (NoMatchingPatternError)
```

```notes
2 = "Nenhum ramo serve e não há `else`."
```

## incidente-caixa.log

{{quiz:c3-incident-1}}

# Padrões de uma linha e chaves obrigatórias

- `=>` desmonta os dados ou falha.
- `in` responde verdadeiro ou falso.
- `fetch` recusa chave que falta.

## ideia.md

```md
# Padrões de uma linha e chaves obrigatórias
- `dados => { nome: }` tira o valor para `nome`; se o formato não encaixar, levanta erro. Chave que falta levanta `NoMatchingPatternKeyError`.
- `dados in { nome: String }` só responde `true` ou `false`.
- Padrões de hash usam chaves que são símbolos. Para ler um texto JSON assim, use `JSON.parse(texto, symbolize_names: true)`.
- Num hash sem valor padrão, `hash[chave]` dá `nil` para chave que falta. `hash.fetch(chave)` levanta `KeyError`; `fetch(chave, outro)` dá `outro`.
- Desde o Ruby 4.0, uma linha que começa com `&&` ou `||` continua a linha de cima.
- Veja a documentação do Ruby, "Pattern matching" e "Hash".
```

## uma_linha.rb

```ruby
require "json"

texto = '{"barco":"Gaivota","tripulacao":["Ada","Bia"]}'
dados = JSON.parse(texto, symbolize_names: true)
dados => { barco:, tripulacao: [capitao, *] }
puts "#{barco}, comando: #{capitao}"
puts "dois a bordo" if dados in { tripulacao: [_, _] }
pronto = !barco.empty?
  && !capitao.empty?
p pronto
```

```output
Gaivota, comando: Ada
dois a bordo
true
```

```notes
5 = "Desmonta, ou levanta erro se o formato estiver errado."
7 = "Dois itens em `tripulacao`; `_` ignora um valor."
9 = "O `&&` no começo continua a linha 8."
```

## chaves_obrigatorias.rb

```ruby
tarifas = { adulto: 12, crianca: 6 }
p tarifas[:idoso]
p tarifas.fetch(:idoso, 9)
p tarifas.fetch(:crianca)
p tarifas.fetch(:idoso)
```

```output
nil
9
6
chaves_obrigatorias.rb:5:in 'Hash#fetch': key not found: :idoso (KeyError)
	from chaves_obrigatorias.rb:5:in '<main>'
```

```notes
2 = "Chave que falta: só `nil`."
5 = "Chave que falta com `fetch`: `KeyError`."
```

## armadilha-vaga.rb

{{quiz:c4-trap-1}}

## incidente-tentativas.log

{{quiz:c4-incident-1}}

# Extra: padrões nos seus objetos

- `deconstruct` atende padrões de array.
- `deconstruct_keys` atende padrões de hash.

## ideia.md

```md
# Padrões nos seus objetos
- Um padrão lê a sua própria classe se a classe responder por isso.
- `deconstruct` devolve um array, usado por `in [a, b]`. `deconstruct_keys(chaves)` devolve um hash, usado por `in { nome: }`; `chaves` lista as que o padrão pede, ou é `nil` quando ele quer todas.
- `class Ponto` ... `end` cria uma classe; `Ponto.new` cria um objeto e roda `initialize`. `@x` é um dado guardado no objeto. A segunda ilha explica tudo isso e o `Data`, que já traz os padrões.
- Veja a documentação do Ruby, "Pattern matching".
```

## desmontar.rb

```ruby
class Ponto
  def initialize(leste, norte)
    @x = leste
    @y = norte
  end

  def deconstruct = [@x, @y]
  def deconstruct_keys(_chaves) = { x: @x, y: @y }
end

case Ponto.new(3, 0)
in { y: 0, x: }
  puts "na linha do cais em #{x}"
end
case Ponto.new(3, 4)
in [a, b]
  puts "ponto #{a}, #{b}"
end
```

```output
na linha do cais em 3
ponto 3, 4
```

```notes
7 = "Atende padrões de array."
8 = "Atende padrões de hash."
```
