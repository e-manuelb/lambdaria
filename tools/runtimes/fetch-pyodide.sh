#!/usr/bin/env bash
# Fetches the Pyodide runtime the workshop serves from our own origin
# (M4.5 Task 13, ADR 043). Only the core files are kept; no extra packages,
# since the exercises use the standard library only.
#
#   tools/runtimes/fetch-pyodide.sh                 fetch into crates/client/runtimes/
#   tools/runtimes/fetch-pyodide.sh --verify <dir>  check the files in <dir>
#
# The version and the SHA-256 of the release tarball and of each kept file
# are pinned below. Any mismatch exits 1 with the file named, so a changed
# download fails the build. Fetching is idempotent: when the files are
# already there and their checksums match, nothing is downloaded.
#
# The download comes from Pyodide's official GitHub release, at build time
# only; players download the files from our static-assets Worker, never from
# a CDN. To update: change VERSION, TARBALL_SHA256 (the release asset's
# digest) and the file hashes, then update the note in ADR 043.
#
# Runs on the bash 3.2 that macOS ships (no associative arrays).
set -euo pipefail

VERSION="314.0.8"
TARBALL="pyodide-core-${VERSION}.tar.bz2"
TARBALL_URL="https://github.com/pyodide/pyodide/releases/download/${VERSION}/${TARBALL}"
TARBALL_SHA256="ff3e5f9d9bc8e98ff30b99515535fc24d375994f47a978c61975d653e162ca37"

# The core files. In this release the Emscripten glue is an ES module,
# `pyodide.asm.mjs` (older releases shipped `pyodide.asm.js`).
FILES="pyodide.mjs pyodide.asm.mjs pyodide.asm.wasm python_stdlib.zip pyodide-lock.json"

expected_sha256() {
  case "$1" in
    pyodide.mjs) echo "1bb8cc14f9405aaa7cd4e00c12edd0a8539de9cc026618d6ee5a9663f367dc70" ;;
    pyodide.asm.mjs) echo "22514b8be6980e28a02c8b1d6387ce8dfe666fc4edf8d547cff5dce29ff4d972" ;;
    pyodide.asm.wasm) echo "e14d49ceca9b4a0e274ea918f3a898de2d3880b6e5573a6cfe1a2267ecc70329" ;;
    python_stdlib.zip) echo "2bd3394a145bfbbe5bbc9d9d6ab9136abbb986c6fef6c142b3a2962227aa5c28" ;;
    pyodide-lock.json) echo "5dc2fc119108bc148c7457dc86e7675b5c87e1cafd420b9c34c1eaef7b36c010" ;;
    *) return 1 ;;
  esac
}

# `sha256sum` on Linux (CI), `shasum` on macOS.
sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

# Checks that <dir> holds exactly the core files, each with its pinned
# checksum. Prints one line per problem; returns 1 if there is any.
verify_dir() {
  local dir="$1" failed=0 name actual want
  if [ ! -d "$dir" ]; then
    echo "error: $dir is not a directory" >&2
    return 1
  fi
  for name in $FILES; do
    if [ ! -f "$dir/$name" ]; then
      echo "error: $dir/$name is missing" >&2
      failed=1
      continue
    fi
    want=$(expected_sha256 "$name")
    actual=$(sha256_of "$dir/$name")
    if [ "$actual" != "$want" ]; then
      echo "error: checksum mismatch for $dir/$name" >&2
      echo "  expected $want" >&2
      echo "  actual   $actual" >&2
      failed=1
    fi
  done
  # Anything else in the folder would be published too.
  for path in "$dir"/* "$dir"/.[!.]*; do
    [ -e "$path" ] || continue
    name=$(basename "$path")
    if ! expected_sha256 "$name" >/dev/null; then
      echo "error: unexpected file $path (only the core files are served)" >&2
      failed=1
    fi
  done
  return "$failed"
}

if [ "${1:-}" = "--verify" ]; then
  if [ $# -ne 2 ]; then
    echo "usage: $0 --verify <dir>" >&2
    exit 2
  fi
  if verify_dir "$2"; then
    echo "ok: Pyodide ${VERSION} core files in $2 match their checksums"
    exit 0
  fi
  exit 1
fi
if [ $# -ne 0 ]; then
  echo "usage: $0 [--verify <dir>]" >&2
  exit 2
fi

repo_root=$(cd "$(dirname "$0")/../.." && pwd)
base="$repo_root/crates/client/runtimes/pyodide"
dest="$base/$VERSION"

# Older versions left in the git-ignored folder would be published too.
if [ -d "$base" ]; then
  for old in "$base"/*; do
    [ -d "$old" ] || continue
    if [ "$(basename "$old")" != "$VERSION" ]; then
      echo "removing old Pyodide folder $old"
      rm -rf "$old"
    fi
  done
fi

if [ -d "$dest" ] && verify_dir "$dest" 2>/dev/null; then
  echo "ok: Pyodide ${VERSION} already in $dest"
  exit 0
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

echo "downloading $TARBALL_URL"
curl -fsSL --retry 3 -o "$work/$TARBALL" "$TARBALL_URL"
actual=$(sha256_of "$work/$TARBALL")
if [ "$actual" != "$TARBALL_SHA256" ]; then
  echo "error: checksum mismatch for $TARBALL" >&2
  echo "  expected $TARBALL_SHA256" >&2
  echo "  actual   $actual" >&2
  exit 1
fi

# Extract only the core files (the tarball's folder is `pyodide/`).
members=""
for name in $FILES; do
  members="$members pyodide/$name"
done
# shellcheck disable=SC2086 # word splitting of the member list is wanted
tar -xjf "$work/$TARBALL" -C "$work" $members

if ! verify_dir "$work/pyodide"; then
  echo "error: the extracted files do not match the pinned checksums" >&2
  exit 1
fi

rm -rf "$dest"
mkdir -p "$base"
mv "$work/pyodide" "$dest"
echo "ok: Pyodide ${VERSION} core files in $dest"
