// Generates keys.md from keys.js (NEW and REUSED). usage: node tools/keys-md.mjs
import fs from 'node:fs'; import { createRequire } from 'node:module';
const DIR = process.env.HOME + '/OpenBot/Shared/lambdaria-design/briefs/m4-5-build-mode';
const K = createRequire(import.meta.url)(DIR + '/keys.js');
const cell = s => String(s).replace(/\|/g, '\\|').replace(/\n/g, ' ');
let md = '# M4.5 · build mode · Fluent keys\n\nGenerated from `keys.js` by `tools/keys-md.mjs`. Both `pt` and `en` exist for every key. ' +
  'Placeables use Fluent syntax (`{ $x }`, `{ $n -> [one] … *[other] … }`).\n\n' +
  `## New keys (${K.NEW.length})\n\n| key | PT | EN | where used |\n|---|---|---|---|\n` +
  K.NEW.map(([k, pt, en, w]) => `| \`${k}\` | ${cell(pt)} | ${cell(en)} | ${cell(w)} |`).join('\n') +
  `\n\n## Reused keys, unchanged (${Object.keys(K.REUSED_PT).length}; already on origin/main)\n\n| key | PT | EN |\n|---|---|---|\n` +
  Object.keys(K.REUSED_PT).map(k => `| \`${k}\` | ${cell(K.REUSED_PT[k])} | ${cell(K.REUSED_EN[k])} |`).join('\n') + '\n';
fs.writeFileSync(DIR + '/keys.md', md);
console.log('keys.md', K.NEW.length, 'new', Object.keys(K.REUSED_PT).length, 'reused');
