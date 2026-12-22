+++
title = "Workers e streams"
npc = "Mestre Barnabé Comporta"
hello = [
  "Bem-vindo ao moinho. O grão pesado vai para a outra roda, e a água só corre na velocidade que o canal aguenta.",
  "Hoje você aprende a contratar uma segunda roda e a parar de despejar quando o canal está cheio.",
]
after = "Bem moído. Mande o trabalho pesado para um worker, mova os buffers grandes em vez de copiá-los e deixe o pipeline ditar o ritmo dos streams."

[techniques.move-cpu-work-to-a-worker]
name = "Leve o trabalho de CPU para um worker"
desc = "Cálculo puro bloqueia o loop mesmo dentro de uma função `async`. Rode-o num `Worker` de `node:worker_threads` e receba o resultado como mensagem."

[techniques.transfer-large-buffers-to-workers]
name = "Transfira buffers grandes"
desc = "`postMessage` copia por padrão. Ponha o `ArrayBuffer` na lista de transferência para movê-lo sem cópia; quem envia perde o acesso."

[techniques.respect-backpressure-with-pipeline]
name = "Respeite a contrapressão"
desc = "`write` devolve `false` quando o buffer está cheio. Espere o `drain`, ou use `pipeline`, que dita o ritmo da fonte e fecha os streams em caso de erro."
+++

# Workers

- Um worker roda JavaScript em outra thread.
- Um arquivo pode ser os dois lados, separados por `isMainThread`.
- Eles só conversam por mensagens.

## ideia.md

```md
# Workers
- `new Worker(url)` de `node:worker_threads` inicia outra instância do motor JavaScript, com event loop e memória próprios.
- `new URL(import.meta.url)` aponta para o arquivo atual, então um arquivo guarda os dois lados.
- `isMainThread` diz de que lado você está. O worker recebe a entrada em `workerData`.
- `parentPort.postMessage(x)` devolve o resultado; a thread principal escuta `message`.
- Workers servem para trabalho de CPU. Para esperar I/O, funções assíncronas bastam.
- Veja a documentação do Node.js, "Worker threads".
```

```notes
2 = "Outro motor, outra memória."
3 = "O mesmo arquivo roda duas vezes."
```

## soma_worker.ts

```typescript
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";

function somar(limite: number): number {
  let total = 0;
  for (let i = 1; i <= limite; i++) total += i;
  return total;
}
if (isMainThread) {
  const worker = new Worker(new URL(import.meta.url), { workerData: 1000000 });
  worker.on("message", (total) => console.log("soma", total));
  console.log("principal segue livre");
} else {
  parentPort!.postMessage(somar(workerData));
}
```

```output
principal segue livre
soma 500000500000
```

```notes
9 = "Este arquivo, iniciado de novo como worker."
11 = "Sai primeiro: a soma roda em outro lugar."
```

## em_ordem.ts

```typescript
import { once } from "node:events";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";

async function rodar(palavra: string): Promise<string> {
  const worker = new Worker(new URL(import.meta.url), { workerData: palavra });
  const [resposta] = await once(worker, "message");
  return resposta;
}
if (isMainThread) {
  console.log(await Promise.all(["vela", "remo"].map(rodar)));
} else {
  parentPort!.postMessage(workerData.toUpperCase());
}
```

```output
[ 'VELA', 'REMO' ]
```

```notes
10 = "A thread principal imprime, então a ordem é fixa."
```

## incidente_hash.log

{{quiz:c1-incident-1}}

# Copiar, transferir e compartilhar

- Mensagens são copiadas por padrão.
- Uma transferência move o buffer sem copiar.
- `SharedArrayBuffer` é compartilhado e pede `Atomics`.

## ideia.md

```md
# Copiar, transferir e compartilhar
- `postMessage(dados)` envia um clone estruturado: uma cópia. Num buffer de 500 MB, a cópia custa tempo e memória na thread que envia.
- `postMessage(dados, [buffer])` transfere o `ArrayBuffer`. O lado que envia fica com ele desanexado, de `byteLength` zero.
- Um `SharedArrayBuffer` é visto pelas duas threads ao mesmo tempo; nada é copiado.
- Leituras e escritas simples em memória compartilhada podem disputar. `Atomics.add` muda um número num passo indivisível.
- Prefira mensagens; compartilhe memória só quando precisar.
- Veja a MDN, "SharedArrayBuffer" e "Atomics".
```

```notes
2 = "Uma cópia, a menos que você diga o contrário."
3 = "Quem envia abre mão dele."
5 = "Nenhuma atualização se perde."
```

## transferir.ts

```typescript
import { MessageChannel } from "node:worker_threads";

const { port1, port2 } = new MessageChannel();
const copiado = new ArrayBuffer(8);
const movido = new ArrayBuffer(8);
port1.postMessage(copiado);
port1.postMessage(movido, [movido]);
console.log(copiado.byteLength, movido.byteLength);
port2.close();
```

```output
8 0
```

```notes
7 = "A lista de transferência move a posse."
8 = "O buffer movido ficou vazio."
```

## contador_compartilhado.ts

```typescript
import { once } from "node:events";
import { Worker, isMainThread, workerData } from "node:worker_threads";

if (isMainThread) {
  const acertos = new Int32Array(new SharedArrayBuffer(4));
  const workers = [1, 2].map(() => new Worker(new URL(import.meta.url), { workerData: acertos }));
  await Promise.all(workers.map((w) => once(w, "exit")));
  console.log(Atomics.load(acertos, 0));
} else {
  for (let i = 0; i < 100000; i++) Atomics.add(workerData, 0, 1);
}
```

```output
200000
```

```notes
5 = "Os dois workers veem a mesma memória."
10 = "A soma atômica não perde contagem."
```

## incidente_copia.log

{{quiz:c2-incident-1}}

# Streams e contrapressão

- Streams movem dados em pedaços.
- `write` devolve `false` quando o buffer está cheio.
- Espere o `drain` antes de escrever mais.

## ideia.md

```md
# Streams e contrapressão
- Um stream de leitura produz pedaços, um de escrita os consome, um transform faz as duas coisas.
- Todo stream de escrita tem um limite de buffer, `highWaterMark`.
- `write(pedaco)` devolve `false` quando o buffer o atinge. O pedaço ainda é aceito.
- Um produtor que ignora o `false` empilha pedaços na memória quando o consumidor é lento.
- Depois do `false`, espere o evento `drain`, por exemplo com `once` de `node:events`.
- Veja a documentação do Node.js, "Stream" e "Backpressuring in Streams".
```

```notes
4 = "Um aviso, não um erro."
6 = "`drain` quer dizer que há espaço de novo."
```

## buffer_cheio.ts

```typescript
import { once } from "node:events";
import { Writable } from "node:stream";

const lento = new Writable({
  highWaterMark: 4,
  write(_pedaco, _codificacao, pronto) {
    setTimeout(pronto, 10);
  },
});
console.log(lento.write("ab"));
console.log(lento.write("cd"));
await once(lento, "drain");
console.log("esvaziado", lento.writableLength);
```

```output
true
false
esvaziado 0
```

```notes
5 = "Espaço para quatro bytes."
11 = "A segunda escrita atinge o limite."
12 = "Espere abrir espaço."
```

## armadilha_enxurrada.ts

{{quiz:c3-trap-1}}

## incidente_memoria.log

{{quiz:c3-incident-1}}

# Pipeline e iteração

- `pipeline` liga streams e cuida da contrapressão.
- Rejeita e destrói tudo em caso de erro.
- `for await` lê um stream pedaço a pedaço.

## ideia.md

```md
# Pipeline e iteração
- `await pipeline(fonte, transforme, destino)` de `node:stream/promises` move dados só na velocidade do passo mais lento.
- Se um passo falhar, a promise rejeita e todos os streams são destruídos, então nenhum arquivo fica aberto.
- `a.pipe(b)` também dita o ritmo, mas não repassa erros nem limpa.
- Um `Transform` muda cada pedaço num método `transform`.
- Um stream de leitura também é iterável assíncrono: `for await (const pedaco of stream)`.
- Veja a documentação do Node.js, "Stream".
```

```notes
2 = "O passo mais lento dita o ritmo."
3 = "Uma falha limpa tudo."
```

## gritar.ts

```typescript
import { Readable, Transform, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";

const maiusculas = new Transform({
  transform(pedaco, _codificacao, pronto) {
    pronto(null, pedaco.toString().toUpperCase());
  },
});
const destino = new Writable({
  write(pedaco, _codificacao, pronto) {
    console.log(pedaco.toString());
    pronto();
  },
});
await pipeline(Readable.from(["ipe", "pau"]), maiusculas, destino);
console.log("terminou");
```

```output
IPE
PAU
terminou
```

```notes
15 = "Fonte, transform, destino: em ordem."
```

## ler_pedacos.ts

```typescript
import { Readable } from "node:stream";

let tamanho = 0;
for await (const pedaco of Readable.from(["ab", "cde"])) {
  console.log(pedaco);
  tamanho += pedaco.length;
}
console.log("total", tamanho);
```

```output
ab
cde
total 5
```

```notes
4 = "Um pedaço por vez, sem lidar com `drain`."
```

# Extra: web streams e processos

- O Node também tem o `ReadableStream` da web.
- Um processo filho roda outro programa.
- Um worker divide o processo; um filho não.

## ideia.md

```md
# Extra: web streams e processos
- Web streams (`ReadableStream`, `WritableStream`, `TransformStream`) são o padrão do navegador, e o Node os tem como globais. O corpo do `fetch` é um web stream.
- `for await` também funciona neles.
- `spawn` e `execFile` de `node:child_process` rodam outro programa com memória própria. A queda dele não derruba o seu. `exec` roda uma linha de shell, então nunca ponha nela texto digitado por alguém.
- Use um worker para cálculo do seu próprio JavaScript, e um processo filho para outra ferramenta ou para isolar.
- Em `tools/worldmap/bake.mjs` do Lambdaria, `spawn` inicia um navegador sem janela.
- Veja a documentação do Node.js, "Web Streams API" e "Child process".
```

```notes
2 = "A mesma ideia, outro padrão."
4 = "Memória separada, queda separada."
```

## web_stream.ts

```typescript
const fluxo = new ReadableStream<string>({
  start(controlador) {
    controlador.enqueue("x");
    controlador.enqueue("y");
    controlador.close();
  },
});
for await (const parte of fluxo) console.log(parte);
```

```output
x
y
```

```notes
8 = "Web streams também iteram."
```
