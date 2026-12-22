#!/usr/bin/env bash
# Tests for deploy-gate.sh. Run from anywhere:
#   .github/scripts/deploy-gate-test.sh
# Fake `ssh` and `git ls-remote` first on PATH need no network and no VM:
# FAKE_IMAGE is what the VM reports and FAKE_HEAD the head of main;
# FAKE_SSH_FAIL=1 and FAKE_LS_FAIL=1 make them fail. The other git commands
# run for real, on a throwaway repository with three commits.
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/deploy-gate.sh"
failures=0

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/bin"
REAL_GIT=$(command -v git)
export REAL_GIT
cat > "$tmp/bin/git" <<'FAKE'
#!/usr/bin/env bash
if [ "$1" != ls-remote ]; then exec "$REAL_GIT" "$@"; fi
if [ "${FAKE_LS_FAIL:-0}" = 1 ]; then exit 128; fi
printf '%s\trefs/heads/main\n' "$FAKE_HEAD"
FAKE
cat > "$tmp/bin/ssh" <<'FAKE'
#!/usr/bin/env bash
if [ "${FAKE_SSH_FAIL:-0}" = 1 ]; then exit 255; fi
if [ -n "${FAKE_IMAGE:-}" ]; then printf '%s\n' "$FAKE_IMAGE"; fi
FAKE
chmod +x "$tmp/bin/git" "$tmp/bin/ssh"

cd "$tmp"
git init -q repo
cd repo
commit() {
  GIT_COMMITTER_DATE="@$1 +0000" git -c user.name=t -c user.email=t@example.com \
    -c commit.gpgsign=false commit -q --allow-empty -m "$1"
  git rev-parse HEAD
}
old=$(commit 1000000001)
mid=$(commit 1000000002)
new=$(commit 1000000003)
unknown=3333333333333333333333333333333333333333
repo=ghcr.io/owner/server

# check <name> <exit code> <last line, or a substring of a refusal> <sha>
#       <published sha or image, may be empty> [VAR=value ...]
check() {
  local name=$1 want_code=$2 want=$3 sha=$4 image=$5 code=0 out ok=1
  shift 5
  [[ -z "$image" || "$image" == *:* ]] || image="$repo:$image"
  out=$(env PATH="$tmp/bin:$PATH" GITHUB_REPOSITORY=owner/repo GITHUB_STEP_SUMMARY= \
    SHA="$sha" FAKE_HEAD="$new" FAKE_IMAGE="$image" "$@" "$script" 2>&1) || code=$?
  [ "$code" = "$want_code" ] || ok=0
  if [ "$want_code" = 0 ]; then
    [ "$(tail -n 1 <<< "$out")" = "$want" ] || ok=0
  else
    grep -qF -- "$want" <<< "$out" || ok=0
    ! grep -q '^quiz_before=' <<< "$out" || ok=0
  fi
  if [ "$ok" = 1 ]; then
    echo "ok   $name"
  else
    # `::` is broken up so CI does not read these as real annotations.
    echo "FAIL $name (exit $code): ${out//::/: :}"
    failures=$((failures + 1))
  fi
}

check "head, older published: newest quiz" 0 "quiz_before=" "$new" "$old"
check "head equals published (re-run)" 0 "quiz_before=" "$new" "$new"
check "main moved on: published, quiz of that time" 0 "quiz_before=1000000002" "$mid" "$old"
check "main moved on, same as published" 0 "quiz_before=1000000002" "$mid" "$mid"
check "older than published" 1 "is older than" "$mid" "$new"
check "published commit unknown" 1 "cannot compare" "$new" "$unknown"
check "VM unreadable" 1 "could not read the published commit" "$new" "$old" FAKE_SSH_FAIL=1
check "image without a commit tag" 1 "cannot tell" "$new" "$repo:latest"
check "two server containers" 1 "cannot tell" "$new" "$repo:$old"$'\n'"$repo:$mid"
check "no container, head" 0 "quiz_before=" "$new" ""
check "no container, not head" 1 "only the head of main" "$mid" ""
check "head of main unreadable" 1 "could not read the head" "$new" "$old" FAKE_LS_FAIL=1
check "head of main malformed" 1 "unexpected answer" "$new" "$old" FAKE_HEAD=nonsense
check "SHA empty" 1 "must be set" "" "$old"
check "client: server runs SHA" 0 "quiz_before=1000000002" "$mid" "$mid" REQUIRE_PUBLISHED=1
check "client: server moved to a newer commit" 1 "the server now runs" "$mid" "$new" REQUIRE_PUBLISHED=1
check "client: server still older" 1 "the server now runs" "$mid" "$old" REQUIRE_PUBLISHED=1
check "client: no container" 1 "no server container" "$new" "" REQUIRE_PUBLISHED=1

if [ "$failures" -ne 0 ]; then
  echo "$failures failure(s)"
  exit 1
fi
echo "all passed"
