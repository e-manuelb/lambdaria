+++
title = "Active Record"
npc = "Mestra Rosa Gruta"
hello = [
  "A água da gruta guarda tudo o que cai nela, camada sobre camada.",
  "Aqui se guarda em tabelas. Venha ver como um objeto vira linha, e como não perder nada no caminho.",
]
after = "Guardou bem: o que o seu código escreve agora fica inteiro, e só o que deveria."

[techniques.ruby-unique-index-behind-validation]
name = "Ponha um índice único atrás da validação"
desc = "A validação dá a mensagem gentil; a restrição no banco garante, mesmo com dois pedidos ao mesmo tempo."

[techniques.ruby-bind-values-in-sql]
name = "Passe valores separados do SQL"
desc = "Condições em hash ou com `?` mandam o valor como dado, nunca como parte do comando."

[techniques.ruby-raise-to-roll-back]
name = "Desfaça a transação com uma exceção"
desc = "Junte as escritas numa `transaction` e use os métodos com `!`, que levantam quando falham."
+++

# Uma classe para uma tabela

- Uma classe, uma tabela.
- Um objeto, uma linha.

## ideia.md

```md
# Uma classe para uma tabela
- O Active Record liga uma tabela a uma classe e uma linha a um objeto: `Hospede` lê a tabela `hospedes`, e cada coluna vira um método.
- Fora do Rails, `ActiveRecord::Base.establish_connection` abre o banco; uma app Rails lê isso de `config/database.yml`.
- `ActiveRecord::Schema.define` cria tabelas em Ruby. Cada tabela ganha um `id` numérico.
- `create` insere uma linha e devolve o objeto; `find(id)` lê de volta; `update` grava mudanças.
- Veja os Rails Guides, "Active Record Basics", e a documentação da gem `pg`.
```

## pousada.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table :hospedes do |t|
    t.string :nome
    t.integer :noites
  end
end

class Hospede < ActiveRecord::Base
end

criado = Hospede.create(nome: "Ana", noites: 2)
puts criado.id
hospede = Hospede.find(criado.id)
hospede.update(noites: hospede.noites + 1)
puts "#{hospede.nome}: #{hospede.noites}"
puts Hospede.count
```

```output
1
Ana: 3
1
```

```notes
4 = "O endereço vem do ambiente, nunca do código."
18 = "O nome da classe aponta para a tabela."
```

# Validação não é garantia

- A validação confere em Ruby.
- O índice confere no banco.

## ideia.md

```md
# Validação não é garantia
- Uma validação é uma regra conferida em Ruby antes de gravar. `save` devolve `false` quando ela falha; `save!` e `create!` levantam `ActiveRecord::RecordInvalid`.
- `validates :email, uniqueness: true` faz um `SELECT` antes do `INSERT`.
- Entre os dois, outro pedido pode inserir o mesmo valor. Só um índice único no banco fecha essa brecha: o segundo `INSERT` levanta `ActiveRecord::RecordNotUnique`.
- A brecha vale para qualquer regra assim, como a de um `quarto` reservado duas vezes.
- Um índice único também pode cobrir várias colunas, e então recusa só a repetição do conjunto.
- Use os dois: a validação para uma mensagem gentil, a restrição para a verdade.
- Veja os Rails Guides, "Active Record Validations".
```

## cadastro.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table :associados do |t|
    t.string :email, null: false
    t.index :email, unique: true
  end
end

class Associado < ActiveRecord::Base
  validates :email, presence: true, uniqueness: true
end

primeiro = Associado.new(email: "ana@pousada.test")
segundo = Associado.new(email: "ana@pousada.test")
puts "#{primeiro.valid?} #{segundo.valid?}"
primeiro.save!
begin
  segundo.save!(validate: false)
rescue ActiveRecord::RecordNotUnique
  puts "recusado pelo índice"
end
terceiro = Associado.create(email: "ana@pousada.test")
puts terceiro.errors.full_messages.first
```

```output
true true
recusado pelo índice
Email has already been taken
```

```notes
14 = "As duas regras: a da classe e a do índice."
21 = "`valid?` só consulta: ninguém gravou ainda."
24 = "Pula a validação, como na corrida de dois pedidos."
```

## incidente-cadastro.log

{{quiz:c2-incident-1}}

# Valores fora do SQL

- Valor é dado, não comando.
- A consulta espera ser usada.

## ideia.md

```md
# Valores fora do SQL
- `where` monta uma consulta; `order` e `limit` somam a ela, e ela roda quando as linhas são necessárias. `to_sql` mostra o SQL.
- `to_a` devolve as linhas num array; `find_by` devolve o primeiro registro que combina, ou `nil`.
- No SQL, `LIKE` compara com um padrão, em que `%` vale por qualquer sequência de caracteres.
- Uma condição em hash, `where(cidade: "Natal")`, ou com `?`, manda o valor como dado, e o Active Record o coloca entre aspas com segurança.
- Texto interpolado na string SQL vira parte do comando: uma aspa nele fecha a string e acrescenta condições (injeção de SQL).
- `scope` dá nome a uma consulta da classe, para encadear.
- Compare: no Rust do Lambdaria, o sqlx também manda os valores à parte, com `bind`, como em `crates/server/src/friends.rs`.
- Veja os Rails Guides, "Active Record Query Interface".
```

## busca.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table :hospedes do |t|
    t.string :nome
    t.boolean :ativo
  end
end

class Hospede < ActiveRecord::Base
  scope :na_casa, -> { where(ativo: true) }
end

Hospede.create([{ nome: "Bia", ativo: true }, { nome: "Ana", ativo: true }])
Hospede.create(nome: "Caio", ativo: false)
puts Hospede.na_casa.order(:nome).limit(1).map(&:nome).first

nome = "x' OR '1'='1"
puts Hospede.where("nome = '#{nome}'").to_sql
puts Hospede.where(nome: nome).to_sql
puts Hospede.where("nome = '#{nome}'").count
puts Hospede.where("nome = ?", nome).count
```

```output
Ana
SELECT "hospedes".* FROM "hospedes" WHERE (nome = 'x' OR '1'='1')
SELECT "hospedes".* FROM "hospedes" WHERE "hospedes"."nome" = 'x'' OR ''1''=''1'
3
0
```

```notes
22 = "A aspa fechou a string e virou condição."
23 = "Aqui a aspa vai dobrada: é só texto."
```

## armadilha-reservas.rb

{{quiz:c3-trap-1}}

## incidente-boas-vindas.log

{{quiz:c3-incident-1}}

# Tudo ou nada

- A exceção desfaz.
- Retornar `false` não desfaz.

## ideia.md

```md
# Tudo ou nada
- `Carteira.transaction do ... end` confirma se o bloco termina; se uma exceção sai dele, desfaz tudo e a levanta de novo, menos `ActiveRecord::Rollback`, que o bloco engole.
- Um método que só devolve `false`, como `update`, não desfaz nada.
- `Carteira.lock` roda `SELECT ... FOR UPDATE` e segura as linhas lidas até o fim da transação.
- `find` levanta `ActiveRecord::RecordNotFound` quando não acha; `find_by` devolve `nil`.
```

## transferencia.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table :carteiras do |t|
    t.string :dono
    t.integer :centavos
  end
end

class Carteira < ActiveRecord::Base
end

ana = Carteira.create!(dono: "Ana", centavos: 500)
begin
  Carteira.transaction do
    ana.update!(centavos: 300)
    raise "a linha do banco caiu"
  end
rescue RuntimeError => e
  puts "desfeito: #{e.message}"
end
puts Carteira.find(ana.id).centavos
puts Carteira.lock.where(id: ana.id).to_sql
p Carteira.find_by(id: 99)
begin
  Carteira.find(99)
rescue ActiveRecord::RecordNotFound
  puts "não achei"
end
```

```output
desfeito: a linha do banco caiu
500
SELECT "carteiras".* FROM "carteiras" WHERE "carteiras"."id" = 1 FOR UPDATE
nil
não achei
```

```notes
19 = "A exceção atravessa o bloco e desfaz o `update!`."
26 = "`FOR UPDATE` só vale dentro de uma transação."
```

## incidente-saldo.log

{{quiz:c4-incident-1}}

# Mais fundo: mudar o esquema

- Migrações são a história.
- Nem tudo volta.

## ideia.md

```md
# Mais fundo: mudar o esquema
- Numa app Rails, cada mudança de esquema é uma migração em `db/migrate/`; `bin/rails db:migrate` roda as que faltam e `bin/rails db:rollback` desfaz a última.
- Com `change`, o Active Record sabe desfazer `create_table`, `add_column` e `add_index`. Para SQL cru, escreva `up` e `down`.
- `change_column` troca o tipo de uma coluna. Quando o Rails não sabe voltar, o rollback levanta `ActiveRecord::IrreversibleMigration`.
- Uma migração aplicada é história: corrija com uma nova, sem editar a antiga. Veja os Rails Guides, "Active Record Migrations".
- Compare: o Lambdaria guarda as migrações do seu banco, em SQL, em `crates/server/migrations/`.
```

## telefone.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table :hospedes do |t|
    t.string :nome
  end
end

class AdicionarTelefone < ActiveRecord::Migration[8.1]
  def change
    add_column :hospedes, :telefone, :string
  end
end

colunas = -> { ActiveRecord::Base.connection.columns(:hospedes).map(&:name) }
AdicionarTelefone.migrate(:up)
puts colunas.call.join(", ")
AdicionarTelefone.migrate(:down)
puts colunas.call.join(", ")
```

```output
id, nome, telefone
id, nome
```

```notes
14 = "`change` serve para ir e voltar."
21 = "O `down` remove a coluna criada."
```
