/* M4.5 · build mode reference · pixel art drawn by code: the HUD hammer icon and the insignia family.
   Every piece is a char map turned into crisp SVG rects (pix, copied from M3) and shown only at whole-number scales.
   Light comes from the top left: lit top row and left column, darker bottom row and right column, glyph shadow toward the bottom right. */
'use strict';
const escA = s => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
function pix(rows, pal, s, label, cls) {
  const h = rows.length, w = Math.max(...rows.map(r => r.length)), d = {};
  rows.forEach((r, y) => { let x = 0; while (x < r.length) { const c = r[x]; if (!pal[c]) { x++; continue; } let e = x; while (e < r.length && r[e] === c) e++; (d[pal[c]] = d[pal[c]] || []).push(`M${x} ${y}h${e - x}v1H${x}z`); x = e; } });
  return `<svg class="pxi${cls ? ' ' + cls : ''}" width="${w * s}" height="${h * s}" viewBox="0 0 ${w} ${h}" shape-rendering="crispEdges"${label ? ` role="img" aria-label="${escA(label)}"` : ' aria-hidden="true"'}>` +
    Object.entries(d).map(([c, p]) => `<path fill="${c}" d="${p.join('')}"/>`).join('') + '</svg>';
}

/* HUD: a mallet over a code bracket pair, 12×12 shown at 2× (24 px) like the M3 book and backpack icons. Gold head like the backpack. */
const HAMMER_ROWS = [
  '..oooooooo..',
  '.oLLLLLLLDo.',
  '.oFFFFFFFDo.',
  '.oBBBBBBBDo.',
  '..oooHhooo..',
  '....oHho....',
  '..WWoHhoWW..',
  '.WWsoHho.WWs',
  'WWs.oHho..WW',
  '.WWsoHho.WWs',
  '..WWoHhoWWs.',
  '...soooo.s..'];
const HAMMER_PAL = { o: '#3a2a10', L: '#ffeaa0', F: '#ffd75e', B: '#d8a93a', D: '#a8822a', H: '#d39a5e', h: '#8a5a2e', W: '#bfe6ff', s: '#2c5a80' };
const hammerIcon = (s, cls) => pix(HAMMER_ROWS, HAMMER_PAL, s || 2, null, cls);

/* 7×7 stage glyphs (cream on the plaque, shadow one pixel down-right) */
const BGLYPH = {
  pulse: ['..#....', '..#....', '.#.#...', '#..#..#', '...#.#.', '....#..', '.......'],
  ticket: ['.......', '#######', '#...#.#', '.#...#.', '#...#.#', '#######', '.......'],
  pages: ['..#####', '..#...#', '#####.#', '#...#.#', '#.#.###', '#...#..', '#####..'],
  db: ['.#####.', '#.....#', '#######', '#.....#', '#######', '#.....#', '.#####.'],
  lock: ['..###..', '.#...#.', '.#...#.', '#######', '###.###', '###.###', '#######'],
  mail: ['.......', '#######', '##...##', '#.#.#.#', '#..#..#', '#######', '.......'],
  shield: ['#######', '#..#..#', '#.##..#', '###...#', '.#.#.#.', '..#.#..', '...#...'],
  graph: ['......#', '#....#.', '#.#.#..', '##.#...', '#......', '#......', '#######'],
  flag: ['##.....', '######.', '#######', '#####..', '#......', '#......', '##.....'],
  siren: ['#..#..#', '.#...#.', '..###..', '.##.##.', '.#####.', '#######', '#######'],
};
const DIGIT = {
  0: ['###', '#.#', '#.#', '#.#', '###'], 1: ['.#.', '##.', '.#.', '.#.', '###'], 2: ['###', '..#', '###', '#..', '###'],
  3: ['###', '..#', '.##', '..#', '###'], 4: ['#.#', '#.#', '###', '..#', '..#'], 5: ['###', '#..', '###', '..#', '###'],
  6: ['###', '#..', '###', '#.#', '###'], 7: ['###', '..#', '.#.', '.#.', '.#.'], 8: ['###', '#.#', '###', '#.#', '###'],
  ok: ['...', '..#', '..#', '#.#', '.#.'],
};
const STAR9 = ['....#....', '...###...', '...###...', '#########', '.#######.', '..#####..', '..#####..', '.###.###.', '.##...##.'];

/* palettes: body (plum stone), glyph, digit; the band comes from the track. Unearned = one dark grey silhouette. */
const BODY = { o: '#120f18', l: '#6a5e80', b: '#4a3f5c', d: '#2a2433', G: '#fff3c4', S: '#1a1622', N: '#ffd75e', n: '#5a4210' };
const GREY = { o: '#120f18', l: '#34303d', b: '#2c2934', d: '#221f28', G: '#3d3848', S: '#2c2934', N: '#3d3848', n: '#2c2934', L: '#3a3644', B: '#34303d', D: '#2a2730', h: '#3a3644', k: '#34303d' };
const HAZARD = { L: '#ffe07e', B: '#ffd75e', D: '#b8962e', h: '#2a2433', k: '#1d1a24' };
const OKC = { N: '#7fe08a', n: '#245e2e' };

/* The plaque: 16×16. Rows 0–12 the chamfered plate (band rows 1–3, body rows 4–11), rows 13–15 two hanging tails in the band colour.
   Glyph at x3–9 / y4–10, digit (or the incident check) at x11–13 / y5–9. */
function plaqueRows(glyph, mark, hazard) {
  const R = [];
  for (let y = 0; y < 16; y++) {
    const r = [];
    for (let x = 0; x < 16; x++) {
      let c = '.';
      if (y <= 12) {
        const corner = (x === 0 || x === 15) && (y === 0 || y === 12);
        if (corner) c = '.';
        else if (x === 0 || x === 15 || y === 0 || y === 12) c = 'o';
        else if (y <= 3) c = hazard ? (((x + y) % 4 < 2) ? (y === 1 ? 'L' : y === 3 ? 'D' : 'B') : (y === 3 ? 'k' : 'h')) : (y === 1 ? 'L' : y === 2 ? 'B' : 'D');
        else c = (y === 11 || x === 14) ? 'd' : (y === 4 || x === 1) ? 'l' : 'b';
      } else {
        const tail = (x >= 3 && x <= 5) || (x >= 10 && x <= 12);
        if (tail) {
          const left = x === 3 || x === 10, right = x === 5 || x === 12;
          if (y === 15) c = (left || right) ? 'o' : '.';
          else c = left || right ? 'o' : (y === 13 ? 'B' : 'D');
        }
      }
      r.push(c);
    }
    R.push(r);
  }
  const G = BGLYPH[glyph];
  G.forEach((row, y) => [...row].forEach((ch, x) => { if (ch === '#') R[5 + y][4 + x] = 'S'; }));
  G.forEach((row, y) => [...row].forEach((ch, x) => { if (ch === '#') R[4 + y][3 + x] = 'G'; }));
  const M = DIGIT[mark];
  if (M) {
    M.forEach((row, y) => [...row].forEach((ch, x) => { if (ch === '#') R[6 + y][12 + x] = 'n'; }));
    M.forEach((row, y) => [...row].forEach((ch, x) => { if (ch === '#') R[5 + y][11 + x] = 'N'; }));
  }
  return R.map(r => r.join(''));
}
function bandPal(track) { const b = (TRACKS[track] || TRACKS.rust).band; return { L: b.light, B: b.base, D: b.dark }; }

/* stage n of a track */
function stageInsignia(track, n, earned, s, label) {
  const rows = plaqueRows(STAGES[n].glyph, n, false);
  const pal = earned ? Object.assign({}, BODY, bandPal(track)) : GREY;
  return pix(rows, pal, s, label, 'ins' + (earned ? '' : ' un'));
}
/* incident: hazard-striped band, siren glyph, green check in the number slot */
function incidentInsignia(earned, s, label) {
  const rows = plaqueRows('siren', 'ok', true);
  const pal = earned ? Object.assign({}, BODY, HAZARD, OKC) : GREY;
  return pix(rows, pal, s, label, 'ins' + (earned ? '' : ' un'));
}
/* portfolio: 24×24 gold frame (3 px, bevelled), track band across the top inside, a big star; tails like the plaque */
function portfolioRows() {
  const R = [];
  for (let y = 0; y < 24; y++) {
    const r = [];
    for (let x = 0; x < 24; x++) {
      let c = '.';
      if (y <= 20) {
        const cut = (x + y < 2) || ((23 - x) + y < 2) || (x + (20 - y) < 2) || ((23 - x) + (20 - y) < 2);
        if (cut) c = '.';
        else if (x === 0 || x === 23 || y === 0 || y === 20 || (x + y === 2) || ((23 - x) + y === 2) || (x + (20 - y) === 2) || ((23 - x) + (20 - y) === 2)) c = 'o';
        else if (x <= 3 || x >= 20 || y <= 3 || y >= 17) {
          // frame ring: lit on the top/left, dark on the bottom/right, a dark inner line
          const inner = (x === 3 && y >= 3 && y <= 17) || (x === 20 && y >= 3 && y <= 17) || (y === 3 && x >= 3 && x <= 20) || (y === 17 && x >= 3 && x <= 20);
          c = inner ? 'o' : (x >= 20 || y >= 17) ? 'K' : (x <= 1 || y <= 1) ? 'Y' : 'F';
        } else if (y <= 5) c = y === 4 ? 'L' : 'D';
        else c = (y === 16 || x === 19) ? 'd' : (y === 6 || x === 4) ? 'l' : 'b';
      } else {
        const tail = (x >= 5 && x <= 8) || (x >= 15 && x <= 18);
        if (tail) {
          const edge = x === 5 || x === 8 || x === 15 || x === 18;
          c = y === 23 ? (edge ? 'o' : '.') : edge ? 'o' : (y === 21 ? 'B' : 'D');
        }
      }
      r.push(c);
    }
    R.push(r);
  }
  STAR9.forEach((row, y) => [...row].forEach((ch, x) => { if (ch === '#') R[8 + y][8 + x] = 'n'; }));
  STAR9.forEach((row, y) => [...row].forEach((ch, x) => { if (ch === '#') R[7 + y][7 + x] = (y < 3 || x < 4) ? 'Y' : 'F'; }));
  return R.map(r => r.join(''));
}
function portfolioInsignia(track, earned, s, label) {
  const pal = earned ? Object.assign({}, BODY, bandPal(track), { Y: '#ffeaa0', F: '#ffd75e', K: '#a8822a', n: '#5a4210' })
    : Object.assign({}, GREY, { Y: '#3a3644', F: '#34303d', K: '#2a2730' });
  return pix(portfolioRows(), pal, s, label, 'ins port' + (earned ? '' : ' un'));
}
