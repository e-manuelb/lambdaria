+++
title = "Values and control flow"
npc = "Master Nilo Cambraia"
hello = [
  "Come in. JavaScript will gladly compare a number with a string and call them equal, and it will not warn you.",
  "Let's look at the values, how they are compared, and the turns a program takes, with the traps in each.",
]
after = "Well done. In this language, say exactly what you mean, and check what you got."

[techniques.strict-equality-by-default]
name = "`===` by default, `==` almost never"
desc = "`==` converts its operands first, so `0 == \"\"` is true. `===` does not convert. `NaN` is not equal to itself, so test it with `Number.isNaN`."

[techniques.nullish-for-defaults]
name = "`??` for defaults, not `||`"
desc = "`a || b` replaces every falsy `a`, a valid `0` or `\"\"` too. `a ?? b` replaces only `null` and `undefined`, and `?.` reads a path that may be missing."

[techniques.cents-and-bigint-for-exact-numbers]
name = "Whole cents and `bigint` for exact numbers"
desc = "A `number` is a binary float: `0.1 + 0.2` drifts, and whole numbers above 2 ** 53 collapse. Keep money in whole cents and big ids as `bigint` or as text."
+++

# Primitive types and typeof

- JavaScript has seven primitive types, and everything else is an object.
- `typeof` names the type, with one famous mistake: `null`.

## ideia.md

```md
# Primitive types and `typeof`
- JavaScript has seven primitive types: `string`, `number`, `bigint`, `boolean`, `undefined`, `symbol` and `null`. All the rest are objects.
- A primitive is a plain value and cannot be changed. `toUpperCase()` returns a new string and leaves the old one as it was.
- `typeof` gives the type name as a string: `"string"`, `"number"`, `"bigint"`, `"boolean"`, `"undefined"`, `"symbol"`, `"function"` or `"object"`.
- `typeof null` is `"object"`. It is an old mistake kept for compatibility. Test for null with `=== null`.
- Arrays are objects too, so `typeof []` is `"object"`. Ask `Array.isArray(value)` instead.
- `new String("x")` makes a wrapper object, not a string. Write plain literals.
- See MDN, "JavaScript data types and data structures".
```

```notes
2 = "Seven primitives. A function reports its own name, `function`."
5 = "The check that surprises: `null` is not an object."
6 = "`typeof` cannot tell an array from a plain object."
```

## types.js

```javascript
console.log(typeof "text", typeof 42, typeof 10n, typeof true);
console.log(typeof undefined, typeof Symbol("id"));
console.log(typeof null, typeof {}, typeof [], typeof (() => 1));
console.log(Array.isArray([]), Array.isArray({}));
```

```output
string number bigint boolean
undefined symbol
object object object function
true false
```

```notes
1 = "Four primitives. The `n` suffix makes a `bigint`."
3 = "`null` says `object`: the old mistake."
4 = "`Array.isArray` tells an array from a plain object."
```

## strings.js

```javascript
const word = "node";
console.log(word.toUpperCase(), word);
try {
  word[0] = "N";
} catch (error) {
  console.log(error.name + ": " + error.message);
}
const boxed = new String("node");
console.log(typeof word, typeof boxed);
```

```output
NODE node
TypeError: Cannot assign to read only property '0' of string 'node'
string object
```

```notes
2 = "`toUpperCase()` makes a new string. The original stays."
4 = "A string cannot be edited in place. A module runs in strict mode, so this throws."
8 = "A wrapper object, not a string."
9 = "`typeof` tells them apart."
```

# Numbers: number and bigint

- A `number` is a binary float, so decimals drift.
- `bigint` is exact.

## ideia.md

```md
# Numbers: `number` and `bigint`
- A `number` is a 64-bit binary float, for whole numbers and fractions alike. There is no integer type.
- Only fractions built from powers of two, such as 0.5, are exact. `0.1` is stored as the nearest binary value, so `0.1 + 0.2` is `0.30000000000000004`.
- Do not compare floats with `===`. Compare the gap with `Number.EPSILON`, or keep money in whole cents and divide at the end.
- Whole numbers are exact up to `Number.MAX_SAFE_INTEGER`, 2 ** 53 - 1. Above it, neighbors collapse. `Number.isSafeInteger` and `Number.isInteger` check a value.
- `JSON.parse` reads every number as a `number`, so an id above 2 ** 53 is rounded before your code sees it. Send big ids as text.
- A `bigint` holds a whole number of any size, written `10n`. It does not mix with `number`: `1n + 1` throws a `TypeError`. Convert on purpose with `BigInt(x)` or `Number(x)`. `7n / 2n` is `3n`: no fractions.
- See MDN, "Number" and "BigInt".
```

```notes
3 = "The error is in the stored value, not in the addition."
5 = "Above the limit, a whole number is not safe."
```

## floats.js

```javascript
console.log(0.1 + 0.2);
console.log(0.1 + 0.2 === 0.3);
console.log(Math.abs(0.1 + 0.2 - 0.3) < Number.EPSILON);
console.log(Number.MAX_SAFE_INTEGER);
console.log(Number.MAX_SAFE_INTEGER + 1, Number.MAX_SAFE_INTEGER + 2);
const price = 4.35;
console.log(price * 100, Math.round(price * 100));
```

```output
0.30000000000000004
false
true
9007199254740991
9007199254740992 9007199254740992
434.99999999999994 435
```

```notes
1 = "The sum is a hair above 0.3."
3 = "Compare the gap, not the two values."
5 = "Past the safe limit, two different sums land on the same number."
6 = "A price held as a float."
7 = "The product is a hair under 435. Rounding gives whole cents."
```

## bigint.js

```javascript
const big = 2n ** 64n;
console.log(big, typeof big);
console.log(BigInt(Number.MAX_SAFE_INTEGER) + 2n);
try {
  console.log(big + 1);
} catch (error) {
  console.log(error.name + ": " + error.message);
}
console.log(Number(big), 7n / 2n);
```

```output
18446744073709551616n bigint
9007199254740993n
TypeError: Cannot mix BigInt and other types, use explicit conversions
18446744073709552000 3n
```

```notes
1 = "The `n` suffix makes a `bigint`."
5 = "Mixing `bigint` and `number` is refused."
9 = "Back to `number` rounds."
```

## incidente-id.log

{{quiz:c2-incident-1}}

## incidente-total.log

{{quiz:c2-incident-2}}

# Equality, NaN and truthiness

- `==` converts, `===` does not, and `NaN` equals nothing.
- In an `if`, every value is truthy or falsy.

## ideia.md

```md
# Equality, `NaN` and truthiness
- `===` compares without converting. `==` converts the operands first, so `"5" == 5` and `0 == ""` are true. Use `===` by default.
- `NaN` is what failed math gives, such as `Number("abc")`. It is the only value not equal to itself, so `x === NaN` is always false. Use `Number.isNaN(x)`.
- `Object.is` is `===` with two differences: `Object.is(NaN, NaN)` is true and `Object.is(0, -0)` is false.
- Objects and arrays are compared by identity: two separate `{ id: 1 }` are not `===`, whatever they hold.
- In an `if`, every value is truthy or falsy. The falsy ones are `false`, `0`, `-0`, `0n`, `""`, `null`, `undefined` and `NaN`. All the rest are truthy, even `"0"`, `"false"`, `[]` and `{}`.
- Truthiness answers "is there something", not "is it valid". Say what you mean: compare, or test the type.
- See MDN, "Equality comparisons and sameness".
```

```notes
2 = "`==` is a conversion table to remember, or avoid."
3 = "`Number.isNaN` is the test that works."
6 = "A string with text is truthy, whatever it says."
```

## equality.js

```javascript
console.log("5" == 5, 0 == "", null == undefined, null == 0);
console.log("5" === 5, 0 === "", null === undefined);
console.log(NaN === NaN, Number.isNaN(NaN), Number.isNaN("abc"));
console.log(Object.is(NaN, NaN), Object.is(0, -0), 0 === -0);
```

```output
true true true false
false false false
false true false
true false true
```

```notes
1 = "`==` converts before comparing."
2 = "`===` does not convert: different types are different."
3 = "`NaN` is not equal to itself."
4 = "`Object.is` fixes `NaN` and the sign of zero."
```

## truthy.js

```javascript
const cases = [
  [0, "zero"],
  ["", "empty string"],
  ["0", "text zero"],
  [[], "empty array"],
  [{}, "empty object"],
  [NaN, "NaN"],
  [0n, "bigint zero"],
];
for (const pair of cases) {
  console.log(pair[1] + ": " + (pair[0] ? "truthy" : "falsy"));
}
```

```output
zero: falsy
empty string: falsy
text zero: truthy
empty array: truthy
empty object: truthy
NaN: falsy
bigint zero: falsy
```

```notes
4 = "Text with a zero in it is text."
5 = "An empty array is truthy."
6 = "So is an empty object."
11 = "The `if`-style test, written as a ternary."
```

## incidente-ambiente.log

{{quiz:c3-incident-1}}

## armadilha-total.js

{{quiz:c3-trap-1}}

# Missing values, switch and loops

- `null` and `undefined` both mean missing, and `??` knows only them.
- `switch` falls through, and `for...in` walks keys.

## ideia.md

```md
# Missing values, `switch` and loops
- `undefined` means "never set": a missing property, a parameter not passed. `null` means "set to nothing" on purpose.
- `a ?? b` gives `b` only when `a` is `null` or `undefined`. `a || b` gives `b` for any falsy `a`, so it replaces a valid `0` or `""`.
- Use `??` for defaults. Use `||` only when every falsy value means "missing".
- `a?.b` stops at `null` or `undefined` and gives `undefined` instead of throwing. It works as `a?.[key]` too.
- `switch` compares with `===` and falls through to the next case unless you `break` or `return`. A `default` catches the rest.
- `for (const x of list)` walks the values of an array or a string. `for (const k in obj)` walks the enumerable keys of an object, as strings.
- Do not use `for...in` on an array: it gives the indexes as strings, plus any extra property.
- See MDN, "Nullish coalescing operator (??)" and "Optional chaining (?.)".
```

```notes
3 = "`||` and `??` differ only for falsy values that are not missing."
5 = "The chain stops at the first missing link."
6 = "A forgotten `break` is a classic bug."
8 = "Use `for...of` for arrays."
```

## missing.js

```javascript
const settings = { retries: 0, name: "", port: null };
console.log(settings.retries || 3, settings.retries ?? 3);
console.log(settings.name || "anon", settings.name ?? "anon");
console.log(settings.port ?? 8080, settings.host ?? "localhost");
console.log(settings.proxy?.url, settings.proxy?.url ?? "none");
console.log(typeof settings.host, settings.host === undefined);
```

```output
3 0
anon
8080 localhost
undefined none
undefined true
```

```notes
2 = "`||` replaces the 0. `??` keeps it."
3 = "The same for the empty string."
4 = "`null` and `undefined` both take the default."
5 = "`?.` stops at the missing proxy."
6 = "A missing property is `undefined`."
```

## flow.js

```javascript
function weight(parcel) {
  let total = 1;
  switch (parcel) {
    case "box":
      total += 4;
    case "bag":
      total += 2;
      break;
    default:
      total = 0;
  }
  return total;
}
console.log(weight("box"), weight("bag"), weight("sack"));
const letters = ["a", "b"];
letters.tag = "x";
for (const item of letters) console.log(item);
for (const key in letters) console.log(key, typeof key);
```

```output
7 3 0
a
b
0 string
1 string
tag string
```

```notes
5 = "No `break`: this case falls into the next one."
8 = "`break` ends the fall-through."
14 = "A box gets both additions."
16 = "An extra property on the array."
17 = "`of` walks the values."
18 = "`in` walks the keys, as strings, extra property included."
```

## incidente-plano.log

{{quiz:c4-incident-1}}

## armadilha-volume.js

{{quiz:c4-trap-1}}

# Extra: strings are UTF-16

- `length` counts 16-bit code units, not what a reader sees.
- `Intl` formats for a locale, and you should name it.

## ideia.md

```md
# Extra: strings are UTF-16
- A string is a sequence of UTF-16 code units, 16 bits each. `length` counts code units, not what a reader sees.
- A character above U+FFFF, such as an emoji, takes two units, so its `length` is 2. `Array.from(text)` and `for...of` walk whole code points.
- `text.codePointAt(0)` gives the code point of the first character. `"\u{1F680}"` is the escape for U+1F680.
- An accented letter can be one code point (`"\u00e9"`) or two (`"e\u0301"`). They look alike but are not `===`.
- `Intl` formats numbers and dates for a locale. Pass one explicitly, such as `"en-US"` or `"pt-BR"`. Without it, the result follows the machine that runs the code.
- See MDN, "Intl" and "String".
```

```notes
3 = "Two code units make one emoji."
6 = "Name the locale, or the output moves with the machine."
```

## utf16.js

```javascript
const rocket = "\u{1F680}";
console.log(rocket.length, Array.from(rocket).length, rocket.codePointAt(0));
console.log(rocket.codePointAt(0).toString(16));
console.log("caf\u00e9".length, "cafe\u0301".length);
console.log("caf\u00e9" === "cafe\u0301");
```

```output
2 1 128640
1f680
4 5
false
```

```notes
2 = "Two code units, one code point."
3 = "The hex form of the code point."
4 = "One code point against two."
5 = "The same look, but not equal."
```

## locale.js

```javascript
const amount = 1234567.891;
console.log(new Intl.NumberFormat("en-US").format(amount));
console.log(new Intl.NumberFormat("de-DE").format(amount));
const money = { style: "currency", currency: "BRL" };
console.log(new Intl.NumberFormat("pt-BR", money).format(amount));
const day = new Intl.DateTimeFormat("en-US", { timeZone: "UTC", dateStyle: "medium" });
console.log(day.format(new Date(0)));
```

```output
1,234,567.891
1.234.567,891
R$ 1.234.567,89
Jan 1, 1970
```

```notes
2 = "A comma for thousands, a dot for decimals."
3 = "The other way around."
5 = "A currency, in the locale of the reader."
7 = "A date, with its time zone named."
```
