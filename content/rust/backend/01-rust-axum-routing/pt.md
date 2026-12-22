+++
title = "Rotas com Axum"
npc = "Mestre Tobias Rota"
hello = [
  "Bem-vindo ao Entroncamento. Toda carroça que chega pergunta o caminho, e o sinaleiro lê o pedido, confere a carga e manda cada uma pela estrada certa sem sair do posto.",
  "Hoje você aprende a ligar caminhos a handlers, a deixar os extractors lerem o pedido, a repartir um estado entre todas as estradas e a responder cada falha com o status que ela merece.",
]
after = "Bem sinalizado. Cada estrada levou ao handler certo, cada erro voltou com o seu status, e nenhum pedido ficou sem resposta."

[techniques.extract-before-the-handler]
name = "Deixe os extractors lerem o pedido"
desc = "Peça o que o handler precisa nos argumentos: `Path`, `Query`, `State` e, por último, `Json`. O axum extrai em ordem, e um pedido ruim é recusado antes de o handler rodar."

[techniques.share-state-behind-arc]
name = "Compartilhe o estado atrás de um `Arc`"
desc = "`State` entrega ao handler uma cópia do estado a cada pedido. Para que todos os pedidos vejam as mesmas mudanças, guarde o dado num `Arc`, com atômicos ou `Mutex` quando ele muda."

[techniques.answer-errors-with-a-status]
name = "Todo erro responde com um status"
desc = "Faça o handler devolver `Result` e dê ao erro um `IntoResponse` com o status certo (400, 404, 500). Um erro respondido com 200 esconde a falha de quem chama."
+++

# `Router` e handlers

- Um `Router` liga um caminho e um método HTTP a um handler.
- Um handler é uma `async fn`, e o que ela devolve vira a resposta.
- Caminho sem rota dá 404 e método errado dá 405, sem código seu.

## ideia.md

```md
# `Router` e handlers
- `Router::new().route("/saudacao", get(saudacao))` registra o caminho `/saudacao` para o método GET. Um handler é uma `async fn` comum, e o que ela devolve vira a resposta: um `&'static str` já é uma resposta 200 com texto.
- Um segmento entre chaves, como `{numero}`, captura parte do caminho. No axum 0.8 a sintaxe antiga `:numero` não vale mais.
- O `Router` não abre porta: ele é um serviço do tower. Para testar, `ServiceExt::oneshot` entrega a ele um `Request` e devolve a `Response`, tudo em processo, como no primeiro exemplo. Clonar um `Router` é barato, então cada chamada pode ter o seu.
- Quem serve de verdade entrega o router a um listener com `axum::serve`, mas isso é rede, não roteamento.
- Se nenhuma rota casa com o caminho, o router responde 404 sozinho. Se o caminho casa e o método não, responde 405 e lista os métodos aceitos no cabeçalho `allow`, como o segundo exemplo mostra. `fallback` troca o handler do 404.
- Veja no Lambdaria: `router()` em `crates/server/src/content/routes.rs` registra `/content/outline`, `/content/master/{master_id}` e `/content/techniques`, cada uma com um `get(...)`.
- Veja o Rust Book, cap. 21 (o projeto do servidor web, como ideia).
```

## primeira_rota.rs

```rust
use axum::body::{Body, to_bytes};
use axum::extract::Path;
use axum::http::Request;
use axum::routing::get;
use axum::Router;
use tower::ServiceExt;

async fn saudacao() -> &'static str {
    "bom dia, porto"
}

async fn doca(Path(numero): Path<u32>) -> String {
    format!("doca {numero}")
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/saudacao", get(saudacao))
        .route("/docas/{numero}", get(doca));
    for caminho in ["/saudacao", "/docas/5"] {
        let pedido = Request::builder().uri(caminho).body(Body::empty()).unwrap();
        let resposta = app.clone().oneshot(pedido).await.unwrap();
        let status = resposta.status();
        let corpo = to_bytes(resposta.into_body(), usize::MAX).await.unwrap();
        println!("{caminho} -> {status} {}", String::from_utf8_lossy(&corpo));
    }
}
```

```output
/saudacao -> 200 OK bom dia, porto
/docas/5 -> 200 OK doca 5
```

```notes
8 = "Um handler é uma `async fn` comum. O texto que ela devolve vira uma resposta 200."
19 = "`route` liga um caminho e um método ao handler."
20 = "`{numero}` captura um segmento do caminho. O handler o lê com `Path`."
23 = "`oneshot` chama o router em processo, sem porta. O `clone` dá um router a cada chamada."
```

## rota_ausente.rs

```rust
use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, header};
use axum::routing::get;
use tower::ServiceExt;

async fn saudacao() -> &'static str {
    "bom dia, porto"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/saudacao", get(saudacao));
    let casos = [("GET", "/mar"), ("POST", "/saudacao"), ("GET", "/saudacao")];
    for (metodo, caminho) in casos {
        let pedido = Request::builder()
            .method(Method::from_bytes(metodo.as_bytes()).unwrap())
            .uri(caminho)
            .body(Body::empty())
            .unwrap();
        let resposta = app.clone().oneshot(pedido).await.unwrap();
        let permitido = resposta.headers().get(header::ALLOW).map(|v| v.to_str().unwrap().to_string());
        println!("{metodo} {caminho} -> {} allow={:?}", resposta.status(), permitido);
    }
}
```

```output
GET /mar -> 404 Not Found allow=None
POST /saudacao -> 405 Method Not Allowed allow=Some("GET,HEAD")
GET /saudacao -> 200 OK allow=None
```

```notes
13 = "Só `/saudacao` com GET está registrado."
17 = "O método de cada caso vem do texto da lista."
22 = "O 405 traz o cabeçalho `allow`. O 404 não traz."
```

## incidente-app.log

{{quiz:c1-incident-1}}

# Extractors: `Path`, `Query` e `Json`

- Extractors são argumentos do handler que o axum monta a partir do pedido.
- `Path` lê o caminho, `Query` lê a query string e `Json` lê o corpo.
- Um pedido que não serve é recusado por uma rejeição, antes de o handler rodar.

## ideia.md

```md
# Extractors: `Path`, `Query` e `Json`
- Um argumento de handler cujo tipo implementa `FromRequestParts` ou `FromRequest` é um extractor. O axum os monta antes de chamar a função, então o handler só roda com os dados já lidos.
- `Path<u32>` converte o segmento capturado para o tipo pedido. `Query<Filtro>` converte a query string para uma struct que deriva `Deserialize`, e um campo `Option` pode faltar.
- `Json<NovaCarga>` lê o corpo inteiro e o converte para o tipo. Como consome o corpo, precisa ser o último argumento. Os outros só olham o caminho e os cabeçalhos.
- Os extractors rodam na ordem dos argumentos, e o primeiro que falha encerra o pedido: o handler nem é chamado.
- Cada falha é uma rejeição que já é uma resposta. Um caminho que não converte dá 400, um JSON cortado dá 400, um JSON sem os campos do tipo dá 422 e um `content-type` que não é JSON dá 415. O terceiro exemplo mostra os quatro.
- Para tratar a rejeição você mesmo, peça `Result<Json<T>, JsonRejection>` no lugar do tipo simples.
- Veja no Lambdaria: os handlers de `crates/server/src/content/routes.rs` pedem `State`, `Path` e `Query`. O `Query<LangQuery>` responde 400 sozinho quando a query não converte.
```

## path_e_query.rs

```rust
use axum::body::{Body, to_bytes};
use axum::extract::{Path, Query};
use axum::http::Request;
use axum::routing::get;
use axum::Router;
use serde::Deserialize;
use tower::ServiceExt;

#[derive(Deserialize)]
struct Filtro {
    minimo: Option<u32>,
    cais: Option<String>,
}

async fn listar(Path(armazem): Path<u32>, Query(filtro): Query<Filtro>) -> String {
    format!("armazem {armazem}, minimo {:?}, cais {:?}", filtro.minimo, filtro.cais)
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/armazens/{armazem}/sacas", get(listar));
    for caminho in ["/armazens/3/sacas?minimo=20&cais=norte", "/armazens/3/sacas"] {
        let pedido = Request::builder().uri(caminho).body(Body::empty()).unwrap();
        let resposta = app.clone().oneshot(pedido).await.unwrap();
        let corpo = to_bytes(resposta.into_body(), usize::MAX).await.unwrap();
        println!("{}", String::from_utf8_lossy(&corpo));
    }
}
```

```output
armazem 3, minimo Some(20), cais Some("norte")
armazem 3, minimo None, cais None
```

```notes
10 = "Uma struct que deriva `Deserialize` descreve a query string. Campos `Option` podem faltar."
15 = "`Path` e `Query` são extractors: o axum os monta antes de chamar o handler."
22 = "Com a query, os dois campos chegam preenchidos."
```

## corpo_json.rs

```rust
use axum::body::{Body, to_bytes};
use axum::extract::{Path, Json};
use axum::http::{Request, header};
use axum::routing::post;
use axum::Router;
use serde::Deserialize;
use tower::ServiceExt;

#[derive(Deserialize)]
struct NovaCarga {
    produto: String,
    quilos: u32,
}

async fn registrar(Path(doca): Path<u32>, Json(carga): Json<NovaCarga>) -> String {
    format!("doca {doca}: {} com {} kg", carga.produto, carga.quilos)
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/docas/{doca}/cargas", post(registrar));
    let pedido = Request::builder()
        .method("POST")
        .uri("/docas/2/cargas")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"produto":"sal","quilos":40}"#))
        .unwrap();
    let resposta = app.oneshot(pedido).await.unwrap();
    let corpo = to_bytes(resposta.into_body(), usize::MAX).await.unwrap();
    println!("{}", String::from_utf8_lossy(&corpo));
}
```

```output
doca 2: sal com 40 kg
```

```notes
15 = "`Json` é o último argumento, porque lê o corpo inteiro."
25 = "`Json` só aceita um corpo com `content-type` de JSON."
```

## rejeicoes.rs

```rust
use axum::body::{Body, to_bytes};
use axum::extract::{Json, Path};
use axum::http::{Request, header};
use axum::routing::post;
use axum::Router;
use serde::Deserialize;
use tower::ServiceExt;

#[derive(Deserialize)]
struct NovaCarga {
    produto: String,
    quilos: u32,
}

async fn registrar(Path(doca): Path<u32>, Json(carga): Json<NovaCarga>) -> String {
    format!("doca {doca}: {} com {} kg", carga.produto, carga.quilos)
}

async fn enviar(app: &Router, caminho: &str, tipo: &str, corpo: &str) {
    let pedido = Request::builder()
        .method("POST")
        .uri(caminho)
        .header(header::CONTENT_TYPE, tipo)
        .body(Body::from(corpo.to_string()))
        .unwrap();
    let resposta = app.clone().oneshot(pedido).await.unwrap();
    let status = resposta.status();
    let texto = to_bytes(resposta.into_body(), usize::MAX).await.unwrap();
    println!("{status}: {}", String::from_utf8_lossy(&texto));
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/docas/{doca}/cargas", post(registrar));
    let json = "application/json";
    enviar(&app, "/docas/x/cargas", json, r#"{"produto":"sal","quilos":40}"#).await;
    enviar(&app, "/docas/2/cargas", json, r#"{"produto":"sal"}"#).await;
    enviar(&app, "/docas/2/cargas", json, r#"{"produto":"sal""#).await;
    enviar(&app, "/docas/2/cargas", "text/plain", r#"{"produto":"sal","quilos":40}"#).await;
}
```

```output
400 Bad Request: Invalid URL: Cannot parse `x` to a `u32`
422 Unprocessable Entity: Failed to deserialize the JSON body into the target type: missing field `quilos` at line 1 column 17
400 Bad Request: Failed to parse the request body as JSON: EOF while parsing an object at line 1 column 16
415 Unsupported Media Type: Expected request with `Content-Type: application/json`
```

```notes
36 = "O segmento `x` não vira `u32`: `Path` recusa com 400."
37 = "JSON válido, mas sem o campo `quilos`: 422."
38 = "JSON cortado no meio: 400."
39 = "Outro `content-type`: 415."
```

## incidente-balsas.log

{{quiz:c2-incident-1}}

# `State` com `Arc`

- `State` entrega ao handler o estado que o router guarda.
- O axum clona o estado a cada pedido, então o tipo precisa ser `Clone`.
- Para todos os pedidos verem as mesmas mudanças, o dado fica atrás de um `Arc`.

## ideia.md

```md
# `State` com `Arc`
- `Router::with_state(estado)` guarda um valor, e o extractor `State<T>` entrega ao handler um clone dele em cada pedido. Por isso `T` precisa ser `Clone`.
- Se `T` é uma struct comum com os dados dentro, cada pedido recebe uma cópia, e o que o handler muda morre com ela. O segundo exemplo mostra um contador que nunca sai do zero.
- Clonar um `Arc` só soma 1 à contagem de referências: todas as cópias apontam para o mesmo valor. Por isso o estado compartilhado costuma ser `State<Arc<Armazem>>`, ou uma struct `Clone` cujos campos são `Arc`.
- Dentro do `Arc` não se muda nada sem sincronizar. Use um tipo atômico como `AtomicU32`, ou um `Mutex` quando o dado é composto. Um guarda de `std::sync::Mutex` não deve atravessar um `.await`.
- O router guarda uma cópia do `Arc`, e você pode ficar com outra para olhar o estado de fora, como o primeiro exemplo faz no fim.
- Veja no Lambdaria: `AppState` em `crates/server/src/lib.rs` é `Clone` e guarda as salas, as configurações e os limites em `Arc`. Clonar o estado por pedido só copia ponteiros.
- Veja o Rust Book, cap. 17.
```

## estado_compartilhado.rs

```rust
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::State;
use axum::http::Request;
use axum::routing::post;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use tower::ServiceExt;

struct Armazem {
    sacas: AtomicU32,
}

async fn guardar(State(armazem): State<Arc<Armazem>>) -> String {
    let total = armazem.sacas.fetch_add(10, Ordering::SeqCst) + 10;
    format!("guardadas: {total}")
}

async fn contar(State(armazem): State<Arc<Armazem>>) -> String {
    format!("no armazem: {}", armazem.sacas.load(Ordering::SeqCst))
}

async fn chamar(app: &Router, metodo: &str, caminho: &str) -> String {
    let pedido = Request::builder().method(metodo).uri(caminho).body(Body::empty()).unwrap();
    let resposta = app.clone().oneshot(pedido).await.unwrap();
    let corpo = to_bytes(resposta.into_body(), usize::MAX).await.unwrap();
    String::from_utf8_lossy(&corpo).into_owned()
}

#[tokio::main]
async fn main() {
    let estado = Arc::new(Armazem { sacas: AtomicU32::new(0) });
    let app = Router::new()
        .route("/sacas", post(guardar).get(contar))
        .with_state(estado.clone());
    println!("{}", chamar(&app, "POST", "/sacas").await);
    println!("{}", chamar(&app, "POST", "/sacas").await);
    println!("{}", chamar(&app, "GET", "/sacas").await);
    println!("direto no estado: {}", estado.sacas.load(Ordering::SeqCst));
}
```

```output
guardadas: 10
guardadas: 20
no armazem: 20
direto no estado: 20
```

```notes
10 = "Os pedidos mexem no mesmo contador atômico, então ele fica dentro do `Arc`."
14 = "`State<Arc<Armazem>>` entrega um clone do `Arc`, que aponta para o mesmo `Armazem`."
35 = "O router guarda uma cópia do `Arc`. A outra fica com `main`."
39 = "`main` vê o que os handlers fizeram, porque o dado é um só."
```

## copia_perdida.rs

```rust
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::State;
use axum::http::Request;
use axum::routing::post;
use tower::ServiceExt;

#[derive(Clone)]
struct Armazem {
    sacas: u32,
}

async fn guardar(State(mut armazem): State<Armazem>) -> String {
    armazem.sacas += 10;
    format!("guardadas: {}", armazem.sacas)
}

async fn contar(State(armazem): State<Armazem>) -> String {
    format!("no armazem: {}", armazem.sacas)
}

async fn chamar(app: &Router, metodo: &str, caminho: &str) -> String {
    let pedido = Request::builder().method(metodo).uri(caminho).body(Body::empty()).unwrap();
    let resposta = app.clone().oneshot(pedido).await.unwrap();
    let corpo = to_bytes(resposta.into_body(), usize::MAX).await.unwrap();
    String::from_utf8_lossy(&corpo).into_owned()
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/sacas", post(guardar).get(contar))
        .with_state(Armazem { sacas: 0 });
    println!("{}", chamar(&app, "POST", "/sacas").await);
    println!("{}", chamar(&app, "POST", "/sacas").await);
    println!("{}", chamar(&app, "GET", "/sacas").await);
}
```

```output
guardadas: 10
guardadas: 10
no armazem: 0
```

```notes
8 = "Sem `Arc`, o estado é copiado inteiro a cada pedido."
13 = "O handler muda a sua cópia, que some quando o pedido termina."
31 = "O contador do router continua em zero."
```

# `IntoResponse`, status e erros

- Um handler pode devolver qualquer tipo que implemente `IntoResponse`.
- Uma tupla `(StatusCode, corpo)` escolhe o status, e sem ela o status é 200.
- Um erro vira resposta quando o tipo do erro implementa `IntoResponse`.

## ideia.md

```md
# `IntoResponse`, status e erros
- `IntoResponse` é a trait que converte um valor em `Response`. `&str`, `String`, `Json<T>`, `StatusCode` e as tuplas já a implementam, e por isso um handler pode devolver um texto, um JSON ou só um status.
- Sem outra instrução, o status é 200. Para escolher outro, devolva uma tupla com um `StatusCode` na frente: `(StatusCode::CREATED, Json(..))`. Cabeçalhos entram como um array de pares, como o primeiro exemplo faz com `LOCATION`.
- Um handler que devolve `Result<T, E>` serve quando `T` e `E` são `IntoResponse`: o `Ok` e o `Err` viram respostas. Assim o `?` funciona dentro do handler, se o erro do `?` converter para `E` por `From`, ou se você usar `map_err`.
- Para o erro, crie um enum do domínio e implemente `IntoResponse` nele, mapeando cada variante para um status: entrada ruim é 400, recurso ausente é 404, falha interna é 500 (`StatusCode::INTERNAL_SERVER_ERROR`). O segundo exemplo faz isso.
- Clientes, proxies e monitores decidem pelo código, então uma falha respondida com 200 parece sucesso para todos eles.
- Veja no Lambdaria: `serve` em `crates/server/src/content/routes.rs` devolve `StatusCode::NOT_FOUND.into_response()` quando não acha o conteúdo, e 503 quando não há catálogo.
- Veja o Rust Book, cap. 21 (o projeto do servidor web, como ideia).
```

## status_e_corpo.rs

```rust
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::Json;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn criar() -> impl IntoResponse {
    (StatusCode::CREATED, [(header::LOCATION, "/barcos/9")], Json(json!({ "id": 9 })))
}

async fn remover() -> StatusCode {
    StatusCode::NO_CONTENT
}

async fn ler() -> Json<Value> {
    Json(json!({ "barco": "Aurora", "calado": 4 }))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/barcos", post(criar))
        .route("/barcos/9", get(ler).delete(remover));
    for (metodo, caminho) in [("POST", "/barcos"), ("GET", "/barcos/9"), ("DELETE", "/barcos/9")] {
        let pedido = Request::builder().method(metodo).uri(caminho).body(Body::empty()).unwrap();
        let resposta = app.clone().oneshot(pedido).await.unwrap();
        let content_type = resposta.headers().get(header::CONTENT_TYPE).map(|v| v.to_str().unwrap().to_string());
        println!("{metodo} {caminho} -> {} content-type={:?}", resposta.status(), content_type);
    }
}
```

```output
POST /barcos -> 201 Created content-type=Some("application/json")
GET /barcos/9 -> 200 OK content-type=Some("application/json")
DELETE /barcos/9 -> 204 No Content content-type=None
```

```notes
10 = "Uma tupla escolhe o status, e o array de pares põe um cabeçalho."
15 = "Um `StatusCode` sozinho já é uma resposta, sem corpo."
19 = "`Json` define o `content-type` por você, e o status é 200."
```

## erro_vira_resposta.rs

```rust
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::Path;
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Json;
use serde_json::json;
use tower::ServiceExt;

enum ErroApi {
    Invalido(String),
    NaoEncontrado(u32),
}

impl IntoResponse for ErroApi {
    fn into_response(self) -> Response {
        let (status, texto) = match self {
            ErroApi::Invalido(valor) => (StatusCode::BAD_REQUEST, format!("codigo invalido: {valor}")),
            ErroApi::NaoEncontrado(codigo) => (StatusCode::NOT_FOUND, format!("sem lote {codigo}")),
        };
        (status, Json(json!({ "erro": texto }))).into_response()
    }
}

async fn lote(Path(texto): Path<String>) -> Result<String, ErroApi> {
    let codigo: u32 = texto.parse().map_err(|_| ErroApi::Invalido(texto.clone()))?;
    if codigo > 100 {
        return Err(ErroApi::NaoEncontrado(codigo));
    }
    Ok(format!("lote {codigo} confere"))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/lotes/{codigo}", get(lote));
    for caminho in ["/lotes/42", "/lotes/4x", "/lotes/500"] {
        let pedido = Request::builder().uri(caminho).body(Body::empty()).unwrap();
        let resposta = app.clone().oneshot(pedido).await.unwrap();
        let status = resposta.status();
        let corpo = to_bytes(resposta.into_body(), usize::MAX).await.unwrap();
        println!("{status} {}", String::from_utf8_lossy(&corpo));
    }
}
```

```output
200 OK lote 42 confere
400 Bad Request {"erro":"codigo invalido: 4x"}
404 Not Found {"erro":"sem lote 500"}
```

```notes
11 = "Cada variante do erro é um caso do domínio."
16 = "O erro vira resposta: cada variante escolhe o seu status."
26 = "`Ok` e `Err` são `IntoResponse`, então o handler pode devolver `Result`."
27 = "`map_err` troca o erro do `parse` pelo `ErroApi`, para o `?` funcionar."
```

## armadilha.rs

{{quiz:c4-trap-1}}

# Extra: camadas do tower, prazo e limite de corpo

- Uma camada embrulha o router e age antes e depois do handler.
- `DefaultBodyLimit` limita o corpo que os extractors leem, e passar do limite dá 413.
- Uma camada com `timeout` põe prazo na resposta e devolve 504 se ele estourar.

## ideia.md

```md
# Extra: camadas do tower, prazo e limite de corpo
- O axum é feito sobre o tower: um `Router` é um serviço, e uma camada (layer) embrulha um serviço em outro. `Router::layer` aplica a camada a todas as rotas registradas até ali.
- `DefaultBodyLimit::max(n)` limita a `n` bytes o corpo que os extractors aceitam (o padrão do axum é 2 MB). Passou do limite, o extractor recusa com 413 e o handler não roda.
- `middleware::from_fn` transforma uma `async fn(Request, Next)` numa camada. Chamar `proximo.run(pedido)` roda o resto da pilha, então o código antes da chamada age na ida e o código depois age na volta.
- Um prazo é isso: embrulhe `proximo.run` em `tokio::time::timeout` e devolva `StatusCode::GATEWAY_TIMEOUT` se o tempo acabar. Ao estourar, o future do handler é descartado, e a espera dele é cancelada onde estava.
- A ordem importa: cada `.layer` embrulha tudo o que veio antes, então a última camada adicionada é a primeira a ver o pedido, como o terceiro exemplo mostra.
- Camadas prontas ficam no crate `tower-http` (`TimeoutLayer`, `RequestBodyLimitLayer`, `TraceLayer`, `CorsLayer`), que os exemplos não têm. Aqui escrevemos à mão o que elas fazem.
- Veja no Lambdaria: `crates/server/src/lib.rs` aplica `middleware::from_fn_with_state` às rotas de conteúdo e de conta, e `cors`, em `crates/server/src/content/routes.rs`, é uma camada desse tipo.
- Veja o Rust Book, cap. 17.
```

## limite_de_corpo.rs

```rust
use axum::Router;
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Json};
use axum::http::{Request, header};
use axum::routing::post;
use serde_json::Value;
use tower::ServiceExt;

async fn receber(Json(carga): Json<Value>) -> String {
    format!("recebido: {carga}")
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/cargas", post(receber))
        .layer(DefaultBodyLimit::max(24));
    for corpo in [r#"{"a":1}"#, r#"{"produto":"sal marinho","quilos":4000}"#] {
        let pedido = Request::builder()
            .method("POST")
            .uri("/cargas")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(corpo))
            .unwrap();
        let resposta = app.clone().oneshot(pedido).await.unwrap();
        println!("{} bytes -> {}", corpo.len(), resposta.status());
    }
}
```

```output
7 bytes -> 200 OK
39 bytes -> 413 Payload Too Large
```

```notes
9 = "O `Json` é quem lê o corpo, então é ele que recusa um corpo grande."
17 = "Um limite de 24 bytes, pequeno para o exemplo, vale para todas as rotas acima desta camada."
18 = "O segundo corpo passa de 24 bytes."
```

## prazo_da_camada.rs

```rust
use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use std::time::Duration;
use tower::ServiceExt;

async fn rapida() -> &'static str {
    "pronta"
}

async fn lenta() -> &'static str {
    tokio::time::sleep(Duration::from_millis(300)).await;
    "pronta"
}

async fn prazo(pedido: Request, proximo: Next) -> Response {
    match tokio::time::timeout(Duration::from_millis(50), proximo.run(pedido)).await {
        Ok(resposta) => resposta,
        Err(_) => StatusCode::GATEWAY_TIMEOUT.into_response(),
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/rapida", get(rapida))
        .route("/lenta", get(lenta))
        .layer(middleware::from_fn(prazo));
    for caminho in ["/rapida", "/lenta"] {
        let pedido = Request::builder().uri(caminho).body(Body::empty()).unwrap();
        let resposta = app.clone().oneshot(pedido).await.unwrap();
        println!("{caminho} -> {}", resposta.status());
    }
}
```

```output
/rapida -> 200 OK
/lenta -> 504 Gateway Timeout
```

```notes
20 = "Uma `async fn(Request, Next)` vira camada com `from_fn`."
21 = "`proximo.run` roda o resto da pilha, aqui com 50 ms de prazo."
23 = "Estourou o prazo: o handler é descartado e a camada responde 504."
32 = "A camada embrulha as duas rotas acima dela."
```

## ordem_das_camadas.rs

```rust
use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;
use tower::ServiceExt;

async fn primeira(pedido: Request, proximo: Next) -> Response {
    println!("primeira: entrando");
    let resposta = proximo.run(pedido).await;
    println!("primeira: saindo");
    resposta
}

async fn segunda(pedido: Request, proximo: Next) -> Response {
    println!("segunda: entrando");
    let resposta = proximo.run(pedido).await;
    println!("segunda: saindo");
    resposta
}

async fn doca() -> &'static str {
    println!("handler: rodando");
    "ok"
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/doca", get(doca))
        .layer(middleware::from_fn(primeira))
        .layer(middleware::from_fn(segunda));
    let pedido = Request::builder().uri("/doca").body(Body::empty()).unwrap();
    let resposta = app.oneshot(pedido).await.unwrap();
    println!("status: {}", resposta.status());
}
```

```output
segunda: entrando
primeira: entrando
handler: rodando
primeira: saindo
segunda: saindo
status: 200 OK
```

```notes
9 = "O que vem antes de `proximo.run` roda na ida. O que vem depois roda na volta."
32 = "Esta camada foi adicionada primeiro, então fica por dentro."
33 = "Esta embrulha tudo o que veio antes, então vê o pedido primeiro."
```

## incidente-panico.log

{{quiz:c5-incident-1}}
