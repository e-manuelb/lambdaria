/* World backdrop for the M3 lessons reference. Copied unchanged from docs/superpowers/specs/assets/top-down-maps.html
   (origin/main, approved M1.6 maps: plaza drawing, characters, night pass), lines 53-1365; only the index page and boot are left out. */
/* Wrapped in one function scope (the only change) so its names (T = 32 tile size, R, P …) do not clash with the key tables. */
const WORLD = (() => {
/* Object drawings, palette, floors, wall tiles, renderer and night pass: copied unchanged from briefs/m1-6-objects/objects.html (Task 1). */
"use strict";
/* ---------- palette and helpers (copied from top-down-village.html) ---------- */
const T = 32, INK = '#1d1a24';
const hx = c => { c = String(c).replace('#', ''); const n = parseInt(c, 16); return [n >> 16 & 255, n >> 8 & 255, n & 255]; };
const toHex = a => '#' + a.map(v => Math.max(0, Math.min(255, Math.round(v))).toString(16).padStart(2, '0')).join('');
const mix = (a, b, t) => { const A = hx(a), B = hx(b); return toHex(A.map((v, i) => v + (B[i] - v) * t)); };
const shade = (c, k) => k >= 0 ? mix(c, '#ffffff', k) : mix(c, '#000000', -k);
const hash = (x, y, s = 0) => { let h = (x * 374761393 + y * 668265263 + s * 2147483647) | 0; h = (h ^ (h >>> 13)) * 1274126177 | 0; return ((h ^ (h >>> 16)) >>> 0) / 4294967296; };
const R = (c, x, y, w, h, col) => { c.fillStyle = col; c.fillRect(x, y, w, h); };
const mod = (a, n) => ((a % n) + n) % n;
function blob(c, cx, cy, r, col, ry) {
  ry = ry || r;
  for (let dy = -ry; dy <= ry; dy++) {
    const w = Math.floor(r * Math.sqrt(Math.max(0, 1 - (dy * dy) / (ry * ry))));
    R(c, cx - w, cy + dy, 2 * w + 1, 1, col);
  }
}
const P = {
  grass: '#7aa84c', grassD: '#64923c', grassL: '#93bf5c', grassT: '#4f7f30',
  stone: ['#c9bea9', '#bdb19d', '#d3c8b4', '#c2b6a0'],
  water: '#4f9fc8', waterD: '#3f88b2', waterL: '#a3dcf2',
  wall: '#efe2c8',
  wood: '#9c6a3c', woodD: '#744a26', woodL: '#b98654',
  floor: '#b47c4a', floorD: '#93603a', floorL: '#c8925c',
  leaf: '#3f7a34', leafD: '#2d5a27', leafL: '#5f9f45', leafLL: '#84c05a',
  metal: '#3a3a44', metalL: '#5a5a66', metalD: '#2a2a32',
};
// Emissive colours: kept exactly as drawn at night (not darkened). Never used for non-lit pixels.
const EM = { win: '#ffd76a', winT: '#fff0b0', lamp: '#ffe07a', lampT: '#fff6c8', scr: '#7fd0ff', scrT: '#d8f4ff', shade: '#ffe9a8', shadeD: '#f0cf7e', star: '#f4f0ff', moon: '#fff4c2', slit: '#ffcf5a' };
const EMSET = new Set(Object.values(EM).map(c => { const [r, g, b] = hx(c); return (r << 16) | (g << 8) | b; }));
const LAMBDA = ['11000', '01000', '01000', '00100', '01100', '10010', '10001'];
function lambda(c, x, y, s, col) { LAMBDA.forEach((row, ry) => [...row].forEach((b, rx) => { if (b === '1') R(c, x + rx * s, y + ry * s, s, s, col); })); }

/* ---------- floors (copied/adapted from the reference) ---------- */
function grassTile(c, X, Y, x, y) {
  R(c, X, Y, T, T, P.grass);
  for (let i = 0; i < 16; i++) R(c, X + (hash(x, y, i) * 31 | 0), Y + (hash(x, y, i + 40) * 31 | 0), 2, 1, i % 3 ? P.grassD : P.grassL);
  for (let i = 0; i < 3; i++) if (hash(x, y, 100 + i) < 0.5) {
    const px = X + 2 + (hash(x, y, 110 + i) * 26 | 0), py = Y + 3 + (hash(x, y, 120 + i) * 24 | 0);
    R(c, px, py + 2, 1, 2, P.grassT); R(c, px + 1, py + 1, 1, 3, P.grassT); R(c, px + 2, py + 2, 1, 2, P.grassT); R(c, px + 1, py, 1, 1, P.grassL);
  }
}
function plankTile(c, X, Y, x, y) {
  R(c, X, Y, T, T, P.floor);
  for (let r = 0; r < 4; r++) {
    const gy = y * 4 + r;
    R(c, X, Y + r * 8, T, 1, P.floorL); R(c, X, Y + r * 8 + 7, T, 1, P.floorD);
    const sx = mod(gy * 23, 64); for (const e of [sx, sx + 64]) { const ex = e - mod(x * T, 64); if (ex >= 0 && ex < T) R(c, X + ex, Y + r * 8, 1, 8, P.floorD); }
    if (hash(x, gy, 4) < 0.3) R(c, X + (hash(x, gy, 5) * 28 | 0), Y + r * 8 + 3, 2, 1, shade(P.floor, -0.1));
  }
}
function wallTile(c, X, Y, kind) {
  if (kind === 'upper' || kind === 'lower') {
    R(c, X, Y, T, T, '#e7d6b8');
    for (let k = 0; k < T; k += 8) R(c, X + k + 3, Y, 2, T, '#ddc9a8');
    if (kind === 'upper') R(c, X, Y, T, 5, '#4a2e1c');
    else { R(c, X, Y + 6, T, 3, '#fff2d6'); R(c, X, Y + 9, T, 20, '#8a5a34'); for (let k = 0; k < T; k += 16) { R(c, X + k + 2, Y + 12, 12, 14, '#7a4c2a'); R(c, X + k + 2, Y + 12, 12, 1, '#9e6c42'); } R(c, X, Y + 29, T, 3, '#4a2e1c'); }
  } else if (kind === 'bwall') {
    R(c, X, Y, T, T, '#2a1c14'); R(c, X, Y, T, 6, '#5a3a22'); R(c, X, Y, T, 1, '#7a5232');
  } else R(c, X, Y, T, T, '#2a1c14');
}

/* ---------- object catalogue ---------- */
// Each def draws in local px: footprint = [0, w*32) × [0, h*32). Three layers:
// under (flat things and soft shadows, no outline), draw (the object, outlined in INK, outline clipped to the footprint), fx (effects).
// o = { night, em(c,x,y,w,h,col) for lit pixels, light(x,y,r) for glow rings }.
const DEFS = [];
const def = d => { d.walkType = d.walkType || 'solid'; d.doors = d.doors || []; d.seats = d.seats || []; DEFS.push(d); return d; };
const em = (c, o, x, y, w, h, colNight, colDay) => R(c, x, y, w, h, o.night ? colNight : colDay);

/* ===== buildings ===== */
function porch(c, b) {
  const W = b.w * T, py = (b.h - 1) * T;
  R(c, 1, py, W - 2, T - 2, '#8a7f70');
  for (let r = 0; r < 3; r++) {
    const off = (r % 2) * 6;
    for (let sx = 1 - off; sx < W - 1; sx += 12) {
      const x0 = Math.max(sx, 1), x1 = Math.min(sx + 11, W - 1);
      if (x1 <= x0) continue;
      const col = P.stone[(hash(sx + b.w * 50, r + b.h * 7, 7) * 4) | 0];
      R(c, x0, py + 1 + r * 10, x1 - x0, 9, col); R(c, x0, py + 1 + r * 10, x1 - x0, 1, shade(col, 0.16)); R(c, x0, py + 9 + r * 10, x1 - x0, 1, shade(col, -0.13));
    }
  }
  R(c, 1, py, W - 2, 3, 'rgba(0,0,0,.22)');
  const dx = b.door * T;
  R(c, dx + 5, py + 4, 22, 14, '#6a3a3a'); R(c, dx + 7, py + 6, 18, 10, '#8a4a44'); for (let k = 0; k < 4; k++) R(c, dx + 9 + k * 4, py + 7, 2, 8, '#9a5a50');
}
function bwin(c, o, cx, wy, wall) {
  const wx = cx - 8;
  R(c, wx - 2, wy - 2, 20, 20, P.woodD);
  if (o.night) { R(c, wx, wy, 16, 16, EM.win); R(c, wx, wy, 16, 2, EM.winT); o.light(cx, wy + 8, 24); }
  else { R(c, wx, wy, 16, 16, '#7fb6d2'); R(c, wx + 9, wy + 9, 7, 7, '#6aa2c0'); R(c, wx + 1, wy + 1, 3, 1, '#d8f0fb'); R(c, wx + 1, wy + 2, 1, 2, '#d8f0fb'); }
  R(c, wx + 7, wy, 2, 16, P.woodD); R(c, wx, wy + 7, 16, 2, P.woodD);
  R(c, wx - 2, wy + 18, 20, 3, P.wood); R(c, wx - 2, wy + 18, 20, 1, P.woodL);
  for (let k = 0; k < 4; k++) R(c, wx + k * 4 + 1, wy + 16, 3, 2, ['#e0505a', '#f2c14a', '#e86ab0', '#f2f0ea'][(k + cx) % 4]);
}
function drawBuilding(c, o, b) {
  const W = b.w * T, py = (b.h - 1) * T, wh = b.wallH, wt = py - wh, rt = 2, rb = wt + 6;
  const wall = b.wall || P.wall;
  // front wall
  R(c, 4, wt, W - 8, wh, wall);
  if (b.stone) {
    for (let r = 0; r * 8 < wh - 6; r++) { const off = (r % 2) * 8; for (let sx = 4 - off; sx < W - 4; sx += 16) R(c, Math.max(sx, 4), wt + r * 8 + 7, 1, 1, shade(wall, -0.18)); R(c, 4, wt + r * 8 + 7, W - 8, 1, shade(wall, -0.1)); }
  } else for (let i = 0; i < W; i++) R(c, 6 + (hash(b.w * 9 + i, b.h, 1) * (W - 14) | 0), wt + 10 + (hash(b.w, i * 7, 2) * (wh - 18) | 0), 2, 1, shade(wall, -0.06));
  R(c, W - 14, wt, 6, wh, shade(wall, -0.1));
  R(c, 4, wt, 4, wh, P.wood); R(c, 4, wt, 1, wh, P.woodL); R(c, W - 8, wt, 4, wh, P.woodD);
  R(c, 4, wt + 6, W - 8, 3, P.woodD);
  for (let i = 0; i * 10 < W - 8; i++) { const x0 = 4 + i * 10, w = Math.min(9, W - 4 - x0); R(c, x0, py - 6, w, 6, i % 2 ? '#a39a8c' : '#968d80'); R(c, x0, py - 6, w, 1, '#b8afa2'); }
  if (b.extraWall) b.extraWall(c, o, W, py, wt);
  for (const cx of b.wins) bwin(c, o, cx, wt + (b.winY || 14));
  // door (on the wall right above the porch door tile)
  const dx = b.door * T + 7, dh = b.doorH || 30;
  R(c, dx - 2, py - dh - 2, 22, dh + 2, P.woodD);
  R(c, dx, py - dh, 18, dh, b.doorCol || '#8a5530');
  for (let k = 1; k < 4; k++) R(c, dx + Math.round(k * 4.5), py - dh, 1, dh, shade(b.doorCol || '#8a5530', -0.2));
  R(c, dx, py - dh, 18, 1, shade(b.doorCol || '#8a5530', 0.2));
  R(c, dx + 13, py - 15, 2, 2, '#f2c14a');
  if (o.night) o.light(dx + 9, py - dh - 4, 16);
  if (b.sign) b.sign(c, o, dx + 9, py - dh - 2, wt);
  // roof: shingle rows
  const roof = b.roof, rD = shade(roof, -0.22), rL = shade(roof, 0.16);
  R(c, 1, rt, W - 2, rb - rt, rD);
  for (let ry = 0, yy = rt + 4; yy < rb - 4; ry++, yy += 6) {
    const off = (ry % 2) * 5;
    for (let xx = 1 - off; xx < W - 1; xx += 10) {
      const x0 = Math.max(xx, 1), x1 = Math.min(xx + 9, W - 1);
      if (x1 <= x0) continue;
      const col = hash(xx + b.w * 31, yy, 3) < 0.15 ? shade(roof, -0.08) : roof;
      R(c, x0, yy, x1 - x0, 5, col); R(c, x0, yy, x1 - x0, 1, rL); R(c, x0, yy + 4, x1 - x0, 1, rD);
    }
  }
  R(c, 1, rt, W - 2, 4, shade(roof, -0.32)); R(c, 1, rt, W - 2, 1, rL);
  R(c, W - 7, rt, 6, rb - rt, 'rgba(0,0,0,.16)');
  R(c, 1, rt, 3, rb - rt, 'rgba(255,255,255,.10)');
  R(c, 1, rb - 4, W - 2, 4, shade(roof, -0.35));
  R(c, 4, rb, W - 8, 3, 'rgba(0,0,0,.18)');
  if (b.roofExtra) b.roofExtra(c, o, W, rt, rb);
  if (b.chimney != null) {
    const cx = b.chimney;
    R(c, cx, rt - 12, 12, 24, '#8a4a36'); R(c, cx + 9, rt - 12, 3, 24, '#6e3626');
    for (let k = 0; k < 4; k++) R(c, cx + (k % 2) * 4, rt - 9 + k * 5, 7, 1, '#6e3626');
    R(c, cx - 2, rt - 15, 16, 4, '#5a5a5a'); R(c, cx - 2, rt - 15, 16, 1, '#7a7a7a');
  }
}
function bdef(kind, variant, w, h, door, b, extra = {}) {
  b.w = w; b.h = h; b.door = door;
  return def(Object.assign({
    group: 'buildings', kind, variant, w, h, walkType: 'solid', walkNote: 'solid; porch row ' + (h - 1) + ' walkable',
    doors: [[door, h - 1]], lights: 'windows', floor: 'grass',
    under(c) { porch(c, b); }, draw(c, o) { drawBuilding(c, o, b); },
  }, extra));
}
const signPlate = (c, x, y, w, h) => { R(c, x - 1, y - 1, w + 2, h + 2, INK); R(c, x, y, w, h, '#f2e2b0'); R(c, x, y + h - 1, w, 1, '#d8c690'); };
bdef('building_study_room', '—', 5, 5, 2, {
  roof: '#3f6fb0', wallH: 50, wins: [30, 130], chimney: 118,
  sign(c, o, cx, top, wt) { signPlate(c, cx - 12, wt + 11, 24, 11); lambda(c, cx - 2, wt + 13, 1, '#7a2e1e'); },
  extraWall(c, o, W, py, wt) { bwin(c, o, 56, wt + 14); bwin(c, o, 104, wt + 14); },
}, { note: 'Rust Academy; small λ sign above the door. Interior: study room.' });
bdef('building_cafe', '—', 4, 5, 2, {
  roof: '#b4523a', wall: '#f3e9d6', wallH: 54, wins: [30, 104], winY: 22, chimney: 18, doorCol: '#3f7fb6',
  extraWall(c, o, W, py, wt) {
    // awning over the windows, striped, with a scalloped edge
    for (const [x0, x1] of [[10, 52], [86, 120]]) {
      for (let x = x0; x < x1; x++) { const s = ((x - x0) >> 2) % 2; R(c, x, wt + 10, 1, 8, s ? '#f2ede2' : '#c94a3c'); if ((x - x0) % 8 < 6) R(c, x, wt + 18, 1, 2, s ? '#d8d0c0' : '#a83a30'); }
      R(c, x0, wt + 10, x1 - x0, 1, '#e8786a'); R(c, x1 - 3, wt + 10, 3, 10, 'rgba(0,0,0,.18)');
    }
  },
  sign(c, o, cx, top, wt) {
    signPlate(c, cx - 9, wt + 11, 18, 12);
    R(c, cx - 5, wt + 15, 8, 6, '#f2f0ea'); R(c, cx - 5, wt + 15, 8, 1, '#7a4a2e'); R(c, cx + 3, wt + 16, 2, 3, '#f2f0ea'); R(c, cx - 6, wt + 21, 10, 1, '#c8c0b4');
    R(c, cx - 3, wt + 12, 1, 2, '#c8c0b4'); R(c, cx, wt + 12, 1, 2, '#c8c0b4');
  },
}, { note: 'Café: striped awnings over the windows, cup sign.' });
bdef('building_arena', '—', 8, 6, 3, {
  roof: '#9a3f3a', wall: '#d8d0c2', stone: true, wallH: 62, wins: [], doorH: 38, doorCol: '#6b3a2a',
  extraWall(c, o, W, py, wt) {
    // arrow slits
    for (const sx of [22, 70, 160, 208, 234]) { R(c, sx - 1, wt + 16, 6, 20, '#8a8070'); if (o.night) { R(c, sx, wt + 17, 4, 18, EM.slit); o.light(sx + 2, wt + 26, 16); } else R(c, sx, wt + 17, 4, 18, '#2a2630'); }
    // columns beside the door
    for (const cx of [88, 130]) { R(c, cx, wt + 9, 10, 47, '#e8e2d6'); R(c, cx, wt + 9, 3, 47, '#f6f2ea'); R(c, cx + 7, wt + 9, 3, 47, '#b8b0a2'); R(c, cx - 2, wt + 9, 14, 4, '#c8c0b2'); R(c, cx - 2, py - 10, 14, 4, '#c8c0b2'); }
    // banners
    for (const bx of [40, 176]) {
      R(c, bx - 2, wt + 10, 22, 3, P.woodD);
      R(c, bx, wt + 13, 18, 30, '#a8343a'); R(c, bx, wt + 13, 2, 30, '#c8464c'); R(c, bx + 16, wt + 13, 2, 30, '#7a2228');
      for (let k = 0; k < 3; k++) R(c, bx + k * 6, wt + 43, 6 - (k === 1 ? 0 : 0), 3 - (k % 2), '#a8343a');
      R(c, bx, wt + 13, 18, 1, '#e8c65a'); R(c, bx + 2, wt + 40, 14, 1, '#e8c65a');
      for (let i = 0; i < 9; i++) { R(c, bx + 4 + i, wt + 20 + i * 2, 2, 2, '#e8c65a'); R(c, bx + 12 - i, wt + 20 + i * 2, 2, 2, '#e8c65a'); }
    }
  },
  sign(c, o, cx, top, wt) { R(c, cx - 13, top - 4, 26, 4, '#c8c0b2'); R(c, cx - 13, top - 4, 26, 1, '#e8e2d6'); },
  roofExtra(c, o, W, rt, rb) { for (let x = 8; x < W - 8; x += 24) { R(c, x, rt + 2, 12, 8, '#7a3430'); R(c, x, rt + 2, 12, 2, '#b85a52'); } },
}, { note: 'Arena: stone wall, columns, two banners, arrow slits (lit at night). Door tile local (3,5).' });
bdef('building_library', '—', 5, 5, 2, {
  roof: '#5d5a8e', wall: '#ebe0cc', wallH: 52, wins: [24, 50, 110, 136], chimney: null,
  extraWall(c, o, W, py, wt) { for (const cx of [64, 92]) { R(c, cx, wt + 9, 6, 37, '#f6efe2'); R(c, cx + 4, wt + 9, 2, 37, '#c8bea8'); R(c, cx - 1, wt + 9, 8, 2, '#d8cebc'); } },
  sign(c, o, cx, top, wt) {
    signPlate(c, cx - 10, wt + 11, 20, 11);
    R(c, cx - 7, wt + 13, 7, 7, '#3f6fb0'); R(c, cx, wt + 13, 7, 7, '#3f6fb0'); R(c, cx - 6, wt + 14, 5, 5, '#f2efe6'); R(c, cx + 1, wt + 14, 5, 5, '#f2efe6'); R(c, cx, wt + 13, 1, 7, '#2a4a80');
  },
}, { note: 'Library: four windows, two pilasters, open-book sign.' });
for (const [v, roof] of [['rose', '#c46a82'], ['orange', '#d07a3a'], ['green', '#4f8a4a']]) {
  bdef('house_small', v, 3, 4, 1, { roof, wallH: 44, wins: [19, 77], winY: 12, chimney: 64 },
    { note: 'Old maps: rose h=114, orange/green h=132. New h is the same for all three variants.' });
}

/* ===== plaza ===== */
def({ group: 'plaza', kind: 'tree', variant: 'round', w: 1, h: 1, floor: 'grass',
  under(c) { blob(c, 16, 28, 12, 'rgba(0,0,0,.2)', 3); },
  draw(c) {
    R(c, 13, 10, 7, 19, '#7a4e2c'); R(c, 17, 10, 3, 19, '#5e3a20'); R(c, 14, 12, 1, 13, '#946038');
    R(c, 11, 26, 3, 3, '#7a4e2c'); R(c, 19, 26, 3, 3, '#5e3a20');
    blob(c, 16, -1, 14, P.leafD, 13); blob(c, 15, -3, 12, P.leaf, 11); blob(c, 11, -7, 7, P.leafL, 5); blob(c, 22, 2, 5, P.leafL, 4); blob(c, 9, -9, 3, P.leafLL, 2);
    for (let i = 0; i < 9; i++) R(c, 7 + (hash(1, 2, i + 20) * 17 | 0), -9 + (hash(1, 2, i + 40) * 16 | 0), 2, 2, i % 2 ? P.leafLL : P.leafD);
  }, note: 'Trunk on the tile, canopy rises above.' });
def({ group: 'plaza', kind: 'tree', variant: 'pine', w: 1, h: 1, floor: 'grass',
  under(c) { blob(c, 16, 28, 11, 'rgba(0,0,0,.2)', 3); },
  draw(c) {
    R(c, 14, 16, 5, 13, '#7a4e2c'); R(c, 17, 16, 2, 13, '#5e3a20');
    for (let k = 0; k < 4; k++) {
      const hw = 5 + k * 3, yy = -22 + k * 9;
      for (let r = 0; r < 10; r++) {
        const w = Math.round(hw * r / 9), y = yy + r;
        R(c, 16 - w, y, 2 * w + 1, 1, r < 2 ? P.leafL : P.leaf);
        R(c, 16 + Math.ceil(w / 3), y, w - Math.ceil(w / 3) + 1, 1, P.leafD);
        if (r > 1 && w > 2) R(c, 16 - w, y, 2, 1, P.leafL);
        if (r === 9) R(c, 16 - w, y, 2 * w + 1, 1, P.leafD);
      }
    }
  }, note: 'Four tiers; dark side on the right.' });
def({ group: 'plaza', kind: 'lamp_post', variant: '—', w: 1, h: 1, floor: 'grass', lights: 'lamp head',
  under(c) { blob(c, 16, 28, 9, 'rgba(0,0,0,.2)', 2); },
  draw(c, o) {
    R(c, 10, 23, 12, 6, P.metal); R(c, 10, 23, 12, 1, P.metalL); R(c, 19, 24, 3, 5, P.metalD);
    R(c, 14, -16, 4, 39, P.metal); R(c, 14, -16, 1, 39, P.metalL); R(c, 17, -16, 1, 39, P.metalD);
    R(c, 9, -30, 14, 14, P.metalD);
    if (o.night) { R(c, 11, -28, 10, 10, EM.lamp); R(c, 12, -27, 4, 3, EM.lampT); o.light(16, -23, 56); }
    else { R(c, 11, -28, 10, 10, '#cfe4ea'); R(c, 12, -27, 2, 4, '#f4fbfd'); R(c, 18, -28, 3, 10, '#a8c4cc'); }
    R(c, 8, -33, 16, 3, P.metal); R(c, 8, -33, 16, 1, P.metalL); R(c, 14, -36, 4, 3, P.metal);
  }, note: 'Head rises above the tile; lit at night.' });
def({ group: 'plaza', kind: 'fountain', variant: '—', w: 2, h: 2, floor: 'grass',
  under(c) { blob(c, 32, 40, 29, 'rgba(0,0,0,.2)', 21); },
  draw(c) {
    blob(c, 32, 39, 28, '#a39a8c', 22);
    blob(c, 32, 36, 28, '#c9bea9', 22); blob(c, 31, 35, 26, '#d8cfbd', 20);
    blob(c, 32, 37, 23, '#8d8476', 17); blob(c, 32, 38, 22, P.water, 16);
    for (let r = 0; r < 2; r++) { const rr = 12 + r * 7; for (let a = 0; a < 14; a++) { const an = a / 14 * Math.PI * 2; R(c, Math.round(32 + Math.cos(an) * rr), Math.round(40 + Math.sin(an) * rr * 0.62), 2, 1, P.waterL); } }
    R(c, 29, 10, 7, 27, '#bdb19d'); R(c, 29, 10, 2, 27, '#d3c8b4'); R(c, 34, 10, 2, 27, '#9a8f7e');
    blob(c, 32, 10, 9, '#c9bea9', 4); blob(c, 31, 9, 8, '#d8cfbd', 3); blob(c, 32, 10, 6, P.water, 2);
  },
  fx(c) {
    for (const side of [-1, 1]) for (let i = 1; i < 10; i++) { const t = i / 10; const x = Math.round(32 + side * 17 * t), y = Math.round(4 + 28 * t - 80 * t * (1 - t)); R(c, x - (side < 0 ? 1 : 0), y, 2, 2, i % 3 ? '#cfeffd' : '#ffffff'); }
  }, note: 'Water jets are an effect (rise above the basin).' });
function benchDraw(c, f) {
  const M = P.metal, wD = P.woodD, w = P.wood, wL = P.woodL, wDD = shade(P.woodD, -0.18);
  if (f === 'sw') { // backrest at the top, seated person faces down
    R(c, 2, -5, 28, 9, wD); R(c, 3, -4, 26, 3, wL); R(c, 3, 0, 26, 3, w); R(c, 27, -4, 2, 7, wDD);
    R(c, 5, 4, 3, 8, M); R(c, 24, 4, 3, 8, M);
    R(c, 1, 11, 30, 12, wD); R(c, 2, 12, 28, 4, wL); R(c, 2, 16, 28, 1, wD); R(c, 2, 17, 28, 3, w); R(c, 1, 20, 30, 3, wDD);
    R(c, 4, 23, 3, 6, M); R(c, 25, 23, 3, 6, P.metalD);
  } else if (f === 'ne') { // backrest at the bottom, faces up
    R(c, 1, 3, 30, 10, wD); R(c, 2, 4, 28, 3, wL); R(c, 2, 8, 28, 3, w);
    R(c, 2, 13, 28, 12, wD); R(c, 3, 14, 26, 4, w); R(c, 3, 19, 26, 4, w); R(c, 2, 13, 28, 1, wL); R(c, 27, 14, 2, 10, wDD);
    R(c, 4, 25, 3, 4, M); R(c, 25, 25, 3, 4, P.metalD);
  } else if (f === 'se') { // faces right, backrest on the left
    R(c, 2, -4, 8, 30, wD); R(c, 3, -3, 3, 28, wL); R(c, 6, -3, 3, 28, w);
    R(c, 9, 2, 21, 23, wD); R(c, 10, 3, 5, 20, wL); R(c, 16, 3, 5, 20, w); R(c, 22, 3, 5, 20, w); R(c, 27, 2, 3, 23, wDD);
    R(c, 3, 26, 3, 3, M); R(c, 11, 25, 3, 4, M); R(c, 25, 25, 3, 4, P.metalD);
  } else { // nw: faces left, backrest on the right (drawn, not mirrored: right faces stay darker)
    R(c, 2, 2, 21, 23, wD); R(c, 3, 3, 5, 20, wL); R(c, 9, 3, 5, 20, w); R(c, 15, 3, 5, 20, w); R(c, 2, 2, 21, 1, wL);
    R(c, 22, -4, 8, 30, wD); R(c, 23, -3, 3, 28, w); R(c, 26, -3, 3, 28, wDD);
    R(c, 4, 25, 3, 4, M); R(c, 18, 25, 3, 4, M); R(c, 26, 26, 3, 3, P.metalD);
  }
}
for (const f of ['sw', 'ne', 'se', 'nw']) def({ group: 'plaza', kind: 'bench', variant: f, w: 1, h: 1, floor: 'grass', walkType: 'seat', seats: [[0, 0, f]],
  under(c) { R(c, 2, 26, 28, 3, 'rgba(0,0,0,.16)'); },
  draw(c) { benchDraw(c, f); },
  note: f === 'sw' ? 'Backrest at the top; seated person faces down.' : f === 'ne' ? 'Backrest at the bottom (in front of the seated person); faces up.' : 'Side bench (backrest on the ' + (f === 'se' ? 'left' : 'right') + '). Spec only has front/back seated poses: recommend turning side benches to sw/ne (Task 2).' });
function fenceDraw(c, l, r) {
  const x0 = l ? 0 : (r ? 13 : 5), x1 = r ? 32 : (l ? 19 : 27);
  R(c, x0, 10, x1 - x0, 4, P.woodD); R(c, x0, 10, x1 - x0, 1, P.woodL); R(c, x0, 19, x1 - x0, 4, P.woodD); R(c, x0, 19, x1 - x0, 1, P.woodL);
  R(c, 13, 3, 6, 25, P.wood); R(c, 13, 3, 2, 25, P.woodL); R(c, 17, 3, 2, 25, P.woodD); R(c, 13, 3, 6, 1, '#d6a370');
}
const FENCE = {};
for (const [v, l, r, tab] of [['single', 0, 0, 1], ['joined W+E (middle of a run)', 1, 1, 1], ['run end (joins E)', 0, 1, 0], ['run end (joins W)', 1, 0, 0]])
  FENCE[v] = def({ group: 'plaza', kind: 'fence', variant: v, w: 1, h: 1, floor: 'grass', table: !!tab, card: false,
    under(c) { R(c, l ? 0 : 5, 27, (r ? 32 : 27) - (l ? 0 : 5), 2, 'rgba(0,0,0,.15)'); },
    draw(c) { fenceDraw(c, l, r); }, note: 'Rails join the neighbour fences (variant from the sides that have a fence).' });
def({ group: 'plaza', kind: 'flower_bed', variant: '—', w: 1, h: 1, floor: 'grass',
  under(c) { R(c, 3, 27, 26, 2, 'rgba(0,0,0,.18)'); },
  draw(c) {
    R(c, 2, 14, 28, 14, P.woodD); R(c, 2, 14, 28, 1, P.woodL); R(c, 4, 15, 24, 6, '#6e4c32'); R(c, 2, 21, 28, 1, P.woodL); R(c, 2, 22, 28, 5, P.wood); R(c, 26, 15, 4, 13, shade(P.woodD, -0.15));
    const cols = ['#e0505a', '#f2c14a', '#e86ab0', '#f2f0ea', '#8a62c8'];
    for (let i = 0; i < 5; i++) { const x = 5 + i * 5, y = 6 + (i % 2) * 3; R(c, x + 1, y + 3, 1, 15 - y - 3 + 6, P.leafD); R(c, x + 2, y + 6, 2, 2, P.leafL); R(c, x, y, 3, 3, cols[i]); R(c, x + 1, y + 1, 1, 1, '#f2c14a'); }
  }, note: 'Flowers stay inside the tile (h=0).' });
def({ group: 'plaza', kind: 'signpost', variant: '—', w: 1, h: 1, floor: 'grass',
  under(c) { R(c, 11, 27, 10, 2, 'rgba(0,0,0,.2)'); },
  draw(c) {
    R(c, 14, 12, 4, 17, P.woodD); R(c, 14, 12, 1, 17, P.wood);
    R(c, 2, 3, 23, 11, P.woodL); for (let k = 0; k < 5; k++) R(c, 25 + k, 3 + k, 1, 11 - 2 * k, P.woodL);
    R(c, 2, 3, 23, 1, '#d6a370'); R(c, 2, 12, 26, 2, P.wood);
    R(c, 5, 6, 14, 1, P.woodD); R(c, 5, 9, 10, 1, P.woodD);
  }, note: 'Direction text is an on-screen label (translated), not drawn.' });
def({ group: 'plaza', kind: 'notice_board', variant: 'sw', w: 1, h: 1, floor: 'grass',
  under(c) { R(c, 3, 27, 26, 2, 'rgba(0,0,0,.18)'); },
  draw(c) {
    R(c, 4, 18, 3, 11, P.woodD); R(c, 25, 18, 3, 11, shade(P.woodD, -0.15));
    R(c, 1, 2, 30, 3, P.wood); R(c, 1, 2, 30, 1, P.woodL);
    R(c, 2, 5, 28, 16, P.woodD); R(c, 4, 7, 24, 12, '#c9a26e'); R(c, 27, 5, 3, 16, shade(P.woodD, -0.15));
    R(c, 6, 8, 7, 6, '#f2efe6'); R(c, 15, 9, 6, 8, '#f2e2b0'); R(c, 22, 8, 5, 5, '#a8d8f0'); R(c, 7, 15, 6, 3, '#f2c0d0');
    R(c, 9, 8, 1, 1, '#e0505a'); R(c, 17, 9, 1, 1, '#3f6fb0'); R(c, 24, 8, 1, 1, '#e0505a');
    R(c, 7, 10, 5, 1, '#8a8a99'); R(c, 7, 12, 4, 1, '#8a8a99'); R(c, 16, 11, 4, 1, '#8a8a99'); R(c, 16, 13, 4, 1, '#8a8a99');
  }, note: 'Facing sw (front toward the viewer); notes are colour blocks, no text.' });

/* ===== interior ===== */
def({ group: 'interior', kind: 'door_interior', variant: 'top wall', w: 1, h: 1, floor: 'planks', wall: 'top', walkType: 'walk', doors: [[0, 0]], front: [0, 1],
  draw(c) {
    R(c, 3, -26, 26, 58, P.woodD); R(c, 3, -26, 26, 1, P.woodL);
    R(c, 6, -23, 20, 52, '#8a5530'); R(c, 6, -23, 20, 1, '#a8703f');
    for (let k = 1; k < 4; k++) R(c, 6 + k * 5, -23, 1, 52, '#6e4022');
    R(c, 8, -19, 16, 14, '#7a4a2a'); R(c, 8, 1, 16, 20, '#7a4a2a'); R(c, 8, -19, 16, 1, '#9a6038'); R(c, 8, 1, 16, 1, '#9a6038');
    R(c, 21, 4, 2, 3, '#f2c14a'); R(c, 26, -26, 3, 58, shade(P.woodD, -0.2));
    R(c, 3, 29, 26, 3, '#5a3a22');
  }, note: 'Door piece on a top wall: door tile (0,0) is the wall tile, the front tile (0,1) is one step into the room. It can also sit on the bottom wall, as in the reference study room (next card).' });
def({ group: 'interior', kind: 'door_interior', variant: 'bottom wall', w: 1, h: 1, floor: 'planks', wall: 'bottom', walkType: 'walk', doors: [[0, 0]], front: [0, -1], table: false,
  under(c) { R(c, 3, 4, 26, 22, '#6a3a3a'); R(c, 5, 6, 22, 18, '#8a4a44'); for (let k = 0; k < 5; k++) R(c, 6 + k * 4, 8, 2, 14, '#9a5a50'); },
  draw() {}, note: 'Same piece on the bottom wall (reference study-room.png): only a mat on the door tile; the dark wall top is flat, h=0. Front tile (0,-1).' });
def({ group: 'interior', kind: 'desk_study', variant: '—', w: 1, h: 1, floor: 'planks',
  under(c) { R(c, 2, 27, 28, 2, 'rgba(0,0,0,.2)'); },
  draw(c) {
    R(c, 3, 22, 3, 7, P.woodD); R(c, 26, 22, 3, 7, shade(P.woodD, -0.2));
    R(c, 1, 4, 30, 13, P.woodL); R(c, 1, 4, 30, 1, '#d6a370'); R(c, 1, 17, 30, 6, P.woodD); R(c, 28, 4, 3, 19, shade(P.woodD, -0.12));
    R(c, 11, 18, 10, 3, P.wood); R(c, 15, 19, 2, 1, '#f2c14a');
    R(c, 4, 7, 14, 8, '#f2efe6'); R(c, 11, 7, 1, 8, '#c8c2b4'); R(c, 5, 9, 4, 1, '#8a8a99'); R(c, 13, 9, 4, 1, '#8a8a99'); R(c, 5, 11, 3, 1, '#8a8a99'); R(c, 13, 11, 3, 1, '#8a8a99');
    R(c, 21, 6, 6, 8, '#3f6fb0'); R(c, 25, 6, 2, 8, '#2f5590'); R(c, 22, 3, 1, 3, '#f2c14a'); R(c, 24, 2, 1, 4, '#e0505a');
  }, note: 'Pairs with a chair on the tile in front.' });
function monitorFront(c, o, x, y) {
  R(c, x, y, 24, 13, '#22222a');
  if (o.night) { R(c, x + 2, y + 2, 20, 9, EM.scr); R(c, x + 3, y + 3, 9, 1, EM.scrT); R(c, x + 3, y + 5, 13, 1, EM.scrT); R(c, x + 3, y + 7, 7, 1, EM.scrT); o.light(x + 12, y + 6, 24); }
  else { R(c, x + 2, y + 2, 20, 9, '#2e5a78'); R(c, x + 3, y + 3, 9, 1, '#9fd0ec'); R(c, x + 3, y + 5, 13, 1, '#e8c65a'); R(c, x + 3, y + 7, 7, 1, '#9fd0ec'); }
  R(c, x + 10, y + 13, 4, 2, P.metal);
}
def({ group: 'interior', kind: 'desk_computer', variant: 'sw', w: 2, h: 1, floor: 'planks', lights: 'screen', proposed: true,
  under(c) { R(c, 2, 27, 60, 2, 'rgba(0,0,0,.2)'); },
  draw(c, o) {
    R(c, 3, 24, 4, 5, P.woodD); R(c, 57, 24, 4, 5, shade(P.woodD, -0.2));
    R(c, 1, 6, 62, 13, P.woodL); R(c, 1, 6, 62, 1, '#d6a370'); R(c, 1, 19, 62, 6, P.woodD); R(c, 60, 6, 3, 19, shade(P.woodD, -0.12));
    R(c, 6, 20, 14, 4, P.wood); R(c, 12, 21, 2, 1, '#f2c14a');
    monitorFront(c, o, 20, 1);
    R(c, 21, 15, 22, 3, '#d8d8e0'); R(c, 21, 17, 22, 1, '#a8a8b4'); R(c, 47, 15, 3, 3, '#d8d8e0');
    R(c, 6, 9, 8, 6, '#e8e0d0'); R(c, 7, 10, 6, 2, '#5a3820');
  }, note: 'Not in the current maps: footprint proposed. Chair goes on the tile in front (below).' });
def({ group: 'interior', kind: 'desk_computer', variant: 'se', w: 1, h: 2, floor: 'planks', lights: 'screen', proposed: true,
  under(c) { R(c, 2, 59, 28, 2, 'rgba(0,0,0,.2)'); },
  draw(c, o) {
    R(c, 3, 56, 4, 5, P.woodD); R(c, 24, 56, 4, 5, shade(P.woodD, -0.2));
    R(c, 2, 2, 22, 51, P.woodL); R(c, 2, 2, 22, 1, '#d6a370'); R(c, 24, 2, 6, 51, P.woodD); R(c, 2, 53, 28, 4, shade(P.woodD, -0.1));
    R(c, 25, 10, 4, 12, P.wood); R(c, 26, 15, 1, 2, '#f2c14a');
    R(c, 4, 16, 5, 30, '#22222a'); R(c, 4, 16, 5, 1, '#3a3a44');
    if (o.night) { R(c, 9, 17, 2, 28, EM.scr); o.light(12, 31, 22); } else R(c, 9, 17, 2, 28, '#2e5a78');
    R(c, 3, 29, 2, 4, P.metal);
    R(c, 14, 21, 4, 20, '#d8d8e0'); R(c, 17, 21, 1, 20, '#a8a8b4'); R(c, 14, 44, 3, 3, '#d8d8e0');
    R(c, 6, 5, 8, 7, '#e8e0d0'); R(c, 7, 6, 6, 2, '#5a3820');
  }, note: 'Not in the current maps: footprint proposed. Faces right: the monitor is seen from the side, the user sits on the tile to the right.' });
function chairWood(c, f) {
  const wD = P.woodD, w = P.wood, wL = P.woodL, dd = shade(P.woodD, -0.2);
  if (f === 'sw') {
    R(c, 7, -8, 18, 12, wD); R(c, 8, -7, 16, 4, wL); R(c, 8, -2, 16, 4, w); R(c, 23, -7, 2, 10, dd);
    R(c, 8, 4, 2, 6, wD); R(c, 22, 4, 2, 6, dd);
    R(c, 6, 9, 20, 13, wD); R(c, 7, 10, 18, 8, wL); R(c, 6, 18, 20, 4, wD); R(c, 24, 10, 2, 12, dd);
    R(c, 7, 22, 3, 7, wD); R(c, 22, 22, 3, 7, dd);
  } else if (f === 'ne') {
    R(c, 6, 4, 20, 10, wD); R(c, 7, 5, 18, 6, wL);
    R(c, 7, 12, 18, 13, wD); R(c, 8, 13, 16, 4, w); R(c, 8, 18, 16, 4, w); R(c, 7, 12, 18, 1, wL); R(c, 23, 13, 2, 12, dd);
    R(c, 7, 25, 3, 4, wD); R(c, 22, 25, 3, 4, dd);
  } else if (f === 'se') {
    R(c, 5, -6, 6, 29, wD); R(c, 6, -5, 2, 27, wL); R(c, 8, -5, 2, 27, w);
    R(c, 10, 6, 17, 16, wD); R(c, 11, 7, 13, 11, wL); R(c, 24, 6, 3, 16, dd); R(c, 10, 18, 17, 4, wD);
    R(c, 6, 23, 3, 6, wD); R(c, 12, 22, 3, 7, wD); R(c, 23, 22, 3, 7, dd);
  } else {
    R(c, 5, 6, 17, 16, wD); R(c, 6, 7, 15, 11, wL); R(c, 5, 18, 17, 4, wD);
    R(c, 21, -6, 6, 29, wD); R(c, 22, -5, 2, 27, w); R(c, 24, -5, 2, 27, dd);
    R(c, 6, 22, 3, 7, wD); R(c, 17, 22, 3, 7, wD); R(c, 23, 23, 3, 6, dd);
  }
}
function chairOffice(c, f) {
  const F = '#3a3f58', FL = '#5a6080', FD = '#2a2e40', M = '#4a4a56', MD = '#2a2a32';
  const base = y => { R(c, 15, y - 5, 2, 5, M); R(c, 8, y, 16, 2, M); R(c, 8, y, 16, 1, '#6a6a76'); R(c, 6, y + 2, 3, 3, MD); R(c, 15, y + 2, 2, 3, MD); R(c, 23, y + 2, 3, 3, MD); };
  if (f === 'sw') {
    R(c, 9, -9, 14, 1, F); R(c, 8, -8, 16, 12, F); R(c, 9, -7, 6, 3, FL); R(c, 22, -8, 2, 12, FD);
    R(c, 15, 4, 2, 4, M);
    R(c, 5, 6, 3, 8, MD); R(c, 24, 6, 3, 8, MD);
    R(c, 7, 8, 18, 1, F); R(c, 6, 9, 20, 10, F); R(c, 7, 9, 10, 3, FL); R(c, 6, 17, 20, 2, FD); R(c, 24, 9, 2, 10, FD);
    base(24);
  } else if (f === 'ne') {
    R(c, 7, 3, 18, 1, F); R(c, 6, 4, 20, 9, F); R(c, 7, 4, 10, 3, FL);
    R(c, 5, 5, 3, 7, MD); R(c, 24, 5, 3, 7, MD);
    R(c, 9, 10, 14, 1, FD); R(c, 8, 11, 16, 11, FD); R(c, 9, 12, 14, 1, F); R(c, 15, 12, 2, 9, '#22263a'); R(c, 22, 11, 2, 11, '#1f2232');
    base(24);
  } else if (f === 'se') {
    R(c, 5, -6, 6, 26, F); R(c, 6, -7, 4, 1, F); R(c, 6, -5, 2, 24, FL); R(c, 9, -5, 2, 25, FD);
    R(c, 11, 5, 15, 1, F); R(c, 10, 6, 17, 14, F); R(c, 11, 6, 8, 3, FL); R(c, 25, 6, 2, 14, FD); R(c, 10, 18, 17, 2, FD);
    R(c, 13, 3, 10, 3, MD);
    base(25);
  } else {
    R(c, 6, 5, 15, 1, F); R(c, 5, 6, 17, 14, F); R(c, 6, 6, 8, 3, FL); R(c, 5, 18, 17, 2, FD);
    R(c, 9, 3, 10, 3, MD);
    R(c, 21, -6, 6, 26, F); R(c, 22, -7, 4, 1, F); R(c, 22, -5, 2, 24, F); R(c, 24, -5, 3, 25, FD);
    base(25);
  }
}
const sideNote = f => f === 'se' || f === 'nw' ? ' Side facing: spec only has front/back seated poses (see benches, Task 2).' : '';
for (const f of ['sw', 'ne', 'se', 'nw']) def({ group: 'interior', kind: 'chair_wood', variant: f, w: 1, h: 1, floor: 'planks', walkType: 'seat', seats: [[0, 0, f]],
  under(c) { R(c, 6, 27, 20, 2, 'rgba(0,0,0,.18)'); }, draw(c) { chairWood(c, f); },
  note: (f === 'sw' ? 'Backrest at the top, faces down.' : f === 'ne' ? 'Backrest at the bottom, faces up.' : 'Backrest on the ' + (f === 'se' ? 'left, faces right.' : 'right, faces left.')) + sideNote(f) });
for (const f of ['sw', 'ne', 'se', 'nw']) def({ group: 'interior', kind: 'chair_office', variant: f, w: 1, h: 1, floor: 'planks', walkType: 'seat', seats: [[0, 0, f]], proposed: true,
  under(c) { blob(c, 16, 28, 10, 'rgba(0,0,0,.18)', 2); }, draw(c) { chairOffice(c, f); },
  note: 'Not in the current maps: footprint proposed.' + sideNote(f) });
const FAB = '#3f7f8a', FABL = '#5aa0a8', FABD = '#2c5e68';
def({ group: 'interior', kind: 'sofa', variant: 'se', w: 1, h: 2, floor: 'planks', walkType: 'seat', seats: [[0, 0, 'se'], [0, 1, 'se']],
  under(c) { R(c, 2, 60, 28, 2, 'rgba(0,0,0,.2)'); },
  draw(c) {
    R(c, 1, 1, 10, 61, FABD); R(c, 2, 2, 4, 58, FAB); R(c, 2, 2, 8, 1, FABL);
    R(c, 1, 1, 29, 10, FAB); R(c, 2, 2, 27, 2, FABL); R(c, 26, 3, 4, 8, FABD);
    R(c, 11, 11, 16, 20, FABL); R(c, 11, 32, 16, 20, FABL); R(c, 11, 31, 16, 1, FABD); R(c, 12, 12, 6, 2, '#7cc0c6'); R(c, 12, 33, 6, 2, '#7cc0c6');
    R(c, 27, 11, 3, 41, FABD);
    R(c, 1, 52, 29, 9, FAB); R(c, 2, 52, 27, 2, FABL); R(c, 1, 57, 29, 4, FABD); R(c, 26, 52, 4, 9, FABD);
    R(c, 3, 61, 3, 1, P.woodD); R(c, 25, 61, 3, 1, P.woodD);
  }, note: 'One piece: backrest on the left, two seat tiles facing right (se).' });
def({ group: 'interior', kind: 'sofa', variant: 'sw', w: 2, h: 1, floor: 'planks', walkType: 'seat', seats: [[0, 0, 'sw'], [1, 0, 'sw']],
  under(c) { R(c, 2, 28, 60, 2, 'rgba(0,0,0,.2)'); },
  draw(c) {
    R(c, 1, -8, 62, 15, FABD); R(c, 2, -7, 60, 4, FAB); R(c, 2, -7, 60, 1, FABL);
    R(c, 1, 0, 10, 28, FAB); R(c, 2, 1, 8, 2, FABL); R(c, 53, 0, 10, 28, FAB); R(c, 54, 1, 8, 2, FABL); R(c, 60, 0, 3, 28, FABD);
    R(c, 11, 7, 21, 16, FABL); R(c, 32, 7, 21, 16, FABL); R(c, 31, 7, 1, 16, FABD); R(c, 12, 8, 7, 2, '#7cc0c6'); R(c, 33, 8, 7, 2, '#7cc0c6');
    R(c, 1, 23, 62, 6, FABD); R(c, 1, 23, 10, 1, FAB); R(c, 53, 23, 10, 1, FAB);
    R(c, 4, 29, 3, 2, P.woodD); R(c, 57, 29, 3, 2, P.woodD);
  }, note: 'Same sofa turned: backrest at the top (rises above), two seat tiles facing down (sw).' });
def({ group: 'interior', kind: 'table_study', variant: 'along_x', w: 2, h: 1, floor: 'planks',
  under(c) { R(c, 2, 27, 60, 2, 'rgba(0,0,0,.2)'); },
  draw(c) {
    R(c, 3, 24, 4, 5, P.woodD); R(c, 57, 24, 4, 5, shade(P.woodD, -0.2));
    R(c, 1, 3, 62, 17, P.woodL); R(c, 1, 3, 62, 1, '#d6a370'); R(c, 1, 20, 62, 5, P.woodD); R(c, 60, 3, 3, 22, shade(P.woodD, -0.12));
    R(c, 8, 7, 14, 10, '#f2efe6'); R(c, 10, 9, 9, 1, '#8a8a99'); R(c, 10, 11, 7, 1, '#8a8a99'); R(c, 10, 13, 8, 1, '#8a8a99');
    R(c, 25, 12, 10, 2, '#f2c14a'); R(c, 35, 12, 2, 2, '#3a3a44');
    R(c, 44, 7, 7, 8, '#e8e0d0'); R(c, 51, 9, 2, 4, '#e8e0d0'); R(c, 45, 8, 5, 2, '#5a3820'); R(c, 49, 8, 2, 7, '#c8c0b4');
  }, note: 'Long side along x; chairs go around it.' });
def({ group: 'interior', kind: 'table_study', variant: 'along_y', w: 1, h: 2, floor: 'planks',
  under(c) { R(c, 4, 59, 24, 2, 'rgba(0,0,0,.2)'); },
  draw(c) {
    R(c, 5, 57, 4, 4, P.woodD); R(c, 23, 57, 4, 4, shade(P.woodD, -0.2));
    R(c, 3, 2, 26, 50, P.woodL); R(c, 3, 2, 26, 1, '#d6a370'); R(c, 26, 2, 3, 55, shade(P.woodD, -0.12)); R(c, 3, 52, 26, 5, P.woodD);
    R(c, 7, 8, 13, 15, '#f2efe6'); R(c, 9, 11, 8, 1, '#8a8a99'); R(c, 9, 14, 6, 1, '#8a8a99'); R(c, 9, 17, 7, 1, '#8a8a99');
    R(c, 9, 28, 2, 10, '#f2c14a'); R(c, 9, 38, 2, 2, '#3a3a44');
    R(c, 13, 38, 7, 8, '#e8e0d0'); R(c, 20, 40, 2, 4, '#e8e0d0'); R(c, 14, 39, 5, 2, '#5a3820'); R(c, 18, 39, 2, 7, '#c8c0b4');
  }, note: 'Long side along y.' });
def({ group: 'interior', kind: 'bookshelf', variant: 'sw', w: 1, h: 1, floor: 'planks',
  under(c) { R(c, 2, 28, 28, 2, 'rgba(0,0,0,.2)'); },
  draw(c) {
    R(c, 1, -34, 30, 3, P.wood); R(c, 1, -34, 30, 1, P.woodL);
    R(c, 2, -31, 28, 59, P.woodD); R(c, 4, -29, 23, 53, '#5a3820'); R(c, 27, -31, 3, 59, shade(P.woodD, -0.2));
    for (let r = 0; r < 3; r++) {
      const sy = -29 + r * 18; let bx = 5;
      for (let i = 0; bx < 25; i++) {
        const bw = Math.min(3 + (hash(i, r, 3) * 3 | 0), 26 - bx), bh = 10 + (hash(i, r * 3, 4) * 5 | 0);
        const col = ['#c9503a', '#3f6fb0', '#e8c65a', '#4fae78', '#8a62c8', '#e8e0d0'][(hash(i, r, 5) * 6) | 0];
        R(c, bx, sy + 15 - bh, bw, bh, col); R(c, bx, sy + 15 - bh, 1, bh, shade(col, 0.2)); R(c, bx, sy + 17 - bh, bw, 1, shade(col, -0.3));
        bx += bw + 1;
      }
      R(c, 3, sy + 15, 25, 3, P.wood); R(c, 3, sy + 15, 25, 1, P.woodL);
    }
    R(c, 2, 24, 28, 4, shade(P.woodD, -0.25));
  }, note: 'Back against the wall; shelves rise above the tile.' });
def({ group: 'interior', kind: 'tv_stand', variant: 'sw', w: 1, h: 1, floor: 'planks', lights: 'screen', proposed: true,
  under(c) { R(c, 2, 28, 28, 2, 'rgba(0,0,0,.2)'); },
  draw(c, o) {
    R(c, 2, 18, 28, 11, P.woodD); R(c, 2, 18, 28, 2, P.woodL); R(c, 4, 21, 11, 6, P.wood); R(c, 17, 21, 10, 6, P.wood); R(c, 13, 23, 1, 2, '#f2c14a'); R(c, 18, 23, 1, 2, '#f2c14a'); R(c, 27, 18, 3, 11, shade(P.woodD, -0.2));
    R(c, 4, 2, 24, 14, '#22222a'); R(c, 13, 16, 6, 2, P.metal);
    if (o.night) { R(c, 6, 4, 20, 10, EM.scr); R(c, 7, 5, 6, 2, EM.scrT); R(c, 15, 9, 8, 3, EM.scrT); o.light(16, 9, 24); }
    else { R(c, 6, 4, 20, 10, '#2a3a4a'); R(c, 7, 5, 3, 1, '#5a7a90'); R(c, 7, 6, 1, 2, '#5a7a90'); }
  }, note: 'Not in the current maps: footprint proposed. Screen inside the tile (h=0).' });
def({ group: 'interior', kind: 'plant_pot', variant: '—', w: 1, h: 1, floor: 'planks',
  under(c) { R(c, 8, 28, 16, 2, 'rgba(0,0,0,.2)'); },
  draw(c) {
    R(c, 9, 18, 14, 11, '#b4603a'); R(c, 8, 15, 16, 4, '#cf7a4e'); R(c, 8, 15, 16, 1, '#e8966a'); R(c, 20, 19, 3, 10, '#8e4a2c'); R(c, 10, 19, 2, 9, '#c87048');
    blob(c, 16, 5, 11, P.leafD, 10); blob(c, 15, 3, 9, P.leaf, 8); blob(c, 12, 0, 4, P.leafL, 3); R(c, 10, -2, 2, 2, P.leafLL); R(c, 18, 6, 2, 2, P.leafL); R(c, 21, 1, 2, 2, P.leafL);
  }, note: 'Leaves rise above the tile (canopy).' });
def({ group: 'interior', kind: 'floor_lamp', variant: '—', w: 1, h: 1, floor: 'planks', lights: 'lamp shade',
  under(c) { blob(c, 16, 28, 8, 'rgba(0,0,0,.2)', 2); },
  draw(c, o) {
    R(c, 11, 26, 10, 3, P.metal); R(c, 11, 26, 10, 1, P.metalL);
    R(c, 15, -12, 2, 38, '#4a4a56'); R(c, 15, -12, 1, 38, '#6a6a76');
    for (let r = 0; r < 18; r++) {
      const hw = 5 + Math.round(4 * r / 17), y = -30 + r;
      R(c, 16 - hw, y, 2 * hw, 1, o.night ? EM.shade : '#efe2c8');
      R(c, 16 + Math.round(hw / 3), y, hw - Math.round(hw / 3), 1, o.night ? EM.shadeD : '#d8c6a4');
    }
    R(c, 11, -30, 10, 1, o.night ? EM.shade : '#f8f0e0');
    if (o.night) o.light(16, -14, 44);
  }, note: 'Shade rises above the tile; lit at night.' });
def({ group: 'interior', kind: 'rug', variant: '—', w: 4, h: 4, floor: 'planks', walkType: 'walk',
  under(c) {
    const X = 0, Y = 4, W = 128, H = 120;
    R(c, X + 1, Y, W - 2, H, '#7a2e3a'); R(c, X + 5, Y + 4, W - 10, H - 8, '#a8434e'); R(c, X + 11, Y + 10, W - 22, H - 20, '#7a2e3a'); R(c, X + 13, Y + 12, W - 26, H - 24, '#c9a24a'); R(c, X + 15, Y + 14, W - 30, H - 28, '#a8434e');
    for (let k = 0; k < 4; k++) { const cx = 64, cy = 64; R(c, cx - 14 + k * 2, cy - 2 - k * 2, 28 - k * 4, 4 + k * 4, k % 2 ? '#a8434e' : '#c9a24a'); }
    for (let k = 2; k < W - 2; k += 4) { R(c, k, 1, 2, 3, '#e8d8b0'); R(c, k, 124, 2, 3, '#e8d8b0'); }
  }, draw() {}, note: 'Flat, walkable, drawn with the floor (h=0).' });
function wallBoard(c) {
  R(c, 1, -26, 62, 36, '#5a3a22'); R(c, 1, -26, 62, 1, '#7a5232'); R(c, 4, -23, 56, 30, '#2f5a44'); R(c, 57, -23, 3, 30, '#264a38');
  const lines = [[0, 12, 8], [3, 20, 6], [3, 8, 14], [0, 4, 0]];
  let ly = -19;
  for (const [ind, a, b] of lines) { R(c, 8 + ind * 2, ly, a, 2, '#e8efe8'); if (b) R(c, 11 + ind * 2 + a, ly, b, 2, '#f2c14a'); ly += 6; }
  lambda(c, 46, -18, 1, '#e8efe8');
  R(c, 2, 10, 60, 3, '#7a5232'); R(c, 2, 10, 60, 1, '#9a6c42'); R(c, 40, 8, 6, 2, '#f2f0ea'); R(c, 49, 8, 4, 2, '#f2c14a');
}
def({ group: 'interior', kind: 'blackboard', variant: 'top wall (map: wall=w)', w: 2, h: 1, mapW: 1, mapH: 2, floor: 'planks', wall: 'top', walkType: 'wall',
  draw(c) { wallBoard(c); }, note: 'Map: 1×2 with wall=w. Drawn here on a top wall face, 2 tiles wide; the wall rule is decided in Task 2.' });
def({ group: 'interior', kind: 'window', variant: 'top wall', w: 2, h: 1, floor: 'planks', wall: 'top', walkType: 'wall', lights: 'night sky (moon, stars)',
  draw(c, o) {
    R(c, 4, -26, 56, 38, '#5a3a22'); R(c, 4, -26, 56, 1, '#7a5232');
    if (o.night) {
      R(c, 7, -23, 50, 32, '#1d2a4a'); R(c, 7, 1, 50, 8, '#24384a');
      for (const [sx, sy] of [[10, -20], [18, -14], [26, -21], [37, -17], [52, -12], [14, -6], [47, -21], [33, -8]]) R(c, sx, sy, 1, 1, EM.star);
      R(c, 42, -20, 6, 6, EM.moon); R(c, 41, -19, 1, 4, EM.moon); R(c, 46, -21, 2, 1, '#1d2a4a');
      o.light(32, -6, 22);
    } else {
      R(c, 7, -23, 50, 32, '#9fd0ec'); R(c, 7, -1, 50, 10, P.leafL); R(c, 7, 4, 50, 5, P.leaf);
      R(c, 12, -18, 10, 3, '#f2fbff'); R(c, 15, -20, 5, 2, '#f2fbff'); R(c, 40, -12, 8, 2, '#f2fbff');
    }
    R(c, 31, -23, 2, 32, '#5a3a22'); R(c, 7, -9, 50, 2, '#5a3a22');
    R(c, 7, -23, 6, 32, '#a8434e'); R(c, 8, -23, 1, 32, '#c8606a'); R(c, 51, -23, 6, 32, '#7a2e3a');
    R(c, 2, 12, 60, 3, P.woodL); R(c, 2, 14, 60, 1, P.woodD);
  }, note: 'Day: sky and hill. Night: dark sky with lit moon and stars.' });
def({ group: 'interior', kind: 'poster', variant: 'top wall', w: 1, h: 1, floor: 'planks', wall: 'top', walkType: 'wall',
  draw(c) {
    R(c, 6, -24, 20, 28, '#f2e2b0'); R(c, 6, -24, 20, 1, '#fff4d0'); R(c, 24, -24, 2, 28, '#d8c690');
    R(c, 8, -22, 16, 4, '#c94a3c'); lambda(c, 11, -15, 2, '#7a2e1e'); R(c, 9, 1, 14, 1, '#c94a3c');
    R(c, 15, -24, 2, 2, '#e0505a');
  }, note: 'Lambdaria\'s own λ on a poster.' });

/* ---------- rendering an object (three layers) ---------- */
const MX = 40, HR = 224, MB = 40;
const RC = new Map();
function outlineLayer(cv, x0, x1, y1) {
  const w = cv.width, h = cv.height, c = cv.getContext('2d'), id = c.getImageData(0, 0, w, h), d = id.data, o = new Uint8ClampedArray(d), [r, g, b] = hx(INK);
  const on = (x, y) => x >= 0 && y >= 0 && x < w && y < h && d[(y * w + x) * 4 + 3] > 0;
  for (let y = 0; y < Math.min(h, y1); y++) for (let x = x0; x < x1; x++) {
    const i = (y * w + x) * 4;
    if (d[i + 3]) continue;
    if (on(x - 1, y) || on(x + 1, y) || on(x, y - 1) || on(x, y + 1)) { o[i] = r; o[i + 1] = g; o[i + 2] = b; o[i + 3] = 255; }
  }
  id.data.set(o); c.putImageData(id, 0, 0);
}
function renderObj(d, night) {
  const key = DEFS.indexOf(d) + '|' + night;
  if (RC.has(key)) return RC.get(key);
  const W = d.w * T, H = d.h * T, cw = W + 2 * MX, ch = HR + H + MB;
  const mk = () => { const k = document.createElement('canvas'); k.width = cw; k.height = ch; const c = k.getContext('2d'); c.translate(MX, HR); return [k, c]; };
  const lights = [];
  const o = { night, light: (x, y, r) => lights.push([x, y, r]) };
  const [ku, cu] = mk(), [ko, co] = mk(), [kf, cf] = mk();
  if (d.under) d.under(cu, o);
  d.draw(co, o);
  outlineLayer(ko, MX, MX + W, HR + H);
  if (d.fx) d.fx(cf, o);
  const [k, c] = mk(); c.setTransform(1, 0, 0, 1, 0, 0);
  c.drawImage(ku, 0, 0); c.drawImage(ko, 0, 0); c.drawImage(kf, 0, 0);
  const res = { canvas: k, lights };
  RC.set(key, res);
  return res;
}
// rise = topmost drawn pixel above the footprint's top edge; inside = nothing below or beside the footprint
function measure(d) {
  const W = d.w * T, H = d.h * T;
  let top = Infinity, bad = 0;
  for (const night of [false, true]) {
    const cv = renderObj(d, night).canvas, w = cv.width, h = cv.height, px = cv.getContext('2d').getImageData(0, 0, w, h).data;
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      if (!px[(y * w + x) * 4 + 3]) continue;
      if (y < top) top = y;
      if (x < MX || x >= MX + W || y >= HR + H) bad++;
    }
  }
  d.rise = top === Infinity ? 0 : Math.max(0, HR - top);
  d.inside = bad === 0; d.badPx = bad;
}
function nightPass(c, w, h, lights, tint) {
  const pre = c.getImageData(0, 0, w, h);
  const dk = document.createElement('canvas'); dk.width = w; dk.height = h;
  const l = dk.getContext('2d');
  l.fillStyle = tint; l.fillRect(0, 0, w, h);
  l.globalCompositeOperation = 'destination-out';
  for (const [lx, ly, r] of lights) for (const [m, a] of [[1, 0.35], [0.72, 0.5], [0.45, 0.8]]) { l.globalAlpha = a; blob(l, Math.round(lx), Math.round(ly), Math.round(r * m), '#000', Math.round(r * m * 0.8)); }
  c.globalCompositeOperation = 'multiply'; c.drawImage(dk, 0, 0); c.globalCompositeOperation = 'source-over';
  // lit pixels keep their colour
  const post = c.getImageData(0, 0, w, h), a = pre.data, b = post.data;
  for (let i = 0; i < a.length; i += 4) if (EMSET.has((a[i] << 16) | (a[i + 1] << 8) | a[i + 2])) { b[i] = a[i]; b[i + 1] = a[i + 1]; b[i + 2] = a[i + 2]; }
  c.putImageData(post, 0, 0);
  c.globalCompositeOperation = 'lighter';
  for (const [lx, ly, r] of lights) { c.globalAlpha = 0.07; blob(c, Math.round(lx), Math.round(ly), Math.round(r * 0.6), '#ffb050', Math.round(r * 0.48)); }
  c.globalAlpha = 1; c.globalCompositeOperation = 'source-over';
}

/* Characters: copied from docs/superpowers/specs/assets/top-down-village.html (origin/main); only addition is the dance pose. */
/* ================= personagens ================= */
const SC = new Map();
const HY = 10, TY = 25, LY = 35, SW = 30, SH = 46;
function outline(c, w, h) {
  const id = c.getImageData(0, 0, w, h), d = id.data, o = new Uint8ClampedArray(d), [r, g, b] = hx(INK);
  const on = (x, y) => x >= 0 && y >= 0 && x < w && y < h && d[(y * w + x) * 4 + 3] > 0;
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const i = (y * w + x) * 4;
    if (d[i + 3]) continue;
    if (on(x - 1, y) || on(x + 1, y) || on(x, y - 1) || on(x, y + 1)) { o[i] = r; o[i + 1] = g; o[i + 2] = b; o[i + 3] = 255; }
  }
  id.data.set(o); c.putImageData(id, 0, 0);
}
// dir: down | up | left | right; frame: 'i' parado ou 0..3; pose: stand | sit | wave
function spr(L, dir, frame, pose, blink) {
  const key = L.id + '|' + dir + '|' + frame + '|' + pose + '|' + (blink ? 1 : 0);
  if (SC.has(key)) return SC.get(key);
  // desenhadas: down, up, left, dr (frente-direita), ur (costas-direita); as outras são espelhos
  const FL = { right: 'left', dl: 'dr', ul: 'ur' };
  const flip = !!FL[dir], d = FL[dir] || dir;
  const q = d === 'dr' || d === 'ur';
  const cv = document.createElement('canvas'); cv.width = SW; cv.height = SH;
  const c = cv.getContext('2d');
  const p = (x, y, w, h, col) => R(c, x + 1, y + 1, w, h, col);
  const skin = L.skin, hair = L.hair, shirt = L.shirt, pants = L.pants, shoe = L.shoe || '#3b2b22';
  const skinD = shade(skin, -0.15), hairL = shade(hair, 0.25), hairD = shade(hair, -0.22);
  const shirtL = shade(shirt, 0.2), shirtD = shade(shirt, -0.2), pantsD = shade(pants, -0.28), pantsL = shade(pants, 0.15);
  const blush = mix(skin, '#ff6b6b', 0.35), mouth = shade(skin, -0.38), belt = L.belt || '#4a3324';
  const walk = frame !== 'i' && pose !== 'sit' && pose !== 'dance';
  const f = walk ? frame : -1;
  let u = (f === 1 || f === 3) ? -1 : 0;
  if (pose === 'sit') u = 3;
  if (pose === 'dance' && (frame === 1 || frame === 3)) u = 1; // 1 px dip (knees bend, feet stay)
  const ty = TY + u, hy = HY + u;
  const cut = L.cabelo || 'curto';

  // ---- pernas ----
  if (pose === 'sit') {
    // pernas desenhadas depois do tronco (colo)
  } else if (d === 'left') {
    p(10, LY, 8, 2, pants);
    if (f === 0 || f === 2) {
      p(15, LY + 1, 5, 6, pantsD); p(15, LY + 7, 6, 2, shade(shoe, -0.25));
      p(7, LY + 1, 5, 6, pants); p(7, LY + 1, 1, 6, pantsL); p(6, LY + 7, 6, 2, shoe);
    } else {
      p(11, LY, 6, 7, pants); p(11, LY, 1, 7, pantsL); p(16, LY, 1, 7, pantsD); p(10, LY + 7, 7, 2, shoe);
    }
  } else {
    let la = 0, ra = 0;
    if (f === 0) { la = 1; ra = -1; } else if (f === 2) { la = -1; ra = 1; }
    if (d === 'ur') { const t = la; la = ra; ra = t; }
    const so = d === 'dr' ? 1 : d === 'ur' ? 0 : 0, farC = q ? shade(pants, -0.12) : pants;
    p(8, LY, 5, 7 + la, pants); p(8, LY, 1, 7 + la, pantsL); p(12, LY, 1, 7 + la, pantsD); p(7 + so, LY + 7 + la, 6, 2, shoe);
    p(q ? 14 : 15, LY, 5, 7 + ra, farC); p(q ? 14 : 15, LY, 1, 7 + ra, q ? farC : pantsL); p(q ? 18 : 19, LY, 1, 7 + ra, pantsD); p((q ? 14 : 15) + so, LY + 7 + ra, 6, 2, shoe);
  }

  // ---- tronco ----
  const side = d === 'left';
  const tx0 = side ? 9 : 7, tw = side ? 11 : 14;
  p(tx0, ty, tw, 10, shirt); p(tx0, ty, tw, 1, shirtL); p(tx0 + tw - 1, ty, 1, 10, shirtD);
  if (d === 'down') { p(12, ty, 4, 1, skin); p(13, ty + 1, 2, 1, skin); p(14, ty + 3, 1, 1, shirtD); p(14, ty + 6, 1, 1, shirtD); }
  if (q) p(18, ty + 1, 3, 9, shirtD);
  if (d === 'dr') { p(14, ty, 4, 1, skin); p(15, ty + 1, 2, 1, skin); p(16, ty + 3, 1, 1, shade(shirt, -0.3)); p(16, ty + 6, 1, 1, shade(shirt, -0.3)); }
  if (d === 'ur') { p(10, ty + 2, 1, 6, shirtD); }
  if (d === 'up') { p(9, ty + 2, 1, 6, shirtD); p(18, ty + 2, 1, 6, shirtD); }
  p(tx0, ty + 9, tw, 1, belt);
  if (d === 'down' || d === 'dr') p(d === 'dr' ? 15 : 13, ty + 9, 2, 1, '#e8c65a');
  if (L.dress && pose !== 'sit') { p(tx0 - 1, ty + 9, tw + 2, 4, shirt); p(tx0 - 1, ty + 12, tw + 2, 1, shirtD); }

  // ---- braços (sempre 7 de manga + 2 de mão) ----
  const arm = (x, dy, len) => {
    len = len || 7;
    p(x, ty + dy, 3, len, shirt); p(x, ty + dy, 3, 1, shirtL); p(x + 2, ty + dy, 1, len, shirtD);
    p(x, ty + dy + len, 3, 2, skin); p(x + 2, ty + dy + len, 1, 2, skinD);
  };
  if (side) {
    // o braço de perto é desenhado depois da cabeça? não: fica sobre o tronco
  } else if (pose === 'dance') {
    // dance arms are drawn after the head (below)
  } else if (pose === 'sit' && d === 'up') {
    arm(4, 0, 5); arm(21, 0, 5);
  } else {
    let al = 0, ar = 0;
    if (f === 0) { al = -1; ar = 1; } else if (f === 2) { al = 1; ar = -1; }
    if (d === 'up' || d === 'ur') { const t = al; al = ar; ar = t; }
    arm(4, al);
    if (q) {
      p(21, ty + ar, 2, 7, shirtD); p(21, ty + ar, 2, 1, shirt); p(21, ty + ar + 7, 2, 2, skinD);
    } else if (pose !== 'wave') arm(21, ar);
  }

  // ---- colo (sentado de frente) ----
  if (pose === 'sit' && d === 'down') {
    p(8, ty + 8, 12, 3, pants); p(8, ty + 8, 12, 1, pantsL); p(13, ty + 9, 2, 2, pantsD);
    p(8, ty + 11, 5, 3, pants); p(15, ty + 11, 5, 3, pants); p(12, ty + 11, 1, 3, pantsD); p(19, ty + 11, 1, 3, pantsD);
    p(7, ty + 14, 6, 2, shoe); p(15, ty + 14, 6, 2, shoe);
  }

  // ---- cabeça ----
  if (d === 'dr') {
    // três-quartos de frente, virando para a direita: rosto deslocado, lado esquerdo vira cabelo e orelha
    p(5, hy, 18, 15, skin); p(21, hy, 2, 15, skinD); p(6, hy + 14, 16, 1, skinD);
    if (cut === 'careca') { p(7, hy, 14, 1, shade(skin, 0.12)); p(4, hy + 5, 4, 4, hair); }
    else if (!L.cap) {
      p(4, hy - 3, 20, 6, hair); p(6, hy - 4, 16, 1, hair); p(7, hy - 3, 5, 1, hairL); p(6, hy - 2, 2, 1, hairL);
      const fr = [3, 2, 2, 1, 2, 3, 2, 1, 1, 2, 3, 3];
      for (let i = 0; i < 12; i++) p(12 + i, hy + 3, 1, fr[i], hair);
      const sl = cut === 'longo' ? 17 : 7;
      p(cut === 'longo' ? 3 : 4, hy + 3, cut === 'longo' ? 7 : 6, sl, hair); p(cut === 'longo' ? 3 : 4, hy + 3, 1, sl, hairD);
      p(22, hy + 3, 2, cut === 'longo' ? 17 : 3, hair);
      if (cut === 'coque') { p(6, hy - 7, 8, 5, hair); p(7, hy - 7, 3, 1, hairL); }
    }
    if (L.cap) { p(4, hy - 4, 20, 6, L.cap); p(7, hy - 3, 6, 1, shade(L.cap, 0.25)); p(8, hy + 2, 18, 2, shade(L.cap, -0.28)); p(4, hy + 2, 5, 6, hair); }
    p(9, hy + 6, 2, 3, skinD); p(9, hy + 7, 1, 1, shade(skin, -0.3));
    p(12, hy + 9, 2, 1, blush); p(21, hy + 9, 1, 1, blush);
    if (blink) { p(13, hy + 7, 2, 1, INK); p(19, hy + 7, 2, 1, INK); }
    else { p(13, hy + 6, 2, 2, INK); p(19, hy + 6, 2, 2, INK); p(13, hy + 6, 1, 1, '#ffffff'); p(19, hy + 6, 1, 1, '#ffffff'); }
    p(18, hy + 8, 1, 1, shade(skin, -0.22));
    if (L.beard) { p(10, hy + 9, 13, 6, L.beard); p(16, hy + 11, 4, 1, mouth); }
    else p(17, hy + 10, 2, 1, mouth);
    if (L.glasses) {
      const g = L.glasses;
      for (const gx of [12, 18]) { p(gx, hy + 5, 4, 1, g); p(gx, hy + 8, 4, 1, g); p(gx, hy + 5, 1, 4, g); p(gx + 3, hy + 5, 1, 4, g); }
      p(16, hy + 6, 2, 1, g); p(9, hy + 6, 3, 1, g);
    }
  } else if (d === 'ur') {
    // três-quartos de costas, virando para a direita: só a orelha e a bochecha aparecem à direita
    p(5, hy, 18, 15, skin); p(22, hy, 1, 15, skinD);
    if (cut === 'careca') { p(7, hy, 14, 2, shade(skin, 0.12)); p(4, hy + 5, 15, 4, hair); }
    else if (!L.cap) {
      const hl = cut === 'longo' ? 23 : 15;
      p(cut === 'longo' ? 3 : 4, hy - 3, cut === 'longo' ? 19 : 17, hl, hair); p(4, hy - 3, 20, 6, hair); p(6, hy - 4, 16, 1, hair);
      p(21, hy + 3, 3, 3, hair); p(21, hy + 12, 1, 2, shade(skin, -0.08));
      p(8, hy - 3, 6, 1, hairL); p(7, hy - 2, 2, 1, hairL);
      p(9, hy + 1, 1, hl - 6, hairD); p(14, hy, 1, hl - 5, hairD);
      if (cut === 'coque') { p(8, hy - 8, 8, 5, hair); p(9, hy - 8, 3, 1, hairL); }
    }
    if (L.cap) { p(4, hy - 4, 20, 7, L.cap); p(7, hy - 3, 6, 1, shade(L.cap, 0.25)); p(18, hy + 1, 8, 2, shade(L.cap, -0.28)); p(4, hy + 3, 15, 7, hair); }
    p(21, hy + 6, 1, 3, skinD); p(22, hy + 9, 1, 1, blush);
  } else if (d === 'down') {
    p(5, hy, 18, 15, skin); p(22, hy, 1, 15, skinD); p(6, hy + 14, 16, 1, skinD);
    if (cut === 'careca') { p(7, hy, 14, 1, shade(skin, 0.12)); p(4, hy + 5, 2, 4, hair); p(22, hy + 5, 2, 4, hair); }
    else if (!L.cap) {
      p(4, hy - 3, 20, 6, hair); p(6, hy - 4, 16, 1, hair);
      p(8, hy - 3, 5, 1, hairL); p(7, hy - 2, 2, 1, hairL);
      const fr = [3, 3, 2, 2, 3, 2, 1, 2, 2, 1, 1, 2, 2, 1, 2, 3, 2, 2, 3, 3];
      for (let i = 0; i < 20; i++) p(4 + i, hy + 3, 1, fr[i], hair);
      const sl = cut === 'longo' ? 17 : 6;
      p(cut === 'longo' ? 3 : 4, hy + 3, cut === 'longo' ? 3 : 2, sl, hair);
      p(22, hy + 3, cut === 'longo' ? 3 : 2, sl, hair); p(cut === 'longo' ? 24 : 23, hy + 3, 1, sl, hairD);
      if (cut === 'coque') { p(10, hy - 8, 8, 5, hair); p(11, hy - 8, 3, 1, hairL); p(10, hy - 4, 8, 1, hairD); }
    }
    if (L.cap) { p(4, hy - 4, 20, 6, L.cap); p(7, hy - 3, 6, 1, shade(L.cap, 0.25)); p(3, hy + 2, 22, 2, shade(L.cap, -0.28)); p(4, hy + 4, 2, 4, hair); p(22, hy + 4, 2, 4, hair); }
    p(7, hy + 9, 2, 1, blush); p(19, hy + 9, 2, 1, blush);
    if (blink) { p(9, hy + 7, 2, 1, INK); p(17, hy + 7, 2, 1, INK); }
    else { p(9, hy + 6, 2, 2, INK); p(17, hy + 6, 2, 2, INK); p(9, hy + 6, 1, 1, '#ffffff'); p(17, hy + 6, 1, 1, '#ffffff'); }
    if (L.beard) { p(6, hy + 9, 16, 6, L.beard); p(5, hy + 7, 1, 5, L.beard); p(22, hy + 7, 1, 5, L.beard); p(12, hy + 11, 4, 1, mouth); }
    else p(13, hy + 10, 2, 1, mouth);
    if (L.glasses) {
      const g = L.glasses;
      for (const gx of [8, 16]) { p(gx, hy + 5, 4, 1, g); p(gx, hy + 8, 4, 1, g); p(gx, hy + 5, 1, 4, g); p(gx + 3, hy + 5, 1, 4, g); }
      p(12, hy + 6, 4, 1, g);
    }
  } else if (d === 'up') {
    p(5, hy, 18, 15, skin); p(22, hy, 1, 15, skinD);
    if (cut === 'careca') { p(7, hy, 14, 2, shade(skin, 0.12)); p(4, hy + 5, 20, 4, hair); }
    else if (!L.cap) {
      const hl = cut === 'longo' ? 23 : 15;
      p(cut === 'longo' ? 3 : 4, hy - 3, cut === 'longo' ? 22 : 20, hl, hair); p(6, hy - 4, 16, 1, hair);
      p(8, hy - 3, 6, 1, hairL); p(7, hy - 2, 2, 1, hairL);
      p(10, hy + 1, 1, hl - 6, hairD); p(15, hy, 1, hl - 5, hairD); p(19, hy + 2, 1, hl - 7, hairD);
      if (cut === 'coque') { p(10, hy - 8, 8, 5, hair); p(11, hy - 8, 3, 1, hairL); }
    }
    if (L.cap) { p(4, hy - 4, 20, 8, L.cap); p(7, hy - 3, 6, 1, shade(L.cap, 0.25)); p(4, hy + 3, 20, 1, shade(L.cap, -0.28)); p(4, hy + 4, 20, 6, hair); }
  } else {
    // perfil, virado para a esquerda
    p(6, hy, 16, 15, skin); p(5, hy + 7, 1, 2, skin); p(21, hy, 1, 15, skinD); p(7, hy + 14, 14, 1, skinD);
    if (cut === 'careca') { p(8, hy, 12, 1, shade(skin, 0.12)); p(15, hy + 5, 6, 4, hair); }
    else if (!L.cap) {
      p(5, hy - 3, 18, 6, hair); p(7, hy - 4, 14, 1, hair); p(8, hy - 3, 5, 1, hairL);
      p(5, hy + 3, 4, 2, hair); p(5, hy + 5, 2, 1, hair);
      const bl = cut === 'longo' ? 18 : 8;
      p(14, hy + 3, 9, bl, hair); p(22, hy + 3, 1, bl, hairD); p(18, hy + 4, 1, bl - 2, hairD);
      if (cut === 'coque') { p(16, hy - 6, 6, 5, hair); p(17, hy - 6, 2, 1, hairL); }
    }
    if (L.cap) { p(5, hy - 4, 18, 7, L.cap); p(8, hy - 3, 5, 1, shade(L.cap, 0.25)); p(1, hy + 2, 9, 2, shade(L.cap, -0.28)); p(14, hy + 3, 8, 5, hair); }
    p(13, hy + 6, 2, 3, skinD);
    if (blink) p(8, hy + 7, 2, 1, INK); else { p(8, hy + 6, 2, 2, INK); p(8, hy + 6, 1, 1, '#ffffff'); }
    p(10, hy + 9, 2, 1, blush);
    if (L.beard) { p(5, hy + 9, 10, 6, L.beard); p(6, hy + 11, 2, 1, mouth); } else p(6, hy + 10, 2, 1, mouth);
    if (L.glasses) { const g = L.glasses; p(7, hy + 5, 4, 1, g); p(7, hy + 8, 4, 1, g); p(7, hy + 5, 1, 4, g); p(10, hy + 5, 1, 4, g); p(11, hy + 6, 3, 1, g); }
    // braço de perto, rígido, balança para frente e para trás
    if (!(pose === 'sit')) {
      const s = f === 0 ? -2 : f === 2 ? 2 : 0;
      p(12 + s, ty + 1, 4, 7, shirt); p(12 + s, ty + 1, 4, 1, shirtL); p(15 + s, ty + 1, 1, 7, shirtD);
      p(12 + s, ty + 8, 4, 2, skin); p(15 + s, ty + 8, 1, 2, skinD);
    }
  }
  // ---- aceno: braço direito levantado, o ombro fica no lugar ----
  if (pose === 'wave' && d === 'down') {
    const w = frame === 1 || frame === 3 ? 1 : 0;
    p(21, ty - 3, 3, 5, shirt); p(23, ty - 3, 1, 5, shirtD);
    p(21 + w, ty - 6, 3, 3, shirt); p(21 + w, ty - 6, 3, 1, shirtL);
    p(21 + w, ty - 8, 3, 2, skin);
  }
  // ---- dance (new): rigid arm pieces, same on both sides: 4 px upper sleeve + 3 px forearm + 2 px hand, 3 px wide ----
  // raised arms always lean outward (1 or 2 px) so they stay outside the head; the shoulder pixel follows the arm.
  if (pose === 'dance') {
    const wideL = frame !== 2, wideR = frame !== 0;
    const upL = o => {
      p(6, ty, 1, 2, shirt);
      p(3, ty - 3, 3, 4, shirt); p(3, ty - 3, 1, 4, shirtL);
      p(3 + o, ty - 6, 3, 3, shirt); p(3 + o, ty - 6, 3, 1, shirtL); p(5 + o, ty - 6, 1, 3, shirtD);
      p(3 + o, ty - 8, 3, 2, skin); p(5 + o, ty - 8, 1, 2, skinD);
    };
    const upR = o => {
      p(21, ty, 1, 2, shirt);
      p(22, ty - 3, 3, 4, shirt); p(24, ty - 3, 1, 4, shirtD);
      p(22 + o, ty - 6, 3, 3, shirt); p(22 + o, ty - 6, 3, 1, shirtL); p(24 + o, ty - 6, 1, 3, shirtD);
      p(22 + o, ty - 8, 3, 2, skin); p(24 + o, ty - 8, 1, 2, skinD);
    };
    upL(wideL ? -2 : 0); upR(wideR ? 2 : 0);
  }
  outline(c, SW, SH);
  let out = cv;
  if (flip) {
    out = document.createElement('canvas'); out.width = SW; out.height = SH;
    const o = out.getContext('2d'); o.scale(-1, 1); o.drawImage(cv, -SW, 0);
  }
  SC.set(key, out);
  return out;
}

const LOOKS = {
  voce: { id: 'voce', skin: '#f0c49a', hair: '#5a3420', shirt: '#d9503f', pants: '#2c3552' },
  ana: { id: 'ana', skin: '#c98d62', hair: '#1f1a1c', shirt: '#4a86d0', pants: '#33333d', cabelo: 'longo' },
  caio: { id: 'caio', skin: '#f2d0ae', hair: '#e2b44a', shirt: '#4fae78', pants: '#2c3552', glasses: '#2a2a35' },
  rafa: { id: 'rafa', skin: '#7a4a2e', hair: '#1f1a1c', shirt: '#8a62c8', pants: '#2a2a35', beard: '#241a16', cap: '#3f6fb0' },
  bia: { id: 'bia', skin: '#e8b48a', hair: '#b4522e', shirt: '#e8a23a', pants: '#3f5a3a', cabelo: 'coque' },
  lu: { id: 'lu', skin: '#5a3624', hair: '#141014', shirt: '#f2f0ea', pants: '#3a3046', cabelo: 'longo', dress: true },
  arabica: { id: 'arabica', skin: '#d9a07a', hair: '#cfcac4', shirt: '#7a4a2e', pants: '#4a3a30', cabelo: 'coque', glasses: '#7a5a20', dress: true },
  torq: { id: 'torq', skin: '#c4875c', hair: '#3a3a3a', shirt: '#3f6a8a', pants: '#2c2c34', cabelo: 'careca', beard: '#4a4a4a' },
};

/* Maps: verbatim from origin/main crates/shared/maps/. */
const PLAZA_SRC = "# The lobby plaza (spec 6.2): the open map where players spawn, 40 x 40 tiles.\n# Layout approved in M1.5 Task 2 (docs/superpowers/specs/assets/map-layout.html).\n#\n# Format: docs/adr/009-text-map-format.md (legend and map) and\n# docs/adr/019-map-object-layer.md (objects).\n# legend: one symbol per floor type; `spawn` marks the tile where new players appear.\n# map: one character per tile; the character under an object is the floor beneath it.\n# objects: one line per object:\n#   <kind> <x>,<y> <w>x<h> h=<px> <solid|walk|seat> [variant=<v>] [facing=<se|sw|ne|nw>]\n#     [porch=<y>] [wall=<w|n>] [door=<x>,<y> front=<x>,<y> [to=<map>:<x>,<y>]]\n#     [seats=<x>,<y>:<facing>;...]\nlegend\n. grass\n, path\n: cobble\ns sand\n~ water\n= planks\n@ cobble spawn\nmap\n........................................\n........................................\n........................................\n........................................\n........................................\n........................................\n........................................\n........................................\n........................................\n........................................\n................::::::::................\n...................,,...................\n........:::::......,,...................\n..........,........,,......::::.........\n..........,...::::::::::::...,..........\n..........,...::::::::::::...,..........\n..........,...::::::::::::...,..........\n..........,...::::::::::::...,..........\n..........,...::::::::::::...,..........\n..,,,,,,,,,,,,::::::::::::,,,,,,,,,,,,..\n..,,,,,,,,,,,,::::::::::::,,,,,,,,,,,,..\n..............::::::::::::..............\n..............:::::::@::::..............\n..............::::::::::::..............\n..............::::::::::::..............\n..............::::::::::::..............\n.....:::::.:::.....,,........:::.:::....\n.......,....,......,,.........,...,.....\n......,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,....\n...................,,...................\n...................,,...................\n..sssssssssssssssss,,sssssssssssssssss..\n..sssssssssssssssss,,sssssssssssssssss..\n~~~~~~~~~~~~~~~~~~~==~~~~~~~~~~~~~~~~~~~\n~~~~~~~~~~~~~~~~~~~==~~~~~~~~~~~~~~~~~~~\n~~~~~~~~~~~~~~~~~~~==~~~~~~~~~~~~~~~~~~~\n~~~~~~~~~~~~~~~~~~~==~~~~~~~~~~~~~~~~~~~\n~~~~~~~~~~~~~~~~~~~==~~~~~~~~~~~~~~~~~~~\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nobjects\n# buildings (walls + porch row; door tile on the porch)\nbuilding_study_room 8,8 5x5 h=168 solid porch=12 door=10,12 front=10,13 to=study_room:1,6\nbuilding_cafe 27,9 4x5 h=140 solid porch=13 door=29,13 front=29,14\nbuilding_arena 16,5 8x6 h=184 solid porch=10 door=19,10 front=19,11\nbuilding_library 5,22 5x5 h=156 solid porch=26 door=7,26 front=7,27\nhouse_small 11,23 3x4 h=114 solid variant=rose porch=26 door=12,26 front=12,27\nhouse_small 29,23 3x4 h=132 solid variant=orange porch=26 door=30,26 front=30,27\nhouse_small 33,23 3x4 h=132 solid variant=green porch=26 door=34,26 front=34,27\n# plaza furniture\nfountain 19,19 2x2 h=54 solid\nbench 17,16 1x1 h=32 seat facing=sw seats=17,16:sw\nbench 22,16 1x1 h=32 seat facing=sw seats=22,16:sw\nbench 17,23 1x1 h=32 seat facing=ne seats=17,23:ne\nbench 22,23 1x1 h=32 seat facing=ne seats=22,23:ne\nbench 16,17 1x1 h=32 seat facing=se seats=16,17:se\nbench 16,22 1x1 h=32 seat facing=se seats=16,22:se\nbench 23,17 1x1 h=32 seat facing=nw seats=23,17:nw\nbench 23,22 1x1 h=32 seat facing=nw seats=23,22:nw\nlamp_post 14,14 1x1 h=86 solid\nlamp_post 25,14 1x1 h=86 solid\nlamp_post 14,25 1x1 h=86 solid\nlamp_post 25,25 1x1 h=86 solid\nlamp_post 9,18 1x1 h=86 solid\nlamp_post 30,18 1x1 h=86 solid\nlamp_post 5,21 1x1 h=86 solid\nlamp_post 34,21 1x1 h=86 solid\nlamp_post 18,29 1x1 h=86 solid\nlamp_post 21,29 1x1 h=86 solid\nnotice_board 17,14 1x1 h=54 solid facing=sw\nsignpost 21,27 1x1 h=54 solid\nflower_bed 15,14 1x1 h=18 solid\nflower_bed 24,14 1x1 h=18 solid\nflower_bed 12,13 1x1 h=18 solid\nflower_bed 31,14 1x1 h=18 solid\n# fences (rails join neighbour fences)\nfence 3,30 1x1 h=26 solid\nfence 4,30 1x1 h=26 solid\nfence 5,30 1x1 h=26 solid\nfence 6,30 1x1 h=26 solid\nfence 7,30 1x1 h=26 solid\nfence 8,30 1x1 h=26 solid\nfence 9,30 1x1 h=26 solid\nfence 10,30 1x1 h=26 solid\nfence 11,30 1x1 h=26 solid\nfence 12,30 1x1 h=26 solid\nfence 13,30 1x1 h=26 solid\nfence 14,30 1x1 h=26 solid\nfence 15,30 1x1 h=26 solid\nfence 16,30 1x1 h=26 solid\nfence 17,30 1x1 h=26 solid\nfence 22,30 1x1 h=26 solid\nfence 23,30 1x1 h=26 solid\nfence 24,30 1x1 h=26 solid\nfence 25,30 1x1 h=26 solid\nfence 26,30 1x1 h=26 solid\nfence 27,30 1x1 h=26 solid\nfence 28,30 1x1 h=26 solid\nfence 29,30 1x1 h=26 solid\nfence 30,30 1x1 h=26 solid\nfence 31,30 1x1 h=26 solid\nfence 32,30 1x1 h=26 solid\nfence 33,30 1x1 h=26 solid\nfence 34,30 1x1 h=26 solid\nfence 35,30 1x1 h=26 solid\nfence 36,30 1x1 h=26 solid\n# trees\ntree 4,0 1x1 h=78 solid variant=pine\ntree 5,0 1x1 h=84 solid variant=round\ntree 6,0 1x1 h=84 solid variant=round\ntree 8,0 1x1 h=78 solid variant=pine\ntree 9,0 1x1 h=84 solid variant=round\ntree 15,0 1x1 h=84 solid variant=round\ntree 18,0 1x1 h=78 solid variant=pine\ntree 19,0 1x1 h=84 solid variant=round\ntree 20,0 1x1 h=78 solid variant=pine\ntree 23,0 1x1 h=84 solid variant=round\ntree 25,0 1x1 h=84 solid variant=round\ntree 26,0 1x1 h=78 solid variant=pine\ntree 28,0 1x1 h=84 solid variant=round\ntree 29,0 1x1 h=84 solid variant=round\ntree 30,0 1x1 h=78 solid variant=pine\ntree 32,0 1x1 h=78 solid variant=pine\ntree 34,0 1x1 h=84 solid variant=round\ntree 35,0 1x1 h=84 solid variant=round\ntree 36,0 1x1 h=78 solid variant=pine\ntree 37,0 1x1 h=78 solid variant=pine\ntree 39,0 1x1 h=84 solid variant=round\ntree 1,1 1x1 h=78 solid variant=pine\ntree 2,1 1x1 h=78 solid variant=pine\ntree 3,1 1x1 h=84 solid variant=round\ntree 4,1 1x1 h=78 solid variant=pine\ntree 7,1 1x1 h=78 solid variant=pine\ntree 10,1 1x1 h=84 solid variant=round\ntree 11,1 1x1 h=78 solid variant=pine\ntree 12,1 1x1 h=84 solid variant=round\ntree 16,1 1x1 h=84 solid variant=round\ntree 17,1 1x1 h=84 solid variant=round\ntree 20,1 1x1 h=78 solid variant=pine\ntree 21,1 1x1 h=78 solid variant=pine\ntree 23,1 1x1 h=78 solid variant=pine\ntree 25,1 1x1 h=78 solid variant=pine\ntree 26,1 1x1 h=84 solid variant=round\ntree 27,1 1x1 h=78 solid variant=pine\ntree 28,1 1x1 h=84 solid variant=round\ntree 29,1 1x1 h=78 solid variant=pine\ntree 32,1 1x1 h=78 solid variant=pine\ntree 33,1 1x1 h=78 solid variant=pine\ntree 34,1 1x1 h=78 solid variant=pine\ntree 35,1 1x1 h=78 solid variant=pine\ntree 36,1 1x1 h=84 solid variant=round\ntree 38,2 1x1 h=78 solid variant=pine\ntree 39,2 1x1 h=78 solid variant=pine\ntree 0,3 1x1 h=78 solid variant=pine\ntree 38,3 1x1 h=84 solid variant=round\ntree 0,4 1x1 h=78 solid variant=pine\ntree 1,4 1x1 h=84 solid variant=round\ntree 38,4 1x1 h=84 solid variant=round\ntree 1,6 1x1 h=78 solid variant=pine\ntree 38,6 1x1 h=78 solid variant=pine\ntree 38,7 1x1 h=78 solid variant=pine\ntree 39,7 1x1 h=78 solid variant=pine\ntree 0,8 1x1 h=78 solid variant=pine\ntree 38,8 1x1 h=84 solid variant=round\ntree 39,9 1x1 h=78 solid variant=pine\ntree 0,10 1x1 h=78 solid variant=pine\ntree 38,10 1x1 h=84 solid variant=round\ntree 0,11 1x1 h=84 solid variant=round\ntree 1,11 1x1 h=84 solid variant=round\ntree 39,11 1x1 h=84 solid variant=round\ntree 1,12 1x1 h=78 solid variant=pine\ntree 39,12 1x1 h=84 solid variant=round\ntree 0,13 1x1 h=78 solid variant=pine\ntree 39,13 1x1 h=84 solid variant=round\ntree 0,14 1x1 h=78 solid variant=pine\ntree 1,14 1x1 h=84 solid variant=round\ntree 1,15 1x1 h=84 solid variant=round\ntree 39,15 1x1 h=78 solid variant=pine\ntree 1,16 1x1 h=78 solid variant=pine\ntree 0,17 1x1 h=78 solid variant=pine\ntree 1,17 1x1 h=78 solid variant=pine\ntree 0,18 1x1 h=84 solid variant=round\ntree 38,18 1x1 h=78 solid variant=pine\ntree 39,18 1x1 h=78 solid variant=pine\ntree 0,19 1x1 h=84 solid variant=round\ntree 1,19 1x1 h=84 solid variant=round\ntree 38,19 1x1 h=84 solid variant=round\ntree 39,20 1x1 h=78 solid variant=pine\ntree 0,21 1x1 h=84 solid variant=round\ntree 38,21 1x1 h=84 solid variant=round\ntree 39,21 1x1 h=84 solid variant=round\ntree 0,22 1x1 h=78 solid variant=pine\ntree 1,22 1x1 h=78 solid variant=pine\ntree 38,22 1x1 h=78 solid variant=pine\ntree 39,22 1x1 h=78 solid variant=pine\ntree 38,23 1x1 h=78 solid variant=pine\ntree 39,23 1x1 h=78 solid variant=pine\ntree 0,24 1x1 h=78 solid variant=pine\ntree 39,24 1x1 h=84 solid variant=round\ntree 0,25 1x1 h=84 solid variant=round\ntree 38,25 1x1 h=84 solid variant=round\ntree 39,25 1x1 h=84 solid variant=round\ntree 0,26 1x1 h=84 solid variant=round\ntree 1,26 1x1 h=84 solid variant=round\ntree 0,27 1x1 h=78 solid variant=pine\ntree 38,27 1x1 h=84 solid variant=round\ntree 0,28 1x1 h=78 solid variant=pine\ntree 1,28 1x1 h=84 solid variant=round\ntree 39,28 1x1 h=78 solid variant=pine\ntree 0,29 1x1 h=84 solid variant=round\ntree 1,30 1x1 h=84 solid variant=round\ntree 38,30 1x1 h=84 solid variant=round\ntree 39,30 1x1 h=78 solid variant=pine\ntree 28,3 1x1 h=84 solid variant=round\ntree 31,4 1x1 h=84 solid variant=round\ntree 3,6 1x1 h=78 solid variant=pine\ntree 12,6 1x1 h=84 solid variant=round\ntree 26,6 1x1 h=78 solid variant=pine\ntree 28,7 1x1 h=84 solid variant=round\ntree 34,7 1x1 h=84 solid variant=round\ntree 3,8 1x1 h=84 solid variant=round\ntree 36,9 1x1 h=84 solid variant=round\ntree 14,11 1x1 h=78 solid variant=pine\ntree 34,15 1x1 h=78 solid variant=pine\ntree 36,16 1x1 h=84 solid variant=round\ntree 12,17 1x1 h=84 solid variant=round\ntree 3,22 1x1 h=84 solid variant=round\ntree 27,23 1x1 h=84 solid variant=round\ntree 7,0 1x1 h=78 solid variant=pine\ntree 16,0 1x1 h=84 solid variant=round\ntree 17,0 1x1 h=78 solid variant=pine\ntree 27,0 1x1 h=84 solid variant=round\ntree 33,0 1x1 h=84 solid variant=round\ntree 39,8 1x1 h=78 solid variant=pine\ntree 39,10 1x1 h=78 solid variant=pine\ntree 0,12 1x1 h=84 solid variant=round\ntree 0,15 1x1 h=78 solid variant=pine\ntree 0,16 1x1 h=84 solid variant=round\ntree 39,19 1x1 h=84 solid variant=round\n";
const ROOM_SRC = "# The study room behind the Rust Academy's door, 9 x 8 tiles, walls on the\n# north (y = 0) and west (x = 0) edges. No spawn: players arrive through the\n# plaza door and appear on (1,6).\n# Layout approved in M1.5 Task 2 (docs/superpowers/specs/assets/map-layout.html).\n#\n# Format: docs/adr/009-text-map-format.md (legend and map) and\n# docs/adr/019-map-object-layer.md (objects).\n# legend: one symbol per floor type; `spawn` marks the tile where new players appear.\n# map: one character per tile; the character under an object is the floor beneath it.\n# objects: one line per object:\n#   <kind> <x>,<y> <w>x<h> h=<px> <solid|walk|seat> [variant=<v>] [facing=<se|sw|ne|nw>]\n#     [porch=<y>] [wall=<w|n>] [door=<x>,<y> front=<x>,<y> [to=<map>:<x>,<y>]]\n#     [seats=<x>,<y>:<facing>;...]\nlegend\n- planks\nmap\n---------\n---------\n---------\n---------\n---------\n---------\n---------\n---------\nobjects\n# wall pieces and the door\ndoor_interior 0,6 1x1 h=94 walk wall=w door=0,6 front=1,6 to=plaza:10,13\nblackboard 0,1 1x2 h=104 walk wall=w\nwindow 3,0 2x1 h=110 walk wall=n\nposter 6,0 1x1 h=106 walk wall=n\n# furniture\ndesk_study 2,1 1x1 h=44 solid\ndesk_study 2,2 1x1 h=44 solid\ndesk_study 5,1 1x1 h=44 solid\ndesk_study 5,2 1x1 h=44 solid\nchair_wood 3,1 1x1 h=48 seat facing=nw seats=3,1:nw\nchair_wood 3,2 1x1 h=48 seat facing=nw seats=3,2:nw\nchair_wood 6,1 1x1 h=48 seat facing=nw seats=6,1:nw\nchair_wood 6,2 1x1 h=48 seat facing=nw seats=6,2:nw\nbookshelf 7,0 1x1 h=96 solid facing=sw\nbookshelf 8,0 1x1 h=96 solid facing=sw\nfloor_lamp 8,2 1x1 h=88 solid\nplant_pot 0,0 1x1 h=62 solid\ntable_study 3,5 2x1 h=41 solid variant=along_x\nchair_wood 3,4 1x1 h=48 seat facing=sw seats=3,4:sw\nchair_wood 4,4 1x1 h=48 seat facing=sw seats=4,4:sw\nchair_wood 3,6 1x1 h=48 seat facing=ne seats=3,6:ne\nchair_wood 4,6 1x1 h=48 seat facing=ne seats=4,6:ne\nsofa 0,3 1x2 h=40 seat facing=se seats=0,3:se;0,4:se\nrug 5,4 4x4 h=0 walk\n";

/* ===================================================================== */
/* =====================  M1.6 maps page (new code)  =================== */
/* ===================================================================== */

/* ---------- object layers: same as renderObj, but ground (under) kept apart from the standing part ---------- */
const LC = new Map();
function renderLayers(d, night) {
  const key = DEFS.indexOf(d) + '|' + night;
  if (LC.has(key)) return LC.get(key);
  const W = d.w * T, H = d.h * T, cw = W + 2 * MX, ch = HR + H + MB;
  const mk = () => { const k = document.createElement('canvas'); k.width = cw; k.height = ch; const c = k.getContext('2d'); c.translate(MX, HR); return [k, c]; };
  const lights = [];
  const o = { night, light: (x, y, r) => lights.push([x, y, r]) };
  const [ku, cu] = mk(), [ko, co] = mk(), [kf, cf] = mk();
  if (d.under) d.under(cu, o);
  d.draw(co, o);
  outlineLayer(ko, MX, MX + W, HR + H);
  if (d.fx) d.fx(cf, o);
  const [k, c] = mk(); c.setTransform(1, 0, 0, 1, 0, 0);
  c.drawImage(ko, 0, 0); c.drawImage(kf, 0, 0);
  const has = cv => { const p = cv.getContext('2d').getImageData(0, 0, cw, ch).data; for (let i = 3; i < p.length; i += 4) if (p[i]) return true; return false; };
  const res = { under: ku, upper: k, lights, hasPx: has(ku) || has(k) };
  LC.set(key, res);
  return res;
}

/* ---------- extra floor tiles (path, cobble, water from the reference; sand and pier planks are new, minimal) ---------- */
const P2 = { dirt: '#c9a26e', dirtD: '#b08757', dirtL: '#dcb889', mortar: '#8a7f70', sand: '#e2cf96', sandD: '#cdb87c', sandL: '#f0e2b4' };
function floorTile(c, X, Y, x, y, t, at, interior) {
  if (t === 'grass') grassTile(c, X, Y, x, y);
  else if (t === 'planks' && interior) plankTile(c, X, Y, x, y);
  else if (t === 'planks') { // pier over the water, planks across the walking direction
    R(c, X, Y, T, T, P.wood);
    for (let k = 0; k < T; k += 6) { R(c, X, Y + k, T, 1, P.woodD); R(c, X, Y + k + 1, T, 1, P.woodL); if (hash(x, y, k) < 0.5) R(c, X + 4 + (hash(x, y, k + 9) * 22 | 0), Y + k + 3, 1, 1, '#5a3a20'); }
    if (at(x - 1, y) === 'water') { R(c, X, Y, 4, T, P.woodD); R(c, X, Y, 1, T, P.woodL); }
    if (at(x + 1, y) === 'water') { R(c, X + T - 4, Y, 4, T, P.woodD); R(c, X + T - 1, Y, 1, T, shade(P.woodD, -0.2)); }
  } else if (t === 'cobble') {
    R(c, X, Y, T, T, P2.mortar);
    for (let r = 0; r < 4; r++) {
      const gy = y * 4 + r, off = (gy % 2) * 4;
      for (let sx = Math.floor((X + off) / 8) * 8 - off; sx < X + T; sx += 8) {
        const x0 = Math.max(sx, X), x1 = Math.min(sx + 7, X + T);
        if (x1 <= x0) continue;
        const col = P.stone[(hash(sx, gy, 7) * 4) | 0];
        R(c, x0, Y + r * 8, x1 - x0, 7, col); R(c, x0, Y + r * 8, x1 - x0, 1, shade(col, 0.16)); R(c, x0, Y + r * 8 + 6, x1 - x0, 1, shade(col, -0.13));
      }
    }
  } else if (t === 'path') {
    R(c, X, Y, T, T, P2.dirt);
    for (let i = 0; i < 14; i++) R(c, X + (hash(x, y, i) * 31 | 0), Y + (hash(x, y, i + 40) * 31 | 0), 2, 1, i % 3 ? P2.dirtD : P2.dirtL);
    if (hash(x, y, 9) < 0.4) { const px = X + 4 + (hash(x, y, 10) * 22 | 0), py = Y + 4 + (hash(x, y, 11) * 22 | 0); R(c, px, py, 3, 2, '#9a9286'); R(c, px, py, 1, 1, '#c8c0b4'); }
  } else if (t === 'sand') {
    R(c, X, Y, T, T, P2.sand);
    for (let i = 0; i < 18; i++) R(c, X + (hash(x, y, i + 3) * 31 | 0), Y + (hash(x, y, i + 60) * 31 | 0), 1, 1, i % 3 ? P2.sandD : P2.sandL);
    if (hash(x, y, 19) < 0.25) { const px = X + 5 + (hash(x, y, 20) * 20 | 0), py = Y + 5 + (hash(x, y, 21) * 20 | 0); R(c, px, py, 3, 1, '#f6efe0'); R(c, px + 1, py - 1, 1, 1, '#f6efe0'); }
  } else if (t === 'water') {
    R(c, X, Y, T, T, P.water);
    for (let i = 0; i < 3; i++) {
      const px = X + ((hash(x, y, i + 300) * 28) % 26 | 0), py = Y + 4 + i * 10 + (hash(x, y, i + 310) * 4 | 0);
      R(c, px, py, 5, 1, P.waterL); R(c, px + 1, py + 1, 3, 1, P.waterD);
    }
    const land = (dx, dy) => { const n = at(x + dx, y + dy); return n && n !== 'water' && n !== 'planks'; };
    if (land(0, -1)) for (let j = 0; j < T; j += 4) R(c, X + j, Y, 4, 2 + ((j / 4 + x) % 2), '#d6eef7');
  } else R(c, X, Y, T, T, '#ff00ff');
  // grass creeping over the edge of paths (reference)
  if (t === 'path' || t === 'cobble') {
    for (const [dx, dy] of [[0, -1], [0, 1], [-1, 0], [1, 0]]) {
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
}

/* ---------- maps (verbatim from origin/main) ---------- */
const SRC = { plaza: PLAZA_SRC, study_room: ROOM_SRC };

/* ---------- proposed data changes ---------- */
const WHY_SIDE = 'Side-facing seats need side seated poses, which the spec does not have (only front and back).';
const CHANGES = [
  { n: 1, map: 'plaza', before: ['bench 16,17 1x1 h=32 seat facing=se seats=16,17:se'], after: ['bench 16,17 1x1 h=6 seat facing=sw seats=16,17:sw'], why: WHY_SIDE + ' Turned to face down (front pose), like bench 17,16.' },
  { n: 2, map: 'plaza', before: ['bench 16,22 1x1 h=32 seat facing=se seats=16,22:se'], after: ['bench 16,22 1x1 h=0 seat facing=ne seats=16,22:ne'], why: WHY_SIDE + ' Turned to face up (back pose), like bench 17,23.' },
  { n: 3, map: 'plaza', before: ['bench 23,17 1x1 h=32 seat facing=nw seats=23,17:nw'], after: ['bench 23,17 1x1 h=6 seat facing=sw seats=23,17:sw'], why: WHY_SIDE + ' Faces down, like bench 22,16.' },
  { n: 4, map: 'plaza', before: ['bench 23,22 1x1 h=32 seat facing=nw seats=23,22:nw'], after: ['bench 23,22 1x1 h=0 seat facing=ne seats=23,22:ne'], why: WHY_SIDE + ' Faces up, like bench 22,23.' },
  { n: 5, map: 'plaza', before: ['building_study_room 8,8 5x5 h=168 solid porch=12 door=10,12 front=10,13 to=study_room:1,6'], after: ['building_study_room 8,8 5x5 h=14 solid porch=12 door=10,12 front=10,13 to=study_room:2,6'], why: 'The room door moves to the bottom wall (change 6): players now arrive on (2,6), the tile above it. h from Task 1 (change 11).' },
  { n: 6, map: 'study_room', before: ['door_interior 0,6 1x1 h=94 walk wall=w door=0,6 front=1,6 to=plaza:10,13'], after: ['door_interior 2,7 1x1 h=0 walk door=2,7 front=2,6 to=plaza:10,13'], why: 'Top-down rooms have thin side walls: no room for a door on the west wall. A door_interior on the last row is the bottom-wall door (mat on the door tile, as in the reference study room). No wall= (the format only has w|n).' },
  { n: 7, map: 'study_room', before: ['blackboard 0,1 1x2 h=104 walk wall=w'], after: ['blackboard 1,0 2x1 h=59 walk wall=n'], why: 'Wall pieces hang on the top wall face only. Footprint on row 0, drawing moved up one tile (lower wall row): h = 32 + 27.' },
  { n: 8, map: 'study_room', before: ['window 3,0 2x1 h=110 walk wall=n', 'poster 6,0 1x1 h=106 walk wall=n'], after: ['window 3,0 2x1 h=59 walk wall=n', 'poster 6,0 1x1 h=57 walk wall=n'], why: 'Same place. Drawn on the top wall face: h = 32 + Task 1 rise (27, 25).' },
  { n: 9, map: 'study_room',
    before: ['desk_study 2,1 1x1 h=44 solid', 'desk_study 2,2 1x1 h=44 solid', 'desk_study 5,1 1x1 h=44 solid', 'desk_study 5,2 1x1 h=44 solid', 'chair_wood 3,1 1x1 h=48 seat facing=nw seats=3,1:nw', 'chair_wood 3,2 1x1 h=48 seat facing=nw seats=3,2:nw', 'chair_wood 6,1 1x1 h=48 seat facing=nw seats=6,1:nw', 'chair_wood 6,2 1x1 h=48 seat facing=nw seats=6,2:nw'],
    after: ['desk_study 2,1 1x1 h=0 solid', 'desk_study 3,1 1x1 h=0 solid', 'desk_study 5,1 1x1 h=0 solid', 'desk_study 6,1 1x1 h=0 solid', 'chair_wood 2,2 1x1 h=0 seat facing=ne seats=2,2:ne', 'chair_wood 3,2 1x1 h=0 seat facing=ne seats=3,2:ne', 'chair_wood 5,2 1x1 h=0 seat facing=ne seats=5,2:ne', 'chair_wood 6,2 1x1 h=0 seat facing=ne seats=6,2:ne'],
    why: 'Same two 2×2 blocks, turned: desks on row 1, chairs below them facing up (back pose), so students face the blackboard. ' + WHY_SIDE },
  { n: 10, map: 'study_room', before: ['sofa 0,3 1x2 h=40 seat facing=se seats=0,3:se;0,4:se'], after: ['sofa 0,3 2x1 h=9 seat facing=sw seats=0,3:sw;1,3:sw'], why: WHY_SIDE + ' Task 1 sofa sw: backrest at the top, two seats facing down.' },
  // Task 2b: more buildings and plants on the desktop view from the spawn (data only)
  { n: '2b-1', map: 'plaza', before: ['house_small 11,23 3x4 h=114 solid variant=rose porch=26 door=12,26 front=12,27'], after: ['house_small 26,15 3x4 h=14 solid variant=rose porch=18 door=27,18 front=27,19'], why: 'Task 2b. The rose house moves next to the plaza (east side, north of the road): its door opens onto the east road (27,19). Seen from the spawn on desktop.' },
  { n: '2b-2', map: 'plaza', before: ['house_small 29,23 3x4 h=132 solid variant=orange porch=26 door=30,26 front=30,27'], after: ['house_small 26,23 3x4 h=14 solid variant=orange porch=26 door=27,26 front=27,27'], why: 'Task 2b. Three tiles closer to the plaza, fully inside the desktop view from the spawn. Front 27,27 joins the south road (row 28) with a new path tile.' },
  { n: '2b-3', map: 'plaza', before: ['house_small 33,23 3x4 h=132 solid variant=green porch=26 door=34,26 front=34,27'], after: ['house_small 30,23 3x4 h=14 solid variant=green porch=26 door=31,26 front=31,27'], why: 'Task 2b. Keeps its one-tile gap next to the orange house.' },
  { n: '2b-4', map: 'plaza', before: ['tree 27,23 1x1 h=84 solid variant=round'], after: ['tree 15,26 1x1 h=15 solid variant=round', 'tree 24,26 1x1 h=15 solid variant=round', 'tree 11,24 1x1 h=23 solid variant=pine', 'tree 13,24 1x1 h=15 solid variant=round', 'tree 34,24 1x1 h=15 solid variant=round'], why: 'Task 2b. Tree 27,23 was under the orange house. New trees south of the plaza (15,26 and 24,26, seen from the spawn), on the old rose house spot (11,24 and 13,24) and on the old green house spot (34,24).' },
  { n: '2b-5', map: 'plaza', before: ['flower_bed 31,14 1x1 h=18 solid'], after: ['flower_bed 31,14 1x1 h=0 solid', 'flower_bed 17,26 1x1 h=0 solid', 'flower_bed 22,26 1x1 h=0 solid'], why: 'Task 2b. Two flower beds on both sides of the south exit, seen from the spawn.' },
];
// Task 2b terrain rows (y = map row): porch cobble and door paths follow the moved houses
const ROW_EDITS = [
  { map: 'plaza', y: 18, before: '..........,...::::::::::::...,..........', after: '..........,...:::::::::::::::,..........' },
  { map: 'plaza', y: 26, before: '.....:::::.:::.....,,........:::.:::....', after: '.....:::::.........,,.....:::.:::.......' },
  { map: 'plaza', y: 27, before: '.......,....,......,,.........,...,.....', after: '.......,...........,,......,...,........' },
];
// change 11: h = rise above the footprint top edge, from Task 1
const H11 = [
  // [kind, variant/facing filter or null, old h text, new h]
  ['building_study_room', null, '168', 14], ['building_cafe', null, '140', 14], ['building_arena', null, '184', 0], ['building_library', null, '156', 0],
  ['house_small', null, '114 (rose), 132 (orange, green)', 14], ['tree', 'round', '84', 15], ['tree', 'pine', '78', 23], ['lamp_post', null, '86', 37], ['fountain', null, '54', 4],
  ['bench', 'sw', '32', 6], ['bench', 'ne', '32', 0], ['fence', null, '26', 0], ['flower_bed', null, '18', 0], ['signpost', null, '54', 0], ['notice_board', null, '54', 0],
  ['desk_study', null, '44', 0], ['chair_wood', 'sw', '48', 9], ['chair_wood', 'ne', '48', 0], ['sofa', 'sw', '40', 9], ['table_study', null, '41', 0], ['bookshelf', null, '96', 35],
  ['plant_pot', null, '62', 6], ['floor_lamp', null, '88', 31], ['rug', null, '0', 0],
];
const WALL_H = { window: 59, blackboard: 59, poster: 57 };
function hFor(o) {
  if (WALL_H[o.kind] != null) return WALL_H[o.kind];
  if (o.kind === 'door_interior') return 0;
  const v = o.attrs.facing || o.attrs.variant || null;
  const row = H11.find(r => r[0] === o.kind && (r[1] === null || r[1] === v));
  return row ? row[3] : null;
}
const PROPOSED = [
  ['desk_computer <x>,<y> 2x1 h=0 solid facing=sw', 'Computer desk; the chair goes on the tile below it, facing ne.'],
  ['chair_office <x>,<y> 1x1 h=10 seat facing=sw seats=<x>,<y>:sw', 'Office chair facing down (backrest rises 10 px).'],
  ['chair_office <x>,<y> 1x1 h=0 seat facing=ne seats=<x>,<y>:ne', 'Office chair facing up (in front of desk_computer).'],
  ['tv_stand <x>,<y> 1x1 h=0 solid facing=sw', 'TV on a low stand; screen stays inside the tile.'],
];

/* ---------- parser (ADR 009 / 019) ---------- */
function parseObjLine(l) {
  const tk = l.trim().split(/\s+/);
  const [x, y] = tk[1].split(',').map(Number), [w, h] = tk[2].split('x').map(Number);
  const o = { kind: tk[0], x, y, w, h, rise: Number(tk[3].slice(2)), type: tk[4], attrs: {}, line: l.trim() };
  for (const t of tk.slice(5)) { const i = t.indexOf('='); o.attrs[t.slice(0, i)] = t.slice(i + 1); }
  return o;
}
function parseMap(txt) {
  let sec = null; const legend = {}, rows = [], objs = []; let spawn = null;
  for (const raw of txt.split('\n')) {
    const l = raw.replace(/\r$/, '');
    if (!l.trim() || l.trim().startsWith('#')) continue;
    if (['legend', 'map', 'objects'].includes(l.trim())) { sec = l.trim(); continue; }
    if (sec === 'legend') { const tk = l.trim().split(/\s+/); legend[tk[0]] = { floor: tk[1], spawn: tk[2] === 'spawn' }; }
    else if (sec === 'map') rows.push(l);
    else if (sec === 'objects') objs.push(parseObjLine(l));
  }
  const H = rows.length, W = rows[0].length, g = [];
  rows.forEach((r, y) => [...r].forEach((ch, x) => { g[y * W + x] = legend[ch].floor; if (legend[ch].spawn) spawn = [x, y]; }));
  return { W, H, g, objs, spawn, at: (x, y) => (x < 0 || y < 0 || x >= W || y >= H) ? null : g[y * W + x] };
}
function applyChanges(name) {
  let lines = SRC[name].split('\n');
  const missing = [];
  const mapAt = lines.findIndex(l => l.trim() === 'map');
  for (const re of ROW_EDITS.filter(r => r.map === name)) {
    const k = mapAt + 1 + re.y;
    if (lines[k] !== re.before) { missing.push('row ' + re.y); continue; }
    lines[k] = re.after;
  }
  for (const ch of CHANGES.filter(c => c.map === name)) {
    const i = lines.findIndex((l, k) => ch.before.every((b, j) => (lines[k + j] || '').trim() === b));
    if (i < 0) { missing.push(ch.n); continue; }
    lines.splice(i, ch.before.length, ...ch.after);
  }
  // change 11 on every object line
  let sec = null;
  lines = lines.map(l => {
    const t = l.trim();
    if (['legend', 'map', 'objects'].includes(t)) { sec = t; return l; }
    if (sec !== 'objects' || !t || t.startsWith('#')) return l;
    const o = parseObjLine(t), h = hFor(o);
    return h == null ? l : l.replace(/ h=\d+ /, ' h=' + h + ' ');
  });
  if (name === 'study_room') lines = lines.map(l => l
    .replace('# The study room behind the Rust Academy\'s door, 9 x 8 tiles, walls on the', '# The study room behind the Rust Academy\'s door, 9 x 8 tiles. Top wall above')
    .replace('# north (y = 0) and west (x = 0) edges. No spawn: players arrive through the', '# row 0 (wall pieces: wall=n), door on the bottom wall (row 7). No spawn: players arrive through the')
    .replace('# plaza door and appear on (1,6).', '# plaza door and appear on (2,6).'));
  return { text: lines.join('\n'), missing };
}
const MAPTXT = {}, MAPS = {};
for (const name of ['plaza', 'study_room']) { MAPTXT[name] = applyChanges(name); MAPS[name] = parseMap(MAPTXT[name].text); MAPS[name].before = parseMap(SRC[name]); }

/* ---------- object → drawing ---------- */
function defFor(o, M) {
  const a = o.attrs; let v = '—';
  if (['bench', 'chair_wood', 'chair_office', 'sofa'].includes(o.kind)) v = a.facing;
  else if (['tree', 'house_small', 'table_study'].includes(o.kind)) v = a.variant;
  else if (['notice_board', 'bookshelf', 'desk_computer', 'tv_stand'].includes(o.kind)) v = a.facing || 'sw';
  else if (o.kind === 'door_interior') v = o.y === M.H - 1 ? 'bottom wall' : 'top wall';
  else if (o.kind === 'window' || o.kind === 'poster') v = 'top wall';
  else if (o.kind === 'blackboard') v = 'top wall (map: wall=w)';
  else if (o.kind === 'fence') {
    const f = (x, y) => M.objs.some(p => p.kind === 'fence' && p.x === x && p.y === y);
    const l = f(o.x - 1, o.y), r = f(o.x + 1, o.y);
    v = l && r ? 'joined W+E (middle of a run)' : r ? 'run end (joins E)' : l ? 'run end (joins W)' : 'single';
  }
  return DEFS.find(d => d.kind === o.kind && d.variant === v) || null;
}

/* ---------- scenes: world canvases ---------- */
const SCN = {
  plaza: { map: 'plaza', ox: 0, oy: 0, interior: false, tint: '#8a8698' },
  room: { map: 'study_room', ox: 40, oy: 96, interior: true, tint: '#b0a8b8' },
};
SCN.plaza.cw = 40 * T; SCN.plaza.ch = 40 * T;
SCN.room.cw = 9 * T + 80; SCN.room.ch = 8 * T + 96 + 64;
const CHARS = {
  plaza: [
    { look: 'voce', x: 21, y: 22, dir: 'down', pose: 'stand', frame: 'i', name: 'you (spawn)' },
    { look: 'ana', seat: [17, 16] }, { look: 'caio', seat: [16, 17] },
    { look: 'arabica', seat: [17, 23] }, { look: 'torq', seat: [23, 22] },
    { look: 'bia', x: 19, y: 25, dir: 'dr', pose: 'stand', frame: 0, name: 'walking' },
    { look: 'rafa', x: 24, y: 20, dir: 'down', pose: 'dance', frame: 0, name: 'dancing' },
  ],
  room: [
    { look: 'caio', seat: [2, 2] }, { look: 'bia', seat: [0, 3] },
    { look: 'voce', x: 2, y: 6, dir: 'up', pose: 'stand', frame: 'i', name: 'you (arrival)' },
  ],
};
// backrest top (local px) of seats facing ne: drawn again over the sitter's lower body
const BACK_NE = { bench: 13, chair_wood: 12, chair_office: 10 };
const SIT_DY = { sw: -6, ne: -9 };
function drawStanding(c, ch) {
  const cx = ch.x * T + 16, fy = ch.y * T + 29;
  R(c, cx - 9, fy - 1, 18, 3, 'rgba(0,0,0,.2)'); R(c, cx - 7, fy - 2, 14, 5, 'rgba(0,0,0,.12)');
  c.drawImage(spr(LOOKS[ch.look], ch.dir, ch.frame, ch.pose, false), cx - 15, fy - 44);
}
function drawSitter(c, ch, facing) {
  const [x, y] = ch.at, cx = x * T + 16, fy = y * T + 29 + SIT_DY[facing];
  c.drawImage(spr(LOOKS[ch.look], facing === 'sw' ? 'down' : 'up', 'i', 'sit', false), cx - 15, fy - 44);
}
const WORLDS = {};
const STATS = {};
function buildWorld(sn, night) {
  const key = sn + '|' + night;
  if (WORLDS[key]) return WORLDS[key];
  const S = SCN[sn], M = MAPS[S.map];
  const cv = document.createElement('canvas'); cv.width = S.cw; cv.height = S.ch;
  const c = cv.getContext('2d'); c.imageSmoothingEnabled = false;
  R(c, 0, 0, cv.width, cv.height, '#0d0d12');
  c.translate(S.ox, S.oy);
  for (let y = 0; y < M.H; y++) for (let x = 0; x < M.W; x++) floorTile(c, x * T, y * T, x, y, M.at(x, y), M.at, S.interior);
  if (S.interior) drawRoomWalls(c, M);
  const lights = [], drawn = new Set(), missing = [], badFoot = [];
  const items = [];
  for (const o of M.objs) {
    const d = defFor(o, M);
    if (!d) { missing.push(o.line); continue; }
    if (d.w !== o.w || d.h !== o.h) badFoot.push(o.line + ' (drawing ' + d.w + 'x' + d.h + ')');
    items.push({ o, d, wall: o.attrs.wall === 'n', sitters: [] });
  }
  // seated characters belong to their seat
  const chars = CHARS[sn].map(ch => Object.assign({}, ch));
  for (const ch of chars) if (ch.seat) {
    const it = items.find(i => (i.o.attrs.seats || '').split(';').some(s => s.startsWith(ch.seat[0] + ',' + ch.seat[1] + ':')));
    if (!it) { missing.push('seat ' + ch.seat); continue; }
    const s = it.o.attrs.seats.split(';').find(s => s.startsWith(ch.seat[0] + ',' + ch.seat[1] + ':'));
    ch.at = ch.seat; ch.facing = s.split(':')[1]; it.sitters.push(ch);
  }
  const put = (it, cvs) => {
    const dy = it.wall ? -T : 0;
    c.drawImage(cvs, it.o.x * T - MX, it.o.y * T - HR + dy);
  };
  const addLights = (it, r) => { for (const [lx, ly, rr] of r.lights) lights.push([S.ox + it.o.x * T + lx, S.oy + it.o.y * T + ly - (it.wall ? T : 0), rr]); };
  // 1. ground layers (porches, mats, rug, shadows)
  for (const it of items) { const r = renderLayers(it.d, night); put(it, r.under); if (r.hasPx) drawn.add(it.o); }
  // 2. wall pieces on the top wall face
  for (const it of items.filter(i => i.wall)) { const r = renderLayers(it.d, night); put(it, r.upper); addLights(it, r); }
  // 3. everything that stands, by footprint bottom / feet
  const list = [];
  for (const it of items) if (!it.wall) {
    const bottom = (it.o.y + it.o.h) * T - (it.d.group === 'buildings' ? T : 0);
    list.push({ key: bottom, x: it.o.x, it });
  }
  for (const ch of chars) if (!ch.seat) list.push({ key: ch.y * T + 30, x: ch.x, ch });
  list.sort((a, b) => a.key - b.key || a.x - b.x);
  for (const e of list) {
    if (e.ch) { drawStanding(c, e.ch); continue; }
    const it = e.it, r = renderLayers(it.d, night);
    put(it, r.upper); addLights(it, r);
    for (const s of it.sitters) {
      drawSitter(c, s, s.facing);
      if (s.facing === 'ne') { // backrest in front of the sitter's lower body
        const top = HR + (BACK_NE[it.o.kind] || 12), cw = r.upper.width, h = r.upper.height - top;
        c.drawImage(r.upper, 0, top, cw, h, it.o.x * T - MX, it.o.y * T - HR + top, cw, h);
      }
    }
  }
  c.setTransform(1, 0, 0, 1, 0, 0);
  if (night) nightPass(c, cv.width, cv.height, lights, S.tint);
  const w = { cv, S, M, chars };
  STATS[S.map] = { parsed: M.objs.length, drawn: drawn.size, missing, badFoot };
  WORLDS[key] = w;
  return w;
}
function drawRoomWalls(c, M) {
  const W = M.W * T, H = M.H * T, SWD = 8, BW = 24;
  for (let x = 0; x < W; x += T) { wallTile(c, x, -2 * T, 'upper'); wallTile(c, x, -T, 'lower'); }
  // thin side walls (reference look, 8 px)
  R(c, -SWD, -2 * T, 3, H + 2 * T + BW, '#2a1c14'); R(c, -5, -2 * T, 5, H + 2 * T + BW, '#5a3a22'); R(c, -5, -2 * T, 1, H + 2 * T + BW, '#7a5232');
  R(c, W, -2 * T, 5, H + 2 * T + BW, '#5a3a22'); R(c, W + 4, -2 * T, 1, H + 2 * T + BW, '#7a5232'); R(c, W + 5, -2 * T, 3, H + 2 * T + BW, '#2a1c14');
  // bottom wall band, with a plank gap under the door tile
  R(c, -SWD, H, W + 2 * SWD, BW, '#2a1c14'); R(c, -SWD, H, W + 2 * SWD, 6, '#5a3a22'); R(c, -SWD, H, W + 2 * SWD, 1, '#7a5232');
  const door = M.objs.find(o => o.kind === 'door_interior' && o.y === M.H - 1);
  if (door) {
    c.save(); c.beginPath(); c.rect(door.x * T, H, T, BW); c.clip();
    plankTile(c, door.x * T, H, door.x, M.H); c.restore();
    R(c, door.x * T - 1, H, 1, BW, '#5a3a22'); R(c, door.x * T + T, H, 1, BW, '#5a3a22');
  }
}

/* ---------- views ---------- */
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
function viewFor(scene, vp) {
  if (scene === 'plaza-overview') return { sn: 'plaza', W: 1280, H: 1280, z: 1, cx: 0, cy: 0 };
  if (scene === 'room-overview') return { sn: 'room', W: 336 * 2, H: 424 * 2, z: 2, cx: -24, cy: -80 };
  const phone = vp === 'phone', W = phone ? 360 : 1000, H = 800, z = phone ? 1 : 2, vw = W / z, vh = H / z;
  if (scene === 'plaza') {
    const M = MAPS.plaza, [sx, sy] = M.spawn;
    return { sn: 'plaza', W, H, z, cx: clamp(sx * T + 16 - vw / 2, 0, M.W * T - vw), cy: clamp(sy * T + 8 - vh / 2, 0, M.H * T - vh) };
  }
  const M = MAPS.study_room, bx0 = -8, bx1 = M.W * T + 8, by0 = -2 * T, by1 = M.H * T + 24;
  return { sn: 'room', W, H, z, cx: Math.round((bx0 + bx1) / 2 - vw / 2), cy: Math.round((by0 + by1) / 2 - vh / 2) };
}
function renderView(cv, scene, vp, night, markers) {
  const v = viewFor(scene, vp), w = buildWorld(v.sn, night);
  cv.width = v.W; cv.height = v.H; cv.style.width = v.W + 'px'; cv.style.height = v.H + 'px';
  const c = cv.getContext('2d');
  c.imageSmoothingEnabled = false;
  const bg = w.cv.getContext('2d').getImageData(0, 0, 1, 1).data;
  R(c, 0, 0, v.W, v.H, `rgb(${bg[0]},${bg[1]},${bg[2]})`);
  c.setTransform(v.z, 0, 0, v.z, -v.cx * v.z, -v.cy * v.z); c.imageSmoothingEnabled = false;
  c.drawImage(w.cv, -w.S.ox, -w.S.oy);
  c.setTransform(1, 0, 0, 1, 0, 0);
  if (markers) drawMarkers(c, v, w);
  cv.dataset.view = JSON.stringify(v);
}

/* ---------- markers (screen space) ---------- */
function drawMarkers(c, v, w) {
  const z = v.z, S = (x, y) => [(x - v.cx) * z, (y - v.cy) * z], M = w.M, room = v.sn === 'room';
  const fs = z === 1 ? 11 : 12;
  c.font = `600 ${fs}px system-ui,-apple-system,sans-serif`; c.textBaseline = 'middle';
  const label = (txt, x, y, col, align = 'left') => {
    const tw = Math.ceil(c.measureText(txt).width) + 8, h = fs + 6, x0 = Math.round(align === 'left' ? x : align === 'right' ? x - tw : x - tw / 2);
    c.fillStyle = 'rgba(13,13,18,.86)'; c.fillRect(x0, Math.round(y - h / 2), tw, h);
    c.strokeStyle = col; c.lineWidth = 1; c.strokeRect(x0 + 0.5, Math.round(y - h / 2) + 0.5, tw - 1, h - 1);
    c.fillStyle = col; c.textAlign = 'left'; c.fillText(txt, x0 + 4, Math.round(y) + 1);
    return [x0, x0 + tw];
  };
  const box = (tx, ty, tw, th, col, lw = 2, dash = null) => {
    const [x, y] = S(tx * T, ty * T); c.strokeStyle = col; c.lineWidth = lw; c.setLineDash(dash || []);
    c.strokeRect(x + lw / 2 + 1, y + lw / 2 + 1, tw * T * z - lw - 2, th * T * z - lw - 2); c.setLineDash([]);
  };
  // small solid tag just left of a tile (keeps sitters and objects visible)
  const tag = (t, sx, sy, col) => {
    c.font = `800 ${fs}px system-ui,sans-serif`; const tw = Math.ceil(c.measureText(t).width) + 6;
    c.fillStyle = INK; c.fillRect(sx - tw - 3, sy - 1, tw + 2, fs + 6); c.fillStyle = col; c.fillRect(sx - tw - 2, sy, tw, fs + 4);
    c.fillStyle = '#14141b'; c.textAlign = 'left'; c.fillText(t, sx - tw + 1, sy + (fs + 4) / 2 + 1);
    c.font = `600 ${fs}px system-ui,-apple-system,sans-serif`;
  };
  const Y = '#ffd23f', O = '#ff8a2a', C = '#3ff0ff', MG = '#ff4ad8', A = '#b6ff5a';
  // doors (orange) and front / arrival tiles (cyan)
  for (const o of M.objs) {
    if (o.attrs.door) { const [dx, dy] = o.attrs.door.split(',').map(Number); box(dx, dy, 1, 1, O, 3); }
    if (o.attrs.front) { const [fx, fy] = o.attrs.front.split(',').map(Number); box(fx, fy, 1, 1, C, 2, [4, 3]); }
  }
  // spawn
  if (M.spawn) { const [sx, sy] = M.spawn; box(sx, sy, 1, 1, Y, 3); const [x, y] = S(sx * T, sy * T); tag('S', x, y + T * z - fs - 6, Y); }
  // changed objects (magenta) with the change number
  const marks = room
    ? [[6, 2, 7, 1, 1], [7, 1, 0, 2, 1], [8, 3, 0, 2, 1], [8, 6, 0, 1, 1], [9, 2, 1, 2, 2], [9, 5, 1, 2, 2], [10, 0, 3, 2, 1]]
    : [[1, 16, 17, 1, 1], [2, 16, 22, 1, 1], [3, 23, 17, 1, 1], [4, 23, 22, 1, 1], [5, 8, 8, 5, 5],
       ['2b-1', 26, 15, 3, 4], ['2b-2', 26, 23, 3, 4], ['2b-3', 30, 23, 3, 4], ['2b-4', 15, 26, 1, 1], ['2b-4', 24, 26, 1, 1], ['2b-4', 11, 24, 1, 1], ['2b-4', 13, 24, 1, 1], ['2b-4', 34, 24, 1, 1], ['2b-5', 17, 26, 1, 1], ['2b-5', 22, 26, 1, 1]];
  for (const [n, x, y, ww, hh] of marks) {
    box(x, y, ww, hh, MG, 2, [6, 3]);
    const [sx, sy] = S(x * T, y * T);
    tag(String(n), sx, sy + 2, MG);
  }
  // door path both ways
  const arrow = (x0, y0, x1, y1, col) => {
    c.strokeStyle = INK; c.lineWidth = 5; c.beginPath(); c.moveTo(x0, y0); c.lineTo(x1, y1); c.stroke();
    c.strokeStyle = col; c.lineWidth = 3; c.beginPath(); c.moveTo(x0, y0); c.lineTo(x1, y1); c.stroke();
    const a = Math.atan2(y1 - y0, x1 - x0), L = 9;
    c.fillStyle = col; c.beginPath(); c.moveTo(x1 + Math.cos(a) * 3, y1 + Math.sin(a) * 3);
    c.lineTo(x1 - Math.cos(a - 0.5) * L, y1 - Math.sin(a - 0.5) * L); c.lineTo(x1 - Math.cos(a + 0.5) * L, y1 - Math.sin(a + 0.5) * L); c.closePath(); c.fill();
    c.strokeStyle = INK; c.lineWidth = 1; c.stroke();
  };
  const IN = 'plaza 10,13 → door 10,12 → room 2,6', OUT = 'room 2,6 → door 2,7 → plaza 10,13';
  const tc = (tx, ty) => S(tx * T + 16, ty * T + 16);
  if (!room) {
    const [fx, fy] = tc(10, 13), [dx, dy] = tc(10, 12), off = 6 * z;
    arrow(fx - off, fy + 8, dx - off, dy + 2, A); arrow(dx + off, dy + 2, fx + off, fy + 8, O);
    const [lx] = S(10 * T, 0);
    label('in: ' + IN, lx - 6, fy + 18 * z, A, 'right');
    label('out: ' + OUT, lx - 6, fy + 18 * z + fs + 10, O, 'right');
  } else {
    const [fx, fy] = tc(2, 6), [dx, dy] = tc(2, 7), off = 6 * z;
    arrow(dx - off, dy + 10, fx - off, fy + 4, A); arrow(fx + off, fy + 4, dx + off, dy + 10, O);
    const [, by] = S(0, M.H * T + 24);
    const [lx] = S(-8, 0);
    label('in: ' + IN, lx, by + 16, A);
    label('out: ' + OUT, lx, by + 16 + fs + 12, O);
  }
}

/* ---------- dance sheet ---------- */
const DANCE_FR = ['F0 lean left (L wide)', 'F1 both wide, 1 px dip', 'F2 lean right (R wide)', 'F3 both wide, 1 px dip'];
function cell(L, dir, frame, pose, bg) {
  const k = document.createElement('canvas'); k.width = 34; k.height = 52;
  const c = k.getContext('2d');
  for (let y = 0; y < 2; y++) for (let x = 0; x < 2; x++) floorTile(c, x * 32 - 15, y * 32 - 12, x + 20, y + 21, 'cobble', () => 'cobble', false);
  R(c, 8, 45, 18, 3, 'rgba(0,0,0,.2)'); R(c, 10, 44, 14, 5, 'rgba(0,0,0,.12)');
  c.drawImage(spr(L, dir, frame, pose, false), 2, 2);
  return k;
}
function renderDance(cv, t) {
  const K = 4, CW = 34 * K, CH = 52 * K, L0 = 20, top = 54, rowH = CH + 50, gap = 10;
  const W = L0 + 4 * (CW + gap) + 40 + 2 * (CW + gap) + 10, H = top + 3 * rowH + 20;
  if (cv.width !== W) { cv.width = W; cv.height = H; cv.style.width = W + 'px'; cv.style.height = H + 'px'; }
  const c = cv.getContext('2d'); c.imageSmoothingEnabled = false;
  if (t == null) {
    R(c, 0, 0, W, H, '#1c1c26');
    c.fillStyle = '#e8e6ef'; c.font = '700 17px system-ui,sans-serif'; c.textBaseline = 'middle'; c.textAlign = 'left';
    c.fillText('Dance (new) · frame sheet at 4×, same pieces as the reference wave', L0, 22);
    c.fillStyle = '#a9a6b8'; c.font = '13px system-ui,sans-serif';
    c.fillText('Rigid arms of equal length (4 px upper sleeve + 3 px forearm + 2 px hand, 3 px wide; forearm leans 2 px out on the wide side), legs planted, 1 px dip on F1/F3, closed outline.', L0, 42);
    const rows = [['Dance · front (sw)', 'down', 'dance'], ['Dance · back (ne)', 'up', 'dance'], ['Wave · front (reference, unchanged, for comparison)', 'down', 'wave']];
    rows.forEach(([name, dir, pose], ri) => {
      const y = top + ri * rowH;
      c.fillStyle = '#e8e6ef'; c.font = '600 13px system-ui,sans-serif'; c.fillText(name, L0, y + 9);
      for (let f = 0; f < 4; f++) {
        const x = L0 + f * (CW + gap);
        c.drawImage(cell(LOOKS.voce, dir, f, pose, 'cobble'), x, y + 22, CW, CH);
        c.fillStyle = '#a9a6b8'; c.font = '11px system-ui,sans-serif';
        c.fillText(pose === 'dance' ? DANCE_FR[f] : 'F' + f, x + 2, y + 22 + CH + 12);
      }
    });
    const px = L0 + 4 * (CW + gap) + 40;
    c.fillStyle = '#e8e6ef'; c.font = '600 13px system-ui,sans-serif'; c.fillText('Animated preview, 4 fps (front, back)', px, top + 9);
    c.fillText('In the scene at 1× (zoom 2 on desktop)', px, top + rowH + 9);
  }
  const f = t == null ? 0 : (t / 250 | 0) % 4;
  const px = L0 + 4 * (CW + gap) + 40;
  c.drawImage(cell(LOOKS.rafa, 'down', f, 'dance', 'cobble'), px, top + 22, CW, CH);
  c.drawImage(cell(LOOKS.rafa, 'up', f, 'dance', 'cobble'), px + CW + gap, top + 22, CW, CH);
  // actual size, zoom 2
  R(c, px, top + rowH + 22, 2 * CW + gap, 124, '#0d0d12');
  c.drawImage(cell(LOOKS.ana, 'down', f, 'dance', 'cobble'), px + 10, top + rowH + 30, 68, 104);
  c.drawImage(cell(LOOKS.ana, 'up', f, 'dance', 'cobble'), px + 90, top + rowH + 30, 68, 104);
  c.drawImage(cell(LOOKS.ana, 'down', f, 'dance', 'cobble'), px + 180, top + rowH + 30, 34, 52);
  if (t == null) { c.fillStyle = '#a9a6b8'; c.font = '11px system-ui,sans-serif'; c.fillText('2× front · 2× back · 1× front', px + 2, top + rowH + 22 + 124 + 12); }
}


return { buildWorld, spr, MAPS, shade, mix, R };
})();
