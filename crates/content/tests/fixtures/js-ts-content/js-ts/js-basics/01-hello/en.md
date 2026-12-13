+++
title = "Hello"
npc = "Master Nodia"
hello = ["Let's run JavaScript."]
after = "Now you run JavaScript."
+++

# First programs

- Each example runs on the pinned Node.js.

## hello.js

```javascript
const name = 'Lambdaria';
console.log(`Hello, ${name}!`);
console.log(`${name.length} letters`);
```

```output
Hello, Lambdaria!
8 letters
```

## price.ts

```typescript
function total(price: number, quantity: number): number {
  return price * quantity;
}

console.log(`total = ${total(120, 3)}`);
```

```output
total = 360
```

## error.js

```javascript
const items = [{ name: 'sword', price: { value: 120 } }];
const shield = items[1];
console.log('before');
console.log(shield.price.value);
```

```output
before
error.js:4
console.log(shield.price.value);
                   ^

TypeError: Cannot read properties of undefined (reading 'price')
    at error.js:4:20
    at #evaluateSync (node:internal/modules/esm/module_job:702:24)
    at ModuleJobSync.runSync (node:internal/modules/esm/module_job:717:43)
    at node:internal/modules/esm/loader:383:11
    at TracingChannel.traceSync (node:diagnostics_channel:557:14)
    at ModuleLoader.importForEntryPoint (node:internal/modules/esm/loader:372:21)
    at Module.executeUserEntryPoint [as runMain] (node:internal/modules/run_main:184:34)
    at node:internal/main/run_main_module:33:47

Node.js v26.15.0
```

## syntax.js

```js
function double(n) {
  return n * 2;
}

console.log(double(2);
```

```output
syntax.js:5
console.log(double(2);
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

## order.js

```javascript
import { readFile } from 'node:fs';

readFile(import.meta.filename, () => {
  setTimeout(() => console.log('timer'), 0);
  setImmediate(() => console.log('setImmediate'));
  Promise.resolve().then(() => console.log('promise'));
  process.nextTick(() => console.log('nextTick'));
  console.log('I/O callback');
});
```

```output
I/O callback
nextTick
promise
setImmediate
timer
```

## config.js

```javascript
export default { port: 3000 };
```
