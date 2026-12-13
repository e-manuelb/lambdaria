+++
title = "Serde e JSON"
npc = "Mestre Aurélio Malote"
hello = [
  "Bem-vindo à Agência do Malote. Tudo que passa por este balcão vira texto num envelope, viaja e precisa voltar a ser exatamente o que era, mesmo quando o remetente é de outra época.",
  "Hoje você aprende a ligar tipos Rust a JSON com serde, a combinar nomes e campos opcionais, a etiquetar enums e a versionar o envelope sem quebrar quem ainda usa o formato antigo.",
]
after = "Carimbo firme. O texto voltou a ser o tipo certo, nenhum campo sumiu sem aviso e o cliente antigo continuou lendo."

[techniques.derive-and-parse-into-types]
name = "Derive e leia para tipos"
desc = "`#[derive(Serialize, Deserialize)]` liga um tipo ao JSON. Leia a entrada direto para um tipo seu, e deixe os erros de campo e de tipo aparecerem na borda, em vez de espalhar `Value` pelo programa."

[techniques.state-the-field-contract]
name = "Diga o contrato dos campos"
desc = "Use `rename_all` para os nomes, `default` para o campo que falta, `skip_serializing_if` para o que é vazio e `deny_unknown_fields` quando ignorar uma chave em silêncio esconderia um engano."

[techniques.tag-enums-and-version-envelopes]
name = "Etiquete enums e versione o envelope"
desc = "Escolha de propósito como um enum aparece no JSON (`tag`, `content` ou `untagged`) e embrulhe cada mensagem num envelope com versão. Um campo novo nasce com `default`, para o cliente antigo continuar valendo."
+++

# Derive e `serde_json`

- `#[derive(Serialize, Deserialize)]` liga uma struct ao JSON.
- `to_string` escreve o texto, e `from_str` lê para um tipo e devolve um `Result`.
- `Value` aceita qualquer JSON, mas um tipo seu recusa o que não combina.

## ideia.md

```md
# Derive e `serde_json`
- O `serde` separa dois assuntos: o seu tipo e o formato do texto. `#[derive(Serialize, Deserialize)]` escreve o código que liga um ao outro, e o `serde_json` é o formato JSON.
- `serde_json::to_string(&valor)` devolve o texto. `serde_json::from_str::<T>(texto)` devolve `Result<T, Error>`, e `T` é o tipo que você quer receber. O primeiro exemplo escreve uma struct e a lê de volta.
- Todo campo também precisa ser serializável. `u32`, `String`, `Vec<T>`, `Option<T>` e os seus próprios tipos com `derive` já são, e um campo sem a trait é erro de compilação, não surpresa na execução.
- O nome do campo vira a chave do JSON. Uma chave que sobra no texto é ignorada por padrão, e uma que falta é erro, a menos que você diga o contrário (próximo capítulo).
- `serde_json::Value` guarda qualquer JSON, sem tipo. Serve para espiar algo desconhecido, mas adia o erro: no segundo exemplo, um texto onde se queria um número passa como `Value` e é recusado como `u32`.
- O erro de `from_str` diz o que esperava, o que achou, a linha e a coluna. Trate-o como um valor comum: devolva-o ao chamador ou responda ao cliente, em vez de um `unwrap` numa entrada que veio de fora.
- Veja no Lambdaria: `encode` e `decode` em `crates/shared/src/protocol.rs` envolvem `to_string` e `from_str`, e `decode` devolve um `DecodeError` em vez de entrar em pânico.
- Veja o Rust Book, cap. 10.
```

## ida_e_volta.rs

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Encomenda {
    codigo: u32,
    destino: String,
    peso_g: u32,
}

fn main() {
    let caixa = Encomenda { codigo: 17, destino: String::from("Porto Alto"), peso_g: 480 };
    let texto = serde_json::to_string(&caixa).unwrap();
    println!("{texto}");
    let de_volta: Encomenda = serde_json::from_str(&texto).unwrap();
    println!("{de_volta:?}");
}
```

```output
{"codigo":17,"destino":"Porto Alto","peso_g":480}
Encomenda { codigo: 17, destino: "Porto Alto", peso_g: 480 }
```

```notes
3 = "`derive` escreve o código que liga esta struct ao JSON."
12 = "`to_string` escreve o texto, e as chaves são os nomes dos campos."
14 = "`from_str` devolve um `Result`, e o tipo anotado diz o que ler."
```

## tipo_errado.rs

```rust
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
struct Encomenda {
    codigo: u32,
    destino: String,
}

fn main() {
    let texto = r#"{"codigo": "17", "destino": "Porto Alto"}"#;
    let solto: Value = serde_json::from_str(texto).unwrap();
    println!("solto: {}", solto["codigo"]);
    match serde_json::from_str::<Encomenda>(texto) {
        Ok(caixa) => println!("{caixa:?}"),
        Err(erro) => println!("erro: {erro}"),
    }
}
```

```output
solto: "17"
erro: invalid type: string "17", expected u32 at line 1 column 15
```

```notes
12 = "Como `Value`, qualquer JSON é aceito, até um texto onde se queria um número."
14 = "Como `Encomenda`, o mesmo texto é recusado, com o campo, o tipo e a posição."
```

# Nomes, padrões e campos de mais

- `rename_all` e `rename` ajustam as chaves do JSON sem mudar os nomes em Rust.
- `default` preenche o campo que falta, e `skip_serializing_if` deixa de fora o que está vazio.
- `deny_unknown_fields` recusa uma chave desconhecida em vez de ignorá-la.

## ideia.md

```md
# Nomes, padrões e campos de mais
- Rust usa `snake_case` e muito JSON usa `camelCase`. `#[serde(rename_all = "camelCase")]` traduz todas as chaves da struct, e `rename` muda uma só. O nome em Rust não muda.
- Ao ler, um campo que falta é erro, salvo se for `Option<T>` ou tiver `#[serde(default)]`. `default` usa o `Default` do tipo, e `default` com um caminho chama a sua função, como `volumes_padrao`.
- Ao escrever, `skip_serializing_if` com `Option::is_none` ou `Vec::is_empty` deixa a chave de fora quando o valor é vazio. `default` a lê de volta como vazia.
- Por padrão, uma chave que a struct não conhece é ignorada sem aviso. Isso deixa o leitor aceitar campos novos, mas esconde erro de digitação: no último exemplo, `pezo_g` some e o valor dele nunca é lido.
- `#[serde(deny_unknown_fields)]` faz a leitura falhar e listar as chaves esperadas. Use-o onde o seu código controla a entrada, como um arquivo de configuração, e uma chave a mais é quase sempre engano. Não o use onde o remetente pode ser mais novo que você.
- Veja no Lambdaria: `RoomName` em `crates/shared/src/protocol.rs` guarda `place` com `default` e `skip_serializing_if`, e assim remetentes antigos e novos se entendem.
```

## nomes_e_padroes.rs

```rust
use serde::Deserialize;

fn volumes_padrao() -> u32 {
    1
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pedido {
    codigo_postal: String,
    #[serde(default)]
    urgente: bool,
    #[serde(default = "volumes_padrao")]
    volumes: u32,
}

fn main() {
    let curto = r#"{"codigoPostal": "40010"}"#;
    let cheio = r#"{"codigoPostal": "40010", "urgente": true, "volumes": 3}"#;
    println!("{:?}", serde_json::from_str::<Pedido>(curto).unwrap());
    println!("{:?}", serde_json::from_str::<Pedido>(cheio).unwrap());
}
```

```output
Pedido { codigo_postal: "40010", urgente: false, volumes: 1 }
Pedido { codigo_postal: "40010", urgente: true, volumes: 3 }
```

```notes
8 = "`rename_all` troca as chaves de `codigo_postal` para `codigoPostal`."
11 = "Sem a chave, `urgente` vira `false`, o `Default` de `bool`."
13 = "`default` com um caminho chama a sua função quando a chave falta."
```

## omitir_vazios.rs

```rust
use serde::Serialize;

#[derive(Serialize)]
struct Recibo {
    codigo: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    obs: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    selos: Vec<String>,
    #[serde(rename = "pago")]
    quitado: bool,
}

fn main() {
    let vazio = Recibo { codigo: 5, obs: None, selos: vec![], quitado: true };
    let cheio = Recibo {
        codigo: 6,
        obs: Some(String::from("fragil")),
        selos: vec![String::from("A"), String::from("B")],
        quitado: false,
    };
    println!("{}", serde_json::to_string(&vazio).unwrap());
    println!("{}", serde_json::to_string(&cheio).unwrap());
}
```

```output
{"codigo":5,"pago":true}
{"codigo":6,"obs":"fragil","selos":["A","B"],"pago":false}
```

```notes
6 = "Com `None`, a chave `obs` nem é escrita."
8 = "Um vetor vazio também fica de fora."
10 = "`rename` troca só esta chave: `quitado` sai como `pago`."
```

## campo_desconhecido.rs

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Frouxo {
    codigo: u32,
    peso_g: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Estrito {
    codigo: u32,
    peso_g: u32,
}

fn main() {
    let texto = r#"{"codigo": 9, "peso_g": 300, "pezo_g": 450}"#;
    println!("{:?}", serde_json::from_str::<Frouxo>(texto).map_err(|e| e.to_string()));
    println!("{:?}", serde_json::from_str::<Estrito>(texto).map_err(|e| e.to_string()));
}
```

```output
Ok(Frouxo { codigo: 9, peso_g: 300 })
Err("unknown field `pezo_g`, expected `codigo` or `peso_g` at line 1 column 37")
```

```notes
4 = "Esta struct ignora as chaves que não conhece, então `pezo_g` passa sem aviso."
10 = "Com `deny_unknown_fields` a leitura falha e lista as chaves esperadas."
```

# Enums: estilos de etiqueta

- O estilo externo, o padrão, escreve o nome da variante como chave.
- `tag` põe o nome dentro do objeto, e `tag` com `content` o separa dos dados.
- `untagged` não escreve nome nenhum e tenta cada variante, na ordem.

## ideia.md

```md
# Enums: estilos de etiqueta
- Um enum precisa dizer qual variante o JSON carrega. O `serde` tem quatro estilos, e trocá-lo muda o JSON que todo cliente lê.
- Externo, o padrão: `{"Entregue":{"codigo":8}}`, e uma variante sem dados vira só a string `"Perdida"`. O primeiro exemplo mostra as duas formas.
- Interno, `#[serde(tag = "tipo")]`: o nome vai numa chave `tipo`, ao lado dos campos. Só aceita variantes de struct e sem dados, não uma de tupla com um número só.
- Adjacente, `tag = "tipo", content = "dados"`: o nome e os dados ficam em duas chaves, `{"tipo":"peso","dados":480}`. Aceita variantes de qualquer forma.
- Sem etiqueta, `#[serde(untagged)]`: nada marca a variante. O `serde` tenta cada uma na ordem e fica com a primeira que serve, então a ordem importa, e o erro é vago, como o último exemplo mostra.
- `rename_all = "snake_case"` vale também para os nomes das variantes. Uma etiqueta que não existe dá `unknown variant`, com a lista das conhecidas, e é esse erro que um servidor pode transformar em resposta de mensagem inválida.
- Veja no Lambdaria: `ClientMsg` e `ServerMsg` em `crates/shared/src/protocol.rs` usam `#[serde(tag = "type", rename_all = "snake_case")]`.
- Veja o Rust Book, cap. 6.
```

## etiqueta_interna.rs

```rust
use serde::Serialize;

#[derive(Serialize)]
enum Padrao {
    Entregue { codigo: u32 },
    Perdida,
}

#[derive(Serialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
enum Interna {
    Entregue { codigo: u32 },
    Perdida,
}

fn main() {
    println!("{}", serde_json::to_string(&Padrao::Entregue { codigo: 8 }).unwrap());
    println!("{}", serde_json::to_string(&Padrao::Perdida).unwrap());
    println!("{}", serde_json::to_string(&Interna::Entregue { codigo: 8 }).unwrap());
    println!("{}", serde_json::to_string(&Interna::Perdida).unwrap());
}
```

```output
{"Entregue":{"codigo":8}}
"Perdida"
{"tipo":"entregue","codigo":8}
{"tipo":"perdida"}
```

```notes
4 = "Padrão: o nome da variante vira a chave, ou só uma string se não há dados."
10 = "`tag` põe o nome numa chave `tipo`, dentro do mesmo objeto."
```

## etiqueta_adjacente.rs

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dados", rename_all = "snake_case")]
enum Aviso {
    Peso(u32),
    Destino(String),
    Fechar,
}

fn main() {
    for aviso in [Aviso::Peso(480), Aviso::Destino(String::from("Cais Sul")), Aviso::Fechar] {
        let texto = serde_json::to_string(&aviso).unwrap();
        let volta: Aviso = serde_json::from_str(&texto).unwrap();
        println!("{texto} -> {volta:?}");
    }
}
```

```output
{"tipo":"peso","dados":480} -> Peso(480)
{"tipo":"destino","dados":"Cais Sul"} -> Destino("Cais Sul")
{"tipo":"fechar"} -> Fechar
```

```notes
4 = "`tag` e `content` separam o nome e os dados em duas chaves."
6 = "Uma variante de tupla com um número só cabe aqui, o que `tag` sozinha não aceita."
8 = "Uma variante sem dados escreve só a etiqueta."
```

## sem_etiqueta.rs

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
enum Comando {
    Abrir { porta: u8 },
    Fechar { porta: u8 },
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Leitura {
    Numero(i64),
    Texto(String),
}

fn main() {
    let desconhecido = r#"{"tipo": "trancar", "porta": 2}"#;
    println!("{:?}", serde_json::from_str::<Comando>(desconhecido).map_err(|e| e.to_string()));
    println!("{:?}", serde_json::from_str::<Leitura>("42").map_err(|e| e.to_string()));
    println!("{:?}", serde_json::from_str::<Leitura>(r#""quarenta""#).map_err(|e| e.to_string()));
    println!("{:?}", serde_json::from_str::<Leitura>("[42]").map_err(|e| e.to_string()));
}
```

```output
Err("unknown variant `trancar`, expected `abrir` or `fechar` at line 1 column 18")
Ok(Numero(42))
Ok(Texto("quarenta"))
Err("data did not match any variant of untagged enum Leitura")
```

```notes
4 = "Uma etiqueta fora da lista dá `unknown variant` e mostra as conhecidas."
11 = "`untagged` não escreve nem lê etiqueta: tenta cada variante na ordem."
22 = "Nenhuma variante serve, e o erro não diz qual campo falhou."
```

# Envelopes versionados e compatibilidade

- Um envelope `{ v, msg }` deixa ler a versão antes de decidir como ler o resto.
- `IgnoredAny` lê o cabeçalho sem guardar a mensagem.
- Um campo novo precisa nascer com `default`, ou o cliente antigo quebra.

## ideia.md

```md
# Envelopes versionados e compatibilidade
- Quem lê e quem escreve raramente atualizam juntos. Um envelope, `{"v":2,"msg":{...}}`, põe a versão num lugar fixo e a mensagem dentro, e `Envelope<T>` serve para qualquer tipo de mensagem.
- Duas passadas evitam o erro errado. A primeira lê `Envelope<IgnoredAny>`: confere que `msg` é JSON válido, mas não guarda nada. Se `v` não é a esperada, recuse a versão. Só então a segunda passada lê `Envelope<Mensagem>`.
- Sem elas, uma mensagem futura com variante desconhecida pareceria malformada, escondendo o problema da versão. No último exemplo, `rastrear` é recusada pela versão com `v` 3 e pela forma com `v` 2.
- Para trás: dados da versão antiga seguem legíveis se a mudança só acrescenta. Um campo novo ganha `#[serde(default)]` (ou é `Option`), e `V2` lê o texto sem `seguro`.
- Para frente: o leitor antigo ignora a chave que não conhece, como `V1`. `deny_unknown_fields` num tipo que cruza versões tira essa tolerância.
- Um campo novo obrigatório, como `prioridade` em `V3`, faz o JSON antigo falhar com `missing field`. Quando a mudança não é só acrescentar, aumente `v`.
- Veja no Lambdaria: `Envelope`, `decode` e `PROTOCOL_VERSION` em `crates/shared/src/protocol.rs` (ADR 002) fazem as duas passadas.
- Veja o Rust Book, cap. 10.
```

## envelope_versao.rs

```rust
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

const VERSAO: u16 = 2;

#[derive(Debug, Serialize, Deserialize)]
struct Envelope<T> {
    v: u16,
    msg: T,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
enum Mensagem {
    Postar { codigo: u32 },
    Cancelar { codigo: u32 },
}

fn ler(texto: &str) -> Result<Mensagem, String> {
    let cabecalho: Envelope<IgnoredAny> = serde_json::from_str(texto).map_err(|_| "malformado".to_string())?;
    if cabecalho.v != VERSAO {
        return Err(format!("versao {} nao suportada", cabecalho.v));
    }
    let envelope: Envelope<Mensagem> = serde_json::from_str(texto).map_err(|_| "malformado".to_string())?;
    Ok(envelope.msg)
}

fn main() {
    let saida = Envelope { v: VERSAO, msg: Mensagem::Postar { codigo: 31 } };
    println!("{}", serde_json::to_string(&saida).unwrap());
    println!("{:?}", ler(r#"{"v":2,"msg":{"tipo":"cancelar","codigo":31}}"#));
    println!("{:?}", ler(r#"{"v":3,"msg":{"tipo":"rastrear","codigo":31}}"#));
    println!("{:?}", ler(r#"{"v":2,"msg":{"tipo":"rastrear","codigo":31}}"#));
}
```

```output
{"v":2,"msg":{"tipo":"postar","codigo":31}}
Ok(Cancelar { codigo: 31 })
Err("versao 3 nao suportada")
Err("malformado")
```

```notes
20 = "Primeira passada: confere `v` e que `msg` é JSON, sem guardar a mensagem."
32 = "Versão 3: recusada pela versão, mesmo com uma variante que não existe."
```

## cliente_antigo.rs

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct V1 {
    codigo: u32,
    destino: String,
}

#[derive(Debug, Deserialize)]
struct V2 {
    codigo: u32,
    destino: String,
    #[serde(default)]
    seguro: bool,
}

#[derive(Debug, Deserialize)]
struct V3 {
    codigo: u32,
    destino: String,
    prioridade: u8,
}

fn main() {
    let antigo = r#"{"codigo": 4, "destino": "Vila Nova"}"#;
    let novo = r#"{"codigo": 4, "destino": "Vila Nova", "seguro": true}"#;
    println!("{:?}", serde_json::from_str::<V1>(novo).map_err(|e| e.to_string()));
    println!("{:?}", serde_json::from_str::<V2>(antigo).map_err(|e| e.to_string()));
    println!("{:?}", serde_json::from_str::<V3>(antigo).map_err(|e| e.to_string()));
}
```

```output
Ok(V1 { codigo: 4, destino: "Vila Nova" })
Ok(V2 { codigo: 4, destino: "Vila Nova", seguro: false })
Err("missing field `prioridade` at line 1 column 37")
```

```notes
4 = "`V1` é o leitor antigo: ignora a chave `seguro`, que não conhece."
13 = "`default` deixa `V2` ler o JSON escrito antes de `seguro` existir."
21 = "`V3` exige a chave nova, e o JSON antigo falha com `missing field`."
```

## armadilha.rs

{{quiz:c4-trap-1}}

# Extra: leitura emprestada e `flatten`

- Um campo `&str` pode apontar para o texto de entrada, sem copiar.
- Um escape no JSON obriga a copiar, e `Cow` com `#[serde(borrow)]` aceita os dois casos.
- `flatten` junta os campos de uma struct, ou de um mapa, no mesmo objeto.

## ideia.md

```md
# Extra: leitura emprestada e `flatten`
- `from_str` aceita um tipo com referência: `struct Etiqueta<'a> { nome: &'a str }`. O `&str` aponta para dentro do texto de entrada, sem alocar, então `Etiqueta` não pode viver mais que o texto. É o oposto de `DeserializeOwned`, que `decode` pede porque o resultado não pode depender do texto recebido.
- Só dá para emprestar quando o texto no JSON é igual aos bytes. Com um escape (`\"`, `\n`, `\u00e9`) o texto precisa ser refeito, e não há um pedaço contínuo do original para apontar. A leitura falha com "expected a borrowed string", como o primeiro exemplo mostra para um nome com aspas.
- `Cow<'a, str>` com `#[serde(borrow)]` resolve: empresta quando pode (`Cow::Borrowed`) e aloca só quando há escape (`Cow::Owned`). O exemplo confere isso.
- Emprestar vale quando o texto de entrada vive o bastante e a cópia pesa, como num processamento em lote. Para uma mensagem entregue a outra tarefa, o tipo com dono é mais simples.
- `#[serde(flatten)]` num campo traz as chaves dele para o nível do pai. Uma struct achatada, como `selo`, reaproveita um grupo de campos entre tipos. Um `BTreeMap<String, Value>` achatado recolhe as chaves que sobraram, e a escrita as devolve em ordem.
- Dois cuidados: `flatten` não combina com `deny_unknown_fields`, e o mapa de sobras esconde um erro de digitação, como a chave ignorada do capítulo 2.
- Veja o Rust Book, cap. 10.
```

## texto_emprestado.rs

```rust
use serde::Deserialize;
use std::borrow::Cow;

#[derive(Debug, Deserialize)]
struct Etiqueta<'a> {
    nome: &'a str,
}

#[derive(Debug, Deserialize)]
struct Dono<'a> {
    #[serde(borrow)]
    nome: Cow<'a, str>,
}

fn main() {
    let simples = r#"{"nome": "Ana"}"#;
    let escapado = r#"{"nome": "Ana \"Zeca\""}"#;
    match serde_json::from_str::<Etiqueta>(simples) {
        Ok(etiqueta) => println!("{etiqueta:?}"),
        Err(erro) => println!("erro: {erro}"),
    }
    match serde_json::from_str::<Etiqueta>(escapado) {
        Ok(etiqueta) => println!("{etiqueta:?}"),
        Err(erro) => println!("erro: {erro}"),
    }
    for texto in [simples, escapado] {
        let dono: Dono = serde_json::from_str(texto).unwrap();
        let emprestado = matches!(dono.nome, Cow::Borrowed(_));
        println!("{} emprestado: {emprestado}", dono.nome);
    }
}
```

```output
Etiqueta { nome: "Ana" }
erro: invalid type: string "Ana \"Zeca\"", expected a borrowed string at line 1 column 23
Ana emprestado: true
Ana "Zeca" emprestado: false
```

```notes
6 = "Um `&str` aponta para o texto de entrada, sem copiar."
11 = "`borrow` deixa o `Cow` apontar para o texto quando pode."
22 = "O escape no JSON impede apontar para o original, e a leitura falha."
28 = "`Cow::Borrowed` sem escape, `Cow::Owned` com escape."
```

## campos_achatados.rs

```rust
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Serialize, Deserialize)]
struct Selo {
    carimbo: String,
    fiscal: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct Registro {
    codigo: u32,
    #[serde(flatten)]
    selo: Selo,
    #[serde(flatten)]
    extras: BTreeMap<String, Value>,
}

fn main() {
    let texto = r#"{"codigo": 12, "carimbo": "NORTE", "fiscal": 77, "cor": "azul", "lote": 3}"#;
    let registro: Registro = serde_json::from_str(texto).unwrap();
    println!("{registro:?}");
    println!("{}", serde_json::to_string(&registro).unwrap());
}
```

```output
Registro { codigo: 12, selo: Selo { carimbo: "NORTE", fiscal: 77 }, extras: {"cor": String("azul"), "lote": Number(3)} }
{"codigo":12,"carimbo":"NORTE","fiscal":77,"cor":"azul","lote":3}
```

```notes
14 = "`flatten` traz `carimbo` e `fiscal` para o mesmo nível de `codigo`."
16 = "O mapa achatado recolhe as chaves que sobraram."
23 = "`cor` e `lote` ficaram no mapa, e voltam a ser escritos."
```

## incidente-campo.log

{{quiz:c5-incident-1}}
