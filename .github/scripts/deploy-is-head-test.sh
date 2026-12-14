#!/usr/bin/env bash
# Tests for deploy-is-head.sh. Run from anywhere:
#   .github/scripts/deploy-is-head-test.sh
# A fake `git` first on PATH stands in for `git ls-remote`, so the tests
# need no network: FAKE_HEAD is the head it reports, and FAKE_FAIL=1 makes
# it fail like an unreachable remote.
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/deploy-is-head.sh"
failures=0

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cat > "$tmp/git" <<'FAKE'
#!/usr/bin/env bash
# Answers only `git ls-remote --exit-code <url> refs/heads/main`.
[ "$1 $2" = "ls-remote --exit-code" ] && [ "$4" = refs/heads/main ] || exit 64
if [ "${FAKE_FAIL:-0}" = 1 ]; then
  echo "fatal: unable to access the remote" >&2
  exit 128
fi
printf '%s\trefs/heads/main\n' "$FAKE_HEAD"
FAKE
chmod +x "$tmp/git"

old=1111111111111111111111111111111111111111
new=2222222222222222222222222222222222222222

# run <sha> [VAR=value ...]: runs the script with the fake git; prints its
# output, then `exit=<code>` on the last line.
run() {
  local sha=$1 code=0 out
  shift
  out=$(env PATH="$tmp:$PATH" GITHUB_REPOSITORY=owner/repo SHA="$sha" "$@" "$script" 2>&1) || code=$?
  printf '%s\nexit=%s\n' "$out" "$code"
}

# show <output>: prints it indented, so CI does not read the script's
# `::warning::` and `::error::` lines as real annotations.
show() {
  echo "  ${1//$'\n'/$'\n'  }"
}

# check <name> <expected substring> <actual output>
check() {
  if grep -qF -- "$2" <<< "$3"; then
    echo "ok   $1"
  else
    echo "FAIL $1: expected '$2' in:"
    echo "     | ${3//$'\n'/$'\n'     | }"
    failures=$((failures + 1))
  fi
}

out=$(run "$new" FAKE_HEAD="$new")
echo "--- same SHA:"
show "$out"
check "head is the SHA: fresh" $'fresh=true\nexit=0' "$out"
check "head is the SHA: no warning" "exit=0" "$(grep -v '::warning::' <<< "$out")"
[ "$(grep -c '::warning::' <<< "$out" || true)" = 0 ] || { echo "FAIL fresh run warned"; failures=$((failures + 1)); }

out=$(run "$old" FAKE_HEAD="$new")
echo "--- older SHA:"
show "$out"
check "main moved on: stale" $'fresh=false\nexit=0' "$out"
check "main moved on: warning names both SHAs" "::warning::Skipping the staging deploy of $old: main is now at $new" "$out"
check "main moved on: newer run deploys" "the run of the newer commit deploys it" "$out"

out=$(run "$new" FAKE_FAIL=1)
echo "--- ls-remote fails:"
show "$out"
check "head unreadable: error" "::error::could not read the head of main" "$out"
check "head unreadable: non-zero exit" "exit=1" "$out"
[ "$(grep -c '^fresh=' <<< "$out" || true)" = 0 ] || { echo "FAIL unreadable head printed a verdict"; failures=$((failures + 1)); }

out=$(run "$new" FAKE_HEAD="not-a-sha")
echo "--- ls-remote prints garbage:"
show "$out"
check "head malformed: non-zero exit" "exit=1" "$out"

out=$(run "")
echo "--- SHA unset:"
show "$out"
check "SHA empty: non-zero exit" "exit=1" "$out"

if [ "$failures" -ne 0 ]; then
  echo "$failures failure(s)"
  exit 1
fi
echo "all passed"
