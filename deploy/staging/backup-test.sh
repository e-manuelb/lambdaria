#!/usr/bin/env bash
# Local test of backup.sh against MinIO, a local S3-compatible server.
# Never talks to R2: the endpoint is always the MinIO container below.
#
#   deploy/staging/backup-test.sh
#
# Needs only Docker. It starts, on a throwaway network: PostgreSQL (the
# staging image, with the server's migrations and some rows), MinIO, and
# runs backup.sh in the same image and the same way as the `backup` service
# of compose.yml. All of it is removed at the end, pass or fail. Checks:
#
#   1. the service mode makes a backup at start: one "uploaded" line;
#   2. the dump restores into a scratch database with the same row count
#      in every table;
#   3. retention: dumps 29 and 30 days old stay, 31 goes, and no other
#      object (other prefix, other names) is touched;
#   4. a failed upload (wrong secret) fails loudly, without printing the
#      secret, and prunes nothing;
#   5. without settings: one "backups not configured" line and no dump.
#
# Exits non-zero at the first failed check.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
migrations="$here/../../crates/server/migrations"

# The same images as compose.yml.
pg_image=$(sed -n 's/^ *image: \(postgres:[^ ]*\)$/\1/p' "$here/compose.yml" | head -n 1)
rclone_image=$(sed -n 's/^ *image: \(rclone\/rclone:[^ ]*\)$/\1/p' "$here/compose.yml" | head -n 1)
# MinIO's own images are no longer published on Docker Hub or Quay;
# Chainguard's build of the same server, pinned. Local tests only.
minio_image=chainguard/minio:latest@sha256:33c0bd052ced5ed23feb802e08c43dc241129ceeccec4182be87fdfb7cccfcf7

run_id="lambdaria-backup-test-$$"
net=$run_id
db=$run_id-db
minio=$run_id-minio
tools=$run_id-tools
service=$run_id-service
bucket=lambdaria-test-backups

# Random throwaway credentials for this run only; check 4 greps for them.
access_key=$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')
secret_key=$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')
account_id=$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')
db_password=$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')

cleanup() {
  docker rm -f "$service" "$db" "$minio" >/dev/null 2>&1 || true
  docker volume rm "$tools" >/dev/null 2>&1 || true
  docker network rm "$net" >/dev/null 2>&1 || true
}
trap cleanup EXIT

step() { printf '\n== %s\n' "$*"; }
pass() { printf 'PASS: %s\n' "$*"; }
die() {
  printf 'FAIL: %s\n' "$*"
  exit 1
}

# rclone against MinIO, from a container on the test network.
s3() {
  docker run --rm -i --network "$net" \
    -e RCLONE_CONFIG=/dev/null \
    -e RCLONE_CONFIG_T_TYPE=s3 -e RCLONE_CONFIG_T_PROVIDER=Minio \
    -e RCLONE_CONFIG_T_ACCESS_KEY_ID="$access_key" \
    -e RCLONE_CONFIG_T_SECRET_ACCESS_KEY="$secret_key" \
    -e RCLONE_CONFIG_T_ENDPOINT="http://$minio:9000" \
    "$rclone_image" "$@"
}

# psql in the database container.
sql() { docker exec -i -e PGPASSWORD="$db_password" "$db" psql -U lambdaria -v ON_ERROR_STOP=1 -qAt "$@"; }

# backup.sh as the backup service runs it: same image, user and mounts.
#   backup [docker run options] -- [backup.sh arguments]
# The docker options come after the defaults, so `-e NAME=value` overrides.
backup() {
  local options=()
  while [ $# -gt 0 ] && [ "$1" != -- ]; do
    options+=("$1")
    shift
  done
  if [ $# -gt 0 ]; then shift; fi
  docker run --rm --init --network "$net" --user postgres \
    -v "$here:/backup:ro" -v "$tools:/tools:ro" \
    -e POSTGRES_USER=lambdaria -e POSTGRES_DB=lambdaria \
    -e POSTGRES_PASSWORD="$db_password" -e PGHOST="$db" \
    -e BACKUP_RCLONE=/tools/rclone \
    -e BACKUP_S3_ENDPOINT="http://$minio:9000" \
    -e BACKUP_R2_ACCOUNT_ID="$account_id" \
    -e BACKUP_R2_ACCESS_KEY_ID="$access_key" \
    -e BACKUP_R2_SECRET_ACCESS_KEY="$secret_key" \
    -e BACKUP_R2_BUCKET="$bucket" \
    ${options[@]+"${options[@]}"} --entrypoint sh "$pg_image" /backup/backup.sh "$@"
}

# The UTC date N days ago, computed in the postgres image (busybox date),
# so the test does not depend on the host's `date` flavour.
days_ago() {
  docker run --rm --entrypoint sh "$pg_image" -c "date -u -d @\$((\$(date -u +%s) - $1 * 86400)) +%Y-%m-%d"
}

step "setup: PostgreSQL, MinIO, rclone"
docker network create "$net" >/dev/null
docker run -d --name "$db" --network "$net" \
  -e POSTGRES_USER=lambdaria -e POSTGRES_DB=lambdaria -e POSTGRES_PASSWORD="$db_password" \
  "$pg_image" >/dev/null
docker run -d --name "$minio" --network "$net" \
  -e MINIO_ROOT_USER="$access_key" -e MINIO_ROOT_PASSWORD="$secret_key" \
  "$minio_image" server /data >/dev/null
# The rclone binary goes into a volume, as the backup-tools service does.
docker run --rm -v "$tools:/tools" --entrypoint cp "$rclone_image" /usr/local/bin/rclone /tools/rclone
for _ in $(seq 1 60); do
  if docker exec "$db" pg_isready -U lambdaria -d lambdaria >/dev/null 2>&1 &&
    sql -c 'select 1' >/dev/null 2>&1; then
    break
  fi
  sleep 1
done
sql -c 'select 1' >/dev/null || die "PostgreSQL did not start"
for _ in $(seq 1 30); do
  s3 mkdir "t:$bucket" >/dev/null 2>&1 && break
  sleep 1
done
grep -q "$bucket" <<< "$(s3 lsd t:)" || die "MinIO did not start"

# The real schema (the server's migrations, in order) and some rows.
for file in "$migrations"/*.sql; do
  sql < "$file"
done
sql <<'SQL'
INSERT INTO accounts (github_id, github_login, display_name, lang)
  SELECT g, 'user' || g, 'User ' || g, 'pt' FROM generate_series(1, 57) g;
INSERT INTO sessions (token_hash, account_id, expires_at)
  SELECT sha256(g::text::bytea), g, now() + interval '30 days' FROM generate_series(1, 23) g;
INSERT INTO messages (room, account_id, text)
  SELECT 'plaza:pt:1', 1 + g % 57, 'message ' || g FROM generate_series(1, 311) g;
INSERT INTO auth_identities (account_id, provider, provider_user_id, login)
  SELECT id, 'github', github_id::text, github_login FROM accounts;
INSERT INTO mutes (muter_id, muted_id) SELECT g, g + 1 FROM generate_series(1, 11) g;
INSERT INTO blocks (blocker_id, blocked_id) SELECT g, g + 2 FROM generate_series(1, 7) g;
INSERT INTO reports (reporter_id, reported_id, room, details)
  SELECT g, g + 3, 'plaza:pt:1', 'report ' || g FROM generate_series(1, 5) g;
INSERT INTO report_messages (report_id, message_id, account_id, text, sent_at)
  SELECT r.id, m.id, m.account_id, m.text, m.created_at
  FROM reports r JOIN messages m ON m.id BETWEEN r.id * 10 AND r.id * 10 + 2;
SQL
echo "seeded: $(sql -c "select count(*) from accounts") accounts, $(sql -c "select count(*) from messages") messages"

today=$(days_ago 0)
object="db/lambdaria-$today.sql.gz"

step "1. backup at service start"
# The service's command (no argument): a backup at once, then sleeps 24 h.
# It runs detached; the check waits for its "uploaded" line, then removes it.
backup -d --name "$service" -- >/dev/null
for _ in $(seq 1 60); do
  log1=$(docker logs "$service" 2>&1)
  grep -q -e uploaded -e FAILED <<< "$log1" && break
  sleep 1
done
docker rm -f "$service" >/dev/null
echo "$log1"
grep -Eq "backup: uploaded $object [0-9]+$" <<< "$log1" || die "no 'uploaded' line"
grep -qx "lambdaria-$today.sql.gz" <<< "$(s3 lsf "t:$bucket/db/")" || die "$object not in the bucket"
pass "uploaded $object"

step "2. restore into a scratch database"
# The commands of docs/deploy.md, "Restoring a backup", with `docker run`
# and `docker exec` in place of `docker compose exec`.
restore_file=$(mktemp)
backup -- fetch "$today" > "$restore_file"
docker exec "$db" sh -c 'createdb -U "$POSTGRES_USER" restore_check'
gunzip -c "$restore_file" | docker exec -i "$db" sh -c 'psql -U "$POSTGRES_USER" -d restore_check -v ON_ERROR_STOP=1 -q' >/dev/null
rm -f "$restore_file"
tables=$(sql -c "select tablename from pg_tables where schemaname = 'public' order by 1")
[ -n "$tables" ] || die "no tables in the source database"
for table in $tables; do
  source_count=$(sql -c "select count(*) from \"$table\"")
  restored_count=$(sql -d restore_check -c "select count(*) from \"$table\"")
  echo "$table: source $source_count, restored $restored_count"
  [ "$source_count" = "$restored_count" ] || die "row counts differ in $table"
done
docker exec "$db" sh -c 'dropdb -U "$POSTGRES_USER" restore_check'
pass "every table has the same row count"

if fetch_err=$(backup -- fetch 2020-01-01 2>&1 > /dev/null); then
  die "fetch of a missing date exited 0"
fi
grep -q "no dump for 2020-01-01" <<< "$fetch_err" || die "no 'no dump' message: $fetch_err"
pass "fetch of a missing date fails with 'no dump for 2020-01-01'"

step "3. retention: 29 and 30 days stay, 31 goes, nothing else is touched"
d29=$(days_ago 29)
d30=$(days_ago 30)
d31=$(days_ago 31)
d90=$(days_ago 90)
keep=(
  "db/lambdaria-$d29.sql.gz"
  "db/lambdaria-$d30.sql.gz"
  # Decoys: never deleted, however old.
  "other/lambdaria-$d90.sql.gz"
  "db/notes.txt"
  "db/lambdaria-$d90.sql.gz.bak"
  "db/lambdaria-$d90.sql"
  "db/old-lambdaria-$d90.sql.gz"
  "db/archive/lambdaria-$d90.sql.gz"
  "lambdaria-$d90.sql.gz"
)
gone=("db/lambdaria-$d31.sql.gz" "db/lambdaria-$d90.sql.gz")
for name in "${keep[@]}" "${gone[@]}"; do
  echo seed | s3 rcat "t:$bucket/$name"
done
backup -- once
listing=$(s3 lsf -R --files-only "t:$bucket")
echo "bucket after the run:"
while read -r line; do echo "  $line"; done <<< "$listing"
for name in "${keep[@]}"; do
  grep -qx "$name" <<< "$listing" || die "$name was deleted"
done
for name in "${gone[@]}"; do
  if grep -qx "$name" <<< "$listing"; then die "$name was not pruned"; fi
done
pass "pruned only ${gone[*]}"

step "4. failed upload: loud, no secret printed, nothing pruned"
echo seed | s3 rcat "t:$bucket/db/lambdaria-$d31.sql.gz"
wrong_secret="wrong$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')"
before=$(s3 lsf -R --files-only "t:$bucket")
status=0
out=$(backup -e BACKUP_R2_SECRET_ACCESS_KEY="$wrong_secret" -- once 2>&1) || status=$?
echo "$out"
echo "exit status: $status"
[ "$status" -ne 0 ] || die "a failed upload exited 0"
grep -q "FAILED: upload of $object" <<< "$out" || die "no FAILED line"
for value in "$wrong_secret" "$access_key" "$account_id" "$db_password"; do
  if grep -qF "$value" <<< "$out"; then die "a secret value appears in the output"; fi
done
[ "$(s3 lsf -R --files-only "t:$bucket")" = "$before" ] || die "the bucket changed"
pass "exit $status, no secret in the output, db/lambdaria-$d31.sql.gz still there"

step "5. not configured: one line, no dump"
before=$(s3 lsf -R --files-only --format pt "t:$bucket")
# The service mode again: one line, then it sleeps for a day.
backup -d --name "$service" -e BACKUP_R2_BUCKET= -- >/dev/null
sleep 5
log5=$(docker logs "$service" 2>&1)
docker rm -f "$service" >/dev/null
echo "$log5"
[ "$(wc -l <<< "$log5" | tr -d ' ')" = 1 ] || die "expected exactly one line"
grep -q "backup: backups not configured$" <<< "$log5" || die "no 'backups not configured' line"
[ "$(s3 lsf -R --files-only --format pt "t:$bucket")" = "$before" ] || die "the bucket changed"
pass "one line, bucket unchanged"

printf '\nAll backup checks passed.\n'
