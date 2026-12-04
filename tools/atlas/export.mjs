// One-shot Atlas exporter (ADR 016): turns the Atlas RPG staging data into one
// sorted JSON snapshot for the Rust converter.
//
//   node tools/atlas/export.mjs <atlas-root> > snapshot.json
//
// It only `require`s Atlas data files (each one is `module.exports = {...}`)
// and reads `mundo.js` as plain text. It never runs any other Atlas code, uses
// no network and has no dependencies.
import { createRequire } from 'node:module';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

function fail(message) {
  console.error(`export.mjs: ${message}`);
  process.exit(1);
}

const require = createRequire(import.meta.url);
const root = resolve(process.argv[2] ?? fail('usage: node tools/atlas/export.mjs <atlas-root>'));
const staging = join(root, 'staging');
const load = (...parts) => require(join(staging, ...parts));
const files = (dir, pattern) => readdirSync(dir).filter((f) => pattern.test(f)).sort();

// `mundo.js` is a browser script (`const RPG = (() => {...})()`) with no
// export, so `require` cannot reach it. Instead of evaluating it, read the
// region ids and their `mestres: [...]` lists out of the MUNDO literal.
const mundoText = readFileSync(join(root, 'atlas/assets/rpg/mundo.js'), 'utf8');
const mundoLiteral = mundoText.match(/const MUNDO = \[([\s\S]*?)\n {2}\];/)?.[1] ?? fail('MUNDO not found in mundo.js');
const world = [...mundoLiteral.matchAll(/\{ id: '([\w-]+)',[\s\S]*?mestres: \[([^\]]*)\]/g)]
  .map(([, id, list]) => ({ id, masters: [...list.matchAll(/'([\w-]+)'/g)].map((m) => m[1]) }));

// Every staging region (not `backup-*`, and not helper folders such as `lote`) must be in mundo.js.
const stagingRegions = files(staging, /^(?!backup-)/).filter((r) => existsSync(join(staging, r, 'mapa.js')));
if (stagingRegions.join() !== world.map((w) => w.id).sort().join()) fail('staging regions differ from mundo.js');

function exportRegion({ id, masters }) {
  const map = load(id, 'mapa.js');
  const techniques = {};
  for (const f of files(join(staging, id), /^mestres-.*\.js$/)) {
    for (const [key, value] of Object.entries(load(id, f).tecnicas ?? {})) {
      if (key in techniques) fail(`${id}/${f}: technique ${key} repeated`);
      techniques[key] = value;
    }
  }
  // Same merge as the Atlas build: boss files add attacks, phase 2 and extra lines.
  // A boss id in two files would silently overwrite the first, so it fails instead.
  const bossFiles = {};
  for (const f of files(join(staging, id), /^chefe.*\.js$/)) {
    for (const [key, value] of Object.entries(load(id, f).chefes ?? {})) {
      if (key in bossFiles) fail(`${id}/${f}: boss ${key} repeated`);
      bossFiles[key] = value;
    }
  }
  const bosses = map.chefes.map(({ id: boss, nome, tipo, requer, falas }) => {
    const extra = bossFiles[boss] ?? fail(`${id}: boss ${boss} has no chefe*.js entry`);
    return { ...extra, id: boss, nome, tipo, requer, falas: { ...falas, ...extra.falas } };
  });
  // Porto's first master only exists as the chapter pilot (ADR 016, exceptions).
  const chapterFile = (m) => (m === 'internet-como-funciona' ? ['porto', 'internet-capitulos.js'] : [id, 'capitulos', `${m}.js`]);
  const orphans = files(join(staging, id, 'capitulos'), /\.js$/).filter((f) => !masters.includes(f.slice(0, -3)));
  if (orphans.length) fail(`${id}: chapter files not in mundo.js: ${orphans}`);
  return {
    id,
    name: map.nome,
    npcs: map.npcs.map(({ id: npc, look }) => ({ id: npc, look })),
    techniques,
    masters: masters.map((m) => ({ id: m, ...load(...chapterFile(m)) })),
    bosses,
  };
}

// Recursive key sort so two runs are byte-identical; arrays keep their meaning
// (mundo.js order, chapter order). Integer-like keys (line numbers) come first,
// in numeric order, as JavaScript always orders them.
function sorted(value) {
  if (typeof value === 'function') fail('a data file holds a function');
  if (Array.isArray(value)) return value.map(sorted);
  if (value === null || typeof value !== 'object') return value;
  return Object.fromEntries(Object.keys(value).sort().map((k) => [k, sorted(value[k])]));
}

process.stdout.write(JSON.stringify(sorted({ regions: world.map(exportRegion) }), null, 2) + '\n');
