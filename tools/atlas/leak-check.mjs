// Leak check (ADR 004, C0 plan Task 7 and Review Focus 1): no Atlas
// explanation or hint may appear in the public content/ folder.
//
//   node tools/atlas/leak-check.mjs <atlas-snapshot.json> [--seed 7] [--n 200] [--repo .]
//
// It samples `n` strings from every `why`, `porque` and `dica` in the
// snapshot (both languages of a bilingual `{ en, pt }` value), with a
// seeded generator so a run can be repeated, and runs `git grep -F` for
// each one under `content/` of the repository (tracked and untracked
// files). It exits 1 if any is found.
//
// - It never prints the sampled strings: they are answers, and this tool and
//   its output are public. A hit is reported by its place in the snapshot
//   and the file that contains it.
// - A string that the Atlas also uses in a public field (inside an NPC
//   line, a technique description or a lesson line; for example a trap hint
//   that repeats the start of the master's greeting) is not a leak when
//   found in content/, so such strings are excluded from the sample before
//   drawing it. The run prints how many were excluded.
// - A multi-line string is searched by its longest line, since `git grep`
//   matches one line at a time.
//
// The snapshot lives only in the private lambdaria-quiz repository; its
// path is an argument. No dependencies, no network.
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

function fail(message) {
  console.error(`leak-check: ${message}`);
  process.exit(2);
}

const usage = 'usage: node tools/atlas/leak-check.mjs <atlas-snapshot.json> [--seed <n>] [--n <count>] [--repo <dir>]';
const args = process.argv.slice(2);
const snapshotPath = args[0] && !args[0].startsWith('--') ? args[0] : fail(usage);
const options = { seed: '7', n: '200', repo: '.' };
for (let i = 1; i < args.length; i += 2) {
  const name = args[i].replace(/^--/, '');
  if (!(name in options) || args[i + 1] === undefined) fail(usage);
  options[name] = args[i + 1];
}
const seed = Number(options.seed);
const sampleSize = Number(options.n);
if (!Number.isInteger(seed) || !Number.isInteger(sampleSize) || sampleSize < 1) fail(usage);
const repo = resolve(options.repo);

const ASSESSMENT = new Set(['why', 'porque', 'dica']);
const snapshot = JSON.parse(readFileSync(snapshotPath, 'utf8'));

// Every string leaf, with its place in the snapshot and whether it sits
// under an assessment key. A bilingual `{ en, pt }` value keeps the key of
// its parent.
const candidates = []; // { where, text }
const publicTexts = new Set();
function walk(value, where, key) {
  if (typeof value === 'string') {
    const text = value.trim();
    if (!text) return;
    if (ASSESSMENT.has(key)) candidates.push({ where, text });
    else publicTexts.add(text);
  } else if (Array.isArray(value)) {
    value.forEach((item, i) => walk(item, `${where}[${i}]`, key));
  } else if (value && typeof value === 'object') {
    const bilingual = Object.keys(value).sort().join() === 'en,pt';
    for (const [k, v] of Object.entries(value)) walk(v, `${where}.${k}`, bilingual ? key : k);
  }
}
walk(snapshot, '$', '');

// The longest line of a text: what `git grep` searches for.
function needleOf(text) {
  return text.split('\n').map((line) => line.trim()).sort((a, b) => b.length - a.length)[0];
}

// The same text twice is one candidate.
const seen = new Set();
const unique = candidates.filter(({ text }) => !seen.has(text) && seen.add(text));
// One string holding every public text, one per line, so "is this needle
// inside some public text?" is a single `includes`.
const publicText = [...publicTexts].join('\n');
const sampleable = unique.filter(({ text }) => !publicText.includes(needleOf(text)));
const excluded = unique.length - sampleable.length;

// mulberry32: a small seeded generator, so the same seed draws the same
// sample on every machine.
function mulberry32(a) {
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const random = mulberry32(seed);
const pool = [...sampleable];
for (let i = pool.length - 1; i > 0; i--) {
  const j = Math.floor(random() * (i + 1));
  [pool[i], pool[j]] = [pool[j], pool[i]];
}
const sample = pool.slice(0, Math.min(sampleSize, pool.length));


let hits = 0;
for (const { where, text } of sample) {
  const result = spawnSync(
    'git',
    ['-C', repo, 'grep', '--untracked', '-F', '-l', '-e', needleOf(text), '--', 'content/'],
    { encoding: 'utf8' },
  );
  if (result.status === 1) continue; // not found
  if (result.status !== 0) fail(`git grep failed: ${result.stderr.trim()}`);
  hits += 1;
  for (const file of result.stdout.trim().split('\n')) console.log(`FOUND ${where} in ${file}`);
}

console.log(
  `leak-check: seed ${seed}, ${sample.length} sampled of ${sampleable.length} why/porque/dica strings ` +
    `(${excluded} excluded: also in a public Atlas field); ${hits} found under content/`,
);
process.exit(hits ? 1 : 0);
