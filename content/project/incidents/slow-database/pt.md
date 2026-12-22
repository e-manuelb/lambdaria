# Plantão: o banco ficou lento

São 09:12, o time de vendas acabou de começar o dia e o chat do suporte está enchendo: "os tickets demoram uma eternidade para abrir". Seu serviço está no ar e o banco também. Ele só está **lento**: a rede no meio do caminho agora soma uns 400 ms a cada resposta do Postgres.

Hoje não dá para consertar a rede. Dá para mudar o quanto o seu serviço depende dela.

## O que vemos

- `GET /tickets/{id}`, a rota mais usada, passou de poucos milissegundos para mais de um segundo.
- Nenhum erro, nenhum timeout. As pessoas só esperam, clicam de novo e esperam mais.

## O que o check faz

O check `lambdaria / incident-slow-database` sobe o seu serviço com o Toxiproxy entre ele e o Postgres, com `DB_TIMEOUT_MS=5000`. Cria um ticket, lê esse ticket algumas vezes, depois soma 400 ms de latência e lê de novo. Passa quando:

- uma leitura típica de um ticket leva **menos de 1 segundo** com o atraso ligado;
- depois de um `PATCH`, a leitura seguinte mostra o valor novo. Resposta rápida e desatualizada não vale.

## Quando terminar

Faça o push da correção e feche esta issue (uma mensagem de commit com `Fixes #N`, usando o número desta issue, faz as duas coisas). O check continua ligado depois, para o problema não voltar sem ninguém notar.
