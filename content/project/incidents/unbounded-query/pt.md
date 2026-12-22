# Plantão: um milhão de tickets

A importação do help desk antigo rodou durante a noite. Funcionou: a tabela `tickets` agora tem um milhão de linhas, quase todas de um único cliente grande. Hoje de manhã um cliente pequeno, com três tickets, reclama que listar os próprios tickets leva segundos, e o gráfico de CPU do banco é uma linha reta em 100%.

## O que vemos

- Listas que devolvem meia dúzia de tickets estão lentas.
- Memória e CPU crescem com o tamanho da tabela, não com o tamanho da resposta.

## O que o check faz

O check `lambdaria / incident-unbounded-query` sobe o seu serviço num banco novo, cria um ticket pela API e copia essa linha um milhão de vezes direto na tabela `tickets`. As cópias deixam de fora as colunas que o banco preenche sozinho (colunas identity e colunas com default), então os ids precisam vir do banco. Depois um segundo usuário, com três tickets, e o cliente grande, filtrando por `status=closed` (um ticket), pedem suas listas cinquenta vezes cada. Antes disso, o cliente grande pede uma vez `GET /tickets?limit=20` (o `limit` vem da etapa 2), e essa primeira página precisa vir cheia, com 20 tickets. Passa quando:

- toda lista traz os itens certos;
- todas essas requisições juntas levam **menos de 1,5 segundo**.

A regra por trás: o trabalho para responder acompanha o tamanho da página, não o tamanho da tabela.

## Quando terminar

Faça o push da correção e feche esta issue (uma mensagem de commit com `Fixes #N`, usando o número desta issue, faz as duas coisas). Se o seu serviço já passa, feche: mérito seu. O check continua ligado depois, como guarda.
