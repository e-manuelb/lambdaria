// The workshop's Python runner (M4.5 Tasks 14 and 17, ADR 043). A module
// Web Worker: no DOM, and by its Content Security Policy (`_headers`) no
// network beyond our own origin. The page creates it from
// `src/workshop/mod.rs`, never `eval`s player code itself, and terminates
// it when a run takes longer than 5 seconds.
//
// Protocol (all messages are strings):
//   worker -> page  {"loaded": bytes} while the runtime downloads, and
//                   once with the full size when every file is in;
//   worker -> page  "ready" once Pyodide has loaded, or
//                   {"load_failed": "..."} when it could not;
//   page -> worker  a job as JSON, {"code": "...", "tests": "..."};
//   worker -> page  the outcome as JSON, the shape of `RunOutcome` in
//                   `crates/shared/src/workshop.rs`:
//                   {"outcome":"pass","total":4}
//                   {"outcome":"fail","test":"test_x","message":"...",
//                    "failed":1,"total":4}
//                   {"outcome":"error","message":"..."}
//
// The worker downloads the runtime itself, before Pyodide starts, because
// Pyodide cannot report a bad download: when `pyodide.asm.wasm` does not
// load, it writes a console warning and its promise never settles.
//
// Only the standard library: no packages are loaded, so nothing but the
// core files under /runtimes/ is fetched.

const BASE = "/runtimes/pyodide/314.0.8/";

// The runtime's files and their sizes in bytes, one per line: a host test
// (`src/workshop/panel.rs`) adds them up for the download prompt, and
// `tools/runtimes/selftest.sh` compares them with the fetched files. The
// version is pinned above and in tools/runtimes/fetch-pyodide.sh.
const FILES = {
  "pyodide.mjs": 17758,
  "pyodide.asm.mjs": 1250259,
  "pyodide.asm.wasm": 9597892,
  "python_stdlib.zip": 2545550,
  "pyodide-lock.json": 119077,
};

// The Python that runs a job, next to this file. The content job runs the
// same file, so an exercise it accepted behaves the same here.
const HARNESS_URL = "/workshop/harness.py";

const TOTAL = Object.values(FILES).reduce((a, b) => a + b, 0);

// While bytes arrive, progress is posted this often, not once per chunk.
// The page gives up on a worker that is silent for long, so every post
// counts, even one that repeats the number before it.
const PROGRESS_MS = 100;

const loaded = {};
let shown = 0;
let postedAt = 0;
function report(name, bytes) {
  loaded[name] = bytes;
  const sum = Object.values(loaded).reduce((a, b) => a + b, 0);
  // A file read a second time starts from zero: the number waits there
  // instead of going back. The full size is only posted at the end, once
  // every file is checked, because the page then waits for Python.
  shown = Math.max(shown, Math.min(sum, TOTAL - 1));
  if (performance.now() - postedAt >= PROGRESS_MS) {
    postedAt = performance.now();
    self.postMessage(JSON.stringify({ loaded: shown }));
  }
}

// One file as bytes, or null when the answer is not the file: its size is
// not the pinned one. `cache` is "no-cache" (ask the server if the cached
// copy is current) or "reload" (skip the cache).
async function readFile(name, cache) {
  const response = await fetch(BASE + name, { cache });
  if (!response.ok) {
    throw new Error(`${name}: HTTP ${response.status}`);
  }
  const bytes = new Uint8Array(FILES[name]);
  let size = 0;
  const reader = response.body.getReader();
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    if (size + value.length > bytes.length) {
      await reader.cancel();
      return null;
    }
    bytes.set(value, size);
    size += value.length;
    report(name, size);
  }
  return size === bytes.length ? bytes : null;
}

async function download(name) {
  // A wrong file may come from the browser's cache, so one more try goes
  // to the server.
  const bytes = (await readFile(name, "no-cache")) ?? (await readFile(name, "reload"));
  if (!bytes) {
    throw new Error(`${name}: not the expected file`);
  }
  return [new URL(BASE + name, self.location).href, bytes];
}

async function fetchHarness() {
  const response = await fetch(HARNESS_URL);
  if (!response.ok) {
    throw new Error(`${HARNESS_URL}: HTTP ${response.status}`);
  }
  return response.text();
}

// Loads once per worker.
const runner = (async () => {
  // `Promise.all` fails as soon as one download does.
  const [harness, ...files] = await Promise.all([
    fetchHarness(),
    ...Object.keys(FILES).map(download),
  ]);
  self.postMessage(JSON.stringify({ loaded: TOTAL }));
  // Pyodide fetches its files by itself: while it loads, `fetch` answers
  // with the bytes checked above. (The two `.mjs` files are imported, not
  // fetched, and come from the browser cache.)
  const checked = new Map(files);
  const network = self.fetch;
  self.fetch = (resource, options) => {
    const bytes = checked.get(new URL(resource, self.location).href);
    if (!bytes) return network(resource, options);
    const headers = {
      "Content-Type": String(resource).endsWith(".wasm")
        ? "application/wasm"
        : "application/octet-stream",
    };
    return Promise.resolve(new Response(bytes, { headers }));
  };
  try {
    const { loadPyodide } = await import(`${BASE}pyodide.mjs`);
    // What the player prints is shown nowhere, so it is dropped. Pyodide's
    // default, the browser console, passes through the page: an endless loop
    // that prints kept the page too busy to stop it at 5 seconds.
    const drop = () => {};
    const pyodide = await loadPyodide({
      indexURL: BASE,
      packages: [],
      stdout: drop,
      stderr: drop,
    });
    pyodide.runPython(harness);
    return pyodide.globals.get("lambdaria_run");
  } finally {
    self.fetch = network;
  }
})();

runner.then(
  () => self.postMessage("ready"),
  (e) => self.postMessage(JSON.stringify({ load_failed: String(e) })),
);

// The harness cuts the messages it answers with. This is for an error of
// the harness itself, which the player's code can cause and word: the page
// would freeze on a huge text. Half of a two-unit character is not kept.
const ERROR_LIMIT = 2000;
function cut(text) {
  if (text.length <= ERROR_LIMIT) return text;
  return text.slice(0, ERROR_LIMIT).replace(/[\uD800-\uDBFF]$/, "") + " […]";
}

// The page sends a job only after "ready".
self.onmessage = async (event) => {
  try {
    const run = await runner;
    const job = JSON.parse(event.data);
    self.postMessage(run(String(job.code), String(job.tests)));
  } catch (e) {
    self.postMessage(JSON.stringify({ outcome: "error", message: cut(String(e)) }));
  }
};
