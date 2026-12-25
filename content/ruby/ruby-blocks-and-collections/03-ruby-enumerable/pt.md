+++
title = "Enumerable"
npc = "Mestra Iara Peneira"
hello = [
  "Você tem uma peneira cheia de peixes. Pode contar um a um ou fazer a pergunta certa.",
  "Aprenda o que cada pergunta devolve, e seus laços ficam curtos.",
]
after = "Bem peneirado. Conte com `tally`, leve o resultado com `each_with_object` e dê um `each` às suas coleções."

[techniques.tally-and-group-by-over-manual-counters]
name = "`tally` e `group_by` em vez de contadores à mão"
desc = "Para contar ou separar itens em montes, peça pelo nome em vez de manter um hash à mão."

[techniques.each-with-object-to-build-a-result]
name = "`each_with_object` para montar um resultado"
desc = "Quando uma passada monta um hash ou uma lista, deixe o `each_with_object` carregá-lo, em vez de encher de dentro do `map` um objeto de fora."

[techniques.include-enumerable-with-one-each]
name = "`include Enumerable` com um só `each`"
desc = "Uma classe que cede seus itens em `each` ganha toda a família de métodos de coleção."
+++

# Transformar

- `map` muda cada item.
- `select` e `reject` escolhem.
- `each` é para efeitos.

## ideia.md

```md
# Transformar
- `map` monta um array novo com o que o block dá para cada item. O original fica.
- `select` mantém os itens que o block aprova; `reject` os descarta.
- `filter_map` transforma e fica só com os resultados que não são `nil` nem `false`.
- `flat_map` transforma e abre um nível dos resultados. `compact` tira os itens `nil`.
- `each` é para efeitos, como imprimir. Ele devolve a coleção que percorreu.
- Veja a documentação do Ruby, "Enumerable".
```

## transformando.rb

```ruby
fundos = [3, 8, 5]
p(fundos.map { it * 2 })
p fundos.select(&:odd?)
p fundos.reject(&:odd?)
p(fundos.filter_map { it * 10 if it > 4 })
p fundos
```

```output
[6, 16, 10]
[3, 5]
[8]
[80, 50]
[3, 8, 5]
```

```notes
2 = "Mesmo tamanho, valores novos."
5 = "Transforma e já tira as falhas."
```

## tripulacoes.rb

```ruby
equipes = { "gaivota" => %w[Ada Bo], "fragata" => ["Caio"] }
p(equipes.map { |barco, equipe| "#{barco}: #{equipe.size}" })
p(equipes.flat_map { |_barco, equipe| equipe })
p(equipes.map { |_barco, equipe| equipe })
```

```output
["gaivota: 2", "fragata: 1"]
["Ada", "Bo", "Caio"]
[["Ada", "Bo"], ["Caio"]]
```

```notes
3 = "Uma lista só."
4 = "Um array por barco."
```

## armadilha-envio.rb

{{quiz:c1-trap-1}}

# Reduzir

- `reduce` dobra a lista num valor.
- `tally` conta.
- `group_by` separa em montes.

## ideia.md

```md
# Reduzir
- `reduce(inicio) { |acumulado, item| }` entrega ao block o valor corrente e cada item; o que ele dá é o próximo valor corrente. Sem início, o primeiro item é o valor inicial. `inject` é o mesmo método.
- `sum` soma, começando em 0. `count` com block conta os itens que ele aprova.
- `min_by` e `max_by` devolvem o item cujo resultado do block é o menor ou o maior.
- `tally` devolve um hash de cada item para quantas vezes ele aparece.
- `group_by` devolve um hash do que o block dá para a lista desses itens. `partition` devolve duas listas: os aprovados e o resto.
- Veja a documentação do Ruby, "Enumerable".
```

## reduzindo.rb

```ruby
cargas = [4, 9, 2]
p(cargas.reduce(100) { |resta, carga| resta - carga })
p(cargas.reduce { |total, carga| total * carga })
p cargas.sum
p cargas.count(&:even?)
p(cargas.max_by { 10 - it })
```

```output
85
72
15
2
2
```

```notes
2 = "Começa em 100."
3 = "Começa no primeiro item."
6 = "A maior folga até 10 é a da menor carga."
```

## separando.rb

```ruby
carga = %w[atum sal atum mel sal atum]
p carga.tally
p carga.group_by(&:length)
longos, curtos = carga.partition { it.length > 3 }
p longos
p curtos
```

```output
{"atum" => 3, "sal" => 2, "mel" => 1}
{4 => ["atum", "atum", "atum"], 3 => ["sal", "mel", "sal"]}
["atum", "atum", "atum"]
["sal", "mel", "sal"]
```

```notes
2 = "Item e quantidade."
4 = "Duas listas numa passada."
```

## incidente-vendas.log

{{quiz:c2-incident-1}}

# Montar resultados

- `each_with_object` carrega um objeto.
- `each_cons` olha os vizinhos.
- `sort_by` ordena por uma chave.

## ideia.md

```md
# Montar resultados
- `each_with_object(memo) { |item, memo| }` entrega o mesmo objeto a cada volta e o devolve no fim. Serve para montar um hash.
- `map` é para juntar o que o block devolve; não o use para encher algo de fora.
- `each_slice(n)` corta em pedaços de `n`; `each_cons(n)` desliza uma janela de `n` sobre os vizinhos.
- `zip` junta itens pela posição. `sort_by` ordena pelo resultado do block. `uniq` com block fica com o primeiro de cada resultado.
- `group_by` usa o que o block dá como chave.
- Veja a documentação do Ruby, "Enumerable" e "Array".
```

## montando.rb

```ruby
nomes = %w[caio bo ana]
ordem = nomes.each_with_object({}) { |nome, achado| achado[nome] = achado.size + 1 }
p ordem
p nomes.sort_by(&:size)
p(%w[remo lona corda].uniq(&:size))
```

```output
{"caio" => 1, "bo" => 2, "ana" => 3}
["bo", "ana", "caio"]
["remo", "corda"]
```

```notes
2 = "O hash viaja com cada volta."
5 = "Um nome por tamanho."
```

## janelas.rb

```ruby
horas = [6, 9, 12, 15, 18]
p horas.each_slice(2).to_a
p horas.each_cons(3).to_a
p %w[a b c].zip([1, 2])
```

```output
[[6, 9], [12, 15], [18]]
[[6, 9, 12], [9, 12, 15], [12, 15, 18]]
[["a", 1], ["b", 2], ["c", nil]]
```

```notes
2 = "A última fatia fica curta."
4 = "Sem par: `nil`."
```

## incidente-vistoria.log

{{quiz:c3-incident-1}}

# Sua própria coleção

- Escreva um `each`.
- `include Enumerable`.
- `Comparable` pede `<=>`.

## ideia.md

```md
# Sua própria coleção
- Uma classe que define `each`, cedendo seus itens, e diz `include Enumerable` ganha `map`, `select`, `sort`, `include?`, `first` e muitos outros.
- Todos são feitos em cima do seu `each`.
- `sort`, `min` e `max` comparam itens com `<=>`. Uma classe que define `<=>` e inclui `Comparable` ganha também `<`, `>` e `between?`.
- Compare com Rust: o mestre "Iteradores e closures" mostra os adaptadores daquela linguagem, e `crates/content/src/run/mod.rs` encadeia `split`, `map` e `collect` para limpar a saída dos programas.
- Veja a documentação do Ruby, "Enumerable" e "Comparable".
```

## frota.rb

```ruby
class Frota
  include Enumerable

  def initialize(*barcos) = @barcos = barcos

  def each
    @barcos.each { yield it }
    self
  end
end

frota = Frota.new("gaivota", "fragata", "alca")
p frota.map(&:upcase)
p frota.sort
p frota.include?("fragata")
p frota.first(2)
```

```output
["GAIVOTA", "FRAGATA", "ALCA"]
["alca", "fragata", "gaivota"]
true
["gaivota", "fragata"]
```

```notes
2 = "A família toda, de um só `each`."
7 = "Cada barco vai para o block."
```

## postos.rb

```ruby
class Posto
  include Comparable

  attr_reader :pontos

  def initialize(pontos) = @pontos = pontos
  def <=>(other) = pontos <=> other.pontos
  def to_s = "posto #{pontos}"
end

postos = [Posto.new(7), Posto.new(3), Posto.new(9)]
puts postos.min
puts postos.sort.join(", ")
p postos.min < postos.max
```

```output
posto 3
posto 3, posto 7, posto 9
true
```

```notes
7 = "`sort` e `min` perguntam aqui."
14 = "`<` vem de `Comparable`."
```

## incidente-tarefas.log

{{quiz:c4-incident-1}}

# Extra: somar floats

- Floats não são exatos.
- `sum` corrige o desvio.

## ideia.md

```md
# Somar floats
- Um float guarda a maioria das frações decimais só de forma aproximada, então cada soma pode arredondar.
- `sum` em floats anota o que se perdeu a cada passo (soma de Kahan-Babuska) e devolve isso.
- `reduce(:+)` soma passo a passo sem correção.
- Uma soma corrigida ainda é um float. Para dinheiro, guarde centavos inteiros.
- Veja a documentação do Ruby, "Array", o método `sum`.
```

## desvio.rb

```ruby
moedas = [0.1] * 10
p moedas.sum
p moedas.reduce(:+)
p moedas.reduce(:+) < 1.0
p ([10] * 10).sum / 100.0
```

```output
1.0
0.9999999999999999
true
1.0
```

```notes
2 = "Corrigida."
3 = "Desviada."
```
