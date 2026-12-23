#!/usr/bin/env bash
# Tests the image cleanup of deploy-staging.yml. Run from anywhere:
#   .github/scripts/image-cleanup-test.sh
# It runs the step "Remove old server images" and the lines of "Validate and
# install the configuration" as the workflow has them, with fake `ssh` (runs
# the command here) and `docker` (a simulated image list) first on PATH: no
# network, no VM, no daemon.
set -euo pipefail

workflow="$(cd "$(dirname "$0")/../workflows" && pwd)/deploy-staging.yml"
failures=0

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/bin" "$tmp/vm"

# The remote command runs locally, with /opt/lambdaria moved into $tmp/vm.
cat > "$tmp/bin/ssh" <<'FAKE'
#!/usr/bin/env bash
shift # the host
command=${1//\/opt\/lambdaria/$VM}
case "$command" in
  "bash -s"*) sed "s|/opt/lambdaria|$VM|g" | bash -c "$command" ;;
  *install.sh*) ;;
  *) bash -c "$command" ;;
esac
FAKE

# $VM/images has one "created|id|tag" line per tag, $VM/containers the image
# id of each container. FAKE_FAIL is a tag whose `rmi` fails.
cat > "$tmp/bin/docker" <<'FAKE'
#!/usr/bin/env bash
case "$1 $2" in
  "image ls") cat "$VM/images" ;;
  "ps --all") cat "$VM/containers" ;;
  "inspect --format") shift 3; printf '%s\n' "$@" ;;
  rmi\ *)
    [ $# = 2 ] || { echo "unexpected rmi arguments: $*" >&2; exit 2; }
    if [ "${2##*:}" = "${FAKE_FAIL:-}" ]; then echo "conflict" >&2; exit 1; fi
    echo "${2##*:}" >> "$VM/removed" ;;
  *) echo "unexpected docker $*" >&2; exit 2 ;;
esac
FAKE
chmod +x "$tmp/bin/ssh" "$tmp/bin/docker"

# step <name>: the lines under `run: |` of that step, without their indent.
step() {
  awk -v want="      - name: $1" '
    /^      - name: / { found = ($0 == want); run = 0 }
    found && /^        run: \|$/ { run = 1; next }
    run && /^          / { print substr($0, 11); next }
    run && /^$/ { print; next }
    run { run = 0 }
  ' "$workflow"
}
step "Remove old server images" > "$tmp/cleanup.sh"
step "Validate and install the configuration" > "$tmp/install.sh"
[ -s "$tmp/cleanup.sh" ] && [ -s "$tmp/install.sh" ] ||
  { echo "FAIL the steps were not found"; exit 1; }

# images <count>: tags v01 (oldest) to vNN, listed out of order on purpose.
images() {
  local i
  for i in $(seq 1 "$1"); do
    printf '2026-12-%02d 10:00:00 +0000 UTC|sha256:%02d|v%02d\n' "$i" "$i" "$i"
  done | sort -t'|' -k2 -R
}

# check <name> <previous tag> <tags removed> [warns]
check() {
  local name=$1 want=$3 want_warning=${4:-} code=0 removed warned=
  : > "$tmp/vm/removed"
  env PATH="$tmp/bin:$PATH" VM="$tmp/vm" PREVIOUS_TAG="$2" \
    bash -eo pipefail "$tmp/cleanup.sh" > "$tmp/log" 2>&1 || code=$?
  removed=$(sort "$tmp/vm/removed" | xargs)
  if grep -q '^::warning::' "$tmp/log"; then warned=warns; fi
  if [ "$code" = 0 ] && [ "$removed" = "$want" ] && [ "$warned" = "$want_warning" ]; then
    echo "ok   $name (removed: ${removed:-nothing})"
  else
    echo "FAIL $name (exit $code, removed: ${removed:-nothing}, ${warned:-no warning})"
    cat "$tmp/log"
    failures=$((failures + 1))
  fi
}

echo "IMAGE_TAG=v15" > "$tmp/vm/.env"
echo sha256:15 > "$tmp/vm/containers"

images 8 > "$tmp/vm/images"
echo "IMAGE_TAG=v08" > "$tmp/vm/.env"
check "fewer than 10 images" v07 ""

echo "IMAGE_TAG=v15" > "$tmp/vm/.env"
images 15 > "$tmp/vm/images"
check "keeps the 10 newest" v14 "v01 v02 v03 v04 v05"
check "previous outside the 10 newest" v02 "v01 v03 v04 v05"
check "no previous tag" "" "v01 v02 v03 v04 v05"

echo "IMAGE_TAG=v01" > "$tmp/vm/.env"
echo sha256:03 > "$tmp/vm/containers"
check "in use outside the 10 newest" v02 "v04 v05"

echo "IMAGE_TAG=v15" > "$tmp/vm/.env"
echo sha256:15 > "$tmp/vm/containers"
{
  images 15
  echo "2026-12-02 10:00:00 +0000 UTC|sha256:02|kept-too"
  echo "2026-12-15 10:00:00 +0000 UTC|sha256:15|latest"
  echo "2026-12-04 10:00:00 +0000 UTC|sha256:04|old-alias"
  echo "2026-12-20 10:00:00 +0000 UTC|sha256:99|<none>"
} > "$tmp/vm/images"
check "several tags on one image, and an untagged one" v02 "old-alias v01 v03 v04 v05"

images 15 > "$tmp/vm/images"
FAKE_FAIL=v03 check "an rmi failure only warns, the rest goes" v14 "v01 v02 v04 v05" warns

mv "$tmp/vm/.env" "$tmp/vm/env.saved"
check "no .env: warns and removes nothing" "" "" warns

# previous <name> <want>: the output the install step writes.
previous() {
  local got
  : > "$tmp/output"
  env PATH="$tmp/bin:$PATH" VM="$tmp/vm" SHA=new GITHUB_OUTPUT="$tmp/output" \
    bash -eo pipefail "$tmp/install.sh" > "$tmp/log" 2>&1 || true
  got=$(cat "$tmp/output")
  if [ "$got" = "previous_tag=$2" ] && grep -qx 'IMAGE_TAG=new' "$tmp/vm/.env"; then
    echo "ok   $1 ($got)"
  else
    echo "FAIL $1 ($got)"
    cat "$tmp/log"
    failures=$((failures + 1))
  fi
}
rm -f "$tmp/vm/.env"
previous "first deploy, without .env" ""
echo "IMAGE_TAG=abc123" > "$tmp/vm/.env"
previous "the tag before the overwrite" abc123
echo "IMAGE_TAG=a'; rm x" > "$tmp/vm/.env"
previous "a value that is not a tag is dropped" ""

[ "$failures" = 0 ]
