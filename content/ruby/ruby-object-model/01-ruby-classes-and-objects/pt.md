+++
title = "Classes e objetos"
npc = "Mestra Lia Bússola"
hello = [
  "Entre. Nesta sala cada objeto guarda os próprios papéis.",
  "Vamos ver quem pode lê-los, como ele se apresenta e quando dois são o mesmo.",
]
after = "Muito bem. Mostre pouco, esconda os auxiliares e, quando dois valores forem iguais, conte isso também ao `Hash`."

[techniques.attr-reader-over-hand-written-getters]
name = "`attr_reader` em vez de getter escrito à mão"
desc = "`attr_reader :nome` cria o método de leitura de `@nome`. Um método escrito só para devolver uma variável não acrescenta nada."

[techniques.private-for-helpers]
name = "`private` nos auxiliares"
desc = "Métodos que só a própria classe precisa ficam abaixo de `private`, e nenhum código de fora passa a depender deles."

[techniques.eql-and-hash-with-equality]
name = "`eql?` e `hash` junto com `==`"
desc = "`Hash` e `uniq` olham `hash` e `eql?`. Objetos iguais precisam responder o mesmo `hash`."

[techniques.data-for-value-objects]
name = "`Data` para objetos de valor"
desc = "`Data.define` dá um objeto imutável que se compara pelos campos, pronto para ser chave."
+++

# Uma classe sua

- `new` cria um objeto e chama `initialize`.
- Variáveis de instância começam com `@`.
- `attr_reader` as abre para leitura.

## ideia.md

```md
# Uma classe sua
- `class Barco ... end` define uma classe. `Barco.new(...)` cria um objeto e entrega os argumentos a `initialize`.
- `@nome` é uma variável de instância: cada objeto tem a sua, e código de fora não a lê direto.
- `attr_reader :nome` cria o método `nome`, que devolve `@nome`. `attr_writer` cria `nome=`, e `attr_accessor` cria os dois.
- Em Ruby o método de leitura tem o nome do dado: `nome`, não `get_nome`.
- Dentro de um método, `total = 1` cria uma variável local. Para mudar o objeto, escreva `@total`.
- Chamar um método que não existe gera `NoMethodError`.
- Veja a documentação do Ruby, "Class".
```

## barco.rb

```ruby
class Barco
  attr_reader :nome
  attr_accessor :vaga

  def initialize(nome, vaga)
    @nome = nome
    @vaga = vaga
  end
end

barco = Barco.new("Gaivota", 3)
barco.vaga = 7
puts "#{barco.nome} na vaga #{barco.vaga}"
p barco.respond_to?(:nome=)
```

```output
Gaivota na vaga 7
false
```

```notes
2 = "Só leitura."
3 = "Leitura e escrita."
14 = "O nome não tem escrita."
```

# Público, privado, protegido

- `private` esconde métodos auxiliares.
- `protected` deixa objetos da mesma classe se chamarem.
- `def self.` define um método de classe.

## ideia.md

```md
# Público, privado, protegido
- Métodos são públicos até você dizer o contrário. Os métodos de instância abaixo de `private` só são chamados no próprio objeto: escreva `nome` ou `self.nome`, nunca `outro.nome`.
- `protected` também permite `outro.nome`, quando `outro` é da mesma classe. Serve para comparar dois objetos.
- `private attr_writer :total` cria uma escrita de uso interno. Chame com `self.total = 5`; sem `self.`, a linha cria uma variável local.
- `def self.ler(texto)` é um método da classe, chamado como `Barco.ler(texto)`, não num objeto.
- `self` é o objeto atual: num método de instância é aquele objeto; no corpo da classe é a própria classe.
- Veja a documentação do Ruby, "Module".
```

## carga.rb

```ruby
class Carga
  def self.da_linha(linha)
    new(linha.to_i)
  end

  def initialize(quilos)
    @quilos = quilos
  end

  def rotulo
    "carga: #{arredondado} t"
  end

  private

  def arredondado
    (@quilos / 1000.0).round(1)
  end
end

carga = Carga.da_linha("2350")
puts carga.rotulo
p carga.respond_to?(:arredondado)
```

```output
carga: 2.4 t
false
```

```notes
2 = "Chamado na classe."
14 = "Tudo abaixo é privado."
```

# Texto e igualdade

- `to_s` é para pessoas, `inspect` para quem programa.
- `==` sozinho não basta para um `Hash`.
- Defina `eql?` e `hash` junto.

## ideia.md

```md
# Texto e igualdade
- `puts` e a interpolação chamam `to_s`. `p`, e o texto de um array, chamam `inspect`.
- Por padrão, dois objetos só são iguais quando são o mesmo objeto, mesmo com os mesmos dados.
- Defina `==` para dizer o que é igual.
- `Hash` e `uniq` usam `hash` para achar um candidato e `eql?` para confirmar. Defina os dois junto de `==`.
- A regra: se `a.eql?(b)`, então `a.hash == b.hash`. Monte `hash` com exatamente os campos que `==` compara, em geral com `[a, b].hash`.
- Veja a documentação do Ruby, "Object".
```

## boia.rb

```ruby
class Boia
  attr_reader :codigo

  def initialize(codigo)
    @codigo = codigo
  end

  def ==(other) = other.is_a?(Boia) && codigo == other.codigo
  alias eql? ==
  def hash = codigo.hash
  def to_s = "boia #{codigo}"
  def inspect = "#<Boia #{codigo}>"
end

a = Boia.new("N4")
b = Boia.new("N4")
puts a
p [a, b].uniq
p({ a => "acesa" }[b])
```

```output
boia N4
[#<Boia N4>]
"acesa"
```

```notes
9 = "`alias` dá a `==` um segundo nome."
19 = "`b` acha a entrada guardada com `a`."
```

## armadilha-assentos.rb

{{quiz:c3-trap-1}}

## incidente-envio.log

{{quiz:c3-incident-1}}

# Objetos de valor

- `Struct` monta uma classe a partir dos campos.
- `Data` é o primo imutável.
- Os dois comparam pelos campos.

## ideia.md

```md
# Objetos de valor
- `Ponto = Struct.new(:x, :y)` cria uma classe com leitura, escrita, `==` e `hash` sobre os campos.
- `Ponto = Data.define(:x, :y)` cria só a leitura. Não existe `x=`: os campos nunca são reatribuídos.
- Um `Data` pode ser criado por posição ou por palavra-chave, e um campo faltando gera `ArgumentError`.
- `ponto.with(x: 5)` devolve um objeto novo com um campo trocado.
- Os dois funcionam com `case`/`in`, porque respondem a `deconstruct_keys`.
- Veja a documentação do Ruby, "Data" e "Struct".
```

## mare.rb

```ruby
Mare = Data.define(:hora, :altura)

baixa = Mare.new(hora: 6, altura: 0.4)
depois = baixa.with(hora: 18)
p depois
p baixa.hora
p baixa.respond_to?(:hora=)

case depois
in { altura: Float => altura } if altura < 1
  puts "raso: #{altura} m"
end
```

```output
#<data Mare hora=18, altura=0.4>
6
false
raso: 0.4 m
```

```notes
4 = "Um objeto novo; `baixa` não muda."
7 = "Não existe método de escrita."
```

## incidente-reserva.log

{{quiz:c4-incident-1}}

# Extra: patos e conversões

- O Ruby olha o que o objeto responde.
- `to_i` adivinha; `Integer()` confere.

## ideia.md

```md
# Extra: patos e conversões
- Duck typing: um método precisa só das chamadas que faz, não de uma classe específica. `respond_to?(:read)` pergunta se a chamada existe.
- `to_s`, `to_i` e `to_a` são conversões explícitas: você as chama.
- `to_str`, `to_int` e `to_ary` são implícitas: um objeto que as define é aceito onde se espera texto, inteiro ou array.
- Sem conversão possível, o Ruby gera `TypeError`. `String` é a classe de texto.
- `"7 km".to_i` lê os dígitos do começo e ignora o resto; sem nenhum, dá `0`.
- `Integer("7 km")` gera `ArgumentError`. Com `exception: false`, devolve `nil`.
- Veja a documentação do Ruby, "Implicit and Explicit Conversion".
```

## ler.rb

```ruby
p "7 km".to_i
p "km 7".to_i
p Integer("7", exception: false)
p Integer("7 km", exception: false)
p 7.respond_to?(:upcase)
```

```output
7
0
7
nil
false
```

```notes
2 = "Sem dígitos no começo: `0`."
4 = "Recusado, sem adivinhar."
```

## incidente-pedido.log

{{quiz:c5-incident-1}}
