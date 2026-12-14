+++
title = "Coleções e escritas seguras"
npc = "Arquivista Bernarda Marcador"
hello = [
  "Cada livro-razão aqui é lido por muitas mãos, e cada página pode mudar debaixo delas.",
  "Diga como um leitor guarda o seu lugar, e como um escritor evita rasgar a página.",
]
after = "Prometa pouco, confira antes de escrever e nunca jogue nada fora por acidente."

[techniques.bind-cursor-to-query]
name = "Amarrar o cursor à consulta"
desc = "O token de página leva a posição, uma impressão digital do filtro e da ordem, e uma validade. Um token usado com outra consulta, ou tarde demais, é um 400, nunca uma página errada em silêncio."

[techniques.per-item-results]
name = "Um resultado por item"
desc = "Um lote diz se é tudo-ou-nada ou parcial. O parcial devolve um resultado por item, na ordem enviada, para o cliente repetir só o que falhou."

[techniques.if-match-on-write]
name = "If-Match em toda escrita"
desc = "A escrita leva o ETag que leu, e a conferência da versão faz parte do próprio update. Uma escrita velha recebe 412 e o cliente lê de novo antes de mudar qualquer coisa."

[techniques.evolve-by-adding]
name = "Evoluir somando"
desc = "Some o novo ao lado do velho, mova os clientes, remova o velho. Um significado novo ganha um nome novo, porque nenhuma ferramenta de diff enxerga mudança de significado."

[[further_reading]]
title = "API Design Patterns"
author = "JJ Geewax"
chapter = "partes 5-6"
+++

# Páginas que continuam verdadeiras

- Isto vai além de desenho de API e OpenAPI: o que o token de página guarda, e o que uma página promete.
- O token é amarrado à sua consulta e expira.
- Filtros são uma linguagem pequena: liste os campos.

## idea.md

```md
# Páginas que continuam verdadeiras
- O **token opaco** guarda a posição, uma **impressão digital** do filtro e da ordem, e uma validade.
- Um token usado com outro filtro ou outra ordem, ou depois de expirar, recebe 400 com um tipo de erro estável. O cliente recomeça na página um.
- O tamanho da página não vai no token: o cliente pode mudar o `limit` entre as páginas.
- Páginas **vivas** acompanham os dados: nada aparece duas vezes, mas uma linha nascida acima do cursor nunca aparece. Serve para feeds.
- Páginas de **snapshot** fixam uma versão de leitura no token: a mesma lista da primeira à última página, ao preço de guardar versões antigas até ele expirar. Serve para exportações e relatórios.
- **Filtro**: poucos campos como parâmetros simples (`status=open`); muitos como uma expressão, `status = "open" AND total > 100`, lida por uma gramática pequena.
- Aceite só campos e operadores listados, limite o tamanho e responda 400 a um campo desconhecido: um filtro ignorado devolve tudo.
- Os valores chegam ao banco como parâmetros, nunca colados no SQL.
```

```panel
kind = "table"
title = "Duas promessas"
header = ["", "Viva", "Snapshot"]
rows = [
  ["O token guarda", "última chave, impressão digital, validade", "o mesmo, mais uma versão de leitura"],
  ["Linha apagada antes da sua página", "pulada, já se foi", "ainda listada"],
  ["Linha alterada depois da página 1", "vista como está agora", "vista como era"],
  ["Custo", "nada a mais", "versões antigas guardadas até expirar"],
  ["Serve para", "feeds, telas", "exportações, relatórios"],
]
```

## trap-token.txt

{{quiz:c1-trap-1}}

# Muitas de uma vez

- Um lote é tudo-ou-nada ou sucesso parcial, e o contrato diz qual.
- Apagar por critério é a chamada mais perigosa de uma API: pede uma prévia.
- Exportar e importar são jobs com snapshot, relatório e jeito de retomar.

## idea.md

```md
# Muitas de uma vez
- Um **lote** leva muitas operações numa chamada. Os dois tipos limitam o número de itens e o tamanho do corpo.
- **Tudo-ou-nada**: uma transação, um status. Use quando os itens dependem uns dos outros, como mover dinheiro entre contas.
- **Sucesso parcial**: um resultado por item, na ordem enviada, com índice, status e erro. O cliente repete só os que falharam.
- Nunca responda 200 com as falhas escondidas dentro.
- **Apagar por critério** remove tudo que casa com um filtro: `DELETE /orders?filter=...`.
- Rejeite um filtro vazio e um campo desconhecido.
- `validate_only=true` roda a mesma validação da chamada real, não muda nada, e responde com a contagem e uma amostra do que sairia.
- A chamada real devolve `expected_count`, e o servidor recusa se o número for outro.
- **Exportar** é um job: o mesmo filtro da listagem, um snapshot (capítulo 1), um arquivo que expira.
- **Importar** também é um job: cada registro é validado, o relatório lista as linhas que falharam, e ele retoma da última boa. Uma chave natural impede que uma segunda importação do mesmo arquivo duplique.
```

```notes
8 = "É o mesmo caminho de código da chamada real, então a prévia não pode discordar dela."
```

```panel
kind = "flow"
title = "Um delete em massa que dá para desfazer na cabeça"
steps = [
  "Filtro em campos listados",
  "validate_only: contagem e amostra",
  "Chamada real com expected_count",
  "Servidor compara e apaga",
  "Relatório do que saiu",
]
```

## incident-cleanup.txt

{{quiz:c2-incident-1}}

# Repetir sem dobrar

- Deduplique por um `request_id` escolhido pelo cliente, guardado por mais tempo que qualquer janela de retry.
- Em 429 e 503 o servidor diz quando voltar.
- A loja da chave está em Fintech; aqui, o contrato da API em volta dela.

## idea.md

```md
# Repetir sem dobrar
- A chave de idempotência e a sua loja foram a fundo em Fintech, em A chave que lembra. Aqui só o contrato da API em volta dela.
- Toda chamada de criação e todo item de lote leva um `request_id`, escolhido pelo cliente, um por intenção.
- O servidor lembra o chamador, o `request_id` e uma impressão digital do corpo. Mesmo id e mesmo corpo: a resposta guardada. Mesmo id e outro corpo: 422.
- Guarde essa memória por mais tempo que a maior janela de retry de um cliente. Senão um retry tardio é um pedido novo.
- O cliente que escolhe o nome do recurso (`PUT /orders/{id}`) ganha deduplicação de graça: a segunda criação acha o nome ocupado.
- Em 429 e 503 o servidor manda `Retry-After`: um número de segundos ou uma data. É a palavra do servidor sobre quando voltar.
- O cliente espera pelo menos isso, mais um pequeno atraso aleatório. O backoff próprio só vale quando falta o header.
- O servidor calcula o valor pela situação real, como quando o balde reenche, e o espalha, para os clientes não voltarem juntos.
```

```panel
kind = "table"
title = "O que o cliente faz"
header = ["Resposta", "Repetir?", "Quanto esperar"]
rows = [
  ["Timeout, sem resposta", "sim, mesmo `request_id`", "backoff próprio com jitter"],
  ["429 ou 503 com `Retry-After`", "sim", "pelo menos o header"],
  ["422, mesmo id e outro corpo", "não: bug do cliente", "nunca"],
]
```

## incident-storm.txt

{{quiz:c3-incident-1}}

# Escrever sem arrependimento

- A escrita leva o ETag que leu, e a conferência da versão faz parte do update.
- Revisões guardam o histórico; o rollback acrescenta.
- Soft delete é um desfazer, não um apagamento.

## idea.md

```md
# Escrever sem arrependimento
- A **concorrência otimista** foi além do 412 de HTTP e REST: o ETag vem da revisão, então muda a cada escrita.
- A escrita leva `If-Match` com o ETag que leu. Conferir e escrever são um passo só: `UPDATE ... WHERE id = 42 AND version = 7`. Zero linhas alteradas é 412.
- Só um ETag forte funciona ali: o `If-Match` compara de forma forte, e uma tag fraca (`W/"v7"`) nunca casa.
- Depois de um 412 o cliente lê de novo, reaplica a sua mudança na versão nova e envia com o ETag novo.
- **Revisões do recurso**: cada mudança gera uma revisão imutável com id próprio; `GET /documents/42/revisions` as lista.
- Um **rollback** cria uma revisão nova com o conteúdo antigo. O histórico nunca é reescrito.
- **Soft delete**: a linha fica, marcada com `deleted_at`, e as leituras a escondem. Um job de purga a remove de verdade em `purge_at`; até lá, um undelete a traz de volta.
- Um email apagado não pode bloquear um novo cadastro, então o índice único cobre só as linhas não apagadas.
- Soft delete não é apagamento: dado pessoal pede purga ou anonimização.
```

```panel
kind = "flow"
title = "Dois editores, um documento"
steps = [
  "Os dois leem: ETag v7",
  "A escreve com If-Match v7: 200, ETag v8",
  "B escreve com If-Match v7: 412",
  "B lê v8, reaplica, escreve com v8",
]
```

## trap-update.txt

{{quiz:c4-trap-1}}

## incident-signup.txt

{{quiz:c4-incident-1}}

# Mais fundo: mudar um contrato

- Uma quebra é estrutural (a forma) ou semântica (o significado), e só a primeira é pega por um diff.
- Expanda primeiro, migre, depois contraia; versões coexistem atrás de um núcleo.
- Protobuf e Avro têm regras próprias, e mensagens grandes e compartilhadas acoplam consumidores.

## idea.md

```md
# Mudar um contrato
- Isto vai além de desenho de API e OpenAPI, capítulo 3: quem quebra, e como você descobre.
- Uma quebra **estrutural** muda a forma: um campo removido ou com outro tipo, um campo obrigatório novo numa requisição. Uma ferramenta de diff vê.
- Uma quebra **semântica** mantém a forma e move o significado: `PAID` agora marcado na autorização, um valor em centavos em vez de unidades. Nenhum diff vê: dê ao significado novo um nome novo.
- **Expansão**: aceitar mais (um campo opcional novo na requisição, uma faixa maior) é seguro. Devolver mais (um campo novo, um valor novo de enum) só é seguro para leitores tolerantes.
- **Versões coexistentes**: a velha e a nova rodam lado a lado atrás de um núcleo, com um adaptador por versão.
- Expandir, migrar, depois contrair: some o novo, mova os clientes, remova o velho quando o uso chegar a zero.
- **Protobuf** lê campos por número, nunca por nome: nunca reuse um número, e marque o removido como `reserved`.
- **Avro** resolve o schema de quem escreveu contra o de quem lê. Um campo novo precisa de um default para os leitores novos lerem dados antigos (backward). Um campo removido precisa de um default no schema antigo para os leitores antigos lerem dados novos (forward).
- Um schema registry pode recusar uma publicação que quebre o modo escolhido.
- **Stamp coupling**: mandar uma estrutura grande e compartilhada a um consumidor que precisa de dois campos, de modo que toda mudança da estrutura o alcança. Mande o que o consumidor precisa.
```

```panel
kind = "table"
title = "Qual mudança quebra quem"
header = ["Mudança", "Leitor antigo", "Cliente antigo"]
rows = [
  ["Campo opcional novo na resposta", "ok se for tolerante", "ok"],
  ["Campo obrigatório novo na requisição", "ok", "quebra"],
  ["Campo removido da resposta", "quebra se o usava", "ok"],
  ["Mesmo campo, significado novo", "quebra, em silêncio", "quebra, em silêncio"],
]
```

## trap-field.txt

{{quiz:c5-trap-1}}

## incident-paid.txt

{{quiz:c5-incident-1}}
