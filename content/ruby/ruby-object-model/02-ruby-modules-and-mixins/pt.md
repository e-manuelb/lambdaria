+++
title = "Módulos e mixins"
npc = "Mestre Bento Enxerto"
hello = [
  "No meu pomar um mesmo ramo é enxertado em muitas árvores.",
  "O que importa é saber qual ramo responde primeiro.",
]
after = "Boas mãos. Compartilhe por módulos, envolva com `super` e deixe seus remendos dentro da própria cerca."

[techniques.include-module-for-shared-behavior]
name = "Módulo para o comportamento comum"
desc = "Ponha num módulo o que várias classes precisam e use `include`. `ancestors` mostra onde ele entrou."

[techniques.prepend-to-wrap-a-method]
name = "`prepend` para envolver um método"
desc = "Um módulo com `prepend` roda antes do método da própria classe e chega a ele com `super`."

[techniques.refinements-instead-of-global-patches]
name = "Refinements em vez de remendo global"
desc = "`refine` muda uma classe só onde `using` manda; reabrir a classe muda para todo mundo."
+++

# Módulos como namespaces

- Um módulo agrupa nomes.
- `::` alcança o que está dentro.
- `def self.` cria um método do módulo.

## ideia.md

```md
# Módulos como namespaces
- `module Loja ... end` guarda constantes, classes e métodos sob um nome. Ao contrário de uma classe, não tem `new`.
- Um método ou constante que o Ruby não acha gera `NoMethodError` ou `NameError`.
- Alcance uma classe ou constante de dentro com `::`, como em `Loja::Carrinho`. Dois módulos podem ter cada um o seu `Carrinho` sem conflito.
- Dentro do corpo de `module Loja ... end`, as constantes dele podem ser escritas sem o prefixo.
- `def self.abrir` num módulo é chamado como `Loja.abrir`. Um `def` simples num módulo espera uma classe que o misture.
- Veja a documentação do Ruby, "Module".
```

## porto.rb

```ruby
module Porto
  TAXA = 12

  class Vaga
    def custo(dias) = dias * TAXA
  end

  def self.saudar = "taxa: #{TAXA}"
end

puts Porto.saudar
p Porto::Vaga.new.custo(3)
p Porto::TAXA
```

```output
taxa: 12
36
12
```

```notes
8 = "Um método do próprio módulo."
12 = "`::` alcança a classe de dentro."
```

# include, extend e ancestors

- `include` dá os métodos às instâncias.
- `extend` os dá a um objeto só.
- `ancestors` é a ordem de busca.

## ideia.md

```md
# include, extend e ancestors
- `include Saudavel` põe os métodos do módulo em todo objeto da classe. Eles enxergam as variáveis de instância daquele objeto.
- `extend Saudavel` os acrescenta a um único objeto. Escrito no corpo de uma classe, esse objeto é a própria classe.
- Uma chamada percorre `ancestors` da esquerda para a direita e usa o primeiro método achado. A classe vem antes dos módulos que inclui.
- Um `include` posterior fica mais perto da classe que um anterior.
- `is_a?(Saudavel)` é verdadeiro para um objeto que recebeu o módulo de qualquer dos dois jeitos.
- Veja a documentação do Ruby, "Module".
```

## bandeiras.rb

```ruby
module Saudacao
  def saudar = "Olá, sou #{nome}"
end

module Contagem
  def total = 2
end

class Navio
  include Saudacao
  extend Contagem

  attr_reader :nome

  def initialize(nome) = @nome = nome
end

puts Navio.new("Andorinha").saudar
p Navio.total
p Navio.ancestors.take(3)
```

```output
Olá, sou Andorinha
2
[Navio, Saudacao, Object]
```

```notes
10 = "Para as instâncias."
11 = "Para a própria classe."
```

## armadilha-exportacao.rb

{{quiz:c2-trap-1}}

## incidente-etiquetas.log

{{quiz:c2-incident-1}}

# prepend e a ordem de busca

- `prepend` põe o módulo antes da classe.
- `super` vai ao próximo método.
- A busca segue uma fila só.

## ideia.md

```md
# prepend e a ordem de busca
- `prepend Alto` coloca o módulo antes da classe em `ancestors`, então o método dele roda primeiro.
- Dentro dele, `super` chama o próximo método com aquele nome mais adiante na fila: aqui, o da classe.
- Escrito sem parênteses, `super` repassa os mesmos argumentos. `super()` não passa nenhum.
- A fila é: módulos com `prepend`, a classe, módulos com `include`, depois a superclasse e os dela.
- Veja a documentação do Ruby, "Module".
```

## sino.rb

```ruby
module Contado
  def tocar(vezes)
    @total = @total.to_i + 1
    "#{super} (chamada #{@total})"
  end
end

class Sino
  prepend Contado

  def tocar(vezes) = "dom " * vezes
end

sino = Sino.new
puts sino.tocar(1)
puts sino.tocar(2)
p Sino.ancestors.take(2)
```

```output
dom  (chamada 1)
dom dom  (chamada 2)
[Contado, Sino]
```

```notes
4 = "Chama `Sino#tocar` com `vezes`."
17 = "O módulo vem primeiro."
```

## incidente-estoque.log

{{quiz:c3-incident-1}}

# Comparable e Enumerable

- `Comparable` se apoia em `<=>`.
- `Enumerable` se apoia em `each`.
- Escreva um método, ganhe vários.

## ideia.md

```md
# Comparable e Enumerable
- Com `include Comparable` e um `<=>`, você ganha `<`, `>`, `==`, `between?` e `clamp`.
- `<=>` devolve um número negativo, zero ou positivo. Devolve `nil` quando os dois não se comparam.
- Com `include Enumerable` e um `each`, que entrega cada item ao bloco, você ganha `map`, `select`, `sort`, `sum`, `include?` e mais.
- Os dois são mixins comuns: sua classe escreve a parte pequena, o módulo escreve o resto.
- Veja a documentação do Ruby, "Comparable" e "Enumerable".
```

## caixotes.rb

```ruby
class Caixote
  include Comparable

  attr_reader :kg

  def initialize(peso) = @kg = peso
  def <=>(other) = kg <=> other.kg
end

class Porao
  include Enumerable

  def initialize(*caixotes) = @caixotes = caixotes
  def each(&) = @caixotes.each(&)
end

porao = Porao.new(Caixote.new(40), Caixote.new(15), Caixote.new(70))
p porao.min.kg
p porao.sort.map(&:kg)
p Caixote.new(20).between?(porao.min, porao.max)
```

```output
15
[15, 40, 70]
true
```

```notes
7 = "A única comparação que você escreve."
14 = "`Enumerable` só precisa disto."
```

## incidente-ranking.log

{{quiz:c4-incident-1}}

# Extra: refinements e module_function

- Um refinement é um remendo local.
- `using` o liga.
- `module_function` compartilha um auxiliar.

## ideia.md

```md
# Extra: refinements e module_function
- Reabrir uma classe, como em `class String`, a muda para o programa inteiro.
- Um refinement é escrito com `refine String do ... end` dentro de um módulo. Não faz nada até um arquivo dizer `using` com esse módulo.
- `using` no nível principal vale daquela linha até o fim do arquivo, e em nenhum outro lugar.
- `module_function` torna os métodos abaixo chamáveis no módulo. A cópia que o `include` leva para uma classe é privada.
- Veja a documentação do Ruby, "Refinements".
```

## nos.rb

```ruby
module PalavrasDeNo
  refine Integer do
    def nos = "#{self} nós"
  end
end

module Velocidade
  module_function

  def media(menor, maior) = (menor + maior) / 2
end

using PalavrasDeNo

puts Velocidade.media(10, 14).nos
```

```output
12 nós
```

```notes
13 = "O remendo começa aqui, neste arquivo."
```
