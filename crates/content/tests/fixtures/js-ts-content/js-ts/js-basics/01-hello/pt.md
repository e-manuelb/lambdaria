+++
title = "Olá"
npc = "Mestra Nodia"
hello = ["Vamos rodar JavaScript."]
after = "Agora você roda JavaScript."
+++

# Primeiros programas

- Cada exemplo roda no Node.js fixado.

## ola.js

```javascript
const nome = 'Lambdaria';
console.log(`Olá, ${nome}!`);
console.log(`${nome.length} letras`);
```

```output
Olá, Lambdaria!
9 letras
```

## preco.ts

```typescript
function total(preco: number, quantidade: number): number {
  return preco * quantidade;
}

console.log(`total = ${total(120, 3)}`);
```

```output
total = 360
```

## erro.js

```javascript
const itens = [{ nome: 'espada', preco: { valor: 120 } }];
const escudo = itens[1];
console.log('antes');
console.log(escudo.preco.valor);
```

```output
antes
erro.js:4
console.log(escudo.preco.valor);
                   ^

TypeError: Cannot read properties of undefined (reading 'preco')
    at erro.js:4:20
    at #evaluateSync (node:internal/modules/esm/module_job:702:24)
    at ModuleJobSync.runSync (node:internal/modules/esm/module_job:717:43)
    at node:internal/modules/esm/loader:383:11
    at TracingChannel.traceSync (node:diagnostics_channel:557:14)
    at ModuleLoader.importForEntryPoint (node:internal/modules/esm/loader:372:21)
    at Module.executeUserEntryPoint [as runMain] (node:internal/modules/run_main:184:34)
    at node:internal/main/run_main_module:33:47

Node.js v26.15.0
```

## sintaxe.js

```js
function dobro(n) {
  return n * 2;
}

console.log(dobro(2);
```

```output
sintaxe.js:5
console.log(dobro(2);
                   ^

SyntaxError: missing ) after argument list
    at compileSourceTextModule (node:internal/modules/esm/utils:356:16)
    at ModuleLoader.moduleStrategy (node:internal/modules/esm/translators:94:18)
    at #translate (node:internal/modules/esm/loader:480:20)
    at afterLoad (node:internal/modules/esm/loader:548:29)
    at ModuleLoader.loadAndTranslate (node:internal/modules/esm/loader:553:12)
    at #getOrCreateModuleJobAfterResolve (node:internal/modules/esm/loader:606:36)
    at afterResolve (node:internal/modules/esm/loader:662:52)
    at ModuleLoader.getOrCreateModuleJob (node:internal/modules/esm/loader:668:12)
    at node:internal/modules/esm/loader:374:24
    at TracingChannel.traceSync (node:diagnostics_channel:557:14)

Node.js v26.15.0
```

## ordem.js

```javascript
import { readFile } from 'node:fs';

readFile(import.meta.filename, () => {
  setTimeout(() => console.log('timer'), 0);
  setImmediate(() => console.log('setImmediate'));
  Promise.resolve().then(() => console.log('promessa'));
  process.nextTick(() => console.log('nextTick'));
  console.log('callback de I/O');
});
```

```output
callback de I/O
nextTick
promessa
setImmediate
timer
```

## config.js

```javascript
export default { porta: 3000 };
```
