// Tests workshop/python-worker.js without a browser (M4.5 Task 17):
// selftest.sh runs it as `node tools/runtimes/worker-test.mjs <worker>`.
//
// The worker's own source runs here, with stand-ins for the network, the
// clock, the page and Pyodide. The page gives up on a worker that is silent
// for 20 seconds, or 60 once every file is in, so what matters is when the
// worker speaks and which numbers it gives.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const source = readFileSync(process.argv[2], "utf8").replace(
  "await import(",
  "await self.importModule(",
);
const files = Object.fromEntries(
  [...source.matchAll(/^  "([a-z_.-]+)": (\d+),$/gm)].map((m) => [m[1], Number(m[2])]),
);
const TOTAL = Object.values(files).reduce((a, b) => a + b, 0);
const WASM = "pyodide.asm.wasm";
const CHUNK = 50_000;
let copies = 0;

// Loads one worker. `answers(name, attempt)` gives the size of a file's
// answer, or null for a 404; `run` stands for the Python harness. One
// second goes by on the clock before each chunk of the big file.
async function load(answers, run) {
  let clock = 1000;
  let over = false;
  const attempts = {};
  const events = [];
  const say = (text) => events.push({ at: clock, text });
  globalThis.self = globalThis;
  self.location = "https://example.test/workshop/python-worker.js";
  Object.defineProperty(self, "performance", {
    value: { now: () => clock },
    configurable: true,
  });
  self.fetch = async (url) => {
    const name = String(url).split("/").pop();
    if (name === "harness.py") return new Response("");
    attempts[name] = (attempts[name] ?? 0) + 1;
    const size = answers(name, attempts[name]);
    if (size === null) return new Response("", { status: 404 });
    let sent = 0;
    const chunks = {
      pull(controller) {
        // The page terminates a worker that failed; here its downloads
        // stop for good, so it cannot speak into the next test.
        if (over) return new Promise(() => {});
        if (sent === size) return controller.close();
        if (name === WASM) clock += 1000;
        // A file that is too long first gets to its right size.
        const next = sent < files[name] ? Math.min(size, files[name]) : size;
        const chunk = Math.min(CHUNK, next - sent);
        sent += chunk;
        controller.enqueue(new Uint8Array(chunk));
      },
    };
    // 0: no chunk is made, and no second goes by, before the worker reads.
    return new Response(new ReadableStream(chunks, { highWaterMark: 0 }));
  };
  self.importModule = async () => {
    say("python starts");
    return {
      loadPyodide: async () => ({ runPython() {}, globals: { get: () => run } }),
    };
  };
  await new Promise((done) => {
    self.postMessage = (text) => {
      say(text);
      if (text === "ready" || text.startsWith('{"load_failed"')) {
        over = true;
        done();
      }
    };
    // The part after `#` makes it a new module each time.
    const code = Buffer.from(source).toString("base64");
    import(`data:text/javascript;base64,${code}#${copies++}`);
  });
  const heard = [...events];
  await new Promise((done) => setTimeout(done, 20));
  return heard;
}

function check(name, events, end) {
  const texts = events.map((e) => e.text);
  const numbers = texts.filter((t) => t.startsWith('{"loaded"')).map((t) => JSON.parse(t).loaded);
  for (let i = 1; i < numbers.length; i++) {
    assert(numbers[i] >= numbers[i - 1], `${name}: the progress goes back`);
  }
  for (let i = 1; i < events.length; i++) {
    const silence = events[i].at - events[i - 1].at;
    assert(silence <= 2000, `${name}: silent for ${silence} ms while bytes arrive`);
  }
  if (end === "ready") {
    // The full size comes once, as the last thing before Python starts.
    assert.equal(numbers.filter((n) => n === TOTAL).length, 1, `${name}: the full size, once`);
    const full = JSON.stringify({ loaded: TOTAL });
    assert.deepEqual(texts.slice(-3), [full, "python starts", "ready"], name);
  } else {
    assert(!numbers.includes(TOTAL), `${name}: the full size without every file`);
    assert(texts.at(-1).includes(end), `${name}: ${texts.at(-1)}`);
  }
  console.log(`ok: ${name}`);
}

const right = (name) => files[name];
// The first answer of the big file is wrong, the second is right.
const secondTry = (first) => (name, attempt) =>
  name === WASM && attempt === 1 ? first : files[name];

check("a first download", await load(right), "ready");
check("a second try after a short file", await load(secondTry(files[WASM] - 1)), "ready");
check("a second try after a long file", await load(secondTry(files[WASM] + 1)), "ready");
check("a missing file", await load((name) => (name === WASM ? null : files[name])), "HTTP 404");
check("a file wrong twice", await load((name) => files[name] - (name === WASM ? 1 : 0)), "not the");

// An error of the harness itself: its text is cut at 2000 units, and never
// in the middle of a character.
async function errorOf(message) {
  await load(right, () => {
    throw message;
  });
  let answer;
  self.postMessage = (text) => (answer = JSON.parse(text));
  await self.onmessage({ data: '{"code":"","tests":""}' });
  assert.equal(answer.outcome, "error");
  return answer.message;
}
assert.equal(await errorOf("é".repeat(2000)), "é".repeat(2000));
assert.equal(await errorOf("é".repeat(2001)), "é".repeat(2000) + " […]");
assert.equal(await errorOf("x" + "😀".repeat(1000)), "x" + "😀".repeat(999) + " […]");
console.log("ok: a long error is cut");
