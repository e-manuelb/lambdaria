#!/usr/bin/env bash
# Installs a new staging configuration on the VM, safely.
#
# The deploy workflow uploads the new files to /opt/lambdaria/.incoming/:
#   compose.yml, Caddyfile, certs/origin.pem, certs/origin-key.pem,
#   server.env (the server's OAuth settings, mode 600; never printed),
#   backup.env (the R2 settings of the backup service, mode 600; never
#   printed), backup.sh (the backup script)
# and then runs this script from /opt/lambdaria. Caddy's files end up in
# caddy/ (caddy/Caddyfile, caddy/certs/), mounted at /etc/caddy. It checks the new Caddyfile
# together with the new certificate and key in a throwaway Caddy container
# (no network). Only if Caddy accepts them are the files moved into place;
# the caller then restarts the stack and reloads Caddy.
#
# If the check fails, nothing in place changes, the running Caddy is not
# touched, .incoming/ is removed and the script exits non-zero. Caddy's error
# message is printed; it names the problem, never the file contents.
#
# Before the check it also makes sure db.env exists (the database password
# and DATABASE_URL, see below); that file is created once and never changed.
# server.env, backup.env and backup/backup.sh are replaced on every deploy,
# together with compose.yml.
set -euo pipefail

incoming=.incoming
# Whatever happens, no copy of the uploaded key stays behind outside
# caddy/certs/.
trap 'rm -rf "$incoming" caddy/certs.new db.env.new' EXIT

for file in compose.yml Caddyfile certs/origin.pem certs/origin-key.pem server.env backup.env backup.sh; do
  if [ ! -s "$incoming/$file" ]; then
    echo "::error::missing or empty upload: $file; nothing was changed"
    exit 1
  fi
done

# db.env: the database credentials, created on the first deploy that needs
# them and then never touched again. PostgreSQL stores the password in its
# data volume on its first start, so a new password would lock the server
# out of the existing data: an existing db.env is never overwritten, and an
# empty one stops the deploy instead of being replaced. The password is
# random (32 bytes from /dev/urandom, as 64 hex characters, which need no
# escaping in a URL), is never printed and never leaves the VM.
if [ -e db.env ]; then
  if [ ! -s db.env ]; then
    echo "::error::db.env exists but is empty; fix it by hand on the VM (docs/deploy.md); nothing was changed"
    exit 1
  fi
else
  # A subshell, so umask 077 (file mode 600) applies only here. The file is
  # written under a temporary name and renamed, so db.env is never half
  # written.
  (
    umask 077
    password=$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')
    if [ "${#password}" -ne 64 ]; then
      echo "::error::could not read 32 random bytes; nothing was changed"
      exit 1
    fi
    {
      echo "POSTGRES_USER=lambdaria"
      echo "POSTGRES_DB=lambdaria"
      echo "POSTGRES_PASSWORD=${password}"
      echo "DATABASE_URL=postgres://lambdaria:${password}@db:5432/lambdaria"
    } > db.env.new
    mv db.env.new db.env
  )
  echo "created db.env (new database password)"
fi

# Compose refuses a file whose env_file is missing, even for the image list
# below, and it reads ./server.env and ./backup.env, the ones in place. On
# the first deploy with each file there is none yet: an empty one stands in
# (empty server.env means login unavailable, empty backup.env means backups
# not configured). The new ones replace them only after the check, with the
# other files.
for file in server.env backup.env; do
  if [ ! -e "$file" ]; then
    (umask 077 && : > "$file")
  fi
done

# The Caddy image the new compose.yml uses, by repository name, with or
# without a registry prefix (caddy:..., docker.io/library/caddy:...,
# caddy@sha256:...). IMAGE_TAG only needs a value so that compose can read the
# file. `--project-directory .` makes relative paths in the file (db.env,
# server.env) resolve here, where they will be after the move, not in
# .incoming/. Exactly one match is required.
images=$(IMAGE_TAG=validate docker compose --project-directory . -f "$incoming/compose.yml" config --images)
caddy_image=$(grep -E '(^|/)caddy([:@]|$)' <<< "$images" || true)
if [ -z "$caddy_image" ] || [ "$(wc -l <<< "$caddy_image")" -ne 1 ]; then
  echo "::error::could not find exactly one Caddy image in the new compose.yml; nothing was changed"
  exit 1
fi
docker pull --quiet "$caddy_image" >/dev/null

if ! docker run --rm --network none \
  --volume "$PWD/$incoming:/etc/caddy:ro" \
  "$caddy_image" caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile \
  >/dev/null 2>"$incoming/validate.log"; then
  reason=$(grep '"level":"error"' "$incoming/validate.log" | tail -n 1 | sed -E 's/.*"msg":"([^"]*)".*/\1/')
  echo "::error::Caddy rejected the new configuration or certificate; nothing was changed. Caddy said: ${reason:-no error message}"
  exit 1
fi

# Valid: move the files into place. Each `mv` is a rename on the same
# filesystem, so no reader ever sees a half-written file. Caddy only reads
# them again on the reload that follows.
#
# The certificate and key change together: the new pair goes into
# caddy/certs.new/, and the whole directory replaces caddy/certs/ with two
# renames. If the second rename fails, the previous pair is put back, so
# caddy/certs/ never holds a certificate from one pair and a key from another.
mkdir -p caddy
rm -rf caddy/certs.new caddy/certs.old
mkdir -m 700 caddy/certs.new
mv "$incoming/certs/origin.pem" "$incoming/certs/origin-key.pem" caddy/certs.new/
if [ -d caddy/certs ]; then
  mv caddy/certs caddy/certs.old
fi
if ! mv caddy/certs.new caddy/certs; then
  if [ -d caddy/certs.old ]; then
    mv caddy/certs.old caddy/certs
  fi
  echo "::error::could not install the new certificate; the previous one was kept"
  exit 1
fi
rm -rf caddy/certs.old
mv -f "$incoming/Caddyfile" caddy/Caddyfile
# The server's and the backup's settings change together with compose.yml,
# which reads them.
chmod 600 "$incoming/server.env" "$incoming/backup.env"
mv -f "$incoming/server.env" server.env
mv -f "$incoming/backup.env" backup.env
# backup/ is mounted read-only into the backup service, which runs as the
# image's postgres user: the script must be readable by others (it holds no
# secret).
mkdir -p backup
chmod 755 backup
chmod 644 "$incoming/backup.sh"
mv -f "$incoming/backup.sh" backup/backup.sh
mv -f "$incoming/compose.yml" compose.yml
# Layout before caddy/ existed: a single-file Caddyfile mount and certs/.
rm -rf Caddyfile certs
echo "new configuration validated and installed"
