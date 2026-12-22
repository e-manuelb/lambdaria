+++
title = "npm and packages"
npc = "Master Evandro Fardo"
hello = [
  "Mind the crates. Every one has a label, and I read the label before I open anything.",
  "Today you learn what your project says it needs, which versions you really get and what runs when you unpack it.",
]
after = "Well stowed. Record what you installed, install exactly that, and look before you let a stranger's script run."

[techniques.install-from-the-lockfile]
name = "Install from the lockfile"
desc = "Commit `package-lock.json` and use `npm ci` in CI: every machine gets the same versions, and a mismatch stops the install."

[techniques.bound-every-version-range]
name = "Bound every version range"
desc = "Never depend on `*` or `latest`. A caret, a tilde or an exact version says which changes you accept."

[techniques.block-untrusted-install-scripts]
name = "Block untrusted install scripts"
desc = "A package script runs with your permissions. Install with `--ignore-scripts` and allow only what you have checked."
+++

# What package.json declares

- `dependencies` run in production; `devDependencies` build and test.
- `scripts` names commands.
- `type`, `engines` and `private` change how the project behaves.

## idea.md

```md
# What package.json declares
- `package.json` is the project's declaration: name, version, scripts and what it depends on.
- `dependencies` are needed to run. `devDependencies` only to build and test.
- `npm ci --omit=dev` leaves the second group out of a production install.
- `scripts` gives names to commands: `npm run check` runs the script called `check`.
- `"type": "module"` makes `.js` files ES modules.
- `engines` states which Node versions you support. npm only warns about it unless `engine-strict` is on.
- `"private": true` makes npm refuse to publish the project.
- See the npm docs, "package.json".
```

```notes
3 = "Two lists, two purposes."
6 = "It changes how `.js` is read."
```

## package.json

```json
{
  "name": "bakery-api",
  "private": true,
  "type": "module",
  "engines": { "node": ">=26" },
  "scripts": {
    "check": "tsc --noEmit",
    "test": "node --test"
  },
  "dependencies": { "fastify": "5.12.9" },
  "devDependencies": { "typescript": "6.0.3" }
}
```

```notes
5 = "A statement, not a lock."
10 = "Ships to production."
11 = "Stays on the developer's machine."
```

## lists.ts

```typescript
const manifest = `{
  "name": "bakery-api",
  "dependencies": { "fastify": "5.12.9", "zod": "4.6.7" },
  "devDependencies": { "typescript": "6.0.3" }
}`;

type Manifest = {
  dependencies?: Record<string, string>;
  devDependencies?: Record<string, string>;
};
const { dependencies = {}, devDependencies = {} } = JSON.parse(manifest) as Manifest;
console.log("production:", Object.keys(dependencies).join(", "));
console.log("tools only:", Object.keys(devDependencies).join(", "));
```

```output
production: fastify, zod
tools only: typescript
```

```notes
11 = "Missing lists become empty."
```

## scripts.ts

```typescript
const manifest = `{
  "name": "tide-board",
  "scripts": { "test": "node --test", "check": "tsc", "start": "node main.ts" }
}`;

const { scripts } = JSON.parse(manifest) as { scripts: Record<string, string> };

for (const [name, command] of Object.entries(scripts)) {
  console.log(`npm run ${name} -> ${command}`);
}
console.log("start is short for npm start:", "start" in scripts);
```

```output
npm run test -> node --test
npm run check -> tsc
npm run start -> node main.ts
start is short for npm start: true
```

```notes
1 = "A manifest as text."
8 = "Each script is a command line."
```

# Versions and the lockfile

- A range says which versions are acceptable.
- The lockfile says which one you got.
- `npm ci` installs exactly that.

## idea.md

```md
# Versions and the lockfile
- A version is `MAJOR.MINOR.PATCH`: breaking changes, new features, fixes. It is a promise by the author, not a guarantee.
- `^1.4.2` accepts any `1.x.y` from `1.4.2` on. `~1.4.2` accepts only patches. `1.4.2` is exact.
- Below `1.0.0` the caret is stricter: `^0.3.1` stays inside `0.3`, and `^0.0.3` is only `0.0.3`.
- A range of `*` or `latest` accepts any version, breaking ones included.
- `package-lock.json` records the exact version and integrity hash of every package, the indirect ones too.
- `npm install` resolves the ranges and may rewrite the lock.
- `npm ci` installs exactly what the lock says, and fails when it disagrees with `package.json`.
- Commit the lock, as Rust commits `Cargo.lock`. Lambdaria's JS examples are pinned in `crates/content/data/js-ts-examples/`.
- See the npm docs, "package-lock.json" and "npm-ci".
```

```notes
3 = "Three different promises."
8 = "No resolving, no rewriting."
```

## ranges.ts

```typescript
type Version = [major: number, minor: number, patch: number];
const parse = (v: string) => v.split(".").map(Number) as Version;

function caret(base: string, candidate: string): boolean {
  const [a, b, c] = parse(base);
  const [x, y, z] = parse(candidate);
  if (a === 0 && b === 0) return x === 0 && y === 0 && z === c;
  if (a === 0) return x === 0 && y === b && z >= c;
  return x === a && (y > b || (y === b && z >= c));
}

for (const v of ["1.4.3", "1.9.0", "2.0.0", "1.4.1"]) {
  console.log(`^1.4.2 ${v} ${caret("1.4.2", v)}`);
}
console.log(`^0.3.1 0.4.0 ${caret("0.3.1", "0.4.0")}`);
console.log(`^0.0.3 0.0.4 ${caret("0.0.3", "0.0.4")}`);
```

```output
^1.4.2 1.4.3 true
^1.4.2 1.9.0 true
^1.4.2 2.0.0 false
^1.4.2 1.4.1 false
^0.3.1 0.4.0 false
^0.0.3 0.0.4 false
```

```notes
7 = "Below 0.1.0, only itself."
8 = "The zero case is narrower."
9 = "Same major, at least this much."
```

## caret.ts

```typescript
const parts = (v: string) => v.split(".").map(Number);

function inCaret(base: string, v: string): boolean {
  const [bMajor = 0, bMinor = 0, bPatch = 0] = parts(base);
  const [major = 0, minor = 0, patch = 0] = parts(v);
  if (major !== bMajor) return false;
  if (minor !== bMinor) return minor > bMinor;
  return patch >= bPatch;
}

for (const v of ["2.3.0", "2.3.4", "2.9.0", "3.0.0"]) {
  console.log(v, "in ^2.3.1:", inCaret("2.3.1", v));
}
```

```output
2.3.0 in ^2.3.1: false
2.3.4 in ^2.3.1: true
2.9.0 in ^2.3.1: true
3.0.0 in ^2.3.1: false
```

```notes
3 = "For major 1 or more."
6 = "Never crosses a major."
```

## commands.sh

```bash
set -e
# change the ranges, then the lock
npm install zod@4.6.7
# in CI: install the lock, without resolving
npm ci
# production: skip the tools
npm ci --omit=dev
```

```notes
3 = "Writes `package.json` and the lock."
5 = "Fails if the two disagree."
```

## incident_drift.log

{{quiz:c2-incident-1}}

## trap_manifest.json

{{quiz:c2-trap-1}}

# How Node finds a package

- A bare name is looked up in `node_modules`.
- `exports` lists what the package offers.
- ES modules can still load CommonJS.

## idea.md

```md
# How Node finds a package
- For `import "greeter"`, Node looks in `node_modules` next to the file, then in each parent folder.
- `exports` lists the public entry points of a package. Any other path fails with `ERR_PACKAGE_PATH_NOT_EXPORTED`.
- `imports` gives a project private aliases that start with `#`.
- `import` is the ES module way, `require` the CommonJS way.
- `createRequire(import.meta.url)` builds a `require` inside an ES module.
- `tools/atlas/export.mjs` uses it to load CommonJS data files.
- In an ES module, a relative import names the whole file, extension included, as in `./price.js`.
- See the Node.js docs, "Modules: Packages" and "Modules: node:module API".
```

```notes
3 = "Only what is listed."
6 = "A bridge to CommonJS."
```

## resolve.ts

```typescript
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";

const root = mkdtempSync(join(tmpdir(), "pkg-"));
const home = join(root, "node_modules", "greeter");
mkdirSync(home, { recursive: true });
writeFileSync(join(home, "package.json"), `{ "exports": "./hello.cjs" }`);
writeFileSync(join(home, "hello.cjs"), `module.exports = "hello";`);
writeFileSync(join(home, "secret.cjs"), `module.exports = "hidden";`);

const load = createRequire(join(root, "app.js"));
console.log(load("greeter"));
try {
  load("greeter/secret.cjs");
} catch (error) {
  console.log((error as NodeJS.ErrnoException).code);
}
```

```output
hello
ERR_PACKAGE_PATH_NOT_EXPORTED
```

```notes
9 = "The only door."
13 = "Resolves as if written in `app.js`."
16 = "The file exists and is still closed."
```

## builtins.ts

```typescript
import { basename, extname } from "node:path";
import { createRequire } from "node:module";

const load = createRequire(import.meta.url);
const os = load("node:os") as { EOL: string };

const file = basename(import.meta.filename);
console.log("extension:", extname(file));
console.log("the node: prefix names a built-in");
console.log("line ending length:", os.EOL.length);
```

```output
extension: .ts
the node: prefix names a built-in
line ending length: 1
```

```notes
1 = "Built in, nothing to install."
4 = "The bridge to CommonJS."
```

## exports.json

```json
{
  "name": "greeter",
  "exports": {
    ".": "./index.js",
    "./format": "./lib/format.js"
  },
  "imports": { "#data/*": "./src/data/*.js" }
}
```

```notes
5 = "Two public paths, nothing else."
7 = "A private alias for this package."
```

## incident_path.log

{{quiz:c3-incident-1}}

# Code that runs at install time

- Packages can run scripts when installed.
- One wrong letter can fetch a stranger.
- Audit tools help, but do not prove safety.

## idea.md

```md
# Code that runs at install time
- `preinstall`, `install` and `postinstall` scripts run with your user's permissions, so they can read your files and variables.
- `--ignore-scripts` skips them. Some packages need theirs to build, so check which.
- npm 11 runs dependency install scripts and only warns; npm 12 blocks them unless listed in `allowScripts`.
- Typosquatting is publishing a name one letter away from a popular one. Read the name before you install it.
- `npm audit` lists known advisories for your versions. `npm audit signatures` checks registry signatures.
- Provenance ties a published package to the build that made it. It does not say the code is safe.
- Lambdaria's example runner installs with `--ignore-scripts`.
- See the npm docs, "npm-ci".
```

```notes
2 = "Your permissions, their code."
3 = "Off by choice, on by need."
```

## hooks.ts

```typescript
const lock = `{
  "packages": {
    "node_modules/fastify": { "version": "5.12.9" },
    "node_modules/colour-helper": { "version": "1.0.1", "hasInstallScript": true }
  }
}`;

type Entry = { version: string; hasInstallScript?: boolean };
const { packages } = JSON.parse(lock) as { packages: Record<string, Entry> };

for (const [path, entry] of Object.entries(packages)) {
  if (entry.hasInstallScript) console.log("review:", path.replace("node_modules/", ""));
}
```

```output
review: colour-helper
```

```notes
4 = "The lock flags packages with scripts."
12 = "Only those need a second look."
```

## audit_scripts.ts

```typescript
const packages: { name: string; scripts?: Record<string, string> }[] = [
  { name: "left-oar" },
  { name: "colour-helper", scripts: { postinstall: "node grab.js" } },
  { name: "builder", scripts: { test: "node --test" } },
];
const hooks = ["preinstall", "install", "postinstall"];

const risky = packages.filter((p) =>
  hooks.some((hook) => p.scripts?.[hook] !== undefined),
);

console.log(risky.map((p) => p.name));
```

```output
[ 'colour-helper' ]
```

```notes
6 = "The three that run at install."
8 = "Flag them before they run."
```

## review.sh

```bash
set -e
# read what would run before letting it run
npm ci --ignore-scripts
# known advisories, then registry signatures
npm audit
npm audit signatures
```

```notes
3 = "Nothing from the packages runs."
```

## incident_script.log

{{quiz:c4-incident-1}}

# Extra: workspaces and publishing

- One repository, several packages.
- `files` chooses what ships.
- A published version never changes.

## idea.md

```md
# Extra: workspaces and publishing
- `"workspaces": ["packages/*"]` lets one repository hold several packages, linked into one `node_modules`.
- One lockfile serves all of them.
- `files` lists what goes into the published package. `npm pack --dry-run` shows the result.
- `npm publish` uploads a version, and a version number cannot be reused with other content.
- The version bump says what changed: a fix raises the patch, a new feature the minor, a break the major.
- A library should declare ranges; an application pins with its lockfile.
- See the npm docs, "package.json".
```

```notes
4 = "Look before you publish."
6 = "Numbers carry meaning."
```

## bump.ts

```typescript
type Change = "fix" | "feature" | "breaking";

function bump(version: string, change: Change): string {
  const [major, minor, patch] = version.split(".").map(Number) as [number, number, number];
  if (change === "breaking") return `${major + 1}.0.0`;
  if (change === "feature") return `${major}.${minor + 1}.0`;
  return `${major}.${minor}.${patch + 1}`;
}

console.log(bump("2.3.4", "fix"), bump("2.3.4", "feature"), bump("2.3.4", "breaking"));
```

```output
2.3.5 2.4.0 3.0.0
```

```notes
5 = "A break resets the other two."
```

## workspaces.json

```json
{
  "name": "bakery",
  "private": true,
  "workspaces": ["packages/*"],
  "scripts": { "test": "npm test --workspaces" }
}
```

```notes
4 = "Each folder is a package of its own."
```
