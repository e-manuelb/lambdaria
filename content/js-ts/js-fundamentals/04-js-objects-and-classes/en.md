+++
title = "Objects, prototypes and classes"
npc = "Master Zacarias Cadeia"
hello = [
  "Welcome to the registry, newcomer. Everything that walks into Lambdaria gets a card, and a card is an object.",
  "Today you learn to write the cards, to follow the chain of who inherits from whom, to lock a field for real, and to survive the trip through JSON.",
]
after = "Well filed. A default is for what is missing, a # field is a locked one, and JSON only carries plain data."

[techniques.defaults-only-for-undefined]
name = "Defaults only fill in undefined"
desc = "A default in destructuring or in a parameter applies only when the value is `undefined`. A `null`, a `0` or an empty string is kept as it is, so check for `null` yourself when it can arrive."

[techniques.hash-private-not-underscore]
name = "`#` fields, not a `_` habit"
desc = "A name that starts with `_` is only a request. Anyone can read it and write it. A field that starts with `#` can be touched only by code inside the class, so the class rules are the only door."

[techniques.revive-types-after-json-parse]
name = "Revive the types after `JSON.parse`"
desc = "JSON carries text, numbers, booleans, `null`, arrays and plain objects. A `Date` comes back as a string, and a `Map` or a method is lost. Rebuild the types in a reviver, or give the class a `toJSON`."
+++

# Object literals and destructuring

- An object literal is a bag of named properties.
- Shorthand and computed keys shorten the writing.
- Destructuring reads many properties at once, with defaults.

## ideia.md

```md
# Object literals and destructuring
- An object literal `{ a: 1 }` is a set of named properties, the most common shape of data in JavaScript.
- Shorthand: `{ name, hp }` means `{ name: name, hp: hp }`, and `describe() { ... }` writes a method.
- A computed key `{ [slot]: "staff" }` takes the property name from the value of `slot`. Without the brackets, `slot` would be the name itself.
- `"hp" in obj` tells whether a property exists. A missing property reads as `undefined`, with no error.
- Destructuring `const { hp, name } = hero` reads several properties at once. `{ hp: life }` renames, and `{ ui: { lang } }` goes inside a nested object.
- A default `{ size = 12 }` applies only when the value is `undefined`. A `null`, a `0` and an empty string are kept.
- A parameter can be destructured too, and `= {}` after it lets the caller pass nothing.
- See the MDN guide "Working with objects".
```

```notes
3 = "The property name is also the name of the variable."
4 = "The brackets turn a value into a property name."
7 = "A default fills a hole. It does not replace a value that is there."
```

## hero.js

```javascript
const name = "Ila";
const hp = 30;
const slot = "weapon";

const hero = {
  name,
  hp,
  [slot]: "staff",
  describe() {
    return `${this.name} has ${this.hp} hp`;
  },
};

console.log(hero);
console.log(hero.describe());
console.log(Object.keys(hero));
console.log("hp" in hero, hero.armor);
```

```output
{
  name: 'Ila',
  hp: 30,
  weapon: 'staff',
  describe: [Function: describe]
}
Ila has 30 hp
[ 'name', 'hp', 'weapon', 'describe' ]
true undefined
```

```notes
6 = "Shorthand: the property takes the name and the value of the variable."
8 = "The property is called `weapon`, the value that `slot` holds."
9 = "A method written inside the literal."
17 = "A property that does not exist is `undefined`, not an error."
```

## patterns.js

```javascript
const saved = { volume: 0, theme: undefined, mute: null, ui: { lang: "pt" } };

const { volume = 5, theme = "dark", mute = false, lang = "en" } = saved;
console.log(volume, theme, mute, lang);

const { ui: { lang: uiLang = "en", size = 12 } } = saved;
console.log(uiLang, size);

function open({ width = 80, height = 24 } = {}) {
  return `${width}x${height}`;
}
console.log(open({ width: 120 }), open());
```

```output
0 dark null en
pt 12
120x24 80x24
```

```notes
3 = "`volume` keeps its 0 and `mute` keeps its null. Only `theme` and `lang` are filled in."
6 = "Go into `ui`, rename `lang` to `uiLang` and give `size` a default, in one line."
9 = "Defaults for each field, and `= {}` for a call with no argument at all."
```

## pattern_incident.log

{{quiz:c1-incident-1}}

# The prototype chain

- Every object points to a prototype.
- A missing property is looked up along the chain.
- Writing always happens on the object itself.

## ideia.md

```md
# The prototype chain
- Every object has a prototype, another object it falls back on. `Object.getPrototypeOf(obj)` returns it.
- `obj.x` looks for `x` in `obj`, then in its prototype, then in the prototype's prototype, until it reaches `null`.
- `Object.create(parent)` makes a new object whose prototype is `parent`.
- Properties on the object itself are its own. `Object.hasOwn(obj, "x")` tells whether `x` is own, and `Object.keys` lists only own ones.
- `for...in` also visits inherited properties that can be listed.
- Assigning `obj.x = 1` always writes on `obj`. It hides an inherited `x` and does not touch the prototype.
- A change in the prototype shows at once in everything that inherits from it. Mutating an inherited array or object changes the shared one.
- Arrays, functions and plain objects get their methods from `Array.prototype`, `Function.prototype` and `Object.prototype`.
- See the MDN guide "Inheritance and the prototype chain".
```

```notes
4 = "A new object that inherits from `parent`."
5 = "`hasOwn` ignores the chain."
6 = "That is why `for...in` often needs an own-property check."
7 = "Writing never goes up the chain."
```

## chain.js

```javascript
const animal = {
  eats: true,
  describe() {
    return `eats: ${this.eats}`;
  },
};

const dog = Object.create(animal);
dog.barks = true;

console.log(Object.getPrototypeOf(dog) === animal);
console.log(dog.eats, Object.hasOwn(dog, "eats"), Object.hasOwn(dog, "barks"));
console.log(Object.keys(dog));
for (const key in dog) {
  console.log("in:", key);
}
console.log(dog.describe());
console.log(Object.getPrototypeOf(animal) === Object.prototype);
console.log(Object.getPrototypeOf(Object.prototype));
```

```output
true
true false true
[ 'barks' ]
in: barks
in: eats
in: describe
eats: true
true
null
```

```notes
8 = "`dog` starts empty and inherits from `animal`."
12 = "`dog.eats` is found on the prototype, so it is not an own property."
13 = "`Object.keys` lists own properties only."
14 = "`for...in` also walks what is inherited."
19 = "The chain ends in `null`."
```

## shadow.js

```javascript
const base = { sound: "..." };
const cat = Object.create(base);
cat.sound = "meow";
console.log(cat.sound, base.sound);
delete cat.sound;
console.log(cat.sound);
base.sound = "hiss";
console.log(cat.sound);
console.log(Object.getPrototypeOf([]) === Array.prototype);
console.log(typeof Object.getPrototypeOf([]).map);
console.log(Object.getPrototypeOf(Array.prototype) === Object.prototype);
```

```output
meow ...
...
hiss
true
function
true
```

```notes
3 = "The write creates an own property on `cat`. `base` is untouched."
5 = "Deleting the own property uncovers the inherited one again."
7 = "`cat` sees the change at once: it still reads from `base`."
9 = "Every array inherits from `Array.prototype`, where `map` lives."
```

# Classes

- `class` is a neat way to write constructors and prototypes.
- `#` fields are private, `static` belongs to the class.
- `extends` and `super` reuse a parent.

## ideia.md

```md
# Classes
- `class Name { ... }` has a `constructor`, which runs on `new Name(...)`, and methods, which go on the prototype.
- A field starting with `#` is private: it must be declared in the class body, and only code inside the class can read or write it. Outside, even the syntax is refused.
- An underscore, as in `_gold`, is just a naming habit: the field is public and anyone can change it.
- `static` members belong to the class, not to its instances: `Name.count`, `Name.make()`.
- `get gold() { ... }` runs when `obj.gold` is read. With no setter, an assignment throws a `TypeError`.
- `class Raft extends Boat` links `Raft` to `Boat` through the prototype chain.
- In a subclass constructor, call `super(...)` before using `this`. Inside a method, `super.name()` calls the parent's version.
- Compare: in Lambdaria's Rust, `MasterId` in `crates/shared/src/content.rs` keeps its field private, so the only way to build one is `MasterId::new`, which checks the text. There the compiler enforces what `#` enforces here.
- See the MDN guides "Classes" and "Private properties".
```

```notes
3 = "A private name is not a property: it cannot be listed, and a typo is an error."
4 = "The underscore asks, the `#` forbids."
6 = "A getter reads like a property. With no setter it is read only."
8 = "Forgetting `super` first is a `ReferenceError`."
```

## vault.js

```javascript
class Vault {
  #gold;
  static opened = 0;

  constructor(gold) {
    this.#gold = gold;
  }

  get gold() {
    return this.#gold;
  }

  withdraw(amount) {
    if (amount > this.#gold) {
      throw new RangeError("not enough gold");
    }
    this.#gold -= amount;
    Vault.opened += 1;
    return this;
  }

  static fromCoins(coins) {
    return new Vault(coins * 10);
  }
}

const vault = Vault.fromCoins(5);
vault.withdraw(20).withdraw(5);
console.log(vault.gold, Vault.opened);
console.log(Object.keys(vault), vault.gold);
vault.gold = 1000;
```

```output
25 2
[] 25
vault.js:31
vault.gold = 1000;
           ^

TypeError: Cannot set property gold of #<Vault> which has only a getter
    at vault.js:31:12

Node.js v26.15.0
```

```notes
2 = "A private field is declared in the body, with `#`."
3 = "`static`: one value for the class, read as `Vault.opened`."
6 = "Only code inside the class can touch `#gold`."
9 = "A getter is read like a property, with no parentheses."
14 = "Rules live in one place, so nothing can skip them."
19 = "Returning `this` lets calls chain."
22 = "A static method is called on the class and may build instances."
30 = "A private field is not a property, so `Object.keys` shows nothing."
31 = "No setter, so the assignment throws and the program stops."
```

## boats.js

```javascript
class Boat {
  constructor(name, seats) {
    this.name = name;
    this.seats = seats;
  }

  describe() {
    return `${this.name} seats ${this.seats}`;
  }
}

class Raft extends Boat {
  constructor(name) {
    super(name, 2);
    this.planks = 6;
  }

  describe() {
    return `${super.describe()} on ${this.planks} planks`;
  }
}

const raft = new Raft("Pip");
console.log(raft.describe());
console.log(Object.getPrototypeOf(Raft) === Boat);
console.log(Object.getPrototypeOf(Raft.prototype) === Boat.prototype);
console.log(raft instanceof Boat, typeof Boat);
```

```output
Pip seats 2 on 6 planks
true
true
true function
```

```notes
12 = "`extends` links `Raft` to `Boat`."
14 = "The parent constructor runs first and sets `name` and `seats`."
19 = "`super.describe()` is the parent's version of the method."
25 = "Two chains, one for the class and one for its instances."
27 = "`instanceof` follows the chain. And a class is a function."
```

## private_trap.js

{{quiz:c3-trap-1}}

# JSON in and out

- `JSON.stringify` makes text, `JSON.parse` reads it back.
- Only plain data survives the trip.
- A reviver and `toJSON` rebuild the rest.

## ideia.md

```md
# JSON in and out
- `JSON.stringify(value)` makes text, and `JSON.parse(text)` reads it back.
- JSON holds strings, numbers, `true`, `false`, `null`, arrays and plain objects. Nothing else.
- In an object, an `undefined` property or a method is left out. In an array it becomes `null`.
- A `Date` becomes ISO text and stays a string after `JSON.parse`. A `Map` and a `Set` become `{}`, and `NaN` becomes `null`.
- `JSON.parse` always builds plain objects: no class, no prototype methods.
- A reviver, the second argument of `JSON.parse`, runs for each key and returns the value to keep: rebuild a `Date` there.
- `toJSON()` on an object tells `JSON.stringify` what to write for it.
- Invalid text throws a `SyntaxError`. A third argument such as `2` indents the text.
- See the MDN reference "JSON".
```

```notes
3 = "Anything outside this list is changed or lost."
4 = "No error, no warning: the data is simply gone."
6 = "The reviver is where types are rebuilt."
7 = "The class decides what its text looks like."
```

## roundtrip.js

```javascript
const quest = {
  title: "Find the key",
  due: new Date("2026-12-24T18:00:00Z"),
  tags: new Set(["easy"]),
  steps: new Map([["a", 1]]),
  reward: undefined,
  score: NaN,
  report() {
    return this.title;
  },
};

const text = JSON.stringify(quest);
console.log(text);
const back = JSON.parse(text);
console.log(typeof back.due, back.report);
```

```output
{"title":"Find the key","due":"2026-12-24T18:00:00.000Z","tags":{},"steps":{},"score":null}
string undefined
```

```notes
3 = "A `Date` is written as ISO text."
4 = "A `Set` becomes `{}`: its items are not properties."
5 = "A `Map` is the same."
6 = "`reward` is left out."
7 = "`NaN` has no JSON form, so it is written as `null`."
16 = "A string, not a `Date`, and the method is gone."
```

## reviver.js

```javascript
const text = '{"name":"Ila","joined":"2026-03-05T08:00:00.000Z","level":4}';
const player = JSON.parse(text, (key, value) => {
  if (key === "joined") {
    return new Date(value);
  }
  return value;
});
console.log(player.joined instanceof Date, player.joined.getUTCFullYear());

class Coin {
  constructor(value) {
    this.value = value;
  }

  toJSON() {
    return { kind: "coin", value: this.value };
  }
}

console.log(JSON.stringify({ purse: [new Coin(3)] }, null, 2));

try {
  JSON.parse("{bad");
} catch (error) {
  console.log(error.name);
}
```

```output
true 2026
{
  "purse": [
    {
      "kind": "coin",
      "value": 3
    }
  ]
}
SyntaxError
```

```notes
2 = "The reviver gets every key and value, and returns what to keep."
4 = "The text becomes a real `Date` again."
15 = "`stringify` calls `toJSON` and writes what it returns."
20 = "`null, 2`: no filter, two spaces of indent."
```

## date_incident.log

{{quiz:c4-incident-1}}

## map_incident.log

{{quiz:c4-incident-2}}

# Extra: named and default exports

- `export const` and `export function` are named exports.
- `export default` is one unnamed value per file.
- A named import must match the name, so mistakes show early.

## ideia.md

```md
# Extra: named and default exports
- A named export is written `export const limit = 3;`, and imported as `import { limit } from "./file.js"`.
- A default export, `export default class Treasure {}`, is one value per file. The importer picks any name for it: `import Chest from "./file.js"`.
- `import { double as twice }` renames a named import for this file only.
- A named import must match the exported name. A wrong name stops the program when the module loads, before any code runs.
- A default import compiles with any name, so a typo goes unnoticed and the same thing gets different names in different files.
- Named exports are easier to find with a search and to rename with an editor, since every file uses the same name.
- `import * as ns from "./file.js"` gathers all exports in one object, and `default` is one of its keys.
- See the MDN reference "export" and the Node.js docs "Modules: ECMAScript modules".
```

```notes
3 = "The name is up to the importer, and there is only one per file."
5 = "A wrong name fails early and loudly."
6 = "With a default, each file can invent its own name."
```

## exports.js

```javascript
import * as me from "./exports.js";
import Chest, { double as twice } from "./exports.js";
import path, { join } from "node:path";

export const limit = 3;

export function double(n) {
  return n * 2;
}

export default class Treasure {}

console.log(Object.keys(me));
console.log(Chest === me.default, Chest.name, twice(limit));
console.log(join("a", "b"), path.join === join);
```

```output
[ 'default', 'double', 'limit' ]
true Treasure 6
a/b true
```

```notes
1 = "A module can import itself, which lets one file show its own exports."
2 = "`Chest` is the default export under another name, and `double` is renamed with `as`."
3 = "`node:path` offers a default export and named ones."
11 = "At most one default export per file."
13 = "The namespace lists the named exports and the key `default`."
```

## rename.js

```javascript
import Anything from "node:path";
console.log(Anything.sep);

import { jion } from "node:path";
console.log(jion("a", "b"));
```

```output
rename.js:4
import { jion } from "node:path";
         ^^^^
SyntaxError: The requested module 'node:path' does not provide an export named 'jion'
    at ModuleJobSync.instantiateSync (node:internal/modules/esm/module_job:635:19)
    at node:internal/modules/esm/loader:375:11
    at TracingChannel.traceSync (node:diagnostics_channel:557:14)
    at ModuleLoader.importForEntryPoint (node:internal/modules/esm/loader:372:21)
    at Module.executeUserEntryPoint [as runMain] (node:internal/modules/run_main:184:34)
    at node:internal/main/run_main_module:33:47

Node.js v26.15.0
```

```notes
1 = "Any name works for a default import, so a typo would not be caught."
4 = "The wrong named import fails at load time, before line 2 runs."
```
