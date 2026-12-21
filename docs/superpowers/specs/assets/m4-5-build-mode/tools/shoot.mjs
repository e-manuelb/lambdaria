// M4.5 build mode reference · capture script. Headless Chrome over CDP (no packages; Node 22 global WebSocket/fetch).
// usage: node tools/shoot.mjs [filter-substring]  — writes shots/<name>.png, prints one build-check line per shot, a summary and a static key check.
import { spawn } from 'node:child_process'; import fs from 'node:fs'; import { createRequire } from 'node:module';
const DIR = process.env.HOME + '/OpenBot/Shared/lambdaria-design/briefs/m4-5-build-mode';
const BASE = 'file://' + DIR + '/index.html';
const OUT = DIR + '/shots/';
const FILTER = process.argv[2] || '';
fs.mkdirSync(OUT, { recursive: true });

/* ---------- the shot list ---------- */
const DEV = [[1000, 800, 0], [360, 800, 1], [390, 844, 1]];
const PROJECT = ['none', 'none-filled', 'linking', 'bad-url', 'not-found', 'private', 'not-yours', 'wrong-template', 'already-linked', 'no-project-for-track', 'none-dormant',
  'linked', 'checking', 'too-soon', 'busy', 'relink', 'unlink-confirm', 'visible-on', 'complete'];
const WORKSHOP = ['workshop-list', 'workshop-download', 'workshop-downloading', 'workshop-ide', 'run-running', 'run-pass', 'run-fail', 'run-error', 'run-timeout', 'workshop-done'];
const ONCALL = ['oncall-list', 'oncall-empty', 'oncall-none-left', 'oncall-no-project'];
const ST = { world: 'screen=world', 'world-guest': 'screen=world&guest' };
for (const s of [...PROJECT, ...WORKSHOP, ...ONCALL]) ST[s] = 'screen=build&state=' + s;
Object.assign(ST, { 'profile-0': 'screen=profile&n=0', 'profile-1': 'screen=profile&n=1', 'profile-all': 'screen=profile&n=all',
  'card-0': 'screen=card&n=0', 'card-some-repo': 'screen=card&n=some', 'card-all': 'screen=card&n=all' });
const NIGHT = ['world', 'world-guest', 'profile-0', 'profile-1', 'profile-all', 'card-0', 'card-some-repo', 'card-all'];
const L = [];
for (const [w, h, mob] of DEV) {
  const pre = mob ? `phone-${w}x${h}` : `desktop-${w}x${h}`;
  for (const s of Object.keys(ST)) for (const en of [false, true]) L.push({ qs: ST[s] + (en ? '&lang=en' : ''), name: `${pre}-${s}${en ? '-en' : ''}`, w, h, mob });
  for (const s of NIGHT) L.push({ qs: ST[s] + '&night', name: `${pre}-${s}-night`, w, h, mob });
}
L.push({ qs: 'screen=sheet', name: 'sheet-insignias', w: 1000, h: 'full', mob: 0 });

/* ---------- static key check: every new key is used in build.js; pt and en have the same keys ---------- */
const require = createRequire(import.meta.url);
const K = require(DIR + '/keys.js'), SRC = fs.readFileSync(DIR + '/build.js', 'utf8');
const newKeys = K.NEW.map(r => r[0]);
const unused = newKeys.filter(k => !SRC.includes(`'${k}'`));
const noBoth = K.NEW.filter(r => !r[1] || !r[2]).map(r => r[0]);
const dup = newKeys.filter((k, i) => newKeys.indexOf(k) !== i);
const reusedUnused = Object.keys(K.REUSED_PT).filter(k => !SRC.includes(`'${k}'`));
const reusedNoEn = Object.keys(K.REUSED_PT).filter(k => !(k in K.REUSED_EN));
const staticLine = `static newKeys=${newKeys.length} reused=${Object.keys(K.REUSED_PT).length} unused=${unused.join(',') || 'none'} noBoth=${noBoth.join(',') || 'none'} dup=${dup.join(',') || 'none'} reusedUnused=${reusedUnused.join(',') || 'none'} reusedNoEn=${reusedNoEn.join(',') || 'none'}`;

/* ---------- capture ---------- */
const port = 9300 + Math.floor(Math.random() * 300);
const prof = `/tmp/m45bm-tools/prof${port}`;
const ch = spawn('/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', ['--headless=new', '--disable-gpu', '--hide-scrollbars', '--use-mock-keychain', '--password-store=basic', `--remote-debugging-port=${port}`, `--user-data-dir=${prof}`, 'about:blank'], { stdio: 'ignore' });
const sleep = ms => new Promise(r => setTimeout(r, ms));
let tg; for (let i = 0; i < 80; i++) { try { tg = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find(t => t.type === 'page'); if (tg) break; } catch { } await sleep(200); }
const ws = new WebSocket(tg.webSocketDebuggerUrl); await new Promise(r => ws.onopen = r); let id = 0; const pend = new Map(); let logs = [];
ws.onmessage = m => { const d = JSON.parse(m.data); if (d.id && pend.has(d.id)) { pend.get(d.id)(d); pend.delete(d.id); } if (d.method === 'Runtime.exceptionThrown') logs.push('EXC ' + JSON.stringify(d.params.exceptionDetails).slice(0, 400)); if (d.method === 'Runtime.consoleAPICalled') logs.push(d.params.args.map(a => a.value).join(' ')); };
const cmd = (method, params = {}) => new Promise(r => { const i = ++id; pend.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
await cmd('Runtime.enable'); await cmd('Page.enable');
const results = [];
for (const s of L) {
  if (FILTER && !s.name.includes(FILTER)) continue;
  logs = [];
  await cmd('Emulation.setDeviceMetricsOverride', { width: s.w, height: s.h === 'full' ? 800 : s.h, deviceScaleFactor: 1, mobile: !!s.mob });
  await cmd('Emulation.setTouchEmulationEnabled', { enabled: !!s.mob, maxTouchPoints: s.mob ? 5 : 0 });
  await cmd('Page.navigate', { url: BASE + '?' + s.qs }); await sleep(900);
  if (s.h === 'full') { const r = await cmd('Runtime.evaluate', { expression: 'document.documentElement.scrollHeight', returnByValue: true }); await cmd('Emulation.setDeviceMetricsOverride', { width: s.w, height: r.result.result.value, deviceScaleFactor: 1, mobile: false }); await sleep(500); }
  const shot = await cmd('Page.captureScreenshot', { format: 'png' }); fs.writeFileSync(OUT + s.name + '.png', Buffer.from(shot.result.data, 'base64'));
  const chk = logs.filter(l => String(l).startsWith('build-check')).pop() || 'NOCHECK'; const exc = logs.filter(l => String(l).startsWith('EXC'));
  results.push({ name: s.name, chk, exc });
  console.log(s.name + ' :: ' + chk.replace(/^build-check /, '').replace(/keys pt=\S+ en=\S+ noEn=\S+ noPt=\S+ /, '') + (exc.length ? ' ' + exc.join(' ') : ''));
}
ws.close(); ch.kill();
const bad = (re, ok) => results.filter(r => { const m = r.chk.match(re); return !m || m[1] !== ok; }).map(r => r.name);
const kc = results.map(r => r.chk.match(/keys pt=(\d+) en=(\d+) noEn=(\S+) noPt=(\S+)/)).filter(Boolean);
const sum = {
  shots: results.length, nocheck: results.filter(r => r.chk === 'NOCHECK').map(r => r.name), exc: results.filter(r => r.exc.length).map(r => r.name),
  errors: bad(/errors=(\d+)/, '0'), hscroll: bad(/hscroll=(\w+)/, 'false'), offscreen: bad(/offscreen=(\S+)/, 'none'), hudTouch: bad(/hudTouch=(\S+)/, 'none'),
  small: bad(/small=(\S+)/, 'none'), clipped: bad(/clipped=(\S+)/, 'none'), rawKeys: bad(/rawKeys=(\S+)/, 'none'), fit: bad(/fit=(\S+)/, 'ok'), usedMissing: bad(/usedMissing=(\S+)/, 'none'),
  keys: [...new Set(kc.map(m => m[1] + '/' + m[2] + ' noEn=' + m[3] + ' noPt=' + m[4]))].join(','),
};
console.log('SUMMARY ' + JSON.stringify(sum));
console.log(staticLine);
process.exit(0);
