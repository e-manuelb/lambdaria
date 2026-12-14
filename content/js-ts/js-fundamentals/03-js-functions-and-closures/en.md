+++
title = "Functions and closures"
npc = "Master Tiago Fechadura"
hello = [
  "Come in and shut the door. A function is a small room with its own air.",
  "Today we learn the three ways to write one, when a name exists, what a function remembers, and who `this` is.",
]
after = "Well done. Give each pass of a loop its own name, keep `this` with an arrow or `bind`, and declare before you use."

[techniques.fresh-binding-per-iteration]
name = "A fresh binding for each pass"
desc = "Declare the loop variable with `let`, so every closure made in the loop keeps its own value. With `var` they all share one name and see its last value."

[techniques.keep-this-with-arrow-or-bind]
name = "Keep `this` with an arrow or `bind`"
desc = "A method pulled out of its object loses `this`. Wrap the call in an arrow function, or use `obj.method.bind(obj)`, before you pass it on."

[techniques.declare-before-use]
name = "Declare before use"
desc = "A `const`, `let` or `class` name cannot be read before its line has run. Put declarations first, and keep start-up code from calling what is not set up yet."
+++

# Three ways to write a function

- A declaration, a function expression and an arrow function all make a function.
- A default fills in a missing argument, and `...rest` collects the extra ones.
- A spread `...list` turns a list into separate arguments.

## idea.md

```md
# Three ways to write a function
- A declaration starts with `function name(...)`. A function expression is a function stored in a name. An arrow function is `(x) => x * 2`.
- A short arrow returns its single expression. With braces you must write `return`.
- A call with too few arguments leaves the missing parameters as `undefined`.
- `function f(x = 5)` uses 5 when `x` is missing or `undefined`. The default runs again on every call.
- `...rest` in the parameters collects the extra arguments into a real array.
- `...list` in a call spreads an array into separate arguments.
- Lambdaria's `tools/dev/chat-bot.mjs` is a JavaScript file with a one-line arrow helper, `pause`.
- See MDN, "Functions" and "Arrow function expressions".
```

```notes
2 = "Three shapes, and the arrow is the shortest."
3 = "Without braces, the value of the expression is the result."
4 = "A missing argument is not an error, just `undefined`."
5 = "A default is not an `||` fallback: it only fills a missing one."
```

## forms.js

```javascript
function area(w, h) {
  return w * h;
}
const perimeter = function (w, h) {
  return 2 * (w + h);
};
const double = (n) => n * 2;
console.log(area(3, 4), perimeter(3, 4), double(5));
console.log(area.name, perimeter.name, double.name);
console.log(area(3));
```

```output
12 14 10
area perimeter double
NaN
```

```notes
1 = "A declaration: the name exists for the whole scope."
4 = "A function expression, stored in a `const`."
7 = "An arrow with no braces returns `n * 2` by itself."
10 = "`h` was never given, so `3 * undefined` is `NaN`, and no error is raised."
```

## params.js

```javascript
function greet(name, greeting = "Hello") {
  return `${greeting}, ${name}`;
}
function total(first, ...rest) {
  let sum = first;
  for (const n of rest) {
    sum += n;
  }
  return sum;
}
const nums = [4, 5, 6];
console.log(greet("Ada"));
console.log(greet("Bo", "Hi"));
console.log(total(1, 2, 3));
console.log(total(...nums));
console.log(Math.max(...nums, 9));
```

```output
Hello, Ada
Hi, Bo
6
15
9
```

```notes
1 = "`greeting` has a default, so the second argument may be left out."
4 = "`rest` is an array holding every argument after `first`."
12 = "The call leaves `greeting` out and gets the default."
15 = "`...nums` spreads the array into three arguments."
```

## incident_defaults.log

{{quiz:c1-incident-1}}

# Hoisting and the dead zone

- A function declaration can be called above its line.
- A `var` name exists early, but holds `undefined` until its line runs.
- A `let` or `const` name cannot be read before its line: that gap is the temporal dead zone.

## idea.md

```md
# Hoisting and the dead zone
- Before running a scope, JavaScript sets up its names. This is called hoisting.
- A function declaration is ready whole, so you may call it above its line.
- A `var` name exists from the start with the value `undefined`, until its line assigns it.
- A `let` or `const` name exists too, but reading it before its line throws a `ReferenceError`. That gap is the temporal dead zone.
- What matters is when the code runs, not where it sits: a function may read a `const` that is declared later, if it is called after that line.
- Prefer `const` and `let`, and declare names at the top of their scope.
- See MDN, "Hoisting" and "let".
```

```notes
2 = "Hoisting is about names being known early, not about code moving."
4 = "`var` gives `undefined`, which hides the mistake."
5 = "`let` and `const` fail loudly instead, which is better."
6 = "The time of the call decides, not the order of the lines."
```

## hoist.js

```javascript
console.log(twice(4));
function twice(n) {
  return n * 2;
}
console.log(typeof later);
var later = 1;
console.log(typeof later);
```

```output
8
undefined
number
```

```notes
1 = "Legal: the declaration below is ready before this line runs."
5 = "`later` exists, but is still `undefined`."
7 = "After the assignment it is a number."
```

## tdz.js

```javascript
function show() {
  console.log(limit);
}
const limit = 3;
show();
console.log(cost);
const cost = 5;
```

```output
3
tdz.js:6
console.log(cost);
            ^

ReferenceError: Cannot access 'cost' before initialization
    at tdz.js:6:13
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
2 = "Fine: `show` runs on line 5, after `limit` is set."
6 = "This read comes before line 7, so it fails with `ReferenceError`."
7 = "This declaration is what makes `cost` unreadable on the line above it."
```

## incident_startup.log

{{quiz:c2-incident-1}}

# Closures

- A function remembers the names around the place where it was written.
- Each call of a factory makes a new set of private names.
- A `let` in a `for` head gives each pass its own name. A `var` does not.

## idea.md

```md
# Closures
- A function keeps access to the names of the scope where it was written, even after that scope has finished. That is a closure.
- A function that builds and returns another function is a factory. Each call of it makes a fresh set of names.
- Those names are private: only the returned function can change them.
- A closure holds the name, not a copy of the value, so it sees later changes.
- `for (let i ...)` makes a new `i` for each pass. `for (var i ...)` makes one `i` for the whole function.
- So closures made in a `var` loop all see the last value. Use `let`.
- See MDN, "Closures".
```

```notes
2 = "`count` is not a global. It lives as long as a function can reach it."
3 = "A new factory call means a new `count`."
5 = "The name is shared, so a later change is visible."
6 = "One shared `i` with `var`: all the closures read it after the loop ends."
```

## counter.js

```javascript
function makeCounter(start) {
  let count = start;
  return () => {
    count += 1;
    return count;
  };
}
const a = makeCounter(0);
const b = makeCounter(10);
console.log(a(), a(), b());
console.log(a());
```

```output
1 2 11
3
```

```notes
2 = "`count` belongs to this call of `makeCounter`."
4 = "The arrow changes `count` after `makeCounter` has returned."
9 = "`b` has its own `count`, which starts at 10."
```

## loops.js

```javascript
const withVar = [];
for (var i = 0; i < 3; i++) {
  withVar.push(() => i);
}
const withLet = [];
for (let j = 0; j < 3; j++) {
  withLet.push(() => j);
}
console.log(withVar[0](), withVar[1](), withVar[2]());
console.log(withLet[0](), withLet[1](), withLet[2]());
```

```output
3 3 3
0 1 2
```

```notes
2 = "One `i` for the whole loop, and it ends at 3."
6 = "A new `j` for each pass."
9 = "All three arrows read the same `i`."
10 = "Each arrow kept its own `j`."
```

## incident_handlers.log

{{quiz:c3-incident-1}}

# What is `this`?

- For `obj.method()`, `this` is `obj`.
- A method pulled out of its object loses it.
- An arrow has no `this` of its own, and `bind` fixes `this` for good.

## idea.md

```md
# What is `this`?
- `this` is decided by how a function is called, not where it is written.
- In `obj.method()`, `this` is the object before the dot.
- `const f = obj.method; f()` has no object before the dot. In a module, `this` is then `undefined`.
- That is what happens when a method is passed as a callback, or stored and called later.
- An arrow function has no `this` of its own. It uses the `this` of the code around it.
- `obj.method.bind(obj)` returns a new function whose `this` is always `obj`.
- Fix a lost `this` with an arrow wrapper or `bind`, not by guessing.
- See MDN, "this".
```

```notes
2 = "The call site decides."
4 = "The dot is gone, so there is no object."
6 = "Use an arrow inside a method to keep the method's `this`."
7 = "`bind` is a new function: the old one is not changed."
```

## arrow_this.js

```javascript
const crew = {
  name: "night crew",
  members: ["Ada", "Bo"],
  list() {
    this.members.forEach((m) => {
      console.log(`${this.name}: ${m}`);
    });
  },
};
crew.list();
const copy = crew.list;
const fixed = copy.bind(crew);
fixed();
```

```output
night crew: Ada
night crew: Bo
night crew: Ada
night crew: Bo
```

```notes
5 = "`forEach` takes a function and calls it once for each item."
6 = "The arrow has no `this` of its own, so it uses the one from `list`."
12 = "`bind` makes a function that always uses `crew`."
13 = "`fixed` works even though it is called without a dot."
```

## detached.js

```javascript
const lamp = {
  label: "lamp",
  describe() {
    return `this is the ${this.label}`;
  },
};
console.log(lamp.describe());
const loose = lamp.describe;
console.log(loose());
```

```output
this is the lamp
detached.js:4
    return `this is the ${this.label}`;
                               ^

TypeError: Cannot read properties of undefined (reading 'label')
    at describe (detached.js:4:32)
    at detached.js:9:13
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
4 = "`this.label` needs `this` to be `lamp`."
8 = "`loose` is the same function with no object before the call."
9 = "The call has no dot, so `this` is `undefined` and reading `label` fails."
```

## callback_trap.js

{{quiz:c4-trap-1}}

## incident_this.log

{{quiz:c4-incident-1}}

# Extra: functions that take and return functions

- A function is a value, so you can pass it and return it.
- A function that takes or returns a function is called higher-order.
- A closure lets the returned function remember its setup.

## idea.md

```md
# Functions that take and return functions
- A function is a value: store it, pass it as an argument, return it.
- A function that takes a function, or returns one, is higher-order.
- Pass a function to say what to do, and let the other function decide when and how often.
- Return a function to fix some choices in advance: `withPrefix("warn")` gives a function that always uses that prefix.
- The returned function remembers the choices through a closure.
- A wrapper such as `once` combines both: it takes a function and returns a new one that guards it.
- `(...args)` and `fn(...args)` pass any number of arguments through unchanged.
- See MDN, "Functions".
```

```notes
4 = "The caller supplies the action. The helper supplies the loop."
5 = "The prefix is set once and kept by the closure."
7 = "The wrapper is the same pattern: take a function, return a function."
8 = "Rest in, spread out: the wrapper does not care how many arguments there are."
```

## helpers.js

```javascript
function withPrefix(prefix) {
  return (msg) => `[${prefix}] ${msg}`;
}
function repeat(times, action) {
  for (let i = 0; i < times; i++) {
    action(i);
  }
}
const warn = withPrefix("warn");
repeat(2, (i) => console.log(warn(`try ${i + 1}`)));
```

```output
[warn] try 1
[warn] try 2
```

```notes
1 = "A factory: it returns a function."
4 = "`repeat` takes a function and decides how many times to call it."
10 = "The arrow is the action. `warn` already knows its prefix."
```

## once.js

```javascript
function once(fn) {
  let done = false;
  let result;
  return (...args) => {
    if (!done) {
      result = fn(...args);
      done = true;
    }
    return result;
  };
}
const init = once((name) => {
  console.log("init", name);
  return name.length;
});
console.log(init("db"));
console.log(init("cache"));
```

```output
init db
2
2
```

```notes
2 = "`done` and `result` are private to the returned function."
4 = "Rest in, spread out: any number of arguments pass through."
5 = "Only the first call runs `fn`."
9 = "Every later call returns the saved result."
17 = "The second call does not print `init`, and it returns the first result."
```
