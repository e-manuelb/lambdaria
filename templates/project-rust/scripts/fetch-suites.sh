#!/usr/bin/env bash
# Puts the official stage and incident suites into stage-tests/tests/ and
# prints, on stdout, the JSON list of the stages found (for example
# `[0,1,2]`). The incident suites (`incidents/<id>/incident_<id>.rs`, next
# to stages/) come from the same place.
#
# Where the suites come from:
# - LAMBDARIA_SUITES_PATH set: a local `stages/` folder (before the
#   template is published, and in the main Lambdaria repository's CI).
# - otherwise: the template repository at the tag pinned in lambdaria.toml.
#   Your own stages/ folder is never used then, so the suites that report
#   `lambdaria / stage-<n>` are always the official ones.
#
# Optional: LAMBDARIA_TEMPLATE_REPO (default lambdaria/lambdaria-project-rust).
# The template is public, so no token or other secret is needed.
#
# Usage, from the project root:
#   scripts/fetch-suites.sh
#   LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
dest="$root/stage-tests/tests"
repo="${LAMBDARIA_TEMPLATE_REPO:-lambdaria/lambdaria-project-rust}"

# Messages for people go to stderr; stdout carries only the JSON list.
log() { echo "$@" >&2; }

if [ -n "${LAMBDARIA_SUITES_PATH:-}" ]; then
  stages_dir="$(cd "$LAMBDARIA_SUITES_PATH" && pwd)"
  log "Suites from the local folder $stages_dir"
else
  # `template_version = "v1"` in lambdaria.toml names the tag `v1`.
  tag="$(sed -n 's/^template_version *= *"\([^"]*\)".*/\1/p' "$root/lambdaria.toml")"
  if [ -z "$tag" ]; then
    log "error: no template_version in lambdaria.toml"
    exit 1
  fi
  work="$(mktemp -d)"
  trap 'rm -rf "$work"' EXIT
  log "Suites from $repo at tag $tag"
  # The template is public: the download needs no token at all.
  curl -fsSL --retry 3 -o "$work/template.tar.gz" \
    "https://codeload.github.com/$repo/tar.gz/refs/tags/$tag"
  mkdir "$work/template"
  # The tarball has one top folder named after the repository and commit.
  tar -xzf "$work/template.tar.gz" -C "$work/template" --strip-components=1
  stages_dir="$work/template/stages"
fi

if [ ! -d "$stages_dir" ]; then
  log "error: $stages_dir is not a folder"
  exit 1
fi

# Old copies go first, so a suite removed upstream does not linger here.
mkdir -p "$dest"
rm -f "$dest"/stage_*.rs "$dest"/incident_*.rs

# Dormant suites: copied here, but the CI runs one only when an issue of the
# repository carries its label (see .github/workflows/lambdaria.yml).
for suite in "$stages_dir"/../incidents/*/incident_*.rs; do
  if [ -f "$suite" ]; then
    cp "$suite" "$dest/"
  fi
done

found=()
for dir in "$stages_dir"/*/; do
  n="$(basename "$dir")"
  suite="$dir/stage_$n.rs"
  # Only numbered folders with their suite count as stages.
  if [[ "$n" =~ ^[0-9]+$ ]] && [ -f "$suite" ]; then
    cp "$suite" "$dest/stage_$n.rs"
    found+=("$n")
  fi
done

if [ "${#found[@]}" -eq 0 ]; then
  log "error: no stage suite (stages/<n>/stage_<n>.rs) in $stages_dir"
  exit 1
fi

# Numeric order, joined with commas: `0 1 2` becomes `[0,1,2]`.
list="$(printf '%s\n' "${found[@]}" | sort -n | paste -sd, -)"
log "Stages found: $list"
echo "[$list]"
