#!/usr/bin/env bash
# Tests that deploy-staging.yml refuses a bad setting before anything is sent
# to the VM. Run from anywhere:
#   .github/scripts/deploy-settings-test.sh
# First it checks the shape of the `server` job: nothing may skip the settings
# check or upload before it. Then it runs the scripts of that job, in order
# and as the workflow has them, up to the last step that uploads settings,
# with fake `ssh` and `scp` first on PATH that only record their calls: no
# network, no VM. As in Actions, each step gets only the variables its own
# `env:` block declares, with a fake value for the secret named there, and the
# first failing step ends the run. The steps run with `bash -x`, and no secret
# value may show in the output. Needs `yq` (mikefarah) and `jq`, both on
# GitHub's runners.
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

# shape_problem <workflow>: prints what could skip the settings check, or
# upload before it (or after it failed) in job `server`, or deploy the client
# although that job failed. Prints nothing for a good workflow.
# The file is read as YAML, so quoted keys, flow style and anchors are seen.
shape_problem() {
  yq -o=json 'explode(.)' "$1" | jq -r '
    def only($allowed): (keys - $allowed) == [];
    .defaults as $defaults | .jobs.client as $client | .jobs.server as $job | $job.steps as $steps |
    if $defaults != {run: {shell: "bash"}} then
      "the default shell is not bash"
    elif ($job | only(["name", "needs", "runs-on", "timeout-minutes",
        "permissions", "steps"]) | not) then
      "job server has a key such as `if` or `continue-on-error`"
    elif ($steps[0] | only(["uses", "with"]) and
        ((.uses // "") | test("^actions/checkout@[0-9a-f]{40}$")) | not) then
      "the first step is not just the checkout"
    elif ($steps[1] | only(["name", "env", "run"]) and
        .name == "Configure SSH" and
        .run == ".github/scripts/staging-ssh.sh" | not) then
      "the second step is not just the SSH setup"
    elif ($steps[2] | only(["name", "id", "run"]) and
        .name == "Check that this commit may be published" and
        .run == "result=$(.github/scripts/deploy-gate.sh) || { echo \"$result\"; exit 1; }\necho \"$result\"\ngrep -E '\''^quiz_before=[0-9]*$'\'' <<< \"$result\" >> \"$GITHUB_OUTPUT\"\n" | not) then
      "the third step is not just the deploy gate"
    elif ($steps[3] | only(["name", "env", "run"]) and
        .name == "Check the server settings" | not) then
      "the fourth step is not the settings check, or has a key such as `if`"
    elif any($steps[]; has("if") and
        . != {name: "Remove SSH files", if: "always()", run: "rm -rf ~/.ssh"}) then
      "a step has `if`, so it could run after the check failed"
    elif ($client.needs != "server" or ($client | has("if"))) then
      "job client could deploy although job server failed"
    else empty end'
}

problem=$(shape_problem "$workflow")
if [ -n "$problem" ]; then
  echo "FAIL $problem"
  exit 1
fi
echo "ok   nothing can skip the settings check or upload before it"

# rejects <name> <yq edit>: the shape check must see this change.
rejects() {
  yq "$2" "$workflow" > "$tmp/mutant.yml"
  if [ -n "$(shape_problem "$tmp/mutant.yml")" ]; then
    echo "ok   refused: $1"
  else
    echo "FAIL not refused: $1"
    failures=$((failures + 1))
  fi
}

s=.jobs.server.steps
rejects "checkout step with an extra key" "${s}[0].env.A = \"b\""
rejects "checkout not pinned to a commit" "${s}[0].uses = \"actions/checkout@v4\""
rejects "SSH setup with another shell" "${s}[1].shell = \"true {0}\""
rejects "SSH setup with another name" "${s}[1].name = \"Other\""
rejects "deploy gate with another shell" "${s}[2].shell = \"true {0}\""
rejects "deploy gate with another name" "${s}[2].name = \"Other\""
rejects "check with if: false" "${s}[3].if = false"
rejects "check with continue-on-error" "${s}[3].\"continue-on-error\" = true"
rejects "check with another shell" "${s}[3].shell = \"true {0}\""
rejects "another default shell" '.defaults.run.shell = "bash {0}"'
rejects "job with if" '.jobs.server.if = false'
rejects "job with continue-on-error" '.jobs.server."continue-on-error" = true'
rejects "unnamed uses step before the check" \
  "$s |= .[0:1] + [{\"uses\": \"example/upload@v1\"}] + .[1:]"
rejects "unnamed scp before the check" \
  "$s |= .[0:3] + [{\"run\": \"scp a staging:b\"}] + .[3:]"
rejects "named scp before the check" \
  "$s |= .[0:3] + [{\"name\": \"Copy\", \"run\": \"scp a staging:b\"}] + .[3:]"
rejects "scp added to the SSH setup" "${s}[1].run += \"; scp a staging:b\""
rejects "scp added to the deploy gate" "${s}[2].run += \"scp a staging:b\""
rejects "upload that runs after a failed check" "${s}[4].if = \"always()\""
rejects "client deploy after a failed server job" '.jobs.client.if = "always()"'
rejects "client deploy without the server job" 'del(.jobs.client.needs)'

# One file per `run:` script, from the settings check to the last upload of
# settings, and next to it NN.env with the step's `VARIABLE SECRET_NAME` pairs.
yq -o=json 'explode(.)' "$workflow" > "$tmp/workflow.json"
last=$(jq '.jobs.server.steps | map(.name == "Upload the backup settings") | index(true)' "$tmp/workflow.json")
if [ "$last" = null ] || [ "$last" -lt 4 ]; then
  echo "FAIL the steps of the server job up to \"Upload the backup settings\" were not found"
  exit 1
fi
steps=()
for ((i = 3; i <= last; i++)); do
  step="$tmp/steps/$(printf '%02d' "$i")"
  jq -er ".jobs.server.steps[$i].run" "$tmp/workflow.json" > "$step" ||
    { echo "FAIL step $i of the server job has no script"; exit 1; }
  jq -r ".jobs.server.steps[$i].env // {} | to_entries[] |
    (.value | capture(\"^\\\\$\\\\{\\\\{ secrets\\\\.(?<s>[A-Z0-9_]+) \\\\}\\\\}$\").s) as \$secret |
    \"\\(.key) \\(\$secret)\"" "$tmp/workflow.json" > "$step.env"
  if [ "$(wc -l < "$step.env")" -ne "$(jq ".jobs.server.steps[$i].env // {} | length" "$tmp/workflow.json")" ]; then
    echo "FAIL step $i has an env value that is not a secret, unknown to this test"
    exit 1
  fi
  steps+=("$step")
done

# One SECRET_NAME=value per secret the steps may read; all valid.
valid=(
  STAGING_GITHUB_CLIENT_ID=Iv1.0123456789abcdef
  STAGING_GITHUB_CLIENT_SECRET=0123456789abcdef0123456789abcdef01234567
  STAGING_LOGIN_ALLOWLIST='*'
  STAGING_OWNERS=1
  STAGING_HOLD_KEYS="$(printf '5e%.0s' {1..32})"
  STAGING_ORIGIN_CERT=fake-origin-cert
  STAGING_ORIGIN_KEY=fake-origin-key
  STAGING_R2_ACCOUNT_ID=fakeaccount1
  STAGING_R2_ACCESS_KEY_ID=fakeaccess1
  STAGING_R2_SECRET_ACCESS_KEY=fakesecret1
  STAGING_R2_BUCKET=lambdaria-staging-backups
)

# leaked <value>...: whether a line of one of these values is in the output of
# the last run. Very short values (`*`, `1`) would match by chance.
leaked() {
  local value line
  for value in "$@"; do
    while IFS= read -r line; do
      if [ "${#line}" -ge 6 ] && grep -qF -- "$line" "$tmp/output"; then
        return 0
      fi
    done <<< "$value"
  done
  return 1
}

# check <name> <pass|fail> [SECRET_NAME=value]...: runs the steps with valid
# secrets, some of them replaced. A failing run must name the (first) replaced
# secret in its error; no run may print a value.
check() {
  local name=$1 want=$2 code=0 calls step variable secret pair value found
  local -a vars values
  shift 2
  : > "$tmp/calls"
  : > "$tmp/output"
  values=()
  for pair in "${valid[@]}" "$@"; do
    values+=("${pair#*=}")
  done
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
      bash -xeo pipefail "$step" >> "$tmp/output" 2>&1 < /dev/null || { code=$?; break; }
  done
  calls=$(($(wc -l < "$tmp/calls")))
  if leaked "${values[@]}"; then
    echo "FAIL $name (a secret value is in the output)"
    failures=$((failures + 1))
  elif { [ "$want" = pass ] && [ "$code" = 0 ] && [ "$calls" -gt 0 ]; } ||
    { [ "$want" = fail ] && [ "$code" != 0 ] && [ "$calls" = 0 ] &&
      grep -q "^::error::${1%%=*} " "$tmp/output"; }; then
    echo "ok   $name"
  else
    echo "FAIL $name (exit $code, $calls calls to the VM)"
    failures=$((failures + 1))
  fi
}

# ids <count>: that many ids, separated by commas.
ids() {
  seq -s, 1001 "$((1000 + $1))" | sed 's/,$//'
}

check "valid settings are uploaded" pass
check "empty backup settings are uploaded" pass STAGING_R2_ACCOUNT_ID= STAGING_R2_ACCESS_KEY_ID= STAGING_R2_SECRET_ACCESS_KEY= STAGING_R2_BUCKET=
check "a trailing newline is accepted" pass STAGING_R2_BUCKET=$'fake-bucket\n'
check "bad R2 account id: nothing sent" fail STAGING_R2_ACCOUNT_ID='bad account'
# shellcheck disable=SC2016 # A literal `$`, on purpose.
check "bad R2 access key id: nothing sent" fail STAGING_R2_ACCESS_KEY_ID='bad$access'
check "bad R2 secret key: nothing sent" fail STAGING_R2_SECRET_ACCESS_KEY=$'first-half\nsecond-half'
check "bad R2 bucket: nothing sent" fail STAGING_R2_BUCKET=Upper_Case_Bucket
check "bad login allowlist: nothing sent" fail STAGING_LOGIN_ALLOWLIST=somebody
check "too large owner id: nothing sent" fail STAGING_OWNERS=9223372036854775808
check "no hold key is accepted" pass STAGING_HOLD_KEYS=
check "two hold keys are accepted" pass STAGING_HOLD_KEYS="$(printf '5e%.0s' {1..32}), $(printf 'A7%.0s' {1..32})"
check "short hold key: nothing sent" fail STAGING_HOLD_KEYS="$(printf '5e%.0s' {1..31})"
check "hold key that is not hex: nothing sent" fail STAGING_HOLD_KEYS="$(printf 'zz%.0s' {1..32})"
check "a 20-character client id is accepted" pass STAGING_GITHUB_CLIENT_ID=Ov23liAbCdEf01234567
check "no GitHub app is accepted" pass STAGING_GITHUB_CLIENT_ID= STAGING_GITHUB_CLIENT_SECRET=
check "a 64-character client id is accepted" pass STAGING_GITHUB_CLIENT_ID="$(printf 'a%.0s' {1..64})"
check "a 128-character client secret is accepted" pass STAGING_GITHUB_CLIENT_SECRET="$(printf 'a%.0s' {1..128})"
check "bad client id: nothing sent" fail STAGING_GITHUB_CLIENT_ID='client id'
check "too long client id: nothing sent" fail STAGING_GITHUB_CLIENT_ID="$(printf 'a%.0s' {1..65})"
check "bad client secret: nothing sent" fail STAGING_GITHUB_CLIENT_SECRET='secret=value'
check "too long client secret: nothing sent" fail STAGING_GITHUB_CLIENT_SECRET="$(printf 'a%.0s' {1..129})"
check "1000 allowlist ids are accepted" pass STAGING_LOGIN_ALLOWLIST="$(ids 1000)"
check "1001 allowlist ids: nothing sent" fail STAGING_LOGIN_ALLOWLIST="$(ids 1001)"
check "1000 owners are accepted" pass STAGING_OWNERS="$(ids 1000)"
check "1001 owners: nothing sent" fail STAGING_OWNERS="$(ids 1001)"

if [ "$failures" -ne 0 ]; then
  echo "$failures failure(s)"
  exit 1
fi
echo "all passed"
