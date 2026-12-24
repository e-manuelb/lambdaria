+++
title = "Blocks, procs e lambdas"
npc = "Mestre Raul Manivela"
hello = [
  "Um block é uma manivela: o método gira, você decide o que cada volta faz.",
  "Aprenda quem segura a manivela e para onde o `return` leva você.",
]
after = "Boa volta. Ceda item a item em vez de empilhar listas, prenda o `return` num lambda e deixe `&:nome` dizer o que é pequeno."

[techniques.yield-instead-of-returning-a-list]
name = "Ceder com `yield` em vez de devolver uma lista"
desc = "Um método pode entregar cada item ao block de quem chamou à medida que anda, em vez de montar um array só para ser percorrido."

[techniques.lambda-when-return-must-stay-local]
name = "Um lambda quando o `return` deve ficar local"
desc = "Num lambda, `return` sai só do lambda. Num block ou num proc, sai do método em volta."

[techniques.symbol-to-proc-for-one-call-blocks]
name = "`&:nome` para blocks de uma chamada só"
desc = "Quando o block só chama um método em cada item, `&:nome` diz isso sem cerimônia."
+++

# Blocks e `yield`

- Todo método pode receber um block.
- `yield` roda o block.
- O block devolve um valor.

## ideia.md

```md
# Blocks e `yield`
- Um block é o `do ... end` ou `{ ... }` depois de uma chamada.
- `yield` dentro do método roda o block. Os valores dados a `yield` viram os parâmetros do block, e `yield` devolve o que a última linha do block dá.
- Um método que cede um item por vez não precisa devolver lista.
- `yield` sem block gera um erro. `block_given?` diz se existe um.
- Sem block, um método pode devolver `enum_for(:nome)`, um objeto que vai ceder depois. O quarto mestre aprofunda.
- Veja a documentação do Ruby, "Methods".
```

## cedendo.rb

```ruby
def cada_vaga(total)
  vez = 1
  while vez <= total
    resposta = yield(vez)
    puts "vaga #{vez}: #{resposta}"
    vez += 1
  end
end

cada_vaga(3) { |n| n.odd? ? "livre" : "cheia" }
```

```output
vaga 1: livre
vaga 2: cheia
vaga 3: livre
```

```notes
4 = "Roda o block e guarda o que ele dá."
10 = "O block decide o que cada vaga diz."
```

## opcional.rb

```ruby
def saudar(nome)
  return "Oi, #{nome}" unless block_given?

  "Oi, #{yield(nome)}"
end

puts saudar("Ada")
puts saudar("Ada") { |palavra| "Mestra #{palavra}" }
```

```output
Oi, Ada
Oi, Mestra Ada
```

```notes
2 = "Sem block: resposta simples."
```

## incidente-resumo.log

{{quiz:c1-incident-1}}

# Blocks como objetos

- `&block` captura o block.
- `it` nomeia o único parâmetro.
- `&:upcase` monta um block a partir de um nome.

## ideia.md

```md
# Blocks como objetos
- Um último parâmetro `&tarefa` transforma o block num objeto `Proc`, que dá para guardar, repassar com `&tarefa` ou rodar com `call`.
- Num block sem `|parametros|`, `it` é o primeiro argumento (Ruby 3.4). `_1` e `_2` são parâmetros numerados; com `_1` sozinho, ele é o item inteiro.
- Com `_1` e `_2`, um par é dividido nas duas partes. O RuboCop prefere `it` ou nomes, e os exemplos seguem isso.
- `&:upcase` pede que o símbolo vire um proc, por `to_proc`: cada item recebe esse método.
- Veja a documentação do Ruby, "Proc".
```

## captura.rb

```ruby
def guardar(&tarefa)
  tarefa
end

dobro = guardar { |x| x * 2 }
p dobro.class
p dobro.call(4)

def repassar(&tarefa)
  tarefa ? [1, 2].map(&tarefa) : []
end

p(repassar { it + 100 })
```

```output
Proc
8
[101, 102]
```

```notes
2 = "O block, agora um objeto."
10 = "`&` entrega o proc ao `map` como block."
```

## atalhos.rb

```ruby
nomes = %w[ana bo]
p nomes.map(&:upcase)
p(nomes.map { "#{it}!" })

vagas = [[1, "ana"], [2, "bo"]]
p(vagas.map { |vaga, nome| "#{nome} na #{vaga}" })
```

```output
["ANA", "BO"]
["ana!", "bo!"]
["ana na 1", "bo na 2"]
```

```notes
2 = "Um método, sem cerimônia."
6 = "O par é dividido em dois."
```

# Proc e lambda

- Os dois são objetos `Proc`.
- Um lambda confere os argumentos.
- O `return` se comporta de outro jeito.

## ideia.md

```md
# Proc e lambda
- `proc { |a| }` cria um proc; `->(a) { }` ou `lambda` cria um lambda.
- Um lambda quer exatamente os seus argumentos, senão `ArgumentError`. Um proc ignora os que sobram, completa os que faltam com `nil` e divide um único array entre os parâmetros.
- Num lambda, `return` sai do lambda e quem chamou segue. Num proc, `return` sai do método onde o proc foi escrito.
- Um block segue as regras do proc.
- `lambda?` diz qual dos dois você tem.
- Veja a documentação do Ruby, "Proc".
```

## aridade.rb

```ruby
solto = proc { |a, b| "#{a}-#{b}" }
estrito = ->(a, b) { "#{a}-#{b}" }

p solto.call(1)
p solto.call([2, 3])
p solto.lambda?
p estrito.lambda?
begin
  estrito.call(1)
rescue ArgumentError => e
  puts e.class
end
```

```output
"1-"
"2-3"
false
true
ArgumentError
```

```notes
4 = "O `b` que falta vira `nil`."
5 = "O proc divide o array."
9 = "O lambda recusa."
```

## saida.rb

```ruby
def com_lambda
  teste = lambda do |n|
    return "lambda" if n.odd?

    "par"
  end
  veio = teste.call(1)
  "segue depois do #{veio}"
end

def com_proc
  teste = proc { return "saiu no proc" }
  teste.call
  "nunca chega"
end

puts com_lambda
puts com_proc
```

```output
segue depois do lambda
saiu no proc
```

```notes
3 = "Só o lambda termina."
13 = "Sai de `com_proc` na hora."
```

## armadilha-pedidos.rb

{{quiz:c3-trap-1}}

## incidente-limite.log

{{quiz:c3-incident-1}}

# Closures

- Um block enxerga as variáveis em volta.
- Ele guarda a variável, não uma cópia.
- `method` transforma um método em valor.

## ideia.md

```md
# Closures
- Blocks, procs e lambdas são closures: podem ler e mudar as variáveis locais que existem onde foram escritos, mesmo depois que aquele método acabou.
- O que eles guardam é a própria variável. Mude-a depois e a closure vê o valor novo.
- Cada chamada de um método e cada volta de um block tem as suas variáveis.
- `method(:nome)` devolve um objeto `Method`. Repasse-o com `&`, como um proc.
- Compare com Rust: o mestre "Iteradores e closures" mostra as closures daquela linguagem.
- Veja a documentação do Ruby, "Proc".
```

## contador.rb

```ruby
def criar_contador
  conta = 0
  -> { conta += 1 }
end

passo = criar_contador
outro = criar_contador
passo.call
p passo.call
p outro.call

porte = 1
mostrar = -> { porte }
porte = 8
p mostrar.call
```

```output
2
1
8
```

```notes
3 = "`conta` segue viva com o lambda."
10 = "Uma `conta` separada."
15 = "Enxerga o `porte` atual."
```

## chamavel.rb

```ruby
def carimbar(texto) = "* #{texto} *"

carimbo = method(:carimbar)
p carimbo.call("vai")
p %w[a b].map(&method(:carimbar))
```

```output
"* vai *"
["* a *", "* b *"]
```

```notes
5 = "Um método usado como block."
```

## incidente-avisos.log

{{quiz:c4-incident-1}}

# Extra: blocks que limpam

- Um block pode emoldurar a vida de um recurso.
- `File.open` fecha o arquivo por você.

## ideia.md

```md
# Blocks que limpam
- Com um block, `File.open` entrega o arquivo aberto a ele e o fecha quando o block acaba, mesmo depois de um erro.
- O valor do método é o que o block deu.
- `Dir.mktmpdir` funciona igual com uma pasta temporária, apagada no fim.
- O mesmo formato, abrir, usar e fechar, volta na ilha de erros.
- Veja a documentação do Ruby, "File" e "Dir".
```

## recurso.rb

```ruby
require "tmpdir"

Dir.mktmpdir do |pasta|
  caminho = File.join(pasta, "log.txt")
  File.open(caminho, "w") { |arquivo| arquivo.puts("sobe a onda") }

  guardado = nil
  primeira = File.open(caminho) do |arquivo|
    guardado = arquivo
    arquivo.gets
  end
  p primeira
  p guardado.closed?
end
```

```output
"sobe a onda\n"
true
```

```notes
8 = "`primeira` recebe o valor do block."
13 = "Fechado quando o block acabou."
```
