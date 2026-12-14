+++
title = "From node to a running program"
npc = "Master Jairo Lume"
hello = [
  "Come in, the lamp is lit. Here a program is one file and one command.",
  "We will run it, break it on purpose, and learn to read what Node says when it fails.",
]
after = "Good. When Node complains, read the first line of the message. It says what happened."

[techniques.read-the-first-error-line]
name = "Read the first error line"
desc = "In an uncaught error, the line `ReferenceError: ...` (or another type) holds the type and the message. The line above it shows file, line and a caret. Then read the first frame of your own code."

[techniques.const-binds-not-freezes]
name = "`const` binds the name, it does not freeze the value"
desc = "A `const` stops the name from being reassigned, but the object behind it can still change. When a value must not change, copy it before editing or freeze it on purpose."

[techniques.errors-to-stderr-with-exit-code]
name = "Errors to stderr, and an exit code that says so"
desc = "Write failures with `console.error` and set `process.exitCode` to a non-zero number. Then `>` and `|` carry only the data, and whatever runs the script sees that it failed."
+++

# A first program

- `node hello.js` runs a file, top to bottom.
- `console.log` writes to the screen.
- Objects print in a readable form, but joined to text they become `[object Object]`.

## ideia.md

```md
# A first program
- `node hello.js` reads the file and runs one statement after another, top to bottom.
- `console.log` writes its arguments separated by a space and ends with a newline.
- Objects and arrays print in a readable form. Joined to text with `+`, an object becomes `[object Object]`.
- There is no required `main`: the file itself is the program.
- A `package.json` with `{ "type": "module" }` sits next to the file, so `.js` files are ES modules. The runner writes it for every example. This is the only time it is shown.
- See the Node.js docs, "Modules: ECMAScript modules" and "Console".
```

```notes
3 = "Each argument is turned into text, and the texts are joined by one space."
4 = "A `+` with text asks the object for its text form, which is the same for every plain object."
6 = "Without that key, a `.js` file is treated as CommonJS, and Node only guesses ESM from the syntax."
```

## hello.js

```javascript
console.log("start");
const total = 2 + 3;
console.log(total);
console.log("a", "b", 42);
console.log("done", true, null, undefined);
```

```output
start
5
a b 42
done true null undefined
```

```notes
1 = "The first line runs first. Nothing to declare."
4 = "Three arguments, joined by single spaces. Numbers print without quotes."
5 = "`true`, `null` and `undefined` print as their names."
```

## show.js

```javascript
const player = { name: "Ada", lives: 3 };
console.log(player);
console.log("player:", player);
console.log("player: " + player);
console.log([1, "two", [3]]);
```

```output
{ name: 'Ada', lives: 3 }
player: { name: 'Ada', lives: 3 }
player: [object Object]
[ 1, 'two', [ 3 ] ]
```

```notes
2 = "An object alone prints with its keys, and text inside it gets quotes."
3 = "With a comma, `console.log` still shows the object."
4 = "With `+`, the object is turned into text first, and the keys are lost."
```

# Names and values

- `const` for a name that is bound once, `let` for one that changes.
- Avoid `var`: it ignores blocks.
- A `const` object can still change inside.

## ideia.md

```md
# Names and values
- `const` binds a name once. Assigning to it again throws a `TypeError`.
- `let` binds a name that may be assigned again.
- `var` is the old form: it belongs to the whole function, not to the block, and it can be used before its line. Avoid it.
- `const` protects the name, not the value. An object or array behind a `const` can still be changed.
- `Object.freeze` blocks changes to the top level of an object, at run time.
- See MDN, "let", "const" and "Object.freeze()".
```

```notes
4 = "`var` ignores the braces of an `if` or a loop."
5 = "The name stays tied to the same object."
6 = "`freeze` is shallow: an object inside the frozen one still changes."
```

```panel
kind = "table"
title = "Three ways to bind"
header = ["Word", "Assign again?", "Scope"]
rows = [
  ["`const`", "no", "the block"],
  ["`let`", "yes", "the block"],
  ["`var`", "yes", "the whole function"],
]
```

## values.js

```javascript
const bag = ["map"];
bag.push("key");
console.log(bag);
const hero = { name: "Ada", lives: 3 };
hero.lives = hero.lives - 1;
console.log(hero);
let coins = 5;
coins = coins + 1;
console.log(coins);
if (coins > 0) {
  var seen = "var leaks";
  let kept = "let stays";
}
console.log(seen);
console.log(typeof kept);
```

```output
[ 'map', 'key' ]
{ name: 'Ada', lives: 2 }
6
var leaks
undefined
```

```notes
2 = "`bag` is a `const`, and it still grew. The name was not reassigned."
5 = "The same for the object: one property changed, the name did not move."
11 = "`var` escapes the braces of the `if`."
12 = "`let` stays inside them."
```

## reassign.js

```javascript
const limit = 10;
console.log("limit:", limit);
limit = 20;
console.log("never printed");
```

```output
limit: 10
reassign.js:3
limit = 20;
      ^

TypeError: Assignment to constant variable.
    at reassign.js:3:7
    at #evaluateSync (node:internal/modules/esm/module_job:702:24)
    at ModuleJobSync.runSync (node:internal/modules/esm/module_job:717:43)

Node.js v26.15.0
```

```notes
3 = "A new assignment to a `const` name is refused."
```

## trap-const.js

{{quiz:c2-trap-1}}

## incident-config.log

{{quiz:c2-incident-1}}

# Reading errors

- An uncaught error prints file, line, caret, then the error.
- The first error line has the type and the message.
- A `SyntaxError` shows up before any line runs.

## ideia.md

```md
# Reading errors
- An uncaught error prints the file and line, the code with a caret, then `Type: message` and the stack.
- The stack lists frames from the most recent call down to Node's own. The last line says which Node ran it.
- Read the first error line, then the first frame in your own file.
- `ReferenceError` is the error for a name that was never declared. It only shows when the line runs.
- A `SyntaxError` comes from reading the file, so no line runs, not even the first `console.log`.
- See it in Lambdaria: `tools/atlas/leak-check.mjs` writes its own failures with `console.error`. See Node.js docs, "Errors".
```

```notes
2 = "File, line, the code, and a caret under the place."
3 = "The most recent call comes first. Frames inside `node:internal` are Node's."
5 = "A wrong name sleeps until its line runs."
```

## crash.js

```javascript
function cartTotal(prices) {
  let total = 0;
  for (const price of prices) {
    total = total + price;
  }
  return totl;
}

console.log("begin");
console.log(cartTotal([10, 20]));
```

```output
begin
crash.js:6
  return totl;
  ^

ReferenceError: totl is not defined
    at cartTotal (crash.js:6:3)
    at crash.js:10:13
    at #evaluateSync (node:internal/modules/esm/module_job:702:24)

Node.js v26.15.0
```

```notes
6 = "The wrong name. `total` was declared, `totl` never was."
9 = "This printed: the file started running. The error came later, when `cartTotal` was called."
```

## syntax.js

```javascript
const lives = 3;
if (lives > 0 {
  console.log("alive");
}
```

```output
syntax.js:2
if (lives > 0 {
              ^

SyntaxError: Unexpected token '{'
    at compileSourceTextModule (node:internal/modules/esm/utils:356:16)
    at ModuleLoader.moduleStrategy (node:internal/modules/esm/translators:94:18)
    at #translate (node:internal/modules/esm/loader:480:20)

Node.js v26.15.0
```

```notes
2 = "The closing parenthesis is missing. Node notices at the next token, where the caret is."
```

## incident-first-line.log

{{quiz:c3-incident-1}}

# Texts and exit

- Backticks make a template literal: `${...}` puts values in text.
- `console.error` writes to stderr.
- `process.exitCode` sets the exit code. `process.exit` stops now.

## ideia.md

```md
# Texts and exit
- A template literal uses backticks: `Hi, ${name}`. Inside `${}` goes any expression.
- Quotes, single or double, do not interpolate: `${name}` stays as typed.
- A template literal can span several lines, and the line breaks stay in the text.
- `console.error` writes to stderr, the error channel. `console.log` uses stdout.
- `>` and `|` carry only stdout. stderr still reaches the terminal.
- `process.exitCode = 1` sets the exit code and lets the program finish. `process.exit(1)` ends it right there.
- Exit code 0 means success. Anything else means failure.
- See it in Lambdaria: `tools/atlas/leak-check.mjs` exits with 2 for wrong usage and 1 when it finds a leak. See Node.js docs, "Process" and MDN, "Template literals".
```

```notes
2 = "The expression runs, and its value becomes text."
```

## texts.js

```javascript
const name = "Ada";
const items = ["map", "key"];
const price = 9.5;
console.log(`Hello, ${name}!`);
console.log(`${name} carries ${items.length} items`);
console.log(`price: ${price.toFixed(2)}`);
const card = `Name: ${name}
Items: ${items.join(", ")}`;
console.log(card);
console.error("warning: low light");
```

```output
Hello, Ada!
Ada carries 2 items
price: 9.50
Name: Ada
Items: map, key
```

```notes
5 = "A property read runs inside `${}`."
6 = "`toFixed(2)` asks for two decimal places, even for 9.5."
7 = "This string has two lines, because of the break inside the backticks."
10 = "This goes to stderr, so it does not show in the output above."
```

## exit.js

```javascript
process.on("exit", (code) => {
  console.log("cleanup, code", code);
});
console.log("one");
process.exit(0);
console.log("two");
```

```output
one
cleanup, code 0
```

```notes
1 = "A handler for the `exit` event runs when the process is about to end."
5 = "`process.exit` ends the program here. Line 6 never runs."
```

## trap-quotes.js

{{quiz:c4-trap-1}}

## incident-stdout.log

{{quiz:c4-incident-1}}

# Extra: modules

- `import` and `export` are the ES module syntax.
- `node:` marks Node's built-in modules.
- CommonJS, with `require`, came first.

## ideia.md

```md
# Modules
- A file is a module. `export` offers a name, and `import` brings it in.
- `import { basename } from "node:path"` loads a built-in. The `node:` prefix says it is Node's, not a package.
- `import.meta.url` is the address of the current file, as a `file://` URL.
- `fileURLToPath` turns that URL into an ordinary path.
- CommonJS was the first module system: `require` and `module.exports`. A `.js` file is CommonJS by default unless the package says `"type": "module"`; the `.cjs` extension always forces CommonJS.
- In an ES module, `require` and `module` do not exist. `createRequire` makes a `require` when old code is needed.
- Whoever runs a script, such as cron or a CI job, reads its exit code. Keep it honest.
- See it in Lambdaria: `tools/atlas/leak-check.mjs` is an ES module, in a `.mjs` file, that imports from `node:child_process`, `node:fs` and `node:path`. See Node.js docs, "Modules: ECMAScript modules".
```

```notes
3 = "No package to install: built-ins come with Node."
4 = "A URL, not a path. Convert it when a function asks for a path."
7 = "Both systems still meet in real projects."
```

```panel
kind = "flow"
title = "From import to value"
steps = ["`import` line", "Node finds the module", "the file runs once", "the names are available"]
```

## modules.js

```javascript
import { basename } from "node:path";
import { fileURLToPath } from "node:url";

const file = fileURLToPath(import.meta.url);
console.log(basename(file));
console.log(import.meta.url.startsWith("file://"));
```

```output
modules.js
true
```

```notes
1 = "A built-in, loaded with the `node:` prefix."
4 = "From the address of this file to a path."
5 = "`basename` keeps only the file name."
```

## commonjs.js

```javascript
import { createRequire } from "node:module";

console.log(typeof require, typeof module);
const load = createRequire(import.meta.url);
const os = load("node:os");
console.log(typeof os.EOL);
```

```output
undefined undefined
string
```

```notes
3 = "In an ES module, neither name exists."
4 = "`createRequire` builds a `require` tied to this file."
```

## incident-code.log

{{quiz:c5-incident-1}}
