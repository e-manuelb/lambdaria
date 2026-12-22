#!/usr/bin/env bash
# Tests that deploy-staging.yml refuses a bad setting before anything is sent
# to the VM. Run from anywhere:
#   .github/scripts/deploy-settings-test.sh
# It runs the scripts of the `server` job, in order and as the workflow has
# them, up to the last step that uploads settings, with fake `ssh` and `scp`
# first on PATH that only record their calls: no network, no VM. As in
# Actions, the first failing step ends the run.
set -euo pipefail

workflow="$(cd "$(dirname "$0")/../workflows" && pwd)/deploy-staging.yml"
failures=0

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/bin" "$tmp/steps"
for tool in ssh scp; do
  cat > "$tmp/bin/$tool" <<'FAKE'
#!/usr/bin/env bash
echo "${0##*/} $*" >> "$CALLS"
if [ ! -t 0 ]; then cat > /dev/null; fi
FAKE
  chmod +x "$tmp/bin/$tool"
done

# One file per `run:` script of the server job, numbered in workflow order.
# Left out: the two steps before the check that only call a script of their
# own and change nothing on the VM (SSH setup, deploy gate).
awk -v dir="$tmp/steps" '
  /^  [a-z]+:$/ { server = ($0 == "  server:"); run = 0 }
  !server || done { next }
  /^      - name: / {
    name = substr($0, 15); run = 0
    if (last) done = 1
    if (name == "Upload the backup settings") last = 1
    skip = (name == "Configure SSH" || name == "Check that this commit may be published")
    next
  }
  skip { next }
  /^        run: \|$/ { run = 1; file = sprintf("%s/%02d", dir, ++n); next }
  /^        run: / { file = sprintf("%s/%02d", dir, ++n); print substr($0, 14) > file; next }
  run && /^          / { print substr($0, 11) > file; next }
  run && NF { run = 0 }
  END { if (!last) exit 1 }
' "$workflow" || { echo "FAIL the step \"Upload the backup settings\" was not found"; exit 1; }
steps=("$tmp"/steps/*)
if [ "${#steps[@]}" -lt 4 ]; then
  echo "FAIL the steps of the server job were not found"
  exit 1
fi

# check <name> <pass|fail> [VARIABLE=value]: runs the steps with valid
# settings, one of them replaced.
check() {
  local name=$1 want=$2 code=0 calls step
  shift 2
  : > "$tmp/calls"
  for step in "${steps[@]}"; do
    env PATH="$tmp/bin:$PATH" CALLS="$tmp/calls" \
      GH_CLIENT_ID=Iv1.abc GH_CLIENT_SECRET=abc123 LOGIN_ALLOWLIST='*' OWNERS=1 \
      ORIGIN_CERT=cert ORIGIN_KEY=key \
      R2_ACCOUNT_ID=abc123 R2_ACCESS_KEY_ID=abc123 R2_SECRET_ACCESS_KEY=abc123 \
      R2_BUCKET=lambdaria-staging-backups "$@" \
      bash -eo pipefail "$step" > /dev/null 2>&1 < /dev/null || { code=$?; break; }
  done
  calls=$(($(wc -l < "$tmp/calls")))
  if { [ "$want" = pass ] && [ "$code" = 0 ] && [ "$calls" -gt 0 ]; } ||
    { [ "$want" = fail ] && [ "$code" != 0 ] && [ "$calls" = 0 ]; }; then
    echo "ok   $name"
  else
    echo "FAIL $name (exit $code, $calls calls to the VM)"
    failures=$((failures + 1))
  fi
}

check "valid settings are uploaded" pass
check "empty backup settings are uploaded" pass R2_ACCOUNT_ID= R2_ACCESS_KEY_ID= R2_SECRET_ACCESS_KEY= R2_BUCKET=
check "a trailing newline is accepted" pass R2_BUCKET=$'bucket\n'
check "bad R2 account id: nothing sent" fail R2_ACCOUNT_ID='a b'
# shellcheck disable=SC2016 # A literal `$`, on purpose.
check "bad R2 access key id: nothing sent" fail R2_ACCESS_KEY_ID='a$b'
check "bad R2 secret key: nothing sent" fail R2_SECRET_ACCESS_KEY=$'a\nb'
check "bad R2 bucket: nothing sent" fail R2_BUCKET=Upper_Case
check "bad login allowlist: nothing sent" fail LOGIN_ALLOWLIST=name
check "too large owner id: nothing sent" fail OWNERS=9223372036854775808

if [ "$failures" -ne 0 ]; then
  echo "$failures failure(s)"
  exit 1
fi
echo "all passed"
