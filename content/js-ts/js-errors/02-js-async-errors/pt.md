+++
title = "Erros em código assíncrono"
npc = "Mestre Corvino Tavares"
hello = [
  "Bem-vindo ao salão dos mensageiros. Toda promise é uma carta lacrada que chega depois, e algumas chegam como más notícias.",
  "Hoje você aprende quem abre a má notícia, o que acontece quando ninguém abre e como entregar a sacola inteira quando uma carta se perde.",
]
after = "Bem entregue. Aguarde o que você inicia, pergunte ao `allSettled` quando uma parte pode falhar e ponha um `catch` no que roda em segundo plano."

[techniques.await-every-promise-you-start]
name = "Aguarde toda promise que você inicia"
desc = "Um `try` só vê a rejeição que é aguardada dentro dele. Uma chamada sem `await` falha em outro lugar, e um callback `async` no `forEach` nunca é aguardado. Aguarde, ou use `for...of`."

[techniques.allsettled-for-partial-failure]
name = "`Promise.allSettled` para falha parcial"
desc = "`Promise.all` rejeita na primeira falha e descarta os outros resultados. Quando uma parte pode falhar e o resto ainda importa, `Promise.allSettled` informa cada desfecho, e você trata os que falharam."

[techniques.catch-background-promises]
name = "Ponha um `catch` nas promises de segundo plano"
desc = "Uma rejeição que ninguém trata encerra o processo. Para uma chamada que você não aguarda, anexe `.catch` com um log. `process.on('unhandledRejection')` é só um log de último recurso, não uma correção."
+++

# Rejeições e await

- Uma promise rejeitada é a forma assíncrona de um erro lançado.
- `.catch` a trata, e `await` dentro de `try` também.
- Uma função `async` transforma todo throw em rejeição.

## ideia.md

```md
# Rejeições e await
- Uma promise termina cumprida com um valor ou rejeitada com um motivo. A rejeição é a forma assíncrona de um erro lançado.
- `.then(f)` roda `f` no sucesso. `.catch(g)` roda `g` na falha. `.finally(h)` roda `h` nos dois e repassa o resultado.
- Uma função `async` sempre devolve uma promise. Um `throw` dentro dela vira rejeição.
- `await` desembrulha uma promise: dá o valor, ou lança o motivo naquela linha, então um `try` em volta pode capturar.
- O motivo pode ser qualquer coisa, como no `throw`, então tipe-o como `unknown` e estreite. Rejeite com um `Error`.
- O código depois de uma cadeia roda primeiro: os tratadores esperam o próximo turno.
- Veja a MDN, "Using promises" e "async function".
```

```notes
4 = "Um throw numa função `async` rejeita a promise dela."
5 = "`await` transforma a rejeição de volta em throw."
6 = "A mesma regra do `catch` no mestre anterior."
7 = "Tratadores sempre rodam depois."
```

## rejeitada.ts

```typescript
function abrirPortao(ok: boolean): Promise<string> {
  return new Promise((resolve, reject) => {
    if (ok) resolve("aberto");
    else reject(new Error("portao emperrado"));
  });
}
abrirPortao(false)
  .then((v) => console.log("then", v))
  .catch((e: Error) => console.log("catch", e.message))
  .finally(() => console.log("finally"));
console.log("fim sincrono");
```

```output
fim sincrono
catch portao emperrado
finally
```

```notes
4 = "`reject` é o `throw` assíncrono."
8 = "Pulado: a promise falhou."
9 = "A falha é tratada aqui."
11 = "A linha síncrona vem primeiro."
```

## tentar.ts

```typescript
async function buscarPortao(ok: boolean): Promise<string> {
  if (!ok) throw new Error("portao emperrado");
  return "aberto";
}
async function entrar(ok: boolean): Promise<string> {
  try {
    const estado = await buscarPortao(ok);
    return `entrou: ${estado}`;
  } catch (e) {
    return `barrado: ${e instanceof Error ? e.message : String(e)}`;
  } finally {
    console.log("fim", ok);
  }
}
console.log(await entrar(true));
console.log(await entrar(false));
```

```output
fim true
entrou: aberto
fim false
barrado: portao emperrado
```

```notes
2 = "O throw vira uma promise rejeitada."
7 = "`await` relança o motivo aqui, dentro do `try`."
10 = "O `catch` o vê como um throw comum."
16 = "`await` no nível do módulo funciona."
```

# O await esquecido

- Uma chamada sem `await` não é coberta pelo `try` em volta.
- A rejeição aparece depois, em outro lugar.
- `return await` dentro de `try` mantém o `catch` valendo.

## ideia.md

```md
# O await esquecido
- `try` e `catch` só veem o que é lançado enquanto o bloco roda. Uma rejeição chega depois, então só é capturada se o bloco a aguarda.
- `cobrar();` sem `await` inicia o trabalho e segue. O `try` termina, a função retorna e a rejeição fica sem tratador.
- Essa rejeição é não tratada: no próximo capítulo, ela encerra o processo.
- `return promise` dentro de `try` também pula o `catch`: a promise sai da função antes de se resolver. `return await promise` a mantém dentro.
- `forEach` ignora o que o callback devolve. Com um callback `async`, ninguém aguarda as promises, e o laço termina antes. Use `for...of` com `await`, ou `Promise.all` num `map`.
- Uma regra de lint para promises soltas acha esses casos. Veja a MDN, "async function".
```

```notes
2 = "Só o que é aguardado no bloco está coberto."
3 = "Nenhum tratador é anexado a esta promise."
5 = "Uma palavra a mais, e o `catch` funciona."
6 = "A promise do callback é jogada fora."
```

## sem_await.ts

```typescript
async function cobrar(): Promise<void> {
  throw new Error("cartao recusado");
}
async function fechar(): Promise<string> {
  try {
    cobrar();
    return "pago";
  } catch (e) {
    return "falhou";
  }
}
console.log(await fechar());
console.log("fim");
```

```output
pago
fim
sem_await.ts:2
  throw new Error("cartao recusado");
        ^

Error: cartao recusado
    at cobrar (sem_await.ts:2:9)
    at fechar (sem_await.ts:6:5)
    at sem_await.ts:12:19
    at ModuleJobSync.run (node:internal/modules/esm/module_job:679:46)
    at node:internal/modules/run_main:199:19
    at async asyncRunEntryPointWithESMLoader (node:internal/modules/run_main:105:5)

Node.js v26.15.0
```

```notes
6 = "Sem `await`: o `try` não vê a falha."
7 = "A função diz pago antes de a falha chegar."
13 = "A rejeição é reportada depois da última linha do programa."
```

## retorno.ts

```typescript
async function cobrar(): Promise<string> {
  throw new Error("cartao recusado");
}
async function porRetorno(): Promise<string> {
  try {
    return cobrar();
  } catch {
    return "capturado";
  }
}
async function porAwait(): Promise<string> {
  try {
    return await cobrar();
  } catch {
    return "capturado";
  }
}
console.log(await porAwait());
console.log(await porRetorno().catch((e: Error) => `escapou: ${e.message}`));
```

```output
capturado
escapou: cartao recusado
```

```notes
6 = "A promise sai antes de falhar: o `catch` é pulado."
13 = "`await` mantém a espera dentro do `try`."
19 = "Quem chama recebe a rejeição."
```

## armadilha_foreach.ts

{{quiz:c2-trap-1}}

## incidente_pago.log

{{quiz:c2-incident-1}}

# Rejeições não tratadas

- Uma rejeição que ninguém trata encerra o processo com código 1.
- As linhas de stdout antes dela continuam impressas.
- `process.on('unhandledRejection')` é um log de último recurso.

## ideia.md

```md
# Rejeições não tratadas
- Uma promise rejeitada sem tratador quando os microtasks assentam é uma rejeição não tratada. Por padrão, o Node 15 e posteriores imprime o erro e sai com código 1.
- O que o programa imprimiu antes continua impresso. A queda pode chegar depois da última linha.
- `process.on('unhandledRejection', fn)` roda `fn` em vez de derrubar. Usar isso para esconder o problema é perigoso: o programa segue num estado desconhecido.
- Use só para registrar e depois encerrar o processo. A correção de verdade é um tratador na promise.
- Para trabalho em segundo plano que você não aguarda ("dispare e esqueça"), anexe `.catch` ali mesmo, com um log.
- A flag `--unhandled-rejections` muda o padrão. Veja a documentação do Node.js, "Process".
- Na ferramenta `tools/dev/chat-bot.mjs` do Lambdaria, um `await` no nível do módulo envolve cada `fetch`, então uma falha para o script na hora.
```

```notes
2 = "A queda é o padrão."
3 = "Linhas impressas não são desfeitas."
4 = "Um tratador esconde a queda, não a causa."
6 = "`.catch` vai na chamada que não é aguardada."
```

## queda.ts

```typescript
async function enviarEmail(para: string): Promise<void> {
  throw new Error(`servidor de email recusou ${para}`);
}
enviarEmail("ana");
console.log("pedido salvo");
```

```output
pedido salvo
queda.ts:2
  throw new Error(`servidor de email recusou ${para}`);
        ^

Error: servidor de email recusou ana
    at enviarEmail (queda.ts:2:9)
    at queda.ts:4:1
    at #evaluateSync (node:internal/modules/esm/module_job:702:24)
    at ModuleJobSync.runSync (node:internal/modules/esm/module_job:717:43)
    at node:internal/modules/esm/loader:383:11
    at TracingChannel.traceSync (node:diagnostics_channel:557:14)
    at ModuleLoader.importForEntryPoint (node:internal/modules/esm/loader:372:21)
    at Module.executeUserEntryPoint [as runMain] (node:internal/modules/run_main:184:34)
    at node:internal/main/run_main_module:33:47

Node.js v26.15.0
```

```notes
4 = "Não aguardada e não capturada: dispare e esqueça."
5 = "Esta roda primeiro e fica na tela."
```

## gancho.ts

```typescript
async function enviarEmail(para: string): Promise<void> {
  throw new Error(`servidor de email recusou ${para}`);
}
process.on("unhandledRejection", (motivo) => {
  console.log("ultimo recurso:", motivo instanceof Error ? motivo.message : motivo);
});
enviarEmail("ana").catch((e: Error) => console.log("tratada:", e.message));
enviarEmail("bo");
await new Promise((resolve) => setTimeout(resolve, 10));
console.log("ainda rodando");
```

```output
tratada: servidor de email recusou ana
ultimo recurso: servidor de email recusou bo
ainda rodando
```

```notes
4 = "Roda só para rejeições que ninguém tratou."
7 = "Esta tem o próprio `catch`."
8 = "Esta não tem: o gancho a registra e o programa segue."
10 = "O processo não parou: esse é o perigo."
```

## incidente_queda.log

{{quiz:c3-incident-1}}

# allSettled

- `Promise.all` rejeita assim que uma promise rejeita.
- `Promise.allSettled` espera todas e informa cada desfecho.
- Confira o `status` antes de usar um resultado.

## ideia.md

```md
# allSettled
- `Promise.all(lista)` cumpre com todos os valores, ou rejeita com o primeiro motivo. Os outros resultados se perdem, até os que deram certo.
- `Promise.allSettled(lista)` nunca rejeita. Cumpre com um registro por promise: `{ status: "fulfilled", value }` ou `{ status: "rejected", reason }`.
- Use `all` quando toda parte é necessária, ou o resultado não vale nada sem uma delas. Use `allSettled` quando as partes podem falhar sozinhas: um painel com vários widgets, um lote de emails.
- Olhe o `status` para distinguir. No TypeScript, um teste em `status` estreita para `value` ou `reason`.
- `reason` é `any`: estreite como no `catch`.
- Decida o que um resultado parcial significa: mostrar o que deu certo, repetir o que falhou ou falhar tudo.
- Veja a MDN, "Promise.allSettled()".
```

```notes
2 = "A primeira falha vence, e o resto é descartado."
3 = "Um registro por promise, em ordem."
4 = "Escolha pelo que uma falha significa para o todo."
5 = "Um teste em `status` estreita o tipo."
```

## todas.ts

```typescript
const esperar = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));
async function widget(nome: string, ok: boolean): Promise<string> {
  await esperar(1);
  if (!ok) throw new Error(`${nome} caiu`);
  return `${nome} ok`;
}
const tarefas = [widget("mapa", true), widget("chat", false), widget("loja", true)];
try {
  console.log(await Promise.all(tarefas));
} catch (e) {
  console.log("all rejeitou:", (e as Error).message);
}
const desfechos = await Promise.allSettled(tarefas);
console.log(desfechos.map((o) => o.status));
```

```output
all rejeitou: chat caiu
[ 'fulfilled', 'rejected', 'fulfilled' ]
```

```notes
7 = "Uma tarefa falha entre três."
9 = "`all` falha por inteiro, e os dois valores se vão."
13 = "`allSettled` ainda tem os três desfechos."
```

## parcial.ts

```typescript
async function carregar(id: number): Promise<number> {
  if (id % 2 === 0) throw new RangeError(`item ${id} ausente`);
  return id * 10;
}
const resultados = await Promise.allSettled([1, 2, 3, 4].map(carregar));
const carregados: number[] = [];
const falhas: string[] = [];
for (const r of resultados) {
  if (r.status === "fulfilled") carregados.push(r.value);
  else falhas.push(r.reason instanceof Error ? r.reason.message : String(r.reason));
}
console.log(carregados, falhas);
```

```output
[ 10, 30 ] [ 'item 2 ausente', 'item 4 ausente' ]
```

```notes
5 = "Uma promise por id; nenhuma pode rejeitar o conjunto."
9 = "Teste o `status` primeiro: agora `r.value` existe."
10 = "O outro ramo tem `r.reason`."
```

## incidente_painel.log

{{quiz:c4-incident-1}}

# Extra: await using

- `await using` e `Symbol.asyncDispose` são o `using` para limpeza que espera.
- O método de descarte devolve uma promise, e o escopo a aguarda.
- Os recursos são liberados em ordem inversa.

## ideia.md

```md
# Extra: await using
- Algumas limpezas precisam esperar: descarregar um buffer, fechar uma conexão. `await using x = recurso` chama `[Symbol.asyncDispose]()` e aguarda a promise dele quando o escopo acaba.
- Funciona numa função `async` ou num módulo. Roda tanto se o bloco retorna quanto se lança.
- Com vários, a liberação é em ordem inversa, e cada um termina antes de o próximo começar.
- O erro lançado ainda chega ao `catch` depois de a limpeza terminar.
- Um `using` simples com método assíncrono não esperaria: a promise seria descartada, e um erro nela ficaria sem tratador.
- Veja a MDN, "await using" e "Symbol.asyncDispose".
```

```notes
2 = "O escopo espera a limpeza terminar."
4 = "Ordem inversa, um de cada vez."
5 = "O erro chega depois da limpeza."
```

## descarte_async.ts

```typescript
class Conexao {
  readonly nome: string;
  constructor(nome: string) {
    this.nome = nome;
  }
  async [Symbol.asyncDispose](): Promise<void> {
    await new Promise((r) => setTimeout(r, 1));
    console.log("fechada", this.nome);
  }
}
async function consultar(): Promise<void> {
  await using a = new Conexao("a");
  await using b = new Conexao("b");
  console.log("consultando");
  throw new Error("consulta falhou");
}
await consultar().catch((e: Error) => console.log(e.message));
```

```output
consultando
fechada b
fechada a
consulta falhou
```

```notes
6 = "O método de limpeza é `async`."
7 = "Cada fechamento espera de verdade."
13 = "`await using`, não `using`."
17 = "O `catch` só roda depois de as duas fecharem."
```
