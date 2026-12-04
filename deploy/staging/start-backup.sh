#!/usr/bin/env bash
# Starts the backup services (backup-tools, then backup) on the VM, after the
# deploy has started the server, the database and Caddy.
#
# The deploy workflow runs it over SSH from the checkout (`ssh staging bash -s
# < deploy/staging/start-backup.sh`), so nothing is uploaded for it. A backup
# problem must never fail the deploy or touch the server: the workflow turns
# a non-zero exit into a warning and carries on. On failure this script
# prints what is needed to find the cause: each backup container's state
# (exit code, whether the kernel's OOM killer ended it), the last log lines
# of both services (backup.sh redacts secrets in its own log), the VM's
# memory and any OOM lines from the kernel log. Never a setting or a secret.
set -uo pipefail

# LAMBDARIA_DIR only for a local test of this script; the VM uses the default.
cd "${LAMBDARIA_DIR:-/opt/lambdaria}" || exit 1

# One line per backup container: status, exit code, OOM kill, memory limit.
containers() {
  docker compose ps --all --quiet backup-tools backup 2>/dev/null \
    | xargs -r docker inspect --format \
      '{{.Name}} status={{.State.Status}} exit={{.State.ExitCode}} oom_killed={{.State.OOMKilled}} mem_limit={{.HostConfig.Memory}} error={{.State.Error}}' \
    || true
}

echo "backup containers before the start:"
containers

# The backup script is a mounted file, so `up -d` does not restart the backup
# service when only the script changed. Restart it: it then also makes a
# backup at once (overwriting today's dump).
since=$(date -u +%Y-%m-%dT%H:%M:%SZ)
if docker compose up -d backup-tools backup && docker compose restart backup; then
  echo "backup service started"
  # Wait up to 2 minutes for the result of the backup made at start, so the
  # deploy log shows it: `uploaded <object> <size>`, `FAILED: ...` (secrets
  # redacted by backup.sh) or `backups not configured`. Only a report: the
  # exit status stays 0 either way.
  for _ in $(seq 1 24); do
    result=$(docker compose logs --no-color --no-log-prefix --since "$since" backup 2>/dev/null \
      | grep -E 'backup: (uploaded|FAILED|backups not configured)' | tail -n 1)
    if [ -n "$result" ]; then
      echo "$result"
      exit 0
    fi
    sleep 5
  done
  echo "no backup result in the log after 2 minutes"
  exit 0
fi

echo "the backup service did not start; diagnostics follow"
containers
docker compose logs --no-color --tail 30 backup-tools backup || true
free -m || true
# Only if this user may read the kernel log without a password; never asks.
sudo -n dmesg 2>/dev/null | grep -iE 'oom|killed process' | tail -n 10 || true
exit 1
