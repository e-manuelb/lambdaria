"""The workshop's test harness: runs the player's code, then the visible tests.

Two programs load this one file, so they cannot disagree about what passes:
the browser's worker (`python-worker.js`) and the content job, which checks
each exercise's solution and start (`crates/content/src/run/workshop.rs`).
It uses the standard library only and returns its answer as a JSON string.
"""

import ast
import json
import traceback

# The longest message, in characters. The player's code words it, and a page
# that has to show 50 MB of it freezes.
MESSAGE_LIMIT = 2000


def _cut(text):
    # A Python string counts whole characters, so none is cut in half. The
    # mark is not a word: the page is shown in more than one language.
    if len(text) <= MESSAGE_LIMIT:
        return text
    return text[:MESSAGE_LIMIT] + " […]"


def _error(exc):
    # Python's own last line, such as "NameError: name 'x' is not defined".
    text = "".join(traceback.format_exception_only(type(exc), exc)).strip()
    return json.dumps({"outcome": "error", "message": _cut(text)})


def _words(exc):
    # The player's own exception class may have a `__str__` that raises.
    try:
        return str(exc)
    except BaseException:
        return ""


def _assert_line(exc, tests):
    # The failing `assert` line of the tests, for an assert with no message.
    lines = tests.splitlines()
    for frame in reversed(traceback.extract_tb(exc.__traceback__)):
        if frame.filename == "testes.py" and 0 < frame.lineno <= len(lines):
            return lines[frame.lineno - 1].strip()
    return "assert"


def lambdaria_run(code, tests):
    """Runs `code`, then `tests`, in one fresh namespace.

    The tests are the `test_*` functions defined directly in the tests' own
    source (`def`, at the top level), run in the order they are defined. All
    of them run, so the answer can count them; the first one that does not
    pass is the one reported. Their names are read from that
    source, not from the namespace, so a `test_*` in the player's code
    neither hides a test nor runs as one. Tests without any such function
    are an error: "nothing failed" must not read as a pass.
    """
    namespace = {"__name__": "__main__"}
    try:
        exec(compile(code, "solucao.py", "exec"), namespace)
        tree = ast.parse(tests, "testes.py")
        exec(compile(tree, "testes.py", "exec"), namespace)
    except BaseException as exc:
        return _error(exc)
    # A dict keeps the order and drops a name defined twice.
    names = dict.fromkeys(
        node.name
        for node in tree.body
        if isinstance(node, ast.FunctionDef) and node.name.startswith("test_")
    )
    if not names:
        message = "no top-level test function (def test_...) in the tests"
        return json.dumps({"outcome": "error", "message": message})
    first = None
    failed = 0
    for name in names:
        try:
            namespace[name]()
        except BaseException as exc:
            if first is None:
                # The first test that does not pass decides the outcome.
                if not isinstance(exc, AssertionError):
                    return _error(exc)
                message = _cut(_words(exc) or _assert_line(exc, tests))
                first = {"outcome": "fail", "test": name, "message": message}
            failed += 1
    if first is None:
        return json.dumps({"outcome": "pass", "total": len(names)})
    return json.dumps({**first, "failed": failed, "total": len(names)})
