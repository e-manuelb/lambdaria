#!/usr/bin/env bash
# Tests that every service of deploy/staging/compose.yml has a log size limit
# with rotation, and not an absurd number of files, as Compose itself reads
# the file. Run from anywhere:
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

# services_json <compose file>: the file as Compose reads it. `--profile '*'`
# includes the services behind a profile (`import`).
services_json() {
  IMAGE_TAG=0000 docker compose -f "$1" --profile '*' config --format json
}

# `local` and `json-file` rotate only with these options set; two files at
# least, so a rotation does not leave an empty log, and ten at most, so a
# typo cannot multiply the space the logs take.
limited() {
  jq -e '(.services | length) > 0 and all(.services[];
      .logging.driver == "json-file"
      and ((.logging.options["max-size"] // "") | test("^[1-9][0-9]*[km]$"))
      and ((.logging.options["max-file"] // "0") | tonumber | . >= 2 and . <= 10))' \
    <<< "$1" > /dev/null
}

config=$(services_json "$tmp/compose.yml")

jq -r '.services | to_entries[] |
  "\(.key) driver=\(.value.logging.driver) max-size=\(.value.logging.options["max-size"]) max-file=\(.value.logging.options["max-file"])"' \
  <<< "$config"

if ! limited "$config"; then
  echo "FAIL a service has no log size limit with rotation, or keeps more than 10 files"
  exit 1
fi

# The check itself: it must accept ten files and refuse these numbers.
sed 's/max-file: "3"/max-file: "10"/' "$compose" > "$tmp/compose.yml"
if ! limited "$(services_json "$tmp/compose.yml")"; then
  echo "FAIL max-file 10 was refused"
  exit 1
fi
for files in 1 11 100000; do
  sed "s/max-file: \"3\"/max-file: \"$files\"/" "$compose" > "$tmp/compose.yml"
  mutant=$(services_json "$tmp/compose.yml")
  if limited "$mutant"; then
    echo "FAIL max-file $files was not refused"
    exit 1
  fi
done
# One bad service is enough to refuse the file, though the others are fine.
mutant=$(jq '.services[.services | keys[0]].logging.options["max-file"] = "11"' <<< "$config")
if limited "$mutant"; then
  echo "FAIL max-file 11 in a single service was not refused"
  exit 1
fi
echo "all passed"
