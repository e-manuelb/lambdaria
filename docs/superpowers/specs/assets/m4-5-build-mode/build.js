/* M4.5 · build mode reference: the HUD entry, the build-mode panel (Project, Workshop, On call), the workshop IDE,
   insignias in the account menu and the player card. Drawn by code (canvas, inline SVG, CSS).
   Built on the approved M3 references: HUD, panel frame, tabs, buttons, banners and the IDE frame are theirs.
   Every visible game string comes from T / T_EN (keys.js); stage, exercise and incident text is illustrative (build-content.js).
   URL: index.html?screen=world|build|profile|card|sheet&state=<state>&n=0|1|all|some&lang=en&night&guest */
'use strict';
const Q = new URLSearchParams(location.search);
const has = k => Q.has(k), q = k => Q.get(k);
const EN = q('lang') === 'en', L = EN ? 'en' : 'pt', TT = EN ? T_EN : T;
document.documentElement.lang = L;
const NIGHT = has('night'), GUEST = has('guest');
// a guest's name is picked by the server (animal + number, crates/server/src/guest.rs), not a translation key
const GUEST_NAME = 'Panda 42';
const SCREEN = q('screen') || 'world', SHEET = SCREEN === 'sheet';
const ERRORS = [];
addEventListener('error', e => ERRORS.push(String(e.message)));
const $ = id => document.getElementById(id);
const esc = escA;
const wide = () => innerWidth >= 700;
const NUM = new Intl.NumberFormat(EN ? 'en' : 'pt-BR', { maximumFractionDigits: 1 });

/* ---------------- i18n (Fluent subset, copied from M3) ---------------- */
const USED = new Set(), MISSING = new Set();
function fluent(s, v) {
  let out = '', i = 0;
  while (i < s.length) {
    const j = s.indexOf('{', i);
    if (j < 0) { out += s.slice(i); break; }
    out += s.slice(i, j);
    let d = 0, k = j;
    for (; k < s.length; k++) { if (s[k] === '{') d++; else if (s[k] === '}' && --d === 0) break; }
    const inner = s.slice(j + 1, k).trim(), m = inner.match(/^\$(\w+)\s*->([\s\S]*)$/);
    if (m) {
      const parts = m[2].split(/(\*?\[\w+\])/).map(x => x.trim()), val = v[m[1]];
      const cat = typeof val === 'number' ? (val === 1 ? 'one' : 'other') : null;
      let exact = null, plural = null, def = null;
      for (let p = 1; p < parts.length; p += 2) {
        const name = parts[p].replace(/[*[\]]/g, '');
        if (parts[p][0] === '*') def = parts[p + 1];
        if (name === String(val)) exact = parts[p + 1];
        else if (name === cat) plural = parts[p + 1];
      }
      out += fluent(exact != null ? exact : plural != null ? plural : def || '', v);
    } else out += (v[inner.replace(/^\$/, '')] ?? '');
    i = k + 1;
  }
  return out;
}
function tr(k, v) { USED.add(k); const s = TT[k]; if (s == null || (EN ? T : T_EN)[k] == null) { MISSING.add(k); if (s == null) return k; } return fluent(s, v || {}); }
const X = o => (o && typeof o === 'object' && (o.pt || o.en)) ? o[L] : o;

/* ---------------- icons: the M3 24×24 stroke set plus a few new ones in the same style ---------------- */
const SV = (d, x) => '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"' + (x ? ' ' + x : '') + '>' + d + '</svg>';
const I = {
  book: SV('<path d="M3.5 5.5c2.8-1.2 5.8-1 8.5.9 2.7-1.9 5.7-2.1 8.5-.9V19c-2.8-1.2-5.8-1-8.5.9-2.7-1.9-5.7-2.1-8.5-.9z"/><path d="M12 6.4v13.4"/>'),
  close: SV('<path d="M6 6l12 12M18 6 6 18"/>'),
  lock: SV('<rect x="5" y="10.5" width="14" height="9.5" rx="2"/><path d="M8.5 10.5V8a3.5 3.5 0 0 1 7 0v2.5"/>'),
  check: SV('<path d="M5 12.5 10 17 19 7.5"/>', 'style="stroke-width:3"'),
  checkc: SV('<circle cx="12" cy="12" r="8.5"/><path d="M8 12.3l2.7 2.7L16.2 9.5"/>'),
  xc: SV('<circle cx="12" cy="12" r="8.5"/><path d="M9 9l6 6M15 9l-6 6"/>'),
  dashc: SV('<circle cx="12" cy="12" r="8.5"/><path d="M8 12h8"/>'),
  hour: SV('<path d="M7 3.5h10M7 20.5h10"/><path d="M8 3.5c0 4.5 8 4.5 8 8.5s-8 4-8 8.5M16 3.5c0 4.5-8 4.5-8 8.5s8 4 8 8.5"/>'),
  play: SV('<path d="M8 5.5v13l10-6.5z"/>'),
  info: SV('<circle cx="12" cy="12" r="8.5"/><path d="M12 11v5.5"/><circle cx="12" cy="7.8" r=".9" fill="currentColor" stroke="none"/>'),
  warn: SV('<path d="M12 3.8 21.2 19.5H2.8z"/><path d="M12 9.5v4.8"/><circle cx="12" cy="16.9" r=".9" fill="currentColor" stroke="none"/>'),
  again: SV('<path d="M19 8a7.5 7.5 0 1 0 .8 6"/><path d="M19.5 3.5v5h-5"/>'),
  chat: SV('<path d="M4 5h16v11H10l-4 3.5V16H4z"/><path d="M8 9.5h8M8 12.5h5"/>'),
  ext: SV('<path d="M13.5 4.5h6v6"/><path d="M19.5 4.5 11 13"/><path d="M17 14v5.5H4.5V7H10"/>'),
  files: SV('<path d="M3.5 6.5h6l2 2h9V19h-17z"/>'),
  notes: SV('<path d="M6 3.5h12v17H6z"/><path d="M9 8.5h6M9 12h6M9 15.5h3.5"/>'),
  term: SV('<path d="M3.5 5h17v14h-17z"/><path d="M7 10l3 2.5L7 15M12.5 15.5H17"/>'),
  download: SV('<path d="M12 4v11M7.5 10.5 12 15l4.5-4.5"/><path d="M5 19.5h14"/>'),
  doc: SV('<path d="M6 3.5h8.5L18.5 7.5V20.5H6z"/><path d="M14 3.5V8h4.5M9 12h6M9 15.5h6"/>'),
  signout: SV('<path d="M14 4H5.5v16H14"/><path d="M10 12h10M16.5 8.5 20 12l-3.5 3.5"/>'),
  trash: SV('<path d="M4.5 7h15M9.5 7V4.5h5V7"/><path d="M6.5 7l1 13h9l1-13"/><path d="M10.5 11v5.5M13.5 11v5.5"/>'),
  mute: SV('<path d="M4 9.5h3.5L12 6v12l-4.5-3.5H4z"/><path d="M16 9.5l5 5M21 9.5l-5 5"/>'),
  block: SV('<circle cx="12" cy="12" r="8"/><path d="M6.5 6.5l11 11"/>'),
  flag: SV('<path d="M6 21V4"/><path d="M6 4.5h11l-2.5 4 2.5 4H6"/>'),
  // new, same stroke style
  repo: SV('<path d="M5.5 4.5h11a2 2 0 0 1 2 2v13h-11a2 2 0 0 1-2-2z"/><path d="M5.5 17.5a2 2 0 0 1 2-2h11"/><path d="M9 8h6"/>'),
  branch: SV('<circle cx="7" cy="6" r="2"/><circle cx="7" cy="18" r="2"/><circle cx="17" cy="8" r="2"/><path d="M7 8v8M17 10c0 4-10 2-10 6"/>'),
  clock: SV('<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/>'),
  unlink: SV('<path d="M9.5 14.5 7 17a3 3 0 0 1-4.2-4.2l2.5-2.5M14.5 9.5 17 7a3 3 0 0 1 4.2 4.2l-2.5 2.5"/><path d="M8 4.5 9 7M4.5 8 7 9M16 19.5 15 17M19.5 16 17 15"/>'),
  bell: SV('<path d="M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 2h-15z"/><path d="M10 20.5h4"/>'),
  link: SV('<path d="M10 14a3.5 3.5 0 0 0 5 0l3.5-3.5a3.5 3.5 0 0 0-5-5L12 7"/><path d="M14 10a3.5 3.5 0 0 0-5 0l-3.5 3.5a3.5 3.5 0 0 0 5 5L12 17"/>'),
  phone: SV('<rect x="7" y="3" width="10" height="18" rx="2"/><path d="M11 17.5h2"/>'),
};
const ic = (name, cls) => I[name].replace('<svg', `<svg class="${cls}"`);
// the M3 IDE file icon, with a Python colour band (own teal, not a logo palette)
const FCOL = { python: '#7fe0c0', test: '#ffd75e' };
function fico(lang) {
  const c = FCOL[lang] || '#e9e3f2';
  return '<svg class="fico" width="16" height="20" viewBox="0 0 8 10" shape-rendering="crispEdges" aria-hidden="true">' +
    '<path d="M0 0h6v1h1v1h1v8H0z" fill="#120f18"/><path d="M1 1h4v2h2v6H1z" fill="#e9e3f2"/><path d="M5 1h1v1h1v1H5z" fill="#a59cb5"/>' +
    '<path d="M1 2h3v1H1zM1 4h4v1H1z" fill="#6e6680"/><path d="M1 6h6v3H1z" fill="' + c + '"/></svg>';
}

/* ---------------- state from the URL ---------------- */
const STATE = q('state') || 'none';
const TAB = STATE.startsWith('workshop') || STATE.startsWith('run-') ? 'workshop' : STATE.startsWith('oncall') ? 'oncall' : 'project';
const IDE_STATES = ['workshop-ide', 'run-running', 'run-pass', 'run-fail', 'run-error', 'run-timeout', 'workshop-done'];
const PROJECT_LINKED = ['linked', 'checking', 'too-soon', 'busy', 'relink', 'unlink-confirm', 'visible-on', 'complete'];
const REFUSALS = { 'bad-url': 'build-refused-bad-url', 'not-found': 'build-refused-not-found', private: 'build-refused-private', 'not-yours': 'build-refused-not-yours',
  'wrong-template': 'build-refused-wrong-template', 'already-linked': 'build-refused-already-linked', 'no-project-for-track': 'build-refused-no-project' };
const TYPED = { 'none-filled': 'https://github.com/lia-dev/tickets-rust', linking: 'https://github.com/lia-dev/tickets-rust', 'bad-url': 'github.com/lia-dev', 'not-found': 'https://github.com/lia-dev/tickets-rs',
  private: 'https://github.com/lia-dev/tickets-rust', 'not-yours': 'https://github.com/enzo-rs/tickets-rust', 'wrong-template': 'https://github.com/lia-dev/meu-blog',
  'already-linked': 'https://github.com/lia-dev/tickets-rust-2', 'no-project-for-track': 'https://github.com/lia-dev/tickets-rust' };
const DORMANT = STATE === 'none-dormant';
const trackOf = () => TAB === 'workshop' || DORMANT ? 'python' : 'rust';
const mixFor = () => STATE === 'complete' ? STAGES.map(() => 'passed') : MIX;
const earnedN = m => m.filter(s => s === 'passed').length;
const xpOf = m => earnedN(m) * 100;
const exDone = i => i === 3 || (i === 0 && STATE === 'workshop-done');

/* ---------------- world backdrop (approved M1.6 plaza) + HUD ---------------- */
function drawWorld() {
  const cv = $('cv'), W = innerWidth, H = innerHeight, z = wide() ? 2 : 1;
  const w = WORLD.buildWorld('plaza', NIGHT), M = WORLD.MAPS.plaza, [sx, sy] = M.spawn, vw = W / z, vh = H / z;
  const cx = Math.round(Math.max(0, Math.min(M.W * 32 - vw, sx * 32 + 16 - vw / 2))), cy = Math.round(Math.max(0, Math.min(M.H * 32 - vh, sy * 32 + 8 - vh / 2)));
  cv.width = W; cv.height = H; cv.style.width = W + 'px'; cv.style.height = H + 'px';
  const c = cv.getContext('2d'); c.imageSmoothingEnabled = false;
  c.fillStyle = '#0d0d12'; c.fillRect(0, 0, W, H);
  c.setTransform(z, 0, 0, z, -cx * z, -cy * z); c.imageSmoothingEnabled = false;
  c.drawImage(w.cv, -w.S.ox, -w.S.oy);
  // Enzo stands two tiles right of Lia (he owns the player card)
  const ez = WORLD.spr(OTHER.look, 'left', 'i', 'stand', false), ex = (sx + 2) * 32 + 16, ey = sy * 32 + 29;
  c.drawImage(ez, ex - 15, ey - 44);
  c.setTransform(1, 0, 0, 1, 0, 0);
  const label = (name, x, y, col) => {
    c.font = '600 12px system-ui,-apple-system,sans-serif'; const tw = Math.ceil(c.measureText(name).width) + 12;
    c.fillStyle = 'rgba(20,20,30,.72)'; c.fillRect(Math.round(x - tw / 2), Math.round(y - 16), tw, 17);
    c.fillStyle = col; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText(name, Math.round(x), Math.round(y - 7));
  };
  label(GUEST ? GUEST_NAME : 'Lia', (sx * 32 + 16 - cx) * z, (sy * 32 + 29 - 44 - cy) * z - 8, '#ffd76a');
  label(OTHER.name, (ex - cx) * z, (ey - 44 - cy) * z - 8, '#f4efe4');
}
function drawMini(cv) {
  const M = WORLD.MAPS.plaza, s = wide() ? 3 : 2, c = cv.getContext('2d');
  cv.width = M.W * s; cv.height = 34 * s;
  const col = { grass: NIGHT ? '#2f4a2c' : '#5f9a45', path: NIGHT ? '#5a4c3a' : '#b89a6a', cobble: NIGHT ? '#4e4a50' : '#a29c90', sand: NIGHT ? '#6a6048' : '#d8c48a', water: NIGHT ? '#1e3a5a' : '#3f78b0', planks: '#8a6a44' };
  for (let y = 0; y < 34; y++) for (let x = 0; x < M.W; x++) { c.fillStyle = col[M.at(x, y)] || '#000'; c.fillRect(x * s, y * s, s, s); }
  for (const o of M.objs) {
    const k = o.kind;
    if (k.startsWith('building') || k === 'house_small' || k === 'tree' || k === 'fountain') {
      c.fillStyle = k.startsWith('building') || k === 'house_small' ? (NIGHT ? '#7a3a2e' : '#b5523b') : k === 'tree' ? (NIGHT ? '#1a3a1e' : '#2f6a35') : '#7fc8ff';
      c.fillRect(o.x * s, o.y * s, o.w * s, (k === 'tree' ? 1 : o.h) * s);
    }
  }
  const [sx, sy] = M.spawn; c.fillStyle = '#fff'; c.fillRect(sx * s - 2, sy * s - 2, s + 4, s + 4); c.fillStyle = '#ff5a4f'; c.fillRect(sx * s - 1, sy * s - 1, s + 2, s + 2);
}
const BAG_ROWS = ['....BBBB....', '...B....B...', '.oooooooooo.', 'oLLLLLLLLLLo', 'oFFFFFFFFFDo', 'oFFFFkkFFFDo', 'oBBBBkkBBBDo', 'oBppppppBBDo', 'oBpPPPPPBBDo', 'oBpPPPPPBBDo', 'oBBBBBBBBBDo', '.oooooooooo.'];
const BAG_PAL = { o: '#3a2a10', L: '#ffeaa0', F: '#ffd75e', D: '#a8822a', k: '#7a5a14', B: '#d8a93a', p: '#f2c14a', P: '#bb8a2a' };
function buildButton(open, idAttr) {
  return `<button ${idAttr === false ? '' : 'id="buildBtn" '}class="gb" type="button" data-act="open" aria-haspopup="dialog" aria-expanded="${open ? 'true' : 'false'}" aria-label="${esc(tr('hud-build'))}" title="${esc(tr('hud-build-label'))}" aria-keyshortcuts="P">` +
    `${hammerIcon(2)}<span class="lbl">${esc(tr('hud-build'))}</span><kbd aria-hidden="true">P</kbd></button>`;
}
function hudHTML() {
  return `<header id="status"><h1>${esc(tr('app-title'))}</h1><p class="status" role="status">${esc(tr('status-connected', { protocol: 2 }))}</p></header>` +
    (GUEST ? '' : `<button id="acct" type="button" data-act="account" aria-haspopup="dialog" aria-expanded="${SCREEN === 'profile'}" aria-label="${esc(tr('account-open'))}"><span class="av">L</span></button>`) +
    `<button id="lessonsBtn" class="gb" type="button" aria-haspopup="dialog" aria-expanded="false" aria-label="${esc(tr('hud-lessons'))}" aria-keyshortcuts="L">${I.book}<span class="lbl">${esc(tr('hud-lessons'))}</span><kbd aria-hidden="true">L</kbd></button>` +
    `<button id="bpBtn" class="gb" type="button" aria-haspopup="dialog" aria-expanded="false" aria-label="${esc(tr('hud-backpack'))}" aria-keyshortcuts="B">${pix(BAG_ROWS, BAG_PAL, 2)}<span class="lbl">${esc(tr('hud-backpack'))}</span><kbd aria-hidden="true">B</kbd></button>` +
    (GUEST ? '' : buildButton(SCREEN === 'build')) +
    `<button id="mini" class="mini panel" type="button" aria-expanded="true" aria-label="${esc(tr('minimap-hide'))}"><canvas id="minicv"></canvas><span class="mt">${esc(tr('minimap-plaza'))}</span></button>` +
    `<button id="chatBtn" class="gb" type="button" aria-label="${esc(tr('chat-open'))}">${I.chat}<span class="lbl">${esc(tr('chat-button'))}</span><kbd aria-hidden="true">Enter</kbd></button>` +
    `<div id="gest" class="gest" role="group" aria-label="${esc(tr('gesture-group'))}">` +
    `<button class="gb" type="button" aria-pressed="false" aria-label="${esc(tr('gesture-wave'))}">${WAVE}<span class="lbl">${esc(tr('gesture-wave'))}</span><kbd aria-hidden="true">1</kbd></button>` +
    `<button class="gb" type="button" aria-pressed="false" aria-label="${esc(tr('gesture-dance'))}">${DANCE}<span class="lbl">${esc(tr('gesture-dance'))}</span><kbd aria-hidden="true">2</kbd></button></div>`;
}
const WAVE = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5.5 11V6.5"/><path d="M9.2 10V3.5"/><path d="M12.8 10V4"/><path d="M16.5 10.5V6.5"/><path d="M5.5 11v3a5.5 5.5 0 0 0 11 0v-3.5"/><path d="M5.5 14 2.8 11.3"/><path d="M9 19.5V22h4v-2.5"/><path d="M19.6 4a4.5 4.5 0 0 1 1.6 3.4"/><path d="M19.6 9.4a2.5 2.5 0 0 1 .7 1.6"/></svg>';
const DANCE = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="8" cy="17.5" r="3"/><path d="M11 17.5V4"/><path d="M11 4c1.4 2.4 5.5 2.6 5.5 6.6"/><path d="M19.5 14.5v4M17.5 16.5h4"/></svg>';

/* ---------------- shared bits ---------------- */
function trackChip(track) {
  const b = TRACKS[track].band;
  return `<span class="tchip" aria-label="${esc(tr('build-track', { track: TRACKS[track].name }))}"><i style="background:${b.base};box-shadow:inset 1px 1px 0 ${b.light},inset -1px -1px 0 ${b.dark}"></i>${esc(TRACKS[track].name)}</span>`;
}
// every link to github.com: text + the external-link stroke icon, never a logo
function ghLink(text, href, cls) {
  return `<a class="${cls || 'xlink'}" href="${esc(href)}" target="_blank" rel="noopener" aria-label="${esc(tr('build-external', { label: text }))}"><span>${esc(text)}</span>${I.ext}</a>`;
}
const MARK = {
  passed: { icon: 'checkc', key: 'build-stage-passed', cls: 'ok' },
  failed: { icon: 'xc', key: 'build-stage-failed', cls: 'bad' },
  none: { icon: 'dashc', key: 'build-stage-not-checked', cls: 'nil' },
  waiting: { icon: 'hour', key: 'build-stage-waiting', cls: 'wait' },
};
const stMark = st => `<span class="smark ${MARK[st].cls}">${I[MARK[st].icon]}<span>${esc(tr(MARK[st].key))}</span></span>`;
const stageName = n => tr('insignia-stage', { n, title: X(STAGES[n].title) });

/* ---------------- Project tab ---------------- */
function projectNoneHTML() {
  const track = 'rust', tpl = TRACKS.rust.template, refusal = REFUSALS[STATE], val = TYPED[STATE] || '';
  const busy = STATE === 'linking';
  let h = `<p class="intro">${esc(tr('build-intro'))}</p><ol class="steps">` +
    `<li class="stepc"><span class="sn" aria-hidden="true">1</span><div class="stb"><h3>${esc(tr('build-step-create'))}</h3><p>${esc(tr('build-step-create-hint', { template: tpl }))}</p>` +
    `<a class="btn ghost gh" href="https://github.com/${tpl}/generate" target="_blank" rel="noopener" aria-label="${esc(tr('build-external', { label: tr('build-create-button') }))}"><span>${esc(tr('build-create-button'))}</span>${I.ext}</a></div></li>` +
    `<li class="stepc"><span class="sn" aria-hidden="true">2</span><div class="stb"><h3><label for="repo-url">${esc(tr('build-step-link'))}</label></h3>` +
    `<span class="flabel" aria-hidden="true">${esc(tr('build-link-label'))}</span>` +
    `<div class="linkrow"><input id="repo-url" class="tin mono${refusal ? ' bad' : ''}" type="url" inputmode="url" autocomplete="off" spellcheck="false" placeholder="${esc(tr('build-link-placeholder'))}" value="${esc(val)}"${refusal ? ' aria-invalid="true" aria-describedby="link-err"' : ''}${busy ? ' disabled' : ''}>` +
    `<button class="btn primary lbtn" type="button" data-act="link"${busy || !val ? ' disabled' : ''}${busy ? ' aria-busy="true"' : ''}>${busy ? '<span class="spin" aria-hidden="true"></span>' + esc(tr('build-linking')) : I.link + esc(tr('build-link-button'))}</button></div>` +
    (refusal ? `<p class="ferr" id="link-err" role="alert">${I.xc}<span>${esc(tr(refusal, { login: PLAYER.login, template: tpl, track: TRACKS[track].name }))}</span></p>` : '') +
    `</div></li></ol>`;
  return h;
}
function projectDormantHTML() {
  return `<div class="empty dorm">${hammerIcon(4)}<p>${esc(tr('build-dormant'))}</p><button class="btn primary" type="button" data-act="tab" data-id="workshop">${esc(tr('build-open-workshop'))}</button></div>`;
}
function stageRow(n, st) {
  const s = STAGES[n], earned = st === 'passed';
  return `<li class="srow ${MARK[st].cls}">${stageInsignia('rust', n, earned, 2, earned ? stageName(n) : tr('insignia-unearned', { name: stageName(n) }))}` +
    `<div class="st"><p class="sey">${esc(tr('build-stage-n', { n }))}</p><b>${esc(X(s.title))}</b>` +
    `<p class="sis">${esc(st === 'waiting' ? tr('build-stage-waiting-hint', { island: X(s.island) }) : tr('build-stage-follows', { island: X(s.island) }))}</p></div>${stMark(st)}</li>`;
}
function projectLinkedHTML() {
  const mix = mixFor(), done = earnedN(mix), complete = STATE === 'complete', vis = STATE === 'visible-on';
  const xp = complete ? 900 : xpOf(mix);
  const head = `<section class="rcard${complete ? ' done' : ''}">` +
    (complete ? `<div class="pfw">${portfolioInsignia('rust', true, 2, tr('insignia-portfolio', { track: 'Rust' }))}</div>` : `<span class="rico">${I.repo}</span>`) +
    `<div class="rinfo">${complete ? `<h3 class="ctitle">${esc(tr('build-complete-title'))}</h3>` : ''}${ghLink(PLAYER.repo, 'https://github.com/' + PLAYER.repo, 'xlink repo')}` +
    `<p class="rmeta"><span>${I.branch}${esc(tr('build-branch', { branch: PLAYER.branch }))}</span><span>${esc(tr('build-linked-on', { date: X(PLAYER.linked) }))}</span></p>` +
    (complete ? `<p class="cbody">${esc(tr('build-complete-body', { n: STAGES.length }))}</p>` : '') + `</div></section>`;
  let banner = '';
  if (STATE === 'too-soon') banner = `<div class="banner info" role="status">${I.clock}<span>${esc(tr('build-too-soon', { time: '14:34' }))}</span></div>`;
  if (STATE === 'busy') banner = `<div class="banner warn" role="status">${I.warn}<span>${esc(tr('build-busy', { time: '15:00' }))}</span></div>`;
  if (STATE === 'relink') banner = `<div class="banner err" role="alert">${I.warn}<span>${esc(tr('build-relink', { branch: PLAYER.branch }))}</span><button class="btn small ghost" type="button" data-act="relink">${esc(tr('build-relink-button'))}</button></div>`;
  const checking = STATE === 'checking', blocked = STATE === 'too-soon' || STATE === 'busy' || STATE === 'relink';
  const check = `<section class="chk">${banner}<button class="btn primary" type="button" data-act="check"${checking || blocked ? ' disabled' : ''}${checking ? ' aria-busy="true"' : ''}>` +
    (checking ? '<span class="spin" aria-hidden="true"></span>' + esc(tr('build-checking')) : I.again + esc(tr('build-check-button'))) + `</button>` +
    `<p class="meta">${I.clock}<span>${esc(tr('build-last-check', { time: '14:32' }))}</span></p>` +
    `<p class="meta xp"><span class="xpd" aria-hidden="true"></span><span>${esc(tr('build-xp', { xp }))}</span></p></section>`;
  const nxt = complete ? '' : `<section class="next"><h3>${esc(tr('build-next-title'))} · ${esc(tr('build-stage-n', { n: 2 }))}</h3><p>${esc(X(STAGES[2].guide))}</p>` +
    ghLink(tr('build-open-guide', { path: 'stages/2/README.md' }), `https://github.com/${PLAYER.repo}/blob/main/stages/2/README.md`, 'xlink') + `</section>`;
  const list = `<section class="stages"><h3 class="sec-h">${esc(tr('build-stages-title'))}<span class="cnt">${esc(tr('build-stages-count', { done, n: STAGES.length }))}</span></h3>` +
    `<ol class="slist">${mix.map((st, n) => stageRow(n, st)).join('')}</ol></section>`;
  const opts = `<section class="opts2"><button class="sw" type="button" role="switch" aria-checked="${vis}" data-act="vis"><span class="swt"><span>${esc(tr('build-show-repo'))}</span><small>${esc(tr(vis ? 'build-show-repo-on' : 'build-show-repo-off'))}</small></span><span class="knob" aria-hidden="true"></span></button>` +
    `<button class="qdanger" type="button" data-act="unlink">${I.unlink}<span>${esc(tr('build-unlink'))}</span></button></section>`;
  return `<div class="plk">${head}${check}${nxt}${list}${opts}</div>`;
}
function unlinkConfirmHTML() {
  return `<div class="scrim2" data-act="cancel"></div><div class="cfm panel" role="alertdialog" aria-modal="true" aria-labelledby="cf-t" aria-describedby="cf-b cf-w">` +
    `<h3 id="cf-t">${esc(tr('build-unlink-title', { repo: PLAYER.repo }))}</h3><p id="cf-b">${esc(tr('build-unlink-body'))}</p><p class="cf-warn" id="cf-w">${esc(tr('build-unlink-loss'))}</p>` +
    `<div class="row-btns"><button class="btn ghost" type="button" data-act="cancel">${esc(tr('build-cancel'))}</button><button class="btn danger" type="button" data-act="unlink-yes">${I.unlink}${esc(tr('build-unlink'))}</button></div></div>`;
}

/* ---------------- Workshop tab ---------------- */
function workshopListHTML() {
  const n = EXERCISES.length, done = EXERCISES.filter((_, i) => exDone(i)).length;
  let h = `<p class="intro">${esc(tr('workshop-intro', { track: 'Python' }))}</p><div class="wsh"><h3 class="sec-h">${I.files}<span>${esc(tr('workshop-exercises'))}</span><span class="cnt">${esc(tr('workshop-count', { done, n }))}</span></h3></div><ol class="exl">`;
  EXERCISES.forEach((e, i) => {
    const d = exDone(i);
    h += `<li class="exr${d ? ' done' : ''}">${fico('python')}<div class="et"><p class="sey">${esc(tr('workshop-exercise-n', { n: String(i + 1).padStart(2, '0') }))}</p><b>${esc(X(e.title))}</b></div>` +
      (d ? `<span class="smark ok">${I.checkc}<span>${esc(tr('workshop-done'))}</span></span>` : '') +
      `<button class="btn small ${d ? 'ghost' : 'primary'} eo" type="button" data-act="ex" data-i="${i}" aria-label="${esc(tr('workshop-open') + ': ' + X(e.title))}">${esc(tr('workshop-open'))}</button></li>`;
  });
  return h + `</ol><p class="lnote">${I.info}<span>${esc(tr('workshop-local-note'))}</span></p>`;
}
function downloadHTML() {
  const dl = STATE === 'workshop-downloading', size = 9;
  return `<div class="scrim2" data-act="cancel"></div><div class="cfm panel dlp" role="dialog" aria-modal="true" aria-labelledby="dl-t">` +
    `<div class="dlh">${I.download}<h3 id="dl-t">${esc(dl ? tr('workshop-downloading', { track: 'Python' }) : tr('workshop-download-title', { track: 'Python', size }))}</h3></div>` +
    `<p>${esc(tr('workshop-download-body'))}</p>` +
    (!wide() && !dl ? `<p class="mobw">${I.phone}<span>${esc(tr('workshop-download-mobile'))}</span></p>` : '') +
    (dl ? `<div class="pbar" role="progressbar" aria-valuemin="0" aria-valuemax="${size}" aria-valuenow="3.1" aria-valuetext="${esc(tr('workshop-progress', { got: NUM.format(3.1), size: NUM.format(size) }))}"><i style="width:${Math.round(3.1 / size * 100)}%"></i></div>` +
      `<p class="pval">${esc(tr('workshop-progress', { got: NUM.format(3.1), size: NUM.format(size) }))}</p>` +
      `<div class="row-btns"><button class="btn ghost" type="button" data-act="cancel">${esc(tr('build-cancel'))}</button></div>`
      : `<div class="row-btns"><button class="btn ghost" type="button" data-act="cancel">${esc(tr('workshop-not-now'))}</button><button class="btn primary" type="button" data-act="download">${I.download}${esc(tr('workshop-download'))}</button></div>`) +
    `</div>`;
}

/* ---------------- On call tab ---------------- */
function incidentRow(inc) {
  const st = inc.state, title = X(inc.title), earned = st === 'closed';
  const label = earned ? tr('insignia-incident', { title }) : tr('insignia-unearned', { name: tr('insignia-incident', { title }) });
  const mark = st === 'closed' ? `<span class="smark ok">${I.checkc}<span>${esc(tr('oncall-state-closed'))}</span></span>`
    : st === 'open' ? `<span class="smark bad">${I.bell}<span>${esc(tr('oncall-state-open'))}</span></span>`
    : st === 'offered' ? `<span class="smark offer">${I.info}<span>${esc(tr('oncall-state-offered'))}</span></span>`
    : `<span class="smark nil">${I.lock}<span>${esc(tr('oncall-state-locked', { n: inc.needs }))}</span></span>`;
  const act = st === 'offered' ? `<a class="btn small primary gh" href="https://github.com/${PLAYER.repo}/issues/new?labels=lambdaria-incident:${inc.id}" target="_blank" rel="noopener" aria-label="${esc(tr('build-external', { label: tr('oncall-open-issue') }))}"><span>${esc(tr('oncall-open-issue'))}</span>${I.ext}</a>`
    : st === 'open' || st === 'closed' ? ghLink(tr('oncall-view-issue', { n: inc.issue }), `https://github.com/${PLAYER.repo}/issues/${inc.issue}`, 'xlink') : '';
  return `<li class="irow ${st}">${incidentInsignia(earned, 2, label)}<div class="it"><b>${esc(title)}</b><p>${esc(X(inc.story))}</p>` +
    `<p class="sey">${esc(tr('oncall-needs', { n: inc.needs }))}</p>${act ? `<div class="iact">${act}</div>` : ''}</div>${mark}</li>`;
}
function howHTML() {
  return `<section class="how"><h3 class="sec-h">${I.info}<span>${esc(tr('oncall-how-title'))}</span></h3><ol>` +
    `<li>${esc(tr('oncall-how-1', { label: '@@L@@' })).replace('@@L@@', '<code>lambdaria-incident:&lt;id&gt;</code>')}</li><li>${esc(tr('oncall-how-2'))}</li><li>${esc(tr('oncall-how-3'))}</li></ol></section>`;
}
function oncallHTML() {
  if (STATE === 'oncall-no-project') return `<div class="empty oc">${incidentInsignia(false, 4)}<p>${esc(tr('oncall-no-project'))}</p>` +
    `<button class="btn primary" type="button" data-act="goproject">${esc(tr('oncall-go-project'))}</button></div>` + howHTML();
  if (STATE === 'oncall-empty') return `<div class="empty oc">${incidentInsignia(false, 4)}<p>${esc(tr('oncall-empty', { n: 3 }))}</p></div>` + howHTML();
  const none = STATE === 'oncall-none-left';
  return `<p class="intro">${esc(tr('oncall-intro'))}</p>` +
    (none ? `<div class="banner info" role="status">${I.info}<span>${esc(tr('oncall-none-left'))}</span></div>` : '') +
    `<div class="gme"><button class="btn primary" type="button" data-act="give"${none ? ' disabled' : ''}>${I.bell}${esc(tr('oncall-give-me'))}</button></div>` +
    `<ol class="ilist">${INCIDENTS.map(incidentRow).join('')}</ol>` + howHTML();
}

/* ---------------- the panel ---------------- */
function panelHTML() {
  const tabs = [['project', 'build-tab-project'], ['workshop', 'build-tab-workshop'], ['oncall', 'build-tab-oncall']];
  let body;
  if (TAB === 'project') body = DORMANT ? projectDormantHTML() : PROJECT_LINKED.includes(STATE) ? projectLinkedHTML() : projectNoneHTML();
  else if (TAB === 'workshop') body = workshopListHTML();
  else body = oncallHTML();
  return `<div class="scrim" data-act="close"></div><div class="cat bm panel" role="dialog" aria-modal="true" aria-labelledby="bm-t">` +
    `<div class="cat-h">${hammerIcon(2, 'bk')}<h2 id="bm-t">${esc(tr('build-title'))}</h2>` +
    `<button class="icon-btn" type="button" data-act="close" aria-label="${esc(tr('dialog-close'))}">${I.close}</button></div>` +
    `<div class="tabs" role="tablist" aria-label="${esc(tr('build-title'))}">` + tabs.map(([id, k]) => `<button class="tab" role="tab" type="button" data-act="tab" data-id="${id}" aria-selected="${TAB === id}">${esc(tr(k))}</button>`).join('') + `</div>` +
    `<div class="trow">${trackChip(trackOf())}</div>` +
    `<div class="cat-b" role="tabpanel">${body}</div>` +
    (STATE === 'unlink-confirm' ? unlinkConfirmHTML() : '') + (STATE === 'workshop-download' || STATE === 'workshop-downloading' ? downloadHTML() : '') + `</div>`;
}

/* ---------------- the workshop IDE (M3 IDE frame in workshop mode) ---------------- */
const KWP = new Set('def return for in if elif else while import from as not and or True False None pass break continue assert'.split(' '));
function span(cls, t) { return cls ? `<span class="${cls}">${esc(t)}</span>` : esc(t); }
function hlPy(line) {
  const out = []; let i = 0;
  while (i < line.length) {
    const ch = line[i], rest = line.slice(i);
    if (ch === '#') { out.push(span('c', rest)); break; }
    if (ch === '"' || ch === "'") { let j = i + 1; while (j < line.length && line[j] !== ch) j++; out.push(span('s', line.slice(i, j + 1))); i = j + 1; continue; }
    if (/[0-9]/.test(ch) && !/\w/.test(line[i - 1] || '')) { const m = rest.match(/^\d+/); out.push(span('n', m[0])); i += m[0].length; continue; }
    if (/[A-Za-z_]/.test(ch)) {
      const w = rest.match(/^[A-Za-z_]\w*/)[0];
      out.push(span(KWP.has(w) ? 'k' : /^\s*\(/.test(line.slice(i + w.length)) ? 'f' : '', w)); i += w.length; continue;
    }
    out.push(esc(ch)); i++;
  }
  return out.join('');
}
function codeFor() {
  const head = 'def contar_palavras(texto):';
  if (STATE === 'workshop-ide') return [head, EN ? '    # your code here' : '    # seu código aqui', '    return {}'];
  if (STATE === 'run-fail' || STATE === 'run-running') return [head, '    contagem = {}', '    for palavra in texto.lower().split():', '        contagem[palavra] = contagem.get(palavra, 0) + 1', '    return contagem'];
  if (STATE === 'run-error') return [head, '    contagem = {}', '    for palavra in texto.lower().split():', '        contagen[palavra] = contagem.get(palavra, 0) + 1', '    return contagem'];
  if (STATE === 'run-timeout') return [head, '    contagem = {}', '    palavras = texto.lower().split()', '    while palavras:', '        palavra = palavras[0]', '        contagem[palavra] = contagem.get(palavra, 0) + 1', '    return contagem'];
  return [head, '    contagem = {}', '    for palavra in texto.lower().split():', '        palavra = palavra.strip(",.!?")', '        contagem[palavra] = contagem.get(palavra, 0) + 1', '    return contagem'];
}
const TESTS = ['from solucao import contar_palavras', '', 'def test_vazio():', '    assert contar_palavras("") == {}', '', 'def test_uma_palavra():', '    assert contar_palavras("oi") == {"oi": 1}', '',
  'def test_maiusculas():', '    assert contar_palavras("Oi oi") == {"oi": 2}', '', 'def test_ignora_pontuacao():', '    assert contar_palavras("oi, oi") == {"oi": 2}'];
function linesHTML(lines, bad) {
  return lines.map((full, i) => {
    const ln = i + 1, ind = full.match(/^ */)[0].length;
    return `<div class="l${bad === ln ? ' bad' : ''}"><span class="g">${ln}</span><span class="cx" style="padding-left:${ind + 2}ch;text-indent:-2ch">${hlPy(full.slice(ind)) || ' '}</span></div>`;
  }).join('');
}
function termBody() {
  const cmd = `<span class="pr">$</span> <span class="cm">python -m pytest testes.py</span>\n`;
  if (STATE === 'workshop-ide') return `<span class="idle">${esc(tr('workshop-run-idle', { file: 'solucao.py' }))}</span>`;
  if (STATE === 'run-running') return cmd + `<span class="idle">${esc(tr('workshop-running'))}</span><span class="ldots" aria-hidden="true"><i></i><i></i><i></i></span>`;
  if (STATE === 'run-fail') return cmd + `testes.py ...F\n<span class="bad">✗ test_ignora_pontuacao: ${esc(tr('workshop-expected', { want: "{'oi': 2}", got: "{'oi,': 1, 'oi': 1}" }))}</span>\n` +
    `<span class="bad">${esc(tr('workshop-run-fail', { failed: 1 }))}</span> · ${esc(tr('workshop-run-pass', { passed: 3, total: 4 }))}`;
  if (STATE === 'run-error') return cmd + `<span class="bad">${esc(tr('workshop-run-error'))}</span>\n  File "solucao.py", line 4, in contar_palavras\n<span class="bad">NameError: name 'contagen' is not defined</span>`;
  if (STATE === 'run-timeout') return cmd + `testes.py ..\n<span class="hint">${esc(tr('workshop-run-timeout', { s: 5 }))}</span>`;
  return cmd + `testes.py ....\n<span class="good">✓ ${esc(tr('workshop-run-pass', { passed: 4, total: 4 }))}</span>` + (STATE === 'workshop-done' ? `\n<span class="good">${esc(tr('workshop-marked-toast'))}</span>` : '');
}
function ideHTML() {
  const ex = EXERCISES[0], done = STATE === 'workshop-done', passed = STATE === 'run-pass' || done;
  const tab = q('file') === 'tests' ? 'tests' : 'sol';
  const files = `<nav class="exp" aria-label="${esc(tr('workshop-exercises'))}"><div class="drw-h"><h3>${esc(tr('workshop-exercises'))}</h3><button class="icon-btn" type="button" data-act="drawer" aria-label="${esc(tr('dialog-close'))}">${I.close}</button></div>` +
    `<p class="sec-h">${I.files}<span>${esc(tr('workshop-exercises'))}</span></p><ul class="fl">` +
    EXERCISES.map((e, i) => { const d = exDone(i); return `<li><button class="fr${i === 0 ? ' cur' : ''}${d ? ' done' : ''}" type="button" data-act="ex" data-i="${i}">${fico('python')}<span class="nm">${esc(X(e.title))}</span><span class="fs">${d ? I.check : i === 0 ? '<i></i>' : ''}</span></button></li>`; }).join('') + `</ul></nav>`;
  const runBtn = `<button class="pbtn run" type="button" data-act="run"${STATE === 'run-running' ? ' disabled aria-busy="true"' : ''}>${STATE === 'run-running' ? '<span class="spin" aria-hidden="true"></span>' : I.play}${esc(tr('ide-run'))}</button>`;
  const doneBtn = done ? `<span class="dchip">${I.check}${esc(tr('workshop-done'))}</span>` : `<button class="pbtn ${passed ? 'go' : 'locked'}" type="button" data-act="mark"${passed ? '' : ' disabled title="' + esc(tr('workshop-mark-hint')) + '"'}>${I.check}${esc(tr('workshop-mark-done'))}</button>`;
  const term = `<section class="term" aria-label="${esc(tr('ide-terminal'))}"><div class="drw-h"><h3>${esc(tr('ide-terminal'))}</h3>${passed && !done ? doneBtn : ''}<button class="icon-btn" type="button" data-act="drawer" aria-label="${esc(tr('dialog-close'))}">${I.close}</button></div>` +
    `<div class="term-h"><p class="sec-h">${I.term}<span>${esc(tr('ide-terminal'))}</span></p></div><div class="term-b" aria-live="polite">${termBody()}</div></section>`;
  const bad = STATE === 'run-error' ? 4 : STATE === 'run-timeout' ? 4 : null;
  const mid = `<div class="mid"><div class="ftw"><div class="ftabs" role="tablist"><button class="ft" role="tab" type="button" aria-selected="${tab === 'sol'}">${fico('python')}solucao.py</button><button class="ft" role="tab" type="button" aria-selected="${tab === 'tests'}">${fico('test')}testes.py</button></div></div>` +
    `<div class="edw"><div class="ed" id="ed"><div class="edi">${linesHTML(tab === 'tests' ? TESTS : codeFor(), bad)}</div></div></div>${term}</div>`;
  const side = `<aside class="side"><div class="drw-h"><h3>${esc(tr('workshop-statement'))}</h3><button class="icon-btn" type="button" data-act="drawer" aria-label="${esc(tr('dialog-close'))}">${I.close}</button></div>` +
    `<div class="side-scroll"><div class="side-h notes-h"><p class="sec-h">${I.notes}<span>${esc(tr('workshop-statement'))}</span></p></div>` +
    `<div class="pn"><h5>${esc(X(ex.title))}</h5><ul>${X(EX1.statement).map(s => `<li>${esc(s)}</li>`).join('')}</ul></div></div></aside>`;
  const open = wide() ? '' : (STATE === 'workshop-ide' ? 'notes' : 'terminal');
  return `<div class="scrim rv"></div><div class="ide ws" role="dialog" aria-modal="true" aria-labelledby="ide-t"${open ? ` data-open="${open}"` : ''}>` +
    `<div class="ide-h">${hammerIcon(2, 'lam')}<h2 id="ide-t">${esc(tr('workshop-ide-title', { title: X(ex.title) }))}</h2>` +
    (done ? `<span class="dchip hd">${I.check}${esc(tr('workshop-done'))}</span>` : `<span class="stp">${esc(tr('workshop-exercise-n', { n: '01' }))}</span>`) +
    `<button class="btn ghost small" type="button" data-act="close" aria-label="${esc(tr('dialog-close'))}">${I.close}<span class="lbl">${esc(tr('dialog-close'))}</span></button></div>` +
    `<div class="ide-body">${files}${mid}${side}<div class="dim" data-act="drawer"></div></div>` +
    `<div class="ide-f"><span class="where">${trackChip('python')}<span>${esc(tr('workshop-local-note'))}</span></span>${runBtn}${doneBtn}</div>` +
    `<div class="ide-bar">` +
    [['files', 'files', 'ide-files'], ['notes', 'notes', 'workshop-statement'], ['terminal', 'term', 'ide-terminal']].map(([id, icn, k]) =>
      `<button class="tg" type="button" data-act="drawer" data-id="${id}" aria-pressed="${open === id}">${I[icn]}<span>${esc(tr(k))}</span></button>`).join('') + runBtn + `</div></div>`;
}

/* ---------------- account menu (M2) with the build-mode section, and Enzo's player card ---------------- */
function insRow(list) {
  return `<div class="insr">${list.map(x => x.html).join('')}</div>`;
}
function profileList(n) {
  if (n === '0') return [];
  if (n === '1') return [{ html: stageInsignia('rust', 0, true, 2, stageName(0)) }];
  return STAGES.map((_, i) => ({ html: stageInsignia('rust', i, true, 2, stageName(i)) }))
    .concat([{ html: portfolioInsignia('rust', true, 2, tr('insignia-portfolio', { track: 'Rust' })) }, { html: incidentInsignia(true, 2, tr('insignia-incident', { title: X(INCIDENTS[0].title) })) }]);
}
function accountHTML() {
  const n = q('n') || '1', list = profileList(n), vis = n === 'all';
  const xp = n === '1' ? 100 : 950;
  const sec = list.length ? `<hr class="sep"><section class="bsec" aria-labelledby="pb-t"><h4 id="pb-t">${hammerIcon(1)}<span>${esc(tr('profile-build-title'))}</span><span class="cnt">${esc(tr('profile-build-insignias', { n: list.length }))}</span></h4>` +
    insRow(list) + `<p class="bxp">${esc(tr('profile-build-xp', { xp }))}</p>` +
    (vis ? `<div class="acts">${ghLink(PLAYER.repo, 'https://github.com/' + PLAYER.repo, 'xlink repo')}</div>` : `<p class="bhid">${I.lock}<span>${esc(tr('profile-build-repo-hidden'))}</span></p>`) + `</section>` : '';
  return `<div class="scrim" data-act="close"></div><div class="pop acc panel${wide() ? '' : ' sheetpop'}" role="dialog" aria-modal="true" aria-labelledby="acc-t">` +
    `<div class="acc-head"><span class="av big" aria-hidden="true">L</span><div class="who"><h3 id="acc-t">${esc(PLAYER.name)}</h3><p>${esc(tr('account-via-github', { login: PLAYER.login }))}</p></div>` +
    `<button class="icon-btn" type="button" data-act="close" aria-label="${esc(tr('dialog-close'))}">${I.close}</button></div>` +
    `<h4>${esc(tr('account-hidden-title'))}</h4><p class="aempty">${esc(tr('account-hidden-empty'))}</p>` + sec +
    `<hr class="sep"><div class="acts"><button type="button">${I.download}<span>${esc(tr('account-export'))}</span></button></div>` +
    `<div class="acts lk"><a href="#privacy">${I.doc}<span>${esc(tr('first-privacy-link'))}</span></a><a href="#terms">${I.doc}<span>${esc(tr('link-terms'))}</span></a></div>` +
    `<hr class="sep"><div class="acts"><button type="button">${I.signout}<span>${esc(tr('account-sign-out'))}</span></button><button type="button" class="danger">${I.trash}<span>${esc(tr('account-delete'))}</span></button></div></div>`;
}
function cardHTML() {
  const n = q('n') || 'some';
  let list = [], xp = 0, repo = false;
  if (n === 'some') { list = [0, 1, 2, 3].map(i => ({ html: stageInsignia('rust', i, true, 2, stageName(i)) })); xp = 400; repo = true; }
  if (n === 'all') { list = profileList('all'); xp = 950; }
  const sec = list.length ? `<section class="bsec card" aria-labelledby="cb-t"><h4 id="cb-t">${hammerIcon(1)}<span>${esc(tr('profile-build-title'))}</span><span class="cnt">${esc(tr('profile-build-insignias', { n: list.length }))}</span></h4>` +
    insRow(list) + `<p class="bxp">${esc(tr('profile-build-xp-short', { xp }))}</p>` + (repo ? `<div class="acts">${ghLink(OTHER.repo, 'https://github.com/' + OTHER.repo, 'xlink repo')}</div>` : '') + `</section>` : '';
  return `<div class="scrim" data-act="close"></div><div class="pop card panel${wide() ? '' : ' sheetpop'}" role="dialog" aria-modal="true" aria-labelledby="cd-t">` +
    `<div class="card-top"><span class="pf"><canvas class="npc" width="60" height="92" style="width:60px;height:92px" aria-hidden="true"></canvas></span><div class="who"><h3 id="cd-t">${esc(OTHER.name)}</h3><p>${esc(tr('card-where', { place: tr('minimap-plaza') }))}</p></div>` +
    `<button class="icon-btn" type="button" data-act="close" aria-label="${esc(tr('dialog-close'))}">${I.close}</button></div>` + sec +
    `<div class="acts" role="menu"><button role="menuitem" type="button">${I.mute}<span>${esc(tr('action-mute', { name: OTHER.name }))}</span></button>` +
    `<button role="menuitem" type="button">${I.block}<span>${esc(tr('action-block', { name: OTHER.name }))}</span></button>` +
    `<button role="menuitem" type="button" class="danger">${I.flag}<span>${esc(tr('action-report-player', { name: OTHER.name }))}</span></button></div></div>`;
}

/* ---------------- render + events ---------------- */
function render() {
  const app = $('app');
  document.body.className = 'game' + (wide() ? ' wide' : '') + (GUEST ? ' guest' : '') + (NIGHT ? ' night' : '');
  let h = hudHTML();
  if (SCREEN === 'build' && !GUEST) h += IDE_STATES.includes(STATE) ? ideHTML() : panelHTML();
  else if (SCREEN === 'profile' && !GUEST) h += accountHTML();
  else if (SCREEN === 'card') h += cardHTML();
  app.innerHTML = h;
  // HUD chain: Lessons, Backpack and Project each sit 8 px right of the previous button
  const lb = $('lessonsBtn').getBoundingClientRect(); $('bpBtn').style.left = (lb.right + 8) + 'px';
  if ($('buildBtn')) { const bb = $('bpBtn').getBoundingClientRect(); $('buildBtn').style.left = (bb.right + 8) + 'px'; }
  drawMini($('minicv'));
  // popovers on desktop: the account menu under the avatar, the card next to Enzo
  const pop = document.querySelector('.pop');
  if (pop && wide()) {
    if (pop.classList.contains('acc')) { const r = $('acct').getBoundingClientRect(), top = Math.round(r.bottom + 8); pop.style.left = Math.round(r.left) + 'px'; pop.style.top = top + 'px'; pop.style.maxHeight = (innerHeight - top - 12) + 'px'; }
    else { pop.style.left = Math.round(innerWidth / 2 + 90) + 'px'; pop.style.top = Math.round(Math.max(12, innerHeight / 2 - 140)) + 'px'; pop.style.maxHeight = (innerHeight - 24) + 'px'; }
  }
  // phones: the visibility switch is at the end of the Project tab; show it in the visible-on state
  if (STATE === 'visible-on' && !wide() && document.querySelector('.cat-b')) { const b = document.querySelector('.cat-b'); b.scrollTop = b.scrollHeight; }
  const npc = document.querySelector('canvas.npc');
  if (npc) { const c = npc.getContext('2d'); c.imageSmoothingEnabled = false; c.drawImage(WORLD.spr(OTHER.look, 'down', 'i', 'stand', false), 0, 0, 60, 92); }
}
document.addEventListener('click', e => {
  const el = e.target.closest('[data-act]'); if (!el) return;
  const a = el.dataset.act, go = p => { const u = new URLSearchParams(location.search); for (const [k, v] of Object.entries(p)) v == null ? u.delete(k) : u.set(k, v); location.search = u.toString(); };
  if (el.tagName === 'A') return;
  e.preventDefault();
  if (a === 'open') go({ screen: 'build', state: 'linked' });
  else if (a === 'close') go({ screen: 'world', state: null });
  else if (a === 'account') go({ screen: 'profile', n: '1' });
  else if (a === 'tab') go({ screen: 'build', state: { project: 'linked', workshop: 'workshop-list', oncall: 'oncall-list' }[el.dataset.id] });
  else if (a === 'unlink') go({ state: 'unlink-confirm' });
  else if (a === 'cancel') go({ state: TAB === 'workshop' ? 'workshop-list' : 'linked' });
  else if (a === 'unlink-yes') go({ state: 'none' });
  else if (a === 'vis') go({ state: STATE === 'visible-on' ? 'linked' : 'visible-on' });
  else if (a === 'check') go({ state: 'checking' });
  else if (a === 'link') go({ state: 'linking' });
  else if (a === 'ex') go({ state: 'workshop-download' });
  else if (a === 'download') go({ state: 'workshop-downloading' });
  else if (a === 'run') go({ state: 'run-pass' });
  else if (a === 'mark') go({ state: 'workshop-done' });
  else if (a === 'goproject') go({ screen: 'build', state: 'none' });
  else if (a === 'give') go({ state: 'oncall-none-left' });
  else if (a === 'drawer') { const ide = document.querySelector('.ide'); const id = el.dataset.id; if (!id || ide.dataset.open === id) delete ide.dataset.open; else ide.dataset.open = id; document.querySelectorAll('.tg').forEach(t => t.setAttribute('aria-pressed', String(t.dataset.id === ide.dataset.open))); }
});
addEventListener('keydown', e => {
  if (e.key === 'Escape' && SCREEN !== 'world') location.search = new URLSearchParams({ screen: 'world', ...(EN ? { lang: 'en' } : {}) }).toString();
  if ((e.key === 'p' || e.key === 'P') && SCREEN === 'world' && !GUEST && !e.target.closest('input')) location.search = 'screen=build&state=linked' + (EN ? '&lang=en' : '');
});

/* ---------------- self-checks (one "build-check" line per page) ---------------- */
function selfCheck() {
  const keysPt = Object.keys(T), keysEn = Object.keys(T_EN);
  const noEn = keysPt.filter(k => !(k in T_EN)), noPt = keysEn.filter(k => !(k in T));
  const vw = innerWidth, vh = innerHeight, off = [], small = [], clipped = [], raw = [];
  const vis = el => { const r = el.getBoundingClientRect(); return r.width && r.height && getComputedStyle(el).visibility !== 'hidden'; };
  // panels and HUD inside the viewport (the sheet is a long document: only sideways)
  for (const sel of ['.cat', '.ide', '.cfm', '.pop', '#status', '#mini', '#gest', '#chatBtn', '#lessonsBtn', '#bpBtn', '#buildBtn', '#acct', '.ide-bar', '.ide-f', '.tabs']) {
    for (const el of document.querySelectorAll(sel)) { if (!vis(el)) continue; const r = el.getBoundingClientRect(); if (r.left < -0.5 || r.right > vw + 0.5 || (!SHEET && (r.top < -0.5 || r.bottom > vh + 0.5))) off.push(sel); }
  }
  // the HUD Project button must not touch the minimap
  const bb = $('buildBtn'), mm = $('mini'); let hudTouch = 'none';
  if (bb && mm) { const a = bb.getBoundingClientRect(), b = mm.getBoundingClientRect(); if (a.right + 4 > b.left && a.top < b.bottom) hudTouch = 'buildBtn-mini'; }
  if (!wide()) {
    for (const el of document.querySelectorAll('button,a,[role=tab],[role=switch],input')) {
      if (!vis(el) || el.closest('[hidden]') || el.closest('.doc')) continue;
      // controls under an open drawer / dialog are covered, not tappable: measure only what is on top
      const r = el.getBoundingClientRect(), cx = r.left + r.width / 2, cy = r.top + r.height / 2;
      const top = document.elementFromPoint(Math.min(vw - 1, Math.max(0, cx)), Math.min(vh - 1, Math.max(0, cy)));
      if (!top || !(el === top || el.contains(top))) continue;
      if (r.width < 44 - 0.5 || r.height < 44 - 0.5) small.push((el.id || el.className || el.tagName).toString().split(' ')[0] + ':' + Math.round(r.width) + 'x' + Math.round(r.height));
    }
  }
  // clipped text: any element whose content is wider than its box, unless it scrolls or ellipsis is intended
  for (const el of document.querySelectorAll('#app *')) {
    if (!vis(el) || el.tagName === 'svg' || el.closest('svg') || el.tagName === 'CANVAS' || el.tagName === 'INPUT') continue;
    const cs = getComputedStyle(el);
    if (cs.overflowX === 'auto' || cs.overflowX === 'scroll' || cs.textOverflow === 'ellipsis') continue;
    if (el.scrollWidth > el.clientWidth + 1 && el.clientWidth > 0 && (cs.overflowX === 'hidden' || cs.overflowX === 'clip' || el.scrollWidth > el.getBoundingClientRect().width + 1) && el.textContent.trim())
      clipped.push((el.className && el.className.baseVal === undefined ? el.className : el.tagName).toString().split(' ')[0] + ':' + el.scrollWidth + '>' + el.clientWidth);
  }
  // raw key ids on screen (text nodes or attributes equal to a key name)
  const keySet = new Set(keysPt);
  const walker = document.createTreeWalker($('app'), NodeFilter.SHOW_TEXT);
  for (let n = walker.nextNode(); n; n = walker.nextNode()) { const t = n.textContent.trim(); if (keySet.has(t) || /\b(build|workshop|oncall|insignia|profile-build|hud)-[a-z]+(-[a-z]+)*\b/.test(t) && !/lambdaria-incident/.test(t)) raw.push(t.slice(0, 30)); }
  for (const el of document.querySelectorAll('[aria-label],[placeholder],[title]')) for (const at of ['aria-label', 'placeholder', 'title']) { const v = el.getAttribute(at); if (v && keySet.has(v)) raw.push(at + ':' + v); }
  // the panel fits the viewport or scrolls inside
  let fit = 'ok';
  for (const el of document.querySelectorAll('.cat,.ide,.cfm,.pop')) { const r = el.getBoundingClientRect(); if (r.bottom > vh + 0.5 && getComputedStyle(el).overflowY === 'visible') fit = 'overflow'; }
  const hscroll = document.documentElement.scrollWidth > vw;
  const msg = `build-check screen=${SCREEN} state=${STATE} keys pt=${keysPt.length} en=${keysEn.length} noEn=${noEn.join(',') || 'none'} noPt=${noPt.join(',') || 'none'} usedMissing=${[...MISSING].join(',') || 'none'} used=${USED.size} hscroll=${hscroll} offscreen=${[...new Set(off)].join(',') || 'none'} hudTouch=${hudTouch} small=${small.join(',') || 'none'} clipped=${clipped.join(',') || 'none'} rawKeys=${raw.join('|') || 'none'} fit=${fit} errors=${ERRORS.length}`;
  console.log(msg); document.body.dataset.check = msg; return msg;
}

/* ---------------- design sheet: insignias (fixed English captions: a design document, not a game screen) ---------------- */
function sheet() {
  document.body.className = 'sheet';
  $('cv').style.display = 'none';
  const cell = (inner, cap) => `<div class="icell"><div class="irow2">${inner}</div><span class="dcap">${cap}</span></div>`;
  let h = `<main class="doc"><h1>M4.5 · build mode · insignia sheet</h1><p>One family drawn by code: a 16×16 plaque with two hanging tails, the track colour band on top, a 7×7 stage glyph and the stage number. Light from the top left (lit top row and left column, dark bottom row and right column, glyph shadow down-right). Whole-number scales only: 2× in the game panels, 1× for compact lists. Unearned = one dark grey silhouette.</p>`;
  for (const track of ['rust', 'python']) {
    h += `<h2>${TRACKS[track].name} stages 0–8 · earned 2× / 1× · unearned 2× / 1×</h2><div class="row">`;
    STAGES.forEach((s, n) => { h += cell(stageInsignia(track, n, true, 2) + stageInsignia(track, n, true, 1) + stageInsignia(track, n, false, 2) + stageInsignia(track, n, false, 1), `${n} · ${s.glyph}`); });
    h += `</div>`;
  }
  h += `<h2>Portfolio (24×24 gold frame, star) · incident (hazard band, beacon, check) · earned / unearned at 2× and 1×; 4× for detail</h2><div class="row">` +
    cell(portfolioInsignia('rust', true, 2) + portfolioInsignia('rust', true, 1) + portfolioInsignia('rust', false, 2) + portfolioInsignia('rust', false, 1), 'portfolio · rust') +
    cell(portfolioInsignia('python', true, 2) + portfolioInsignia('python', false, 2), 'portfolio · python') +
    cell(incidentInsignia(true, 2) + incidentInsignia(true, 1) + incidentInsignia(false, 2) + incidentInsignia(false, 1), 'incident') +
    cell(stageInsignia('rust', 3, true, 4) + portfolioInsignia('rust', true, 4) + incidentInsignia(true, 4), '4× detail: stage 3 · portfolio · incident') + `</div>`;
  h += `<h2>HUD icon (12×12 mallet over a code bracket) at 1× / 2× / 4×, and the HUD button desktop / phone</h2><div class="row" style="align-items:center">` +
    cell(hammerIcon(1) + hammerIcon(2) + hammerIcon(4), 'hud icon') +
    `<div class="icell"><div class="irow2"><span class="wide" style="display:inline-block">${buildButton(false, false)}</span>${buildButton(false, false)}</div><span class="dcap">Project button · desktop (label + P) · phone (icon only)</span></div></div>`;
  h += `<h2>Track bands (own colours, not logo palettes)</h2><div class="row">` + Object.entries(TRACKS).map(([k, t]) => `<div class="icell"><div class="irow2">${trackChip(k)}</div><span class="dcap">${k} · ${t.band.light} · ${t.band.base} · ${t.band.dark}</span></div>`).join('') + `</div>`;
  h += `<h2>Stage state markers (icon + text, never colour alone)</h2><div class="row"><div class="icell" style="background:#18141f"><div class="irow2">${['passed', 'failed', 'none', 'waiting'].map(stMark).join('')}</div></div></div>`;
  $('app').innerHTML = h + '</main>';
}

/* ---------------- boot ---------------- */
function boot() {
  if (SHEET) { sheet(); setTimeout(selfCheck, 300); return; }
  drawWorld();
  render();
  setTimeout(selfCheck, 400);
}
addEventListener('resize', () => { if (!SHEET) { drawWorld(); render(); } });
boot();
