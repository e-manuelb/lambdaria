#!/usr/bin/env bash
# Self-test of the runtime scripts (M4.5 Task 13): each check must fail on a
# bad input and pass on a good one. CI runs it after the fetch.
#
#   tools/runtimes/selftest.sh
#
# 1. check-sizes.sh: a sparse file one byte over 25 MiB fails; a small file
#    and a file of exactly 25 MiB pass.
# 2. fetch-pyodide.sh --verify: the fetched files pass; a copy with one
#    byte changed fails, and so does a copy with a file missing.
# 3. The sizes written in workshop/python-worker.js (the client's own test
#    ties the size on the screen to them) are those of the fetched files.
# 4. worker-test.mjs: the worker speaks while bytes arrive, gives the full
#    size once when every file is in, and cuts a long error. Needs node.
#
# Fetches Pyodide first if needed (idempotent). Exits 1 on the first
# expectation that does not hold. Runs on the bash 3.2 that macOS ships.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
repo_root=$(cd "$here/../.." && pwd)
limit=$((25 * 1024 * 1024))

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

fail() {
  echo "SELFTEST FAILED: $1" >&2
  exit 1
}

# A file of <size> bytes that takes no disk space (sparse).
sparse_file() {
  : >"$1"
  if command -v truncate >/dev/null 2>&1; then
    truncate -s "$2" "$1"
  else
    dd if=/dev/zero of="$1" bs=1 count=0 seek="$2" 2>/dev/null
  fi
}

echo "== check-sizes.sh"
mkdir "$work/small" "$work/at-limit" "$work/over"
echo "hello" >"$work/small/index.html"
sparse_file "$work/at-limit/exact.bin" "$limit"
sparse_file "$work/over/too-big.bin" $((limit + 1))

"$here/check-sizes.sh" "$work/small" || fail "a small file was refused"
"$here/check-sizes.sh" "$work/at-limit" || fail "a file of exactly 25 MiB was refused"
if "$here/check-sizes.sh" "$work/over"; then
  fail "a file over 25 MiB was accepted"
fi
echo "ok: the file over the limit was refused, as expected"

echo "== fetch-pyodide.sh --verify"
"$here/fetch-pyodide.sh"
version=$(sed -n 's/^VERSION="\(.*\)"$/\1/p' "$here/fetch-pyodide.sh")
fetched="$repo_root/crates/client/runtimes/pyodide/$version"

cp -R "$fetched" "$work/good"
"$here/fetch-pyodide.sh" --verify "$work/good" || fail "the fetched files did not verify"

# Change one byte in the middle of the wasm, in place.
cp -R "$fetched" "$work/changed"
target="$work/changed/pyodide.asm.wasm"
offset=$(($(wc -c <"$target") / 2))
old=$(dd if="$target" bs=1 skip="$offset" count=1 2>/dev/null | od -An -tu1 | tr -d ' ')
if [ "$old" = "65" ]; then new='B'; else new='A'; fi
printf '%s' "$new" | dd of="$target" bs=1 seek="$offset" count=1 conv=notrunc 2>/dev/null
if "$here/fetch-pyodide.sh" --verify "$work/changed"; then
  fail "a changed file was accepted"
fi
echo "ok: the changed file was refused, as expected"

cp -R "$fetched" "$work/missing"
rm "$work/missing/python_stdlib.zip"
if "$here/fetch-pyodide.sh" --verify "$work/missing"; then
  fail "a missing file was accepted"
fi
echo "ok: the missing file was refused, as expected"

echo "== sizes in python-worker.js"
worker="$repo_root/crates/client/workshop/python-worker.js"
for file in "$fetched"/*; do
  name=$(basename "$file")
  size=$(($(wc -c <"$file")))
  grep -Fqx "  \"$name\": $size," "$worker" ||
    fail "python-worker.js does not give $name its size, $size bytes"
done
count=$(grep -Ec '^  "[a-z_.-]+": [0-9]+,$' "$worker")
[ "$count" = "$(ls "$fetched" | wc -l | tr -d ' ')" ] ||
  fail "python-worker.js lists $count files, not the fetched ones"
echo "ok: the worker expects the size of every fetched file"

echo "== python-worker.js, with stand-ins for the browser"
command -v node >/dev/null 2>&1 || fail "node is not installed"
node "$here/worker-test.mjs" "$worker" || fail "the worker's progress or errors are wrong"

echo "selftest passed"
