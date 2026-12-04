#!/bin/sh
# Daily PostgreSQL backup to Cloudflare R2 (spec 12.5; M2 plan, Task 21).
#
# Runs in the `backup` service of compose.yml (the postgres image, so
# pg_dump has the server's exact version, plus the rclone binary). Each run:
#
#   1. pg_dump of the whole database, gzipped, named by the UTC date:
#      db/lambdaria-YYYY-MM-DD.sql.gz (a second run on the same day
#      overwrites that day's dump);
#   2. upload to the bucket with rclone, then check that the object in the
#      bucket has the size of the local file;
#   3. only after that check: delete this script's own dumps (exactly the
#      name pattern above, directly under db/) whose date is more than 30
#      days before today. Nothing else in the bucket is ever deleted.
#
# Usage:
#   backup.sh        a backup now (at service start), then one every 24 h;
#                    after a failure the next try is 1 h later
#   backup.sh once   a single backup; exits non-zero if it failed
#   backup.sh fetch YYYY-MM-DD
#                    writes that day's dump (gzipped) to stdout, for a
#                    restore (docs/deploy.md, "Restoring a backup")
#
# Settings (environment; compose reads them from db.env and backup.env):
#   POSTGRES_USER, POSTGRES_PASSWORD, POSTGRES_DB   from db.env, the same
#       credentials the database was created with
#   PGHOST                  database host (default: db, the compose service)
#   BACKUP_R2_ACCOUNT_ID, BACKUP_R2_ACCESS_KEY_ID,
#   BACKUP_R2_SECRET_ACCESS_KEY, BACKUP_R2_BUCKET   from backup.env; if any is
#       empty, the script only logs "backups not configured" once a day
#   BACKUP_S3_ENDPOINT      overrides the R2 endpoint (the local MinIO test)
#   BACKUP_RCLONE           path of the rclone binary (default: rclone)
#
# Nothing here prints a secret: rclone and pg_dump errors pass through
# `redact` first, and the account id (part of the R2 endpoint) is redacted
# too.
set -eu

prefix=db
# The only object names this script creates, and the only ones it deletes.
name_pattern='^lambdaria-[0-9]{4}-[0-9]{2}-[0-9]{2}[.]sql[.]gz$'
keep_days=30
every_seconds=86400
retry_seconds=3600
rclone=${BACKUP_RCLONE:-rclone}

log() {
  printf '%s backup: %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$*"
}

# Replaces every secret value in stdin with [redacted]. awk reads the values
# from its environment, so they never appear on a command line, and index()
# matches them as plain text, not as patterns.
redact() {
  awk '
    BEGIN { split("BACKUP_R2_ACCOUNT_ID BACKUP_R2_ACCESS_KEY_ID BACKUP_R2_SECRET_ACCESS_KEY POSTGRES_PASSWORD", names, " ") }
    {
      for (i in names) {
        secret = ENVIRON[names[i]]
        if (secret == "") continue
        out = ""; rest = $0
        while ((p = index(rest, secret)) > 0) {
          out = out substr(rest, 1, p - 1) "[redacted]"
          rest = substr(rest, p + length(secret))
        }
        $0 = out rest
      }
      print
    }'
}

# Logs a failure with the last lines of an error file, redacted, on one line.
fail() {
  log "FAILED: $1: $(tail -n 3 "$2" | redact | tr '\n' ' ')"
}

configured() {
  [ -n "${BACKUP_R2_ACCOUNT_ID:-}" ] && [ -n "${BACKUP_R2_ACCESS_KEY_ID:-}" ] &&
    [ -n "${BACKUP_R2_SECRET_ACCESS_KEY:-}" ] && [ -n "${BACKUP_R2_BUCKET:-}" ]
}

# rclone and pg_dump read their settings from the environment, never from
# the command line (where `ps` would show them). The remote is called "r2".
setup() {
  export RCLONE_CONFIG_R2_TYPE=s3
  export RCLONE_CONFIG_R2_PROVIDER=Cloudflare
  export RCLONE_CONFIG_R2_ACCESS_KEY_ID="$BACKUP_R2_ACCESS_KEY_ID"
  export RCLONE_CONFIG_R2_SECRET_ACCESS_KEY="$BACKUP_R2_SECRET_ACCESS_KEY"
  export RCLONE_CONFIG_R2_ENDPOINT="${BACKUP_S3_ENDPOINT:-https://${BACKUP_R2_ACCOUNT_ID}.r2.cloudflarestorage.com}"
  # The R2 token may only read and write objects in the bucket: don't try
  # to create the bucket.
  export RCLONE_CONFIG_R2_NO_CHECK_BUCKET=true
  # No rclone.conf: everything is in the variables above.
  export RCLONE_CONFIG=/dev/null
  export PGHOST="${PGHOST:-db}"
  export PGUSER="${POSTGRES_USER:-}"
  export PGPASSWORD="${POSTGRES_PASSWORD:-}"
  export PGDATABASE="${POSTGRES_DB:-}"
}

# Deletes this script's dumps older than keep_days. The date is read from
# the name, not from the object's timestamp. ISO dates without the dashes
# (YYYYMMDD) compare correctly as numbers: strictly smaller than the cutoff
# means more than keep_days old (30 days old stays, 31 goes).
prune() {
  work=$1
  now=$(date -u +%s)
  cutoff=$(date -u -d "@$((now - keep_days * 86400))" +%Y%m%d)
  # --files-only, without --recursive: only names directly under db/.
  if ! "$rclone" lsf --files-only "r2:$BACKUP_R2_BUCKET/$prefix/" > "$work/list" 2> "$work/err"; then
    fail "listing $prefix/ for pruning" "$work/err"
    return 1
  fi
  grep -E "$name_pattern" "$work/list" > "$work/dumps" || true
  prune_status=0
  while read -r name; do
    day=$(printf '%s\n' "$name" | sed 's/^lambdaria-\([0-9-]*\)[.]sql[.]gz$/\1/' | tr -d '-')
    if [ "$day" -lt "$cutoff" ]; then
      if "$rclone" deletefile "r2:$BACKUP_R2_BUCKET/$prefix/$name" 2> "$work/err"; then
        log "pruned $prefix/$name"
      else
        fail "deleting $prefix/$name" "$work/err"
        prune_status=1
      fi
    fi
  done < "$work/dumps"
  return "$prune_status"
}

# One backup. Returns non-zero, after logging why, if any step failed.
# (`set -e` does not apply inside a function called from an `if`, so every
# step is checked explicitly.)
backup_once() {
  work=$(mktemp -d)
  status=0
  backup_steps "$work" || status=1
  rm -rf "$work"
  return "$status"
}

backup_steps() {
  work=$1
  object="$prefix/lambdaria-$(date -u +%Y-%m-%d).sql.gz"
  # Plain SQL, without owners and grants, so it restores into any empty
  # database with `psql` (docs/deploy.md, "Restoring a backup").
  if ! pg_dump --no-owner --no-privileges > "$work/dump.sql" 2> "$work/err"; then
    fail "pg_dump" "$work/err"
    return 1
  fi
  if ! gzip "$work/dump.sql" 2> "$work/err"; then
    fail "gzip" "$work/err"
    return 1
  fi
  size=$(wc -c < "$work/dump.sql.gz" | tr -d ' ')

  if ! "$rclone" copyto "$work/dump.sql.gz" "r2:$BACKUP_R2_BUCKET/$object" 2> "$work/err"; then
    fail "upload of $object (nothing was pruned)" "$work/err"
    return 1
  fi
  # rclone already compares checksums after the upload; this also checks
  # that the object is really there, with the right size, before pruning.
  if ! remote_size=$("$rclone" lsf --format s "r2:$BACKUP_R2_BUCKET/$object" 2> "$work/err"); then
    fail "checking $object (nothing was pruned)" "$work/err"
    return 1
  fi
  if [ "$remote_size" != "$size" ]; then
    log "FAILED: $object is ${remote_size:-missing} bytes in the bucket, $size locally (nothing was pruned)"
    return 1
  fi
  log "uploaded $object $size"

  prune "$work"
}

if [ "${1:-}" = fetch ]; then
  # Messages go to stderr: stdout is the dump.
  day=${2:-}
  if ! printf '%s\n' "$day" | grep -Eq '^[0-9]{4}-[0-9]{2}-[0-9]{2}$'; then
    log "usage: backup.sh fetch YYYY-MM-DD" >&2
    exit 2
  fi
  if ! configured; then
    log "backups not configured" >&2
    exit 1
  fi
  setup
  work=$(mktemp -d)
  status=0
  # `rclone cat` of a missing object prints nothing and exits 0, so a wrong
  # date would look like an empty dump. Check the object's size first.
  # Listing the folder (not the object) works the same on every S3 backend.
  if ! "$rclone" lsf --files-only --format ps "r2:$BACKUP_R2_BUCKET/$prefix/" > "$work/list" 2> "$work/err"; then
    fail "listing $prefix/" "$work/err" >&2
    rm -rf "$work"
    exit 1
  fi
  size=$(grep "^lambdaria-$day\.sql\.gz;" "$work/list" | cut -d ';' -f 2)
  if [ -z "$size" ] || [ "$size" -eq 0 ]; then
    log "no dump for $day" >&2
    rm -rf "$work"
    exit 1
  fi
  if ! "$rclone" cat "r2:$BACKUP_R2_BUCKET/$prefix/lambdaria-$day.sql.gz" 2> "$work/err"; then
    fail "fetching $prefix/lambdaria-$day.sql.gz" "$work/err" >&2
    status=1
  fi
  rm -rf "$work"
  exit "$status"
fi

if [ "${1:-}" = once ]; then
  if ! configured; then
    log "backups not configured"
    exit 0
  fi
  setup
  backup_once
  exit
fi

# The service: a backup at start, so a new deploy produces one at once,
# then every 24 h. A plain sleep loop: no cron daemon to run or configure.
while :; do
  if ! configured; then
    log "backups not configured"
    sleep "$every_seconds"
  else
    setup
    if backup_once; then
      sleep "$every_seconds"
    else
      log "next try in 1 h"
      sleep "$retry_seconds"
    fi
  fi
done
