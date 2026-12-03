#!/usr/bin/env bash
# Installs a new staging configuration on the VM, safely.
#
# The deploy workflow uploads the new files to /opt/lambdaria/.incoming/:
#   compose.yml, Caddyfile, certs/origin.pem, certs/origin-key.pem
# and then runs this script from /opt/lambdaria. Caddy's files end up in
# caddy/ (caddy/Caddyfile, caddy/certs/), mounted at /etc/caddy. It checks the new Caddyfile
# together with the new certificate and key in a throwaway Caddy container
# (no network). Only if Caddy accepts them are the files moved into place;
# the caller then restarts the stack and reloads Caddy.
#
# If the check fails, nothing in place changes, the running Caddy is not
# touched, .incoming/ is removed and the script exits non-zero. Caddy's error
# message is printed; it names the problem, never the file contents.
set -euo pipefail

incoming=.incoming
trap 'rm -rf "$incoming"' EXIT

for file in compose.yml Caddyfile certs/origin.pem certs/origin-key.pem; do
  if [ ! -s "$incoming/$file" ]; then
    echo "::error::missing or empty upload: $file; nothing was changed"
    exit 1
  fi
done

# The Caddy image the new compose.yml uses. IMAGE_TAG only needs a value so
# that compose can read the file.
caddy_image=$(IMAGE_TAG=validate docker compose -f "$incoming/compose.yml" config --images | grep -E '^caddy[:@]')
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
mkdir -p caddy/certs
chmod 700 caddy/certs
mv -f "$incoming/certs/origin.pem" caddy/certs/origin.pem
mv -f "$incoming/certs/origin-key.pem" caddy/certs/origin-key.pem
mv -f "$incoming/Caddyfile" caddy/Caddyfile
mv -f "$incoming/compose.yml" compose.yml
# Layout before caddy/ existed: a single-file Caddyfile mount and certs/.
rm -rf Caddyfile certs
echo "new configuration validated and installed"
