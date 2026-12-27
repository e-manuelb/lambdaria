+++
title = "Enumerators e sequências preguiçosas"
npc = "Mestre Otto Ampulheta"
hello = [
  "A areia cai um grão por vez. Uma sequência também pode, se você deixar.",
  "Peça o próximo item ou encadeie passos que esperam até alguém precisar.",
]
after = "Bom ritmo. Ande à mão com `next`, devolva um enumerator e deixe o `lazy` parar cedo."

[techniques.next-to-walk-by-hand]
name = "`next` para andar à mão"
desc = "Um `Enumerator` deixa você pegar um item por vez, quando seu código decidir, em vez de dentro de um único block."

[techniques.enum-for-when-there-is-no-block]
name = "`enum_for` quando não há block"
desc = "Um método que cede ainda pode ser encadeado: sem block, devolve um enumerator sobre si mesmo."

[techniques.lazy-for-endless-sequences]
name = "`lazy` para sequências sem fim ou enormes"
desc = "`lazy` passa um item pela cadeia toda antes de pegar o próximo, então uma busca pode parar cedo."
+++

# Andar à mão

- `each` sem block dá um enumerator.
- `next` pega um item.
- No fim, ele levanta erro.

## ideia.md

```md
# Andar à mão
- Chamado sem block, `each` devolve um `Enumerator`, um objeto que lembra onde está.
- `next` devolve o item atual e avança. `peek` o devolve sem avançar. `rewind` volta ao começo.
- Depois do último item, `next` e `peek` levantam `StopIteration`.
- `each` com block continua percorrendo tudo, como antes.
- Veja a documentação do Ruby, "Enumerator".
```

## mares.rb

```ruby
mares = [2, 5, 3].each
p mares.class
p mares.next
p mares.peek
p mares.next
p mares.next
begin
  mares.next
rescue StopIteration => e
  puts e.class
end
mares.rewind
p mares.next
```

```output
Enumerator
2
5
5
3
StopIteration
2
```

```notes
4 = "Olha, não anda."
8 = "Não sobrou nada."
```

## caixotes.rb

```ruby
caixote = %w[sal piche].each
resultado = loop do
  puts "caixote: #{caixote.next}"
end
p resultado
```

```output
caixote: sal
caixote: piche
["sal", "piche"]
```

```notes
2 = "`loop` termina quieto no `StopIteration`."
5 = "Devolve o que o `each` devolveria."
```

## incidente-chamada.log

{{quiz:c1-incident-1}}

# Devolver um enumerator

- `enum_for` monta o enumerator.
- Seu block pode dar o tamanho.

## ideia.md

```md
# Devolver um enumerator
- `return enum_for(:nome) unless block_given?` deixa encadear um método que cede: `map`, `with_index` e o resto funcionam sobre o que ele devolve. `to_enum` é o mesmo método.
- Argumentos depois do nome são repassados quando a passada acontece.
- O block de `enum_for` responde `size` sem percorrer. Sem block, `size` é `nil`.
- Veja a documentação do Ruby, "Kernel" (`enum_for`) e "Enumerator".
```

## comboio.rb

```ruby
class Comboio
  def initialize(*navios) = @navios = navios

  def cada_navio
    return enum_for(:cada_navio) { @navios.size } unless block_given?

    @navios.each { yield it }
    self
  end
end

comboio = Comboio.new("gaivota", "fragata")
passada = comboio.cada_navio
p passada.size
p passada.map(&:upcase)
p(comboio.cada_navio.with_index(1).map { |navio, i| "#{i}. #{navio}" })
```

```output
2
["GAIVOTA", "FRAGATA"]
["1. gaivota", "2. fragata"]
```

```notes
5 = "Sem block: um enumerator."
14 = "Ainda não percorreu."
```

## numeros.rb

```ruby
achados = "a1b22".to_enum(:scan, /\d+/)
p achados.size
p achados.map(&:to_i)
```

```output
nil
[1, 22]
```

```notes
1 = "Todo método que cede pode ser embrulhado."
```

# Sequências geradas

- Um yielder empurra valores.
- `produce` segue uma regra.
- A sequência pode não ter fim.

## ideia.md

```md
# Sequências geradas
- `Enumerator.new { |saida| saida << valor }` produz o que você empurra. Roda só até onde alguém pedir.
- `Enumerator.produce(primeiro) { |anterior| }` dá `primeiro` e depois o que o block devolve para o último valor. Levantar `StopIteration` lá dentro encerra.
- `first`, `take`, `find` e `take_while` puxam só o que precisam.
- `cycle` repete uma coleção sem parar.
- Veja a documentação do Ruby, "Enumerator".
```

## sinos.rb

```ruby
sinos = Enumerator.new do |saida|
  hora = 1
  loop do
    saida << hora
    hora = (hora % 4) + 1
  end
end
p sinos.first(6)
p sinos.next
```

```output
[1, 2, 3, 4, 1, 2]
1
```

```notes
4 = "Espera aqui até pedirem."
8 = "Só seis valores são feitos."
```

## metades.rb

```ruby
passos = Enumerator.produce(20) do |n|
  raise StopIteration if n < 3

  n / 2
end
p passos.to_a
p(Enumerator.produce(1) { it * 2 }.find { it > 100 })
```

```output
[20, 10, 5, 2]
128
```

```notes
2 = "O fim da sequência."
7 = "Para no primeiro que serve."
```

## armadilha-senhas.rb

{{quiz:c3-trap-1}}

# Lazy

- Sem `lazy`, cada passo monta um array.
- Com ele, os itens vão um a um.

## ideia.md

```md
# Lazy
- Numa coleção comum, `map` e `select` montam cada um um array inteiro antes do passo seguinte começar.
- `lazy` devolve um `Enumerator::Lazy`: cada item passa pela cadeia toda antes de o próximo ser pego.
- Nada roda até alguém pedir resultados: `first`, `to_a`, `each`, `find`.
- `first(n)` dá um array; a maioria dos outros passos, `take` inclusive, continua lazy.
- `eager` transforma a cadeia lazy de volta num enumerator comum.
- Compare com Rust: lá os iteradores já são preguiçosos, e nada roda até um consumidor como `collect` puxar.
- Veja a documentação do Ruby, "Enumerator::Lazy".
```

## procurando.rb

```ruby
vistos = 0
quadrados = (1..Float::INFINITY).lazy.map do |n|
  vistos += 1
  n * n
end
p quadrados.select(&:even?).first(3)
p vistos
```

```output
[4, 16, 36]
6
```

```notes
2 = "Nada rodou ainda."
6 = "Puxa só o necessário."
```

## tipos.rb

```ruby
cadeia = (1..4).lazy.map { it * 10 }
p cadeia.class
p cadeia.to_a
p cadeia.eager.class
p cadeia.eager.first(2)
```

```output
Enumerator::Lazy
[10, 20, 30, 40]
Enumerator
[10, 20]
```

```notes
4 = "Já não é lazy."
```

## incidente-exportacao.log

{{quiz:c4-incident-1}}

## incidente-vigia.log

{{quiz:c4-incident-2}}

# Extra: índices e correntes

- `with_index` numera a passada.
- `+` encadeia enumerators.

## ideia.md

```md
# Índices e correntes
- `with_index(inicio)` põe um contador em qualquer enumerator. `each_with_index` sempre começa em 0.
- `a.each + b` faz um `Enumerator::Chain`: percorrê-lo passa pelos dois, sem montar um terceiro array.
- `each_entry` é como `each`, mas junta num array vários valores cedidos de uma vez.
- Veja a documentação do Ruby, "Enumerator" e "Enumerator::Chain".
```

## rotas.rb

```ruby
cais = %w[norte sul]
p cais.each.with_index(1).to_a
p cais.each_with_index.to_a
rota = cais.each + ["leste"]
p rota.class
p rota.to_a
```

```output
[["norte", 1], ["sul", 2]]
[["norte", 0], ["sul", 1]]
Enumerator::Chain
["norte", "sul", "leste"]
```

```notes
2 = "Conta a partir de 1."
4 = "Duas passadas, unidas."
```
