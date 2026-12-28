+++
title = "Rack: the interface under every framework"
npc = "Ms. Rita Escotilha"
hello = [
  "Every request comes through the same hatch: one hash goes in, three things come out.",
  "Learn what passes through it and no framework looks like magic.",
]
after = "Well done. Now you know what is underneath, and how to put a layer in the way."

[techniques.ruby-middleware-wraps-app]
name = "Middleware wraps an app"
desc = "A class receives the next app, calls `call` on it and returns the triple, acting before or after."

[techniques.ruby-rack-test]
name = "Test the app with `Rack::Test`"
desc = "The session makes the request in the same process, with no port or server, and keeps the response."

[techniques.ruby-limit-request-body]
name = "Limit the request body"
desc = "Read at most one byte past the limit and answer 413 when it goes over."
+++

# The contract

- An object with `call(env)`.
- Three values come back.

## ideia.md

```md
# The contract
- A Rack app is any object with `call(env)`: a lambda works, so does a class.
- `env` is a hash with `REQUEST_METHOD`, `PATH_INFO`, `QUERY_STRING` and much more about the request.
- The answer is `[status, headers, body]`: an Integer, a hash and something that responds to `each` (or `call`).
- `Rack::MockRequest` builds the `env` and calls the app with no server. See the Rack docs, "SPEC".
```

## contract.rb

```ruby
require "rack"

app = lambda do |env|
  text = "#{env["REQUEST_METHOD"]} #{env["PATH_INFO"]}"
  [200, { "content-type" => "text/plain" }, [text]]
end

status, headers, body = app.call(
  Rack::MockRequest.env_for("/boats", method: "DELETE")
)
p status, headers
body.each { |part| puts part }

reply = Rack::MockRequest.new(app).get("/dock?berth=3")
puts "#{reply.status} #{reply.body}"
```

```output
200
{"content-type" => "text/plain"}
DELETE /boats
200 GET /dock
```

```notes
3 = "Any object with `call` will do."
5 = "Status, headers and body, in this order."
```

# The Rack 3 rules

- Header names in lowercase.
- Helpers for request and response.

## ideia.md

```md
# The Rack 3 rules
- In Rack 3, every response header name is written in lowercase, and the value is a String (or an Array of Strings).
- `Rack::Lint` wraps the app and complains when it breaks the contract.
- In `env`, a request header `X-Key` becomes `HTTP_X_KEY`.
- `Rack::Request` joins query string and form in `params`; `Rack::Response` builds the triple with `finish`.
- `Rack::Headers` is a hash that finds a name in any case. A plain hash does not.
```

## request_and_response.rb

```ruby
require "rack"

app = lambda do |env|
  request = Rack::Request.new(env)
  response = Rack::Response.new
  response.content_type = "text/plain"
  response.write("berth #{request.params["berth"]}, ")
  response.write("key #{request.get_header("HTTP_X_KEY")}")
  response.finish
end

final = Rack::MockRequest.new(app).get("/?berth=3", "HTTP_X_KEY" => "ab12")
puts final.body
p final.headers

wrong = ->(_env) { [200, { "Content-Type" => "text/plain" }, ["hi"]] }
begin
  Rack::MockRequest.new(Rack::Lint.new(wrong)).get("/")
rescue Rack::Lint::LintError => e
  puts e.message
end
```

```output
berth 3, key ab12
{"content-type" => "text/plain", "content-length" => "17"}
uppercase character in header name: Content-Type
```

```notes
9 = "Returns status, headers and body."
8 = "The `env` key for `X-Key`."
16 = "Wrong on purpose: a name with capitals."
```

## incident-header.log

{{quiz:c2-incident-1}}

# Middleware: layers

- A class wraps an app.
- The order of `use` matters.

## ideia.md

```md
# Middleware: layers
- A middleware receives the next app in `initialize` and is an app itself: it has `call(env)`.
- Before `@app.call` it sees the request; after it, the response. It may answer by itself and never call the next one.
- `Rack::Builder` builds the stack: the first `use` is the outer layer, and `run` is the app at the bottom.
- Each middleware is created once and serves every request, from several threads too.
- Authentication, request ids and timing are common layers.
- Compare: the same idea in Lambdaria's Rust is the Axum layers in `crates/server/src/lib.rs`.
```

## layers.rb

```ruby
require "rack"

class Stamp
  def initialize(app, name)
    @app = app
    @name = name
  end

  def call(env)
    puts "#{@name}: in"
    status, headers, body = @app.call(env)
    puts "#{@name}: out"
    [status, headers.merge("x-stamp-#{@name}" => "ok"), body]
  end
end

app = Rack::Builder.new do
  use Stamp, "harbor"
  use Stamp, "dock"
  run ->(_env) { [200, {}, ["cargo"]] }
end.to_app

reply = Rack::MockRequest.new(app).get("/")
p reply.headers.keys
```

```output
harbor: in
dock: in
dock: out
harbor: out
["x-stamp-dock", "x-stamp-harbor"]
```

```notes
11 = "From here on, the next layer."
18 = "The first `use` ends up outside."
```

## incident-order.log

{{quiz:c3-incident-1}}

# Test and limit

- The `Rack::Test` session.
- A large body gets 413.

## ideia.md

```md
# Test and limit
- `Rack::Test::Session` does `get`, `post` and more in the same process; `last_response` keeps what came back.
- The request body arrives in `env["rack.input"]`, which may be absent and need not rewind.
- A `read` with no argument pulls everything into memory, as big as the client likes.
- `CONTENT_LENGTH` may be missing, and `to_i` turns that into 0: bound the read too, one byte past the maximum.
- Over the limit, answer 413.
- The session also has `basic_authorize`, which sends a user and password in the `Authorization` header. See the `rack-test` docs.
```

## limit.rb

```ruby
require "rack"
require "rack/test"

class Limit
  MAXIMUM = 10

  def initialize(app) = @app = app

  def call(env)
    text = env["rack.input"]&.read(MAXIMUM + 1).to_s
    return [413, {}, ["too large"]] if text.bytesize > MAXIMUM

    env["harbor.text"] = text
    @app.call(env)
  end
end

echo = ->(env) { [200, {}, ["read #{env["harbor.text"]}"]] }
session = Rack::Test::Session.new(Limit.new(echo))

["salt", "salt and pepper"].each do |cargo|
  session.post "/cargos", cargo, "CONTENT_TYPE" => "text/plain"
  puts "#{session.last_response.status} #{session.last_response.body}"
end
```

```output
200 read salt
413 too large
```

```notes
10 = "Reads at most one byte more."
11 = "The extra byte reveals the excess."
```

## trap-signature.rb

{{quiz:c4-trap-1}}

## incident-memory.log

{{quiz:c4-incident-1}}

# Extra: server and Rails

- `config.ru` describes the stack.
- Every framework is a Rack app.

## ideia.md

```md
# Extra: server and Rails
- `config.ru` is the file the server loads: `use` for layers, `run` for the app.
- Puma is the usual server: it opens the port, reads HTTP, builds the `env` and calls `call` on a thread.
- A Rails app is a Rack app: its `config.ru` ends in `run Rails.application`.
- Sinatra, Hanami and the rest sit on Rack too. See the Puma README.
```

## config.ru

```ruby
class Shift
  def initialize(app) = @app = app

  def call(env)
    status, headers, body = @app.call(env)
    [status, headers.merge("x-shift" => "night"), body]
  end
end

use Shift
run ->(_env) { [200, { "content-type" => "text/plain" }, ["harbor"]] }
```

## server.sh

```bash
bundle exec puma -t 5:5 -p 9292 config.ru
```
