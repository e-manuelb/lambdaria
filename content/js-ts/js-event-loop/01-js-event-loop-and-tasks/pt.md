+++
title = "O event loop e suas filas"
npc = "Mestra Isolda Ponteiro"
hello = [
  "Bem-vindo à torre do relógio. Este relógio tem um só ponteiro, e ele bate um sino de cada vez.",
  "Aprenda quem espera em qual fila, e a ordem dos sinos nunca mais vai te surpreender.",
]
after = "Na hora certa. Conheça a ordem das filas, tire o trabalho lento do loop e dê vez aos outros quando tiver muito a fazer."

[techniques.predict-order-sync-micro-task]
name = "Preveja a ordem: síncrono, microtarefas, tarefas"
desc = "Todo o código síncrono termina primeiro. Depois roda a fila inteira de microtarefas, e só então a próxima tarefa, como um timer. Depois de cada tarefa, as microtarefas rodam de novo."

[techniques.use-async-apis-in-servers]
name = "Use APIs assíncronas no servidor"
desc = "Uma chamada síncrona como `readFileSync` prende a única thread, e toda requisição espera. Num handler, use a versão com promise e dê `await` nela."

[techniques.yield-with-setimmediate]
name = "Ceda a vez com `setImmediate`"
desc = "Um trabalho longo dividido com promises ainda deixa timers e I/O famintos, porque as microtarefas rodam antes deles. Passe o próximo pedaço ao `setImmediate`, para o loop atender os outros no intervalo."
+++

# Uma thread, uma pilha

- Seu JavaScript roda em uma thread.
- Uma função roda até o fim antes de outra começar.
- Callbacks esperam a pilha esvaziar.

## ideia.md

```md
# Uma thread, uma pilha
- O Node roda seu JavaScript em uma thread, com uma pilha de chamadas. Duas funções suas nunca rodam no mesmo instante.
- Isso é run-to-completion: começada uma função, nenhum callback entra no meio. Ela termina, quem a chamou termina, e a pilha esvazia.
- Só então o event loop escolhe o próximo callback pronto.
- `setTimeout(fn, 0)` não roda `fn` agora. Pede que `fn` rode depois que o código atual acabar.
- Então dados compartilhados não mudam no meio de um trecho síncrono, mas podem mudar através de um `await`.
- Veja a MDN, "JavaScript execution model".
```

```notes
2 = "Uma pilha é uma coisa de cada vez."
3 = "Nada interrompe uma função em execução."
5 = "Zero milissegundos ainda é depois."
6 = "No `await` os outros podem ter a vez."
```

## pilha.ts

```typescript
setTimeout(() => console.log("timer"), 0);
function saudar(nome: string): void {
  console.log("ola", nome);
}
saudar("ana");
saudar("bo");
console.log("fim do script");
```

```output
ola ana
ola bo
fim do script
timer
```

```notes
1 = "Só registra o callback."
5 = "Chamadas comuns rodam na hora."
7 = "A última linha do script ainda vence o timer."
```

## ate_o_fim.ts

```typescript
let total = 0;
setTimeout(() => console.log("timer ve", total), 0);
for (let i = 1; i <= 100000; i++) {
  total += i;
}
console.log("laco terminou");
```

```output
laco terminou
timer ve 5000050000
```

```notes
2 = "Pronto na hora, mas precisa esperar."
3 = "O laço não pode ser interrompido."
```

# Tarefas e microtarefas

- Uma tarefa é um callback de timer, I/O ou immediate.
- Uma microtarefa é um job de promise ou `queueMicrotask`.
- Todas as microtarefas rodam antes da próxima tarefa.

## ideia.md

```md
# Tarefas e microtarefas
- Uma tarefa (ou macrotarefa) é um callback que o loop tira de uma fila: um timer, uma leitura concluída, uma requisição que chega.
- Uma microtarefa é menor e mais urgente: os handlers de `.then`, o código depois de um `await` e tudo que vai para `queueMicrotask(fn)`.
- Quando o código atual acaba, o Node esvazia a fila inteira de microtarefas, incluindo as criadas enquanto ela roda. Depois pega uma tarefa.
- Depois dessa tarefa, a fila de microtarefas é esvaziada de novo.
- Microtarefas rodam na ordem em que entraram na fila, seja quem for que as criou.
- Veja a MDN, "Using microtasks in JavaScript with queueMicrotask()".
```

```notes
3 = "Código depois do `await` é microtarefa."
4 = "Microtarefas novas entram na mesma rodada."
5 = "Uma tarefa, as microtarefas, a próxima tarefa."
```

## ordem.ts

```typescript
setTimeout(() => console.log("timeout"), 0);
queueMicrotask(() => console.log("micro 1"));
Promise.resolve().then(() => console.log("micro 2"));
queueMicrotask(() => console.log("micro 3"));
console.log("sincrono");
```

```output
sincrono
micro 1
micro 2
micro 3
timeout
```

```notes
1 = "Uma tarefa: fica por último."
2 = "Entrou primeiro, roda primeiro entre as microtarefas."
5 = "O código síncrono é sempre o primeiro."
```

## entre_timers.ts

```typescript
setTimeout(() => {
  console.log("timer A");
  queueMicrotask(() => console.log("micro de A"));
}, 1);
setTimeout(() => {
  console.log("timer B");
  queueMicrotask(() => console.log("micro de B"));
}, 1);
```

```output
timer A
micro de A
timer B
micro de B
```

```notes
3 = "Roda antes do timer B, embora B também já tenha vencido."
```

## incidente_recibo.log

{{quiz:c2-incident-1}}

# Os extras do Node

- `process.nextTick` roda antes das microtarefas de promise num callback de timer ou I/O.
- `setImmediate` roda depois dos callbacks de I/O.
- Timer contra immediate no módulo principal não tem ordem fixa.

## ideia.md

```md
# Os extras do Node
- O loop passa por fases: timers, callbacks pendentes, poll (I/O), check (`setImmediate`) e close.
- `process.nextTick(fn)` tem fila própria. Num callback de timer ou I/O, roda antes das microtarefas de promise. Use pouco.
- `setImmediate(fn)` roda na fase check, logo depois do poll. Por isso, dentro de um callback de I/O, sempre vem antes de um `setTimeout(fn, 0)`.
- No módulo principal, `setTimeout(fn, 0)` contra `setImmediate(fn)` pode dar qualquer ordem: depende de quanto o Node demorou para iniciar. Nunca conte com ela.
- Veja a documentação do Node.js, "The Node.js Event Loop" e "Process".
```

```notes
2 = "Cinco fases, visitadas sem parar."
3 = "Uma fila à frente das promises."
4 = "Ordem fixa dentro de I/O."
5 = "Sem ordem fixa no módulo principal."
```

## proximo_tick.ts

```typescript
setTimeout(() => {
  Promise.resolve().then(() => console.log("promise"));
  process.nextTick(() => console.log("tick"));
  console.log("no timer");
}, 1);
```

```output
no timer
tick
promise
```

```notes
3 = "Entrou em segundo, roda primeiro."
```

## depois_do_io.ts

```typescript
import { readFile } from "node:fs";

readFile(new URL(import.meta.url), () => {
  setTimeout(() => console.log("timeout"), 0);
  setImmediate(() => console.log("immediate"));
});
```

```output
immediate
timeout
```

```notes
3 = "O callback roda na fase poll."
5 = "A fase check vem em seguida, então este vence."
```

## incidente_tick.log

{{quiz:c3-incident-1}}

# Bloqueando o loop

- Enquanto seu código roda, nada mais roda.
- Um timer é uma espera mínima, não um horário garantido.
- Um handler lento atrasa todas as requisições.

## ideia.md

```md
# Bloqueando o loop
- O loop só escolhe o próximo callback com a pilha vazia. Um laço longo, um `JSON.parse` enorme ou um `readFileSync` a mantêm cheia.
- O atraso dado ao `setTimeout` é o momento mais cedo possível, nunca uma garantia. Uma thread ocupada o empurra.
- No servidor, todos pagam: uma requisição lenta atrasa as outras, até um health check.
- Prefira as APIs com promise, como `readFile` de `node:fs/promises`, que esperam fora da sua thread.
- Cálculo puro não some com `await`. Divida-o ou leve-o para um worker (quarto mestre).
- Compare com Rust: o Tokio tem `spawn_blocking` para trabalho que travaria as tarefas assíncronas, como em torno de `crates/server/src/ws.rs` do Lambdaria.
```

```notes
2 = "Pilha cheia, loop parado."
3 = "O atraso é só o mínimo."
4 = "Uma requisição pode congelar o serviço todo."
5 = "Esperar fora da thread deixa o loop livre."
```

## laco_bloqueia.ts

```typescript
setTimeout(() => console.log("timer de 10 ms"), 10);
const inicio = Date.now();
while (Date.now() - inicio < 200) {
  // ocupado
}
setTimeout(() => console.log("timer de 0 ms criado apos o laco"), 0);
console.log("laco ocupado terminou");
```

```output
laco ocupado terminou
timer de 10 ms
timer de 0 ms criado apos o laco
```

```notes
3 = "200 ms de trabalho, sem nenhum callback."
7 = "Sai antes do timer de 10 ms, já muito atrasado."
```

## armadilha_rota.ts

{{quiz:c4-trap-1}}

## incidente_corpo.log

{{quiz:c4-incident-1}}

# Extra: loop faminto

- Microtarefas que criam microtarefas não deixam tarefa rodar.
- `await` num valor pronto ainda é uma microtarefa.
- `setImmediate` devolve a vez ao loop.

## ideia.md

```md
# Extra: loop faminto
- A fila de microtarefas é esvaziada por inteiro antes de o loop seguir. Uma microtarefa que cria outra a mantém cheia.
- Um laço de `await` sobre valores já prontos faz o mesmo: cada passo é uma microtarefa, então timers e I/O esperam até o fim.
- Para os outros entrarem, continue o trabalho numa tarefa: `setImmediate(proximo)`, ou `await setImmediate()` de `node:timers/promises`.
- O trabalho demora um pouco mais, e o servidor segue vivo.
- Veja a documentação do Node.js, "Timers".
```

```notes
2 = "A fila nunca esvazia."
3 = "Promises sozinhas não cedem a vez."
4 = "Uma tarefa deixa as outras fases rodarem."
```

## faminto.ts

```typescript
let feitos = 0;
setImmediate(() => console.log("outro trabalho rodou no passo", feitos));
function passo(): void {
  feitos++;
  if (feitos < 100000) queueMicrotask(passo);
}
passo();
```

```output
outro trabalho rodou no passo 100000
```

```notes
2 = "Esperando a vez."
5 = "Mantém a fila de microtarefas cheia até o fim."
```

## em_pedacos.ts

```typescript
let feitos = 0;
setImmediate(() => console.log("outro trabalho rodou no passo", feitos));
function passo(): void {
  feitos++;
  if (feitos < 100000) setImmediate(passo);
}
passo();
```

```output
outro trabalho rodou no passo 1
```

```notes
5 = "Cada passo é uma tarefa, então os outros entram."
```
