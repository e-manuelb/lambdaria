# Plantão: parou tudo, até a leitura

Um job em lote de outro time travou as linhas de `tickets` e esqueceu de terminar. Alterar um ticket precisava esperar, o que é justo. Só que um minuto depois **ler** um ticket também falhava, e leitura não precisa de trava nenhuma. O serviço inteiro parecia morto enquanto o banco estava parado, sem fazer nada.

## O que vemos

- As escritas se acumulam atrás da trava.
- As leituras respondem `503` ou levam vários segundos, mesmo sem nada que as impeça no banco.

## O que o check faz

O check `lambdaria / incident-pool-exhaustion` sobe o seu serviço com `DB_TIMEOUT_MS=3000`, trava as linhas dos tickets com `SELECT ... FOR UPDATE` numa conexão própria e manda 32 requisições `PATCH` de uma vez. Quatro segundos depois, com a trava ainda de pé, ele lê um ticket. Passa quando:

- cada leitura responde `200` em **menos de 1 segundo**;
- nenhuma escrita diz que deu certo com a linha travada: cada uma responde um erro em vez de ficar pendurada;
- depois que a trava sai, um `PATCH` volta a funcionar, rápido.

## Quando terminar

Faça o push da correção e feche esta issue (uma mensagem de commit com `Fixes #N`, usando o número desta issue, faz as duas coisas). O check continua ligado depois, para o problema não voltar sem ninguém notar.
