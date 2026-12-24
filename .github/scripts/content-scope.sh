#!/usr/bin/env bash
# Decides which examples jobs of the `content` workflow a pull request needs.
#
# Reads the changed files, one path per line, on stdin. Prints two lines per
# track, ready for $GITHUB_OUTPUT:
#
#   java=true|false         run the track's examples job or not;
#   java_masters=<a>,<b>    the masters to run, keyed as the content tool
#                           does (`core/ai/01-llms-rag`, `java/jvm/01-...`),
#                           for `run-examples --masters`. Empty means the
#                           full set.
#
# An empty list (push to main), or a change outside content/ that can change
# every example, runs every track's full set. A changed file inside a master
# folder adds that master; any other file of a track (island or track
# level, like pt.toml) runs that track's full set, the safe side. A deleted
# master is still listed: the content tool warns about it and skips it.
#
# To add a track: add it to TRACKS and to track_pattern below, then give its
# job in content.yml the same `needs` and `if` as the others.
#
# Environment:
#   BASE_REF  the commit to compare with, to see core files that were deleted
#             (default HEAD^1; ignored when it does not exist).
set -euo pipefail

TRACKS=(java rust kotlin python js-ts go csharp php c-cpp ruby)

# Fence tags and `lang`/`track` values that the content tool maps to a track
# (track_for_lang in crates/content/src/lesson.rs).
track_pattern() {
  case "$1" in
    java) echo 'java' ;;
    rust) echo 'rust|rs' ;;
    kotlin) echo 'kotlin|kt' ;;
    go) echo 'go|golang' ;;
    csharp) echo 'csharp|cs' ;;
    python) echo 'python|py' ;;
    php) echo 'php' ;;
    ruby) echo 'ruby|rb' ;;
    # The track's id, for `track = "c-cpp"`, and its info strings.
    c-cpp) echo 'c-cpp|c|cpp|c\+\+' ;;
    js-ts) echo 'javascript|js|typescript|ts' ;;
    *) echo "$1" ;;
  esac
}

# run[track]: run the job. full[track]: run its full set. masters[track]:
# the master keys seen, one per line.
declare -A run full masters
for track in "${TRACKS[@]}"; do
  run[$track]=false
  full[$track]=false
  masters[$track]=""
done

all() {
  for track in "${TRACKS[@]}"; do
    run[$track]=true
    full[$track]=true
  done
}

# select_for <track> <master key, or empty for the full set>
select_for() {
  local track=$1 key=$2
  run[$track]=true
  if [ -n "$key" ]; then
    masters[$track]+="$key"$'\n'
  else
    full[$track]=true
  fi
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
  local file=$1 folder dir track key=""
  folder=${file#content/}
  folder=${folder%%/*}
  # A file inside a master folder, content/<folder>/<island>/<NN-master>/...,
  # names that master; its key is the path without `content/`.
  # A track's workshop/<exercise>/ has the same depth but is no master: its
  # key stays empty.
  if [[ $file != content/*/workshop/* && $file =~ ^content/([^/]+/[^/]+/[^/]+)/ ]]; then
    key=${BASH_REMATCH[1]}
  fi
  if [ "$folder" = core ]; then
    # The master's folder, or (for island and core-root files like
    # pt.toml) the file's own folder: the whole island or core, which is
    # the safe side.
    if [ -n "$key" ]; then dir=content/$key; else dir=$(dirname "$file"); fi
    for track in "${TRACKS[@]}"; do
      if core_has_track "$dir" "$track"; then select_for "$track" "$key"; fi
    done
  else
    # content/<track>/...; a folder without a runner runs nothing.
    for track in "${TRACKS[@]}"; do
      if [ "$folder" = "$track" ]; then select_for "$track" "$key"; fi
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
          # Docs, the licence and the retired ids.
          content/*.md | content/LICENSE | content/retired-ids.txt) ;;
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
  list=""
  if [ "${run[$track]}" = true ] && [ "${full[$track]}" = false ]; then
    # Sorted, once each, comma-separated.
    list=$(printf '%s' "${masters[$track]}" | sort -u | paste -sd, -)
  fi
  echo "${track}_masters=$list"
done
