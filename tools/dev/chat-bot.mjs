// A second (third, ...) player for local chat tests, driven from a terminal.
//
// Needs the local server built with the `dev-login` feature (CONTRIBUTING.md)
// and Node 22 or newer (built-in fetch and WebSocket). It signs in the fake
// account <login> through /auth/dev, saves its first-login profile (display
// name <name>, Portuguese, Rust track), joins the Portuguese plaza, walks to
// tile (<x>, <y>) and says each <line>, 2 s apart. It prints what the
// server sends it and leaves after STAY_MS milliseconds (default 120000).
//
//   node tools/dev/chat-bot.mjs <login> <name> <x> <y> [line ...]
//
// MUTE=<name> or BLOCK=<name> mutes or blocks the player shown as <name>
// right after joining (the player card that does this in the game comes
// with M2 Task 17). A new account may only chat after its waiting period:
// run the server with LAMBDARIA_NEW_ACCOUNT_CHAT_WAIT_SECS=0.
//
// Typing indicator (M2 Task 16b): TYPE_MS=<ms> sends `chat_typing` every
// 3 s for that long before each <line>, as the game does while you type,
// so the others see the dots and then the line replace them. With
// TYPE_MS and no <line>, it types once for TYPE_MS and stops: the dots go
// 5 s after its last `chat_typing`. GUEST=1 joins as a guest (no sign-in,
// <login> is ignored): the server ignores a guest's `chat_typing`.
//
// Development only: nothing here is part of the game or its build.

const [login, name, x, y, ...lines] = process.argv.slice(2);
if (!login || !name || x === undefined || y === undefined) {
  console.error('usage: node tools/dev/chat-bot.mjs <login> <name> <x> <y> [line ...]');
  process.exit(2);
}
const API = process.env.API || 'http://127.0.0.1:8080';
const WS = API.replace(/^http/, 'ws') + '/ws?lang=pt';
const pause = (ms) => new Promise((r) => setTimeout(r, ms));

const guest = process.env.GUEST === '1';
let cookie = '';
if (!guest) {
  const r = await fetch(`${API}/auth/dev?login=${encodeURIComponent(login)}`, { redirect: 'manual' });
  cookie = (r.headers.get('set-cookie') || '').split(';')[0];
  if (!cookie) {
    console.error('no session cookie: is the server built with --features dev-login?', r.status);
    process.exit(1);
  }
  const p = await fetch(`${API}/me/profile`, {
    method: 'POST',
    headers: { cookie, 'content-type': 'application/json' },
    body: JSON.stringify({ name, lang: 'pt', track: 'rust', accept_terms: '2026-12-04' }),
  });
  console.log(login, 'profile', p.status);
}
const typeMs = Number(process.env.TYPE_MS || 0);

// Node's WebSocket takes extra headers, which a browser's does not.
const ws = new WebSocket(WS, guest ? undefined : { headers: { cookie } });
const send = (msg) => ws.send(JSON.stringify({ v: 2, msg }));
ws.onmessage = (e) => {
  const m = JSON.parse(e.data).msg;
  if (m.type === 'welcome') {
    console.log(login, 'joined as', m.you, '; players:', m.players.map((q) => `${q.name}#${q.id}`).join(', '));
    for (const [kind, who] of [['mute', process.env.MUTE], ['block', process.env.BLOCK]]) {
      const target = who && m.players.find((q) => q.name === who);
      if (target) {
        send({ type: kind, id: target.id });
        console.log(login, kind, who);
      }
    }
  } else if (m.type !== 'pong' && m.type !== 'walk') {
    console.log(login, 'got', JSON.stringify(m));
  }
};
ws.onopen = async () => {
  await pause(1000);
  send({ type: 'move_to', to: { x: Number(x), y: Number(y) } });
  await pause(3000);
  // `chat_typing` every 3 s for TYPE_MS, as the game's chat field does.
  const type = async () => {
    for (let t = 0; t < typeMs; t += 3000) {
      send({ type: 'chat_typing' });
      console.log(login, 'typing');
      await pause(Math.min(3000, typeMs - t));
    }
  };
  if (typeMs > 0 && lines.length === 0) {
    await type();
  }
  for (const text of lines) {
    await type();
    send({ type: 'say', text });
    await pause(2000);
  }
};
ws.onclose = (e) => console.log(login, 'closed', e.code);
setTimeout(() => process.exit(0), Number(process.env.STAY_MS || 120000));
