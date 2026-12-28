+++
title = "The N+1 problem"
npc = "Master Silas Cascata"
hello = [
  "A waterfall is counted by its fall, not by its drops.",
  "Does your page fetch drop by drop? Let us count the trips to the database and gather the water.",
]
after = "Now you count before you believe, and bring the water down in few falls."

[techniques.ruby-count-the-queries]
name = "Count the queries"
desc = "Subscribe to `sql.active_record` and see how many trips a piece of code makes, instead of guessing."

[techniques.ruby-preload-the-association]
name = "Load the association at once"
desc = "`includes`, `preload` or `eager_load` bring what the loop will use, without one query per item."

[techniques.ruby-load-only-what-you-use]
name = "Bring only what you use"
desc = "`pluck`, `exists?` and `size` avoid building objects or counting again for nothing."

[techniques.ruby-batches-for-large-tables]
name = "Walk large tables in batches"
desc = "`find_each` reads one batch at a time by primary key, without pulling the whole table into memory."
+++

# Count the trips

- Each query is a trip.
- Measure by counting, not by the clock.

## ideia.md

```md
# Count the trips
- Active Record publishes a `sql.active_record` event for every SQL it runs; `ActiveSupport::Notifications.subscribed` listens while a block runs.
- Events named `SCHEMA` read the structure of tables; skip them when counting.
- A query such as `Guest.all` only travels when the rows are asked for.
- Count queries, not milliseconds: the number is the same on any machine.
- See the Rails Guides, "Active Support Instrumentation".
```

## counting.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table(:guests) { |t| t.string :name }
  create_table :bookings do |t|
    t.belongs_to :guest
    t.boolean :paid
  end
end

class Guest < ActiveRecord::Base
  has_many :bookings
end

class Booking < ActiveRecord::Base
  belongs_to :guest
end

def count_queries(&)
  total = 0
  listen = ->(event) { total += 1 unless event.payload[:name] == "SCHEMA" }
  ActiveSupport::Notifications.subscribed(listen, "sql.active_record", &)
  total
end

%w[Ana Bia Caio].each do |name|
  Guest.create!(name: name).bookings.create!(paid: name == "Ana")
end

puts "all: #{count_queries { Guest.all }}"
puts "to_a: #{count_queries { Guest.all.to_a }}"
puts "find twice: #{count_queries { 2.times { Guest.find(1) } }}"
```

```output
all: 0
to_a: 1
find twice: 2
```

```notes
5 = "Small tables, created in Ruby."
23 = "Schema queries do not count."
```

# One query per row

- A loop hides the trips.
- Load before you walk.

## ideia.md

```md
# One query per row
- Reading `booking.guest` on a freshly fetched booking fires a `SELECT`. In a loop that is 1 query for the list plus 1 per row: the N+1 problem.
- `includes(:guest)` says in advance what the loop will use; Active Record fetches it all together.
- To go a level deeper, pass a hash: the key is the first association, the value the next one.
- Compare: the core N+1 master (`orm-jpa-n1`) shows the same problem in JPA.
```

## bookings.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table(:guests) { |t| t.string :name }
  create_table :bookings do |t|
    t.belongs_to :guest
    t.boolean :paid
  end
end

class Guest < ActiveRecord::Base
  has_many :bookings
end

class Booking < ActiveRecord::Base
  belongs_to :guest
end

def count_queries(&)
  total = 0
  listen = ->(event) { total += 1 unless event.payload[:name] == "SCHEMA" }
  ActiveSupport::Notifications.subscribed(listen, "sql.active_record", &)
  total
end

%w[Ana Bia Caio].each do |name|
  Guest.create!(name: name).bookings.create!(paid: name == "Ana")
end

one_by_one = count_queries do
  Booking.order(:id).each { it.guest.name }
end
together = count_queries do
  Booking.includes(:guest).order(:id).each { it.guest.name }
end
puts "one by one: #{one_by_one}"
puts "with includes: #{together}"
```

```output
one by one: 4
with includes: 2
```

```notes
33 = "Each turn fetches the guest."
36 = "The guests come at once."
```

## incident-listing.log

{{quiz:c2-incident-1}}

# Three ways to load

- `preload` splits, `eager_load` joins.
- `includes` chooses.

## ideia.md

```md
# Three ways to load
- `preload` uses one query per table; `eager_load` uses a `LEFT OUTER JOIN` and brings it all in one.
- `includes` acts like `preload`, but switches to the `JOIN` when a hash condition names the joined table. With a string condition, say `references(:bookings)`.
- `joins` and `left_joins` only do the `JOIN`, to filter or sort, without loading the association.
- `strict_loading` makes a lazy read of an association raise, so N+1 shows up in development.
- See the Rails Guides, "Active Record Query Interface".
```

## strategies.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table(:guests) { |t| t.string :name }
  create_table :bookings do |t|
    t.belongs_to :guest
    t.boolean :paid
  end
end

class Guest < ActiveRecord::Base
  has_many :bookings
end

class Booking < ActiveRecord::Base
  belongs_to :guest
end

%w[Ana Bia Caio].each do |name|
  Guest.create!(name: name).bookings.create!(paid: name == "Ana")
end

def shapes(&)
  list = []
  listen = ->(e) { list << e.payload[:sql] unless e.payload[:name] == "SCHEMA" }
  ActiveSupport::Notifications.subscribed(listen, "sql.active_record", &)
  list.map { it.include?("JOIN") ? "join" : "select" }.join(" + ")
end

paid = Guest.includes(:bookings).where(bookings: { paid: true })
puts "preload: #{shapes { Guest.preload(:bookings).to_a }}"
puts "eager_load: #{shapes { Guest.eager_load(:bookings).to_a }}"
puts "includes: #{shapes { Guest.includes(:bookings).to_a }}"
puts "filtered includes: #{shapes { paid.to_a }}"
begin
  Guest.strict_loading.first.bookings.to_a
rescue ActiveRecord::StrictLoadingViolationError
  puts "blocked"
end
```

```output
preload: select + select
eager_load: join
includes: select + select
filtered includes: join
blocked
```

```notes
32 = "Has not travelled yet."
38 = "Here the lazy read becomes an error."
```

## incident-city.log

{{quiz:c3-incident-1}}

# Only what you need

- Not everything must become an object.
- Read a large table in batches.

## ideia.md

```md
# Only what you need
- `pluck(:name)` returns only the values; `select` picks columns but still builds objects; `exists?` asks without loading.
- `count` without a block asks the database, even for a loaded association. `size` and `length` use what is already loaded.
- `find_each` reads in batches, in primary key order (a thousand per batch, change it with `batch_size`).
- A counter column (`counter_cache: true` on the `belongs_to`) avoids counting every time.
- See the Rails Guides, "Active Record Associations".
```

## lean.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table(:guests) { |t| t.string :name }
  create_table :bookings do |t|
    t.belongs_to :guest
    t.boolean :paid
  end
end

class Guest < ActiveRecord::Base
  has_many :bookings
end

class Booking < ActiveRecord::Base
  belongs_to :guest
end

def count_queries(&)
  total = 0
  listen = ->(event) { total += 1 unless event.payload[:name] == "SCHEMA" }
  ActiveSupport::Notifications.subscribed(listen, "sql.active_record", &)
  total
end

%w[Ana Bia Caio].each do |name|
  Guest.create!(name: name).bookings.create!(paid: name == "Ana")
end

p Guest.order(:id).pluck(:name)
puts Guest.exists?(name: "Bia")

ana = Guest.find_by!(name: "Ana")
loaded = ana.bookings.load
puts "count: #{count_queries { loaded.count }}"
puts "size: #{count_queries { loaded.size }}"
puts "batches: #{count_queries { Guest.find_each(batch_size: 2) { it.name.upcase } }}"
```

```output
["Ana", "Bia", "Caio"]
true
count: 1
size: 0
batches: 2
```

```notes
36 = "`load` brings the rows now."
39 = "Three guests, two by two."
```

## trap-count.rb

{{quiz:c4-trap-1}}

## incident-nightly.log

{{quiz:c4-incident-1}}

# Going deeper: the index and the plan

- Without an index the database reads it all.
- `EXPLAIN` shows the way.

## ideia.md

```md
# Going deeper: the index and the plan
- Loading at once filters by the foreign key; an index on it avoids reading the whole table.
- In a migration, `t.belongs_to` already creates that index; a plain column such as `t.integer` does not.
- `lower` is the SQL function that turns a text into lowercase.
- `EXPLAIN` shows the plan PostgreSQL intends to use. `Seq Scan` reads every row.
- The example turns sequential scans off only so the empty table reveals the index; do not do that in production.
```

## index_plan.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Migration.verbose = false
ActiveRecord::Schema.define do
  create_table(:bookings) { |t| t.integer :guest_id }
end

db = ActiveRecord::Base.connection
sql = "EXPLAIN (COSTS OFF) SELECT * FROM bookings WHERE guest_id = 7"
plan = -> { db.select_values(sql).first }
puts plan.call
db.add_index :bookings, :guest_id
db.execute("SET enable_seqscan = off")
puts plan.call
```

```output
Seq Scan on bookings
Bitmap Heap Scan on bookings
```

```notes
13 = "The index on the foreign key."
```
