const Q = new URLSearchParams(location.search);
const SCREEN = Q.get('screen') || 'plaza', MODE = Q.get('mode') || 'light', LANG = Q.get('lang') || 'pt';
const PHONE = innerWidth < 700;
const t = (k, v = {}) => ((TX[k] || FTL[k]) ? (TX[k] || FTL[k])[LANG === 'en' ? 1 : 0] : '??' + k).replace(/\{(\w+)\}/g, (_, x) => v[x]);
const I = (n, c = '') => `<i data-i="${n}" class="${c}"></i>`;
const B = (label, o = {}) => `<button class="btn ${o.cls || ''}" ${o.style ? `style="${o.style}"` : ''} ${o.aria ? `aria-label="${o.aria}"` : ''}>${o.icon ? I(o.icon) : ''}${label}</button>`;
const X = () => B('', { cls: 'icon', icon: 'close', aria: t('dialog-close') });
let NAME = 'Enzo';

const tabs = (keys, on, v = {}) => `<div class="tabs">${keys.map((k, i) => `<button class="${i === on ? 'on' : ''}">${t(k, v)}</button>`).join('')}</div>`;
const dlg = (w, head, body, cls = '') => `<div class="scrim"></div><div class="panel dlg ${cls}" style="--w:${w}px" role="dialog">${head}<div class="body">${body}</div></div>`;
const head = (title, icon, extra = '') => `<div class="head"><div class="t h1 grow">${icon ? I(icon) : ''}${title}</div>${extra}${X()}</div>`;

function minimap(w, h) {
  return `<div class="mm" style="width:${w + 4}px;height:${h + 4}px"><canvas width="${w}" height="${h}" data-map></canvas></div>`;
}
function mapPanel(w, h, style) {
  return `<div class="panel a" style="${style};padding:10px">${minimap(w, h)}
  <div class="line between" style="margin-top:6px"><span class="t" style="font-size:13px;white-space:nowrap">${t('minimap-plaza')}</span>
  <button class="btn sm" style="min-height:${PHONE ? 44 : 28}px;padding:2px 6px;font-size:12px">${t('minimap-expand')}</button></div></div>`;
}
const placePanel = () => `<span class="t h3">${t('minimap-plaza')}</span> <span class="muted small" style="white-space:nowrap">${t('hud-here', { n: 12 })}</span>`;

function hud(opts = {}) {
  if (!PHONE) return `
  <div class="panel a" style="left:6px;top:4px;height:52px;display:flex;align-items:center;gap:10px">${placePanel()}</div>
  <div class="av a" style="left:6px;top:64px">D</div>
  <div class="a line" style="left:60px;top:64px;flex-wrap:nowrap">${B(t('hud-lessons'), { icon: 'book' })}${B(t('hud-backpack'), { icon: 'pack' })}${B(t('hud-build'), { icon: 'hammer' })}</div>
  ${mapPanel(188, 142, 'right:4px;top:4px;width:212px')}
  <div class="a gest" style="right:8px;bottom:8px">${B(t('gesture-wave'), { icon: 'wave', style: 'min-height:56px' })}${B(t('gesture-dance'), { icon: 'dance', style: 'min-height:56px' })}</div>`;
  return `
  <div class="panel a" style="left:6px;top:4px;right:60px;height:48px;display:flex;align-items:center;gap:8px;padding:4px 12px">${placePanel()}</div>
  <div class="a" style="right:6px;top:6px">${B('', { cls: 'icon', icon: 'map', aria: t(opts.map ? 'minimap-hide' : 'minimap-show') })}</div>
  <div class="a" style="left:6px;right:6px;top:58px;display:grid;grid-template-columns:46px 1fr 1fr 1fr;gap:6px;align-items:stretch">
    <div class="av" style="height:auto">D</div>${['hud-lessons:book', 'hud-backpack:pack', 'hud-build:hammer'].map(s => { const [k, i] = s.split(':'); return B(t(k), { cls: 'stack', icon: i }); }).join('')}</div>
  ${opts.map ? mapPanel(188, 142, 'right:6px;top:122px;width:212px') : ''}`;
}

function chat(state) {
  const msgs = [['Dev', 1, 'ex-l1'], ['Gabi', 2, 'ex-l2'], ['Duda', 3, 'ex-l3'], ['Caio', 4, 'ex-l4']];
  const field = state === 'locked'
    ? `<div class="line between small">${I('lock')}<span style="flex:1">${t('chat-new-account-both')}</span>${B(t('chat-new-account-study'), { cls: 'pri' })}</div>`
    : `<div class="line between"><div class="field ${state === 'focus' ? 'is-focus' : ''}" style="flex:1">${t(state === 'focus' ? 'chat-placeholder-desktop-focused' : PHONE ? 'chat-placeholder' : 'chat-placeholder-desktop')}</div>${B('', { cls: 'icon pri', icon: 'send', aria: t('chat-send') })}</div>`;
  const pos = PHONE ? 'left:4px;right:4px;bottom:4px;height:360px' : 'left:6px;bottom:6px;width:358px;height:320px';
  return `<div class="panel a" style="${pos};display:flex;flex-direction:column">
    <div class="line between"><span class="t h3">${I('chat')}${t('chat-title')}</span><span class="line" style="flex-wrap:nowrap"><span class="chip">${LANG.toUpperCase()}</span>${B('', { cls: 'icon', icon: 'down', aria: t('chat-collapse') })}</span></div>
    <div class="stack" style="gap:6px;flex:1;margin-top:8px;min-height:0;overflow:hidden">${msgs.map(([n, c, k]) => `<div class="msg"><b style="color:var(--name-${c})">${n}</b>${t(k)}</div>`).join('')}</div>
    <div class="sep"></div>${field}</div>`;
}

function card() {
  const pos = PHONE ? 'left:4px;right:4px;bottom:4px' : 'right:8px;top:222px;width:300px';
  return `<div class="panel a" style="${pos}">
  <div class="line" style="flex-wrap:nowrap;align-items:flex-start;gap:12px"><div class="who"></div><div style="flex:1"><div class="t h2">${NAME}</div><div class="muted">${t('card-where', { place: t('minimap-plaza') })}</div></div>${X()}</div>
  <div class="sep"></div>
  <div class="t" style="font-size:15px">${t('card-workshop', { n: 4 })}</div>
  <div class="ins" style="margin:8px 0">${['star', 'bolt', 'bell', 'trophy'].map(n => `<i>${I(n)}</i>`).join('')}</div>
  <div class="small">${t('profile-build-xp-short', { xp: 400 })} · <span class="link">enzo-rs/tickets-rust</span> ${I('external', 'sm')}</div>
  <div class="sep"></div>
  ${B(t('card-wave', { name: NAME }), { cls: 'pri block', icon: 'wave' })}
  <div class="g3" style="margin-top:6px">${B(t('card-mute'), { cls: 'stack', icon: 'mute' })}${B(t('card-block'), { cls: 'stack', icon: 'block' })}${B(t('card-report'), { cls: 'stack danger', icon: 'flag' })}</div></div>`;
}

const TABKEYS = ['profile-tab-you', 'profile-tab-look', 'profile-tab-safety', 'profile-tab-data'];
function profile(tab) {
  const h = `<div class="head"><div class="av" style="width:56px;height:56px;font-size:24px">D</div><div class="grow"><div class="t h1">Dev</div><div class="muted small">${t('account-via-github', { login: 'lia-dev' })}</div></div>${X()}</div>${tabs(TABKEYS, tab)}`;
  const person = (n, k) => `<div class="line between"><span>${n}</span>${B(t(k))}</div>`;
  const bodies = [
    `<div class="cols"><div><div class="t h3">${t('profile-path')}</div><div style="margin-top:8px">${t('profile-path-line', { track: 'Rust', a: 3, b: 8 })}</div><div class="bar-x" style="margin:8px 0"><i style="width:38%"></i></div>
      <div class="sep"></div><div class="t h3">${I('hammer')}${t('hud-build')}</div><div style="margin-top:8px">${t('profile-workshop-line', { xp: 950, n: 11 })}</div><div class="small" style="margin-top:6px"><span class="link">lia-dev/tickets-rust</span> ${I('external', 'sm')}</div>
      <div class="ins" style="margin-top:10px">${['star','star','star','bolt','bell','search','hourglass','trophy','star','bolt','coffee'].map(n => `<i>${I(n)}</i>`).join('')}</div></div>
      <div><div class="t h3">${I('mute')}${t('profile-muted')}</div><div class="stack" style="margin-top:8px">${person('Gabi', 'account-undo-mute')}${person('Caio', 'account-undo-mute')}</div></div></div>`,
    `<div class="cols"><div><div class="t h3">${t('theme-title')}</div><div class="radio" role="radiogroup" style="margin-top:8px;grid-template-columns:1fr">${B(t('theme-auto'), { cls: 'pri', icon: 'check' })}${B(t('theme-light'), { icon: 'sun' })}${B(t('theme-night'), { icon: 'moon' })}</div><div class="muted small" style="margin-top:8px">${t('theme-hint')}</div></div>
      <div class="dash">${I('brush')}<div>${t('look-slot')}</div></div></div>`,
    `<div class="t h3">${I('block')}${t('profile-blocked')}</div><div class="stack" style="margin-top:8px;max-width:420px">${person('Rafa', 'account-undo-block')}</div><div class="muted small" style="margin-top:8px">${t('profile-blocked-note')}</div><div class="sep"></div>${B(t('account-sign-out'), { icon: 'sign_out', cls: 'wide-ph' })}`,
    `<div class="stack" style="gap:12px;align-items:flex-start">${B(t('account-export'), { icon: 'download', cls: 'wide-ph' })}<div class="muted small">${t('account-export-hint')}</div>
      <div class="line" style="gap:16px"><span class="link">${t('link-privacy')}</span><span class="link">${t('link-terms')}</span></div><div class="sep" style="align-self:stretch"></div>
      ${B(t('account-delete'), { icon: 'trash', cls: 'danger wide-ph' })}</div>`,
  ];
  return dlg(700, h, `<div style="min-height:${PHONE ? 0 : 380}px">${bodies[tab]}</div>`);
}

function lessons() {
  const isl = (n, k, st) => `<button class="opt ${st === 'now' ? 'sel' : ''}" ${st === 'lock' ? 'style="color:var(--muted)"' : ''}><span class="k">${n}</span><span style="flex:1">${t(k)}</span>${st === 'done' ? `<span class="chip ok">${t('island-cleared')}</span>` : st === 'lock' ? I('lock') : ''}</button>`;
  const master = (name, chip, body, cls = '') => `<div class="card ${cls}"><div class="line between" style="flex-wrap:wrap"><span class="t h3">${t(name)}</span>${chip}</div>${body}</div>`;
  return dlg(820, head(t('catalog-title', { track: 'Rust' }), 'book', `<span class="chip hide-ph">${t('catalog-count', { a: 3, b: 8 })}</span>`),
    `<div class="muted" style="margin:6px 0 0">${t('catalog-now', { name: t('ex-island'), n: 3 })}</div>${tabs(['catalog-tab-core', 'catalog-your-track', 'catalog-tracks'], 1)}
    <div class="cols" style="--c:250px 1fr"><div class="stack hide-ph" style="gap:6px">${isl(1,'ex-i1','done')}${isl(2,'ex-i2','done')}${isl(3,'ex-island','now')}${isl(4,'ex-i4','lock')}${isl(5,'ex-i5','lock')}</div>
    <div class="stack" style="gap:10px">${PHONE ? isl(3, 'ex-island', 'now') : ''}
    ${master('ex-master1', `<span class="chip ok">${t('master-done')}</span>`, `<div class="muted small">${t('ex-m1')}</div><div class="line" style="margin-top:10px">${B(t('review-start'), { cls: 'wide-ph' })}</div>`)}
    ${master('ex-master', `<span class="chip">${t('master-progress', { done: 2, total: 5 })}</span>`, `<div class="muted small">${t('ex-m2')}</div><div class="line" style="margin-top:10px">${B(t('master-continue'), { cls: 'pri wide-ph' })}</div>`, 'sel')}
    ${master('ex-master3', '', `<div class="muted small">${t('ex-m3')}</div><div class="line" style="margin-top:10px">${B(t('battle-start'), { cls: 'wide-ph' })}</div>`)}
    ${master('ex-boss', `<span class="chip off wrap">${I('lock', 'sm')}${t('boss-missing-masters', { count: 2 })}</span>`, '')}</div></div>`);
}

function question() {
  return dlg(860, `<div class="head" style="align-items:flex-start"><div class="who" ${PHONE ? 'style="zoom:.8"' : ''}></div><div class="grow"><div class="t h2">${t('ex-master')}</div><span class="chip" style="margin-top:6px">${t('quiz-question-of', { i: 3, n: 5 })}</span></div>${X()}</div>`,
    `<div style="margin:12px 0;font-size:16px;line-height:1.45">${t('ex-q')}</div>
    <div class="code">let mut livro = String::from("Rust");
let a = &amp;livro;
let b = &amp;mut livro;
println!("{a}");</div>
    <div class="stack" style="margin-top:14px">${['a','b','c','d'].map((l, i) => `<button class="opt ${i === 1 ? 'sel' : ''}"><span class="k">${l.toUpperCase()}</span>${t('ex-' + l)}</button>`).join('')}</div>
    <div class="line" style="margin-top:14px;justify-content:space-between"><span class="muted small" style="flex:1;min-width:200px">${t('quiz-foot')}</span>${B(t('quiz-answer'), { cls: 'pri wide-ph' })}</div>`);
}

function oncall() {
  const call = (icon, name, chip, desc, foot) => `<div class="card"><div class="line between" style="flex-wrap:wrap"><span class="t h3">${I(icon)}${t(name)}</span>${chip}</div><div class="muted small" style="margin-top:4px">${t(desc)}</div><div class="line" style="margin-top:8px">${foot}</div></div>`;
  return dlg(820, head(t('build-title'), 'hammer'), `${tabs(['build-tab-project', 'build-tab-workshop', 'build-tab-oncall'], 2)}
    <div class="line between" style="flex-wrap:wrap"><div style="flex:1;min-width:240px">${t('oncall-intro')}</div>${B(t('oncall-give-me'), { cls: 'pri wide-ph', icon: 'bell' })}</div>
    <div class="stack" style="margin-top:14px;gap:10px">
    ${call('hourglass', 'ex-c1', `<span class="chip ok">${I('check', 'sm')}${t('oncall-state-closed')}</span>`, 'ex-c1d', `<span class="link small">issue #12</span>${I('external', 'sm')}`)}
    ${call('bolt', 'ex-c2', `<span class="chip warn wrap">${I('warn', 'sm')}${t('oncall-state-open')}</span>`, 'ex-c2d', B(t('oncall-view-issue', { n: 15 }), { icon: 'external' }))}
    ${call('search', 'ex-c3', `<span class="chip">${t('oncall-state-offered')}</span>`, 'ex-c3d', B(t('oncall-open-issue'), { cls: 'pri wide-ph', icon: 'external' }))}</div>`);
}

function backpack(tab) {
  const tech = (n, m, extra = '') => `<div class="card"><div class="line between"><div><div class="t h3">${t(n)}</div><div class="muted small">${t('backpack-master', { master: t(m) })}</div></div>${extra}</div></div>`;
  const body = tab === 0
    ? `<div class="muted small" style="margin-bottom:8px">${t('backpack-count', { n: 3 })}</div><div class="cols" style="gap:10px">${tech('ex-t1', 'ex-master')}${tech('ex-t2', 'ex-master1')}${tech('ex-t3', 'ex-master3')}</div>`
    : `<div class="muted small" style="margin-bottom:10px">${t('reviews-intro')}</div><div class="stack" style="gap:10px">${tech('ex-t2', 'ex-master1', `<span class="line" style="justify-content:flex-end"><span class="chip">${t('review-due-today')}</span>${B(t('review-start'), { cls: 'pri' })}</span>`)}${tech('ex-t1', 'ex-master', `<span class="line" style="justify-content:flex-end"><span class="chip warn">${t('review-late', { n: 2 })}</span>${B(t('review-start'))}</span>`)}</div>`;
  return dlg(720, head(t('backpack-title'), 'pack'), tabs(['backpack-tab-techniques', 'backpack-tab-reviews'], tab, { n: 2 }) + `<div style="min-height:${PHONE ? 0 : 260}px">${body}</div>`);
}

function bigMap() {
  // whole plaza, biggest whole number of px per tile that fits
  const k = PHONE ? Math.floor((innerWidth - 48) / 40) : 12, side = 40 * k;
  return dlg(700, head(t('place-map-title'), 'map'), `<div style="margin:12px auto 0;width:${side + 4}px">${minimap(side, side).replace('data-map', `data-map="${k}"`)}</div>
    <div class="line" style="margin-top:10px;gap:20px"><span class="line"><i style="width:11px;height:11px;background:#f0b85a;border:2px solid #fff;outline:1px solid #0b101b"></i>${t('map-you')}</span><span class="line"><i style="width:10px;height:10px;background:var(--teal);border:2px solid #0b101b"></i>${t('map-others')}</span><span class="line"><i style="width:8px;height:12px;background:#5ad8f0;border:2px solid #1d1a24"></i>${t('map-doors')}</span></div>`);
}

function menu() {
  const pos = PHONE ? 'left:60px;bottom:250px' : 'left:240px;bottom:210px';
  return hud() + chat('idle') + `<div class="panel a menu" style="${pos}" role="menu">${B(t('action-mute', { name: 'Caio' }), { icon: 'mute' })}${B(t('action-block', { name: 'Caio' }), { icon: 'block' })}${B(t('action-report-message'), { icon: 'flag', cls: 'danger' })}</div>`;
}
function report() {
  return dlg(480, head(t('report-title-message'), 'flag'), `<div class="card" style="margin-top:12px"><div class="msg"><b style="color:var(--name-4)">Caio</b>${t('ex-l4')}</div></div>
    <div class="muted small" style="margin:6px 0 12px">${t('report-context-note')}</div>
    <div class="small" style="margin-bottom:6px">${t('report-details')}</div><div class="field" style="min-height:72px;align-items:flex-start;padding-top:10px">${t('report-details-hint')}</div>
    <div class="check"><i class="box"></i>${t('report-also-mute', { name: 'Caio' })}</div>
    <div class="line" style="justify-content:flex-end;margin-top:8px">${B(t('dialog-cancel'))}${B(t('report-send'), { cls: 'pri' })}</div>`, 'small');
}
function del() {
  return dlg(480, head(t('delete-title'), 'warn'), `<p style="margin:12px 0 4px">${t('delete-lead')}</p><ul style="margin:0 0 8px;padding-left:18px">${['account', 'profile', 'consent', 'lists', 'messages'].map(k => `<li>${t('delete-item-' + k)}</li>`).join('')}</ul><p style="color:var(--danger);font-weight:700">${t('delete-cannot-undo')}</p><p class="muted small" style="margin:0 0 8px">${t('delete-backups')}</p>
    <div class="check"><i class="box"></i><span style="flex:1">${t('delete-confirm')}</span></div>
    <div class="line" style="justify-content:flex-end;margin-top:8px">${B(t('dialog-cancel'))}<button class="btn danger is-off" disabled>${I('trash')}${t('account-delete')}</button></div>`, 'small');
}

const SCREENS = {
  plaza: () => hud() + (PHONE ? `<div class="a gest" style="right:6px;bottom:6px">${B(t('gesture-wave'), { icon: 'wave' })}${B(t('gesture-dance'), { icon: 'dance' })}</div>` + `<div class="a" style="left:6px;bottom:6px">${B(t('chat-button'), { icon: 'chat' })}</div>` : chat('locked')),
  chat: () => hud() + chat('focus'), locked: () => hud() + chat('locked'),
  minimap: () => hud({ map: true }), bigmap: () => hud() + bigMap(),
  card: () => hud() + card(),
  'profile-you': () => hud() + profile(0), 'profile-look': () => hud() + profile(1), 'profile-safety': () => hud() + profile(2), 'profile-data': () => hud() + profile(3),
  lessons: () => hud() + lessons(), question: () => hud() + question(), oncall: () => hud() + oncall(),
  backpack: () => hud() + backpack(0), reviews: () => hud() + backpack(1),
  menu, report: () => hud() + report(), delete: () => hud() + del(),
};

