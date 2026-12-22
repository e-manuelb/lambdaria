#!/usr/bin/env bash
# Tests that every service of deploy/staging/compose.yml has a log size limit
# with rotation, as Compose itself reads the file. Run from anywhere:
#   .github/scripts/compose-logs-test.sh
# Needs `docker compose` (only `config`, so no daemon) and `jq`. It works on a
# copy of the file, with throwaway env files: never the VM's real ones.
set -euo pipefail

compose="$(cd "$(dirname "$0")/../../deploy/staging" && pwd)/compose.yml"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cp "$compose" "$tmp/compose.yml"
printf 'POSTGRES_USER=fake\nPOSTGRES_PASSWORD=fake\nPOSTGRES_DB=fake\n' > "$tmp/db.env"
: > "$tmp/server.env"
: > "$tmp/backup.env"

# `--profile '*'` includes the services behind a profile (`import`).
config=$(IMAGE_TAG=0000 docker compose -f "$tmp/compose.yml" --profile '*' config --format json)

jq -r '.services | to_entries[] |
  "\(.key) driver=\(.value.logging.driver) max-size=\(.value.logging.options["max-size"]) max-file=\(.value.logging.options["max-file"])"' \
  <<< "$config"

# `local` and `json-file` rotate only with these options set; two files at
# least, so a rotation does not leave an empty log.
if ! jq -e '(.services | length) > 0 and all(.services[];
    .logging.driver == "json-file"
    and ((.logging.options["max-size"] // "") | test("^[1-9][0-9]*[km]$"))
    and ((.logging.options["max-file"] // "0") | tonumber) >= 2)' <<< "$config" > /dev/null; then
  echo "FAIL a service has no log size limit with rotation"
  exit 1
fi
echo "all passed"
