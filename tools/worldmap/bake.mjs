// Bakes the world map's outlines (M4 Task 11) into Rust: writes
// crates/client/src/render/worldmap_outlines.rs.
//
// The outlines come from the approved design reference `m4-world-islands`
// (its `m4-geo.js`: OpenStreetMap coastlines, © OpenStreetMap contributors,
// ODbL 1.0, https://www.openstreetmap.org/copyright). The reference fits
// each real archipelago into its region of the 480 × 320 map (the per-place
// enlargements of its LEIA.md) and rasterises it once. This script loads the
// reference in headless Chrome, takes that finished 480 × 320 layout (land
// of every island, the small islets, each track's shallows and water zones,
// the links, the boat routes) and writes it as rectilinear polygons on the
// map grid, so the game draws the same shapes with no image data.
//
// usage: node tools/worldmap/bake.mjs <path to the m4-world-islands folder>
// Needs Google Chrome (macOS path below, or CHROME=<path>) and Node 22+.
import { execFileSync, spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const REF = process.argv[2];
if (!REF) { console.error('usage: node tools/worldmap/bake.mjs <m4-world-islands folder>'); process.exit(2); }
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const OUT = path.join(ROOT, 'crates/client/src/render/worldmap_outlines.rs');
const CHROME = process.env.CHROME || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';

// --- 1. the reference's layout, from its own code in a headless browser ---
const port = 9500 + Math.floor(Math.random() * 400);
const profile = fs.mkdtempSync('/tmp/wm-bake-');
const chrome = spawn(CHROME, ['--headless=new', '--disable-gpu', '--use-mock-keychain', '--password-store=basic',
  `--remote-debugging-port=${port}`, `--user-data-dir=${profile}`, 'about:blank'], { stdio: 'ignore' });
const sleep = ms => new Promise(r => setTimeout(r, ms));
let target;
for (let i = 0; i < 100 && !target; i++) {
  try { target = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find(t => t.type === 'page'); } catch { /* not up yet */ }
  if (!target) await sleep(200);
}
const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise(r => { ws.onopen = r; });
let seq = 0; const pending = new Map();
ws.onmessage = m => { const d = JSON.parse(m.data); if (d.id && pending.has(d.id)) { pending.get(d.id)(d); pending.delete(d.id); } };
const cmd = (method, params = {}) => new Promise(r => { const id = ++seq; pending.set(id, r); ws.send(JSON.stringify({ id, method, params })); });
const evaluate = async expression => {
  const r = await cmd('Runtime.evaluate', { expression, returnByValue: true });
  if (r.result.exceptionDetails) throw new Error(JSON.stringify(r.result.exceptionDetails).slice(0, 2000));
  return r.result.result.value;
};
await cmd('Runtime.enable'); await cmd('Page.enable');
await cmd('Page.navigate', { url: `file://${path.resolve(REF)}/world.html?screen=dock&still&vp=desktop` });
await sleep(2000);

// The reference keeps its layout inside a closure; a copy of its art module
// that also hands the layout out is evaluated next to it.
let art = fs.readFileSync(path.join(REF, 'm4-art.js'), 'utf8');
art = art.replace('const ART = (() => {', 'window.__ART = (() => {');
art = art.replace('return { T, floorX,', 'return { __bake: () => ({ own, deco, gid, ISLALL, LINKS, ROUTES, F, ISL, W2, ARCH, GROUPS, fbm, sdEll }), T, floorX,');
await evaluate(art + '\n;0');
const raw = await evaluate(`(() => {
  const A = window.__ART; A.worldMap({}); const B = A.__bake(), W = 480, H = 320, N = W * H;
  const order = B.ISL.map(I => I.idx);
  const zoneKinds = ['lagoon', 'reef', 'sound', 'channel', 'plume'];
  const zone = new Array(N).fill(0);
  for (let i = 0; i < N; i++) {
    const g = B.gid[i]; if (g < 0) continue; const f = B.F[B.GROUPS[g]]; if (!f.zone) continue;
    const z = f.zone(i % W + 0.5, ((i / W) | 0) + 0.5, B.W2.landD[i]); if (z) zone[i] = zoneKinds.indexOf(z) + 1;
  }
  const isl = order.map(k => { const I = B.ISLALL[k]; return { track: I.t.id, i: I.i ?? null, plaza: !!I.plaza, relief: I.relief, x: I.x, y: I.y, spots: I.spots || [], pier: I.pier || null, dock: I.dock || null }; });
  const ownIsl = Array.from(B.own, o => o < 0 ? -1 : order.indexOf(o));
  const links = B.LINKS.map(L => {
    const p = L.pts, n = p.length - 1, k = Math.floor(n / 2), t = k / n, a = p[0], b = p[n], m = p[k];
    const c = [0, 1].map(j => (m[j] - (1 - t) * (1 - t) * a[j] - t * t * b[j]) / (2 * t * (1 - t)));
    return { from: order.indexOf(L.I.idx), to: order.indexOf(L.J.idx), kind: L.kind, len: L.len, a, c, b, n };
  });
  const rr = []; for (let k = 0; k < 360; k++) rr.push(B.F.core.Rr(k / 360 * 2 * Math.PI - Math.PI));
  const legend = []; for (let y = 0; y < 18; y++) for (let x = 0; x < 24; x++) legend.push(B.sdEll(x + 0.5, y + 0.5, 12, 11.5, 8, 4.6) + 0.5 * B.fbm(x, y, 5, 3, 2) < 0 ? 1 : 0);
  return { groups: B.GROUPS, isl, own: ownIsl, deco: Array.from(B.deco), gid: Array.from(B.gid), zone, links,
    routes: B.GROUPS.map(id => B.ROUTES[id] || null), cones: B.F.java.cones, labs: B.GROUPS.map(id => B.ARCH[id].lab), rr, legend };
})()`);
ws.close(); chrome.kill();
await new Promise(r => { chrome.once('exit', r); setTimeout(r, 5000); });
try { fs.rmSync(profile, { recursive: true, force: true }); } catch { /* Chrome may still hold it: /tmp is cleaned anyway */ }

// --- 2. masks to rectilinear rings ---
// A ring is the boundary between the pixels of a mask and the rest, walked
// along pixel corners with the mask on the right. Written as the corners
// where it turns, alternately moving along x and along y: x0 y0 x1 y1 ...
// stands for (x0,y0) (x1,y0) (x1,y1) (x2,y1) ... back to (x0,y0). The game
// fills a ring set by the even-odd rule, which only needs the vertical edges.
function rings(mask, w, h) {
  const inside = (x, y) => x >= 0 && y >= 0 && x < w && y < h && mask[y * w + x];
  const out = new Map(); // corner "x,y" -> list of [x2, y2]
  const add = (x1, y1, x2, y2) => { const k = x1 + ',' + y1; if (!out.has(k)) out.set(k, []); out.get(k).push([x2, y2]); };
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    if (!inside(x, y)) continue;
    if (!inside(x, y - 1)) add(x, y, x + 1, y);
    if (!inside(x + 1, y)) add(x + 1, y, x + 1, y + 1);
    if (!inside(x, y + 1)) add(x + 1, y + 1, x, y + 1);
    if (!inside(x - 1, y)) add(x, y + 1, x, y);
  }
  const res = [];
  for (const [start, list] of out) {
    while (list.length) {
      const [sx, sy] = start.split(',').map(Number); let px = sx, py = sy, [nx, ny] = list.pop();
      const pts = [[px, py]];
      while (!(nx === sx && ny === sy)) {
        pts.push([nx, ny]);
        const l = out.get(nx + ',' + ny), dx = nx - px, dy = ny - py;
        // at a corner two pieces only touch: turn right, so each piece closes on itself
        let j = l.findIndex(([qx, qy]) => (qx - nx) === -dy && (qy - ny) === dx);
        if (j < 0) j = 0;
        const [qx, qy] = l.splice(j, 1)[0]; px = nx; py = ny; nx = qx; ny = qy;
      }
      // keep only the corners where the direction changes
      const m = pts.length, keep = [];
      for (let i = 0; i < m; i++) {
        const [ax, ay] = pts[(i + m - 1) % m], [bx, by] = pts[i], [cx, cy] = pts[(i + 1) % m];
        if ((ax === bx && bx === cx) || (ay === by && by === cy)) continue;
        keep.push([bx, by]);
      }
      // start on a horizontal edge, so the moves alternate x, y, x, y
      let s = keep.findIndex((p, i) => p[1] === keep[(i + 1) % keep.length][1]);
      const ring = keep.slice(s).concat(keep.slice(0, s));
      // corners 2i are enough: corner 2i+1 shares its y with corner 2i and
      // its x with corner 2i+2
      const enc = []; for (let i = 0; i < ring.length; i += 2) enc.push(ring[i][0], ring[i][1]);
      res.push(enc);
    }
  }
  return res;
}
// one shape: its rings, each prefixed by its pair count. A ring's first pair is
// its corner on the grid, each next one the distance from the pair before.
const encode = rs => rs.flatMap(r => [r.length / 2, ...r.map((v, i) => i < 2 ? v : v - r[i - 2])]);
const shape = mask => encode(rings(mask, 480, 320));
const N = 480 * 320;
const by = (arr, v) => { const m = new Uint8Array(N); for (let i = 0; i < N; i++) m[i] = arr[i] === v ? 1 : 0; return m; };

// a decoder in JS, the same rule as the game's, to check every shape round-trips
function fill(enc, w, h) {
  const m = new Uint8Array(w * h); let i = 0;
  while (i < enc.length) {
    const n = enc[i++], r = enc.slice(i, i + 2 * n); i += 2 * n;
    for (let k = 2; k < 2 * n; k++) r[k] += r[k - 2];
    // pair j = corner 2j = (x_j, y_j); the vertical edge before it runs at x_j from y_{j-1} to y_j
    for (let j = 0; j < n; j++) {
      const x = r[2 * j], y0 = r[2 * ((j + n - 1) % n) + 1], y1 = r[2 * j + 1];
      for (let y = Math.min(y0, y1); y < Math.max(y0, y1); y++) for (let xx = x; xx < w; xx++) m[y * w + xx] ^= 1;
    }
  }
  return m;
}
const check = (name, mask, enc, w = 480, h = 320) => { const back = fill(enc, w, h); for (let i = 0; i < w * h; i++) if (!!back[i] !== !!mask[i]) throw new Error(`${name}: pixel ${i} does not round-trip`); };

const islands = raw.isl.map((I, k) => { const m = by(raw.own, k), e = shape(m); check('island ' + k, m, e); return e; });
const decoG = raw.groups.map((g, k) => { const m = by(raw.deco, k), e = shape(m); check('deco ' + g, m, e); return e; });
const shalG = raw.groups.map((g, k) => { const m = by(raw.gid, k), e = shape(m); check('shallows ' + g, m, e); return e; });
const zones = [1, 2, 3, 4, 5].map(z => { const m = by(raw.zone, z), e = shape(m); check('zone ' + z, m, e); return e; });
const legendMask = Uint8Array.from(raw.legend), legend = encode(rings(legendMask, 24, 18));
check('legend', legendMask, legend, 24, 18);

// --- 3. the Rust module ---
// The reference still names the last slot `swift`: Ruby took Swift's slot
// and shapes (C9 Task 0, ADR 040), so it bakes as `Track::Ruby`. Ruby's third
// detail spot lives in `island_spots` (worldmap.rs), not in the bake.
const TRACK = { core: 'Core', java: 'Java', kotlin: 'Kotlin', python: 'Python', jsts: 'JsTs', go: 'Go', rust: 'Rust', cpp: 'CCpp', csharp: 'CSharp', php: 'Php', swift: 'Ruby' };
const RELIEF = { plaza: 'Plaza', rim: 'Rim', shield: 'Shield', rock: 'Rock', low: 'Low', drumlin: 'Drumlin', flat: 'Flat', strip: 'Strip', islet: 'Islet', cone: 'Cone', block: 'Block', round: 'Round' };
const KIND = { bridge: 'Bridge', sand: 'Sand', tombolo: 'Tombolo' };
const f1 = v => { const s = (Math.round(v * 100) / 100).toString(); return s.includes('.') ? s : s + '.0'; };
const nums = a => { const lines = []; for (let i = 0; i < a.length; i += 24) lines.push('        ' + a.slice(i, i + 24).join(', ') + ','); return lines.join('\n'); };
for (const I of raw.isl) if (!RELIEF[I.relief]) throw new Error('unknown relief ' + I.relief);
// the rim's pieces follow the plaza, so the game finds a track's islands by
// counting: the plaza, the core's pieces, then 8 per language track
const corePieces = raw.isl.filter(I => I.track === 'core' && !I.plaza).length;
if (!raw.isl[0].plaza || raw.isl.slice(1, 1 + corePieces).some(I => I.track !== 'core')) throw new Error('the core\'s pieces must follow the plaza');
let rs = `//! The world map's outlines, baked by \`tools/worldmap/bake.mjs\` from the
//! approved reference \`m4-world-islands\`. Do not edit by hand: run the
//! script again.
//!
//! Coastlines © OpenStreetMap contributors, under the Open Database License
//! (ODbL) 1.0, https://www.openstreetmap.org/copyright. Each real
//! archipelago is fitted into its region of the 480 × 320 map grid, with the
//! reference's enlargements, then stored as rectilinear polygons on that
//! grid (see \`worldmap::fill_shape\` for the encoding).

use super::worldmap::{BakedIsland, BakedLink, LinkKind, Relief};
use lambdaria_shared::content::Track;

/// How many pieces the core's caldera rim is cut into: one island each.
pub const CORE_PIECES: usize = ${corePieces};

/// Every island: the plaza, the core's ${corePieces}, then 8 per language track in
/// \`Track::ALL\`'s order.
pub const ISLANDS: &[BakedIsland] = &[
`;
raw.isl.forEach((I, k) => {
  rs += `    BakedIsland {\n        track: Track::${TRACK[I.track]},\n        plaza: ${I.plaza},\n        relief: Relief::${RELIEF[I.relief]},\n        pole: (${Math.round(I.x)}, ${Math.round(I.y)}),\n`;
  rs += `        spots: &[${I.spots.map(([x, y]) => `(${x}, ${y})`).join(', ')}],\n`;
  rs += `        shape: &[\n${nums(islands[k])}\n        ],\n    },\n`;
});
rs += `];\n\n/// The small real islets of each track (not linked), by \`Track::ALL\`'s order.\npub const ISLETS: &[&[i16]] = &[\n`;
for (const e of decoG) rs += `    &[\n${nums(e)}\n    ],\n`;
rs += `];\n\n/// Each track's shallow water, by \`Track::ALL\`'s order.\npub const SHALLOWS: &[&[i16]] = &[\n`;
for (const e of shalG) rs += `    &[\n${nums(e)}\n    ],\n`;
rs += `];\n\n/// The water zones inside the shallows: lagoon, reef, sound, channel and\n/// river plume, in \`Zone::ALL\`'s order.\npub const ZONES: &[&[i16]] = &[\n`;
for (const e of zones) rs += `    &[\n${nums(e)}\n    ],\n`;
rs += `];\n\n/// The links between island k and k+1 of each track (indexes into\n/// \`ISLANDS\`), as quadratic curves.\npub const LINKS: &[BakedLink] = &[\n`;
for (const L of raw.links) rs += `    BakedLink { from: ${L.from}, to: ${L.to}, kind: LinkKind::${KIND[L.kind]}, a: (${f1(L.a[0])}, ${f1(L.a[1])}), c: (${f1(L.c[0])}, ${f1(L.c[1])}), b: (${f1(L.b[0])}, ${f1(L.b[1])}), steps: ${L.n} },\n`;
rs += `];\n\n/// The boat route of each language track, from the plaza's shore to its\n/// island 1: (x0, y0, x1, y1), by \`Track::ALL\`'s order (none for the core).\npub const ROUTES: &[Option<(f32, f32, f32, f32)>] = &[\n`;
for (const r of raw.routes) rs += r ? `    Some((${r.map(f1).join(', ')})),\n` : '    None,\n';
rs += `];\n\n/// Where each track prefers its banner, by \`Track::ALL\`'s order.\npub const BANNER_AT: &[(i32, i32)] = &[${raw.labs.map(([x, y]) => `(${x}, ${y})`).join(', ')}];\n\n`;
rs += `/// Two small cones off the main Java island (Dois Irmãos), drawn on its islets.\npub const CONES: &[(f32, f32)] = &[${raw.cones.map(([x, y]) => `(${f1(x)}, ${f1(y)})`).join(', ')}];\n\n`;
rs += `/// The caldera's inner shore around the plaza, in half pixels, one per degree\n/// from -180°: inside it the core's water is deep.\npub const CALDERA: &[u8] = &[\n${nums(raw.rr.map(v => Math.min(255, Math.round(v * 2))))}\n];\n\n`;
rs += `/// The plaza's pier (x, y, length) and the boat moored at its end.\npub const PIER: (i32, i32, i32) = (${raw.isl[0].pier.join(', ')});\npub const DOCK: (i32, i32) = (${raw.isl[0].dock.join(', ')});\n\n`;
rs += `/// The legend's generic island on its 24 × 18 tile.\npub const LEGEND: &[i16] = &[\n${nums(legend)}\n];\n`;
fs.writeFileSync(OUT, rs);
execFileSync('rustfmt', ['--edition', '2024', OUT]); // the repository's formatting, so `cargo fmt --check` passes
const total = [...islands, ...decoG, ...shalG, ...zones].reduce((s, e) => s + e.length, 0);
console.log(`wrote ${path.relative(ROOT, OUT)}: ${raw.isl.length} islands, ${raw.links.length} links, ${total} numbers`);
process.exit(0);
