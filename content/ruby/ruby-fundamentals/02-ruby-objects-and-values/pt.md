+++
title = "Tudo é objeto"
npc = "Mestre Dario Rubro"
hello = [
  "Sente-se. Aqui até o número 5 responde perguntas, e até o nada tem uma classe.",
  "Vamos ver o que é falso, quanto vale uma conta com decimais e quando dois valores são iguais.",
]
after = "Boa. Só `nil` e `false` são falsos, dinheiro não vai em `Float`, e igualdade tem mais de um sentido."

[techniques.only-nil-and-false-are-falsy]
name = "Só `nil` e `false` são falsos"
desc = "Num `if`, `0`, `\"\"` e `[]` contam como verdadeiros. Para saber se é zero, vazio ou ausente, pergunte isso: `zero?`, `empty?`, `nil?`."

[techniques.safe-navigation-where-nil-is-valid]
name = "`&.` só onde `nil` é resposta válida"
desc = "`a&.metodo` devolve `nil` quando `a` é `nil`. Use quando a ausência é esperada; onde ela é um defeito, deixe o erro aparecer."

[techniques.exact-amounts-without-float]
name = "Valores exatos sem `Float`"
desc = "`Float` guarda muitos decimais só aproximadamente. Para quantias que precisam fechar, use inteiros (centavos), `Rational` ou `BigDecimal`."
+++

# Tudo responde

- Todo valor é um objeto, com uma classe.
- Você chama métodos até em literais.
- `ancestors` mostra de onde vêm os métodos.

## ideia.md

```md
# Tudo responde
- Em Ruby, números, textos, `true`, `false` e `nil` são objetos: têm uma classe e respondem a métodos.
- Um método se chama com ponto: `"corda".length`. Um literal é um valor escrito direto no código.
- `.class` diz a classe do objeto.
- `3.times { ... }` roda o trecho entre chaves três vezes.
- `nil` significa ausência de valor. Ele também é um objeto e tem métodos.
- `Integer.ancestors` lista a classe `Integer` e tudo de onde ela herda métodos, em ordem de busca.
- Veja a documentação do Ruby, "Object".
```

## classes.rb

```ruby
p 5.class
p "corda".class
p nil.class
p true.class
p 3.14.round
3.times { puts "volta" }
p nil.to_a
```

```output
Integer
String
NilClass
TrueClass
3
volta
volta
volta
[]
```

```notes
5 = "`round` responde com o número arredondado."
7 = "Até `nil` responde: uma lista vazia."
```

## ancestrais.rb

```ruby
p Integer.ancestors
p 10.even?
```

```output
[Integer, Numeric, Comparable, Object, Kernel, BasicObject]
true
```

```notes
1 = "`Numeric`, `Comparable` e `Object` contribuem com métodos."
```

# Verdadeiro e falso

- Só `nil` e `false` são falsos.
- `&.` pula a chamada quando o valor é `nil`.
- `||` escolhe um valor reserva.

## ideia.md

```md
# Verdadeiro e falso
- Numa condição, só `nil` e `false` contam como falsos. `0`, `""` e `[]` contam como verdadeiros.
- `!valor` inverte: dá `true` para um valor falso e `false` para um verdadeiro.
- Perguntas diretas: `valor.nil?` é `true` só para `nil`; `numero.zero?`, só para zero.
- `a || b` dá `a` se ele for verdadeiro; senão, `b`. É o jeito comum de escrever um valor reserva.
- `a&.metodo` é a navegação segura: se `a` é `nil`, essa chamada não roda e o resultado é `nil`. Ela pula só essa chamada: um método encadeado depois sem `&.` ainda roda, sobre `nil`.
- Ela só trata `nil`. Com `false`, o método é chamado normalmente.
- Use `&.` onde a ausência é esperada. Em todo lugar, ela esconde defeitos.
- Veja a documentação do Ruby, "Calling Methods".
```

## verdade.rb

```ruby
valores = [0, "", [], nil, false]
valores.each do |valor|
  if valor
    puts "#{valor.inspect} vale como verdadeiro"
  else
    puts "#{valor.inspect} vale como falso"
  end
end
```

```output
0 vale como verdadeiro
"" vale como verdadeiro
[] vale como verdadeiro
nil vale como falso
false vale como falso
```

```notes
2 = "`each` roda o bloco uma vez para cada item."
4 = "`inspect` devolve o texto que `p` mostraria."
```

## apelido.rb

```ruby
apelido = nil
p apelido&.upcase
p apelido&.upcase&.length
p apelido || "sem apelido"
apelido = "gaivota"
p apelido&.upcase
p false&.to_s
```

```output
nil
nil
"sem apelido"
"GAIVOTA"
"false"
```

```notes
2 = "`nil` chega ao fim sem erro."
4 = "O reserva entra porque o valor é `nil`."
7 = "`false` não é `nil`: `to_s` roda."
```

## armadilha-alerta.rb

{{quiz:c2-trap-1}}

## incidente-desconto.log

{{quiz:c2-incident-1}}

# Números

- `Integer` cresce o quanto precisar.
- `Float` é aproximado.
- Entre inteiros, `/` descarta a fração.

## ideia.md

```md
# Números
- Um `Integer` não estoura: passa do limite de 64 bits e continua exato.
- Um `Float` é um número binário com precisão limitada. `0.1 + 0.2` não dá exatamente `0.3`.
- Entre dois inteiros, `/` arredonda para baixo. Para o resultado com casas, use `fdiv` ou um dos lados com ponto (`7.0`).
- `Rational` é uma fração exata. O sufixo `r` cria um: `3r`, `0.5r`.
- Para dinheiro, a escolha comum é contar centavos em inteiros.
- `1.upto(5) { |n| ... }` roda o trecho com `n` de 1 até 5.
- No Lambdaria, as contas com coordenadas em `crates/shared/src/path.rs` precisam vigiar o estouro, pois os inteiros do Rust têm tamanho fixo.
- Veja a documentação do Ruby, "Integer", "Float" e "Rational".
```

## fatorial.rb

```ruby
total = 1
1.upto(25) { |n| total *= n }
puts total
puts total.class
```

```output
15511210043330985984000000
Integer
```

```notes
2 = "`*=` multiplica e guarda no mesmo nome."
4 = "Continua um `Integer`, por maior que seja."
```

## contas.rb

```ruby
p 0.1 + 0.2
p 0.1 + 0.2 == 0.3
p 0.1r + 0.2r == 0.3r
p 7 / 2
p 7.fdiv(2)
```

```output
0.30000000000000004
false
true
3
3.5
```

```notes
2 = "A soma difere no último dígito."
3 = "Com frações exatas, fecha."
4 = "A fração é descartada."
```

## incidente-total.log

{{quiz:c3-incident-1}}

# Símbolos e igualdade

- Um símbolo é um nome fixo.
- `==` compara o valor; `equal?`, a identidade.
- Um `Hash` procura chaves com `eql?`.

## ideia.md

```md
# Símbolos e igualdade
- `:vela` é um símbolo: um nome imutável, usado como rótulo. Existe um só `:vela` no programa.
- Um texto (`"vela"`) é outra coisa: dois textos iguais podem ser dois objetos, e símbolo e texto não são iguais.
- `b = a` não copia: os dois nomes apontam para o mesmo objeto.
- `==` pergunta se os valores são iguais. `equal?` pergunta se são o mesmo objeto.
- `eql?` é mais estrito que `==` com números e é o que um `Hash` usa para achar chaves.
- Um `Hash` guarda pares: `precos = { "vela" => 30 }`; `precos["vela"]` busca. Chave ausente dá `nil`.
- Existe ainda `===`, usado pelo `case`, que aparece no quarto mestre.
- Veja a documentação do Ruby, "Symbol" e "Object".
```

## iguais.rb

```ruby
a = "vela"
b = "vela"
p a == b
p a.equal?(b)
p :vela.equal?(:vela)
p a == :vela
p a.to_sym == :vela
```

```output
true
false
true
false
true
```

```notes
4 = "Mesmo valor, dois objetos."
6 = "Texto e símbolo diferem."
7 = "`to_sym` converte o texto."
```

## chaves.rb

```ruby
p 1 == 1.0
p 1.eql?(1.0)
caixas = { 1 => "um" }
p caixas[1]
p caixas[1.0]
```

```output
true
false
"um"
nil
```

```notes
2 = "`eql?` não aceita o `Float`."
5 = "Por isso a busca não acha nada."
```

## incidente-pagamento.log

{{quiz:c4-incident-1}}

# Extra: decimais e comparação

- `BigDecimal` é um decimal exato, numa gem à parte.
- `Comparable` dá métodos de comparação.

## ideia.md

```md
# Decimais e comparação
- `BigDecimal` guarda números decimais exatamente como foram escritos. Vem numa gem (`bigdecimal`), carregada com `require`.
- Crie a partir de um texto, como `BigDecimal("2.50")`, para os dígitos chegarem intactos.
- `to_s("F")` mostra o número sem notação científica.
- `Comparable` é um módulo que dá `<`, `>`, `between?` e `clamp` a quem sabe se comparar. Números e textos já o usam.
- `clamp(min, max)` devolve o próprio valor, se estiver entre os limites, ou o limite mais próximo.
- A trilha comum do Lambdaria trata dinheiro a fundo num capítulo próprio.
- Veja a documentação do Ruby, "Comparable".
```

## preco.rb

```ruby
require "bigdecimal"

soma = BigDecimal("0.1") + BigDecimal("0.2")
puts soma.to_s("F")
p soma == BigDecimal("0.3")
```

```output
0.3
true
```

```notes
1 = "A gem precisa ser carregada."
```

## comparar.rb

```ruby
p 15.clamp(1, 10)
p 5.between?(1, 10)
p "abacaxi" < "banana"
p Integer.include?(Comparable)
```

```output
10
true
true
true
```

```notes
1 = "Acima do limite: vem o limite."
3 = "Textos se comparam pelo código de cada caractere."
4 = "`include?` pergunta se o módulo está lá."
```
