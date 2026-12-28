+++
title = "Rails routing and controllers"
npc = "Master Abel Desvio"
hello = [
  "I am the one who throws the switch: each address goes to the right track.",
  "Tell me the method and the path, and I tell you who answers.",
]
after = "Well done. Your paths are clear, and nothing gets in unless it is named."

[techniques.ruby-resources-routes]
name = "Use `resources` for REST routes"
desc = "One line creates the standard routes, and `only:` keeps just the ones that really exist."

[techniques.ruby-strong-parameters]
name = "Strong parameters for every write"
desc = "`params.expect` says which keys get in; the rest stays out."

[techniques.ruby-rescue-from]
name = "`rescue_from` for expected errors"
desc = "A single place turns the exception into a status and a body."
+++

# One file, one app

- A Rails app fits in one file.
- A route points to an action.

## ideia.md

```md
# One file, one app
- A subclass of `Rails::Application` is the app; `initialize!` prepares it.
- `routes.draw` ties method and path to `controller#action`: `get "/x/:id", to: "x#show"`.
- By convention, `"boats#show"` calls the method `show` of `BoatsController`.
- A `:id` in the path arrives in `params`, always as text.
- Being a Rack app, `Rack::Test` calls it directly. In development, Rails accepts only known hosts, such as `localhost`.
```

## mini.rb

```ruby
require "rails"
require "action_controller/railtie"
require "rack/test"

class Harbor < Rails::Application
  config.load_defaults 8.1
  config.eager_load = false
  config.logger = Logger.new(nil)
end
Harbor.initialize!

class BoatsController < ActionController::API
  def show
    render json: { boat: params[:id] }
  end
end

Harbor.routes.draw do
  get "/boats/:id", to: "boats#show"
end

session = Rack::Test::Session.new(Harbor)
session.get "/boats/7", {}, "HTTP_HOST" => "localhost"
puts session.last_response.status
puts session.last_response.body
```

```output
200
{"boat":"7"}
```

```notes
12 = "`API` is the lean base, for JSON."
14 = "Becomes the JSON body."
23 = "Without the host, the app refuses the request."
```

# REST routes

- `resources` generates the seven actions.
- The first route that matches wins.

## ideia.md

```md
# REST routes
- `resources :boats` creates `index`, `new`, `create`, `show`, `edit`, `update` and `destroy`, following REST conventions.
- `only:` limits them to the actions you wrote.
- A `resources` inside another nests the path: a cargo belongs to a boat.
- Routes are tried from top to bottom, and the first that matches answers.
- `bin/rails routes` lists them all; here a program prints the same essentials. See the Rails Guides, "Rails Routing from the Outside In".
- Compare: Lambdaria's server declares its routes with Axum's `Router`, in `crates/server/src/lib.rs`.
```

## routes.rb

```ruby
require "rails"
require "action_controller/railtie"

class Harbor < Rails::Application
  config.load_defaults 8.1
  config.eager_load = false
  config.logger = Logger.new(nil)
end
Harbor.initialize!

Harbor.routes.draw do
  resources :boats, only: %i[index show create] do
    resources :cargos, only: :index
  end
  resources :piers
end

Harbor.routes.routes.each do |route|
  target = route.defaults[:controller]
  next unless %w[boats cargos piers].include?(target)

  path = route.path.spec.to_s.delete_suffix("(.:format)")
  puts "#{route.verb.ljust(6)} #{path} #{target}##{route.defaults[:action]}"
end
```

```output
GET    /boats/:boat_id/cargos cargos#index
GET    /boats boats#index
POST   /boats boats#create
GET    /boats/:id boats#show
GET    /piers piers#index
POST   /piers piers#create
GET    /piers/new piers#new
GET    /piers/:id/edit piers#edit
GET    /piers/:id piers#show
PATCH  /piers/:id piers#update
PUT    /piers/:id piers#update
DELETE /piers/:id piers#destroy
```

```notes
12 = "Only three boat actions."
13 = "Nested: the path carries the boat's id."
15 = "All seven, no limit."
```

## incident-route.log

{{quiz:c2-incident-1}}

# Parameters and responses

- Name what may come in.
- Answer with the right status.

## ideia.md

```md
# Parameters and responses
- `params` mixes path, query and body: all of it comes from the client.
- `params.expect(order: %i[item quantity])` requires the `order` key and lets only those through. If the shape is wrong, Rails raises `ActionController::ParameterMissing` and the answer is 400.
- Active Record refuses unfiltered `params`: only the keys you permit get in.
- `render json:` takes `status:` (`:created` is 201); `head :no_content` answers 204 with no body.
```

## orders.rb

```ruby
require "rails"
require "action_controller/railtie"
require "rack/test"

class Harbor < Rails::Application
  config.load_defaults 8.1
  config.eager_load = false
  config.logger = Logger.new(nil)
end
Harbor.initialize!

class OrdersController < ActionController::API
  def create
    data = params.expect(order: %i[item quantity])
    render json: data, status: :created
  end

  def destroy = head(:no_content)
end

Harbor.routes.draw do
  resources :orders, only: %i[create destroy]
end

session = Rack::Test::Session.new(Harbor)
session.header "Host", "localhost"
new_order = { order: { item: "salt", quantity: 2, paid: true } }
session.post "/orders", new_order
puts "#{session.last_response.status} #{session.last_response.body}"
session.delete "/orders/9"
p session.last_response.status, session.last_response.body
```

```output
201 {"item":"salt","quantity":"2"}
204
""
```

```notes
14 = "Only `item` and `quantity` get in."
27 = "`paid` is sent, but dropped."
```

## trap-signup.rb

{{quiz:c3-trap-1}}

## incident-admin.log

{{quiz:c3-incident-1}}

# Errors become statuses

- One `rescue_from` per expected error.
- Convention already covers some.

## ideia.md

```md
# Errors become statuses
- `rescue_from` in the controller catches the exception from any action and answers in one place.
- Handlers are tried from the last one declared to the first.
- `find` raises `ActiveRecord::RecordNotFound`; `find_by` returns `nil`.
- By convention, Rails already answers 404 to that exception and 400 to `ActionController::ParameterMissing`; `rescue_from` chooses the body.
- See the Rails Guides, "Action Controller Overview".
```

## errors.rb

```ruby
require "rails"
require "action_controller/railtie"
require "active_record"
require "rack/test"

class Harbor < Rails::Application
  config.load_defaults 8.1
  config.eager_load = false
  config.logger = Logger.new(nil)
end
Harbor.initialize!

class BoatsController < ActionController::API
  rescue_from ActiveRecord::RecordNotFound do
    render json: { error: "no boat" }, status: :not_found
  end
  rescue_from ActionController::ParameterMissing do |failure|
    render json: { missing: failure.param }, status: :bad_request
  end

  def show = raise(ActiveRecord::RecordNotFound)

  def create
    render json: params.expect(boat: [:name]), status: :created
  end
end

Harbor.routes.draw do
  resources :boats, only: %i[show create]
end

session = Rack::Test::Session.new(Harbor)
session.header "Host", "localhost"
session.get "/boats/8"
puts "#{session.last_response.status} #{session.last_response.body}"
session.post "/boats", {}
puts "#{session.last_response.status} #{session.last_response.body}"
```

```output
404 {"error":"no boat"}
400 {"missing":"boat"}
```

```notes
14 = "Applies to every action."
21 = "Stands in for a `find` with no result."
```

## incident-500.log

{{quiz:c4-incident-1}}

# Extra: the whole app

- Folders with predictable names.
- Forms need a CSRF defence.

## ideia.md

```md
# Extra: the whole app
- In a full app, `app/controllers`, `app/models` and `config/routes.rb` have a fixed place.
- Zeitwerk loads a class when its name shows up: the file path turns into the constant's name, with no `require`.
- CSRF is another site making your browser send a form with your cookie.
- `ActionController::Base` asks forms for a token to stop it; the `API` base does not use cookies and asks none.
```

## tree.txt

```text
harbor/
  app/
    controllers/boats_controller.rb
    models/boat.rb
    views/
  config/
    application.rb
    routes.rb
  db/migrate/
  config.ru
  Gemfile
```

## names.rb

```ruby
require "active_support/all"

paths = %w[
  app/controllers/boats_controller.rb
  app/controllers/admin/cargos_controller.rb
  app/models/tax_invoice.rb
]
paths.each do |path|
  below_root = path.split("/").drop(2).join("/")
  puts "#{below_root} -> #{below_root.delete_suffix(".rb").camelize}"
end
```

```output
boats_controller.rb -> BoatsController
admin/cargos_controller.rb -> Admin::CargosController
tax_invoice.rb -> TaxInvoice
```

```notes
9 = "`app/controllers` is not part of the name."
10 = "`/` becomes `::` and the name turns CamelCase."
```
