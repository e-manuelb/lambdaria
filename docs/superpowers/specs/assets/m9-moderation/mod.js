// M9 moderation screens, on top of the M4.6 helpers (base/telas.js).
Object.assign(TX, MTX);
const sheet = (w, title, icon, body, foot = '', cls = '') => `<div class="scrim"></div><div class="panel dlg ${cls}" style="--w:${w}px" role="dialog">${head(title, icon)}<div class="body" style="margin-top:8px">${body}</div>${foot ? `<div class="foot">${foot}</div>` : ''}</div>`;
const over = (...a) => hud() + sheet(...a);
const page = inner => `<div class="page"><div class="panel card-in" role="dialog">${inner}</div></div>`;
const END = () => LANG === 'en' ? 'Dec 29, 2:30 PM' : '29/12 às 14:30';
const D = d => LANG === 'en' ? 'Dec ' + d : d + '/12';
const opt = (label, on) => `<button class="opt ${on ? 'on' : ''}" role="radio" aria-checked="${!!on}"><i class="radio-dot"></i><span style="flex:1;text-align:left">${label}</span></button>`;
const CATS = ['harassment', 'hate', 'sexual', 'child-safety', 'personal-info', 'spam', 'name', 'other'];
const cats = on => `<div class="t h3" style="margin:8px 0 6px">${t('mod-cat-title')}</div><div class="cats" role="radiogroup">${CATS.map(c => opt(t('mod-cat-' + c), c === on)).join('')}</div>`;
const area = (label, text, n, max, hint) => `<div class="small" style="margin:10px 0 6px">${label}</div><div class="field ta" style="${text ? '' : 'color:var(--muted)'}">${text || hint || ''}</div>${max ? `<div class="count">${n}/${max}</div>` : ''}`;
const off = label => `<button class="btn pri is-off" disabled>${label}</button>`;
const cancel = () => B(t('dialog-cancel'));

function reportDlg(kind, cat) {
  const msg = kind === 'message';
  return over(560, msg ? t('report-title-message') : t('report-title-player', { name: t('ex-long-name') }), 'flag',
    `${msg ? `<div class="card"><div class="msg"><b style="color:var(--name-4)">${t('ex-long-name')}</b>${t('ex-msg200')}</div></div>` : ''}
    <div class="muted small" style="margin-top:6px">${t(msg ? 'report-context-note' : 'mod-note-player')}</div>${cats(cat)}
    ${area(t('report-details'), '', 0, 0, t('report-details-hint'))}
    <div class="check"><i class="box"></i>${t('report-also-mute', { name: t('ex-long-name') })}</div>
    ${cat ? '' : `<div class="muted small">${t('mod-report-needs-category')}</div>`}`,
    (cat === 'child-safety' ? `<div class="card err" style="flex:1 0 100%" role="alert"><div class="line" style="flex-wrap:nowrap">${I('warn')}<span>${t('mod-child-emergency')}</span></div></div>` : '') + cancel() + (cat ? B(t('report-send'), { cls: 'pri' }) : off(t('report-send'))));
}

const facts = () => `<dl class="kv"><dt>${t('sanction-rule')}</dt><dd>${t('mod-cat-harassment')}</dd><dt>${t('sanction-ends')}</dt><dd><b>${END()}</b><div class="muted small">${t('sanction-local-time')}</div></dd></dl>
  <div class="small muted" style="margin-top:8px">${t('sanction-message')}</div><div class="card" style="margin-top:4px">${t('ex-mod-msg')}</div>
  <p class="small" style="margin:10px 0 0">${t('sanction-person')} <span class="link">${t('sanction-terms')}</span></p>`;
const appealState = s => s === 'sent' ? `<div class="card" style="margin-top:10px"><div class="line" style="flex-wrap:nowrap">${I('hourglass')}<span>${t('appeal-sent', { date: D(22) })}</span></div></div>`
  : s === 'kept' ? `<div class="card" style="margin-top:10px"><div class="line" style="flex-wrap:nowrap">${I('info')}<span>${t('appeal-kept')}</span></div></div>` : '';
function mutedChat() {
  const msgs = [['Dev', 1, 'ex-l1'], ['Gabi', 2, 'ex-l2'], ['Duda', 3, 'ex-l3']];
  const pos = PHONE ? 'left:4px;right:4px;bottom:4px;height:360px' : 'left:6px;bottom:6px;width:358px;height:340px';
  return `<div class="panel a" style="${pos};display:flex;flex-direction:column">
    <div class="line between"><span class="t h3">${I('chat')}${t('chat-title')}</span><span class="line" style="flex-wrap:nowrap"><span class="chip">${LANG.toUpperCase()}</span>${B('', { cls: 'icon', icon: 'down', aria: t('chat-collapse') })}</span></div>
    <div class="stack" style="gap:6px;flex:1;margin-top:8px;min-height:0;overflow:hidden">${msgs.map(([n, c, k]) => `<div class="msg"><b style="color:var(--name-${c})">${n}</b>${t(k)}</div>`).join('')}</div>
    <div class="sep"></div><div class="line" style="flex-wrap:nowrap">${I('mute')}<span class="small" style="flex:1">${t('sanction-muted', { end: END() })}</span>${B(t('sanction-why'))}</div></div>`;
}
const whyDlg = s => over(460, t('sanction-mute-title'), 'mute', facts() + appealState(s), s ? B(t('dialog-close')) : B(t('dialog-close')) + B(t('sanction-appeal'), { cls: 'pri' }), 'small');
const banned = s => page(`<div class="t h1">${I('block')}${t('sanction-ban-title')}</div><p style="margin:8px 0 12px">${t('sanction-ban-lead')}</p>${facts()}${appealState(s)}
  <div class="stack" style="margin-top:14px">${s ? '' : B(t('sanction-appeal'), { cls: 'pri block' })}${B(t('sanction-guest'), { cls: 'block', icon: 'person' })}${B(t('account-export'), { cls: 'block', icon: 'download' })}${B(t('account-delete'), { cls: 'block danger', icon: 'trash' })}</div>`);
const appealDlg = () => sheet(460, t('appeal-title'), 'doc', `<p style="margin:0">${t('appeal-lead')}</p>${area(t('appeal-hint'), t('ex-appeal'), t('ex-appeal').length, 500)}`, cancel() + B(t('appeal-send'), { cls: 'pri' }), 'small');

const stateChip = s => ({ open: `<span class="chip">${I('hourglass', 'sm')}${t('my-reports-state-open')}</span>`, acted: `<span class="chip ok">${I('check', 'sm')}${t('my-reports-state-acted')}</span>`, 'not-acted': `<span class="chip">${I('info', 'sm')}${t('my-reports-state-not-acted')}</span>` })[s];
const myReports = empty => over(480, t('my-reports-title'), 'flag', empty ? `<div class="state">${I('flag')}<div>${t('my-reports-empty')}</div></div>`
  : `<div class="muted small">${t('my-reports-intro')}</div>${[['harassment', 21, 'open'], ['spam', 14, 'acted', 1], ['hate', 2, 'not-acted']].map(([c, d, s, n]) => `<div class="card" style="margin-top:8px"><div class="item"><span>${t('my-reports-item', { category: t('mod-cat-' + c), date: D(d) })}</span><span class="line">${n ? `<span class="chip">${t('my-reports-new-mark')}</span>` : ''}${stateChip(s)}</span></div></div>`).join('')}`, '', 'small');
const menuEntry = () => over(460, 'Dev', 'person', `<div class="muted small">${t('account-via-github', { login: 'lia-dev' })}</div>${tabs(TABKEYS, 0)}
  <div class="stack">${B(`${t('my-reports-open')} <span class="chip">${t('my-reports-new', { n: 1 })}</span>`, { cls: 'block', icon: 'flag', style: 'white-space:normal' })}${B(t('mod-open'), { cls: 'block', icon: 'shield' })}</div>`, '', 'small');

const MT = ['mod-tab-queue', 'mod-tab-history', 'mod-tab-team', 'mod-tab-appeals', 'mod-tab-questions'];
const panel = (tab, body, foot) => over(760, t('mod-title'), 'shield', tabs(MT, tab).replace('class="tabs"', 'class="tabs mtabs" style="margin-top:0"') + body, foot);
const REPORTS = () => [[41, 'child-safety', 22, 'Sala de estudo 12', 1], [37, 'harassment', 20, t('minimap-plaza')], [39, 'name', 21, t('minimap-plaza')], [40, 'none', 22, t('mod-room-other')]];
const queue = empty => panel(0, empty ? `<div class="state">${I('check')}<div>${t('mod-queue-empty')}</div>${B(t('mod-refresh'), { icon: 'again' })}</div>`
  : `<div class="item"><span class="muted small">${t('mod-queue-intro')}</span>${B(t('mod-refresh'), { icon: 'again' })}</div>${REPORTS().map(([n, c, d, room, urgent]) => `<div class="card" style="margin-top:8px"><div class="item"><div style="min-width:0"><div class="t h3">${t('mod-report-title', { n })}</div><div class="small">${t('mod-cat-' + c)}</div><div class="muted small">${D(d)} · ${room}</div></div><span class="line">${urgent ? `<span class="chip danger">${I('warn', 'sm')}${t('mod-urgent')}</span>` : ''}${B(t('mod-open-report'))}</span></div></div>`).join('')}<div style="margin-top:8px">${B(t('mod-queue-more'), { cls: 'block' })}</div>`);

const detailBody = () => `<dl class="kv"><dt>${t('mod-category')}</dt><dd>${t('mod-cat-harassment')}</dd><dt>${t('mod-when')}</dt><dd>${D(20)} · 18:42</dd><dt>${t('mod-room')}</dt><dd>${t('minimap-plaza')}</dd><dt>${t('mod-details')}</dt><dd>${t('ex-details')}</dd></dl>
  <div class="t h3" style="margin:12px 0 6px">${t('mod-context')}</div><div class="ctx"><div class="msg"><b style="color:var(--name-2)">Gabi</b>${t('ex-l2')}</div><div class="msg"><b style="color:var(--name-3)">Duda</b>${t('ex-l3')}</div><div class="msg hit">${I('flag', 'sm')} <b style="color:var(--name-4)">${t('ex-long-name')}</b>${t('ex-msg200')}</div></div>
  <div class="cols" style="margin-top:12px"><div><div class="t h3">${t('mod-reported')}</div><div>${t('ex-long-name')}</div><div class="muted small">${t('mod-account-age', { days: 12 })}</div><div class="small" style="margin-top:6px">${t('mod-past')}</div><div class="muted small">${t('mod-action-mute')} · ${t('mod-cat-spam')} · ${D(3)}–${D(4)}</div></div>
  <div><div class="t h3">${t('mod-reporter')}</div><div>Caio</div><div class="muted small">${t('mod-reporter-dismissed', { n: 0 })}</div></div></div>`;
const report1 = () => panel(0, `<div class="item" style="margin-bottom:8px"><span class="t h2">${t('mod-report-title', { n: 37 })}</span>${B(t('mod-back'), { icon: 'back' })}</div>${detailBody()}`, B(t('mod-hold'), { icon: 'lock' }) + B(t('mod-decide'), { cls: 'pri' }));

const pick = (items, on) => `<div class="chips" role="radiogroup">${items.map((x, i) => B(x, { cls: i === on ? 'pri' : '', icon: i === on ? 'check' : '' })).join('')}</div>`;
const decideBody = (act, note = '') => `${note}<div class="small" style="margin-bottom:6px">${t('mod-action')}</div>${pick(['dismiss', 'reset', 'mute', 'ban'].map(a => t('mod-action-' + a)), act)}
  ${act >= 2 ? `<div class="small" style="margin:12px 0 6px">${t('mod-length')}</div>${pick((act === 3 ? ['1d', '7d', '30d', '1y'] : ['1h', '24h', '7d']).map(l => t('mod-length-' + l)), 1)}
  <div class="small" style="margin:12px 0 6px">${t('mod-rule')}</div>${pick(CATS.map(c => t('mod-cat-' + c)), 0)}` : ''}
  ${act >= 1 ? `${area(t('mod-message'), t('ex-mod-msg'), t('ex-mod-msg').length, 300)}<div class="line small" style="flex-wrap:nowrap">${I('warn', 'sm')}<span>${t('mod-message-warning')}</span></div>` : ''}`;
const decide = (act, note) => over(640, t('mod-decision-title', { n: 37 }), 'shield', decideBody(act, note), cancel() + B(t('mod-review'), { cls: 'pri' }));
const banner = (icon, text) => `<div class="card err" role="alert" style="margin-bottom:10px"><div class="line" style="flex-wrap:nowrap">${I(icon)}<span>${text}</span></div></div>`;
const confirm = (title, lead, ok, cls = 'danger', extra = '') => over(440, title, 'warn', `<p style="margin:0;font-weight:700">${lead}</p>${extra}`, cancel() + B(ok, { cls }), 'small');

const hist = own => {
  const rows = [['mod-kind-banned', 'ex-long-name', 22, 7], ['mod-kind-viewed', 'ex-long-name', 22], ['mod-kind-muted', 'Rafa', 21, 24], ['mod-kind-dismissed', 'Enzo', 19], ['mod-kind-lifted', 'mod-deleted-account', 18]];
  return panel(1, `<div class="muted small">${t(own ? 'mod-history-own' : 'mod-history-intro')}</div>${rows.map(([k, who, d, end]) => { const name = TX[who] ? t(who) : who; return `<div class="card" style="margin-top:8px"><div class="item"><div style="min-width:0"><div><b>${own || k !== 'mod-kind-muted' ? t('mod-you') : 'Bia'}</b> · ${t(k, { name })}</div><div class="muted small">${D(d)}${end ? ` · ${t('mod-until', { end: D(end === 7 ? 29 : 22) })}` : ''}</div></div>${end ? B(t('mod-lift')) : ''}</div></div>`; }).join('')}`);
};
const histMore = () => panel(1, `<div class="muted small">${t('mod-history-intro')}</div>${[['mod-kind-held', 'ex-long-name', 22], ['mod-kind-released', 'Enzo', 21], ['mod-kind-appeal-kept', 'Rafa', 20], ['mod-kind-appeal-lifted', 'mod-deleted-account', 19, 'Bia'], ['mod-kind-added', 'Bia', 18], ['mod-kind-removed', 'ex-long-name', 17, 'mod-deleted-account'], ['mod-kind-name-reset', 'Enzo', 16]].map(([k, who, d, by = 'mod-you']) => { const n = x => TX[x] ? t(x) : x; return `<div class="card" style="margin-top:8px"><div><b>${n(by)}</b> · ${t(k, { name: n(who) })}</div><div class="muted small">${D(d)}</div></div>`; }).join('')}`);
const team = () => panel(2, `<div class="muted small">${t('mod-team-intro')}</div><div class="small" style="margin:10px 0 6px">${t('mod-team-login')}</div><div class="line" style="flex-wrap:nowrap"><div class="field" style="flex:1">bia-dev</div>${B(t('mod-team-find'), { cls: 'pri' })}</div>
  ${['Bia', t('ex-long-name')].map((n, i) => `<div class="card" style="margin-top:8px"><div class="item"><div><div class="t h3">${n}</div><div class="muted small">${t('mod-team-since', { date: D(10 + i) })}</div></div>${B(t('mod-team-remove'), { cls: 'danger' })}</div></div>`).join('')}`);
const appeals = empty => panel(3, empty ? `<div class="state">${I('check')}<div>${t('mod-appeals-empty')}</div></div>` : `<div class="muted small">${t('mod-appeals-intro')}</div><div class="card" style="margin-top:8px"><div class="t h3">${t('ex-long-name')}</div><div class="muted small">${t('mod-action-ban')} · ${t('mod-cat-harassment')} · ${D(22)}–${D(29)}</div>
  <div class="small muted" style="margin-top:8px">${t('sanction-message')}</div><div>${t('ex-mod-msg')}</div><div class="small muted" style="margin-top:8px">${t('appeal-yours')}</div><div>${t('ex-appeal')}</div>
  <div class="foot">${B(t('mod-appeal-report'))}${B(t('mod-appeal-keep'))}${B(t('mod-appeal-lift'), { cls: 'pri' })}</div></div>`);
const questions = empty => panel(4, empty ? `<div class="state">${I('check')}<div>${t('mod-questions-empty')}</div></div>` : `<div class="muted small">${t('mod-questions-intro')}</div><div class="card" style="margin-top:8px"><div class="item"><span class="mono small">${t('ex-q-id')}</span><span class="chip">${t('mod-questions-count', { n: 2 })}</span></div>
  <div class="ctx" style="margin-top:8px"><div>${t('question-wrong-answer')}: ${t('ex-q-note')}</div><div>${t('question-typo')}</div></div><div class="foot">${B(t('mod-questions-close'))}</div></div>`);

const rename = () => page(`<div class="t h1">λ ${t('rename-title')}</div><p style="margin:8px 0">${t('rename-lead', { name: 'Visitante-4821' })}</p><div class="small muted">${t('sanction-message')}</div><div class="card" style="margin-top:4px">${t('ex-mod-msg')}</div>
  <div class="small" style="margin:10px 0 6px">${t('first-name')}</div><div class="field is-focus">Maximiliano</div><div class="foot">${B(t('rename-later'))}${B(t('rename-save'), { cls: 'pri' })}</div>`);
const terms = () => page(`<div class="t h1">${I('doc')}${t('terms-changed-title')}</div><p style="margin:8px 0">${t('terms-changed-lead')}</p><ul class="plain">${['moderation', 'retention', 'contact'].map(k => `<li>${t('terms-summary-' + k)}</li>`).join('')}</ul>
  <p><span class="link">${t('link-terms')}</span> · <span class="link">${t('first-privacy-link')}</span></p>
  <div class="stack" style="margin-top:14px">${B(t('terms-accept'), { cls: 'pri block', icon: 'check' })}${B(t('account-export'), { cls: 'block', icon: 'download' })}${B(t('account-delete'), { cls: 'block danger', icon: 'trash' })}</div><p class="muted small" style="margin-bottom:0">${t('terms-guest')}</p>`);
const loginBanned = () => page(`<div class="t h1" style="justify-content:center">λ Lambdaria</div>${banner('block', t('login-banned'))}<div class="stack">${B(t('sanction-guest'), { cls: 'pri block', icon: 'person' })}</div>`);
const toast = (icon, text, btn) => `<div class="panel a flat" style="left:50%;transform:translateX(-50%);bottom:${PHONE ? 70 : 100}px;width:max-content;max-width:calc(100% - 12px)"><div class="line" style="flex-wrap:nowrap">${I(icon)}<span>${text}</span>${btn ? B(btn) : ''}</div></div>`;

const lesson = body => over(520, t('ex-master'), 'book', `<p style="margin:0 0 10px">${t('ex-question')}</p><div class="card"><div class="line" style="flex-wrap:nowrap">${I('check')}<b>${t('quiz-right')}</b></div></div>${body}`, B(t('quiz-next-question'), { cls: 'pri' }));
const qDlg = () => over(460, t('question-report-title'), 'flag', `<div class="stack" role="radiogroup">${['wrong-answer', 'unclear', 'typo', 'other'].map((c, i) => opt(t('question-' + c), i === 0)).join('')}</div>${area(t('question-details'), t('ex-q-note'), t('ex-q-note').length, 300)}`, cancel() + B(t('question-send'), { cls: 'pri' }), 'small');

Object.keys(SCREENS).forEach(k => delete SCREENS[k]);
Object.assign(SCREENS, {
  'report-message': () => reportDlg('message'), 'report-player': () => reportDlg('player', 'name'), 'report-child': () => reportDlg('message', 'child-safety'),
  'muted-chat': () => hud() + mutedChat(), 'muted-why': () => whyDlg(), 'muted-appealed': () => whyDlg('sent'),
  'ban': () => banned(), 'ban-sent': () => banned('sent'), 'ban-kept': () => banned('kept'), 'appeal-form': () => banned() + appealDlg(), 'ban-login': loginBanned,
  'account-entries': menuEntry, 'my-reports': () => myReports(), 'my-reports-empty': () => myReports(true),
  'queue': () => queue(), 'queue-empty': () => queue(true), 'mod-report': report1,
  'decide-ban': () => decide(3), 'decide-mute': () => decide(2), 'decide-offline': () => decide(2, banner('offline', t('mod-send-failed'))),
  'confirm-ban': () => confirm(t('mod-confirm-title'), t('mod-confirm-ban', { name: t('ex-long-name'), length: t('mod-length-7d') }), t('mod-confirm')),
  'decided': () => queue() + toast('info', t('mod-already-decided')),
  'history': () => hist(), 'history-own': () => hist(true), 'history-more': () => histMore(), 'lift-confirm': () => confirm(t('mod-lift-title'), t('mod-lift-lead', { name: 'Rafa' }), t('mod-lift'), 'pri'),
  'team': team, 'team-add': () => confirm(t('mod-team-add-title', { name: 'Bia' }), t('mod-team-add-lead', { name: 'Bia' }), t('mod-team-add'), 'pri'),
  'team-remove': () => confirm(t('mod-team-remove-title', { name: 'Bia' }), t('mod-team-remove-lead'), t('mod-team-remove')),
  'appeals': () => appeals(), 'appeals-empty': () => appeals(true), 'questions': () => questions(), 'questions-empty': () => questions(true),
  'rename': rename, 'terms': terms, 'sanction-lifted': () => hud() + toast('check', t('sanction-lifted')), 'policy-notice': () => hud() + toast('doc', t('policy-changed-notice'), t('policy-read')),
  'question-button': () => lesson(`<div style="margin-top:10px">${B(t('question-report'), { icon: 'flag' })}</div>`), 'question-dialog': qDlg,
  'question-sent': () => lesson(`<div class="muted small" style="margin-top:10px" role="status">${I('check', 'sm')} ${t('question-sent')}</div>`),
});
