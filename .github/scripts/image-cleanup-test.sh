#!/usr/bin/env bash
# Tests the image cleanup of deploy-staging.yml. Run from anywhere:
#   .github/scripts/image-cleanup-test.sh
# It runs the step "Remove old server images" and the lines of "Validate and
# install the configuration" as the workflow has them, with fake `ssh` (runs
# the command here), `docker` (a simulated image list) and `timeout` (60 times
# shorter; macOS has none) first on PATH: no network, no VM, no daemon.
set -euo pipefail

workflow="$(cd "$(dirname "$0")/../workflows" && pwd)/deploy-staging.yml"
failures=0

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/bin" "$tmp/vm"

# The remote command runs locally, with /opt/lambdaria moved into $tmp/vm; its
# exit status goes to $VM/status. FAKE_SSH_HANG: the connection never answers.
cat > "$tmp/bin/ssh" <<'FAKE'
#!/usr/bin/env bash
shift # the host
command=${1//\/opt\/lambdaria/$VM}
case "$command" in
  *"bash -s"*)
    [ -z "${FAKE_SSH_HANG:-}" ] || exec sleep 20
    code=0
    sed "s|/opt/lambdaria|$VM|g" | bash -c "$command" || code=$?
    echo "$code" > "$VM/status"
    exit "$code" ;;
  *install.sh*) ;;
  *) bash -c "$command" ;;
esac
FAKE

# $VM/images has one "created (UTC)|id|tag" line per tag, $VM/containers the
# image id of each container. FAKE_FAIL is a tag whose `rmi` fails; FAKE_HANG
# makes `image ls` hang. Like the real one, `image ls` prints a table without
# --format, short ids without --no-trunc and local dates without TZ=UTC (here
# a zone that left summer time, UTC+1, on 2026-10-25 at 01:00 UTC).
cat > "$tmp/bin/docker" <<'FAKE'
#!/usr/bin/env bash
case "$1 $2" in
  "image ls")
    [ -z "${FAKE_HANG:-}" ] || sleep 20
    shift 2
    trunc=1 format='' repo=''
    while [ $# -gt 0 ]; do
      case $1 in
        --no-trunc) trunc=0 ;;
        --format) format=$2; shift ;;
        -*) echo "unexpected image ls option: $1" >&2; exit 2 ;;
        *) repo=$1 ;;
      esac
      shift
    done
    [ -n "$format" ] || echo "REPOSITORY   TAG   IMAGE ID   CREATED   SIZE"
    while IFS='|' read -r created id tag; do
      if [ "${TZ:-}" != UTC ] && [[ $created < "2026-10-25 01:00" ]]; then
        printf -v hour '%02d' $((10#${created:11:2} + 1))
        created="${created:0:11}${hour}${created:13:6} +0100 BST"
      fi
      if [ "$trunc" = 1 ]; then id=${id#sha256:}; id=${id:0:12}; fi
      if [ -z "$format" ]; then
        echo "$repo   $tag   $id   2 weeks ago   90MB"
        continue
      fi
      line=${format//'{{.CreatedAt}}'/$created}
      line=${line//'{{.ID}}'/$id}
      echo "${line//'{{.Tag}}'/$tag}"
    done < "$VM/images" ;;
  "ps --all") cat "$VM/containers" ;;
  "inspect --format") shift 3; printf '%s\n' "$@" ;;
  rmi\ *)
    [ $# = 2 ] || { echo "unexpected rmi arguments: $*" >&2; exit 2; }
    if [ "${2##*:}" = "${FAKE_FAIL:-}" ]; then echo "conflict" >&2; exit 1; fi
    echo "${2##*:}" >> "$VM/removed" ;;
  *) echo "unexpected docker $*" >&2; exit 2 ;;
esac
FAKE
# timeout [-k <grace>] <duration> <command...>, with both times divided by 60.
# Like GNU timeout: signals the command's process group, also when it is told
# to stop itself, and exits 124 when the time ran out.
cat > "$tmp/bin/timeout" <<'FAKE'
#!/usr/bin/env perl
use strict;
use warnings;
use Time::HiRes qw(alarm);
my $grace = 0;
if (@ARGV && $ARGV[0] eq '-k') { shift; $grace = shift }
my $limit = shift;
defined(my $pid = fork) or die "fork: $!";
if (!$pid) { setpgrp(0, 0); exec @ARGV; die "exec: $!" }
my $expired = 0;
my $stop = sub {
    kill 'TERM', -$pid;
    $SIG{ALRM} = sub { kill 'KILL', -$pid };
    alarm($grace / 60) if $grace;
};
$SIG{TERM} = $stop;
$SIG{ALRM} = sub { $expired = 1; $stop->() };
alarm($limit / 60);
waitpid($pid, 0);
exit($expired ? 124 : $? & 127 ? 128 + ($? & 127) : $? >> 8);
FAKE
chmod +x "$tmp/bin/ssh" "$tmp/bin/docker" "$tmp/bin/timeout"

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

# image_id <number>: a full image id, different in its first 12 characters too.
image_id() { printf 'sha256:%02d%062d' "$((10#$1))" 0; }

# images <count>: tags v01 (oldest) to vNN, listed out of order on purpose.
images() {
  local i
  for i in $(seq 1 "$1"); do
    printf '2026-12-%02d 10:00:00 +0000 UTC|%s|v%02d\n' "$i" "$(image_id "$i")" "$i"
  done | sort -t'|' -k2 -R
}

# check <name> <previous tag> <tags removed> [warns]
check() {
  local name=$1 want=$3 want_warning=${4:-} code=0 removed warned=
  : > "$tmp/vm/removed"
  rm -f "$tmp/vm/status"
  env PATH="$tmp/bin:$PATH" VM="$tmp/vm" PREVIOUS_TAG="$2" TZ=Europe/London \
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
image_id 15 > "$tmp/vm/containers"

images 8 > "$tmp/vm/images"
echo "IMAGE_TAG=v08" > "$tmp/vm/.env"
check "fewer than 10 images" v07 ""

echo "IMAGE_TAG=v15" > "$tmp/vm/.env"
images 15 > "$tmp/vm/images"
check "keeps the 10 newest" v14 "v01 v02 v03 v04 v05"
check "previous outside the 10 newest" v02 "v01 v03 v04 v05"
check "no previous tag" "" "v01 v02 v03 v04 v05"

echo "IMAGE_TAG=v01" > "$tmp/vm/.env"
image_id 03 > "$tmp/vm/containers"
check "in use outside the 10 newest" v02 "v04 v05"

echo "IMAGE_TAG=v15" > "$tmp/vm/.env"
image_id 15 > "$tmp/vm/containers"
{
  images 15
  echo "2026-12-02 10:00:00 +0000 UTC|$(image_id 02)|kept-too"
  echo "2026-12-15 10:00:00 +0000 UTC|$(image_id 15)|latest"
  echo "2026-12-04 10:00:00 +0000 UTC|$(image_id 04)|old-alias"
  echo "2026-12-20 10:00:00 +0000 UTC|$(image_id 99)|<none>"
} > "$tmp/vm/images"
check "several tags on one image, and an untagged one" v02 "old-alias v01 v03 v04 v05"

# The 10th and 11th newest were built 40 minutes apart, across the clock
# change: in local time the older one (v01) looks newer.
{
  echo "2026-10-25 00:30:00 +0000 UTC|$(image_id 01)|v01"
  echo "2026-10-25 01:10:00 +0000 UTC|$(image_id 02)|v02"
  for i in 03 04 05 06 07 08 09 10 11; do
    echo "2026-11-$i 10:00:00 +0000 UTC|$(image_id "$i")|v$i"
  done
} > "$tmp/vm/images"
echo "IMAGE_TAG=v11" > "$tmp/vm/.env"
image_id 11 > "$tmp/vm/containers"
check "sorts by UTC across a clock change" v10 v01

echo "IMAGE_TAG=v15" > "$tmp/vm/.env"
image_id 15 > "$tmp/vm/containers"
images 15 > "$tmp/vm/images"
FAKE_FAIL=v03 check "an rmi failure only warns, the rest goes" v14 "v01 v02 v04 v05" warns

# The limit on the VM stops the script itself (status 124 comes back over ssh).
FAKE_HANG=1 check "a hanging docker is stopped on the VM" v14 "" warns
if [ "$(cat "$tmp/vm/status" 2> /dev/null)" != 124 ]; then
  echo "FAIL the script has no time limit of its own on the VM"
  failures=$((failures + 1))
fi
# The limit on the runner covers a connection that never answers.
started=$SECONDS
FAKE_SSH_HANG=1 check "a hanging ssh is stopped on the runner" v14 "" warns
if [ $((SECONDS - started)) -ge 10 ]; then
  echo "FAIL ssh has no time limit on the runner"
  failures=$((failures + 1))
fi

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
