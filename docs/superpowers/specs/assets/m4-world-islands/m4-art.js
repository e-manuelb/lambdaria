/* M4 reference · new art, drawn by code on top of the approved M1.6 world (world.js) and the M3 boss figures (boss.js).
   New here: floors soil (furrows) and stone (arena), shore foam on every side; objects coffee_bush, sack_pile, barrel, port_sign,
   drying_floor, boat (4 bob frames), brazier (3 flame frames), dais, floor_mark, wall_banner; building variants arena:jvm,
   study_room:clay, house_small:clay/clay_dark; the master markers ("!" and the finished check); the world map; the minimap.
   Swatch only (not for M4): Rust floor ash, forge, anvil. Everything else is the M1.6 drawing, unchanged. */
'use strict';
const ART = (() => {
const W = WORLD;
const { T, R, P, EM, INK, hash, blob, shade, mix, def, bdef, DEFS, renderLayers, floorTile, parseMap, spr, LOOKS, nightPass, plankTile, signPlate, MX, HR } = W;
const lambdaRows = ['11000', '01000', '01000', '00100', '01100', '10010', '10001'];
const lam = (c, x, y, col) => lambdaRows.forEach((row, ry) => [...row].forEach((b, rx) => { if (b === '1') R(c, x + rx, y + ry, 1, 1, col); }));
const sprite = (c, rows, pal, x, y, s = 1) => rows.forEach((row, ry) => [...row].forEach((ch, rx) => { const col = pal[ch]; if (col) R(c, x + rx * s, y + ry * s, s, s, col); }));

/* ======================= floors ======================= */
const SOIL = { base: '#8a5a38', ridge: '#a26e44', ridgeL: '#b8844f', furrow: '#6a4228', furrowD: '#583520' };
function soilTile(c, X, Y, x, y) {
  R(c, X, Y, T, T, SOIL.base);
  for (let r = 0; r < 4; r++) {
    const yy = Y + r * 8, gy = y * 4 + r;
    R(c, X, yy, T, 3, SOIL.ridge); R(c, X, yy, T, 1, SOIL.ridgeL); R(c, X, yy + 5, T, 2, SOIL.furrow); R(c, X, yy + 7, T, 1, SOIL.furrowD);
    for (let i = 0; i < 3; i++) if (hash(x, gy, i) < 0.55) R(c, X + (hash(x, gy, i + 9) * 29 | 0), yy + 3, 2, 1, SOIL.furrowD);
    if (hash(x, gy, 20) < 0.25) R(c, X + 3 + (hash(x, gy, 21) * 24 | 0), yy + 1, 1, 1, '#c8955e');
  }
}
const STONE_JVM = { base: '#8e8698', l: '#aaa2b4', d: '#6e6678', m: '#4e4858' };
function stoneTile(c, X, Y, x, y, pal = STONE_JVM) {
  R(c, X, Y, T, T, pal.m);
  for (let r = 0; r < 2; r++) {
    const gy = y * 2 + r, off = (gy % 2) * 8;
    for (let sx = -off; sx < T; sx += 16) {
      const x0 = Math.max(sx, 0), x1 = Math.min(sx + 15, T);
      if (x1 <= x0) continue;
      const k = hash(Math.floor((x * T + sx + 64) / 16), gy, 3), col = k < 0.33 ? pal.base : k < 0.66 ? shade(pal.base, 0.05) : shade(pal.base, -0.05);
      R(c, X + x0, Y + r * 16, x1 - x0, 15, col); R(c, X + x0, Y + r * 16, x1 - x0, 1, pal.l);
      if (sx >= 0) R(c, X + x0, Y + r * 16, 1, 15, pal.l);
      if (sx + 15 <= T) R(c, X + x1 - 1, Y + r * 16 + 1, 1, 14, pal.d);
      R(c, X + x0, Y + r * 16 + 14, x1 - x0, 1, pal.d);
      if (k > 0.72 && x1 - x0 > 8) R(c, X + x0 + 4, Y + r * 16 + 6, 2, 1, pal.d);
    }
  }
}
const ASH = { base: '#4a403c', d: '#3a322e', l: '#5e544e' };
function ashTile(c, X, Y, x, y) { // swatch only (Rust): dark soil with a few embers
  R(c, X, Y, T, T, ASH.base);
  for (let i = 0; i < 18; i++) R(c, X + (hash(x, y, i) * 31 | 0), Y + (hash(x, y, i + 40) * 31 | 0), 2, 1, i % 3 ? ASH.d : ASH.l);
  for (let i = 0; i < 2; i++) if (hash(x, y, 90 + i) < 0.5) R(c, X + 3 + (hash(x, y, 95 + i) * 25 | 0), Y + 3 + (hash(x, y, 97 + i) * 25 | 0), 1, 1, EM.slit);
}
const FOAM = '#d6eef7';
function floorX(c, X, Y, x, y, t, at, interior) {
  if (t === 'soil') soilTile(c, X, Y, x, y);
  else if (t === 'stone') stoneTile(c, X, Y, x, y);
  else if (t === 'ash') ashTile(c, X, Y, x, y);
  else floorTile(c, X, Y, x, y, t, at, interior);
  if (t === 'water') { // the M1.6 tile has foam only under land above it; islands have shores on every side
    const land = (dx, dy) => { const n = at(x + dx, y + dy); return n && n !== 'water' && n !== 'planks'; };
    if (land(0, 1)) for (let j = 0; j < T; j += 4) { const h = 2 + ((j / 4 + x) % 2); R(c, X + j, Y + T - h, 4, h, FOAM); }
    if (land(-1, 0)) for (let j = 0; j < T; j += 4) R(c, X, Y + j, 2 + ((j / 4 + y) % 2), 4, FOAM);
    if (land(1, 0)) for (let j = 0; j < T; j += 4) { const w = 2 + ((j / 4 + y) % 2); R(c, X + T - w, Y + j, w, 4, FOAM); }
  }
  if (t === 'soil' || t === 'ash') for (const [dx, dy] of [[0, -1], [0, 1], [-1, 0], [1, 0]]) { // grass creeps over the field edge
    if (at(x + dx, y + dy) !== 'grass') continue;
    for (let i = 0; i < T; i += 2) {
      const len = 1 + (hash(x * 3 + i, y * 5 + dx + dy * 2, 31) * 3 | 0);
      if (dy === -1) R(c, X + i, Y, 2, len, P.grass);
      if (dy === 1) R(c, X + i, Y + T - len, 2, len, P.grass);
      if (dx === -1) R(c, X, Y + i, len, 2, P.grass);
      if (dx === 1) R(c, X + T - len, Y + i, len, 2, P.grass);
    }
  }
}

/* ======================= objects ======================= */
const NEW_KINDS = [];
const def4 = d => { d.group = d.group || 'm4'; NEW_KINDS.push(d); return def(d); };
// coffee shrub
def4({ kind: 'coffee_bush', variant: '—', w: 1, h: 1, floor: 'soil',
  under(c) { blob(c, 16, 27, 12, 'rgba(0,0,0,.22)', 3); },
  draw(c) {
    R(c, 14, 21, 4, 7, '#5e3a20'); R(c, 16, 21, 2, 7, '#4a2c18');
    blob(c, 16, 13, 13, P.leafD, 10); blob(c, 15, 11, 11, P.leaf, 8); blob(c, 11, 7, 6, P.leafL, 4); blob(c, 21, 9, 3, P.leafL, 2);
    for (let i = 0; i < 10; i++) R(c, 6 + (hash(3, 4, i) * 19 | 0), 4 + (hash(3, 5, i) * 16 | 0), 2, 1, i % 2 ? P.leafLL : P.leafD);
    for (const [bx, by] of [[7, 13], [12, 17], [19, 15], [23, 11], [16, 8], [10, 20], [21, 20], [25, 16]]) { R(c, bx, by, 2, 2, '#b8302a'); R(c, bx, by, 1, 1, '#ff7a5a'); R(c, bx + 1, by + 1, 1, 1, '#7a1a18'); }
  }, note: 'Coffee shrub with red berries; stays inside its tile.' });
// sacks of beans
function sack(c, x, y, w, h) {
  R(c, x, y + 3, w, h - 3, '#c8a874'); R(c, x, y + 3, 2, h - 3, '#dcc090'); R(c, x + w - 2, y + 3, 2, h - 3, '#a08050'); R(c, x + 1, y + h - 1, w - 2, 1, '#8a6a40');
  R(c, x + 2, y, w - 4, 4, '#c8a874'); R(c, x + (w >> 1) - 1, y - 2, 3, 3, '#b89464'); R(c, x + 2, y + 3, w - 4, 1, '#8a6a40'); R(c, x + 3, y + 8, w - 6, 1, '#b8945e');
}
def4({ kind: 'sack_pile', variant: '—', w: 1, h: 1, floor: 'grass',
  under(c) { R(c, 2, 27, 28, 3, 'rgba(0,0,0,.2)'); },
  draw(c) { sack(c, 2, 12, 14, 16); sack(c, 16, 13, 14, 15); sack(c, 9, 3, 14, 14); R(c, 6, 29, 2, 1, '#4a2c18'); R(c, 23, 29, 2, 1, '#4a2c18'); R(c, 13, 30, 1, 1, '#4a2c18'); },
  note: 'Three sacks of coffee beans (one on top), a few spilled beans.' });
def4({ kind: 'barrel', variant: '—', w: 1, h: 1, floor: 'grass',
  under(c) { blob(c, 16, 28, 10, 'rgba(0,0,0,.22)', 2); },
  draw(c) {
    R(c, 7, 8, 18, 20, P.wood); R(c, 7, 8, 3, 20, P.woodL); R(c, 22, 8, 3, 20, P.woodD);
    for (const yy of [11, 18, 25]) { R(c, 6, yy, 20, 2, P.metal); R(c, 6, yy, 20, 1, P.metalL); }
    blob(c, 16, 7, 9, P.woodD, 3); blob(c, 16, 7, 8, P.woodL, 2); R(c, 12, 7, 8, 1, P.wood);
  }, note: 'Barrel: lid seen from above, three hoops.' });
const ANCHOR = ['....#....', '...#.#...', '....#....', '.#######.', '....#....', '....#....', '#...#...#', '##..#..##', '.##.#.##.', '..#####..'];
def4({ kind: 'port_sign', variant: '—', w: 1, h: 1, floor: 'sand',
  under(c) { R(c, 4, 27, 24, 2, 'rgba(0,0,0,.2)'); },
  draw(c) {
    R(c, 6, 2, 3, 27, P.woodD); R(c, 6, 2, 1, 27, P.wood); R(c, 23, 2, 3, 27, shade(P.woodD, -0.15));
    R(c, 2, -18, 28, 21, P.woodD); R(c, 3, -17, 26, 19, '#f2e2b0'); R(c, 3, -17, 26, 1, '#fff4d0'); R(c, 3, 1, 26, 1, '#d8c690'); R(c, 28, -17, 1, 19, '#d8c690');
    sprite(c, ANCHOR, { '#': '#2f4a7a' }, 12, -15);
    for (let k = 0; k < 24; k += 4) R(c, 4 + k, -3 + ((k / 4) % 2), 3, 1, '#5a8ab0');
  }, note: 'Port sign: anchor picture on a board; the place name is an on-screen label.' });
// drying patio: a low lime curb around packed earth, coffee spread in raked rows. 4 drawings; the client picks one by the
// tile position (seeded), so neighbouring patios differ: raking direction, how much is spread, a heap being raked, the rake.
const DRY = { curb: '#b8a88a', curbL: '#d6c8a8', curbD: '#8a7a60', earth: '#a8865e', earthD: '#94744e', earthL: '#b8966a', bean: '#4a2c18', beanM: '#6a4228', cherry: '#9a3a2a' };
function dryingDraw(c, v) {
  R(c, 1, 1, 62, 62, DRY.curbD); R(c, 2, 2, 60, 60, DRY.curb); R(c, 2, 2, 60, 1, DRY.curbL); R(c, 2, 2, 1, 60, DRY.curbL);
  R(c, 5, 5, 54, 54, DRY.earth); R(c, 5, 5, 54, 1, DRY.earthD); R(c, 5, 5, 1, 54, DRY.earthD); R(c, 5, 58, 54, 1, DRY.earthL); R(c, 58, 5, 1, 54, DRY.earthL);
  for (let i = 0; i < 40; i++) R(c, 6 + (hash(i, v, 61) * 51 | 0), 6 + (hash(i, v, 62) * 51 | 0), 2, 1, i % 2 ? DRY.earthD : DRY.earthL);
  const vert = v % 2 === 1, cover = [0.92, 0.8, 0.62, 0.86][v];
  for (let a = 8; a < 56; a += 4) for (let b = 7; b < 57; b += 2) {
    if (hash(a, b, 70 + v) > cover) continue;
    const col = hash(a, b, 80 + v) < 0.14 ? DRY.cherry : hash(a, b, 90 + v) < 0.45 ? DRY.beanM : DRY.bean, off = (b >> 1) % 2;
    if (vert) R(c, a + off, b, 1, 2, col); else R(c, b, a + off, 2, 1, col);
  }
  if (v === 2) { // a heap being raked into the corner
    for (const [x, y, w] of [[38, 40, 14], [36, 43, 18], [37, 46, 16], [40, 49, 10]]) { R(c, x, y, w, 3, DRY.beanM); for (let k = 0; k < w; k += 2) R(c, x + k, y + ((k >> 1) % 2), 1, 1, DRY.bean); }
    R(c, 38, 40, 14, 1, '#8a5a38');
  }
  const RK = [[44, 46, 'h'], [12, 10, 'v'], [22, 36, 'h'], null][v];
  if (RK) { const [x, y, d] = RK; if (d === 'h') { R(c, x, y, 13, 2, P.woodD); R(c, x, y, 13, 1, P.wood); R(c, x + 12, y - 5, 2, 12, P.woodD); R(c, x + 12, y - 5, 1, 12, P.woodL); } else { R(c, x, y, 2, 13, P.woodD); R(c, x, y, 1, 13, P.wood); R(c, x - 5, y + 12, 12, 2, P.woodD); R(c, x - 5, y + 12, 12, 1, P.woodL); } }
}
for (let v = 0; v < 4; v++) def4({ kind: 'drying_floor', variant: 'v' + v, w: 2, h: 2, floor: 'grass', walkType: 'walk', card: v === 0,
  under(c) { dryingDraw(c, v); }, draw() {},
  note: 'Drying patio, drawing ' + v + ' of 4 (picked by tile position): lime curb, packed earth, beans and red cherries in raked rows' + ['; rake lying in the corner.', ' (raked the other way); rake at the top.', '; a heap being raked into the corner, rake beside it.', ', no rake.'][v] });
// the ferry: hull seen from above (deck) plus its south side face, a cabin (roof + front wall), mast with a furled sail. 4 bob frames, 1 px steps.
const BOB = [0, -1, 0, 1];
function boatDraw(c, o, dy, hull) {
  const H = hull || { side: '#2f5a8a', sideL: '#4a7ab0', sideD: '#1f3a5a', stripe: '#f2f0ea', roof: '#b4523a' };
  const deckR = y => { const t = Math.abs(y - 24) / 14; return Math.round(98 + (1 - t * t) * 26); };
  const sternL = y => 6 + (y < 13 ? 13 - y : 0) + (y > 47 ? y - 47 : 0);
  // side face (south), under the deck edge, narrowing toward the bow
  for (let y = 36; y <= 52; y++) {
    const l = sternL(y), r = Math.round(104 - (y - 36) * 1.1);
    const col = y <= 37 ? H.sideL : y >= 50 ? H.sideD : (y === 41 || y === 42) ? H.stripe : H.side;
    R(c, l, y + dy, r - l, 1, col);
    R(c, r - 3, y + dy, 3, 1, shade(col, -0.18));
  }
  // deck (top view)
  for (let y = 10; y <= 38; y++) { const l = sternL(y), r = deckR(y); R(c, l, y + dy, r - l, 1, P.woodL); }
  for (let y = 13; y <= 35; y++) { const l = sternL(y) + 3, r = deckR(y) - 4; if (r > l) R(c, l, y + dy, r - l, 1, (y - 13) % 5 === 4 ? P.floorD : P.floor); }
  for (let y = 10; y <= 38; y++) { const r = deckR(y); R(c, r - 2, y + dy, 2, 1, P.woodD); }
  R(c, 9, 10 + dy, 90, 1, '#d6a370');
  // rope to the pier and the lantern post at the stern
  R(c, 0, 22 + dy, 8, 1, '#d8c690'); R(c, 1, 23 + dy, 2, 1, '#b8a670');
  R(c, 11, -4 + dy, 2, 16, P.metal); R(c, 8, -12 + dy, 8, 8, P.metalD);
  if (o.night) { R(c, 9, -11 + dy, 6, 6, EM.lamp); R(c, 10, -10 + dy, 2, 2, EM.lampT); o.light(12, -8 + dy, 30); } else { R(c, 9, -11 + dy, 6, 6, '#cfe4ea'); R(c, 10, -10 + dy, 1, 3, '#f4fbfd'); }
  R(c, 7, -14 + dy, 10, 2, P.metal);
  // cabin: roof seen from above + front wall with a window and a door
  const cx0 = 22, cx1 = 58;
  R(c, cx0 + 2, 25 + dy, cx1 - cx0 - 4, 11, '#efe2c8'); R(c, cx1 - 6, 25 + dy, 4, 11, shade('#efe2c8', -0.12)); R(c, cx0 + 2, 34 + dy, cx1 - cx0 - 4, 2, '#a39a8c');
  if (o.night) { R(c, 27, 27 + dy, 8, 6, EM.win); R(c, 27, 27 + dy, 8, 1, EM.winT); o.light(31, 30 + dy, 18); } else { R(c, 27, 27 + dy, 8, 6, '#7fb6d2'); R(c, 28, 28 + dy, 2, 1, '#d8f0fb'); }
  R(c, 26, 26 + dy, 10, 1, P.woodD); R(c, 26, 33 + dy, 10, 1, P.woodD); R(c, 30, 27 + dy, 1, 6, P.woodD);
  R(c, 44, 27 + dy, 8, 9, '#8a5530'); R(c, 44, 27 + dy, 8, 1, '#a8703f'); R(c, 50, 31 + dy, 1, 1, '#f2c14a');
  const roof = H.roof, rD = shade(roof, -0.22), rL = shade(roof, 0.16);
  R(c, cx0, 8 + dy, cx1 - cx0, 17, rD);
  for (let yy = 11, k = 0; yy < 22; yy += 4, k++) for (let xx = cx0 + 1 - (k % 2) * 4; xx < cx1 - 1; xx += 8) { const a = Math.max(xx, cx0 + 1), b = Math.min(xx + 7, cx1 - 1); if (b > a) { R(c, a, yy + dy, b - a, 3, roof); R(c, a, yy + dy, b - a, 1, rL); } }
  R(c, cx0, 8 + dy, cx1 - cx0, 2, shade(roof, -0.32)); R(c, cx0, 23 + dy, cx1 - cx0, 2, shade(roof, -0.35)); R(c, cx1 - 4, 8 + dy, 4, 17, 'rgba(0,0,0,.16)');
  // mast, boom with the furled sail, pennant
  R(c, 83, -34 + dy, 3, 58, P.woodD); R(c, 83, -34 + dy, 1, 58, P.wood);
  R(c, 64, 12 + dy, 26, 2, P.woodD); R(c, 65, 7 + dy, 22, 5, '#f2ece0'); R(c, 65, 7 + dy, 22, 1, '#ffffff'); R(c, 65, 11 + dy, 22, 1, '#cfc6b4');
  for (const tx of [69, 76, 81]) R(c, tx, 7 + dy, 1, 5, '#a08a5a');
  R(c, 86, -34 + dy, 9, 2, '#e8c65a'); R(c, 86, -32 + dy, 6, 2, '#e8c65a'); R(c, 86, -30 + dy, 3, 1, '#c8a63a');
  R(c, 82, -36 + dy, 5, 2, P.metal);
  // bow: a small plank seat and a coil of rope
  R(c, 100, 20 + dy, 8, 8, P.woodD); R(c, 101, 21 + dy, 6, 6, '#c8b07a'); R(c, 103, 23 + dy, 2, 2, '#9a8450');
}
for (let f = 0; f < 4; f++) def4({ kind: 'boat', variant: 'f' + f, w: 4, h: 2, floor: 'water', card: f === 0, table: f === 0,
  under(c) { // waterline: shadow and foam stay put while the hull bobs
    for (let x = 8; x < 100; x++) { const r = Math.round(104 - 16 * 1.1); if (x < r + 2) R(c, x, 53, 1, 3, 'rgba(20,40,80,.22)'); }
    for (let x = 6; x < 92; x += 5) R(c, x + ((x / 5) % 2), 54 + ((x / 5) % 2), 3, 1, FOAM);
    for (let k = 0; k < 6; k++) R(c, 112 + k * 2, 24 - k + (k % 2), 2, 1, FOAM), R(c, 112 + k * 2, 30 + k - (k % 2), 2, 1, FOAM);
  },
  draw(c, o) { boatDraw(c, o, BOB[f]); },
  note: 'Ferry, bow to the east. Frame ' + f + ': hull ' + (BOB[f] > 0 ? '+' : '') + BOB[f] + ' px (waterline foam does not move).' });
// brazier with 3 flame frames (1 px steps)
const FLAME = [[12, 16, 11], [13, 15, 12], [12, 17, 12]];
for (let f = 0; f < 3; f++) def4({ kind: 'brazier', variant: 'f' + f, w: 1, h: 1, floor: 'stone', card: f === 0, table: f === 0, lights: 'flame',
  under(c) { blob(c, 16, 28, 10, 'rgba(0,0,0,.25)', 2); },
  draw(c, o) {
    R(c, 9, 20, 2, 9, P.metalD); R(c, 21, 20, 2, 9, P.metalD); R(c, 15, 21, 2, 8, P.metal);
    R(c, 6, 14, 20, 7, P.metal); R(c, 6, 14, 20, 1, P.metalL); R(c, 23, 14, 3, 7, P.metalD); R(c, 8, 21, 16, 1, P.metalD);
    R(c, 7, 12, 18, 3, '#2a1c14'); R(c, 10, 12, 3, 1, '#c84a2a'); R(c, 18, 13, 2, 1, '#c84a2a');
    FLAME[f].forEach((h, i) => { const x = 10 + i * 6; R(c, x - 2, 13 - h, 5, h, '#e8702a'); R(c, x - 1, 15 - h, 3, h - 2, EM.slit); R(c, x, 17 - h, 1, h - 4, EM.lampT); });
    o.light(16, 2, 44);
  }, note: 'Brazier, flame frame ' + f + ' (tongues move 1 px; colours stay lit at night).' });
def4({ kind: 'dais', variant: '—', w: 3, h: 2, floor: 'stone',
  under(c) { R(c, 0, 60, 96, 3, 'rgba(0,0,0,.25)'); },
  draw(c) {
    R(c, 2, 2, 92, 36, '#b8b0c4');
    for (let r = 0; r < 3; r++) { const off = (r % 2) * 8; for (let sx = 2 - off; sx < 94; sx += 16) { const a = Math.max(sx, 2), b = Math.min(sx + 15, 94); R(c, a, 2 + r * 12, b - a, 1, '#d4ccde'); R(c, a, 13 + r * 12, b - a, 1, '#9a92a8'); if (sx >= 2) R(c, a, 2 + r * 12, 1, 12, '#9a92a8'); } }
    R(c, 2, 2, 92, 1, '#e2dcea'); R(c, 90, 2, 4, 36, '#968ea4');
    R(c, 2, 38, 92, 12, '#8e8698'); R(c, 2, 38, 92, 1, '#aaa2b4'); R(c, 0, 50, 96, 12, '#7a7288'); R(c, 0, 50, 96, 1, '#9a92a8'); R(c, 0, 61, 96, 1, '#5a5468');
    for (let x = 18; x < 94; x += 16) { R(c, x, 39, 1, 11, '#6e6678'); R(c, x - 8, 51, 1, 10, '#5e5870'); }
    R(c, 38, 6, 20, 56, '#6a5a8a'); R(c, 38, 6, 2, 56, '#8a7aa8'); R(c, 56, 6, 2, 56, '#4a3e62');
    R(c, 41, 6, 1, 56, '#dcaa6a'); R(c, 54, 6, 1, 56, '#dcaa6a');
    R(c, 38, 38, 20, 1, '#8a7aa8'); R(c, 38, 50, 20, 1, '#8a7aa8'); R(c, 38, 49, 20, 1, '#3e3454'); R(c, 38, 61, 20, 1, '#3e3454');
  }, note: 'Dais: top face and two steps, a runner in the island colours. The boss stands on the top face.' });
def4({ kind: 'floor_mark', variant: '—', w: 1, h: 1, floor: 'stone', walkType: 'walk',
  under(c) {
    const A = '#dcaa6a', D = '#7a5a2a';
    for (let k = 0; k <= 11; k++) for (const [sx, sy] of [[1, 1], [-1, 1], [1, -1], [-1, -1]]) { const x = 16 + sx * k - (sx < 0 ? 1 : 0), y = 16 + sy * (11 - k) - (sy < 0 ? 1 : 0); R(c, x, y, 1, 1, A); R(c, x + (sx > 0 ? 0 : 0), y + (sy > 0 ? 1 : -1), 1, 1, D); }
    for (let k = 0; k <= 5; k++) R(c, 16 - k, 11 + k, 2 * k, 1, '#6a5a8a'), R(c, 16 - k, 20 - k, 2 * k, 1, '#6a5a8a');
    for (const [x, y, w, h] of [[2, 2, 5, 1], [2, 2, 1, 5], [25, 2, 5, 1], [29, 2, 1, 5], [2, 29, 5, 1], [2, 25, 1, 5], [25, 29, 5, 1], [29, 25, 1, 5]]) R(c, x, y, w, h, A);
  }, draw() {}, note: 'Floor mark in front of the dais: stepping on it opens the battle (flat, walkable).' });
def4({ kind: 'wall_banner', variant: '—', w: 1, h: 1, floor: 'stone', walkType: 'walk', wall: 'top',
  draw(c) {
    R(c, 3, -26, 26, 3, P.woodD); R(c, 3, -26, 26, 1, P.woodL); R(c, 2, -27, 3, 4, P.metal); R(c, 27, -27, 3, 4, P.metal);
    R(c, 7, -23, 18, 40, '#6a5a8a'); R(c, 7, -23, 2, 40, '#8a7aa8'); R(c, 23, -23, 2, 40, '#4a3e62');
    R(c, 7, -23, 18, 1, '#dcaa6a'); R(c, 9, 13, 14, 1, '#dcaa6a');
    R(c, 7, 17, 6, 4, '#6a5a8a'); R(c, 19, 17, 6, 4, '#4a3e62'); R(c, 7, 17, 2, 3, '#8a7aa8');
    for (let i = 0; i < 5; i++) { R(c, 16 - i, -14 + i, 2 * i + 1, 1, '#dcaa6a'); R(c, 16 - i, -6 - i, 2 * i + 1, 1, '#dcaa6a'); }
    R(c, 15, -10, 3, 1, '#6a5a8a'); R(c, 11, 4, 11, 2, '#dcaa6a'); R(c, 13, 8, 7, 2, '#dcaa6a');
  }, note: 'Banner on the top wall face (wall=n): island colours, a stepped diamond, no symbols.' });
// building variants
function clayRoof(roof) { return (c, o, W2, rt, rb) => { for (let x = 6; x < W2 - 6; x += 8) { R(c, x, rt + 4, 2, rb - rt - 8, shade(roof, 0.2)); R(c, x + 6, rt + 4, 1, rb - rt - 8, shade(roof, -0.28)); } }; }
for (const [v, roof] of [['clay', '#c0603a'], ['clay_dark', '#a8482e']])
  NEW_KINDS.push(bdef('house_small', v, 3, 4, 1, { roof, wall: '#f3e6cc', wallH: 44, wins: [19, 77], winY: 12, chimney: 64, roofExtra: clayRoof(roof) }, { group: 'm4', note: 'Clay (terracotta) roof: pantile ridges over the M1.6 shingles.' }));
NEW_KINDS.push(bdef('building_study_room', 'clay', 5, 5, 2, {
  roof: '#c0603a', wall: '#f3e6cc', wallH: 50, wins: [30, 130], chimney: 118, roofExtra: clayRoof('#c0603a'),
  sign(c, o, cx, top, wt) { signPlate(c, cx - 12, wt + 11, 24, 11); lam(c, cx - 2, wt + 13, '#7a2e1e'); },
  extraWall(c, o, W2, py, wt) { W.bwin(c, o, 56, wt + 14); W.bwin(c, o, 104, wt + 14); },
}, { group: 'm4', note: 'Study room with a clay roof (same λ sign as the plaza study room). Interior: the M1.6 study room.' }));
function bannerOut(c, x, y) {
  R(c, x - 2, y, 22, 3, P.woodD); R(c, x, y + 3, 18, 34, '#6a5a8a'); R(c, x, y + 3, 2, 34, '#8a7aa8'); R(c, x + 16, y + 3, 2, 34, '#4a3e62');
  R(c, x, y + 3, 18, 1, '#dcaa6a'); R(c, x + 2, y + 33, 14, 1, '#dcaa6a'); R(c, x, y + 37, 6, 3, '#6a5a8a'); R(c, x + 12, y + 37, 6, 3, '#4a3e62');
  for (let i = 0; i < 5; i++) { R(c, x + 9 - i, y + 11 + i, 2 * i + 1, 1, '#dcaa6a'); R(c, x + 9 - i, y + 21 - i, 2 * i + 1, 1, '#dcaa6a'); }
  R(c, x + 8, y + 16, 3, 1, '#6a5a8a');
}
function sconce(c, o, x, y) {
  R(c, x, y, 4, 9, P.metal); R(c, x, y, 1, 9, P.metalL); R(c, x - 2, y - 2, 8, 3, P.metalD);
  R(c, x - 1, y - 9, 6, 7, '#e8702a'); R(c, x, y - 8, 4, 6, EM.slit); R(c, x + 1, y - 6, 2, 4, EM.lampT);
  o.light(x + 2, y - 5, o.night ? 26 : 0);
}
const ARENA_CFG = {
  roof: '#4a4258', wall: '#cfc6d6', stone: true, wallH: 70, wins: [], doorH: 44, doorCol: '#4a2e1c',
  extraWall(c, o, W2, py, wt) {
    for (let i = 0; i * 16 < W2 - 8; i++) { const x0 = 4 + i * 16, w = Math.min(15, W2 - 4 - x0); R(c, x0, py - 16, w, 10, i % 2 ? '#9a92a6' : '#8a8298'); R(c, x0, py - 16, w, 1, '#b4acc0'); R(c, x0 + w - 1, py - 16, 1, 10, '#6e6678'); }
    for (const sx of [20, 56, 196, 230]) { R(c, sx - 1, wt + 18, 6, 22, '#7a7288'); if (o.night) { R(c, sx, wt + 19, 4, 20, EM.slit); o.light(sx + 2, wt + 28, 16); } else R(c, sx, wt + 19, 4, 20, '#2a2630'); }
    for (const bx of [70, 168]) bannerOut(c, bx, wt + 9);
    for (const tx of [94, 156]) sconce(c, o, tx, wt + 34);
  },
  sign(c, o, cx, top, wt) { // heavy double door with iron bands, studs and a ring; stone arch above
    const x0 = cx - 15, y0 = top + 2, h = 44;
    R(c, x0 - 3, y0 - 8, 36, 8, '#a8a0b4'); R(c, x0 - 3, y0 - 8, 36, 1, '#d0c8dc'); for (const k of [6, 14, 22]) R(c, x0 - 3 + k, y0 - 8, 1, 8, '#7a7288');
    R(c, x0 - 2, y0 - 1, 34, h + 1, P.woodD); R(c, x0, y0, 30, h, '#4a2e1c');
    for (let k = 1; k < 6; k++) R(c, x0 + k * 5, y0, 1, h, '#3a2214');
    R(c, x0 + 14, y0, 2, h, '#2a180e');
    for (const by of [6, 22, 36]) { R(c, x0, y0 + by, 30, 3, P.metal); R(c, x0, y0 + by, 30, 1, P.metalL); for (let k = 2; k < 30; k += 5) R(c, x0 + k, y0 + by + 1, 1, 1, '#9a9aa8'); }
    R(c, x0 + 9, y0 + 27, 4, 4, P.metalD); R(c, x0 + 10, y0 + 28, 2, 2, '#2a2a32'); R(c, x0 + 18, y0 + 27, 4, 4, P.metalD); R(c, x0 + 19, y0 + 28, 2, 2, '#2a2a32');
  },
  roofExtra(c, o, W2, rt, rb) { for (let x = 6; x + 12 <= W2 - 2; x += 20) { R(c, x, rt - 5, 12, 8, '#5a5268'); R(c, x, rt - 5, 12, 2, '#7a7290'); R(c, x + 10, rt - 3, 2, 6, '#3e3850'); } },
};
NEW_KINDS.push(bdef('building_arena', 'jvm', 8, 6, 3, Object.assign({}, ARENA_CFG), { group: 'm4', note: 'JVM arena: stone wall over a block plinth, slate roof with merlons, banners in the island colours, wall torches (lit at night), heavy iron-banded door. Door tile local (3,5).' }));
// roaster shed (the centrepiece of the JVM drying yard): small clay-roof shed, roaster drum glowing through a wide window,
// chimney smoke in 3 frames (puffs climb in 1 px steps)
const SMOKE = [[[0, -6, 6], [3, -13, 7], [-1, -21, 8]], [[1, -7, 6], [4, -14, 7], [0, -22, 8]], [[0, -8, 6], [2, -15, 7], [1, -23, 8]]];
for (let f = 0; f < 3; f++) NEW_KINDS.push(bdef('roaster_shed', 'f' + f, 3, 3, 1, {
  roof: '#b4523a', wall: '#ead7b4', wallH: 36, wins: [], doorH: 26, doorCol: '#6a3a22', chimney: 70, roofExtra(c, o, W2, rt, rb) {
    clayRoof('#b4523a')(c, o, W2, rt, rb);
    for (const [x, y, sz] of SMOKE[f]) { const px = 75 + x + (sz >> 1), py = rt - 12 + y; blob(c, px, py, (sz >> 1) + 1, 'rgba(150,146,140,.55)', sz >> 1); blob(c, px - 1, py - 1, sz >> 1, 'rgba(232,228,222,.75)', (sz >> 1) - 1); }
  },
  extraWall(c, o, W2, py, wt) { // the roaster drum seen through a wide window: dark mouth, glowing fire under it
    R(c, 54, wt + 10, 30, 18, P.woodD); R(c, 56, wt + 12, 26, 14, '#2a1c16');
    R(c, 58, wt + 13, 22, 8, '#6a6a72'); R(c, 58, wt + 13, 22, 1, '#9a9aa4'); R(c, 66, wt + 15, 6, 4, '#3a3a42');
    R(c, 58, wt + 22, 22, 3, '#e8702a'); R(c, 61, wt + 23, 16, 2, EM.slit); o.light(69, wt + 23, o.night ? 22 : 0);
    sack(c, 8, py - 22, 12, 14);
  },
}, { group: 'm4', note: 'Roaster shed (frame ' + f + '): clay roof, roaster drum and fire behind a wide window, chimney smoke in 1 px steps.' }));
/* ======================= biome tint (generic island and arena, open question 12) =======================
   One neutral layout; the client tints it per biome (the track's, or the core's) with an exact palette swap:
   grass (4 tones), the island banner and dais runner (base, light, dark, accent), and the roofs of `variant=biome` buildings.
   The table is what palette.rs would hold. No logos: only colours. */
const TINT = {
  core:   { grass: ['#7aa84c', '#64923c', '#93bf5c', '#4f7f30'], roof: '#3f6fb0', banner: '#3f78b0', accent: '#f2c14a' },
  java:   { grass: ['#7aa84c', '#64923c', '#93bf5c', '#4f7f30'], roof: '#c0603a', banner: '#6a5a8a', accent: '#dcaa6a' },
  kotlin: { grass: ['#86a65e', '#6e8e4a', '#9cbc72', '#5a7a3a'], roof: '#6a5a9a', banner: '#8a62c8', accent: '#ffd75e' },
  python: { grass: ['#6aa84a', '#56923a', '#82c05c', '#447e2c'], roof: '#a8603a', banner: '#3a7a9a', accent: '#ffd75e' },
  jsts:   { grass: ['#a8b45a', '#909c48', '#c0c870', '#76803a'], roof: '#c8603a', banner: '#c8a02a', accent: '#2a2a35' },
  go:     { grass: ['#7aa84c', '#64923c', '#93bf5c', '#4f7f30'], roof: '#5a7aa8', banner: '#3a9ab8', accent: '#f4efe4' },
  rust:   { grass: ['#7a6a58', '#665848', '#8e7e6a', '#54463a'], roof: '#4a3a3a', banner: '#a8482e', accent: '#e8a23a' },
  cpp:    { grass: ['#8a9286', '#737a70', '#a0a89a', '#5e645a'], roof: '#5a5a66', banner: '#4a5a7a', accent: '#c8d0dc' },
  csharp: { grass: ['#5e9a7a', '#4a8264', '#74b08e', '#3a6a50'], roof: '#4a6a8a', banner: '#6a4ab0', accent: '#5ad8e8' },
  php:    { grass: ['#4a7a50', '#3a6440', '#5e9064', '#2e5034'], roof: '#3a3a4a', banner: '#5a5a9a', accent: '#c8c8e8' },
  swift:  { grass: ['#7e9a5a', '#687e48', '#94b06e', '#54683a'], roof: '#9a5a3a', banner: '#d0603a', accent: '#f4efe4' },
};
const BASE_TONES = { grass: [P.grass, P.grassD, P.grassL, P.grassT], banner: ['#6a5a8a', '#8a7aa8', '#4a3e62', '#3e3454'], accent: ['#dcaa6a'] };
const hexN = h => parseInt(h.slice(1), 16);
function tintMap(b) {
  const t = TINT[b] || TINT.core, m = new Map();
  BASE_TONES.grass.forEach((c, i) => m.set(hexN(c), hexN(t.grass[i])));
  const bt = [t.banner, shade(t.banner, 0.2), shade(t.banner, -0.28), shade(t.banner, -0.4)];
  BASE_TONES.banner.forEach((c, i) => m.set(hexN(c), hexN(bt[i])));
  m.set(hexN('#dcaa6a'), hexN(t.accent));
  for (const [k, v] of [...m]) if (k === v) m.delete(k);
  return m;
}
const TM = {};
function recolor(cv, b, inPlace) {
  const m = TM[b] || (TM[b] = tintMap(b)); if (!m.size) return cv;
  let out = cv;
  if (!inPlace) { out = document.createElement('canvas'); out.width = cv.width; out.height = cv.height; out.getContext('2d').drawImage(cv, 0, 0); }
  const c = out.getContext('2d'), id = c.getImageData(0, 0, out.width, out.height), d = id.data;
  for (let i = 0; i < d.length; i += 4) { if (!d[i + 3]) continue; const v = m.get((d[i] << 16) | (d[i + 1] << 8) | d[i + 2]); if (v != null) { d[i] = v >> 16; d[i + 1] = (v >> 8) & 255; d[i + 2] = v & 255; } }
  c.putImageData(id, 0, 0); return out;
}
const BIODEF = {};
function biomeDef(kind, b) {
  const k = kind + '|' + b; if (BIODEF[k]) return BIODEF[k];
  const roof = (TINT[b] || TINT.core).roof;
  let d;
  if (kind === 'house_small') d = bdef('house_small', 'biome-' + b, 3, 4, 1, { roof, wall: '#efe6d6', wallH: 44, wins: [19, 77], winY: 12, chimney: 64 }, { group: 'biome' });
  else if (kind === 'building_study_room') d = bdef('building_study_room', 'biome-' + b, 5, 5, 2, { roof, wall: '#efe6d6', wallH: 50, wins: [30, 130], chimney: 118,
    sign(c, o, cx, top, wt) { signPlate(c, cx - 12, wt + 11, 24, 11); lam(c, cx - 2, wt + 13, shade(roof, -0.3)); },
    extraWall(c, o, W2, py, wt) { W.bwin(c, o, 56, wt + 14); W.bwin(c, o, 104, wt + 14); } }, { group: 'biome' });
  else if (kind === 'building_arena') d = bdef('building_arena', 'biome-' + b, 8, 6, 3, Object.assign({}, ARENA_CFG, { roof: shade(roof, -0.25), wall: '#d2ccc4' }), { group: 'biome' });
  return (BIODEF[k] = d || null);
}
// swatch only (Rust, C1): forge and anvil
NEW_KINDS.push(bdef('forge', 'swatch', 3, 3, 1, {
  roof: '#3e3a3a', wall: '#6a605a', stone: true, wallH: 40, wins: [], doorH: 26, doorCol: '#2a2020', chimney: 70,
  extraWall(c, o, W2, py, wt) { R(c, 64, wt + 14, 22, 14, '#2a1c18'); R(c, 66, wt + 18, 18, 10, '#e8702a'); R(c, 68, wt + 20, 14, 8, EM.slit); R(c, 71, wt + 23, 8, 5, EM.lampT); o.light(75, wt + 22, 26); },
  roofExtra(c, o, W2, rt, rb) { for (const [x, y, s] of [[73, -22, 4], [76, -28, 5], [72, -35, 6]]) { R(c, x, rt + y, s, s, '#9a98a4'); R(c, x, rt + y, s, 1, '#c8c6d0'); } },
}, { group: 'swatch', note: 'Swatch only (Rust, C1): forge with a glowing furnace mouth and chimney smoke.' }));
def4({ group: 'swatch', kind: 'anvil', variant: '—', w: 1, h: 1, floor: 'ash',
  under(c) { R(c, 4, 27, 24, 2, 'rgba(0,0,0,.25)'); },
  draw(c) { R(c, 11, 18, 10, 10, P.woodD); R(c, 11, 18, 2, 10, P.wood); R(c, 5, 10, 22, 6, P.metal); R(c, 5, 10, 22, 1, P.metalL); R(c, 2, 11, 4, 3, P.metal); R(c, 12, 16, 8, 2, P.metalD); R(c, 9, 9, 3, 1, '#ff8a2a'); },
  note: 'Swatch only (Rust): anvil on a stump.' });

/* ======================= characters ======================= */
function lookFrom(id, l) {
  return { id: 'm4-' + id, skin: l.skin, hair: l.hair, shirt: l.shirt, pants: l.pants, cap: l.hat,
    glasses: l.glasses ? (l.glasses_color || '#2a2a35') : undefined, beard: l.beard ? (l.beard_color || shade(l.hair, -0.1)) : undefined,
    cabelo: l.hair_style === 'bald' ? 'careca' : l.hair_style === 'long' ? 'longo' : l.bun ? 'coque' : undefined, dress: !!l.dress };
}
const LOOK4 = Object.assign({}, LOOKS);
for (const list of Object.values(C4.ISLAND_MASTERS)) for (const m of list) LOOK4[m.id] = lookFrom(m.id, m.look);
LOOK4.ferryman = lookFrom('ferryman', C4.FERRYMAN);
// marker sprites (scaled by the scene zoom, so they keep the scenery's pixel size)
// "!" 6 px wide and 13 tall inside a 1 px dark outline (8×15 with it); the finished check at the same height
const BANG = ['.######.', '#yYYyyy#', '#yYYyyy#', '#yYyyyy#', '#yYyyyy#', '#yyyyyo#', '#yyyyyo#', '.#yyyo#.', '..#yo#..', '...##...', '........', '..####..', '.#yYyo#.', '.#yyoo#.', '..####..'];
const CHECK = ['.........###.', '........#ggg#', '........#gGg#', '.......#gGg#.', '.......#gGg#.', '..###.#gGg#..', '.#ggg#gGg#...', '.#gGg#gGg#...', '..#gGgGg#....', '..#gGGGg#....', '...#gGg#.....', '....#g#......', '.....#.......', '.............', '.............'];
const MPAL = { '#': INK, y: '#ffd23f', Y: '#fff3a0', o: '#d9a020', g: '#5ac86a', G: '#b8f0be' };
const MARK = {};
for (const [k, rows] of [['bang', BANG], ['check', CHECK]]) {
  const w = Math.max(...rows.map(r => r.length)), cv = document.createElement('canvas'); cv.width = w; cv.height = rows.length;
  sprite(cv.getContext('2d'), rows, MPAL, 0, 0); MARK[k] = cv;
}

/* ======================= maps ======================= */
// M4 grammar on top of the M1.6 parser: `npc <role> x,y facing=f` lines become M.npcs (file order); a bare word after the
// object's type is a flag (`dais … boss`, `floor_mark … fight`), kept as attrs[flag] = true.
function parseMap4(txt) {
  const npcs = [], lines = [];
  for (const l of txt.split('\n')) {
    const t = l.trim().split(/\s+/);
    if (t[0] === 'npc') { const [x, y] = t[2].split(',').map(Number); npcs.push({ role: t[1], x, y, facing: (t.find(k => k.startsWith('facing=')) || 'facing=down').slice(7), line: l.trim() }); continue; }
    lines.push(l);
  }
  const M = parseMap(lines.join('\n'));
  for (const o of M.objs) {
    const tk = o.line.split(/\s+/).slice(5); o.attrs = {};
    for (const k of tk) { const i = k.indexOf('='); if (i < 0) o.attrs[k] = true; else o.attrs[k.slice(0, i)] = k.slice(i + 1); }
  }
  M.npcs = npcs; M.masterSpots = npcs.filter(n => n.role === 'master'); M.ferryman = npcs.find(n => n.role === 'ferryman') || null;
  return M;
}
const MAPS4 = {
  island_jvm: parseMap4(M4MAPS.island_jvm),
  arena_jvm: parseMap4(M4MAPS.arena_jvm),
  island_generic: parseMap4(M4MAPS.island_generic),
  arena_generic: parseMap4(M4MAPS.arena_generic),
  study_room: W.MAPS.study_room,
};
// the k-th `npc master` spot of an island's map hosts the island's k-th master (content order); a master past the last spot has none
for (const [isl, list] of Object.entries(C4.ISLAND_MASTERS)) {
  const M = MAPS4[C4.GENERIC[isl] ? 'island_generic' : 'island_jvm'];
  list.forEach((m, k) => { const sp = M.masterSpots[k]; if (sp) { m.at = [sp.x, sp.y]; m.facing = sp.facing; } });
}
// plaza with the dock objects (plaza_dock.diff): the M1.6 plaza (with its Task 2b changes) plus 3 objects
(function () {
  const pl = W.MAPS.plaza, lines = M4MAPS.plaza_dock.split('\n').filter(l => /^\+ [a-z]/.test(l)).map(l => l.slice(2)), add = parseMap4('legend\n. grass\nmap\n.\nobjects\n' + lines.join('\n'));
  MAPS4.plaza = Object.assign({}, pl, { objs: pl.objs.concat(add.objs), npcs: add.npcs, masterSpots: [], ferryman: add.ferryman });
})();
function defFor4(o, M, fr) {
  const a = o.attrs;
  if (o.kind === 'boat') return DEFS.find(d => d.kind === 'boat' && d.variant === 'f' + ((fr.boat || 0) % 4));
  if (o.kind === 'roaster_shed') return DEFS.find(d => d.kind === 'roaster_shed' && d.variant === 'f' + ((fr.smoke || 0) % 3));
  if (o.kind === 'brazier') return DEFS.find(d => d.kind === 'brazier' && d.variant === 'f' + (((fr.flame || 0) + o.x + o.y) % 3));
  if (o.kind === 'drying_floor') return DEFS.find(d => d.kind === 'drying_floor' && d.variant === 'v' + (hash(o.x, o.y, 77) * 4 | 0));
  if (a.variant === 'biome') return biomeDef(o.kind, fr.biome || 'core');
  if ((o.kind === 'building_arena' || o.kind === 'building_study_room') && a.variant) return DEFS.find(d => d.kind === o.kind && d.variant === a.variant);
  return W.defFor(o, M);
}
function walkGrid(M) {
  const g = []; for (let y = 0; y < M.H; y++) for (let x = 0; x < M.W; x++) g[y * M.W + x] = M.at(x, y) !== 'water';
  for (const o of M.objs) {
    if (o.type === 'walk') continue;
    for (let y = o.y; y < o.y + o.h; y++) for (let x = o.x; x < o.x + o.w; x++) {
      if (o.attrs.porch != null && y === +o.attrs.porch) continue;
      g[y * M.W + x] = false;
    }
  }
  return (x, y) => x >= 0 && y >= 0 && x < M.W && y < M.H && g[y * M.W + x];
}
// spec 6.4: each step goes to the free neighbour closest to the target (octile), no corner cutting; ties: closest to the
// straight line start→target, then down, sideways, up (straight before diagonal). Open floor reads "diagonal until lined up, then straight".
function greedyPath(M, from, to, blocked = []) {
  const ok0 = walkGrid(M), ok = (x, y) => ok0(x, y) && !blocked.some(b => b[0] === x && b[1] === y);
  const oct = (x, y) => { const dx = Math.abs(to[0] - x), dy = Math.abs(to[1] - y); return 10 * Math.max(dx, dy) + 4 * Math.min(dx, dy); };
  const line = (x, y) => { const [ax, ay] = from, bx = to[0] - ax, by = to[1] - ay, L = Math.hypot(bx, by) || 1; return Math.abs((x - ax) * by - (y - ay) * bx) / L; };
  const ORDER = [[0, 1], [-1, 0], [1, 0], [0, -1], [-1, 1], [1, 1], [-1, -1], [1, -1]];
  const path = [from.slice()]; let [x, y] = from;
  for (let n = 0; n < 200 && (x !== to[0] || y !== to[1]); n++) {
    let best = null;
    ORDER.forEach(([dx, dy], i) => {
      const nx = x + dx, ny = y + dy;
      if (!ok(nx, ny)) return;
      if (dx && dy && (!ok(x + dx, y) || !ok(x, y + dy))) return;
      const k = [oct(nx, ny), line(nx, ny), i];
      if (oct(nx, ny) >= oct(x, y)) return;
      if (!best || k[0] < best.k[0] || (k[0] === best.k[0] && (k[1] < best.k[1] - 1e-9 || (Math.abs(k[1] - best.k[1]) < 1e-9 && k[2] < best.k[2])))) best = { k, nx, ny };
    });
    if (!best) break;
    x = best.nx; y = best.ny; path.push([x, y]);
  }
  return path;
}

/* ======================= scenes ======================= */
const SCENES = {};
function drawStoneWalls(c, M) { // same geometry as the M1.6 room walls (top face two rows, thin sides, bottom band with a gap under the door)
  const Wd = M.W * T, Hd = M.H * T, SWD = 8, BW = 24;
  for (let x = 0; x < Wd; x += T) for (const [yy, up] of [[-2 * T, 1], [-T, 0]]) {
    R(c, x, yy, T, T, '#6e6680');
    for (let r = 0; r < 4; r++) { const off = (r % 2) * 8; for (let sx = -off; sx < T; sx += 16) { const a = Math.max(sx, 0), b = Math.min(sx + 15, T); if (b <= a) continue; R(c, x + a, yy + r * 8, b - a, 7, hash(x + sx, yy + r, 4) < 0.5 ? '#7e7690' : '#766e88'); R(c, x + a, yy + r * 8, b - a, 1, '#948ca6'); } }
    if (up) R(c, x, yy, T, 5, '#2e2838');
    else { R(c, x, yy + 26, T, 6, '#4e4860'); R(c, x, yy + 26, T, 1, '#8a82a0'); }
  }
  R(c, -SWD, -2 * T, 3, Hd + 2 * T + BW, '#1e1a26'); R(c, -5, -2 * T, 5, Hd + 2 * T + BW, '#3e3850'); R(c, -5, -2 * T, 1, Hd + 2 * T + BW, '#5a5270');
  R(c, Wd, -2 * T, 5, Hd + 2 * T + BW, '#3e3850'); R(c, Wd + 4, -2 * T, 1, Hd + 2 * T + BW, '#5a5270'); R(c, Wd + 5, -2 * T, 3, Hd + 2 * T + BW, '#1e1a26');
  R(c, -SWD, Hd, Wd + 2 * SWD, BW, '#1e1a26'); R(c, -SWD, Hd, Wd + 2 * SWD, 6, '#3e3850'); R(c, -SWD, Hd, Wd + 2 * SWD, 1, '#5a5270');
  const door = M.objs.find(o => o.kind === 'door_interior' && o.y === M.H - 1);
  if (door) { c.save(); c.beginPath(); c.rect(door.x * T, Hd, T, BW); c.clip(); stoneTile(c, door.x * T, Hd, door.x, M.H); c.restore(); R(c, door.x * T - 1, Hd, 1, BW, '#3e3850'); R(c, door.x * T + T, Hd, 1, BW, '#3e3850'); }
}
// chars: { look, x, y (tiles) or px, py (world px of the tile-equivalent top-left), dir, frame, pose, role: player|master|npc|friend, name, done, seat:[x,y] }
function buildScene(id, o) {
  const key = id + '|' + JSON.stringify(o);
  if (SCENES[key]) return SCENES[key];
  const M = o.M, interior = !!o.interior, ox = interior ? 40 : 0, oy = interior ? 96 : 0;
  const cv = document.createElement('canvas'); cv.width = M.W * T + (interior ? 80 : 0); cv.height = M.H * T + (interior ? 160 : 0);
  const c = cv.getContext('2d'); c.imageSmoothingEnabled = false;
  R(c, 0, 0, cv.width, cv.height, '#0d0d12');
  c.translate(ox, oy);
  for (let y = 0; y < M.H; y++) for (let x = 0; x < M.W; x++) floorX(c, x * T, y * T, x, y, M.at(x, y), M.at, interior);
  if (interior) (o.walls === 'stone' ? drawStoneWalls : W.drawRoomWalls)(c, M);
  if (o.biome) recolor(cv, o.biome, true); // floors first, so shadows fall on the tinted ground
  const RL = d => { const r = renderLayers(d, !!o.night); if (!o.biome) return r; r._t = r._t || {}; return r._t[o.biome] || (r._t[o.biome] = { under: recolor(r.under, o.biome), upper: recolor(r.upper, o.biome), lights: r.lights }); };
  const fr = Object.assign({ biome: o.biome }, o.fr || {}), lights = [], missing = [], badFoot = [], items = [];
  for (const ob of M.objs) {
    const d = defFor4(ob, M, fr);
    if (!d) { missing.push(ob.line); continue; }
    if (d.w !== ob.w || d.h !== ob.h) badFoot.push(ob.line);
    items.push({ o: ob, d, wall: ob.attrs.wall === 'n', sitters: [] });
  }
  const chars = (o.chars || []).map(ch => Object.assign({}, ch));
  for (const ch of chars) if (ch.seat) {
    const it = items.find(i => (i.o.attrs.seats || '').split(';').some(s => s.startsWith(ch.seat[0] + ',' + ch.seat[1] + ':')));
    if (!it) { missing.push('seat ' + ch.seat); continue; }
    ch.facing = it.o.attrs.seats.split(';').find(s => s.startsWith(ch.seat[0] + ',' + ch.seat[1] + ':')).split(':')[1]; it.sitters.push(ch);
  }
  const put = (it, cvs) => c.drawImage(cvs, it.o.x * T - MX, it.o.y * T - HR + (it.wall ? -T : 0));
  const addLights = (it, r) => { for (const [lx, ly, rr] of r.lights) if (rr) lights.push([ox + it.o.x * T + lx, oy + it.o.y * T + ly - (it.wall ? T : 0), rr]); };
  for (const it of items) put(it, RL(it.d).under);
  for (const it of items.filter(i => i.wall)) { const r = RL(it.d); put(it, r.upper); addLights(it, r); }
  const list = [];
  for (const it of items) if (!it.wall) list.push({ key: (it.o.y + it.o.h) * T - (it.d.group === 'buildings' || it.o.kind.startsWith('building') || it.o.kind === 'house_small' || it.o.kind === 'roaster_shed' ? T : 0), x: it.o.x, it });
  const pos = ch => ch.px != null ? [ch.px, ch.py] : [ch.x * T, ch.y * T];
  for (const ch of chars) if (!ch.seat) { const [, py] = pos(ch); list.push({ key: py + 30, x: pos(ch)[0] / T, ch }); }
  let boss = null;
  if (o.boss) { const dais = M.objs.find(b => b.kind === 'dais'); if (dais) { boss = { dais }; list.push({ key: (dais.y + dais.h) * T + 0.5, x: dais.x + 0.5, boss }); } }
  list.sort((a, b) => a.key - b.key || a.x - b.x);
  const anchors = [];
  for (const e of list) {
    if (e.ch) {
      const ch = e.ch, [px, py] = pos(ch), cx = px + 16, fy = py + 29;
      R(c, cx - 9, fy - 1, 18, 3, 'rgba(0,0,0,.2)'); R(c, cx - 7, fy - 2, 14, 5, 'rgba(0,0,0,.12)');
      c.drawImage(spr(LOOK4[ch.look], ch.dir || 'down', ch.frame == null ? 'i' : ch.frame, ch.pose || 'stand', false), cx - 15, fy - 44);
      anchors.push({ wx: ox + cx, wy: oy + fy - 44 + 4, ch });
      continue;
    }
    if (e.boss) {
      const d = e.boss.dais, bx = d.x * T, by = d.y * T + 26 - 88, tmp = document.createElement('canvas'); tmp.width = tmp.height = 96;
      const tc = tmp.getContext('2d'); tc.drawImage(cv, ox + bx, oy + by, 96, 96, 0, 0, 96, 96);
      const BC = o.boss === true ? { fig: 'golem', pal: 'jvm' } : o.boss;
      BOSS.draw(tc, BC.fig, BOSS.PALS[BC.pal] || BOSS.palette('#7a7288', '#ffd75e'), 'idle', fr.bossF || 0, { blink: false, initials: BC.initials });
      c.drawImage(tmp, bx, by);
      if (BC.total) daisPips(c, d, BC); // the dais front step: one socket per boss of the island
      continue;
      continue;
    }
    const it = e.it, r = RL(it.d);
    put(it, r.upper); addLights(it, r);
    for (const s of it.sitters) {
      const [x, y] = s.seat, cx = x * T + 16, fy = y * T + 29 + W.SIT_DY[s.facing];
      c.drawImage(spr(LOOK4[s.look], s.facing === 'sw' ? 'down' : 'up', 'i', 'sit', false), cx - 15, fy - 44);
      if (s.facing === 'ne') { const top = HR + (W.BACK_NE[it.o.kind] || 12), cw = r.upper.width, h = r.upper.height - top; c.drawImage(r.upper, 0, top, cw, h, it.o.x * T - MX, it.o.y * T - HR + top, cw, h); }
      anchors.push({ wx: ox + cx, wy: oy + fy - 44 + 4, ch: s });
    }
  }
  c.setTransform(1, 0, 0, 1, 0, 0);
  if (o.night) nightPass(c, cv.width, cv.height, lights, interior ? '#b0a8b8' : '#8a8698');
  const sc = { cv, M, ox, oy, interior, anchors, missing, badFoot, items };
  SCENES[key] = sc;
  return sc;
}
// sockets on the dais front step, one per boss in content order: beaten = green with a check, the one on the dais now = gold,
// still to come = dark. After the last win every socket is green and the last boss stays on the dais, to fight again.
function daisPips(c, d, B) {
  const n = B.total, gap = 14, x0 = d.x * T + 48 - Math.round(((n - 1) * gap) / 2) - 3, y0 = d.y * T + 41;
  for (let i = 0; i < n; i++) {
    const x = x0 + i * gap, st = i < B.beaten ? 'won' : i === B.n - 1 ? 'now' : 'next';
    R(c, x - 1, y0 - 1, 8, 8, INK);
    const [f, l, dk] = st === 'won' ? ['#5ac86a', '#b8f0be', '#2e7a3a'] : st === 'now' ? ['#ffd23f', '#fff3a0', '#d9a020'] : ['#3e3454', '#4e4466', '#2a2438'];
    R(c, x, y0, 6, 6, f); R(c, x, y0, 6, 1, l); R(c, x, y0, 1, 6, l); R(c, x + 5, y0 + 1, 1, 5, dk); R(c, x + 1, y0 + 5, 5, 1, dk);
    if (st === 'won') { R(c, x + 1, y0 + 3, 1, 1, INK); R(c, x + 2, y0 + 4, 1, 1, INK); R(c, x + 3, y0 + 3, 1, 1, INK); R(c, x + 4, y0 + 2, 1, 1, INK); }
  }
}
// camera: whole pixels, follows the target, clamped to the map (or the room frame); a room smaller than the view is centred
function camera(sc, vw, vh, tx, ty) {
  let x0 = 0, x1 = sc.M.W * T, y0 = 0, y1 = sc.M.H * T;
  if (sc.interior) { x0 = -8; x1 = sc.M.W * T + 8; y0 = -2 * T; y1 = sc.M.H * T + 24; }
  x0 += sc.ox; x1 += sc.ox; y0 += sc.oy; y1 += sc.oy;
  const ax = (x1 - x0 <= vw) ? Math.round((x0 + x1) / 2 - vw / 2) : Math.round(Math.max(x0, Math.min(x1 - vw, sc.ox + tx - vw / 2)));
  const ay = (y1 - y0 <= vh) ? Math.round((y0 + y1) / 2 - vh / 2) : Math.round(Math.max(y0, Math.min(y1 - vh, sc.oy + ty - vh / 2)));
  return [ax, ay];
}

/* ======================= world map (native 480 × 320, shown at a whole zoom) ======================= */
// Every track is a different natural formation (table FORM). Its islands are built from a base shape per formation (cone, tapered
// capsule, ring arc, warped Voronoi cell, blocky box) roughened by fractal value noise and domain warping, with a stable seed per track.
// Everything is rasterised once (buildWorld) into pixel masks: island land, tiny islets, each group's shallows, links, boat routes.
// The map is then painted from the masks in depth bands: deep sea, shelf, shallows (track tint), reef / foam, beach, land; light
// from the top left (right and bottom shores darker, cliffs dark on south faces).
const WMW = 480, WMH = 320, NPX = WMW * WMH, SEA = '#2f6f9e';
// tint = the archipelago's frame colour (one per track, never gold: gold is "your track"); cx, cy and box are measured from its shallows
const ARCH = {
  core: { tint: '#e8dcb8' }, java: { tint: '#c8865a' }, kotlin: { tint: '#d08ae0' }, python: { tint: '#4fc08a' }, jsts: { tint: '#f29a3a' },
  go: { tint: '#e8f4ff' }, rust: { tint: '#e0503c' }, cpp: { tint: '#aeb4c2' }, csharp: { tint: '#5ad8e8' }, php: { tint: '#6f86f0' }, swift: { tint: '#f0849a' },
};
const BIOME = {
  core: { ground: '#7aa84c', d: '#64923c', roof: '#c46a52', det: ['house', 'tree', 'house'] },
  java: { ground: '#7aa84c', d: '#64923c', roof: '#c0603a', det: ['coffee', 'house', 'house', 'tree'] },
  kotlin: { ground: '#86a65e', d: '#6e8e4a', roof: '#6a5a9a', det: ['lilac', 'house', 'lilac'] },
  python: { ground: '#6aa84a', d: '#56923a', roof: '#a8603a', det: ['palm', 'house', 'palm', 'palm'] },
  jsts: { ground: '#e6cf72', d: '#cfb658', sand: '#f2e2a0', roof: '#c8603a', det: ['lighthouse', 'house', 'palm'] },
  go: { ground: '#7aa84c', d: '#64923c', sand: '#f8f4ea', wide: 1, roof: '#5a7aa8', det: ['windmill', 'house', 'windmill'] },
  rust: { ground: '#6a5a50', d: '#54463e', roof: '#4a3a3a', det: ['forge', 'forge', 'house'] },
  cpp: { ground: '#8a9286', d: '#737a70', roof: '#5a5a66', det: ['tower', 'tower', 'house'] },
  csharp: { ground: '#5e9a7a', d: '#4a8264', roof: '#4a6a8a', det: ['crystal', 'crystal', 'house'] },
  php: { ground: '#33603e', d: '#264a30', shore: '#8e8c84', roof: '#3a3a4a', det: ['house', 'house', 'tree', 'house'] },
  swift: { ground: '#7e9a5a', d: '#687e48', shore: '#8a7a68', roof: '#9a5a3a', cliff: 1, det: ['house', 'tree'] },
};
const PLAZA_DET = ['house', 'tree', 'house', 'house'];
const PAD = ['..#####..', '.#ccccc#.', '.#c###c#.', '.#c#.#c#.', '#########', '#bbbbbbb#', '#bbb#bbb#', '#bbb#bbb#', '#bbbbbbb#', '#########'];
const FLAG = ['#yy..', '#yyy#', '#yy#.', '#....', '#....', '#....', '##...'];
const PBOAT = ['....#....', '...#w#...', '..#ww#...', '.#www#...', '#########', '#rrrrrrr#', '.#rrrrr#.', '..#####..'];
const WPAL = { '#': INK, c: '#cfc8dc', b: '#f4efe4', y: '#ffd23f', w: '#f4efe4', r: '#ff6a5a' };

/* ---- noise and base shapes ---- */
const clamp = (v, a, b) => v < a ? a : v > b ? b : v;
const seedOf = id => { let s = 7; for (const ch of id) s = (s * 31 + ch.charCodeAt(0)) % 99991; return s; };
function vnoise(x, y, s) { // smooth value noise, 0..1
  const ix = Math.floor(x), iy = Math.floor(y), fx = x - ix, fy = y - iy, u = fx * fx * (3 - 2 * fx), v = fy * fy * (3 - 2 * fy);
  const a = hash(ix, iy, s), b = hash(ix + 1, iy, s), c = hash(ix, iy + 1, s), d = hash(ix + 1, iy + 1, s);
  return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v;
}
function fbm(x, y, s, sc, oct = 3) { // fractal value noise, about -1..1
  let t = 0, a = 1, n = 0, f = 1 / sc;
  for (let o = 0; o < oct; o++) { t += a * (vnoise(x * f + o * 7.31, y * f - o * 3.17, s + o * 101) - 0.5); n += a; a *= 0.5; f *= 2; }
  return 2 * t / n;
}
function rotp(x, y, cx, cy, a) { const c = Math.cos(a), s = Math.sin(a), dx = x - cx, dy = y - cy; return [dx * c + dy * s, -dx * s + dy * c]; }
function sdEll(x, y, cx, cy, rx, ry, a = 0) { const [u, v] = rotp(x, y, cx, cy, a); return (Math.hypot(u / rx, v / ry) - 1) * Math.min(rx, ry); }
function sdCap(x, y, ax, ay, bx, by, ra, rb = ra) { const dx = bx - ax, dy = by - ay, L2 = dx * dx + dy * dy || 1, t = clamp(((x - ax) * dx + (y - ay) * dy) / L2, 0, 1); return Math.hypot(x - ax - dx * t, y - ay - dy * t) - (ra + (rb - ra) * t); }
function sdBox(x, y, cx, cy, hw, hh, a = 0, r = 0) { const [u, v] = rotp(x, y, cx, cy, a), qx = Math.abs(u) - hw + r, qy = Math.abs(v) - hh + r; return Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) + Math.min(Math.max(qx, qy), 0) - r; }
const smin = (a, b, k = 3) => { const h = clamp(0.5 + 0.5 * (b - a) / k, 0, 1); return b + (a - b) * h - k * h * (1 - h); };
const bez = (P0, C, P2, t) => [(1 - t) * (1 - t) * P0[0] + 2 * t * (1 - t) * C[0] + t * t * P2[0], (1 - t) * (1 - t) * P0[1] + 2 * t * (1 - t) * C[1] + t * t * P2[1]];
const bx = (cx, cy, r, ry = r) => [cx - r, cy - ry, cx + r, cy + ry];
// a base shape (signed distance in px, < 0 = land) roughened by domain warping and fractal noise
const rough = (base, s, o = {}) => { const amp = o.amp ?? 1.2, sc = o.sc ?? 5, wa = o.warp ?? 1.5, ws = o.wsc ?? 9; return (x, y) => base(x + wa * fbm(x, y, s + 11, ws, 2), y + wa * fbm(x, y, s + 23, ws, 2)) + amp * fbm(x, y, s, sc); };
// warped Voronoi cell k of the seeds S, with a water channel of width cw(x, y) on every border, cut by the envelope env
function cellF(S, k, env, warp, cw) {
  return (x, y) => { const [u, v] = warp(x, y), dk = Math.hypot(u - S[k][0], v - S[k][1]); let g = 1e9; for (let j = 0; j < S.length; j++) if (j !== k) g = Math.min(g, (Math.hypot(u - S[j][0], v - S[j][1]) - dk) / 2); return Math.max(env(x, y), cw(x, y, u, v) / 2 - g); };
}
// chamfer distance (px) to the nearest set pixel of mask (w × h)
function dt(mask, w, h, edgeIn) {
  const INF = 1e6, d = new Float32Array(w * h), S2 = Math.SQRT2;
  for (let i = 0; i < w * h; i++) d[i] = mask[i] ? 0 : INF;
  if (edgeIn) for (let x = 0; x < w; x++) for (let y = 0; y < h; y++) if ((x === 0 || y === 0 || x === w - 1 || y === h - 1) && !mask[y * w + x]) d[y * w + x] = 1;
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const i = y * w + x; let v = d[i]; if (!v) continue;
    if (x > 0) v = Math.min(v, d[i - 1] + 1);
    if (y > 0) { v = Math.min(v, d[i - w] + 1); if (x > 0) v = Math.min(v, d[i - w - 1] + S2); if (x < w - 1) v = Math.min(v, d[i - w + 1] + S2); }
    d[i] = v;
  }
  for (let y = h - 1; y >= 0; y--) for (let x = w - 1; x >= 0; x--) {
    const i = y * w + x; let v = d[i]; if (!v) continue;
    if (x < w - 1) v = Math.min(v, d[i + 1] + 1);
    if (y < h - 1) { v = Math.min(v, d[i + w] + 1); if (x < w - 1) v = Math.min(v, d[i + w + 1] + S2); if (x > 0) v = Math.min(v, d[i + w - 1] + S2); }
    d[i] = v;
  }
  return d;
}

/* ---- the formations: real archipelagos (outlines in m4-geo.js), islands in progression order (island 1 nearest the plaza) ---- */
// Each track follows the outline of a real archipelago, north up, equirectangular projection. Tiny islands are enlarged around their
// own centre (ex) and far groups pulled closer (sh, km) so everything reads at 480 × 320; the group is then fitted into its region.
const PLAZA = [240, 160];
const polyCen = pts => { let a = 0, cx = 0, cy = 0; for (let i = 0; i < pts.length; i++) { const [x0, y0] = pts[i], [x1, y1] = pts[(i + 1) % pts.length], c = x0 * y1 - x1 * y0; a += c; cx += (x0 + x1) * c; cy += (y0 + y1) * c; } a /= 2; return Math.abs(a) < 1e-9 ? [pts.reduce((p, q) => p + q[0], 0) / pts.length, pts.reduce((p, q) => p + q[1], 0) / pts.length, 0] : [cx / 6 / a, cy / 6 / a, Math.abs(a)]; };
// signed distance (px) to a polygon: < 0 inside (even-odd), plus a minimum radius r0 around its centre so a tiny island never vanishes
function polySD(pts, grow = 0, r0 = 0, cen = null) {
  const n = pts.length;
  return (x, y) => {
    let ins = false, d = 1e9;
    for (let i = 0, j = n - 1; i < n; j = i++) {
      const [xi, yi] = pts[i], [xj, yj] = pts[j];
      if ((yi > y) !== (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi) ins = !ins;
      const dx = xj - xi, dy = yj - yi, L2 = dx * dx + dy * dy || 1e-9, t = clamp(((x - xi) * dx + (y - yi) * dy) / L2, 0, 1);
      d = Math.min(d, Math.hypot(x - xi - dx * t, y - yi - dy * t));
    }
    let v = (ins ? -d : d) - grow;
    if (Array.isArray(r0) && cen) v = Math.min(v, sdEll(x, y, cen[0], cen[1], r0[0], r0[1])); // a slot island is at least about 6 × 5 px
    else if (r0 > 0 && cen) v = Math.min(v, Math.hypot(x - cen[0], y - cen[1]) - r0);
    return v;
  };
}
// a real place fitted into a region: o.slots (8 entries: a name, '#index', '@x,y' (nearest centre, km) or an array of those for a
// multi-part island), o.deco ('rest' or a list), o.drop, o.ex {key: factor}, o.sh {key: [dx, dy] km}, o.grow {key: px}, o.region
function geoGroup(place, o) {
  const G = GEO[place], all = G.isl.map(([name, pts], k) => { const [cx, cy, a] = polyCen(pts); return { name, pts, k, cx, cy, a }; });
  const find = key => { if (key[0] === '#') return all[+key.slice(1)]; if (key[0] === '@') { const [x, y] = key.slice(1).split(',').map(Number); return all.reduce((p, q) => Math.hypot(q.cx - x, q.cy - y) < Math.hypot(p.cx - x, p.cy - y) ? q : p); } return all.find(p => p.name === key); };
  const keyOf = p => [p.name, '#' + p.k];
  const opt = (tab, p, d) => { if (!tab) return d; for (const k of keyOf(p)) if (k && tab[k] !== undefined) return tab[k]; return tab['*'] !== undefined ? tab['*'] : d; };
  const slots = o.slots.map(s => (Array.isArray(s) ? s : [s]).map(find));
  const used = new Set(slots.flat()), drop = new Set((o.drop || []).map(find));
  let decoP = o.deco === 'rest' ? all.filter(p => !used.has(p) && !drop.has(p) && p.a >= (o.decoMin || 0)) : (o.deco || []).map(find);
  const sp0 = o.spread ? find(o.spread.from) : null;
  if (sp0) for (const p of all) if (p !== sp0) { const dx = p.cx - sp0.cx, dy = p.cy - sp0.cy, d = Math.hypot(dx, dy) || 1, k = o.spread.km; o.sh = o.sh || {}; if (!(p.name && o.sh[p.name]) && !o.sh['#' + p.k]) o.sh['#' + p.k] = [dx / d * k, dy / d * k]; }
  for (const gx of o.spreadSet || []) { // a cluster of small islands spaced out around its own centre (k), so each one reads
    const ps = gx.keys.map(find), mx = ps.reduce((s2, p) => s2 + p.cx, 0) / ps.length, my = ps.reduce((s2, p) => s2 + p.cy, 0) / ps.length;
    o.sh = o.sh || {}; for (const p of ps) o.sh['#' + p.k] = [(p.cx - mx) * (gx.k - 1), (p.cy - my) * (gx.k - 1)];
  }
  const xf = p => { const f = used.has(p) && o.exSlot ? opt(o.exSlot, p, opt(o.ex, p, 1)) : opt(o.ex, p, 1), sh = opt(o.sh, p, [0, 0]); return p.pts.map(([x, y]) => [p.cx + (x - p.cx) * f + sh[0], p.cy + (y - p.cy) * f + sh[1]]); };
  const K = new Map(); for (const p of [...used, ...decoP]) K.set(p, xf(p));
  let b = [1e9, 1e9, -1e9, -1e9]; for (const p of (o.fitAll === false ? used : K.keys())) for (const [x, y] of K.get(p)) b = [Math.min(b[0], x), Math.min(b[1], y), Math.max(b[2], x), Math.max(b[3], y)];
  const [r0, r1, r2, r3] = o.region, s = o.s || Math.min((r2 - r0) / (b[2] - b[0]), (r3 - r1) / (b[3] - b[1]));
  const ox = o.at ? o.at[0] : r0 + ((r2 - r0) - (b[2] - b[0]) * s) / 2, oy = o.at ? o.at[1] : r1 + ((r3 - r1) - (b[3] - b[1]) * s) / 2;
  const P = ([x, y]) => [ox + (x - b[0]) * s, oy + (y - b[1]) * s];
  const toPx = p => K.get(p).map(P);
  const spec = (parts, relief, grow, r0px) => {
    const big = parts.reduce((p, q2) => q2.a > p.a ? q2 : p); // in a multi-part island only the largest part gets the minimum size
    const fs = parts.map(p => { const q = toPx(p), c = P([p.cx + opt(o.sh, p, [0, 0])[0], p.cy + opt(o.sh, p, [0, 0])[1]]); return { q, f: polySD(q, opt(o.grow, p, grow), p === big ? r0px : Math.min(1.2, +r0px || 1.2), c) }; });
    let bb = [1e9, 1e9, -1e9, -1e9]; for (const { q } of fs) for (const [x, y] of q) bb = [Math.min(bb[0], x), Math.min(bb[1], y), Math.max(bb[2], x), Math.max(bb[3], y)];
    const m = 3 + (Array.isArray(r0px) ? r0px[0] : Math.max(0, r0px));
    return { F: fs.length === 1 ? fs[0].f : (x, y) => { let v = 1e9; for (const { f } of fs) v = Math.min(v, f(x, y)); return v; }, box: [bb[0] - m, bb[1] - m, bb[2] + m, bb[3] + m], relief, multi: fs.length > 1 };
  };
  const rel = i => Array.isArray(o.relief) ? o.relief[i] : o.relief;
  const out = { isl: slots.map((parts, i) => spec(parts, rel(i), o.growAll || 0, [3.2, 2.7])), deco: decoP.map(p => spec([p], 'deco', 0, o.decoR ?? 0.7)), reach: o.reach || 5, lab: o.lab, s, P };
  out.cen = key => { const p = find(key); return P([p.cx + opt(o.sh, p, [0, 0])[0], p.cy + opt(o.sh, p, [0, 0])[1]]); };
  out.slotCen = slots.map(parts => { let x = 0, y = 0, a = 0; for (const p of parts) { const c = out.cen('#' + p.k), w = p.a + 1e-6; x += c[0] * w; y += c[1] * w; a += w; } return [x / a, y / a]; });
  return out;
}
// distance from (x, y) to a polyline (and which side: > 0 on the right of the walking direction)
function polyline(pts) {
  return (x, y) => { let best = 1e9, sd = 0; for (let j = 0; j + 1 < pts.length; j++) { const [ax, ay] = pts[j], [bx2, by2] = pts[j + 1], dx = bx2 - ax, dy = by2 - ay, L2 = dx * dx + dy * dy || 1, t = clamp(((x - ax) * dx + (y - ay) * dy) / L2, 0, 1), d = Math.hypot(x - ax - dx * t, y - ay - dy * t); if (d < best) { best = d; sd = dx * (y - ay) - dy * (x - ax); } } return [best, sd]; };
}
const FORM = {
  // Fernando de Noronha: the main island (JVM) long SW-NE, then the islets around it; Dois Irmaos (two cones) off the NW shore
  java() {
    const f = geoGroup('noronha', { region: [8, 10, 150, 88], minR: 1.7, reach: 5, lab: [70, 6],
      slots: ['Fernando de Noronha', 'Ilha do Morro do Leão', 'Ilha Cabeluda', 'Ilha do Frade', 'Ilha Rasa', 'Ilha Sela Gineta', 'Ilha do Meio', 'Ilha Rata'],
      deco: 'rest', drop: ['#22', '#23', '#24', '#26'], decoR: 0.9, spread: { from: 'Fernando de Noronha', km: 0.8 }, sh: { 'Ilha Sela Gineta': [1.2, -0.1] },
      ex: { 'Fernando de Noronha': 1, 'Ilha Rata': 1.6, 'Ilha do Meio': 2.4, '*': 3.2 },
      relief: ['shield', 'rock', 'rock', 'rock', 'rock', 'rock', 'low', 'low'] });
    // Dois Irmaos: two small cones side by side (the real pair is 150 m apart: drawn apart enough to read as two)
    const a = f.cen('#22'), c = f.cen('#23'), m0 = f.cen('Fernando de Noronha'), px0 = (a[0] + c[0]) / 2, py0 = (a[1] + c[1]) / 2, dd = Math.hypot(px0 - m0[0], py0 - m0[1]) || 1;
    const mx = px0 + (px0 - m0[0]) / dd * 4, my = py0 + (py0 - m0[1]) / dd * 4; // just off the shore, on the same side as the real pair
    f.cones = [[mx - 2.6, my + 0.8], [mx + 2.6, my - 0.8]];
    f.deco.push(...f.cones.map(([x, y]) => ({ F: (X, Y) => Math.hypot(X - x, Y - y) - 2.1, box: bx(x, y, 4) })));
    const m = f.cen('Fernando de Noronha'); // the sandbars go round the main island, not over it
    f.ctrl = (A, B) => { const M = [(A[0] + B[0]) / 2, (A[1] + B[1]) / 2], dx = M[0] - m[0], dy = M[1] - m[1], d = Math.hypot(dx, dy) || 1, L = Math.hypot(B[0] - A[0], B[1] - A[1]); return [M[0] + dx / d * L * 0.7, M[1] + dy / d * L * 0.7]; };
    return f;
  },
  // Clew Bay: drowned drumlins in the inner bay (east), Clare Island guarding the mouth (moved 15 km in so the bay fits)
  kotlin() {
    const f = geoGroup('clew', { region: [150, 10, 236, 86], minR: 1.5, reach: 4, lab: [192, 6],
      slots: ['Annagh Island', 'Illanataggart', 'Collanmore', 'Inishnakillew', 'Rosbarnagh Island', 'Inishgowla', 'Inishbee', 'Clare Island'],
      deco: 'rest', decoMin: 0.04, sh: { 'Clare Island': [15, -1] }, ex: { 'Clare Island': 1, '*': 1.3 }, exSlot: { 'Clare Island': 1, '*': 2.1 }, decoR: 0.6, relief: 'drumlin' });
    const cs = f.slotCen.slice(0, 7), xs = cs.map(p => p[0]), ys = cs.map(p => p[1]);
    const bay = [(Math.min(...xs) + Math.max(...xs)) / 2, (Math.min(...ys) + Math.max(...ys)) / 2, (Math.max(...xs) - Math.min(...xs)) / 2 + 6, (Math.max(...ys) - Math.min(...ys)) / 2 + 6];
    f.src = (x, y) => sdEll(x, y, ...bay) < 0;
    return f;
  },
  // Parnaiba delta: Ilha Grande de Santa Isabel, the small islands between the river mouths, Ilha do Caju to the west
  python() {
    const f = geoGroup('parnaiba', { region: [246, 14, 328, 84], minR: 2, reach: 5, lab: [286, 8],
      slots: ['Ilha Grande de Santa Isabel', '#8', '#4', '#2', '#6', '#3', '#7', 'Ilha do Caju'],
      deco: 'rest', decoMin: 0.02, decoR: 0.6, drop: ['Ilha do Meio', 'Ilha do Guará', '#14', '#20', '#21', '#23'], ex: { 'Ilha Grande de Santa Isabel': 1, 'Ilha do Caju': 1, '*': 2 },
      spreadSet: [{ keys: ['#2', '#3', '#4', '#6', '#7', '#8', '#10', '#11', '#12', '#13', '#15', '#16', '#17', '#18', '#19', '#22'], k: 2.1 }], relief: 'flat' });
    const ys = f.slotCen.map(p => p[1]), top = Math.min(...ys) - 2;
    f.zone = (x, y, dl) => { // channels between islands (land on both sides within 5 px), the river plume out to sea (north)
      const L = (X, Y) => { const i = Math.round(Y) * WMW + Math.round(X); return X >= 0 && Y >= 0 && X < WMW && Y < WMH && own[i] !== -1 && ISLALL[own[i]].t.id === 'python'; };
      const ray = (dx, dy) => { for (let k = 1; k <= 5; k++) if (L(x + dx * k, y + dy * k)) return 1; return 0; };
      if ((ray(1, 0) && ray(-1, 0)) || (ray(0, 1) && ray(0, -1)) || (ray(1, 1) && ray(-1, -1)) || (ray(1, -1) && ray(-1, 1))) return 'channel';
      return y < top + 6 && dl > 1.5 ? 'plume' : null;
    };
    return f;
  },
  // Frisian (Wadden) islands: Texel to Norderney, long sandy barrier islands; the Wadden flats behind (south of) the chain
  jsts() {
    const f = geoGroup('frisian', { region: [340, 6, 478, 72], minR: 1.4, reach: 4, lab: [420, 6],
      slots: ['Texel', 'Vlieland', 'Terschelling', 'Ameland', 'Schiermonnikoog', 'Borkum', 'Juist', 'Norderney'],
      deco: 'rest', decoR: 0.8, grow: { '*': 1, Texel: 0.6 }, ex: { Griend: 2.5, Rottumeroog: 1.6, Memmert: 1.6, Richel: 1.8 }, relief: 'strip' });
    const chain = polyline(f.slotCen), x0 = f.slotCen[0][0] - 4, x1 = f.slotCen[7][0] + 8;
    const sound = (x, y) => { if (x < x0 || x > x1) return false; const [d, sd] = polyline(f.slotCen)(x, y); return sd > 0 && d < 10 + 2 * fbm(x, y, 41, 10, 2); };
    void chain;
    f.src = sound; f.zone = (x, y, dl) => sound(x, y) && dl > 2 ? 'sound' : null;
    return f;
  },
  // Tetiaroa: an atoll, a ring of motus on the reef around the lagoon; the order goes clockwise from Onetahi (west)
  go() {
    const f = geoGroup('tetiaroa', { region: [402, 100, 474, 176], minR: 1.6, reach: 4, lab: [470, 138],
      slots: ['Onetahi', 'Honuea', 'Tiaruanu', 'Motu Hiraanae', 'Horoatera', 'Motu One', 'Reiono', 'Rimatu’u'],
      deco: 'rest', decoR: 0.8, ex: { '*': 1.25 }, relief: 'islet' });
    const ps = f.slotCen, cx = ps.reduce((p, q) => p + q[0], 0) / 8, cy = ps.reduce((p, q) => p + q[1], 0) / 8;
    const ring = th => { // the reef ring: radius at angle th, interpolated between the motus
      const pts = ps.map(([x, y]) => [Math.atan2(y - cy, x - cx), Math.hypot(x - cx, y - cy)]).sort((p, q) => p[0] - q[0]);
      for (let k = 0; k < pts.length; k++) { const a = pts[k], b2 = pts[(k + 1) % pts.length], a1 = b2[0] + (k + 1 === pts.length ? 2 * Math.PI : 0); let t = th; if (t < a[0]) t += 2 * Math.PI; if (t >= a[0] && t <= a1) return a[1] + (b2[1] - a[1]) * (t - a[0]) / (a1 - a[0]); }
      return pts[0][1];
    };
    const radial = (x, y) => { const th = Math.atan2(y - cy, x - cx); return [th, Math.hypot(x - cx, y - cy) - ring(th)]; };
    f.src = (x, y) => radial(x, y)[1] < 2;
    f.zone = (x, y) => { const [, r] = radial(x, y); return Math.abs(r) < 1.6 ? 'reef' : r < -1.6 ? 'lagoon' : null; };
    f.ctrl = (A, B) => { const M = [(A[0] + B[0]) / 2, (A[1] + B[1]) / 2], th = Math.atan2(M[1] - cy, M[0] - cx), R = ring(th) + 1.5; return [2 * (cx + Math.cos(th) * R) - M[0], 2 * (cy + Math.sin(th) * R) - M[1]]; };
    return f;
  },
  // Lesser Antilles: Montserrat to Grenada, the volcanic arc bowed out to the east (Atlantic), Guadeloupe's two wings, the Grenadines
  rust() {
    const gren = ['Bequia', 'Mustique', 'Canouan', 'Mayreau', 'Union Island', 'Carriacou'];
    const f = geoGroup('antilles', { region: [410, 188, 476, 316], minR: 1.6, reach: 4, lab: [476, 246],
      slots: ['Montserrat', ['Basse-Terre', 'Grande-Terre'], 'Dominica', 'Martinique', 'Saint Lucia', 'Saint Vincent', gren, 'Grenada'],
      deco: 'rest', decoR: 0.8, ex: { Montserrat: 1.8, Bequia: 2, Mustique: 2.2, Canouan: 2.2, Mayreau: 2.4, 'Union Island': 2.2, Carriacou: 1.6, 'Terre-de-Haut': 2, 'Terre-de-Bas': 2, 'La Désirade': 1.5, '*': 1.3 },
      grow: { '*': 0.6 }, relief: 'cone' });
    return f;
  },
  // Azores: Flores and Corvo (west), the central group (Faial, Pico, Sao Jorge, Terceira; Graciosa north), Sao Miguel and Santa Maria
  // (east); the west and east pairs are pulled in toward the centre
  cpp() {
    return geoGroup('azores', { region: [258, 248, 404, 314], minR: 1.6, reach: 5, lab: [336, 318],
      slots: ['Ilha das Flores', 'Ilha do Corvo', 'Ilha do Faial', 'Ilha do Pico', 'Ilha de São Jorge', 'Ilha Terceira', 'Ilha de São Miguel', 'Ilha de Santa Maria'],
      deco: ['Ilha Graciosa'], sh: { 'Ilha das Flores': [170, 70], 'Ilha do Corvo': [170, 70], 'Ilha de São Miguel': [-90, -60], 'Ilha de Santa Maria': [-90, -100], 'Ilha Graciosa': [0, 16] },
      ex: { 'Ilha do Corvo': 2.2, 'Ilha das Flores': 1.4, 'Ilha Graciosa': 1.6, 'Ilha de Santa Maria': 1.3, 'Ilha do Faial': 1.2 }, decoR: 1,
      relief: ['block', 'cone', 'cone', 'cone', 'block', 'shield', 'shield', 'block'] });
  },
  // Isles of Scilly: St Martin's (nearest the plaza), Tean, Tresco, Bryher, Samson, Annet, St Agnes with Gugh (tied by its sand bar), St Mary's;
  // the islands stand round shallow sand flats, the links are sand bars
  csharp() {
    const f = geoGroup('scilly', { region: [142, 240, 232, 314], minR: 1.6, reach: 5, lab: [190, 318],
      slots: ["St Martin's", 'Teän', 'Tresco', 'Bryher', 'Samson', 'Annet', ['St Agnes', 'Gugh'], "St Mary's"],
      deco: 'rest', decoMin: 0.004, decoR: 0.7, ex: { Annet: 1.4, Teän: 1.5, Samson: 1.2 }, relief: 'round' });
    const cs = f.slotCen, cx = cs.reduce((p, q) => p + q[0], 0) / 8, cy = cs.reduce((p, q) => p + q[1], 0) / 8;
    f.hook = [cx, cy];
    f.zone = (x, y, dl) => Math.hypot(x - cx, y - cy) < 14 && dl > 1.5 ? 'sound' : null;
    return f;
  },
  // Stockholm outer archipelago (Moja, Runmaro, Vindo): forested rocky islands among many skerries; the order winds from the north-east round to the north-west
  php() {
    return geoGroup('stockholm', { region: [40, 232, 150, 316], minR: 1.6, reach: 3, lab: [94, 318],
      slots: ['Möja', 'Bockö-Storö', 'Harö', 'Sandön', 'Runmarö', 'Djurö', 'Vindö', 'Svartsö'],
      deco: 'rest', decoMin: 0.03, decoR: 0.6, relief: 'rock' });
  },
  // Madeira: the high main island with dark cliffs on its south face, Porto Santo (NE) with its islets, the Desertas (SE), the
  // Selvagens (far south, pulled up about 230 km)
  swift() {
    return geoGroup('madeira', { region: [8, 104, 140, 220], minR: 1.6, reach: 4, lab: [64, 100],
      slots: ['Ilha da Madeira', 'Ilhéu da Cal', 'Porto Santo', 'Ilhéu de Cima', 'Ilhéu Chão', 'Deserta Grande', 'Ilha do Bugio', 'Selvagem Grande'],
      deco: ['Selvagem Pequena', 'Ilhéu de Fora'], sh: { 'Ilhéu de Cima': [2.5, 0], 'Selvagem Grande': [-40, -230], 'Selvagem Pequena': [-40, -230], 'Ilhéu de Fora': [-40, -230] },
      ex: { 'Ilha da Madeira': 1, 'Porto Santo': 1.1, 'Deserta Grande': 1.6, 'Ilha do Bugio': 1.8, 'Ilhéu Chão': 2.6, 'Ilhéu da Cal': 2, 'Ilhéu de Cima': 3, 'Selvagem Grande': 3, 'Selvagem Pequena': 3.5, 'Ilhéu de Fora': 3.5 }, decoR: 0.9,
      relief: ['shield', 'shield', 'rock', 'rock', 'rock', 'rock', 'rock', 'rock'] });
  },
};

/* ---- build: rasterise everything once ---- */
const own = new Int16Array(NPX).fill(-1);  // island index per pixel
const deco = new Int8Array(NPX).fill(-1);  // tiny islets / skerries: group index
const gid = new Int8Array(NPX).fill(-1);   // shallows owner (group index)
const linkPx = new Uint8Array(NPX), routePx = new Uint8Array(NPX);
const GROUPS = C4.TRACKS.map(t => t.id), GI = id => GROUPS.indexOf(id);
const ISLALL = [], LINKS = [], ROUTES = {}, CONFLICT = [];
const F = {}; // the built formation per track
function rasterIsland(I, spec) {
  const idx = ISLALL.length; ISLALL.push(I);
  const [x0, y0, x1, y1] = spec.box, pts = [], tid = I.t.id;
  for (let y = Math.max(0, Math.floor(y0)); y <= Math.min(WMH - 1, Math.ceil(y1)); y++) for (let x = Math.max(0, Math.floor(x0)); x <= Math.min(WMW - 1, Math.ceil(x1)); x++) {
    if (spec.F(x + 0.5, y + 0.5) >= 0) continue;
    const i = y * WMW + x; let near = -1;
    for (let dy = -1; dy <= 1 && near < 0; dy++) for (let dx = -1; dx <= 1; dx++) { const X = x + dx, Y = y + dy; if (X < 0 || Y < 0 || X >= WMW || Y >= WMH) continue; const o = own[Y * WMW + X]; if (o !== -1 && o !== idx) { near = o; break; } }
    if (near >= 0) { if (ISLALL[near].t.id !== tid) CONFLICT.push([idx, near]); continue; } // a 1 px channel to any island already drawn
    pts.push(i);
  }
  // keep the largest 8-connected piece (all pieces of a multi-part island: Guadeloupe, the Grenadines, St Agnes with Gugh)
  const set = new Set(pts), seen = new Set(); let best = [], allC = [];
  for (const p of pts) { if (seen.has(p)) continue; const comp = [p], st = [p]; seen.add(p); while (st.length) { const q = st.pop(), qx = q % WMW, qy = (q / WMW) | 0; for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) { const n = (qy + dy) * WMW + qx + dx; if (qx + dx < 0 || qx + dx >= WMW || !set.has(n) || seen.has(n)) continue; seen.add(n); comp.push(n); st.push(n); } } if (comp.length > best.length) best = comp; if (comp.length >= 3) allC.push(...comp); }
  if (spec.multi) best = allC;
  for (const p of best) own[p] = idx;
  I.idx = idx; I.px = best; I.relief = spec.relief; I.spec = spec;
  return I;
}
function measure(I) { // local grids (land, depth inside, distance outside), pole of the island, extents, marker spots
  let a = 1e9, b = 1e9, c = -1, d = -1;
  for (const p of I.px) { const x = p % WMW, y = (p / WMW) | 0; a = Math.min(a, x); b = Math.min(b, y); c = Math.max(c, x); d = Math.max(d, y); }
  const m = 4, x0 = a - m, y0 = b - m, w = c - a + 1 + 2 * m, h = d - b + 1 + 2 * m, lm = new Uint8Array(w * h);
  for (const p of I.px) lm[((p / WMW | 0) - y0) * w + (p % WMW) - x0] = 1;
  const inv = lm.map(v => v ? 0 : 1), ld = dt(inv, w, h), od = dt(lm, w, h);
  let md = 0, px = 0, py = 0, bc = 1e9; const ccx = (a + c) / 2, ccy = (b + d) / 2;
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const v = ld[y * w + x]; if (!lm[y * w + x]) continue; const dc = Math.hypot(x0 + x - ccx, y0 + y - ccy); if (v > md + 0.01 || (Math.abs(v - md) <= 0.01 && dc < bc)) { md = v; px = x0 + x; py = y0 + y; bc = dc; } }
  Object.assign(I, { gx: x0, gy: y0, gw: w, gh: h, lm, ld, od, maxd: md, x: px, y: py, rx: (c - a + 1) / 2, ry: (d - b + 1) / 2, area: I.px.length, bx0: a, by0: b, bx1: c, by1: d });
  I.land = (X, Y) => { const x = X - x0, y = Y - y0; return x >= 0 && y >= 0 && x < w && y < h && lm[y * w + x] === 1; };
  I.topAt = X => { for (let Y = b; Y <= d; Y++) if (I.land(X, Y)) return Y; return b; };
}
function edgePx(I) { const out = []; for (const p of I.px) { const x = p % WMW, y = (p / WMW) | 0; if (!I.land(x - 1, y) || !I.land(x + 1, y) || !I.land(x, y - 1) || !I.land(x, y + 1)) out.push([x, y]); } return out; }
function lineHits(ax, ay, bx2, by2, okSet) { // land pixels (island indexes) a straight segment crosses, besides okSet
  const L = Math.ceil(Math.hypot(bx2 - ax, by2 - ay) * 2), hit = new Set();
  for (let k = 0; k <= L; k++) { const x = Math.round(ax + (bx2 - ax) * k / L), y = Math.round(ay + (by2 - ay) * k / L); if (x < 0 || y < 0 || x >= WMW || y >= WMH) continue; const o = own[y * WMW + x]; if (o !== -1 && !okSet.has(o)) hit.add(o); }
  return hit;
}
// Santorini (the shared core) around the plaza: Nea Kameni is the plaza, the caldera rim (Thira, Thirasia, Aspronisi) is cut into one
// piece per core island (12 since core Linux Task 2), clockwise from the piece nearest the plaza, where the boat routes leave and, if needed, across its longest pieces (short wooden bridges join them)
const CS = 6.8; // px per km
function santorini() {
  const all = GEO.santorini.isl.map(([n, pts]) => ({ n, pts, c: polyCen(pts) })), nk = all[3];
  const toP = ([x, y]) => [PLAZA[0] + (x - nk.c[0]) * CS, PLAZA[1] + (y - nk.c[1]) * CS];
  const q = (p, f) => p.pts.map(([x, y]) => toP([p.c[0] + (x - p.c[0]) * f, p.c[1] + (y - p.c[1]) * f]));
  const box = Q => { let b = [1e9, 1e9, -1e9, -1e9]; for (const [x, y] of Q) b = [Math.min(b[0], x), Math.min(b[1], y), Math.max(b[2], x), Math.max(b[3], y)]; return [b[0] - 3, b[1] - 3, b[2] + 3, b[3] + 3]; };
  const sp = (Q, r0) => ({ F: polySD(Q, 0, r0, polyCen(Q)), box: box(Q) });
  return { plaza: Object.assign(sp(q(nk, 1.9)), { relief: 'plaza' }), rim: [sp(q(all[0], 1)), sp(q(all[1], 1)), sp(q(all[2], 2.4), 1.5)], deco: [sp(q(all[4], 1.4), 1)] };
}
function buildWorld() {
  const byTrack = {}, SA = santorini(), core = C4.TRACKS.find(t => t.id === 'core');
  // 1. the plaza and every track's islands
  const P0 = rasterIsland({ t: core, isl: null, plaza: true }, SA.plaza);
  for (const t of C4.TRACKS) {
    if (t.id === 'core') continue;
    const f = F[t.id] = FORM[t.id]();
    byTrack[t.id] = t.islands.map((isl, i) => rasterIsland({ t, isl, i }, f.isl[i]));
  }
  ISLALL.forEach(measure);
  P0.x = PLAZA[0]; P0.y = PLAZA[1];
  // 2. boat routes: straight from the plaza to each island 1
  for (const t of C4.TRACKS) {
    if (t.id === 'core') continue;
    const J = byTrack[t.id][0], ang = Math.atan2(J.y - PLAZA[1], J.x - PLAZA[0]), ux = Math.cos(ang), uy = Math.sin(ang);
    let r0 = 0; while (P0.land(Math.round(PLAZA[0] + ux * r0), Math.round(PLAZA[1] + uy * r0))) r0 += 0.5;
    const D = Math.hypot(J.x - PLAZA[0], J.y - PLAZA[1]); let r1 = D; while (r1 > r0 && J.land(Math.round(PLAZA[0] + ux * r1), Math.round(PLAZA[1] + uy * r1))) r1 -= 0.5;
    ROUTES[t.id] = [PLAZA[0] + ux * (r0 + 3), PLAZA[1] + uy * (r0 + 3), PLAZA[0] + ux * (r1 - 1), PLAZA[1] + uy * (r1 - 1)];
  }
  // 3. the caldera rim: the real outline, with a water gap where each route leaves, cut into one piece per core island (NCORE = 12)
  const NCORE = core.islands.length;
  const rim = new Uint8Array(NPX);
  for (const s of SA.rim) { const [x0, y0, x1, y1] = s.box; for (let y = Math.max(0, Math.floor(y0)); y <= Math.min(WMH - 1, y1); y++) for (let x = Math.max(0, Math.floor(x0)); x <= Math.min(WMW - 1, x1); x++) if (s.F(x + 0.5, y + 0.5) < 0) rim[y * WMW + x] = 1; }
  const segD = (x, y, ax, ay, bx2, by2) => { const dx = bx2 - ax, dy = by2 - ay, L2 = dx * dx + dy * dy || 1, t = clamp(((x - ax) * dx + (y - ay) * dy) / L2, 0, 1); return Math.hypot(x - ax - dx * t, y - ay - dy * t); };
  const cutAlong = (ax, ay, bx2, by2, hw) => { for (let i = 0; i < NPX; i++) if (rim[i] && segD(i % WMW + 0.5, ((i / WMW) | 0) + 0.5, ax, ay, bx2, by2) < hw) rim[i] = 0; };
  { // keep a band of even width along the caldera's inner shore: the rim reads as a crescent round the plaza, not as one big island
    const NA0 = 720, R0 = new Float32Array(NA0).fill(1e9);
    for (let i = 0; i < NPX; i++) if (rim[i]) { const dx = i % WMW + 0.5 - PLAZA[0], dy = ((i / WMW) | 0) + 0.5 - PLAZA[1], k = Math.floor((Math.atan2(dy, dx) + Math.PI) / (2 * Math.PI) * NA0) % NA0; R0[k] = Math.min(R0[k], Math.hypot(dx, dy)); }
    for (let i = 0; i < NPX; i++) if (rim[i]) { const x = i % WMW, y = (i / WMW) | 0, dx = x + 0.5 - PLAZA[0], dy = y + 0.5 - PLAZA[1], k = Math.floor((Math.atan2(dy, dx) + Math.PI) / (2 * Math.PI) * NA0) % NA0; let r0 = 1e9; for (let j = -3; j <= 3; j++) r0 = Math.min(r0, R0[(k + j + NA0) % NA0]); if (Math.hypot(dx, dy) > r0 + 10 + 2.5 * fbm(x, y, 313, 6, 2)) rim[i] = 0; }
  }
  for (const id in ROUTES) { const [, , bx2, by2] = ROUTES[id]; cutAlong(PLAZA[0], PLAZA[1], bx2, by2, 2.7); }
  for (let i = 0; i < NPX; i++) if (rim[i]) { const x = i % WMW, y = (i / WMW) | 0; for (let dy = -2; dy <= 2; dy++) for (let dx = -2; dx <= 2; dx++) { const X = x + dx, Y = y + dy; if (X >= 0 && Y >= 0 && X < WMW && Y < WMH && own[Y * WMW + X] !== -1) rim[i] = 0; } }
  const comps = () => { const seen = new Uint8Array(NPX), out = []; for (let i = 0; i < NPX; i++) { if (!rim[i] || seen[i]) continue; const c = [i], st = [i]; seen[i] = 1; while (st.length) { const p = st.pop(), x = p % WMW, y = (p / WMW) | 0; for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) { const n = (y + dy) * WMW + x + dx; if (x + dx < 0 || x + dx >= WMW || y + dy < 0 || y + dy >= WMH || !rim[n] || seen[n]) continue; seen[n] = 1; c.push(n); st.push(n); } } out.push(c); } return out.sort((p, q2) => q2.length - p.length); };
  const angOf = p => Math.atan2(((p / WMW) | 0) + 0.5 - PLAZA[1], p % WMW + 0.5 - PLAZA[0]);
  let cs = comps();
  for (let guard = 0; (cs.filter(c => c.length >= 45).length < NCORE || cs[0].length > P0.area * 0.6) && guard < 20; guard++) { // split the longest piece across the rim, at its middle, until NCORE pieces and none near the plaza's size
    const c = cs[0], a0 = angOf(c[0]), rel = c.map(p => { let d = angOf(p) - a0; while (d > Math.PI) d -= 2 * Math.PI; while (d < -Math.PI) d += 2 * Math.PI; return d; }).sort((p, q2) => p - q2);
    const am = a0 + (rel[0] + rel[rel.length - 1]) / 2, ux = Math.cos(am), uy = Math.sin(am);
    for (const p of c) { const dx = p % WMW + 0.5 - PLAZA[0], dy = ((p / WMW) | 0) + 0.5 - PLAZA[1]; if (dx * ux + dy * uy > 0 && Math.abs(-dx * uy + dy * ux) < 1.6) rim[p] = 0; }
    cs = comps();
  }
  const pieces = cs.filter(c => c.length >= 45).slice(0, NCORE), crumbs = cs.filter(c => !pieces.includes(c)); // slivers and any extra pieces stay as unlinked rocks
  const cen = c => { let x = 0, y = 0; for (const p of c) { x += p % WMW; y += (p / WMW) | 0; } return [x / c.length, y / c.length]; };
  const near = c => Math.min(...c.map(p => Math.hypot(p % WMW - PLAZA[0], ((p / WMW) | 0) - PLAZA[1])));
  const start = pieces.reduce((p, q2) => near(q2) < near(p) ? q2 : p), aS = Math.atan2(cen(start)[1] - PLAZA[1], cen(start)[0] - PLAZA[0]);
  const angRel = c => { let d = Math.atan2(cen(c)[1] - PLAZA[1], cen(c)[0] - PLAZA[0]) - aS; while (d < 0) d += 2 * Math.PI; return d; };
  pieces.sort((p, q2) => angRel(p) - angRel(q2)); // clockwise from the piece nearest the plaza
  byTrack.core = core.islands.map((isl, i) => { const S = new Set(pieces[i]); let b = [1e9, 1e9, -1e9, -1e9]; for (const p of pieces[i]) { const x = p % WMW, y = (p / WMW) | 0; b = [Math.min(b[0], x), Math.min(b[1], y), Math.max(b[2], x), Math.max(b[3], y)]; } return rasterIsland({ t: core, isl, i }, { F: (x, y) => S.has(Math.floor(y) * WMW + Math.floor(x)) ? -1 : 1, box: b, relief: 'rim' }); });
  byTrack.core.forEach(measure);
  // the inner shore of the rim, by angle (gaps filled from both sides): the deep caldera is inside it
  const NA = 360, RA = new Float32Array(NA).fill(NaN);
  for (let k = 0; k < NA; k++) { const th = k / NA * 2 * Math.PI - Math.PI, ux = Math.cos(th), uy = Math.sin(th); let r = 0; while (P0.land(Math.round(PLAZA[0] + ux * r), Math.round(PLAZA[1] + uy * r))) r += 0.5; for (; r < 110; r += 0.5) { const X = Math.round(PLAZA[0] + ux * r), Y = Math.round(PLAZA[1] + uy * r); if (X < 0 || Y < 0 || X >= WMW || Y >= WMH) break; const o = own[Y * WMW + X]; if (o !== -1 && ISLALL[o].t.id === 'core' && !ISLALL[o].plaza) { RA[k] = r; break; } } }
  for (let k = 0; k < NA; k++) if (isNaN(RA[k])) { let a = 1, b2 = 1; while (isNaN(RA[(k - a + NA) % NA]) && a < NA) a++; while (isNaN(RA[(k + b2) % NA]) && b2 < NA) b2++; RA[k] = Math.min(RA[(k - a + NA) % NA], RA[(k + b2) % NA]); }
  const Rr = th => { let k = Math.round((th + Math.PI) / (2 * Math.PI) * NA) % NA; if (k < 0) k += NA; return RA[k]; };
  F.core = { reach: 4, Rr, isl: byTrack.core, deco: SA.deco.concat(crumbs.map(c => { const S = new Set(c), [x, y] = cen(c); return { F: (X, Y) => S.has(Math.floor(Y) * WMW + Math.floor(X)) ? -1 : 1, box: bx(x, y, 12) }; })) };
  F.core.lab = [PLAZA[0], 226]; // the core's banner below the rim
  // the ISL list, in track order (the plaza first)
  ISL.length = 0; ISL.push(P0);
  for (const t of C4.TRACKS) ISL.push(...byTrack[t.id]);
  // 4. links between island k and k+1: from the nearest shore points, along the formation (ring arc, hook bend, straight across a gap)
  const GC = {}; for (const t of C4.TRACKS) { const L2 = byTrack[t.id]; GC[t.id] = [L2.reduce((s2, I) => s2 + I.x, 0) / L2.length, L2.reduce((s2, I) => s2 + I.y, 0) / L2.length]; }
  const addLink = (I, J, kind, f) => {
    const ea = edgePx(I), eb = edgePx(J); let best = 1e9, pa = null, pb = null;
    for (const p of ea) for (const q of eb) { const dd = (p[0] - q[0]) ** 2 + (p[1] - q[1]) ** 2; if (dd < best) { best = dd; pa = p; pb = q; } }
    const L = Math.sqrt(best) || 1, ux = (pb[0] - pa[0]) / L, uy = (pb[1] - pa[1]) / L, A = [pa[0] + 0.5 - ux * 2, pa[1] + 0.5 - uy * 2], B = [pb[0] + 0.5 + ux * 2, pb[1] + 0.5 + uy * 2];
    let Cc = [(A[0] + B[0]) / 2, (A[1] + B[1]) / 2];
    if (f && f.ctrl) Cc = f.ctrl(A, B);
    if (f && f.hook) { const mx = Cc[0] - f.hook[0], my = Cc[1] - f.hook[1], ml = Math.hypot(mx, my) || 1; Cc = [Cc[0] + mx / ml * L * 0.35, Cc[1] + my / ml * L * 0.35]; }
    const n = Math.max(4, Math.ceil(Math.hypot(B[0] - A[0], B[1] - A[1]) * 2.5));
    const curve = C => { const q = []; for (let k = 0; k <= n; k++) q.push(bez(A, C, B, k / n)); return q; };
    const hits = q => q.some(([x, y]) => { for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) { const X = Math.round(x) + dx, Y = Math.round(y) + dy; if (X < 0 || Y < 0 || X >= WMW || Y >= WMH) continue; const o = own[Y * WMW + X]; if (o !== -1 && o !== I.idx && o !== J.idx) return true; } return false; });
    let pts = curve(Cc);
    const M = [(A[0] + B[0]) / 2, (A[1] + B[1]) / 2], g = GC[I.t.id], nx = -(B[1] - A[1]) / L, ny = (B[0] - A[0]) / L, sg = (M[0] - g[0]) * nx + (M[1] - g[1]) * ny >= 0 ? 1 : -1;
    const alt = [0.14 * sg, -0.14 * sg, 0.07 * sg, -0.07 * sg, 0].map(k => [M[0] + nx * k * L, M[1] + ny * k * L]);
    if (kind !== 'bridge' && L > 12 && !(f && (f.ctrl || f.hook))) { // a long crossing bends gently, outward from its group (the other way, or less, if that would touch land)
      for (const C of alt) { const q = curve(C); if (!hits(q)) { pts = q; break; } }
    } else if (f && f.ctrl && hits(pts)) { for (const C of [[(Cc[0] + M[0]) / 2, (Cc[1] + M[1]) / 2], ...alt]) { const q = curve(C); if (!hits(q)) { pts = q; break; } } }
    const Lk = { I, J, kind, pts, len: Math.hypot(B[0] - A[0], B[1] - A[1]) }; LINKS.push(Lk);
    for (const [x, y] of pts) for (let dy = -2; dy <= 2; dy++) for (let dx = -2; dx <= 2; dx++) { const X = Math.round(x) + dx, Y = Math.round(y) + dy; if (X >= 0 && Y >= 0 && X < WMW && Y < WMH) linkPx[Y * WMW + X] = 1; }
  };
  addLink(P0, byTrack.core[0], 'bridge');
  for (const t of C4.TRACKS) { const isl = byTrack[t.id]; for (let k = 0; k + 1 < isl.length; k++) addLink(isl[k], isl[k + 1], t.id === 'core' ? 'bridge' : t.id === 'csharp' ? 'tombolo' : 'sand', F[t.id]); }
  for (const id in ROUTES) { const [ax, ay, bx2, by2] = ROUTES[id], L = Math.ceil(Math.hypot(bx2 - ax, by2 - ay)); for (let k = 0; k <= L; k++) { const x = Math.round(ax + (bx2 - ax) * k / L), y = Math.round(ay + (by2 - ay) * k / L); for (let dy = -1; dy <= 2; dy++) for (let dx = -1; dx <= 2; dx++) { const X = x + dx, Y = y + dy; if (X >= 0 && Y >= 0 && X < WMW && Y < WMH) routePx[Y * WMW + X] = 1; } } }
  // 5. the smaller real islets of each place (kept 2 px clear of islands, links and routes)
  const clearOf = (x, y, r) => { for (let dy = -r; dy <= r; dy++) for (let dx = -r; dx <= r; dx++) { const X = x + dx, Y = y + dy; if (X < 0 || Y < 0 || X >= WMW || Y >= WMH) return false; const i = Y * WMW + X; if (own[i] !== -1 || linkPx[i] || routePx[i]) return false; } return true; };
  for (const id of GROUPS) {
    const f = F[id], g = GI(id);
    for (const sp of f.deco || []) { const [x0, y0, x1, y1] = sp.box; for (let y = Math.max(0, Math.floor(y0)); y <= Math.min(WMH - 1, y1); y++) for (let x = Math.max(0, Math.floor(x0)); x <= Math.min(WMW - 1, x1); x++) if (sp.F(x + 0.5, y + 0.5) < 0 && clearOf(x, y, 2)) deco[y * WMW + x] = g; }
  }
  // 6. shallows: each group's water within `reach` of its land (and its lagoon / sound / bay), kept 3 px apart from any other group
  const vals = GROUPS.map(id => {
    const f = F[id], g = GI(id), src = new Uint8Array(NPX), s = seedOf(id) + 77;
    for (let i = 0; i < NPX; i++) { const o = own[i]; if ((o !== -1 && GI(ISLALL[o].t.id) === g) || deco[i] === g) src[i] = 1; }
    if (f.src) for (let y = 0; y < WMH; y++) for (let x = 0; x < WMW; x++) if (!src[y * WMW + x] && f.src(x + 0.5, y + 0.5)) src[y * WMW + x] = 1;
    const d = dt(src, WMW, WMH), v = new Float32Array(NPX);
    for (let y = 0; y < WMH; y++) for (let x = 0; x < WMW; x++) { const i = y * WMW + x; v[i] = d[i] - (f.reach + 1.6 * fbm(x, y, s, 7, 2)); }
    return v;
  });
  for (let i = 0; i < NPX; i++) {
    let b = -1, bv = 1e9, sv = 1e9;
    for (let g = 0; g < GROUPS.length; g++) { const v = vals[g][i]; if (v < bv) { sv = bv; bv = v; b = g; } else if (v < sv) sv = v; }
    if (bv < 0 && sv - bv >= 3) gid[i] = b;
  }
  // 7. per group: distance to its shallows edge (the map border does not count), its centre and box, the edge pixels for the banner
  GROUPS.forEach((id, g) => {
    const notG = new Uint8Array(NPX); for (let i = 0; i < NPX; i++) notG[i] = gid[i] === g ? 0 : 1;
    const ed = dt(notG, WMW, WMH), A = ARCH[id], edge = []; let a = 1e9, b = 1e9, c = -1, d = -1;
    for (let y = 0; y < WMH; y++) for (let x = 0; x < WMW; x++) { const i = y * WMW + x; if (gid[i] !== g) continue; a = Math.min(a, x); b = Math.min(b, y); c = Math.max(c, x); d = Math.max(d, y); if (ed[i] <= 1 && x > 1 && y > 1 && x < WMW - 2 && y < WMH - 2 && (x + y) % 2 === 0) edge.push([x, y]); }
    Object.assign(A, { ed, edge, box: [a, b, c, d], cx: Math.round((a + c) / 2), cy: Math.round((b + d) / 2), lab: F[id].lab });
  });
  const anyG = new Uint8Array(NPX); for (let i = 0; i < NPX; i++) anyG[i] = gid[i] >= 0 ? 1 : 0;
  W2.seaD = dt(anyG, WMW, WMH);
  // 8. detail spots on each island (houses, trees, ... from the biome), never on a crater or off the land
  for (const I of ISL) {
    let B = BIOME[I.t.id], det = I.plaza ? PLAZA_DET : B.det, n = Math.min(det.length, I.area < 26 ? 0 : I.area < 60 ? 1 : I.area < 120 ? 2 : I.area < 220 ? 3 : 4), spots = [];
    const thin = I.relief === 'strip' || I.relief === 'islet', minD = thin ? 1 : 2, cands = []; if (thin) n = Math.min(n, 1);
    for (let y = I.by0; y <= I.by1; y++) for (let x = I.bx0; x <= I.bx1; x++) cands.push([x, y, hash(x, y, 55 + I.idx)]);
    cands.sort((p, q) => p[2] - q[2]);
    for (const [x, y] of cands) {
      if (spots.length >= n) break;
      const cx = x + 2, cy = y + 2, dd = I.ld[(cy - I.gy) * I.gw + cx - I.gx] || 0;
      if (!I.land(cx, cy) || dd < minD) continue;
      if ((I.relief === 'cone' || I.relief === 'shield' || I.plaza) && dd > I.maxd * 0.62) continue;
      const corners = [[x - 1, y - 1], [x + 5, y - 1], [x - 1, y + 4], [x + 5, y + 4]].filter(([X, Y]) => I.land(X, Y)).length;
      if (corners < (thin ? 2 : 3) || spots.some(([X, Y]) => Math.abs(X - x) < 7 && Math.abs(Y - y) < 6)) continue;
      spots.push([x, y]);
    }
    I.spots = spots;
  }
  // the plaza's pier (south shore) and the boat moored at its end
  { const P0 = ISL.find(I => I.plaza); let y = P0.y; while (P0.land(P0.x, y + 1)) y++; P0.pier = [P0.x, y - 2, 6]; P0.dock = [P0.x + 2, y + 4]; }
  // 9. summed-area tables for the banner placement (land, islets, routes)
  const sat = fn => { const S = new Int32Array((WMW + 1) * (WMH + 1)); for (let y = 0; y < WMH; y++) { let row = 0; for (let x = 0; x < WMW; x++) { row += fn(y * WMW + x); S[(y + 1) * (WMW + 1) + x + 1] = S[y * (WMW + 1) + x + 1] + row; } } return S; };
  W2.satLand = sat(i => own[i] !== -1 ? 1 : 0); W2.satLandG = GROUPS.map((id, g) => sat(i => own[i] !== -1 && GI(ISLALL[own[i]].t.id) === g ? 1 : 0)); W2.satShal = sat(i => gid[i] >= 0 ? 1 : 0); W2.satShalG = GROUPS.map((id, g) => sat(i => gid[i] === g ? 1 : 0)); W2.satDeco = sat(i => deco[i] !== -1 ? 1 : 0); W2.satRoute = sat(i => routePx[i]);
}
const W2 = {};
const satSum = (S, x0, y0, x1, y1) => { x0 = clamp(x0, 0, WMW); x1 = clamp(x1, 0, WMW); y0 = clamp(y0, 0, WMH); y1 = clamp(y1, 0, WMH); if (x1 <= x0 || y1 <= y0) return 0; const w = WMW + 1; return S[y1 * w + x1] - S[y0 * w + x1] - S[y1 * w + x0] + S[y0 * w + x0]; };
const ISL = [];
// built on first use (world map, dock picker, sheet), not on every screen; ISL and ARCH are filled in place
const ensureWorld = () => { if (W2.built) return; W2.built = 1; const t0 = performance.now(); buildWorld(); W2.buildMs = Math.round(performance.now() - t0); };

function tiny(c, kind, x, y, B, night) {
  if (kind === 'house') { R(c, x - 1, y - 1, 7, 6, INK); R(c, x, y, 5, 2, B.roof); R(c, x, y, 5, 1, shade(B.roof, 0.22)); R(c, x, y + 2, 5, 2, '#efe2c8'); R(c, x + 4, y + 2, 1, 2, '#cfc2a8'); R(c, x + 2, y + 3, 1, 1, night ? EM.win : '#5a3a22'); }
  else if (kind === 'tree') { R(c, x - 1, y - 1, 5, 6, INK); R(c, x, y, 3, 3, P.leafD); R(c, x, y, 2, 2, P.leaf); R(c, x, y, 1, 1, P.leafL); R(c, x + 1, y + 3, 1, 1, '#5e3a20'); }
  else if (kind === 'palm') { R(c, x + 2, y + 1, 1, 5, '#8a5a30'); R(c, x, y, 5, 1, '#3f8a3a'); R(c, x + 1, y - 1, 3, 1, '#5fae45'); R(c, x, y + 1, 1, 1, '#2f6a2a'); R(c, x + 4, y + 1, 1, 1, '#2f6a2a'); }
  else if (kind === 'lighthouse') { R(c, x - 1, y - 2, 5, 11, INK); for (let k = 0; k < 3; k++) R(c, x, y + 1 + k * 2, 3, 2, k % 2 ? '#f2f0ea' : '#c8463c'); R(c, x, y - 1, 3, 2, EM.lamp); R(c, x, y + 7, 3, 1, '#8a8070'); }
  else if (kind === 'windmill') { R(c, x - 1, y + 1, 5, 6, INK); R(c, x, y + 2, 3, 4, '#f2ece0'); R(c, x + 2, y + 2, 1, 4, '#cfc6b4'); R(c, x + 1, y - 2, 1, 6, '#6a4a2c'); R(c, x - 2, y + 1, 7, 1, '#6a4a2c'); R(c, x + 1, y + 1, 1, 1, INK); }
  else if (kind === 'forge') { R(c, x - 1, y - 1, 8, 6, INK); R(c, x, y, 6, 2, '#4a3a3a'); R(c, x, y + 2, 6, 2, '#6a5a58'); R(c, x + 2, y + 3, 2, 1, '#ff8a2a'); R(c, x + 4, y - 2, 1, 1, '#3a2a2a'); R(c, x + 4, y - 4, 2, 2, '#9a9aa8'); R(c, x + 5, y - 6, 2, 1, '#c8c8d2'); }
  else if (kind === 'tower') { R(c, x - 1, y - 2, 5, 11, INK); R(c, x, y, 3, 8, '#b0b0b8'); R(c, x + 2, y, 1, 8, '#7e7e8a'); R(c, x, y - 1, 1, 1, '#b0b0b8'); R(c, x + 2, y - 1, 1, 1, '#b0b0b8'); R(c, x + 1, y + 3, 1, 1, night ? EM.win : '#2a2630'); }
  else if (kind === 'crystal') { for (const [dx, col] of [[0, '#5ad8e8'], [3, '#a07ae8']]) { const X = x + dx, Y = y + (dx ? 1 : 0); R(c, X + 1, Y - 1, 1, 1, INK); R(c, X, Y, 3, 4, INK); R(c, X + 1, Y, 1, 1, col); R(c, X, Y + 1, 3, 2, col); R(c, X + 1, Y + 3, 1, 1, col); R(c, X, Y + 1, 1, 1, '#ffffff'); R(c, X + 2, Y + 2, 1, 1, shade(col, -0.35)); } }
  else if (kind === 'coffee' || kind === 'lilac') { const [a, b] = kind === 'coffee' ? ['#8a5a38', '#3f7a34'] : ['#b89ae0', '#8a6ac8']; for (let r = 0; r < 3; r++) { R(c, x, y + r * 2, 7, 1, a); for (let k = 0; k < 7; k += 2) R(c, x + k + (r % 2), y + r * 2, 1, 1, b); } if (kind === 'coffee') R(c, x + 2, y + 2, 1, 1, '#c8322a'); }
}
// one island in its state, on its own small canvas: far = dim silhouette, planned = dotted outline, else beach, land, relief and details
function drawIsland(I, st, night) {
  const B = BIOME[I.t.id], x0 = I.gx, y0 = I.gy, w = I.gw, h = I.gh;
  const cv = document.createElement('canvas'); cv.width = w; cv.height = h; const c = cv.getContext('2d');
  const L = (x, y) => x >= 0 && y >= 0 && x < w && y < h && I.lm[y * w + x] === 1, D = (x, y) => I.ld[y * w + x];
  const cliffy = B.cliff || I.relief === 'rim';
  if (st === 'far') { // further on: a dim silhouette, no sand, no buildings, no padlock (cliff coasts keep a darker south face)
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { if (!L(x, y)) continue; const br = !L(x + 1, y) || !L(x, y + 1) || !L(x + 1, y + 1); R(c, x, y, 1, 1, br ? '#2f5d82' : D(x, y) <= 1 ? '#4f80a4' : !L(x, y + 2) || (cliffy && !L(x, y + 3)) ? '#8aaec4' : !L(x - 2, y - 2) ? '#c4dce6' : '#a9c8d8'); }
    return { cv, x0, y0 };
  }
  if (st === 'planned') {
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { if (!L(x, y)) continue; if (D(x, y) <= 1) { if ((x + y) % 2 === 0) R(c, x, y, 1, 1, '#c8d8e0'); } else R(c, x, y, 1, 1, 'rgba(200,216,224,.18)'); }
    return { cv, x0, y0 };
  }
  const sandC = B.shore || B.sand || '#e2cf96', md = I.maxd;
  const sw = I.relief === 'plaza' ? 2 : B.wide ? 2.4 : md < 2.5 ? 1 : I.relief === 'strip' ? 1.5 : I.relief === 'flat' ? 2.2 : 1.6;
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    if (!L(x, y)) { const o = I.od[y * w + x]; if (o <= 1) R(c, x, y, 1, 1, FOAM); else if (o <= 2.2 && (x + y) % 2 === 0) R(c, x, y, 1, 1, '#5aa8cc'); continue; }
    const v = D(x, y), X = x0 + x, Y = y0 + y, br = !L(x + 1, y + 1) || !L(x + 1, y) || !L(x, y + 1), hr = md > 0 ? v / md : 0;
    let col;
    if (v <= sw) col = br ? shade(sandC, -0.12) : (!L(x - 1, y - 1) ? shade(sandC, 0.1) : sandC);
    else {
      col = hash(X, Y, 7) < 0.18 ? B.d : B.ground;
      if (!L(x - 2, y - 2) && v <= sw + 1.5) col = shade(B.ground, 0.12);
      if ((!L(x + 2, y + 2) || !L(x + 1, y + 2)) && v <= sw + 1.5) col = B.d;
      if (I.relief === 'shield') { if (hr > 0.5) col = (x + y) % 2 || hr > 0.62 ? '#5e8a3a' : col; if (hr > 0.78) col = hash(X, Y, 8) < 0.5 ? '#8a7458' : '#7a6448'; if (hr > 0.94) col = '#5a4a3a'; }
      if (I.relief === 'cone') { if (hr > 0.45) col = L(x - 1, y - 1) && !L(x + 2, y + 2) ? '#4a3c36' : '#5c4c44'; if (hr > 0.75) col = '#8a7a70'; if (hr > 0.9) col = '#2a2020'; }
      if (I.relief === 'fjord' && v > 3.2) { col = hr > 0.72 ? (hash(X, Y, 9) < 0.55 ? '#e8eef0' : '#c8d0d4') : hr > 0.5 ? '#8a8a7c' : '#6e8a50'; }
      if (I.relief === 'flat' && hash(X, Y, 10) < 0.12) col = '#4f8a3a';
      if (I.relief === 'rock' && hash(X, Y, 11) < 0.1) col = '#8e8c84';
      if (I.relief === 'strip' && v < 1.6) col = sandC;
    }
    // cliffs: swift on south faces, the caldera rim on the side facing the caldera
    if (B.cliff && v <= 3 && (!L(x, y + 1) || !L(x, y + 2))) col = !L(x, y + 1) ? '#5a4a3a' : '#7a6a58';
    if (I.relief === 'rim' && v <= 2.6) { const dx = PLAZA[0] - X, dy = PLAZA[1] - Y, dl = Math.hypot(dx, dy) || 1, ix = Math.round(x + dx / dl * 2.5), iy = Math.round(y + dy / dl * 2.5); if (!L(ix, iy)) col = v <= 1 ? '#5a4a3a' : '#7a6a58'; }
    R(c, x, y, 1, 1, col);
  }
  if (I.relief === 'cone' && md >= 2.5) { R(c, I.x - x0, I.y - y0, 1, 1, '#ff8a2a'); }
  if (I.plaza) { // the square with its fountain at the island's middle, the pier on the south shore
    const r = Math.max(2, Math.min(5, Math.floor(I.maxd) - 2));
    blob(c, I.x - x0, I.y - y0, r + 1, '#a39a8c', r); blob(c, I.x - x0, I.y - y0, r, '#c9bea9', r - 1); R(c, I.x - x0 - 1, I.y - y0 - 1, 2, 2, P.water);
    const [px2, py2, pl] = I.pier; R(c, px2 - x0 - 1, py2 - y0, 3, pl, P.woodD); R(c, px2 - x0, py2 - y0, 1, pl, P.woodL);
  }
  (I.spots || []).forEach(([sx, sy], j) => tiny(c, (I.plaza ? PLAZA_DET : B.det)[j], sx - x0, sy - y0, B, night));
  if (st === 'locked') { // desaturate and darken (the padlock shape tells it too, not only the colour)
    const id = c.getImageData(0, 0, w, h), d = id.data;
    for (let i = 0; i < d.length; i += 4) { if (!d[i + 3]) continue; const l = 0.3 * d[i] + 0.59 * d[i + 1] + 0.11 * d[i + 2]; for (let k = 0; k < 3; k++) d[i + k] = (d[i + k] * 0.25 + l * 0.75) * 0.72 + 20; }
    c.putImageData(id, 0, 0);
  }
  return { cv, x0, y0 };
}
// legend specimen: one generic rounded island on plain sea, drawn in the given state (open, locked with its padlock, far, planned)
function legendIsland(st) {
  const W = 24, H = 18, px = [];
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) if (sdEll(x + 0.5, y + 0.5, 12, 11.5, 8, 4.6) + 0.5 * fbm(x, y, 5, 3, 2) < 0) px.push(y * WMW + x);
  const I = { t: { id: 'core' }, isl: null, i: 9, px, relief: 'round' }; measure(I); I.spots = [[9, 9]];
  const cv = document.createElement('canvas'); cv.width = W; cv.height = H; const c = cv.getContext('2d');
  R(c, 0, 0, W, H, SEA);
  const r = drawIsland(I, st === 'planned' || st === 'far' || st === 'locked' ? st : 'open', false); c.drawImage(r.cv, r.x0, r.y0);
  if (st === 'locked') sprite(c, PAD, WPAL, 13, 0);
  return cv;
}
// a thick line along sampled points (islands are drawn over it, so only the water gap shows)
function band(c, pts, w, col) { for (const [x, y] of pts) R(c, Math.round(x - w / 2), Math.round(y - w / 2), w, w, col); }
// link between island k and k+1, by the state of the island it leads to: sandbar (open), grey sandbar (next locked), sunken sandbar
// (further on), dotted (coming soon). The core rim uses wooden bridges; the C# tombolos are wider curved sand spits.
function link(c, Lk, st) {
  const pts = Lk.pts, tomb = Lk.kind === 'tombolo';
  if (Lk.len > 12 && Lk.kind !== 'bridge') { // a long crossing: a light, dithered ribbon of shallow water with a thin line by state
    const seen = new Set();
    for (const [px, py] of pts) for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) { const x = Math.round(px) + dx, y = Math.round(py) + dy, k = y * WMW + x; if (seen.has(k) || (x + y) % 2) continue; seen.add(k); R(c, x, y, 1, 1, '#6aaed0'); }
    const col = st === 'planned' ? '#c8d8e0' : st === 'far' ? '#3a6e98' : st === 'locked' ? '#a4a2aa' : '#ecd9a0';
    let last = null; pts.forEach(([px, py], k) => { const x = Math.round(px), y = Math.round(py); if (last === x + ',' + y) return; last = x + ',' + y; if (st === 'planned' && k % 8 > 2) return; R(c, x, y, 1, 1, col); });
    return;
  }
  if (st === 'planned') { for (let k = 0; k < pts.length; k += 10) R(c, Math.round(pts[k][0]), Math.round(pts[k][1]), 1, 1, '#c8d8e0'); return; }
  if (st === 'far') { band(c, pts, tomb ? 4 : 3, '#2f5d82'); band(c, pts, tomb ? 2 : 1, '#a9c8d8'); return; }
  const grey = st === 'locked';
  if (Lk.kind === 'bridge') {
    band(c, pts, 5, grey ? '#3a3a44' : '#3e2a1c'); band(c, pts, 3, grey ? '#8a8690' : '#a87444');
    for (let k = 3; k < pts.length - 2; k += 8) R(c, Math.round(pts[k][0]), Math.round(pts[k][1]), 1, 1, grey ? '#6a6670' : '#7a5230');
    return;
  }
  band(c, pts, tomb ? 7 : 5, grey ? '#9fb8c8' : FOAM);
  band(c, pts, tomb ? 5 : 3, grey ? '#b8ae94' : '#ecd9a0');
  if (tomb && !grey) band(c, pts.filter((p, k) => k % 3 === 0), 1, '#f6e8b8');
}
// the main boat route: plaza shore to the first island, bold dashes with a shadow
function lanePts(t) { return ROUTES[t.id]; }
function lane(c, t, gold) {
  const [ax, ay, bx2, by2] = lanePts(t), L = Math.round(Math.hypot(bx2 - ax, by2 - ay));
  for (let i = 0; i <= L; i++) { if (i % 7 > 3) continue; const x = Math.round(ax + (bx2 - ax) * i / L), y = Math.round(ay + (by2 - ay) * i / L); R(c, x, y + 1, 2, 2, '#1f5580'); }
  for (let i = 0; i <= L; i++) { if (i % 7 > 3) continue; const x = Math.round(ax + (bx2 - ax) * i / L), y = Math.round(ay + (by2 - ay) * i / L); R(c, x, y, 2, 2, gold ? '#ffd75e' : '#f6eed2'); }
}
function stateOf(I, guest) {
  if (I.plaza) return 'open';
  const raw = J => { const s = J.isl.state; return guest && J.isl.guest === 'guest' && s !== 'planned' ? 'locked' : s; };
  const s = raw(I); if (s !== 'locked') return s;
  // only the NEXT locked island (the one the current boss opens) keeps the padlock; farther ones are silhouettes
  const prev = I.i > 0 ? ISL.find(J => J.t === I.t && J.i === I.i - 1) : null;
  return prev && ['open', 'visited'].includes(raw(prev)) ? 'locked' : 'far';
}
const hx3 = h => [parseInt(h.slice(1, 3), 16), parseInt(h.slice(3, 5), 16), parseInt(h.slice(5, 7), 16)];
const markAt = I => { const px = Math.round(I.x + Math.min(I.rx * 0.5, 4)), fx = Math.round(I.x - Math.min(I.rx * 0.55, 5)); return { pad: [px - 2, I.topAt(px) - 7], flag: [fx, I.topAt(fx) - 4] }; };
// draws the map at native size; returns the canvas and the hot spots (islands)
// layers: deep sea and shelf, shallows (one per track, with its lagoon / sound / channels), seamounts, islets and skerries,
// boat routes, links between islands, islands, markers
function worldMap(opts = {}) {
  ensureWorld();
  const key = JSON.stringify(opts); if (worldMap.C[key]) return worldMap.C[key];
  const cv = document.createElement('canvas'); cv.width = WMW; cv.height = WMH; const c = cv.getContext('2d');
  const img = c.createImageData(WMW, WMH), px = img.data, put = (i, rgb) => { px[i * 4] = rgb[0]; px[i * 4 + 1] = rgb[1]; px[i * 4 + 2] = rgb[2]; px[i * 4 + 3] = 255; };
  const mineOf = t => !!t.mine && !opts.guest;
  const sea = hx3(SEA), seaL = hx3('#3a7fb0'), seaM = hx3('#5a9ac4'), seaS = hx3('#357aa8');
  const tex = new Uint8Array(NPX);
  for (let i = 0; i < 900; i++) { const x = hash(i, 1, 11) * WMW | 0, y = hash(i, 2, 11) * WMH | 0; for (let k = 0; k < 2 + (i % 2); k++) if (x + k < WMW) tex[y * WMW + x + k] = i % 5 ? 1 : 2; }
  for (let i = 0; i < 120; i++) { const x = hash(i, 3, 12) * WMW | 0, y = hash(i, 4, 12) * WMH | 0; for (let k = 0; k < 3; k++) if (x + k < WMW) tex[y * WMW + x + k] = 3; if (y + 1 < WMH && x + 1 < WMW) tex[(y + 1) * WMW + x + 1] = 4; }
  const texC = [null, seaL, seaM, hx3('#8fc8e8'), hx3('#2a6492')];
  const pal = GROUPS.map(id => {
    const A = ARCH[id], t = C4.TRACKS.find(q => q.id === id), mine = id !== 'core' && mineOf(t), fill = mix(mix(SEA, '#7fd0e8', 0.3), A.tint, 0.1);
    return { mine, fill: hx3(fill), fill2: hx3(shade(fill, 0.08)), frame: hx3(mine ? '#ffd75e' : A.tint), rim: hx3(mix(fill, A.tint, 0.55)), hi: hx3(mix(fill, '#ffffff', 0.18)), near: hx3(mix(fill, '#9fe0ee', 0.3)),
      deep: hx3('#265e8a'), deep2: hx3('#2b6894'), lagoon: hx3('#4fb2c6'), lagoon2: hx3('#5cc0d2'), reef: hx3('#7fc6cc'), foam: hx3(FOAM), sound: hx3(mix(fill, '#a89a70', 0.24)), sound2: hx3(mix(fill, '#c8b888', 0.34)), channel: hx3('#3b84b0'), plume: hx3(mix(fill, '#c8b080', 0.25)) };
  });
  const landD = W2.landD || (W2.landD = dt(Uint8Array.from(own, o => o !== -1 ? 1 : 0).map((v, i) => v || deco[i] !== -1 ? 1 : 0), WMW, WMH));
  for (let y = 0; y < WMH; y++) for (let x = 0; x < WMW; x++) {
    const i = y * WMW + x, g = gid[i];
    if (g < 0) { const dx = x - PLAZA[0], dy = y - PLAZA[1]; if (Math.hypot(dx, dy) < F.core.Rr(Math.atan2(dy, dx)) - 2) { put(i, hash(x, y, 22) < 0.07 ? pal[0].deep2 : pal[0].deep); continue; } const sd = W2.seaD[i]; let col = tex[i] ? texC[tex[i]] : sea; if (sd <= 2 && (x + y) % 2 === 0) col = seaS; else if (sd <= 4 && (x + 2 * y) % 5 === 0) col = seaS; put(i, col); continue; }
    const p = pal[g], id = GROUPS[g], e = ARCH[id].ed[i], dl = landD[i];
    let col = hash(x, y, 21) < 0.08 ? p.fill2 : p.fill;
    const z = F[id].zone && e > 2 ? F[id].zone(x + 0.5, y + 0.5, dl) : null;
    if (id === 'core') { const dx = x - PLAZA[0], dy = y - PLAZA[1]; if (Math.hypot(dx, dy) < F.core.Rr(Math.atan2(dy, dx)) - 3 && dl > 2.5) col = hash(x, y, 22) < 0.07 ? p.deep2 : p.deep; }
    if (z === 'lagoon') col = (x * 3 + y) % 5 === 0 ? p.lagoon2 : p.lagoon; else if (z === 'reef') col = (x + 2 * y) % 5 === 0 ? p.foam : p.reef; else if (z === 'sound') col = hash(x >> 1, y, 23) < 0.05 ? p.sound2 : p.sound; else if (z === 'channel') col = p.channel; else if (z === 'fjord') col = hash(x, y, 24) < 0.06 ? p.deep2 : p.deep; else if (z === 'plume') col = (x + y) % 2 ? p.plume : p.fill;
    if (dl <= 2 && z !== 'reef' && z !== 'channel') col = z === 'fjord' ? (dl <= 1 ? p.near : p.fill) : p.near;
    if (e <= 1) col = p.frame; else if (e <= 2) col = p.mine ? p.frame : (x + y) % 2 ? p.rim : p.fill; else if (e <= 3.5 && (x + y) % 2 === 0) col = p.hi;
    put(i, col);
  }
  c.putImageData(img, 0, 0);
  // the smaller real islets: muted ground on a thin shore (rock on the granite coasts)
  for (let i = 0; i < NPX; i++) {
    if (deco[i] < 0) continue; const x = i % WMW, y = (i / WMW) | 0, id = GROUPS[deco[i]], Bd = BIOME[id];
    const edge = deco[i - 1] < 0 || deco[i + 1] < 0 || deco[i - WMW] < 0 || deco[i + WMW] < 0;
    const sc = Bd.shore || '#d8c890'; R(c, x, y, 1, 1, edge ? (deco[i + WMW] < 0 || deco[i + 1] < 0 ? shade(sc, -0.18) : sc) : mix(Bd.ground, '#6f9cba', 0.2));
  }
  // Dois Irmaos: two green cones, lit from the top left
  for (const [cx, cy] of F.java.cones || []) { const x = Math.round(cx), y = Math.round(cy); if (deco[y * WMW + x] < 0) continue; R(c, x - 1, y - 1, 2, 2, '#7aa84c'); R(c, x - 1, y - 1, 1, 1, '#9cc46a'); R(c, x + 1, y - 1, 1, 2, '#4f7a34'); R(c, x - 1, y + 1, 3, 1, '#64923c'); R(c, x, y - 2, 1, 1, '#64923c'); }
  for (const t of C4.TRACKS) if (t.id !== 'core') lane(c, t, mineOf(t));
  for (const Lk of LINKS) link(c, Lk, Lk.I.plaza ? 'open' : stateOf(Lk.J, opts.guest));
  const spots = [];
  for (const I of ISL) { const st = stateOf(I, opts.guest), r = drawIsland(I, st, opts.night); c.drawImage(r.cv, r.x0, r.y0); spots.push({ I, st }); }
  for (const { I, st } of spots) {
    const m = markAt(I);
    if (st === 'locked') sprite(c, PAD, WPAL, m.pad[0], m.pad[1]);
    if (st === 'visited') sprite(c, FLAG, WPAL, m.flag[0], m.flag[1]);
  }
  // you: the boat at the plaza dock (or on the way)
  const here = opts.here || 'plaza';
  if (here === 'plaza') { const P0 = ISL.find(I => I.plaza); sprite(c, PBOAT, WPAL, P0.dock[0], P0.dock[1]); }
  else if (here === 'route') { const [ax, ay, bx2, by2] = lanePts(C4.TRACKS.find(t => t.id === 'java')), t = opts.t || 0.55; sprite(c, PBOAT, WPAL, Math.round(ax + (bx2 - ax) * t) - 4, Math.round(ay + (by2 - ay) * t) - 4); }
  else { const J = ISL.find(I => I.isl && I.isl.id === here); if (J) sprite(c, PBOAT, WPAL, Math.round(J.x + J.rx) - 2, Math.round(J.y + J.ry) - 4); }
  if (opts.sel) { // selected archipelago: dashed gold outline just outside its shallows (follows the organic edge)
    const g = GI(opts.sel), od = W2['od' + g] || (W2['od' + g] = dt(Uint8Array.from(gid, v => v === g ? 1 : 0), WMW, WMH));
    for (let y = 0; y < WMH; y++) for (let x = 0; x < WMW; x++) { const v = od[y * WMW + x]; if (v < 1.6 || v > 2.6 || Math.floor((x + y) / 3) % 2) continue; R(c, x, y, 1, 1, '#ffd75e'); }
  }
  if (opts.pick) { const J = ISL.find(I => I.isl && I.isl.id === opts.pick && I.t.id === (opts.sel || I.t.id)); if (J) for (let k = 0; k < 48; k++) { if (k % 3 === 2) continue; const a = k / 48 * Math.PI * 2; R(c, Math.round(J.x + Math.cos(a) * (J.rx + 4)), Math.round(J.y + Math.sin(a) * (J.ry + 4)), 1, 1, '#ff6a5a'); } }
  const res = { cv, spots };
  worldMap.C[key] = res;
  return res;
}
worldMap.C = {};
// screen-space banners over a map drawn at zoom z with its top-left at (ox, oy); returns rects for the overlap check.
// Each archipelago's banner sits ON its shallows' outer edge, framed in the track tint (gold for your track), with ribbon tails.
// Where on the edge: the spot (searched along the whole organic edge) that covers the least land, islets, boat routes, markers and
// other banners, near the group's preferred side. The search runs on the whole map at this zoom, so a cropped view keeps the same spots.
function mapLabels(c, z, ox, oy, L, tr, opts = {}) {
  ensureWorld();
  const rects = [], taken = [];
  const lay = (txt, small, sub, frame) => {
    const fs = small ? (z >= 2 ? 11 : 10) : z >= 2 ? 13 : 10.5;
    c.font = `800 ${fs}px system-ui,-apple-system,sans-serif`; const tw = Math.ceil(c.measureText(txt).width);
    let sw2 = 0; if (sub) { c.font = `800 ${fs - 2.5}px system-ui,sans-serif`; sw2 = Math.ceil(c.measureText(sub).width) + 10; }
    const tail = frame && !small ? 5 : 0;
    return { fs, tw, sw2, tail, w: tw + 12 + sw2, h: Math.round(fs + 9) };
  };
  const Wz = WMW * z, Hz = WMH * z, ov = (a, b) => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
  const outer = (m, x, y) => ({ x: x - 2 - m.tail, y: y - 2, w: m.w + 4 + 2 * m.tail, h: m.h + 4 });
  const place = (m, sx, sy) => { const x = Math.max(4 + m.tail, Math.min(Wz - m.w - 4 - m.tail, Math.round(sx - m.w / 2))), y = Math.round(sy - m.h / 2); return [x, y]; };
  const marks = [];
  const keyIsl = []; // islands you can reach or see the next of: a banner should not hide them
  for (const I of ISL) { const st = stateOf(I, opts.guest), mk = markAt(I); if (!I.plaza && st !== 'far' && st !== 'planned') keyIsl.push({ x: I.bx0 * z, y: I.by0 * z, w: (I.bx1 - I.bx0 + 1) * z, h: (I.by1 - I.by0 + 1) * z }); if (st === 'locked') marks.push({ x: mk.pad[0] * z, y: mk.pad[1] * z, w: 9 * z, h: 10 * z }); if (st === 'visited') marks.push({ x: mk.flag[0] * z, y: mk.flag[1] * z, w: 5 * z, h: 7 * z }); }
  const P0 = ISL.find(I => I.plaza); marks.push({ x: P0.dock[0] * z, y: P0.dock[1] * z, w: 9 * z, h: 8 * z });
  const paint = (txt, m, x, y, frame, gold, small, sub) => {
    x += ox; y += oy;
    if (y < 2 || y + m.h > c.canvas.height - 2 || x + m.w / 2 < 0 || x + m.w / 2 > c.canvas.width) return; // a cropped view (phone) leaves out names it would cut or whose group is outside it
    x = Math.max(4 + m.tail, Math.min(c.canvas.width - m.w - 4 - m.tail, x));
    const fr = gold ? '#ffd75e' : frame || '#8a6a3a', fd = shade(fr, -0.35), h = m.h, w = m.w, tail = m.tail;
    if (tail) { const th = h - 2, mid = Math.floor(th / 2); for (let r = 0; r < th; r++) { const cut = Math.abs(r - mid) <= 1 ? 2 - Math.abs(r - mid) : 0; R(c, x - 2 - tail + cut, y + 3 + r, tail - cut, 1, fd); R(c, x + w + 2, y + 3 + r, tail - cut, 1, fd); } } // ribbon tails with a notch
    R(c, x - 2, y - 2, w + 4, h + 4, fr); R(c, x - 2, y - 2, w + 4, 2, shade(fr, 0.35)); R(c, x, y, w, h, small ? 'rgba(42,30,20,.92)' : '#3a2a1c');
    c.fillStyle = small ? '#f4efe4' : '#fff3c4'; c.textBaseline = 'middle'; c.textAlign = 'left'; c.font = `800 ${m.fs}px system-ui,-apple-system,sans-serif`; c.fillText(txt, x + 6, y + h / 2 + 1);
    if (sub) { const bx2 = x + 6 + m.tw + 6; R(c, bx2, y + 3, m.sw2 - 4, h - 6, '#ffd75e'); c.fillStyle = '#1d1a24'; c.font = `800 ${m.fs - 2.5}px system-ui,sans-serif`; c.fillText(sub, bx2 + 3, y + h / 2 + 1); }
    rects.push({ x: x - 2 - tail, y: y - 2, w: w + 4 + 2 * tail, h: h + 4, txt });
  };
  const jobs = [];
  if (opts.islandNames !== false && z >= 2) { // at 1× the core banner names the place; at 2× the plaza's own label sits in the caldera next to it
    const m = lay(opts.plazaName, true, null, null); let bp = null, bc2 = 1e18;
    for (let dy = -40; dy <= 40; dy += 2) for (let dx = -30; dx <= 30; dx += 3) { const [x0, y0] = place(m, (P0.x + dx) * z, (P0.y + dy) * z), o = outer(m, x0, y0), nx0 = Math.floor(o.x / z), ny0 = Math.floor(o.y / z), nx1 = Math.ceil((o.x + o.w) / z), ny1 = Math.ceil((o.y + o.h) / z);
      let cost = 20 * satSum(W2.satLand, nx0, ny0, nx1, ny1) + 6 * satSum(W2.satRoute, nx0, ny0, nx1, ny1) + 4 * satSum(W2.satDeco, nx0, ny0, nx1, ny1) + 0.5 * Math.hypot(dx, dy); for (const r of marks) if (ov(o, r)) cost += 3000; if (cost < bc2) { bc2 = cost; bp = [x0, y0]; } }
    const [x, y] = bp; taken.push(outer(m, x, y)); jobs.push([opts.plazaName, m, x, y, null, false, true, null]); }
  for (const t of C4.TRACKS) {
    const A = ARCH[t.id], mine = !!t.mine && !opts.guest, sub = mine && opts.your ? opts.your : null, m = lay(t.name[L], false, sub, A.tint);
    let best = null, bc = 1e18;
    const core = t.id === 'core';
    for (const [ex0, ey0] of A.edge) for (const k of [-0.45, -0.25, 0, 0.25, 0.45]) { // on the edge, pushed out until its inner side just touches it, or hanging in
      const nx = ex0 - A.cx, ny = ey0 - A.cy, nl = Math.hypot(nx, ny) || 1, push = k * (Math.abs(nx / nl) * (m.w + 14) + Math.abs(ny / nl) * (m.h + 4)) / z;
      const ex = ex0 + nx / nl * push, ey = ey0 + ny / nl * push, [x, y] = place(m, ex * z, ey * z), o = outer(m, x, y);
      if (o.y < 2 || o.y + o.h > Hz - 2) continue;
      const nx0 = Math.floor(o.x / z), ny0 = Math.floor(o.y / z), nx1 = Math.ceil((o.x + o.w) / z), ny1 = Math.ceil((o.y + o.h) / z);
      const ownL = satSum(W2.satLandG[GI(t.id)], nx0, ny0, nx1, ny1), allL = satSum(W2.satLand, nx0, ny0, nx1, ny1);
      const ownS = satSum(W2.satShalG[GI(t.id)], nx0, ny0, nx1, ny1), otherS = satSum(W2.satShal, nx0, ny0, nx1, ny1) - ownS;
      let cost = 16 * (allL - ownL) + (z >= 2 ? 8 : 4) * ownL + 3 * satSum(W2.satDeco, nx0, ny0, nx1, ny1) + 0.6 * satSum(W2.satRoute, nx0, ny0, nx1, ny1) + 2.5 * otherS - 0.4 * ownS + (z >= 2 ? 0.35 : 1) * Math.hypot(ex - A.lab[0], ey - A.lab[1]) + 8 * Math.abs(k);
      for (const r of taken) if (ov(o, r)) cost += 1e6;
      for (const r of marks) if (ov(o, r)) cost += 3000;
      for (const r of keyIsl) if (ov(o, r)) cost += 400;
      if (cost < bc) { bc = cost; best = [x, y]; }
    }
    if (!best) continue;
    taken.push(outer(m, best[0], best[1])); jobs.push([t.name[L], m, best[0], best[1], A.tint, mine, false, sub]);
  }
  for (const j of jobs.slice(1).concat(jobs.slice(0, 1))) paint(...j);
  return rects;
}
// design check (tools/wmcheck.mjs): islands touching, links and routes over land, groups merged, banners over land
function wmCheck() {
  ensureWorld();
  const out = { buildMs: W2.buildMs, conflicts: CONFLICT.length, touchOther: [], touchSame: [], linkOverLand: [], routeOverLand: [], routeOverShallows: [], noSpots: [] };
  for (let i = 0; i < NPX; i++) { const o = own[i]; if (o === -1) continue; const x = i % WMW, y = (i / WMW) | 0; for (const [dx, dy] of [[1, 0], [0, 1], [1, 1], [-1, 1]]) { const X = x + dx, Y = y + dy; if (X < 0 || X >= WMW || Y >= WMH) continue; const p = own[Y * WMW + X]; if (p === -1 || p === o) continue; const a = ISLALL[o], b = ISLALL[p], k = `${a.t.id}${a.i ?? 'P'}/${b.t.id}${b.i ?? 'P'}`; (a.t === b.t ? out.touchSame : out.touchOther).includes(k) || (a.t === b.t ? out.touchSame : out.touchOther).push(k); } }
  for (const Lk of LINKS) { const hit = new Set(); for (const [x, y] of Lk.pts) for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) { const X = Math.round(x) + dx, Y = Math.round(y) + dy; const o = own[Y * WMW + X]; if (o !== -1 && o !== Lk.I.idx && o !== Lk.J.idx) hit.add(ISLALL[o].t.id + (ISLALL[o].i ?? 'P')); } if (hit.size) out.linkOverLand.push(`${Lk.J.t.id}${Lk.I.i ?? 'P'}-${Lk.J.i}:${[...hit]}`); }
  for (const id in ROUTES) {
    const [ax, ay, bx2, by2] = ROUTES[id], J = ISL.find(I => I.t.id === id && I.i === 0), P0 = ISL.find(I => I.plaza), hit = lineHits(ax, ay, bx2, by2, new Set([J.idx, P0.idx]));
    for (let dd = -1; dd <= 1; dd++) for (const h of lineHits(ax + dd, ay, bx2 + dd, by2, new Set([J.idx, P0.idx]))) hit.add(h);
    if (hit.size) out.routeOverLand.push(id + ':' + [...hit].map(o => ISLALL[o].t.id + ISLALL[o].i));
    const L = Math.ceil(Math.hypot(bx2 - ax, by2 - ay)), gs = new Set(); for (let k = 0; k <= L; k++) { const g = gid[Math.round(ay + (by2 - ay) * k / L) * WMW + Math.round(ax + (bx2 - ax) * k / L)]; if (g >= 0 && GROUPS[g] !== id && GROUPS[g] !== 'core') gs.add(GROUPS[g]); }
    if (gs.size) out.routeOverShallows.push(id + ':' + [...gs]);
  }
  for (const I of ISL) if (!I.plaza && I.i < 2 && I.area >= 60 && !(I.spots || []).length) out.noSpots.push(I.t.id + I.i); // real islets too small for a house are fine
  out.labelsOverLand = z => { const cv = document.createElement('canvas'); cv.width = WMW * z; cv.height = WMH * z; const res = []; for (const L of ['pt', 'en']) { const r = mapLabels(cv.getContext('2d'), z, 0, 0, L, null, { plazaName: L === 'pt' ? 'Praça Lambda' : 'Lambda Plaza', your: L === 'pt' ? 'Sua trilha' : 'Your track' }); for (const q of r) { const own2 = {}; for (let y = Math.max(0, Math.floor(q.y / z)); y < Math.min(WMH, Math.ceil((q.y + q.h) / z)); y++) for (let x = Math.max(0, Math.floor(q.x / z)); x < Math.min(WMW, Math.ceil((q.x + q.w) / z)); x++) { const o = own[y * WMW + x]; if (o !== -1) { const k = ISLALL[o].t.id; own2[k] = (own2[k] || 0) + 1; } } if (Object.keys(own2).length) res.push(`${L}:${q.txt}:${JSON.stringify(own2)}`); } } return res; };
  out.tinySlots = ISL.filter(I => !I.plaza && (Math.max(I.bx1 - I.bx0 + 1, I.by1 - I.by0 + 1) < 6 || Math.min(I.bx1 - I.bx0 + 1, I.by1 - I.by0 + 1) < 5)).map(I => `${I.t.id}${I.i}:${I.bx1 - I.bx0 + 1}x${I.by1 - I.by0 + 1}`); // every linked island at least 6 × 5 px
  out.groups = GROUPS.map(id => id + ':' + ARCH[id].box.join(','));
  return out;
}

/* ======================= minimap ======================= */
const MM = { grass: '#5f9a45', path: '#b89a6a', cobble: '#a29c90', sand: '#d8c48a', water: '#3f78b0', planks: '#8a6a44', soil: '#7a4e30', stone: '#7a7288' };
const MMN = { grass: '#2f4a2c', path: '#5a4c3a', cobble: '#4e4a50', sand: '#6a6048', water: '#1e3a5a', planks: '#5a4630', soil: '#3e2a1c', stone: '#3e3a48' };
function roofOf(o) {
  const v = o.attrs.variant;
  if (o.kind === 'house_small') return { clay: '#c0603a', clay_dark: '#a8482e', orange: '#d07a3a', green: '#4f8a4a' }[v] || '#c46a82';
  return { building_study_room: v === 'clay' ? '#c0603a' : '#3f6fb0', building_arena: v === 'jvm' ? '#4a4258' : '#9a3f3a', building_cafe: '#b4523a', roaster_shed: '#b4523a', building_library: '#5d5a8e' }[o.kind] || null;
}
// minimap marker colours: doors cyan (shape: a square with an ink ring), masters gold "!" (green when finished), you coral, friends white
const MMC = { you: '#ff5a4f', friend: '#ffffff', master: '#ffd23f', done: '#5ac86a', door: '#5ad8f0', dock: '#e8e0d0' };
// panel w×h, k = biggest whole number of px per tile that fits (minimap.rs rule), map centred
function minimap(cv, M, o) {
  const k = Math.max(1, Math.min(Math.floor(o.w / M.W), Math.floor(o.h / M.H))), ox = Math.floor((o.w - M.W * k) / 2), oy = Math.floor((o.h - M.H * k) / 2);
  cv.width = o.w; cv.height = o.h; const c = cv.getContext('2d'); c.imageSmoothingEnabled = false;
  let pal = o.night ? MMN : MM;
  if (o.biome && TINT[o.biome]) pal = Object.assign({}, pal, { grass: o.night ? shade(TINT[o.biome].grass[1], -0.5) : TINT[o.biome].grass[1] });
  R(c, 0, 0, o.w, o.h, o.night ? '#16263a' : (M.at(0, 0) === 'water' ? pal.water : '#14111b'));
  for (let y = 0; y < M.H; y++) for (let x = 0; x < M.W; x++) R(c, ox + x * k, oy + y * k, k, k, pal[M.at(x, y)] || '#000');
  for (const ob of M.objs) {
    let col = ob.attrs.variant === 'biome' ? (ob.kind === 'building_arena' ? shade((TINT[o.biome] || TINT.core).roof, -0.25) : (TINT[o.biome] || TINT.core).roof) : roofOf(ob);
    if (!col) col = ob.kind === 'tree' ? (o.night ? '#1a3a1e' : '#2f6a35') : ob.kind === 'coffee_bush' ? (o.night ? '#1e3a1a' : '#3a6a2a') : ob.kind === 'fountain' ? '#7fc8ff' : ob.kind === 'boat' ? '#e8e0d0' : ob.kind === 'dais' ? '#b8b0c4' : null;
    if (!col) continue;
    for (let y = ob.y; y < ob.y + ob.h; y++) for (let x = ob.x; x < ob.x + ob.w; x++) R(c, ox + x * k, oy + y * k, k, k, ob.attrs.porch != null && y === +ob.attrs.porch ? pal.cobble : col);
  }
  const dot = (x, y, s, ring, fill) => { const cx = ox + x * k + (k >> 1), cy = oy + y * k + (k >> 1), cl = v => Math.max(s, Math.min(o.w - s, v)), cyl = v => Math.max(s, Math.min(o.h - s, v)); R(c, cl(cx) - s, cyl(cy) - s, 2 * s, 2 * s, ring); R(c, cl(cx) - s + 1, cyl(cy) - s + 1, 2 * s - 2, 2 * s - 2, fill); };
  for (const ob of M.objs) if (ob.attrs.door && ob.attrs.to) { const [dx, dy] = ob.attrs.door.split(',').map(Number); dot(dx, dy, 2, INK, MMC.door); }
  for (const m of o.masters || []) { const cx = ox + m.x * k + (k >> 1), cy = oy + m.y * k + (k >> 1); R(c, cx - 2, cy - 3, 5, 7, INK); R(c, cx - 1, cy - 2, 3, 3, m.done ? MMC.done : MMC.master); R(c, cx - 1, cy + 2, 3, 1, m.done ? MMC.done : MMC.master); }
  for (const f of o.friends || []) dot(f[0], f[1], 2, INK, '#ffffff');
  if (o.you) dot(o.you[0], o.you[1], 3, '#ffffff', '#ff5a4f');
  return { k, ox, oy };
}

return { T, floorX, soilTile, stoneTile, ashTile, NEW_KINDS, LOOK4, MARK, MAPS4, defFor4, walkGrid, greedyPath, buildScene, camera, worldMap, mapLabels, wmCheck, legendIsland, WMW, WMH, ARCH, ISL,
  BIOME, TINT, MMC, recolor, biomeDef, parseMap4, minimap, sprite, PAD, FLAG, PBOAT, WPAL, BOB, renderLayers, stateOf, drawStoneWalls };
})();
