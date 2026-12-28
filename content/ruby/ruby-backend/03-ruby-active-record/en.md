+++
title = "Active Record"
npc = "Master Rosa Gruta"
hello = [
  "The water in the grotto keeps whatever falls into it, layer upon layer.",
  "Here we keep things in tables. Come see how an object becomes a row, and how to lose nothing on the way.",
]
after = "Well kept: what your code writes now stays whole, and only what should."

[techniques.ruby-unique-index-behind-validation]
name = "Put a unique index behind the validation"
desc = "The validation gives the kind message; the database constraint is the guarantee, even with two requests at once."

[techniques.ruby-bind-values-in-sql]
name = "Pass values apart from the SQL"
desc = "Hash conditions or `?` placeholders send a value as data, never as part of the command."

[techniques.ruby-raise-to-roll-back]
name = "Roll back with an exception"
desc = "Put related writes in one `transaction` and use the `!` methods, which raise when they fail."
+++

# A class for a table

- One class, one table.
- One object, one row.

## ideia.md

```md
# A class for a table
- Active Record ties a table to a class and a row to an object: `Guest` reads the table `guests`, and each column becomes a method.
- Outside Rails, `ActiveRecord::Base.establish_connection` opens the database; a Rails app reads this from `config/database.yml`.
- `ActiveRecord::Schema.define` creates tables in Ruby. Every table gets a numeric `id`.
- `create` inserts a row and returns the object; `find(id)` reads it back; `update` saves changes.
- See the Rails Guides, "Active Record Basics", and the `pg` gem docs.
```

## lodge.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table :guests do |t|
    t.string :name
    t.integer :nights
  end
end

class Guest < ActiveRecord::Base
end

created = Guest.create(name: "Ana", nights: 2)
puts created.id
guest = Guest.find(created.id)
guest.update(nights: guest.nights + 1)
puts "#{guest.name}: #{guest.nights}"
puts Guest.count
```

```output
1
Ana: 3
1
```

```notes
4 = "The address comes from the environment, never from the code."
18 = "The class name points to the table."
```

# Validation is no guarantee

- The validation checks in Ruby.
- The index checks in the database.

## ideia.md

```md
# Validation is no guarantee
- A validation is a rule checked in Ruby before writing. `save` returns `false` when it fails; `save!` and `create!` raise `ActiveRecord::RecordInvalid`.
- `validates :email, uniqueness: true` runs a `SELECT` before the `INSERT`.
- Between the two, another request may insert the same value. Only a unique index in the database closes that gap: the second `INSERT` raises `ActiveRecord::RecordNotUnique`.
- The gap applies to any rule like that, such as a `room` booked twice.
- A unique index may also cover several columns, and then refuses only a repeat of the whole set.
- Use both: the validation for a kind message, the constraint for the truth.
- See the Rails Guides, "Active Record Validations".
```

## signup.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table :members do |t|
    t.string :email, null: false
    t.index :email, unique: true
  end
end

class Member < ActiveRecord::Base
  validates :email, presence: true, uniqueness: true
end

first = Member.new(email: "ana@lodge.test")
second = Member.new(email: "ana@lodge.test")
puts "#{first.valid?} #{second.valid?}"
first.save!
begin
  second.save!(validate: false)
rescue ActiveRecord::RecordNotUnique
  puts "refused by the index"
end
third = Member.create(email: "ana@lodge.test")
puts third.errors.full_messages.first
```

```output
true true
refused by the index
Email has already been taken
```

```notes
14 = "Both rules: the class one and the index one."
21 = "`valid?` only asks: nobody has written yet."
24 = "Skips the validation, as two racing requests would."
```

## incident-signup.log

{{quiz:c2-incident-1}}

# Values apart from the SQL

- A value is data, not a command.
- A query waits to be used.

## ideia.md

```md
# Values apart from the SQL
- `where` builds a query; `order` and `limit` add to it, and it runs when the rows are needed. `to_sql` shows the SQL.
- `to_a` returns the rows in an array; `find_by` returns the first matching record, or `nil`.
- In SQL, `LIKE` compares with a pattern, where `%` stands for any run of characters.
- A hash condition, `where(city: "Natal")`, or one with `?`, sends the value as data, and Active Record quotes it safely.
- Text interpolated into the SQL string becomes part of the command: a quote in it closes the string and adds conditions (SQL injection).
- `scope` names a query on the class, so it can be chained.
- Compare: in Lambdaria's Rust, sqlx also sends values apart, with `bind`, as in `crates/server/src/friends.rs`.
- See the Rails Guides, "Active Record Query Interface".
```

## search.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table :guests do |t|
    t.string :name
    t.boolean :active
  end
end

class Guest < ActiveRecord::Base
  scope :staying, -> { where(active: true) }
end

Guest.create([{ name: "Bia", active: true }, { name: "Ana", active: true }])
Guest.create(name: "Caio", active: false)
puts Guest.staying.order(:name).limit(1).map(&:name).first

name = "x' OR '1'='1"
puts Guest.where("name = '#{name}'").to_sql
puts Guest.where(name: name).to_sql
puts Guest.where("name = '#{name}'").count
puts Guest.where("name = ?", name).count
```

```output
Ana
SELECT "guests".* FROM "guests" WHERE (name = 'x' OR '1'='1')
SELECT "guests".* FROM "guests" WHERE "guests"."name" = 'x'' OR ''1''=''1'
3
0
```

```notes
22 = "The quote closed the string and became a condition."
23 = "Here the quote is doubled: it is only text."
```

## trap-bookings.rb

{{quiz:c3-trap-1}}

## incident-welcome.log

{{quiz:c3-incident-1}}

# All or nothing

- An exception undoes.
- Returning `false` does not.

## ideia.md

```md
# All or nothing
- `Account.transaction do ... end` commits if the block ends; if an exception leaves it, everything is rolled back and the exception goes on, except `ActiveRecord::Rollback`, which the block swallows.
- A method that only returns `false`, such as `update`, rolls nothing back.
- `Account.lock` runs `SELECT ... FOR UPDATE` and holds the rows it reads until the transaction ends.
- `find` raises `ActiveRecord::RecordNotFound` when nothing is there; `find_by` returns `nil`.
```

## transfer.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table :accounts do |t|
    t.string :owner
    t.integer :cents
  end
end

class Account < ActiveRecord::Base
end

ana = Account.create!(owner: "Ana", cents: 500)
begin
  Account.transaction do
    ana.update!(cents: 300)
    raise "the bank line dropped"
  end
rescue RuntimeError => e
  puts "rolled back: #{e.message}"
end
puts Account.find(ana.id).cents
puts Account.lock.where(id: ana.id).to_sql
p Account.find_by(id: 99)
begin
  Account.find(99)
rescue ActiveRecord::RecordNotFound
  puts "not found"
end
```

```output
rolled back: the bank line dropped
500
SELECT "accounts".* FROM "accounts" WHERE "accounts"."id" = 1 FOR UPDATE
nil
not found
```

```notes
19 = "The exception crosses the block and undoes the `update!`."
26 = "`FOR UPDATE` only matters inside a transaction."
```

## incident-balance.log

{{quiz:c4-incident-1}}

# Going deeper: changing the schema

- Migrations are the history.
- Not everything goes back.

## ideia.md

```md
# Going deeper: changing the schema
- In a Rails app each schema change is a migration in `db/migrate/`; `bin/rails db:migrate` runs the missing ones and `bin/rails db:rollback` undoes the last.
- With `change`, Active Record knows how to undo `create_table`, `add_column` and `add_index`. For raw SQL, write `up` and `down`.
- `change_column` changes the type of a column. When Rails does not know the way back, the rollback raises `ActiveRecord::IrreversibleMigration`.
- An applied migration is history: fix it with a new one, without editing the old. See the Rails Guides, "Active Record Migrations".
- Compare: Lambdaria keeps its database migrations, in SQL, in `crates/server/migrations/`.
```

## phone.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table :guests do |t|
    t.string :name
  end
end

class AddPhone < ActiveRecord::Migration[8.1]
  def change
    add_column :guests, :phone, :string
  end
end

columns = -> { ActiveRecord::Base.connection.columns(:guests).map(&:name) }
AddPhone.migrate(:up)
puts columns.call.join(", ")
AddPhone.migrate(:down)
puts columns.call.join(", ")
```

```output
id, name, phone
id, name
```

```notes
14 = "`change` works both ways."
21 = "`down` removes the column it added."
```
