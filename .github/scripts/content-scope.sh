#!/usr/bin/env bash
# Decides which examples jobs of the `content` workflow a pull request needs.
#
# Reads the changed files, one path per line, on stdin. Prints one line per
# track, `java=true` or `java=false`, ready for $GITHUB_OUTPUT. An empty list
# (push to main) runs every track.
#
# To add a track: add it to TRACKS and to track_pattern below, then give its
# job in content.yml the same `needs` and `if` as the others.
#
# Environment:
#   BASE_REF  the commit to compare with, to see core files that were deleted
#             (default HEAD^1; ignored when it does not exist).
set -euo pipefail

TRACKS=(java rust)

# Fence tags and `lang`/`track` values that the content tool maps to a track
# (track_for_lang in crates/content/src/lesson.rs).
track_pattern() {
  case "$1" in
    java) echo 'java' ;;
    rust) echo 'rust|rs' ;;
    kotlin) echo 'kotlin|kt' ;;
    go) echo 'go' ;;
    python) echo 'python|py' ;;
    *) echo "$1" ;;
  esac
}

declare -A run
for track in "${TRACKS[@]}"; do run[$track]=false; done

all() {
  for track in "${TRACKS[@]}"; do run[$track]=true; done
}

# Does a core master (or island, or the core root) have code in `track`?
# The content tool runs a block when its fence names the track's language
# (or a variant for it), so a folder whose files never name the language
# cannot make that track's examples change. Looks at the folder as it is now
# and as it was at BASE_REF, so deleted files count too.
core_has_track() {
  local dir=$1 track=$2 alias regex
  alias=$(track_pattern "$track")
  regex="^(\`\`\`|~~~)(${alias})([^a-z0-9]|$)|(lang|track)[[:space:]]*=[[:space:]]*\"(${alias})\""
  if [ -d "$dir" ] && grep -rEq -- "$regex" "$dir" 2>/dev/null; then
    return 0
  fi
  if git rev-parse --verify -q "${BASE_REF:-HEAD^1}^{commit}" >/dev/null 2>&1 \
    && git grep -Eq -e "$regex" "${BASE_REF:-HEAD^1}" -- "$dir" 2>/dev/null; then
    return 0
  fi
  return 1
}

# A file inside content/<folder>/.
content_file() {
  local file=$1 folder dir track
  folder=${file#content/}
  folder=${folder%%/*}
  if [ "$folder" = core ]; then
    # The changed file's own folder: a master folder, or (for island and
    # core-root files like pt.toml) the whole island or core, which is
    # the safe side.
    dir=$(dirname "$file")
    for track in "${TRACKS[@]}"; do
      if core_has_track "$dir" "$track"; then run[$track]=true; fi
    done
  else
    # content/<track>/...; folders without a runner (go, python) run nothing.
    for track in "${TRACKS[@]}"; do
      if [ "$folder" = "$track" ]; then run[$track]=true; fi
    done
  fi
}

seen_any=false
while IFS= read -r file || [ -n "$file" ]; do
  [ -n "$file" ] || continue
  seen_any=true
  case "$file" in
    # In `case`, `*` also matches `/`, so root files get their own test.
    crates/content/tests/golden/*)
      ;; # Recorded views: no example changes.
    content/*)
      if [[ $file =~ ^content/[^/]+$ ]]; then
        # A root file of content/. Docs and the licence change no example;
        # anything else (i18n.toml) can change them all.
        case "$file" in
          content/*.md | content/LICENSE) ;;
          *) all ;;
        esac
        continue
      fi
      content_file "$file"
      ;;
    *)
      all ;; # content/i18n.toml, the content tool, workflows: everything.
  esac
done

if [ "$seen_any" = false ]; then all; fi

for track in "${TRACKS[@]}"; do
  echo "$track=${run[$track]}"
done
