#!/usr/bin/env bash
# Tests that deploy-staging.yml refuses a bad setting before anything is sent
# to the VM. Run from anywhere:
#   .github/scripts/deploy-settings-test.sh
# It runs the scripts of the `server` job, in order and as the workflow has
# them, up to the last step that uploads settings, with fake `ssh` and `scp`
# first on PATH that only record their calls: no network, no VM. As in
# Actions, each step gets only the variables its own `env:` block declares,
# with a fake value for the secret named there, and the first failing step
# ends the run.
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

# One file per `run:` script of the server job, numbered in workflow order,
# and next to it NN.env with the step's `VARIABLE SECRET_NAME` pairs.
# Left out: the two steps before the check that only call a script of their
# own and change nothing on the VM (SSH setup, deploy gate).
awk -v dir="$tmp/steps" '
  function script() { file = sprintf("%s/%02d", dir, ++n); printf "%s", vars > (file ".env") }
  /^  [a-z]+:$/ { server = ($0 == "  server:"); run = env = 0 }
  !server || done { next }
  /^      - name: / {
    name = substr($0, 15); run = env = 0; vars = ""
    if (last) done = 1
    if (name == "Upload the backup settings") last = 1
    skip = (name == "Configure SSH" || name == "Check that this commit may be published")
    next
  }
  skip { next }
  /^        env:$/ { env = 1; run = 0; next }
  env && /^          [A-Z0-9_]+: \$\{\{ secrets\.[A-Z0-9_]+ \}\}$/ {
    variable = $1; sub(/:$/, "", variable)
    secret = $3; sub(/^secrets\./, "", secret)
    vars = vars variable " " secret "\n"; next
  }
  env && /^          / {
    print "FAIL env line that is not a secret, unknown to this test: " $0 > "/dev/stderr"
    bad = 1; exit 1
  }
  { env = 0 }
  /^        run: \|$/ { run = 1; script(); next }
  /^        run: / { run = 0; script(); print substr($0, 14) > file; next }
  run && /^          / { print substr($0, 11) > file; next }
  run && NF { run = 0 }
  END { if (bad || !last) exit 1 }
' "$workflow" || { echo "FAIL the server job's steps up to \"Upload the backup settings\" could not be read"; exit 1; }
steps=("$tmp"/steps/[0-9][0-9])
if [ "${#steps[@]}" -lt 4 ]; then
  echo "FAIL the steps of the server job were not found"
  exit 1
fi

# One SECRET_NAME=value per secret the steps may read; all valid.
valid=(
  STAGING_GITHUB_CLIENT_ID=Iv1.abc
  STAGING_GITHUB_CLIENT_SECRET=abc123
  STAGING_LOGIN_ALLOWLIST='*'
  STAGING_OWNERS=1
  STAGING_HOLD_KEYS="$(printf '5e%.0s' {1..32})"
  STAGING_ORIGIN_CERT=cert
  STAGING_ORIGIN_KEY=key
  STAGING_R2_ACCOUNT_ID=abc123
  STAGING_R2_ACCESS_KEY_ID=abc123
  STAGING_R2_SECRET_ACCESS_KEY=abc123
  STAGING_R2_BUCKET=lambdaria-staging-backups
)

# check <name> <pass|fail> [SECRET_NAME=value]: runs the steps with valid
# secrets, some of them replaced.
check() {
  local name=$1 want=$2 code=0 calls step variable secret pair value found
  local -a vars
  shift 2
  : > "$tmp/calls"
  for step in "${steps[@]}"; do
    vars=("PATH=$tmp/bin:$PATH" "CALLS=$tmp/calls")
    while read -r variable secret; do
      found=
      # The last match wins, so a replacement beats the valid value.
      for pair in "${valid[@]}" "$@"; do
        if [ "${pair%%=*}" = "$secret" ]; then value=${pair#*=} found=1; fi
      done
      if [ -z "$found" ]; then
        echo "FAIL no fake value for the secret $secret"
        exit 1
      fi
      vars+=("$variable=$value")
    done < "$step.env"
    env -i "${vars[@]}" \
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
check "empty backup settings are uploaded" pass STAGING_R2_ACCOUNT_ID= STAGING_R2_ACCESS_KEY_ID= STAGING_R2_SECRET_ACCESS_KEY= STAGING_R2_BUCKET=
check "a trailing newline is accepted" pass STAGING_R2_BUCKET=$'bucket\n'
check "bad R2 account id: nothing sent" fail STAGING_R2_ACCOUNT_ID='a b'
# shellcheck disable=SC2016 # A literal `$`, on purpose.
check "bad R2 access key id: nothing sent" fail STAGING_R2_ACCESS_KEY_ID='a$b'
check "bad R2 secret key: nothing sent" fail STAGING_R2_SECRET_ACCESS_KEY=$'a\nb'
check "bad R2 bucket: nothing sent" fail STAGING_R2_BUCKET=Upper_Case
check "bad login allowlist: nothing sent" fail STAGING_LOGIN_ALLOWLIST=name
check "too large owner id: nothing sent" fail STAGING_OWNERS=9223372036854775808
check "no hold key is accepted" pass STAGING_HOLD_KEYS=
check "two hold keys are accepted" pass STAGING_HOLD_KEYS="$(printf '5e%.0s' {1..32}), $(printf 'A7%.0s' {1..32})"
check "short hold key: nothing sent" fail STAGING_HOLD_KEYS="$(printf '5e%.0s' {1..31})"
check "hold key that is not hex: nothing sent" fail STAGING_HOLD_KEYS="$(printf 'zz%.0s' {1..32})"

if [ "$failures" -ne 0 ]; then
  echo "$failures failure(s)"
  exit 1
fi
echo "all passed"
