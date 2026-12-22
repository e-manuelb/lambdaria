+++
title = "Promises e async/await"
npc = "Mestre Fênix Remador"
hello = [
  "Bem-vindo ao cais da balsa. Todo barco que eu mando volta com uma promise: um pacote, ou o motivo de não haver um.",
  "Hoje você aprende quando mandar os barcos um a um, quando mandar todos e quantos o cais aguenta.",
]
after = "Boa travessia. Comece junto o que não depende, aceite a primeira resposta boa quando qualquer uma serve e nunca lance mais barcos do que o cais comporta."

[techniques.start-independent-work-together]
name = "Comece junto o que é independente"
desc = "Se duas chamadas não precisam uma da outra, inicie as duas antes de aguardar, por exemplo com `Promise.all`. Aguardar uma depois da outra soma os tempos."

[techniques.take-the-first-success-with-any]
name = "Pegue o primeiro sucesso com `Promise.any`"
desc = "Quando várias fontes podem responder e uma resposta boa basta, `Promise.any` ignora falhas até todas falharem. `Promise.race` aceitaria também a primeira falha."

[techniques.cap-concurrency-with-a-pool]
name = "Limite a concorrência com um pool"
desc = "Para muitas tarefas, rode um número fixo de trabalhadores que pegam o próximo item quando ficam livres. Começar tudo de uma vez pode inundar um banco ou um serviço."
+++

# Estados e cadeias

- Uma promise está pendente, cumprida ou rejeitada.
- Cada `then` devolve uma nova promise.
- Uma função `async` sempre devolve uma promise.

## ideia.md

```md
# Estados e cadeias
- Uma promise começa pendente e se resolve uma vez: cumprida com um valor ou rejeitada com um motivo. Depois não muda mais.
- `p.then(f)` devolve uma nova promise, cumprida com o que `f` devolver. Se `f` devolver uma promise, a cadeia espera por ela.
- Um valor devolvido por uma função `async` chega embrulhado numa promise, mesmo um número simples.
- Chamar uma função `async` a executa na hora até o primeiro `await`; o resto é agendado para depois.
- Veja a MDN, "Using promises".
```

```notes
3 = "A cadeia é uma fila de promises novas."
5 = "O trabalho começa na chamada, não no await."
```

## cadeia.ts

```typescript
const passo = Promise.resolve(2);
passo
  .then((n) => n * 10)
  .then((n) => Promise.resolve(n + 1))
  .then((n) => console.log("resultado", n));
console.log("ainda", passo);
```

```output
ainda Promise { 2 }
resultado 21
```

```notes
3 = "Devolve uma nova promise de 20."
4 = "Uma promise devolvida é aguardada."
6 = "A primeira promise ainda guarda 2."
```

## embrulhado.ts

```typescript
async function nivel(): Promise<number> {
  console.log("dentro");
  return 7;
}
const resultado = nivel();
console.log("depois da chamada", resultado instanceof Promise);
console.log(await resultado);
```

```output
dentro
depois da chamada true
7
```

```notes
2 = "Roda durante a chamada."
5 = "A chamada dá uma promise, não 7."
```

# Um a um ou juntos

- `await` em fila roda as tarefas em sequência.
- Inicie antes e aguarde depois para rodar juntas.
- `Promise.all` mantém a ordem da entrada.

## ideia.md

```md
# Um a um ou juntos
- `const a = await x(); const b = await y();` só inicia `y` depois que `x` termina. Os tempos se somam.
- Se `y` não precisa de `a`, inicie as duas antes: `const [a, b] = await Promise.all([x(), y()])`. O total fica perto do mais lento.
- `Promise.all` entrega os valores na ordem da lista, seja quem for que terminou primeiro.
- Ela rejeita na primeira falha, enquanto as outras seguem rodando.
- A sequência é certa quando um passo precisa do resultado anterior, ou quando a ordem dos efeitos importa.
- No utilitário `tools/worldmap/bake.mjs` do Lambdaria, um `sleep` com promise espaça o polling, uma tentativa após a outra, de propósito.
```

```notes
2 = "Esperar em fila soma os tempos."
3 = "As duas já rodam quando aguardadas."
4 = "Ordem da lista, não de término."
```

## em_sequencia.ts

```typescript
import { setTimeout as dormir } from "node:timers/promises";

async function tarefa(nome: string, ms: number): Promise<string> {
  console.log("inicio", nome);
  await dormir(ms);
  console.log("fim", nome);
  return nome;
}
await tarefa("mapa", 100);
await tarefa("bolsa", 5);
```

```output
inicio mapa
fim mapa
inicio bolsa
fim bolsa
```

```notes
9 = "A bolsa espera o mapa inteiro."
```

## juntas.ts

```typescript
import { setTimeout as dormir } from "node:timers/promises";

async function tarefa(nome: string, ms: number): Promise<string> {
  console.log("inicio", nome);
  await dormir(ms);
  console.log("fim", nome);
  return nome;
}
const duas = await Promise.all([tarefa("mapa", 100), tarefa("bolsa", 5)]);
console.log(duas);
```

```output
inicio mapa
inicio bolsa
fim bolsa
fim mapa
[ 'mapa', 'bolsa' ]
```

```notes
9 = "As duas chamadas começam antes da espera."
10 = "A ordem segue a lista."
```

## armadilha_laco.ts

{{quiz:c2-trap-1}}

## incidente_pagina.log

{{quiz:c2-incident-1}}

# Race, any e resolvers

- `race` segue o primeiro a se resolver.
- `any` segue o primeiro a ser cumprido.
- `withResolvers` entrega os dois interruptores.

## ideia.md

```md
# Race, any e resolvers
- `Promise.race(list)` se resolve como a primeira promise que se resolver, com sucesso ou falha.
- `Promise.any(list)` é cumprida com o primeiro sucesso. Ignora falhas e só rejeita, com um `AggregateError`, se todas falharem.
- Nas duas, as perdedoras seguem rodando; nada as interrompe.
- `Promise.withResolvers()` devolve `{ promise, resolve, reject }`, para quando um evento em outro lugar precisa encerrar a promise.
- Use `any` para espelhos ou réplicas, e `race` para impor um limite contra um timer que rejeita.
- Veja a MDN, "Promise".
```

```notes
2 = "Primeiro a se resolver, bom ou mau."
3 = "Só falha se todas falharem."
4 = "O vencedor não cancela o resto."
```

## primeiro.ts

```typescript
import { setTimeout as dormir } from "node:timers/promises";

async function espelho(ms: number, ok: boolean): Promise<string> {
  await dormir(ms);
  if (!ok) throw new Error(`espelho ${ms} caiu`);
  return `espelho ${ms}`;
}
const lista = () => [espelho(5, false), espelho(100, true)];
console.log(await Promise.race(lista()).catch((e: Error) => e.message));
console.log(await Promise.any(lista()));
```

```output
espelho 5 caiu
espelho 100
```

```notes
9 = "A falha rápida vence a corrida."
10 = "`any` espera um sucesso."
```

## resolvedores.ts

```typescript
const { promise, resolve } = Promise.withResolvers<string>();
promise.then((v) => console.log("chegou", v));
setTimeout(() => resolve("pacote"), 10);
console.log("esperando");
```

```output
esperando
chegou pacote
```

```notes
1 = "Os interruptores ficam fora do executor."
3 = "Outro código encerra a promise."
```

## incidente_espelho.log

{{quiz:c3-incident-1}}

# Um limite para muitas tarefas

- Começar 10.000 chamadas de uma vez inunda o alvo.
- Um pool roda um número fixo por vez.
- Cada trabalhador pega o próximo item quando fica livre.

## ideia.md

```md
# Um limite para muitas tarefas
- `Promise.all(ids.map(carregar))` chama `carregar` para todo id na hora. Com milhares de ids, o banco ou o serviço recebe todos.
- Um pool mantém só `limite` chamadas em andamento. Escreva `limite` pequenos laços que dividem um índice.
- Cada laço pega a próxima posição, aguarda o trabalho e repete até a lista acabar.
- Guarde cada resultado na sua posição, para a saída manter a ordem da entrada.
- Escolha o limite pelo que o alvo aguenta, como o tamanho do pool de conexões.
- Bibliotecas também fazem isso; a ideia é a mesma.
```

```notes
2 = "Tudo é chamado de uma vez."
3 = "Um número fixo de laços."
5 = "Resultados em ordem."
```

## pool.ts

```typescript
import { setTimeout as dormir } from "node:timers/promises";

let ativas = 0;
let pico = 0;
async function carregar(id: number): Promise<number> {
  pico = Math.max(pico, ++ativas);
  await dormir(5);
  ativas--;
  return id * 2;
}
async function emPool(ids: number[], limite: number): Promise<number[]> {
  const saida: number[] = [];
  let proximo = 0;
  async function trabalhador(): Promise<void> {
    while (proximo < ids.length) {
      const i = proximo++;
      saida[i] = await carregar(ids[i]!);
    }
  }
  await Promise.all(Array.from({ length: limite }, trabalhador));
  return saida;
}
console.log(await emPool([1, 2, 3, 4, 5, 6, 7], 3), "pico", pico);
```

```output
[
   2,  4,  6, 8,
  10, 12, 14
] pico 3
```

```notes
16 = "Uma thread: dois laços não pegam o mesmo índice."
20 = "Três trabalhadores, nunca mais."
```

## incidente_inundacao.log

{{quiz:c4-incident-1}}

# Extra: callbacks em promises

- `promisify` embrulha uma função com callback.
- Vários módulos `node:` já trazem APIs com promise.
- Prefira a pronta quando existir.

## ideia.md

```md
# Extra: callbacks em promises
- APIs antigas do Node recebem um callback `(err, valor)` como último argumento.
- `promisify(fn)` de `node:util` devolve uma função que retorna uma promise: ela rejeita com `err` ou cumpre com `valor`.
- Só serve para esse formato de callback. Para outros, monte a promise com `new Promise`.
- `node:fs/promises`, `node:timers/promises` e `node:stream/promises` já vêm prontos.
- Veja a documentação do Node.js, "Util".
```

```notes
2 = "O erro vem primeiro."
3 = "`err` rejeita, `value` cumpre."
```

## convertida.ts

```typescript
import { promisify } from "node:util";

function buscar(id: number, fim: (err: Error | null, nome?: string) => void): void {
  if (id === 1) fim(null, "Ana");
  else fim(new Error(`sem heroi ${id}`));
}
const buscarAsync = promisify(buscar);
console.log(await buscarAsync(1));
console.log(await buscarAsync(2).catch((e: Error) => e.message));
```

```output
Ana
sem heroi 2
```

```notes
7 = "O mesmo trabalho, agora aguardável."
```
