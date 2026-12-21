# Plantão: a tempestade de retentativas

O time que recebe os seus eventos ligou. O sistema deles teve uma noite ruim e, enquanto tentava se levantar, o seu serviço não parou de bater na porta. Quando ele respondia `503` com o cabeçalho `Retry-After`, pedindo alguns segundos de paz, a chamada seguinte chegava quase na hora.

"Não é por sua causa que estamos fora", disseram. "Mas você não está ajudando."

## O que vemos

- As chamadas ao receptor de eventos chegam antes do que ele pede.
- Durante uma queda, cada chamada é uma falha que custa caro para os dois lados.

## O que o check faz

O check `lambdaria / incident-retry-storm` aponta `EVENT_SINK_URL` para um receptor de mentira que falha de propósito. Passa quando:

- depois de um `503` com `Retry-After: 3`, a próxima chamada vem **pelo menos 3 segundos depois**;
- com o receptor fora por 4 segundos e cinco eventos esperando, ele recebe **no máximo 8 chamadas**;
- quando ele volta, todos os eventos chegam, do mais antigo ao mais novo.

Perder eventos para ficar quieto não é correção.

## Quando terminar

Faça o push da correção e feche esta issue (uma mensagem de commit com `Fixes #N`, usando o número desta issue, faz as duas coisas). O check continua ligado depois, para o problema não voltar sem ninguém notar.
