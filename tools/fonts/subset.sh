#!/usr/bin/env bash
# Makes the interface's fonts (M4.6 Task 3, ADR 052): takes the official
# files, keeps the letters the game needs, and writes them to
# crates/client/fonts/ with the @font-face rules in
# crates/client/styles/fonts.css.
#
#   tools/fonts/subset.sh            download, subset and write
#   tools/fonts/subset.sh --verify   check the committed files (CI runs this)
#
# The sources are pinned to one commit of Google's font repository, each file
# by its SHA-256, and the tools by tools/fonts/requirements.txt, installed in
# a virtual environment that is deleted at the end. Two runs give the same
# bytes. The work itself is in subset.py. Players never contact Google: this
# script runs on a contributor's computer and the result is committed.
#
# To update a font: change COMMIT and the hashes, run the script, then
# `--verify`, and read the new licence file.
#
# Runs on the bash 3.2 that macOS ships.
set -euo pipefail

COMMIT="ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9"
BASE="https://raw.githubusercontent.com/google/fonts/${COMMIT}/ofl"
# The official licence texts, checked on download and in the repository.
PIXELIFY_OFL="b66ba46f511a851ab09998b5a5a9fdbb102545a3864cb993095e1745996873a7"
GROTESK_OFL="564ce565c371c5e5bbf286006565a7c9aa55a9f56e7ca58d56e05d649dd61a72"
MONO_OFL="9d96f445b6e9c701428811d0177f894874f8d6f07ecc30d568c506542368f3ff"

# `sha256sum` on Linux (CI), `shasum` on macOS.
sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

# fetch <path under ofl/> <sha256> <file name in $work/src>
fetch() {
  local actual
  curl -fsSL --retry 3 -o "$work/src/$3" "$BASE/$1"
  actual=$(sha256_of "$work/src/$3")
  if [ "$actual" != "$2" ]; then
    echo "error: checksum mismatch for $1" >&2
    echo "  expected $2" >&2
    echo "  actual   $actual" >&2
    exit 1
  fi
}

mode="write"
if [ "${1:-}" = "--verify" ] && [ $# -eq 1 ]; then
  mode="verify"
elif [ $# -ne 0 ]; then
  echo "usage: $0 [--verify]" >&2
  exit 2
fi

here=$(cd "$(dirname "$0")" && pwd)
client=$(cd "$here/../../crates/client" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

python3 -m venv "$work/venv"
"$work/venv/bin/python" -m pip install --quiet --disable-pip-version-check \
  --require-hashes -r "$here/requirements.txt"

if [ "$mode" = "write" ]; then
  mkdir "$work/src"
  fetch "pixelifysans/PixelifySans%5Bwght%5D.ttf" \
    9ba86cd010a4de309d263ceff8e8044092c9db7efda869620cb9ff1c4389e8a5 pixelify-sans.ttf
  fetch "pixelifysans/OFL.txt" \
    "$PIXELIFY_OFL" pixelify-sans-OFL.txt
  fetch "spacegrotesk/SpaceGrotesk%5Bwght%5D.ttf" \
    acad6de1fc93436f5c0f1f4137751ef04f1aea3063e7036535970ffcfbd79f72 space-grotesk.ttf
  fetch "spacegrotesk/OFL.txt" \
    "$GROTESK_OFL" space-grotesk-OFL.txt
  fetch "sharetechmono/ShareTechMono-Regular.ttf" \
    9ceab1f87414829af259c0f537573ae03ef7dd3147c0b27a36a1a0beb6732677 lambdaria-mono.ttf
  fetch "sharetechmono/OFL.txt" \
    "$MONO_OFL" lambdaria-mono-OFL.txt
  "$work/venv/bin/python" "$here/subset.py" write "$work/src" "$client"
fi
check_licence() {
  if [ "$(sha256_of "$client/fonts/$1")" != "$2" ]; then
    echo "error: $1 is not the official licence text" >&2
    exit 1
  fi
}
check_licence pixelify-sans-OFL.txt "$PIXELIFY_OFL"
check_licence space-grotesk-OFL.txt "$GROTESK_OFL"
check_licence lambdaria-mono-OFL.txt "$MONO_OFL"
"$work/venv/bin/python" "$here/subset.py" verify "$client"
