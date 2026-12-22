+++
title = "Testando código assíncrono e bancos"
npc = "Mestra Leontina Cobaia"
hello = [
  "Bem-vindo ao Tanque de Provas. Aqui todo casco boia em água parada antes de encontrar o mar, nada é dado como bom até ser testado, e uma prova que depende do tempo não prova nada.",
  "Hoje você aprende a escrever testes assíncronos, a chamar um router sem porta, a trocar o relógio e as chaves por falsos, a dar a cada teste o seu próprio banco, e a parar de esperar um tempo que o teste não precisa.",
]
after = "Boas provas. Cada teste rodou sozinho, ficou na sua própria água e nunca esperou o tempo."

[techniques.tokio-test-attribute]
name = "`#[tokio::test]` para testes assíncronos"
desc = "Um teste assíncrono leva `#[tokio::test]`, que monta um runtime e roda o corpo nele. Um `#[test]` comum não pode ser `async`. O trabalho que o teste lança precisa ser esperado antes de o teste acabar."

[techniques.oneshot-the-router]
name = "Chame o router com `oneshot`"
desc = "Um teste de handler manda um `Request` direto ao `Router` com `oneshot` e lê o status e o corpo, sem porta e sem servidor. Cada teste monta o seu router e o seu estado."

[techniques.fake-behind-a-trait]
name = "Falsifique as bordas atrás de um trait"
desc = "O que muda de uma execução para outra, como o relógio ou uma chave, é lido por um trait. A produção passa o de verdade e o teste passa um falso que ele controla, então nenhum teste espera o tempo nem lê a máquina."

[techniques.fresh-database-per-test]
name = "Um banco novo por teste"
desc = "Cada teste trabalha num banco que nenhum outro teste toca: o `#[sqlx::test]` cria um por teste, e uma transação que nunca recebe `commit` dá o mesmo isolamento num banco compartilhado. Testes nunca dividem linhas."

[techniques.wait-for-the-event]
name = "Espere o evento, não o relógio"
desc = "O teste espera o que precisa (uma mensagem de canal, um join) com um `timeout` como rede de segurança, nunca com um `sleep` que torce para o trabalho ter acabado. O tempo anda na mão: um relógio falso, ou o `pause` e o `advance` do Tokio."
+++

# `#[tokio::test]`

- O harness de testes roda funções comuns, e um `#[test]` comum não pode ser `async`.
- `#[tokio::test]` monta um runtime para o teste e roda o corpo nele.
- O runtime padrão tem uma thread, e `flavor = "multi_thread"` pede mais.

## ideia.md

```md
# `#[tokio::test]`
- O harness chama cada teste como uma função comum e não sabe nada de futures. Uma `async fn` marcada com `#[test]` não compila: chamá-la só cria uma future que ninguém dá `poll`.
- `#[tokio::test]` reescreve a função. Ele monta um runtime, roda o corpo até o fim com `block_on` e retorna. Um pânico ou um `assert_eq!` que falha reprova o teste como de costume. Ele precisa das features `macros` e `rt`, que o `full` inclui.
- Cada teste ganha um runtime novo, então nenhuma tarefa de um teste chega a outro. Quando o corpo acaba, o runtime é descartado e toda tarefa ainda rodando é cancelada. Um teste que lança trabalho precisa esperá-lo, com o `JoinHandle` ou um canal.
- O runtime padrão tem uma única thread. `flavor = "multi_thread"` com `worker_threads` pede um pool, e o teste só precisa dele quando o código testado exige paralelismo de verdade.
- Veja no Lambdaria: os testes de `crates/server/tests/` são `async` e começam com `#[tokio::test]`.
- Veja o Rust Book, cap. 11 e 17.
```

## teste_async.rs

```rust
use tokio::sync::oneshot;

async fn oleo_da(lanterna: u32) -> u32 {
    tokio::task::yield_now().await;
    lanterna * 100
}

fn main() {
    println!("rode os testes com cargo test");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn oleo_da_lanterna_tres() {
        assert_eq!(oleo_da(3).await, 300);
    }

    #[tokio::test]
    async fn tarefa_lancada_responde() {
        let (tx, rx) = oneshot::channel();
        tokio::spawn(async move {
            tx.send(oleo_da(2).await).unwrap();
        });
        assert_eq!(rx.await.unwrap(), 200);
    }
}
```

```output
running 2 tests
test tests::oleo_da_lanterna_tres ... ok
test tests::tarefa_lancada_responde ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
4 = "`yield_now` devolve a vez ao runtime, então esta `async fn` suspende de verdade uma vez."
16 = "`#[tokio::test]` monta um runtime e roda este corpo nele."
18 = "O `.await` funciona porque o corpo é `async`."
23 = "Um canal `oneshot` leva um valor da tarefa até o teste."
27 = "O teste espera a resposta antes de acabar. Sem esta linha, o runtime poderia sumir com a tarefa pela metade."
```

## sabores_do_runtime.rs

```rust
fn main() {
    println!("rode os testes com cargo test");
}

#[cfg(test)]
mod tests {
    use tokio::runtime::{Handle, RuntimeFlavor};

    #[tokio::test]
    async fn padrao_roda_em_uma_thread() {
        assert_eq!(Handle::current().runtime_flavor(), RuntimeFlavor::CurrentThread);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn varias_threads_so_se_pedir() {
        assert_eq!(Handle::current().runtime_flavor(), RuntimeFlavor::MultiThread);
    }

    #[tokio::test]
    async fn spawn_roda_no_runtime_do_teste() {
        let handle = tokio::spawn(async { 7 });
        assert_eq!(handle.await.unwrap(), 7);
    }
}
```

```output
running 3 tests
test tests::padrao_roda_em_uma_thread ... ok
test tests::spawn_roda_no_runtime_do_teste ... ok
test tests::varias_threads_so_se_pedir ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
9 = "Sem argumento: um runtime com uma só thread."
14 = "Os argumentos pedem um pool de 2 threads de trabalho."
21 = "O `spawn` põe a tarefa no runtime deste teste."
22 = "O teste recolhe o resultado da tarefa antes de acabar."
```

# Testando handlers do Axum com `oneshot`

- Um `Router` é um serviço, então o teste pode chamá-lo em processo, sem porta.
- O `oneshot` manda um `Request` e devolve a `Response` para ler.
- Cada teste monta o seu router e o seu estado, então os testes não dividem nada.

## ideia.md

```md
# Testando handlers do Axum com `oneshot`
- Teste de handler não precisa de socket. O `Router` é um serviço do Tower, e o `ServiceExt::oneshot` (feature `util` do `tower`) entrega a ele um `Request` e devolve a `Response` como uma future.
- O pedido sai do `Request::builder()`: um método, um `uri`, cabeçalhos e um `Body`. Para JSON ele precisa levar `content-type`, ou o extractor `Json` o recusa.
- O teste lê `response.status()` e recolhe o corpo com `to_bytes`. Confira o status primeiro: ele é o contrato.
- O `oneshot` toma o router por valor. Para mandar vários pedidos, use `clone`: os clones compartilham o estado guardado atrás de um `Arc`, e assim o teste acompanha uma mudança entre duas chamadas.
- Monte o router e o estado dentro de cada teste, com uma função como `app()`. Um router dividido entre testes os faz depender da ordem em que rodam.
- Teste as recusas: 404 para caminho não registrado, 422 para corpo que não cabe no tipo.
- Veja no Lambdaria: o `health.rs`, em `crates/server/tests/it/`, manda `GET /health` ao router com `oneshot`.
- Veja o Rust Book, cap. 11.
```

## testes_de_handler.rs

```rust
use axum::Json;
use axum::Router;
use axum::http::StatusCode;
use axum::routing::{get, post};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct NovaLanterna {
    nome: String,
    oleo_ml: u32,
}

#[derive(Serialize)]
struct Acesa {
    nome: String,
    acesa: bool,
}

async fn saude() -> &'static str {
    "ok"
}

async fn acender(Json(nova): Json<NovaLanterna>) -> (StatusCode, Json<Acesa>) {
    let acesa = nova.oleo_ml > 0;
    (StatusCode::CREATED, Json(Acesa { nome: nova.nome, acesa }))
}

fn app() -> Router {
    Router::new().route("/saude", get(saude)).route("/lanternas", post(acender))
}

fn main() {
    println!("rode os testes com cargo test");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, header};
    use tower::ServiceExt;

    async fn chamar(requisicao: Request<Body>) -> (StatusCode, String) {
        let resposta = app().oneshot(requisicao).await.unwrap();
        let status = resposta.status();
        let bytes = to_bytes(resposta.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn saude_diz_ok() {
        let requisicao = Request::builder().uri("/saude").body(Body::empty()).unwrap();
        assert_eq!(chamar(requisicao).await, (StatusCode::OK, "ok".to_string()));
    }

    #[tokio::test]
    async fn acender_uma_lanterna() {
        let requisicao = Request::builder()
            .method("POST")
            .uri("/lanternas")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"nome":"recife","oleo_ml":250}"#))
            .unwrap();
        let (status, corpo) = chamar(requisicao).await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(corpo, r#"{"nome":"recife","acesa":true}"#);
    }

    #[tokio::test]
    async fn caminho_desconhecido_e_404() {
        let requisicao = Request::builder().uri("/mar").body(Body::empty()).unwrap();
        assert_eq!(chamar(requisicao).await.0, StatusCode::NOT_FOUND);
    }
}
```

```output
running 3 tests
test tests::acender_uma_lanterna ... ok
test tests::caminho_desconhecido_e_404 ... ok
test tests::saude_diz_ok ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
28 = "O router sai de uma função comum, então cada teste pode fazer o seu."
43 = "O auxiliar manda um pedido e devolve o status e o texto do corpo."
44 = "O `oneshot` chama o router em processo. O `app()` é novo a cada chamada."
61 = "Sem o cabeçalho `content-type`, o `Json` recusaria o corpo."
72 = "Um caminho que ninguém registrou responde 404, e o teste confere."
```

## estado_por_teste.rs

```rust
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;

#[derive(Clone, Default)]
struct Porto {
    acesas: Arc<Mutex<Vec<String>>>,
}

#[derive(Deserialize)]
struct NovaLanterna {
    nome: String,
}

async fn acender(State(porto): State<Porto>, Json(nova): Json<NovaLanterna>) -> StatusCode {
    porto.acesas.lock().unwrap().push(nova.nome);
    StatusCode::CREATED
}

fn app(porto: Porto) -> Router {
    Router::new().route("/lanternas", post(acender)).with_state(porto)
}

fn main() {
    println!("rode os testes com cargo test");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, header};
    use tower::ServiceExt;

    fn post_json(corpo: &'static str) -> Request<Body> {
        Request::builder()
            .method("POST")
            .uri("/lanternas")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(corpo))
            .unwrap()
    }

    #[tokio::test]
    async fn duas_chamadas_dividem_o_porto() {
        let porto = Porto::default();
        let roteador = app(porto.clone());
        roteador.clone().oneshot(post_json(r#"{"nome":"recife"}"#)).await.unwrap();
        roteador.oneshot(post_json(r#"{"nome":"moinho velho"}"#)).await.unwrap();
        assert_eq!(*porto.acesas.lock().unwrap(), vec!["recife", "moinho velho"]);
    }

    #[tokio::test]
    async fn porto_novo_comeca_vazio() {
        let porto = Porto::default();
        assert!(porto.acesas.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn campo_faltando_e_422() {
        let resposta = app(Porto::default()).oneshot(post_json(r#"{}"#)).await.unwrap();
        assert_eq!(resposta.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
}
```

```output
running 3 tests
test tests::campo_faltando_e_422 ... ok
test tests::duas_chamadas_dividem_o_porto ... ok
test tests::porto_novo_comeca_vazio ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
10 = "O estado é uma lista atrás de `Arc` e `Mutex`. Os clones a compartilham."
25 = "O `with_state` entrega o porto a todo handler do router."
51 = "O `app` recebe o estado, então o teste guarda a sua própria referência a ele."
52 = "O `clone` dá uma segunda chamada ao mesmo router: as duas chegam à mesma lista."
54 = "O teste lê a lista compartilhada logo depois das chamadas."
59 = "Um teste que cria um `Porto` novo começa do zero."
65 = "Um corpo sem `nome` é recusado com 422 antes de o handler rodar."
```

# Falsos por traits: um relógio e uma fonte de chaves

- O que muda de uma execução para outra, como a hora ou uma chave secreta, é difícil de testar.
- Leia isso por um trait: o de verdade na produção, um falso no teste.
- Um relógio falso anda quando o teste manda, então nada espera o tempo real.

## ideia.md

```md
# Falsos por traits: um relógio e uma fonte de chaves
- Uma função que chama `SystemTime::now()` responde diferente a cada segundo, e um teste de "vale por uma hora" levaria uma hora. A saída é um código que não lê o sistema direto.
- Defina um trait para o que o código precisa, como um `Relogio` com `agora`. A função recebe `&impl Relogio`: o programa passa o relógio de verdade, e o teste passa um falso que segura na mão.
- Um relógio falso é um número que o teste move com `avancar`. Ele usa `AtomicU64`, então uma referência compartilhada consegue movê-lo e não precisa de trava.
- Uma fonte de chaves é a mesma ideia: um trait `FonteDeChaves`, o leitor de verdade (uma variável de ambiente, o banco) e um falso com poucas chaves fixas. O teste ainda pode tentar a chave ausente.
- Um `sleep` num teste é sinal de que o código não pôde ser falsificado. Esperar o tempo real deixa o teste lento e sem exatidão.
- Veja no Lambdaria: o `crates/server/src/clock.rs` tem um relógio que os testes seguram parado e movem na mão, e o trait `KeySource` está em `crates/server/src/receipt.rs`.
- Veja o Rust Book, cap. 10.2.
```

## relogio_falso.rs

```rust
use std::time::{SystemTime, UNIX_EPOCH};

trait Relogio {
    fn agora(&self) -> u64;
}

struct RelogioDoSistema;

impl Relogio for RelogioDoSistema {
    fn agora(&self) -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
    }
}

struct Passe {
    emitido_em: u64,
    vale_por: u64,
}

fn vale(passe: &Passe, relogio: &impl Relogio) -> bool {
    relogio.agora() < passe.emitido_em + passe.vale_por
}

fn main() {
    let passe = Passe { emitido_em: RelogioDoSistema.agora(), vale_por: 3600 };
    println!("vale agora: {}", vale(&passe, &RelogioDoSistema));
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;

    struct RelogioFalso(AtomicU64);

    impl RelogioFalso {
        fn em(segundo: u64) -> Self {
            RelogioFalso(AtomicU64::new(segundo))
        }

        fn avancar(&self, segundos: u64) {
            self.0.fetch_add(segundos, Ordering::SeqCst);
        }
    }

    impl Relogio for RelogioFalso {
        fn agora(&self) -> u64 {
            self.0.load(Ordering::SeqCst)
        }
    }

    #[test]
    fn vale_ate_o_ultimo_segundo() {
        let relogio = RelogioFalso::em(1_000);
        let passe = Passe { emitido_em: 1_000, vale_por: 60 };
        relogio.avancar(59);
        assert!(vale(&passe, &relogio));
    }

    #[test]
    fn vence_depois_de_uma_hora_sem_esperar() {
        let relogio = RelogioFalso::em(1_000);
        let passe = Passe { emitido_em: 1_000, vale_por: 3_600 };
        relogio.avancar(3_600);
        assert!(!vale(&passe, &relogio));
    }
}
```

```output
running 2 tests
test tests::vale_ate_o_ultimo_segundo ... ok
test tests::vence_depois_de_uma_hora_sem_esperar ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
3 = "O trait nomeia só o que o código precisa: a hora de agora."
11 = "O relógio de verdade lê o sistema. Só o `main` o usa."
20 = "A função recebe o relógio, então quem chama escolhe qual."
35 = "O falso é um número que o teste segura."
42 = "O `avancar` leva o falso adiante. O `&self` basta, graças ao atômico."
57 = "59 segundos passam num instante."
65 = "Uma hora passa, e o teste não espera."
```

## chaves_falsas.rs

```rust
use std::collections::HashMap;

trait FonteDeChaves {
    fn chave(&self, id: &str) -> Option<String>;
}

struct ChavesDoAmbiente;

impl FonteDeChaves for ChavesDoAmbiente {
    fn chave(&self, id: &str) -> Option<String> {
        std::env::var(format!("CHAVE_DO_PORTO_{id}")).ok()
    }
}

#[derive(Debug, PartialEq)]
enum ErroDeAssinatura {
    ChaveDesconhecida(String),
}

fn assinar(chaves: &impl FonteDeChaves, id: &str, mensagem: &str) -> Result<String, ErroDeAssinatura> {
    let chave = chaves.chave(id).ok_or_else(|| ErroDeAssinatura::ChaveDesconhecida(id.to_string()))?;
    Ok(format!("{id}:{}", chave.len() * mensagem.len()))
}

fn main() {
    match assinar(&ChavesDoAmbiente, "norte", "abrir o portão") {
        Ok(selo) => println!("assinado: {selo}"),
        Err(erro) => println!("não assinado: {erro:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct ChavesFalsas(HashMap<&'static str, &'static str>);

    impl FonteDeChaves for ChavesFalsas {
        fn chave(&self, id: &str) -> Option<String> {
            self.0.get(id).map(|chave| chave.to_string())
        }
    }

    #[test]
    fn assina_com_chave_conhecida() {
        let chaves = ChavesFalsas(HashMap::from([("norte", "abcd")]));
        assert_eq!(assinar(&chaves, "norte", "oi"), Ok("norte:8".to_string()));
    }

    #[test]
    fn chave_desconhecida_e_erro() {
        let chaves = ChavesFalsas(HashMap::new());
        assert_eq!(assinar(&chaves, "sul", "oi"), Err(ErroDeAssinatura::ChaveDesconhecida("sul".to_string())));
    }
}
```

```output
running 2 tests
test tests::assina_com_chave_conhecida ... ok
test tests::chave_desconhecida_e_erro ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
3 = "O trait tem um método: a chave de um id, ou nada."
11 = "A fonte de verdade lê uma variável de ambiente da máquina."
20 = "O `assinar` aceita qualquer fonte, então o teste passa a sua."
36 = "O falso guarda umas poucas chaves fixas."
52 = "Um falso vazio testa a chave ausente, que nenhuma máquina real dá sob encomenda."
```

## armadilha.rs

{{quiz:c3-trap-1}}

# Um banco novo por teste com `#[sqlx::test]`

- Testes que dividem um banco dividem linhas.
- O `#[sqlx::test]` dá a cada teste o seu próprio banco novo e entrega a ele um `PgPool`.
- Uma transação que nunca recebe `commit` também isola.

## ideia.md

```md
# Um banco novo por teste com `#[sqlx::test]`
- Dois testes que escrevem na mesma tabela veem as linhas um do outro. O resultado depende de quem rodou primeiro.
- O `#[sqlx::test]` resolve pela raiz. Para cada teste ele cria um banco vazio no servidor do `DATABASE_URL` e entrega ao teste um `PgPool` ligado a esse banco. Ninguém mais o toca.
- A macro precisa da feature `macros` do sqlx e de um `DATABASE_URL` cujo usuário crie bancos. Com a feature `migrate` ela aplica a pasta `migrations/` a cada banco novo; `migrations = false` desliga isso, como no segundo exemplo.
- O primeiro exemplo faz à mão: cada teste chama `pool.begin()`, cria o que precisa e nunca chama `commit`. No fim, o `Drop` desfaz tudo, até o `CREATE TABLE`.
- O jeito manual falha para código que abre a própria conexão ou dá `commit`. Um banco por teste não tem esse buraco.
- Veja no Lambdaria: o `review.rs`, em `crates/server/tests/it/`, marca os seus testes com `#[sqlx::test]`.
- Veja o Rust Book, cap. 11.
```

## isolamento_por_rollback.rs

```rust
use sqlx::postgres::PgPoolOptions;
use sqlx::{Postgres, Transaction};

async fn comecar_teste() -> Transaction<'static, Postgres> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new().max_connections(1).connect(&url).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("CREATE TABLE lanternas (id BIGINT PRIMARY KEY, nome TEXT NOT NULL)")
        .execute(&mut *tx)
        .await
        .unwrap();
    tx
}

fn main() {
    println!("rode os testes com cargo test");
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn contar(tx: &mut Transaction<'static, Postgres>) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM lanternas")
            .fetch_one(&mut **tx)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn primeiro_insere_uma_linha() {
        let mut tx = comecar_teste().await;
        sqlx::query("INSERT INTO lanternas VALUES (1, 'recife')").execute(&mut *tx).await.unwrap();
        assert_eq!(contar(&mut tx).await, 1);
    }

    #[tokio::test]
    async fn segundo_ainda_ve_tabela_vazia() {
        let mut tx = comecar_teste().await;
        assert_eq!(contar(&mut tx).await, 0);
    }
}
```

```output
running 2 tests
test tests::primeiro_insere_uma_linha ... ok
test tests::segundo_ainda_ve_tabela_vazia ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
7 = "O `begin` abre a transação. Nada daqui para baixo recebe `commit`."
8 = "O `CREATE TABLE` roda dentro da transação, então nenhum outro teste vê esta tabela."
12 = "O auxiliar devolve a transação aberta. Quando o teste acaba, o `Drop` desfaz tudo."
40 = "Esta transação começa vazia: o que outro teste fez não chega aqui, pois nenhum recebe `commit`."
```

## atributo_sqlx_test.rs

```rust
use sqlx::PgPool;

fn main() {
    println!("rode os testes com cargo test");
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn esquema(pool: &PgPool) {
        sqlx::query("CREATE TABLE lanternas (id BIGINT PRIMARY KEY, nome TEXT NOT NULL)")
            .execute(pool)
            .await
            .unwrap();
    }

    #[sqlx::test(migrations = false)]
    async fn primeiro_grava_sua_linha(pool: PgPool) {
        esquema(&pool).await;
        sqlx::query("INSERT INTO lanternas VALUES (1, 'recife')").execute(&pool).await.unwrap();
        let linhas: i64 = sqlx::query_scalar("SELECT count(*) FROM lanternas")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(linhas, 1);
    }

    #[sqlx::test(migrations = false)]
    async fn segundo_tem_seu_proprio_banco(pool: PgPool) {
        esquema(&pool).await;
        let linhas: i64 = sqlx::query_scalar("SELECT count(*) FROM lanternas")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(linhas, 0);
    }
}
```

```output
running 2 tests
test tests::primeiro_grava_sua_linha ... ok
test tests::segundo_tem_seu_proprio_banco ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
18 = "O atributo cria um banco novo e vazio e o entrega ao teste como `pool`."
29 = "Mesmo nome de tabela, outro banco: sem choque."
36 = "A linha do primeiro teste não está aqui."
```

## incidente-teste-instavel.log

{{quiz:c4-incident-1}}

# Mais fundo: controlando o tempo e testes instáveis

- Um teste instável passa e falha com o mesmo código.
- As causas de sempre: tempo real, estado compartilhado, a ordem das tarefas e a máquina.
- O `pause` e o `advance` do Tokio só movem os temporizadores do próprio Tokio.

## ideia.md

```md
# Mais fundo: controlando o tempo e testes instáveis
- Um teste instável passa numa execução e falha na seguinte, com o mesmo código. Quase sempre é uma de quatro causas: o teste espera o tempo real; dois testes dividem estado (um banco, um arquivo, um global); o teste supõe uma ordem entre tarefas que nada garante; ou depende da máquina (carga, relógio, portas).
- Um `sleep` seguido de "já deve ter acabado" é a mais comum. Uma máquina lenta quebra o teste, uma rápida desperdiça o tempo. Espere o evento: um `JoinHandle`, ou um canal. Envolva a espera num `timeout` grande o bastante para nunca disparar numa execução boa, assim uma trava vira falha e não um job preso.
- Para testar código que depende dos temporizadores do Tokio, o Tokio tem um relógio pausado: `#[tokio::test(start_paused = true)]` ou `tokio::time::pause()`. Enquanto ele está pausado, o `tokio::time::advance` leva o tempo adiante de uma vez, e um `sleep` de uma hora acaba sem tempo real nenhum. Ele precisa da feature `test-util`, que o `full` deixa de fora, então ela entra nas dev-dependencies: `tokio = { version = "1", features = ["test-util"] }`. O pin usado por estes exemplos não tem `test-util`, então eles mostram a mesma ideia na mão.
- O relógio pausado move só os temporizadores do Tokio. O `SystemTime::now()` e o `now()` do banco continuam no tempo real. Quando o código lê esses, use um trait de relógio, como no capítulo 3.
- Um falso que você conduz na mão, como o canal de tiques do segundo exemplo, não precisa de feature: o teste é o relógio.
- Veja no Lambdaria: `start_paused` em `crates/server/tests/it/ws.rs`, e `test-util` em `crates/server/Cargo.toml`.
- Veja o Rust Book, cap. 17.
```

## esperar_o_evento.rs

```rust
use std::time::Duration;

use tokio::sync::oneshot;
use tokio::time::timeout;

async fn tocar_sino(pronto: oneshot::Sender<u32>) {
    tokio::task::yield_now().await;
    let _ = pronto.send(3);
}

fn main() {
    println!("rode os testes com cargo test");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn espera_o_evento_nao_o_relogio() {
        let (pronto, tocou) = oneshot::channel();
        tokio::spawn(tocar_sino(pronto));
        let badaladas = timeout(Duration::from_secs(5), tocou).await.unwrap().unwrap();
        assert_eq!(badaladas, 3);
    }

    #[tokio::test]
    async fn sino_mudo_falha_o_teste_rapido() {
        let (pronto, tocou) = oneshot::channel::<u32>();
        drop(pronto);
        let resposta = timeout(Duration::from_secs(5), tocou).await.unwrap();
        assert!(resposta.is_err());
    }
}
```

```output
running 2 tests
test tests::espera_o_evento_nao_o_relogio ... ok
test tests::sino_mudo_falha_o_teste_rapido ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
22 = "O trabalhador roda à parte do teste, que não deve adivinhar quando ele acaba."
23 = "O teste espera a mensagem. O `timeout` transforma uma trava em falha depois de 5 segundos, e nunca dispara numa execução boa."
30 = "Um trabalhador que morre sem responder fecha o canal."
31 = "A espera acaba na hora com um erro, não depois de 5 segundos."
```

## tique_na_mao.rs

```rust
use tokio::sync::mpsc;

async fn rodar_sino(mut tiques: mpsc::Receiver<()>) -> Vec<u32> {
    let mut vistos = 0;
    let mut badaladas = Vec::new();
    while tiques.recv().await.is_some() {
        vistos += 1;
        if vistos % 2 == 0 {
            badaladas.push(vistos);
        }
    }
    badaladas
}

#[tokio::main]
async fn main() {
    let (tx, rx) = mpsc::channel(1);
    let sino = tokio::spawn(rodar_sino(rx));
    let mut mare = tokio::time::interval(std::time::Duration::from_millis(10));
    for _ in 0..4 {
        mare.tick().await;
        tx.send(()).await.unwrap();
    }
    drop(tx);
    println!("badaladas: {:?}", sino.await.unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn toca_a_cada_dois_tiques() {
        let (tx, rx) = mpsc::channel(8);
        let sino = tokio::spawn(rodar_sino(rx));
        for _ in 0..5 {
            tx.send(()).await.unwrap();
        }
        drop(tx);
        assert_eq!(sino.await.unwrap(), vec![2, 4]);
    }

    #[tokio::test]
    async fn sem_tiques_sem_badaladas() {
        let (tx, rx) = mpsc::channel(8);
        let sino = tokio::spawn(rodar_sino(rx));
        drop(tx);
        assert!(sino.await.unwrap().is_empty());
    }
}
```

```output
running 2 tests
test tests::sem_tiques_sem_badaladas ... ok
test tests::toca_a_cada_dois_tiques ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
3 = "O trabalhador só reage a tiques. Ele não sabe de onde vêm."
19 = "No `main`, um temporizador de verdade faz os tiques."
37 = "No teste, o teste é a maré: um envio é um tique."
40 = "Cinco tiques, duas badaladas e nenhuma espera."
```
