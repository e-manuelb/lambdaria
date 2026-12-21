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

// Runs the player's code, then the visible tests, each in a fresh
// namespace per job, and answers the outcome as a JSON string. The tests
// are the top-level `test_*` functions of the tests' own source, using
// `assert`, run in the order they are defined; the first failing one is
// reported. Their names are read from that source, not from the namespace,
// so a `test_*` in the player's code neither hides a test nor runs as one.
const HARNESS = `
import ast
import json
import traceback


def _error(exc):
    # Python's own last line, such as "NameError: name 'x' is not defined".
    text = "".join(traceback.format_exception_only(type(exc), exc)).strip()
    return json.dumps({"outcome": "error", "message": text})


def _assert_line(exc, tests):
    # The failing \`assert\` line of the tests, for an assert with no message.
    lines = tests.splitlines()
    for frame in reversed(traceback.extract_tb(exc.__traceback__)):
        if frame.filename == "tests.py" and 0 < frame.lineno <= len(lines):
            return lines[frame.lineno - 1].strip()
    return "assert"


def lambdaria_run(code, tests):
    namespace = {"__name__": "__main__"}
    try:
        exec(compile(code, "main.py", "exec"), namespace)
        tree = ast.parse(tests, "tests.py")
        exec(compile(tree, "tests.py", "exec"), namespace)
    except BaseException as exc:
        return _error(exc)
    # A dict keeps the order and drops a name defined twice.
    names = dict.fromkeys(
        node.name
        for node in tree.body
        if isinstance(node, ast.FunctionDef) and node.name.startswith("test_")
    )
    for name in names:
        try:
            namespace[name]()
        except AssertionError as exc:
            message = str(exc) or _assert_line(exc, tests)
            return json.dumps({"outcome": "fail", "test": name, "message": message})
        except BaseException as exc:
            return _error(exc)
    return json.dumps({"outcome": "pass"})
`;

function error(message) {
  return JSON.stringify({ outcome: "error", message: String(message) });
}

// Loads once per worker; jobs that arrive before the load finishes wait
// for it.
const runner = (async () => {
  const pyodide = await loadPyodide({ indexURL: INDEX_URL, packages: [] });
  pyodide.runPython(HARNESS);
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
