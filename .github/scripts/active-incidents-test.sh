#!/usr/bin/env bash
# Tests for templates/project-rust/scripts/active-incidents.sh, the script
# the template's workflow runs to list the incidents turned on. Run from
# anywhere:
#   .github/scripts/active-incidents-test.sh
# A fake `gh` first on PATH prints the issues of each case, so the tests need
# no network: FAKE_ISSUES is the JSON it prints, and FAKE_FAIL=1 makes it
# fail after printing, like a page lost halfway. `jq` is the real one.
set -euo pipefail

template="$(cd "$(dirname "$0")/../../templates/project-rust" && pwd)"
failures=0

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin" "$tmp/project/scripts" "$tmp/project/stage-tests/tests"
cat > "$tmp/bin/gh" <<'FAKE'
#!/usr/bin/env bash
# Answers only the list of every issue, open and closed, on all pages.
[ "$*" = "api --paginate repos/octo/tickets/issues?state=all&per_page=100" ] || exit 64
printf '%s\n' "$FAKE_ISSUES"
if [ "${FAKE_FAIL:-0}" = 1 ]; then
  echo "gh: HTTP 502" >&2
  exit 1
fi
FAKE
chmod +x "$tmp/bin/gh"

# The very script the workflow runs, in a project with two incident suites.
cp "$template/scripts/active-incidents.sh" "$tmp/project/scripts/"
touch "$tmp/project/stage-tests/tests/"{stage_0,incident_slow_database,incident_retry_storm}.rs

owner=5001
stranger=6002
label='"labels":[{"name":"bug"},{"name":"lambdaria-incident:slow-database"}]'
marker='<!-- lambdaria-incident:slow-database -->'

# written <author id> <body>: an issue without labels, as GitHub writes it.
written() {
  jq -cn --argjson id "$1" --arg body "$2" \
    '{number: 12, labels: [], user: {login: "someone", id: $id}, body: $body}'
}

# check <name> <expected output and exit code> <issues JSON> [VAR=value ...]
check() {
  local name=$1 expected=$2 issues=$3 code=0 out
  shift 3
  # From an empty folder, where a command run by mistake would leave a file.
  out=$(cd "$tmp/project" && env PATH="$tmp/bin:$PATH" GITHUB_REPOSITORY=octo/tickets \
    GITHUB_REPOSITORY_OWNER_ID="$owner" FAKE_ISSUES="$issues" "$@" \
    scripts/active-incidents.sh 2> "$tmp/stderr") || code=$?
  if [ "$out exit=$code" = "$expected" ]; then
    echo "ok   $name"
  else
    echo "FAIL $name: expected '$expected', got '$out exit=$code'"
    cat "$tmp/stderr"
    failures=$((failures + 1))
  fi
}

on='["slow-database"] exit=0'
off='[] exit=0'

check "marker without label" "$on" "[$(written "$owner" "Story."$'\r\n\r\n'"$marker")]"
check "label without marker, any author, null body" "$on" \
  "[{$label,\"user\":{\"id\":$stranger},\"body\":null}]"
check "label with a null user" "$on" "[{$label,\"user\":null,\"body\":null}]"
check "marker by another author" "$off" "[$(written "$stranger" "$marker")]"
check "marker with a null user" "$off" "[{\"labels\":[],\"user\":null,\"body\":\"$marker\"}]"
check "marker of an unknown id" "$off" \
  "[$(written "$owner" '<!-- lambdaria-incident:slow-database-2 --> <!-- lambdaria-incident:slow -->')]"
check "not the exact marker" "$off" \
  "[$(written "$owner" $'lambdaria-incident:slow-database\n<!--lambdaria-incident:slow-database-->')]"
check "pull request with the marker and the label" "$off" \
  "[$(written "$owner" "$marker" | jq -c '. + {pull_request: {}, labels: [{name: "lambdaria-incident:slow-database"}]}')]"
check "no issues" "$off" "[]"
check "two incidents, on two pages" '["retry-storm","slow-database"] exit=0' \
  "[$(written "$owner" "$marker")][$(written "$owner" '<!-- lambdaria-incident:retry-storm -->')]"

# Shell characters are only text, around the marker or inside one.
nasty=$'$(touch pwned) `touch pwned` "; touch pwned; \' \\ \n${HOME}\r\n<!-- lambdaria-incident:$(touch pwned) -->\n'
check "shell characters alone" "$off" "[$(written "$owner" "$nasty")]"
check "shell characters around the marker" "$on" "[$(written "$owner" "$nasty$marker$nasty")]"
if [ -n "$(find "$tmp" -name 'pwned*')" ]; then
  echo "FAIL a body ran a command"
  failures=$((failures + 1))
else
  echo "ok   no body ran a command"
fi

check "gh fails" " exit=1" "[$(written "$owner" "$marker")]" FAKE_FAIL=1
# `jq` refuses the empty number.
check "owner id missing" " exit=2" "[]" GITHUB_REPOSITORY_OWNER_ID=

if [ "$failures" -ne 0 ]; then
  echo "$failures failure(s)"
  exit 1
fi
echo "all passed"
