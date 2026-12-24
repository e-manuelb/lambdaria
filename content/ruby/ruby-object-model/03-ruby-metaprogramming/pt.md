+++
title = "Metaprogramação"
npc = "Mestre Ulisses Molde"
hello = [
  "Minhas ferramentas fazem outras ferramentas. Por isso as mantenho afiadas e poucas.",
  "Primeiro vamos chamar um método pelo nome. Só depois vamos criar um.",
]
after = "Bom. Escreva o método comum até doer e, quando fizer um molde, faça-o responder com honestidade."

[techniques.public-send-over-send]
name = "`public_send` no lugar de `send`"
desc = "Quando o nome do método vem de dados, `public_send` recusa métodos privados. Melhor ainda: escolher numa lista que você escreveu."

[techniques.respond-to-missing-with-method-missing]
name = "`respond_to_missing?` junto do `method_missing`"
desc = "Sobrescreva os dois juntos e chame `super` para os nomes que você não trata."

[techniques.plain-method-before-metaprogramming]
name = "Primeiro um método comum"
desc = "Gere métodos só quando a lista é longa ou vem de dados. Um método escrito à mão se procura e se lê."
+++

# Chamar pelo nome

- `send` chama um método nomeado por dados.
- Ele alcança até os privados.
- `public_send` não.

## ideia.md

```md
# Chamar pelo nome
- `robo.public_send(:andar, 3)` é `robo.andar(3)` com o nome como valor: um símbolo ou um texto.
- Assim uma tabela ou um laço decide qual método roda.
- `send` ignora `private`. É útil em testes e perigoso com nomes que vêm de fora.
- `public_send` segue as regras normais de visibilidade.
- Uma chamada recusada e um nome desconhecido geram `NoMethodError`.
- Quando o nome vem de um usuário, confira-o numa lista que você escreveu antes de chamar qualquer coisa.
- Veja a documentação do Ruby, "Object".
```

## robo.rb

```ruby
class Robo
  PERMITIDOS = %w[acenar curvar].freeze

  def acenar = "o/"
  def curvar = "_o_"

  def executar(comando)
    return "desconhecido" unless PERMITIDOS.include?(comando)

    public_send(comando)
  end

  private

  def apagar = "memória apagada"
end

robo = Robo.new
puts robo.executar("curvar")
puts robo.executar("apagar")
puts robo.send(:apagar)
```

```output
_o_
desconhecido
memória apagada
```

```notes
8 = "A lista é a proteção de verdade."
21 = "`send` passa por cima de `private`."
```

## armadilha-controle.rb

{{quiz:c1-trap-1}}

# define_method

- `define_method` cria um método em execução.
- Um `def` comum é mais fácil de achar.
- Gere só listas longas ou vindas de dados.

## ideia.md

```md
# define_method
- `define_method(:nome) { ... }` acrescenta um método de instância à classe, com o bloco como corpo.
- O bloco continua vendo as variáveis locais ao redor, como a do laço que o cria.
- Antes de gerar, escreva a versão comum. Métodos escritos à mão costumam ser mais claros que um laço.
- Ninguém consegue procurar no código um nome que só existe com o programa rodando.
- Veja a documentação do Ruby, "Module".
```

## comum.rb

```ruby
class Porta
  def initialize(estado) = @estado = estado
  def aberta? = @estado == "aberta"
  def trancada? = @estado == "trancada"
end

p Porta.new("aberta").aberta?
p Porta.new("aberta").trancada?
```

```output
true
false
```

```notes
3 = "Fácil de procurar."
```

## estados.rb

```ruby
class Pedido
  ESTADOS = %w[novo pago embalado enviado devolvido].freeze

  ESTADOS.each do |nome|
    define_method("#{nome}?") { @estado == nome }
  end

  def initialize(estado) = @estado = estado
end

p Pedido.new("pago").pago?
p Pedido.public_instance_methods(false).size
```

```output
true
5
```

```notes
5 = "`nome` vem do laço."
```

# method_missing

- O Ruby o chama quando falta um método.
- Mantenha `respond_to_missing?` de acordo.
- Chame `super` para o resto.

## ideia.md

```md
# method_missing
- `method_missing(nome, *args)` roda quando a busca não acha nada. Ele pode responder por famílias inteiras de nomes.
- `super` dentro dele gera o `NoMethodError` de sempre.
- `respond_to_missing?` declara esses nomes, para que o Ruby os trate como métodos que o objeto tem.
- Cada chamada dessas primeiro percorre a fila inteira e falha, então custa mais que um método de verdade, e é mais difícil de depurar.
- Veja a documentação do Ruby, "BasicObject".
```

## precos.rb

```ruby
class Precos
  def initialize(tabela) = @tabela = tabela

  def method_missing(nome, *args)
    return @tabela[nome] if @tabela.key?(nome)

    super
  end

  def respond_to_missing?(nome, incluir_privados = false)
    @tabela.key?(nome) || super
  end
end

precos = Precos.new(corda: 9)
p precos.corda
p precos.respond_to?(:corda)
p precos.respond_to?(:croda)
```

```output
9
true
false
```

```notes
7 = "Nomes desconhecidos ainda falham."
10 = "O mesmo teste de cima."
```

## incidente-config.log

{{quiz:c3-incident-1}}

# Classes singleton e ganchos

- Um objeto pode ter métodos só dele.
- Ganchos rodam quando a classe é montada.
- Uma macro de classe é um método de classe.

## ideia.md

```md
# Classes singleton e ganchos
- Todo objeto tem uma classe singleton escondida para os métodos só dele. `def farol.piscar` acrescenta um, e `class << self` abre a da própria classe.
- `included(base)` roda quando um módulo é incluído, e `inherited(filha)` quando uma classe ganha subclasse. Chame `super` no `inherited`.
- Um uso comum: `included` chama `base.extend(MetodosDeClasse)`, e a classe ganha uma macro como `tem_muitos :itens`.
- Dentro de `tem_muitos`, `self` é a classe, então `@listas` fica no objeto classe, não em cada instância.
- Veja a documentação do Ruby, "Module" e "Class".
```

## macro.rb

```ruby
module Colecoes
  module MetodosDeClasse
    attr_reader :listas

    def tem_muitos(nome)
      (@listas ||= []) << nome
      define_method(nome) { [] }
    end
  end

  def self.included(base) = base.extend(MetodosDeClasse)
end

class Tripulacao
  include Colecoes

  tem_muitos :marujos
end

p Tripulacao.listas
p Tripulacao.new.marujos
```

```output
[:marujos]
[]
```

```notes
11 = "Roda no `include`."
17 = "Um método de classe chamado no corpo da classe."
```

## incidente-exportacao.log

{{quiz:c4-incident-1}}

# Extra: classes abertas

- Qualquer classe pode ser reaberta.
- A mudança é global.
- Refinements a deixam local.

## ideia.md

```md
# Extra: classes abertas
- `class Integer ... end` acrescenta ou troca métodos de todo inteiro do programa, inclusive os usados pelas suas gems.
- Isso se chama monkey patch. Trocar um método que já existe é silencioso, a não ser com os avisos ligados.
- Prefira um módulo com um método comum, ou um refinement.
- O Ruby 4.0 também tem `Ruby::Box`, um recurso experimental que isola definições. Fica desligado sem `RUBY_BOX=1`, então ainda não construa em cima dele.
- Veja a documentação do Ruby, "Ruby::Box".
```

## remendo.rb

```ruby
class Integer
  def minutos = self * 60
end

module Relogio
  def self.minutos(quantos) = quantos * 60
end

p 5.minutos
p Relogio.minutos(5)
```

```output
300
300
```

```notes
2 = "Todo inteiro mudou."
6 = "Só para quem pede."
```

## incidente-slug.log

{{quiz:c5-incident-1}}
