// The workshop's Python runner (M4.5 Task 14, ADR 043). A module Web
// Worker: no DOM, and by its Content Security Policy (`_headers`) no
// network beyond our own origin. The page creates it from
// `src/workshop/mod.rs`, never `eval`s player code itself, and terminates
// it when a run takes longer than 5 seconds.
//
// Protocol (all messages are strings):
//   worker -> page  "ready" once Pyodide has loaded;
//   page -> worker  a job as JSON, {"code": "...", "tests": "..."};
//   worker -> page  the outcome as JSON, the shape of `RunOutcome` in
//                   `crates/shared/src/workshop.rs`:
//                   {"outcome":"pass"}
//                   {"outcome":"fail","test":"test_x","message":"..."}
//                   {"outcome":"error","message":"..."}
//
// Only the standard library: no packages are loaded, so nothing but the
// core files under /runtimes/ is fetched. The version is pinned here and
// in tools/runtimes/fetch-pyodide.sh.

import { loadPyodide } from "/runtimes/pyodide/314.0.8/pyodide.mjs";

const INDEX_URL = "/runtimes/pyodide/314.0.8/";

// The Python that runs a job, next to this file. The content job runs the
// same file, so an exercise it accepted behaves the same here.
const HARNESS_URL = "/workshop/harness.py";

function error(message) {
  return JSON.stringify({ outcome: "error", message: String(message) });
}

async function fetchHarness() {
  const response = await fetch(HARNESS_URL);
  if (!response.ok) {
    throw new Error(`${HARNESS_URL}: HTTP ${response.status}`);
  }
  return response.text();
}

// Loads once per worker; jobs that arrive before the load finishes wait
// for it.
const runner = (async () => {
  // Both downloads start together; the harness is tiny.
  const [pyodide, harness] = await Promise.all([
    loadPyodide({ indexURL: INDEX_URL, packages: [] }),
    fetchHarness(),
  ]);
  pyodide.runPython(harness);
  return pyodide.globals.get("lambdaria_run");
})();

runner.then(
  () => self.postMessage("ready"),
  (e) => self.postMessage(error(`runtime did not load: ${e}`)),
);

self.onmessage = async (event) => {
  let run;
  try {
    run = await runner;
  } catch (e) {
    self.postMessage(error(`runtime did not load: ${e}`));
    return;
  }
  try {
    const job = JSON.parse(event.data);
    self.postMessage(run(String(job.code), String(job.tests)));
  } catch (e) {
    self.postMessage(error(e));
  }
};
