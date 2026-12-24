+++
title = "Exemplos"
npc = "Mestra Lia"
hello = ["Vamos rodar Ruby."]
after = "Cada saída veio de uma execução."
+++

# Exemplos do executor

- Cada arquivo roda sozinho.

## menu.rb

```ruby
require "rack"
require "rack/test"

app = lambda do |env|
  [200, { "content-type" => "text/plain" }, ["path #{env["PATH_INFO"]}"]]
end

session = Rack::Test::Session.new(app)
session.get("/menu")
puts session.last_response.status
puts session.last_response.body
```

```output
200
path /menu
```

## greetings.rb

```ruby
require "rails"
require "action_controller/railtie"
require "rack/test"

class App < Rails::Application
  config.root = __dir__
  config.eager_load = false
  config.hosts.clear
  config.logger = Logger.new(nil)
  config.secret_key_base = "x" * 64
end

class GreetingsController < ActionController::Base
  def show
    render plain: "Hello, #{params[:name]}!"
  end
end

App.initialize!
App.routes.draw do
  get "/hello/:name", to: "greetings#show"
end

session = Rack::Test::Session.new(App)
session.get("/hello/Ana")
puts session.last_response.status
puts session.last_response.body
```

```output
200
Hello, Ana!
```

## books.rb

```ruby
require "active_record"

ActiveRecord::Base.establish_connection(ENV.fetch("DATABASE_URL"))
ActiveRecord::Schema.verbose = false
ActiveRecord::Schema.define do
  create_table :authors do |t|
    t.string :name
  end
  create_table :books do |t|
    t.references :author
    t.string :title
  end
end

class Author < ActiveRecord::Base
  has_many :books
end

class Book < ActiveRecord::Base
  belongs_to :author
end

%w[Ana Rui].each do |name|
  Author.create!(name: name).books.create!(title: "Book by #{name}")
end

queries = 0
counter = lambda do |*, payload|
  queries += 1 unless %w[SCHEMA TRANSACTION].include?(payload[:name])
end
ActiveSupport::Notifications.subscribed(counter, "sql.active_record") do
  Book.order(:id).each { |book| puts "#{book.title}: #{book.author.name}" }
end
puts "#{queries} queries"
```

```output
Book by Ana: Ana
Book by Rui: Rui
3 queries
```
