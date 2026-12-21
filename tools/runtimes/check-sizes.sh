#!/usr/bin/env bash
# Fails if any file in the client build is larger than the per-file limit of
# Cloudflare Workers Static Assets, which would make `wrangler deploy` fail
# (M4.5 Task 13, ADR 043).
#
#   tools/runtimes/check-sizes.sh [dir]     (default: crates/client/dist)
#
# The limit: "Individual file size | 25 MiB | 25 MiB" (Free | Paid), from
# https://developers.cloudflare.com/workers/platform/limits/ (Static Assets),
# checked on 2026-12-21. A file of exactly 25 MiB passes; one byte more fails.
#
# Exits 1 and lists the files over the limit. Runs on the bash 3.2 that
# macOS ships.
set -euo pipefail

LIMIT_BYTES=$((25 * 1024 * 1024))

if [ $# -gt 1 ]; then
  echo "usage: $0 [dir]" >&2
  exit 2
fi

if [ $# -eq 1 ]; then
  dir="$1"
else
  dir="$(cd "$(dirname "$0")/../.." && pwd)/crates/client/dist"
fi

if [ ! -d "$dir" ]; then
  echo "error: $dir is not a directory (run trunk build first)" >&2
  exit 2
fi

# `-size +Nc`: strictly more than N bytes (the apparent size, so a sparse
# file counts at its full length).
over=$(find "$dir" -type f -size +"${LIMIT_BYTES}"c)
if [ -n "$over" ]; then
  echo "error: files over the ${LIMIT_BYTES}-byte (25 MiB) per-file limit of Workers Static Assets:" >&2
  echo "$over" | while IFS= read -r path; do
    echo "  $path ($(wc -c <"$path" | tr -d ' ') bytes)" >&2
  done
  exit 1
fi

count=$(find "$dir" -type f | wc -l | tr -d ' ')
echo "ok: $count files in $dir, none over ${LIMIT_BYTES} bytes (25 MiB)"
