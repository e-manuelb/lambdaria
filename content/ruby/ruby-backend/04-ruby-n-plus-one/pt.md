+++
title = "O problema N+1"
npc = "Mestre Silas Cascata"
hello = [
  "Uma cachoeira se conta pela queda, não pelas gotas.",
  "Sua página busca gota por gota? Vamos contar as viagens ao banco e juntar a água.",
]
after = "Agora você conta antes de acreditar, e traz a água em poucas quedas."

[techniques.ruby-count-the-queries]
name = "Conte as consultas"
desc = "Assine `sql.active_record` e veja quantas viagens um trecho faz, em vez de adivinhar."

[techniques.ruby-preload-the-association]
name = "Carregue a associação de uma vez"
desc = "`includes`, `preload` ou `eager_load` trazem o que o laço vai usar, sem uma consulta por item."

[techniques.ruby-load-only-what-you-use]
name = "Traga só o que vai usar"
desc = "`pluck`, `exists?` e `size` evitam montar objetos ou contar de novo sem precisar."

[techniques.ruby-batches-for-large-tables]
name = "Percorra tabelas grandes em lotes"
desc = "`find_each` lê um lote por vez pela chave primária, sem trazer a tabela toda para a memória."
+++

# Conte as viagens

- Cada consulta é uma viagem.
- Meça contando, não pelo relógio.

## ideia.md

```md
# Conte as viagens
- O Active Record publica um evento `sql.active_record` para cada SQL que roda; `ActiveSupport::Notifications.subscribed` escuta enquanto um bloco executa.
- Eventos com o nome `SCHEMA` leem a estrutura das tabelas; pule-os ao contar.
- Uma consulta como `Hospede.all` só viaja quando as linhas são pedidas.
- Conte consultas, não milissegundos: o número é o mesmo em qualquer máquina.
- Veja os Rails Guides, "Active Support Instrumentation".
```

## contando.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table(:hospedes) { |t| t.string :nome }
  create_table :reservas do |t|
    t.belongs_to :hospede
    t.boolean :paga
  end
end

class Hospede < ActiveRecord::Base
  has_many :reservas
end

class Reserva < ActiveRecord::Base
  belongs_to :hospede
end

def contar_consultas(&)
  total = 0
  listen = ->(event) { total += 1 unless event.payload[:name] == "SCHEMA" }
  ActiveSupport::Notifications.subscribed(listen, "sql.active_record", &)
  total
end

%w[Ana Bia Caio].each do |nome|
  Hospede.create!(nome: nome).reservas.create!(paga: nome == "Ana")
end

puts "all: #{contar_consultas { Hospede.all }}"
puts "to_a: #{contar_consultas { Hospede.all.to_a }}"
puts "find duas vezes: #{contar_consultas { 2.times { Hospede.find(1) } }}"
```

```output
all: 0
to_a: 1
find duas vezes: 2
```

```notes
5 = "Tabelas pequenas, criadas em Ruby."
23 = "As consultas de esquema não contam."
```

# Uma consulta por linha

- Um laço esconde as viagens.
- Carregue antes de percorrer.

## ideia.md

```md
# Uma consulta por linha
- Ler `reserva.hospede` numa reserva recém-buscada dispara um `SELECT`. Num laço são 1 consulta para a lista mais 1 por linha: o problema N+1.
- `includes(:hospede)` avisa antes o que o laço vai usar; o Active Record busca tudo junto.
- Para descer mais um nível, passe um hash: a chave é a primeira associação, o valor é a seguinte.
- Compare: o mestre de N+1 do núcleo (`orm-jpa-n1`) mostra o mesmo problema em JPA.
```

## reservas.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table(:hospedes) { |t| t.string :nome }
  create_table :reservas do |t|
    t.belongs_to :hospede
    t.boolean :paga
  end
end

class Hospede < ActiveRecord::Base
  has_many :reservas
end

class Reserva < ActiveRecord::Base
  belongs_to :hospede
end

def contar_consultas(&)
  total = 0
  listen = ->(event) { total += 1 unless event.payload[:name] == "SCHEMA" }
  ActiveSupport::Notifications.subscribed(listen, "sql.active_record", &)
  total
end

%w[Ana Bia Caio].each do |nome|
  Hospede.create!(nome: nome).reservas.create!(paga: nome == "Ana")
end

uma_a_uma = contar_consultas do
  Reserva.order(:id).each { it.hospede.nome }
end
juntas = contar_consultas do
  Reserva.includes(:hospede).order(:id).each { it.hospede.nome }
end
puts "uma a uma: #{uma_a_uma}"
puts "com includes: #{juntas}"
```

```output
uma a uma: 4
com includes: 2
```

```notes
33 = "Cada volta busca o hóspede."
36 = "Os hóspedes vêm de uma vez."
```

## incidente-listagem.log

{{quiz:c2-incident-1}}

# Três jeitos de carregar

- `preload` separa, `eager_load` junta.
- `includes` escolhe.

## ideia.md

```md
# Três jeitos de carregar
- `preload` usa uma consulta por tabela; `eager_load` usa um `LEFT OUTER JOIN` e traz tudo numa só.
- `includes` age como `preload`, mas muda para o `JOIN` quando uma condição em hash cita a tabela unida. Com condição em string, diga `references(:reservas)`.
- `joins` e `left_joins` só fazem o `JOIN`, para filtrar ou ordenar, sem carregar a associação.
- `strict_loading` faz a leitura preguiçosa de uma associação levantar erro, para o N+1 aparecer em desenvolvimento.
- Veja os Rails Guides, "Active Record Query Interface".
```

## estrategias.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table(:hospedes) { |t| t.string :nome }
  create_table :reservas do |t|
    t.belongs_to :hospede
    t.boolean :paga
  end
end

class Hospede < ActiveRecord::Base
  has_many :reservas
end

class Reserva < ActiveRecord::Base
  belongs_to :hospede
end

%w[Ana Bia Caio].each do |nome|
  Hospede.create!(nome: nome).reservas.create!(paga: nome == "Ana")
end

def formas(&)
  lista = []
  ouvir = ->(e) { lista << e.payload[:sql] unless e.payload[:name] == "SCHEMA" }
  ActiveSupport::Notifications.subscribed(ouvir, "sql.active_record", &)
  lista.map { it.include?("JOIN") ? "join" : "select" }.join(" + ")
end

pagas = Hospede.includes(:reservas).where(reservas: { paga: true })
puts "preload: #{formas { Hospede.preload(:reservas).to_a }}"
puts "eager_load: #{formas { Hospede.eager_load(:reservas).to_a }}"
puts "includes: #{formas { Hospede.includes(:reservas).to_a }}"
puts "includes com filtro: #{formas { pagas.to_a }}"
begin
  Hospede.strict_loading.first.reservas.to_a
rescue ActiveRecord::StrictLoadingViolationError
  puts "bloqueado"
end
```

```output
preload: select + select
eager_load: join
includes: select + select
includes com filtro: join
bloqueado
```

```notes
32 = "Ainda não viajou."
38 = "Aqui a leitura preguiçosa vira erro."
```

## incidente-cidade.log

{{quiz:c3-incident-1}}

# Só o necessário

- Nem tudo precisa virar objeto.
- Tabela grande se lê em lotes.

## ideia.md

```md
# Só o necessário
- `pluck(:nome)` devolve só os valores; `select` escolhe colunas mas ainda monta objetos; `exists?` pergunta sem carregar.
- `count` sem bloco consulta o banco, mesmo numa associação carregada. `size` e `length` usam o que já está carregado.
- `find_each` lê em lotes, na ordem da chave primária (mil por lote, ajustável com `batch_size`).
- Um contador em coluna (`counter_cache: true` no `belongs_to`) evita contar a cada vez.
- Veja os Rails Guides, "Active Record Associations".
```

## enxuto.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table(:hospedes) { |t| t.string :nome }
  create_table :reservas do |t|
    t.belongs_to :hospede
    t.boolean :paga
  end
end

class Hospede < ActiveRecord::Base
  has_many :reservas
end

class Reserva < ActiveRecord::Base
  belongs_to :hospede
end

def contar_consultas(&)
  total = 0
  listen = ->(event) { total += 1 unless event.payload[:name] == "SCHEMA" }
  ActiveSupport::Notifications.subscribed(listen, "sql.active_record", &)
  total
end

%w[Ana Bia Caio].each do |nome|
  Hospede.create!(nome: nome).reservas.create!(paga: nome == "Ana")
end

p Hospede.order(:id).pluck(:nome)
puts Hospede.exists?(nome: "Bia")

ana = Hospede.find_by!(nome: "Ana")
lidas = ana.reservas.load
puts "count: #{contar_consultas { lidas.count }}"
puts "size: #{contar_consultas { lidas.size }}"
puts "lotes: #{contar_consultas { Hospede.find_each(batch_size: 2) { it.nome.upcase } }}"
```

```output
["Ana", "Bia", "Caio"]
true
count: 1
size: 0
lotes: 2
```

```notes
36 = "`load` traz as linhas agora."
39 = "Três hóspedes, de dois em dois."
```

## armadilha-contagem.rb

{{quiz:c4-trap-1}}

## incidente-noturno.log

{{quiz:c4-incident-1}}

# Mais fundo: o índice e o plano

- Sem índice, o banco lê tudo.
- `EXPLAIN` mostra o caminho.

## ideia.md

```md
# Mais fundo: o índice e o plano
- Carregar de uma vez filtra pela chave estrangeira; um índice nela evita ler a tabela inteira.
- Numa migração, `t.belongs_to` já cria esse índice; uma coluna comum como `t.integer` não.
- `lower` é a função do SQL que passa um texto para minúsculas.
- `EXPLAIN` mostra o plano que o PostgreSQL pretende usar. `Seq Scan` lê todas as linhas.
- O exemplo desliga a leitura sequencial só para a tabela vazia revelar o índice; não faça isso em produção.
```

## indice.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table(:reservas) { |t| t.integer :hospede_id }
end

banco = ActiveRecord::Base.connection
sql = "EXPLAIN (COSTS OFF) SELECT * FROM reservas WHERE hospede_id = 7"
plano = -> { banco.select_values(sql).first }
puts plano.call
banco.add_index :reservas, :hospede_id
banco.execute("SET enable_seqscan = off")
puts plano.call
```

```output
Seq Scan on reservas
Bitmap Heap Scan on reservas
```

```notes
13 = "O índice na chave estrangeira."
```
