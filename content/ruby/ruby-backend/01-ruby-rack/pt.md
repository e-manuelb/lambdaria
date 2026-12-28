+++
title = "Rack: a base de todo framework"
npc = "Dona Rita Escotilha"
hello = [
  "Todo pedido entra pela mesma escotilha: um hash entra, três coisas saem.",
  "Aprenda o que passa por ela e nenhum framework parece mágica.",
]
after = "Muito bem. Agora você sabe o que há por baixo, e sabe pôr uma camada no caminho."

[techniques.ruby-middleware-wraps-app]
name = "Middleware envolve a app"
desc = "Uma classe recebe a próxima app, chama `call` nela e devolve a tripla, mexendo antes ou depois."

[techniques.ruby-rack-test]
name = "Teste a app com `Rack::Test`"
desc = "A sessão faz o pedido no mesmo processo, sem porta nem servidor, e guarda a resposta."

[techniques.ruby-limit-request-body]
name = "Limite o corpo do pedido"
desc = "Leia no máximo um byte além do limite e responda 413 quando passar."
+++

# O contrato

- Um objeto com `call(env)`.
- Três valores voltam.

## ideia.md

```md
# O contrato
- Uma app Rack é qualquer objeto com `call(env)`: um lambda serve, uma classe também.
- `env` é um hash com `REQUEST_METHOD`, `PATH_INFO`, `QUERY_STRING` e muito mais sobre o pedido.
- A resposta é `[status, headers, body]`: um Integer, um hash e algo que responde a `each` (ou `call`).
- `Rack::MockRequest` monta o `env` e chama a app sem servidor. Veja a documentação do Rack, "SPEC".
```

## contrato.rb

```ruby
require "rack"

app = lambda do |env|
  texto = "#{env["REQUEST_METHOD"]} #{env["PATH_INFO"]}"
  [200, { "content-type" => "text/plain" }, [texto]]
end

status, cabecalhos, corpo = app.call(
  Rack::MockRequest.env_for("/barcos", method: "DELETE")
)
p status, cabecalhos
corpo.each { |parte| puts parte }

resposta = Rack::MockRequest.new(app).get("/cais?vaga=3")
puts "#{resposta.status} #{resposta.body}"
```

```output
200
{"content-type" => "text/plain"}
DELETE /barcos
200 GET /cais
```

```notes
3 = "Qualquer objeto com `call` serve."
5 = "Status, cabeçalhos e corpo, nesta ordem."
```

# As regras do Rack 3

- Cabeçalhos em minúsculas.
- Ajudantes para pedido e resposta.

## ideia.md

```md
# As regras do Rack 3
- No Rack 3, o nome de todo cabeçalho de resposta é escrito em minúsculas, e o valor é uma String (ou um Array de Strings).
- `Rack::Lint` envolve a app e reclama quando ela quebra o contrato.
- No `env`, um cabeçalho de pedido `X-Chave` vira `HTTP_X_CHAVE`.
- `Rack::Request` junta query string e formulário em `params`; `Rack::Response` monta a tripla com `finish`.
- `Rack::Headers` é um hash que acha o nome em qualquer caixa. Um hash comum não faz isso.
```

## pedido_e_resposta.rb

```ruby
require "rack"

app = lambda do |env|
  pedido = Rack::Request.new(env)
  resposta = Rack::Response.new
  resposta.content_type = "text/plain"
  resposta.write("vaga #{pedido.params["vaga"]}, ")
  resposta.write("chave #{pedido.get_header("HTTP_X_CHAVE")}")
  resposta.finish
end

final = Rack::MockRequest.new(app).get("/?vaga=3", "HTTP_X_CHAVE" => "ab12")
puts final.body
p final.headers

errada = ->(_env) { [200, { "Content-Type" => "text/plain" }, ["oi"]] }
begin
  Rack::MockRequest.new(Rack::Lint.new(errada)).get("/")
rescue Rack::Lint::LintError => e
  puts e.message
end
```

```output
vaga 3, chave ab12
{"content-type" => "text/plain", "content-length" => "18"}
uppercase character in header name: Content-Type
```

```notes
9 = "Devolve status, cabeçalhos e corpo."
8 = "A chave do `env` para `X-Chave`."
16 = "Errado de propósito: nome com maiúsculas."
```

## incidente-cabecalho.log

{{quiz:c2-incident-1}}

# Middleware: camadas

- Uma classe envolve a app.
- A ordem dos `use` importa.

## ideia.md

```md
# Middleware: camadas
- Middleware recebe a próxima app no `initialize` e é ele mesmo uma app: tem `call(env)`.
- Antes de `@app.call` vê o pedido; depois, a resposta. Pode responder sozinho e nem chamar a próxima.
- `Rack::Builder` monta a pilha: o primeiro `use` é a camada de fora, e `run` é a app do fundo.
- Cada middleware é criado uma vez e atende todos os pedidos, também em várias threads.
- Autenticação, id de pedido e tempo gasto são camadas comuns.
- Compare: a mesma ideia no Rust do Lambdaria são as camadas do Axum em `crates/server/src/lib.rs`.
```

## camadas.rb

```ruby
require "rack"

class Selo
  def initialize(app, nome)
    @app = app
    @nome = nome
  end

  def call(env)
    puts "#{@nome}: entrada"
    status, cabecalhos, corpo = @app.call(env)
    puts "#{@nome}: saida"
    [status, cabecalhos.merge("x-selo-#{@nome}" => "ok"), corpo]
  end
end

app = Rack::Builder.new do
  use Selo, "porto"
  use Selo, "cais"
  run ->(_env) { [200, {}, ["carga"]] }
end.to_app

resposta = Rack::MockRequest.new(app).get("/")
p resposta.headers.keys
```

```output
porto: entrada
cais: entrada
cais: saida
porto: saida
["x-selo-cais", "x-selo-porto"]
```

```notes
11 = "Daqui para dentro, a próxima camada."
18 = "O primeiro `use` fica por fora."
```

## incidente-ordem.log

{{quiz:c3-incident-1}}

# Testar e limitar

- A sessão do `Rack::Test`.
- Corpo grande recebe 413.

## ideia.md

```md
# Testar e limitar
- `Rack::Test::Session` faz `get`, `post` e outros no mesmo processo; `last_response` guarda o que voltou.
- O corpo do pedido vem em `env["rack.input"]`, que pode faltar e não precisa voltar ao começo.
- Um `read` sem argumento traz tudo para a memória, do tamanho que o cliente quiser.
- `CONTENT_LENGTH` pode não vir, e `to_i` transforma isso em 0: limite também a leitura, um byte além do máximo.
- Passou do limite, responda 413.
- A sessão também tem `basic_authorize`, que envia usuário e senha no cabeçalho `Authorization`. Veja a documentação do `rack-test`.
```

## limite.rb

```ruby
require "rack"
require "rack/test"

class Limite
  MAXIMO = 10

  def initialize(app) = @app = app

  def call(env)
    texto = env["rack.input"]&.read(MAXIMO + 1).to_s
    return [413, {}, ["grande demais"]] if texto.bytesize > MAXIMO

    env["porto.texto"] = texto
    @app.call(env)
  end
end

eco = ->(env) { [200, {}, ["li #{env["porto.texto"]}"]] }
sessao = Rack::Test::Session.new(Limite.new(eco))

["sal", "sal e pimenta"].each do |carga|
  sessao.post "/cargas", carga, "CONTENT_TYPE" => "text/plain"
  puts "#{sessao.last_response.status} #{sessao.last_response.body}"
end
```

```output
200 li sal
413 grande demais
```

```notes
10 = "Lê no máximo um byte a mais."
11 = "O byte extra denuncia o excesso."
```

## armadilha-assinatura.rb

{{quiz:c4-trap-1}}

## incidente-memoria.log

{{quiz:c4-incident-1}}

# Extra: servidor e Rails

- `config.ru` descreve a pilha.
- Todo framework é uma app Rack.

## ideia.md

```md
# Extra: servidor e Rails
- `config.ru` é o arquivo que o servidor carrega: `use` para as camadas, `run` para a app.
- Puma é o servidor comum: abre a porta, lê o HTTP, monta o `env` e chama `call` em uma thread.
- Uma app Rails é uma app Rack: o `config.ru` dela termina em `run Rails.application`.
- Sinatra, Hanami e os demais também ficam em cima do Rack. Veja o README do Puma.
```

## config.ru

```ruby
class Turno
  def initialize(app) = @app = app

  def call(env)
    status, cabecalhos, corpo = @app.call(env)
    [status, cabecalhos.merge("x-turno" => "noite"), corpo]
  end
end

use Turno
run ->(_env) { [200, { "content-type" => "text/plain" }, ["porto"]] }
```

## servidor.sh

```bash
bundle exec puma -t 5:5 -p 9292 config.ru
```
