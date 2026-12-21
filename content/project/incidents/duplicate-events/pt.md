# Plantão: clientes receberam dois e-mails

Você publicou na sexta à tarde. Durante o deploy, a cópia antiga e a nova do serviço rodaram lado a lado por um tempo, no mesmo banco, como vai acontecer sempre daqui em diante. O time que envia os e-mails diz que muitos clientes receberam **cada notificação duas vezes**.

O receptor poderia descartar um id de evento repetido, mas o deles ainda não faz isso, e um deploy não deveria inundá-lo.

## O que vemos

- Com uma cópia rodando, cada evento chega uma vez.
- Com duas cópias, o mesmo `id` de evento chega das duas.

## O que o check faz

O check `lambdaria / incident-duplicate-events` sobe duas cópias do seu serviço num mesmo banco, as duas enviando para um receptor que demora 100 ms para responder, e então cria e altera tickets pelas duas. Passa quando:

- todo evento chega, e **nenhum chega duas vezes**;
- os eventos de um mesmo ticket chegam na ordem de `version`.

Nada falha neste check: o receptor aceita todas as chamadas. As repetições precisam ser evitadas do seu lado.

## Quando terminar

Faça o push da correção e feche esta issue (uma mensagem de commit com `Fixes #N`, usando o número desta issue, faz as duas coisas). O check continua ligado depois, para o problema não voltar sem ninguém notar.
