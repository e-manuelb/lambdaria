+++
title = "Memória e o coletor de lixo"
npc = "Mestra Olga Borbulha"
hello = [
  "Toda bolha desta piscina sobe e some. Algumas do seu programa não somem nunca.",
  "O coletor só leva o que ninguém está segurando.",
]
after = "Muito bem. Agora você conta o que fica, e sabe quem está segurando."

[techniques.ruby-read-gc-stat-deltas]
name = "Ler deltas do `GC.stat`, não totais"
desc = "Ler antes e depois do trabalho, e comparar as duas leituras."

[techniques.ruby-bound-every-cache]
name = "Dar limite a todo cache"
desc = "Todo cache tem tamanho máximo e uma regra para o que sai."

[techniques.ruby-weak-keys-for-object-caches]
name = "Chaves fracas em cache por objeto"
desc = "Com `ObjectSpace::WeakKeyMap`, a entrada do cache não mantém a chave viva por si só."
+++

# Slots e heaps

- Cada objeto ocupa um slot.
- O GC libera os slots que ninguém alcança.

## ideia.md

```md
# Slots e heaps
- O Ruby guarda os objetos em **slots** de tamanho fixo, agrupados em páginas. Há vários **heaps**, cada um com o seu tamanho de slot.
- O que não cabe no slot, como o texto de uma string longa, fica em memória alocada à parte.
- O **coletor de lixo** segue as referências a partir das raízes (constantes, locais, a pilha) e libera o que não alcança.
- `ObjectSpace.count_objects` conta slots por tipo interno; `:T_OBJECT` é a instância de uma classe comum sua. `ObjectSpace.each_object` visita as instâncias vivas de uma classe.
- As contagens incluem coisas que você não criou. Rode `GC.start` antes e compare diferenças.
- Veja a documentação do Ruby, \"ObjectSpace\". Para comparar: o Rust libera no fim do escopo (`Drop`), sem coletor.
```

## vagas.rb

```ruby
class Bilhete
  def initialize(assento) = @assento = assento
end

GC.start
antes = ObjectSpace.count_objects[:T_OBJECT]
bilhetes = Array.new(10_000) { |assento| Bilhete.new(assento) }
depois = ObjectSpace.count_objects[:T_OBJECT]
puts "vagas: #{(depois - antes).round(-3)}"
puts "bilhetes: #{ObjectSpace.each_object(Bilhete).count}"
puts "array: #{bilhetes.size}"
```

```output
vagas: 10000
bilhetes: 10000
array: 10000
```

```notes
9 = "Arredondado: o runtime também aloca um pouco."
10 = "O array ainda segura todos."
```

# Gerações e contadores

- Objetos novos são conferidos com frequência.
- Compare duas leituras.

## ideia.md

```md
# Gerações e contadores
- O GC é **geracional**: a maioria dos objetos morre jovem, então uma coleta **menor** olha só os novos. Quem sobrevive a várias coletas é promovido a **velho**, e só uma coleta **maior** (major) o confere de novo.
- Ele também é **incremental**: a marcação de uma coleta major pode ser dividida em passos pequenos, entre o seu código.
- `GC.compact` junta os objetos, para reduzir a fragmentação. É uma chamada sua, não o padrão.
- `GC.stat` tem contadores desde o início do processo: `total_allocated_objects`, `minor_gc_count`, `major_gc_count`, `compact_count`. Um total sozinho diz pouco; a diferença entre duas leituras diz o que um trabalho fez.
- Veja a documentação do Ruby, \"GC\".
```

## deltas.rb

```ruby
def mudancas
  antes = GC.stat
  yield
  depois = GC.stat
  depois.to_h { |chave, valor| [chave, valor - antes[chave]] }
end

trabalho = mudancas { 100_000.times { Object.new } }
puts "alocados: #{trabalho[:total_allocated_objects].round(-4)}"
completa = mudancas { GC.start }
puts "major: #{completa[:major_gc_count]}"
movida = mudancas { GC.compact }
puts "compactacoes: #{movida[:compact_count]}"
```

```output
alocados: 100000
major: 1
compactacoes: 1
```

```notes
4 = "Uma segunda leitura, para subtrair a primeira."
9 = "Arredondado para a dezena de milhar."
```

## incidente-worker.log

{{quiz:c2-incident-1}}

# Vazamento com coletor

- Alcançável quer dizer guardado.
- Caches precisam de limite.

## ideia.md

```md
# Vazamento com coletor
- Uma linguagem com GC vaza quando algo esquecido ainda referencia objetos. Constantes, variáveis de instância de classe e caches globais vivem enquanto o processo viver.
- Um cache precisa de um máximo e de uma regra para o que sai: descartar a entrada mais antiga (um `Hash` mantém a ordem de inserção) ou expirar por tempo.
- `ObjectSpace::WeakMap` guarda chaves e valores fracamente e acha a chave por **identidade**: o mesmo objeto.
- `ObjectSpace::WeakKeyMap` guarda fracas só as chaves; os valores são fortes. Ela acha a chave por **igualdade**.
- Referência fraca não substitui limite: quando a entrada sai, quem decide é o GC.
- Veja a documentação do Ruby, \"ObjectSpace::WeakMap\" e \"ObjectSpace::WeakKeyMap\".
```

## vazamento.rb

```ruby
class Sensor
  @historico = []
  def self.registrar(item) = @historico << item

  def initialize(id)
    @id = id
    Sensor.registrar(self)
  end
end

10_000.times { |id| Sensor.new(id) }
GC.start
puts "vivos: #{ObjectSpace.each_object(Sensor).count}"
```

```output
vivos: 10000
```

```notes
7 = "A classe guarda uma referência a cada um."
```

## mapas_fracos.rb

```ruby
barco = "Gaivota".dup
gemeo = "Gaivota".dup

por_chave = ObjectSpace::WeakKeyMap.new
por_objeto = ObjectSpace::WeakMap.new
por_chave[barco] = "pier 2"
por_objeto[barco] = "pier 2"

p por_chave[gemeo]
p por_objeto[gemeo]
p por_objeto[barco]
```

```output
"pier 2"
nil
"pier 2"
```

```notes
9 = "Aqui basta uma String igual."
11 = "Aqui tem de ser o mesmo objeto."
```

## armadilha-cotacoes.rb

{{quiz:c3-trap-1}}

## incidente-auditoria.log

{{quiz:c3-incident-1}}

# Memória fora dos slots

- Dados grandes moram fora.
- Liberado não é devolvido.

## ideia.md

```md
# Memória fora dos slots
- Uma String grande ocupa um slot, mais um buffer pedido ao alocador do sistema (`malloc`). As contagens de objetos quase não a notam.
- `ObjectSpace.memsize_of`, do `objspace`, estima os bytes de um objeto.
- A memória residente do processo (**RSS**) não precisa cair depois de uma coleta: o Ruby reaproveita os slots livres, e o alocador pode guardar os buffers liberados para depois.
- Com muitas threads, o alocador da glibc cria várias arenas; `MALLOC_ARENA_MAX` as limita. O **jemalloc** é outro alocador que alguns times usam. Os dois são ideias a medir, não regras.
```

## buffers.rb

```ruby
require "objspace"

GC.start
antes = GC.stat(:total_allocated_objects)
carta = "~" * 5_000_000
criados = GC.stat(:total_allocated_objects) - antes
puts "objetos criados: #{criados < 10}"
puts "mais de 5 MB: #{ObjectSpace.memsize_of(carta) > 5_000_000}"
```

```output
objetos criados: true
mais de 5 MB: true
```

```notes
7 = "Poucos objetos para cinco milhões de bytes."
```

## incidente-exportacao.log

{{quiz:c4-incident-1}}

# Extra: variáveis de ajuste do GC

- Lidas quando o Ruby inicia.
- O padrão costuma estar certo.

## ideia.md

```md
# Extra: variáveis de ajuste do GC
- O GC lê variáveis de ambiente quando o processo inicia, então elas são definidas antes de iniciá-lo.
- `RUBY_GC_HEAP_GROWTH_FACTOR` controla a rapidez com que o heap cresce; `RUBY_GC_MALLOC_LIMIT`, quanta memória de `malloc` dispara uma coleta.
- O padrão costuma estar certo. Uma mudança feita sem medir pode só trocar memória por coletas mais frequentes.
- Mude uma variável de cada vez, com carga real, e compare `GC.stat` e RSS antes e depois.
```

## partida.txt

```text
# definida antes de o processo iniciar
RUBY_GC_HEAP_GROWTH_FACTOR=1.2 bundle exec puma
```
