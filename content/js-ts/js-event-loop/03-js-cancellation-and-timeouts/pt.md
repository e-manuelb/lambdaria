+++
title = "Cancelamento e tempos limite"
npc = "Mestra Odila Ampulheta"
hello = [
  "Bem-vindo à sala das ampulhetas. Aqui a areia acaba, e quando acaba alguém precisa parar de trabalhar.",
  "Hoje você aprende a mandar o trabalho parar, quanto esperar e como não deixar nada rodando para trás.",
]
after = "Bem parado. Dê um limite a toda espera, entregue o signal a quem faz o trabalho e arrume tudo quando ele disparar."

[techniques.bound-waits-with-abortsignal-timeout]
name = "Limite toda espera com `AbortSignal.timeout`"
desc = "Uma chamada sem limite pode ficar presa por minutos. Dê a ela um signal de `AbortSignal.timeout`, com margem de umas vinte vezes o tempo normal."

[techniques.pass-the-signal-down]
name = "Passe o signal adiante"
desc = "Desistir de um resultado não para o trabalho. Aceite um `signal` na sua função e entregue-o ao `fetch`, aos timers e aos auxiliares abaixo."

[techniques.clean-up-on-abort]
name = "Limpe ao abortar"
desc = "Quando o signal dispara, remova listeners, limpe intervalos e libere recursos. Um listener com `{ once: true }` e um bloco `finally` deixam tudo em ordem."
+++

# Abort e signal

- Um controller guarda o interruptor, o signal leva a notícia.
- `abort(motivo)` o aciona uma vez.
- O código consulta `aborted` ou escuta `abort`.

## ideia.md

```md
# Abort e signal
- `new AbortController()` dá `controller.signal` e `controller.abort()`.
- Depois de `abort(motivo)`, `signal.aborted` é `true` e `signal.reason` guarda o motivo. Sem motivo, ele é um `DOMException` de nome `AbortError`.
- O signal dispara o evento `abort` uma vez. Um segundo `abort` não faz nada.
- `signal.throwIfAborted()` lança o motivo, uma boa checagem entre os passos de um laço.
- O cancelamento é cooperativo: nada para se nenhum código olhar o signal.
- Veja a MDN, "AbortController".
```

```notes
3 = "O motivo diz o porquê."
6 = "Nada é morto à força."
```

## interruptor.ts

```typescript
const controlador = new AbortController();
const { signal } = controlador;
signal.addEventListener("abort", () => console.log("evento"));
console.log(signal.aborted);
controlador.abort("hora de fechar");
controlador.abort("de novo");
console.log(signal.aborted, signal.reason);
```

```output
false
evento
true hora de fechar
```

```notes
3 = "Os listeners rodam na hora do abort."
6 = "Ignorado: já estava acionado."
```

## entre_passos.ts

```typescript
const parar = new AbortController();
function copiar(arquivos: string[], signal: AbortSignal): void {
  for (const arquivo of arquivos) {
    signal.throwIfAborted();
    console.log("copiado", arquivo);
    if (arquivo === "b") parar.abort();
  }
}
try {
  copiar(["a", "b", "c"], parar.signal);
} catch (e) {
  console.log((e as DOMException).name);
}
```

```output
copiado a
copiado b
AbortError
```

```notes
4 = "A checagem barra o próximo passo."
```

# Tempos limite

- `AbortSignal.timeout(ms)` aborta sozinho.
- `AbortSignal.any` junta vários signals.
- Deixe uma margem folgada sobre o tempo normal.

## ideia.md

```md
# Tempos limite
- `AbortSignal.timeout(ms)` devolve um signal que aborta depois de `ms`, com um motivo de nome `TimeoutError`.
- `AbortSignal.any([a, b])` aborta quando o primeiro deles abortar e herda o motivo. Use para juntar o cancelamento do usuário a um limite de tempo.
- Ponha o limite bem acima do tempo normal, umas vinte vezes, para um momento lento não derrubar chamadas boas.
- Um limite apertado demais transforma carga em erros e novas tentativas.
- O timer dele, sozinho, não mantém o processo rodando.
- Veja a MDN, "AbortSignal: timeout() static method" e "AbortSignal: any() static method".
```

```notes
2 = "O nome do motivo diz que foi o tempo."
3 = "O primeiro vence."
4 = "Limites folgados, falhas verdadeiras."
```

## limite.ts

```typescript
import { setTimeout as dormir } from "node:timers/promises";

async function pedir(ms: number, limite: number): Promise<void> {
  const signal = AbortSignal.timeout(limite);
  try {
    await dormir(ms, undefined, { signal });
    console.log("respondeu");
  } catch {
    console.log("desistiu:", signal.reason.name);
  }
}
await pedir(5, 100);
await pedir(400, 20);
```

```output
respondeu
desistiu: TimeoutError
```

```notes
6 = "A espera termina antes quando o signal dispara."
12 = "Vinte vezes o tempo normal."
```

## juntos.ts

```typescript
const usuario = new AbortController();
const limite = AbortSignal.timeout(5000);
const signal = AbortSignal.any([usuario.signal, limite]);
usuario.abort("usuario saiu");
console.log(signal.aborted, signal.reason);
```

```output
true usuario saiu
```

```notes
3 = "Qualquer das fontes para o trabalho."
```

## armadilha_corrida.ts

{{quiz:c2-trap-1}}

## incidente_lento.log

{{quiz:c2-incident-1}}

# Levando o signal adiante

- `fetch` e `node:timers/promises` aceitam um signal.
- Suas funções também devem aceitar.
- Sem ele, desistir não para o trabalho.

## ideia.md

```md
# Levando o signal adiante
- `fetch(url, { signal })` cancela a requisição: a conexão é fechada e a promise rejeita com o motivo do signal.
- `node:timers/promises` recebe `{ signal }` e rejeita com um `AbortError`.
- Escreva funções como `carregar(id, { signal })` e entregue o mesmo signal a cada chamada de dentro.
- Um `Promise.race` contra um timer só para de esperar. O perdedor segue rodando e prendendo recursos.
- Um servidor pode observar o cliente indo embora e abortar o próprio trabalho.
- Compare com `crates/server/src/limit.rs` do Lambdaria, que limita quanto cada cliente pode pedir.
```

```notes
2 = "A requisição é cancelada de verdade."
4 = "Cada nível passa adiante."
5 = "Correr não é cancelar."
```

## cancelar_fetch.ts

```typescript
import { createServer } from "node:http";

const servidor = createServer(() => {});
await new Promise<void>((r) => servidor.listen(0, "127.0.0.1", r));
const { port } = servidor.address() as { port: number };
try {
  await fetch(`http://127.0.0.1:${port}/`, { signal: AbortSignal.timeout(100) });
} catch (e) {
  console.log((e as Error).name);
}
servidor.closeAllConnections();
servidor.close();
```

```output
TimeoutError
```

```notes
3 = "Um servidor que nunca responde."
7 = "O limite encerra a requisição."
```

## passar_adiante.ts

```typescript
import { setTimeout as dormir } from "node:timers/promises";

async function passo(n: number, signal: AbortSignal): Promise<void> {
  await dormir(100, undefined, { signal });
  console.log("passo", n);
}
async function trabalho(signal: AbortSignal): Promise<void> {
  for (let n = 1; n <= 9; n++) await passo(n, signal);
}
const controlador = new AbortController();
setTimeout(() => controlador.abort(), 150);
await trabalho(controlador.signal).catch((e: Error) => console.log(e.name));
```

```output
passo 1
AbortError
```

```notes
4 = "A espera mais funda respeita o signal."
8 = "O mesmo signal em cada passo."
```

## incidente_saiu.log

{{quiz:c3-incident-1}}

# Arrumando a casa

- Um abort deixa timers e listeners para trás.
- Remova-os no handler ou no `finally`.
- Use `{ once: true }` em listeners de uma vez só.

## ideia.md

```md
# Arrumando a casa
- Ao iniciar um intervalo, abrir um arquivo ou registrar um listener, decida quem o para.
- `{ once: true }` remove o listener depois que ele roda. Se o trabalho acabar antes, remova você com `removeEventListener`.
- Um listener esquecido num signal de vida longa mantém na memória tudo o que capturou.
- Trabalho pela metade também pede plano: apague o arquivo parcial ou desfaça a transação.
- `finally` roda no sucesso, no erro e no abort.
- `addEventListener` também aceita a opção `signal`, que remove o listener quando esse signal aborta.
```

```notes
3 = "Listeners únicos se limpam."
4 = "Listeners esquecidos prendem memória."
6 = "Um lugar para toda saída."
```

## tique_ate.ts

```typescript
function vigiar(signal: AbortSignal): Promise<number> {
  return new Promise((resolve) => {
    let tiques = 0;
    const id = setInterval(() => tiques++, 5);
    const parar = () => {
      clearInterval(id);
      resolve(tiques);
    };
    signal.addEventListener("abort", parar, { once: true });
  });
}
const tiques = await vigiar(AbortSignal.any([AbortSignal.timeout(200)]));
console.log(tiques > 0, "parado");
```

```output
true parado
```

```notes
6 = "Sem isso o processo nunca terminaria."
9 = "Roda no máximo uma vez."
```

## incidente_listeners.log

{{quiz:c4-incident-1}}

# Extra: eventos e promises

- `EventTarget` despacha eventos aos listeners.
- `once` transforma um evento em promise.
- Uma promise em si não pode ser cancelada.

## ideia.md

```md
# Extra: eventos e promises
- `EventTarget` é a base padrão: `addEventListener` e `dispatchEvent`. Um `AbortSignal` é um deles.
- `once` de `node:events` devolve uma promise do próximo evento e aceita um `signal`.
- Uma promise é só um resultado que vai chegar. Ela não tem `cancel`: quem faz o trabalho é que precisa escutar um signal.
- Por isso o signal viaja como argumento, junto dos dados.
- Veja a documentação do Node.js, "Globals".
```

```notes
3 = "Um evento vira algo aguardável."
4 = "Quem produz precisa cooperar."
```

## sineta.ts

```typescript
import { once } from "node:events";

const sineta = new EventTarget();
setTimeout(() => sineta.dispatchEvent(new Event("toque")), 10);
const [evento] = await once(sineta, "toque");
console.log(evento.type);
```

```output
toque
```

```notes
5 = "Espera um único `toque`."
```
