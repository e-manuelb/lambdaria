+++
title = "Rails: rotas e controllers"
npc = "Mestre Abel Desvio"
hello = [
  "Sou quem muda a agulha: cada endereço vai para o trilho certo.",
  "Diga o método e o caminho, e eu digo quem atende.",
]
after = "Muito bem. Seus caminhos estão claros, e nada entra sem ser chamado pelo nome."

[techniques.ruby-resources-routes]
name = "Use `resources` para rotas REST"
desc = "Uma linha cria as rotas padrão, e `only:` deixa só as que existem de verdade."

[techniques.ruby-strong-parameters]
name = "Parâmetros fortes em toda escrita"
desc = "`params.expect` diz quais chaves entram; o resto fica de fora."

[techniques.ruby-rescue-from]
name = "`rescue_from` para erros esperados"
desc = "Um lugar só transforma a exceção em status e corpo."
+++

# Um arquivo, uma app

- A app Rails cabe num arquivo.
- A rota aponta para uma ação.

## ideia.md

```md
# Um arquivo, uma app
- Uma subclasse de `Rails::Application` é a app; `initialize!` a prepara.
- `routes.draw` liga método e caminho a `controller#ação`: `get "/x/:id", to: "x#show"`.
- Por convenção, `"barcos#show"` chama o método `show` de `BarcosController`.
- Um `:id` no caminho chega em `params`, sempre como texto.
- Como é uma app Rack, o `Rack::Test` a chama direto. Em desenvolvimento, o Rails só aceita hosts conhecidos, como `localhost`.
```

## mini.rb

```ruby
require "rails"
require "action_controller/railtie"
require "rack/test"

class Porto < Rails::Application
  config.load_defaults 8.1
  config.eager_load = false
  config.logger = Logger.new(nil)
end
Porto.initialize!

class BarcosController < ActionController::API
  def show
    render json: { barco: params[:id] }
  end
end

Porto.routes.draw do
  get "/barcos/:id", to: "barcos#show"
end

sessao = Rack::Test::Session.new(Porto)
sessao.get "/barcos/7", {}, "HTTP_HOST" => "localhost"
puts sessao.last_response.status
puts sessao.last_response.body
```

```output
200
{"barco":"7"}
```

```notes
12 = "`API` é a base enxuta, para JSON."
14 = "Vira o corpo JSON."
23 = "Sem o host, a app recusa o pedido."
```

# Rotas REST

- `resources` gera as sete ações.
- A primeira rota que casa vence.

## ideia.md

```md
# Rotas REST
- `resources :barcos` cria `index`, `new`, `create`, `show`, `edit`, `update` e `destroy`, seguindo as convenções REST.
- `only:` limita às ações que você escreveu.
- Um `resources` dentro de outro aninha o caminho: a carga pertence a um barco.
- As rotas são testadas de cima para baixo, e a primeira que casa atende.
- `bin/rails routes` lista tudo; aqui um programa imprime o mesmo essencial. Veja os Rails Guides, "Rails Routing from the Outside In".
- Compare: o servidor do Lambdaria declara suas rotas com o `Router` do Axum, em `crates/server/src/lib.rs`.
```

## rotas.rb

```ruby
require "rails"
require "action_controller/railtie"

class Porto < Rails::Application
  config.load_defaults 8.1
  config.eager_load = false
  config.logger = Logger.new(nil)
end
Porto.initialize!

Porto.routes.draw do
  resources :barcos, only: %i[index show create] do
    resources :cargas, only: :index
  end
  resources :docas
end

Porto.routes.routes.each do |rota|
  alvo = rota.defaults[:controller]
  next unless %w[barcos cargas docas].include?(alvo)

  caminho = rota.path.spec.to_s.delete_suffix("(.:format)")
  puts "#{rota.verb.ljust(6)} #{caminho} #{alvo}##{rota.defaults[:action]}"
end
```

```output
GET    /barcos/:barco_id/cargas cargas#index
GET    /barcos barcos#index
POST   /barcos barcos#create
GET    /barcos/:id barcos#show
GET    /docas docas#index
POST   /docas docas#create
GET    /docas/new docas#new
GET    /docas/:id/edit docas#edit
GET    /docas/:id docas#show
PATCH  /docas/:id docas#update
PUT    /docas/:id docas#update
DELETE /docas/:id docas#destroy
```

```notes
12 = "Só três ações do barco."
13 = "Aninhado: o caminho leva o id do barco."
15 = "As sete, sem limite."
```

## incidente-rota.log

{{quiz:c2-incident-1}}

# Parâmetros e respostas

- Nomeie o que pode entrar.
- Responda com o status certo.

## ideia.md

```md
# Parâmetros e respostas
- `params` mistura caminho, query e corpo: tudo vem do cliente.
- `params.expect(pedido: %i[item quantidade])` exige a chave `pedido` e deixa passar só essas. Se a forma estiver errada, o Rails levanta `ActionController::ParameterMissing` e a resposta é 400.
- O Active Record recusa `params` sem filtro: só entram as chaves que você permitir.
- `render json:` leva `status:` (`:created` é 201); `head :no_content` responde 204 sem corpo.
```

## pedidos.rb

```ruby
require "rails"
require "action_controller/railtie"
require "rack/test"

class Porto < Rails::Application
  config.load_defaults 8.1
  config.eager_load = false
  config.logger = Logger.new(nil)
end
Porto.initialize!

class PedidosController < ActionController::API
  def create
    dados = params.expect(pedido: %i[item quantidade])
    render json: dados, status: :created
  end

  def destroy = head(:no_content)
end

Porto.routes.draw do
  resources :pedidos, only: %i[create destroy]
end

sessao = Rack::Test::Session.new(Porto)
sessao.header "Host", "localhost"
novo = { pedido: { item: "sal", quantidade: 2, pago: true } }
sessao.post "/pedidos", novo
puts "#{sessao.last_response.status} #{sessao.last_response.body}"
sessao.delete "/pedidos/9"
p sessao.last_response.status, sessao.last_response.body
```

```output
201 {"item":"sal","quantidade":"2"}
204
""
```

```notes
14 = "Só `item` e `quantidade` entram."
27 = "`pago` vai no pedido, mas é descartado."
```

## armadilha-cadastro.rb

{{quiz:c3-trap-1}}

## incidente-admin.log

{{quiz:c3-incident-1}}

# Erros viram status

- Um `rescue_from` por erro esperado.
- A convenção já cobre alguns.

## ideia.md

```md
# Erros viram status
- `rescue_from` no controller pega a exceção de qualquer ação e responde uma vez só.
- Os tratadores são testados do último declarado ao primeiro.
- `find` lança `ActiveRecord::RecordNotFound`; `find_by` devolve `nil`.
- Por convenção, o Rails já responde 404 a essa exceção e 400 a `ActionController::ParameterMissing`; o `rescue_from` escolhe o corpo.
- Veja os Rails Guides, "Action Controller Overview".
```

## erros.rb

```ruby
require "rails"
require "action_controller/railtie"
require "active_record"
require "rack/test"

class Porto < Rails::Application
  config.load_defaults 8.1
  config.eager_load = false
  config.logger = Logger.new(nil)
end
Porto.initialize!

class BarcosController < ActionController::API
  rescue_from ActiveRecord::RecordNotFound do
    render json: { erro: "sem barco" }, status: :not_found
  end
  rescue_from ActionController::ParameterMissing do |falha|
    render json: { falta: falha.param }, status: :bad_request
  end

  def show = raise(ActiveRecord::RecordNotFound)

  def create
    render json: params.expect(barco: [:nome]), status: :created
  end
end

Porto.routes.draw do
  resources :barcos, only: %i[show create]
end

sessao = Rack::Test::Session.new(Porto)
sessao.header "Host", "localhost"
sessao.get "/barcos/8"
puts "#{sessao.last_response.status} #{sessao.last_response.body}"
sessao.post "/barcos", {}
puts "#{sessao.last_response.status} #{sessao.last_response.body}"
```

```output
404 {"erro":"sem barco"}
400 {"falta":"barco"}
```

```notes
14 = "Vale para todas as ações."
21 = "Simula um `find` sem resultado."
```

## incidente-500.log

{{quiz:c4-incident-1}}

# Extra: a app inteira

- Pastas com nomes previsíveis.
- Formulários pedem defesa contra CSRF.

## ideia.md

```md
# Extra: a app inteira
- Numa app completa, `app/controllers`, `app/models` e `config/routes.rb` têm lugar fixo.
- O Zeitwerk carrega a classe quando o nome aparece: o caminho do arquivo vira o nome da constante, sem `require`.
- CSRF é um site alheio fazer o navegador enviar um formulário com o seu cookie.
- `ActionController::Base` pede um token nos formulários para barrar isso; a base `API` não usa cookies e não o pede.
```

## arvore.txt

```text
porto/
  app/
    controllers/barcos_controller.rb
    models/barco.rb
    views/
  config/
    application.rb
    routes.rb
  db/migrate/
  config.ru
  Gemfile
```

## nomes.rb

```ruby
require "active_support/all"

caminhos = %w[
  app/controllers/barcos_controller.rb
  app/controllers/admin/cargas_controller.rb
  app/models/nota_fiscal.rb
]
caminhos.each do |caminho|
  sem_raiz = caminho.split("/").drop(2).join("/")
  puts "#{sem_raiz} -> #{sem_raiz.delete_suffix(".rb").camelize}"
end
```

```output
barcos_controller.rb -> BarcosController
admin/cargas_controller.rb -> Admin::CargasController
nota_fiscal.rb -> NotaFiscal
```

```notes
9 = "`app/controllers` não entra no nome."
10 = "`/` vira `::` e o nome vira CamelCase."
```
