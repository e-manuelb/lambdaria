#!/usr/bin/env bash
# Tests the "Push" step of deploy-staging.yml. Run from anywhere:
#   .github/scripts/push-image-test.sh
# It runs the script of that step as the workflow has it, with a fake
# `docker` and `sleep` first on PATH: no network, no daemon. FAKE_HANG is how
# many of the first pushes never answer.
set -euo pipefail

workflow="$(cd "$(dirname "$0")/../workflows" && pwd)/deploy-staging.yml"
failures=0

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/bin"
REAL_SLEEP=$(command -v sleep)
export REAL_SLEEP
cat > "$tmp/bin/docker" <<'FAKE'
#!/usr/bin/env bash
echo x >> "$PUSHES"
if [ "$(wc -l < "$PUSHES")" -le "$FAKE_HANG" ]; then exec "$REAL_SLEEP" 20; fi
FAKE
cat > "$tmp/bin/sleep" <<'FAKE'
#!/usr/bin/env bash
FAKE
chmod +x "$tmp/bin/docker" "$tmp/bin/sleep"

# The lines under `run: |` of the step named "Push", without their indent.
awk '
  /^      - name: / { push = ($0 == "      - name: Push"); run = 0 }
  push && /^        run: \|$/ { run = 1; next }
  run && /^          / { print substr($0, 11); next }
  run && NF { run = 0 }
' "$workflow" > "$tmp/push.sh"
[ -s "$tmp/push.sh" ] || { echo "FAIL the Push step was not found"; exit 1; }

# check <name> <exit code> <pushes> <hanging pushes>
check() {
  local name=$1 want_code=$2 want_pushes=$3 code=0 pushes start=$SECONDS
  : > "$tmp/pushes"
  env PATH="$tmp/bin:$PATH" PUSHES="$tmp/pushes" FAKE_HANG="$4" PUSH_LIMIT=1s \
    IMAGE=ghcr.io/owner/server SHA=0000 \
    bash -eo pipefail "$tmp/push.sh" > /dev/null 2>&1 || code=$?
  pushes=$(($(wc -l < "$tmp/pushes")))
  # A push that hangs for its 20 seconds would pass the other two checks.
  if [ "$code" = "$want_code" ] && [ "$pushes" = "$want_pushes" ] &&
    [ $((SECONDS - start)) -lt 15 ]; then
    echo "ok   $name"
  else
    echo "FAIL $name (exit $code, $pushes pushes, $((SECONDS - start)) s)"
    failures=$((failures + 1))
  fi
}

check "a good push runs once" 0 1 0
check "a hung push is stopped and tried again" 0 2 1
check "three hung pushes fail the step" 1 3 3

if [ "$failures" -ne 0 ]; then
  echo "$failures failure(s)"
  exit 1
fi
echo "all passed"
