+++
title = "Padrões de design de API"
npc = "Estafeta Odalys Rumo"
hello = [
  "Todo pacote que carrego tem um endereço que precisa continuar valendo no ano que vem.",
  "Ensine sua API a nomear bem as coisas, mudá-las com jeito e levar o tempo que precisar sem travar a estrada.",
]
after = "Nomes que ficam, mudanças que dizem o que tocam e trabalho lento que responde na hora."

[techniques.stable-id]
name = "Nomear uma vez, nunca reusar"
desc = "Dê a cada recurso um identificador feito pelo servidor, opaco, que nunca muda e nunca volta depois de um delete; e-mail e posição não entram em nomes."

[techniques.patch-with-mask]
name = "Atualizar com máscara de campos"
desc = "Um PATCH leva os valores novos e uma máscara que lista os caminhos a aplicar, e assim zero, null e ausente significam uma coisa cada."

[techniques.operation-resource]
name = "Recurso de operação para trabalho lento"
desc = "Uma chamada demorada responde 202 com uma operação que o cliente lê, cancela ou espera, em vez de segurar a conexão."
+++

# Recursos, nomes e identificadores

- Recurso é uma coisa que a API nomeia, e o nome é o endereço dela: substantivos no plural, filhos sob os pais.
- O identificador é escolhido uma vez pelo servidor, nunca muda e nunca é dado a outra coisa.
- Zero, null e ausente são três afirmações diferentes, e o contrato precisa dizer o que cada uma quer dizer.

## idea.md

```md
# Recursos, nomes e identificadores
Um **recurso** é uma coisa que a API nomeia: uma oficina, um chamado, um cliente. O **nome** dele é o caminho.
- Coleções são substantivos no plural: `/shops`, `/shops/7/tickets`. Nada de verbo no caminho.
- Um **filho** mora sob o pai: `/shops/7/tickets/31`. Aninhe só quando o filho não faz sentido sozinho e o id dele se repete de pai para pai.
- Dois níveis costumam bastar. Um caminho mais fundo prende todo cliente a uma árvore que vai mudar; dê ao recurso a própria coleção e aponte para o pai.
- Um **identificador** é feito uma vez, pelo servidor, e nunca muda. É **opaco**: ninguém lê significado nele.
- Ele nunca é reusado depois de um delete, ou um link, favorito ou linha de log antigo aponta para um estranho.
- Não serve de id: e-mail ou nome (mudam), posição na linha (desloca), contador simples (qualquer um adivinha o próximo).
- Três afirmações: `0` é um valor, `null` diz "sabido como vazio", e a chave ausente diz "nada foi dito".
```

```notes
2 = "O caminho é a identidade: o cliente guarda esta string, e não um número mais uma regra para montar o caminho."
8 = "Um contador que reinicia, ou o máximo mais um depois de um delete, devolve o número antigo."
```

## ticket.json

```json
{
  "name": "shops/7/tickets/31",
  "customer": "customers/5",
  "title": "Screen replacement",
  "discount": 0,
  "note": null
}
```

```notes
2 = "O nome inteiro numa só string, pai incluído."
5 = "Zero é valor, não lacuna: o chamado realmente não tem desconto."
6 = "Presente e null: a nota existe como campo e está vazia."
```

## trap-customer.json

{{quiz:c1-trap-1}}

# Métodos padrão e personalizados

- Cinco métodos padrão cobrem a maior parte de uma API: get, list, create, update e delete.
- Um método personalizado é um verbo depois de dois-pontos, para uma ação que nenhum método padrão diz.
- Antes de um método personalizado, pergunte se a ação deixa algo que vale ler depois: então é um recurso.

## idea.md

```md
# Métodos padrão e personalizados
Cinco **métodos padrão** cobrem a maior parte de uma API:
- list `GET /shops/7/tickets`, create `POST` na mesma coleção.
- get `GET`, update `PATCH` e delete `DELETE` sobre um nome.
- Todo cliente, proxy e cache sabe o que significam: `GET` é seguro de cachear e repetir, `DELETE` repetido deixa o mesmo estado.
Um **método personalizado** é uma ação que nenhum método padrão diz: `POST /shops/7/tickets/31:close`. O verbo vem depois de dois-pontos, no nome sobre o qual age.
- Primeiro tente os métodos padrão no recurso certo.
- Se a ação deixa algo que você vai ler, listar ou auditar depois (um reembolso, uma transferência), faça disso um recurso e crie com `POST`.
- Só o resto é método personalizado, sempre `POST`. Leitura continua `GET`.
```

```notes
4 = "Update é PATCH aqui; um capítulo adiante diz por que não PUT."
9 = "Métodos personalizados não são idempotentes por padrão: o contrato diz quais são."
```

## methods.txt

```text
GET    /shops/7/tickets
POST   /shops/7/tickets
GET    /shops/7/tickets/31
PATCH  /shops/7/tickets/31
DELETE /shops/7/tickets/31
POST   /shops/7/tickets/31:close
POST   /shops/7/tickets/31/refunds
```

```notes
1 = "List."
2 = "Create."
6 = "Método personalizado: um verbo sobre um chamado, depois dos dois-pontos."
7 = "Não é método personalizado: cria um recurso de reembolso que pode ser listado depois."
```

## incident-review.txt

{{quiz:c2-incident-1}}

# Singletons, vínculos e tipos

- Um singleton é um por pai e tem a vida do pai.
- Um vínculo com dados próprios é um recurso de associação; uma referência é um nome, não uma cópia.
- Um recurso polimórfico tem vários tipos.

## idea.md

```md
# Singletons, vínculos e tipos
- Um **sub-recurso singleton** é um por pai, sem id: `/shops/7/settings`. Vive e morre com o pai: get e update, sem create, list nem delete.
- Um **recurso de associação** é um vínculo com dados próprios: quem trabalha num chamado, desde quando, em que papel. Ganha nome próprio, `/shops/7/assignments/12`. Um vínculo sem dados pode continuar um campo.
- Uma **referência cruzada** aponta para outro recurso pelo nome completo, `"customer": "customers/5"`: não uma cópia, que envelhece, nem um número solto.
- Uma referência pode sobreviver ao alvo: o contrato diz o que o cliente vê (um nome que responde `404`).
- Um **recurso polimórfico** é uma coleção com vários **tipos**; um campo `kind` diz qual, e quais outros campos existem. Tipos muito diferentes: coleções separadas.
- O cliente precisa tolerar um tipo que ainda não conhece.
```

```notes
7 = "O tipo desconhecido é de novo o enum tolerante, agora no campo que distingue os tipos."
```

## relations.json

```json
{
  "name": "shops/7/assignments/12",
  "ticket": "shops/7/tickets/31",
  "technician": "technicians/4",
  "assigned_at": "2026-12-01T09:30:00Z",
  "device": {
    "kind": "laptop",
    "screen_inches": 14
  }
}
```

```notes
1 = "Um recurso de associação: o próprio vínculo tem nome."
3 = "Referências cruzadas: nomes completos, que o cliente segue."
7 = "O tipo decide que screen_inches existe; um celular teria outros campos."
```

## trap-course.json

{{quiz:c3-trap-1}}

# Atualizações parciais

- Uma troca completa apaga o que o cliente não conhecia; um patch envia só a mudança.
- Um merge patch diz isso pelas chaves presentes; uma máscara de campos lista os caminhos a aplicar.

## idea.md

```md
# Atualizações parciais
- `PUT` envia o recurso inteiro. Um cliente feito no ano passado envia o formato antigo, e o campo criado este ano é apagado.
- `PATCH` envia só uma mudança. Duas formas de dizer quais campos:
- **Merge patch**: o corpo traz só as chaves a mudar. Valor define, `null` limpa, chave ausente fica como está. Uma lista é trocada inteira.
- **Máscara de campos**: o corpo traz valores e uma **máscara** lista os caminhos a aplicar: `update_mask=title,address.city`. Campos do corpo fora da máscara são ignorados. Um caminho da máscara sem valor no corpo é limpo.
- Numa máscara, um `0` é só um valor: nenhum código adivinha pela veracidade.
- Um caminho que não existe, ou que cita um campo somente leitura como `name`, responde `400`. Um único `*` quer dizer o recurso inteiro.
- Dois clientes ainda podem se sobrescrever: o `If-Match` vai mais fundo no próximo mestre.
```

```notes
2 = "Clientes antigos são comuns: aplicativos móveis ficam em uso por anos."
5 = "Sem adivinhar pela veracidade: estar na máscara é a afirmação."
```

## patch.txt

```text
PATCH /shops/7/tickets/31?update_mask=title,discount
Content-Type: application/json

{ "title": "Screen and battery", "discount": 0, "note": "ignored" }

200 OK
{ "name": "shops/7/tickets/31", "title": "Screen and battery",
  "discount": 0, "note": "call before 5pm" }
```

```notes
1 = "A máscara cita os dois campos a mudar."
4 = "A nota está no corpo, mas não na máscara: é ignorada."
8 = "A nota guardada fica como estava."
```

## incident-zero.txt

{{quiz:c4-incident-1}}

# Operações de longa duração

- Uma chamada lenta responde na hora com um recurso de operação e trabalha depois.
- O cliente faz polling ou recebe um callback; cancelar é um pedido; uma nova execução deve dar o mesmo resultado.

## idea.md

```md
# Operações de longa duração
Uma chamada que dura minutos não pode segurar a conexão.
- A chamada responde `202` com um **recurso de operação**, `operations/op-81`: `done`, `metadata` com o progresso, depois uma `response` ou um `error`.
- Ela sobrevive à conexão. Guarde-a um tempo depois do fim, e então apague.
- **Polling**: o cliente a lê até `done`, esperando o que o `Retry-After` diz mais um tempo aleatório (backoff com jitter).
- **Callback**: o servidor faz um `POST` do resultado numa URL que o cliente registrou. O receptor precisa ser alcançável, conferir o remetente e esperar duplicatas. O polling fica como reserva.
- **Cancelar**: `POST operations/op-81:cancel` é um pedido: o trabalho pode ter terminado, e nada feito é desfeito.
- **Job reexecutável**: uma queda ou retry pode rodar o trabalho duas vezes. Nomeie a saída pela operação e confira antes o que já está feito.
- Um recurso `job` guarda a definição; cada execução é uma operação.
```

```notes
3 = "202 quer dizer aceito, não terminado."
6 = "Uma entrega duplicada não pode fazer o trabalho duas vezes: vale a lição de idempotência."
```

## operation.txt

```text
POST /shops/7:exportHistory

202 Accepted
{ "name": "operations/op-81", "done": false }

GET /operations/op-81
200 OK
Retry-After: 30
{ "name": "operations/op-81", "done": false,
  "metadata": { "percent": 40 } }

GET /operations/op-81
200 OK
{ "name": "operations/op-81", "done": true,
  "response": { "file": "exports/history-81.csv" } }
```

```notes
1 = "Um método personalizado na oficina: a ação não guarda nada que valha listar além da operação."
3 = "202: o trabalho ainda não rodou."
8 = "A dica do servidor para a próxima leitura."
15 = "A saída leva o nome da operação, então uma nova execução escreve no mesmo lugar."
```

## incident-export.txt

{{quiz:c5-incident-1}}

## further-reading.md

```md
Para ir além: API Design Patterns, JJ Geewax, partes 3-4
```
