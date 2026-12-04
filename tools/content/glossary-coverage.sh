#!/usr/bin/env bash
# Glossary coverage (C0 plan, Task 9): every island and track name and every
# NPC honorific used in the converted content must appear in
# content/GLOSSARY.md. QA runs it on every content PR:
#
#   tools/content/glossary-coverage.sh [content-dir]      (default: content)
#   tools/content/glossary-coverage.sh --list [content-dir]
#
# A PT term "appears" when a glossary table row starts with it, as in
# `| Seu | Mr. | ... |`; an EN term (from `en.md`) when it is a row's EN
# cell, as `Mr.` there. What it extracts:
#
# - island and track names: `name` in each `pt.toml` (the row needs a
#   non-empty EN cell) and in each `en.toml` (the row's EN cell must match);
# - from each `npc = "..."` in `pt.md` and `en.md`:
#   - the honorific: the first word, or the first three words when the second
#     is `de` (`Mestre de Obras`). A name listed in full in the glossary
#     ("NPCs without an honorific") needs no honorific;
#   - the epithet after a comma (`Dona Receita, a Cozinheira`);
#   - a closing `do|da|dos|das <Word>` qualifier (`Kenji do Bonsai`);
# - from each `npc = "..."` in `en.md`, the same parts in English: the
#   honorific (the longest of the first three, two or one words that is an
#   EN cell), the epithet after a comma, and a closing `of ...` qualifier
#   (`Mr. Tomé of the Storeroom`). A name whose EN cell is the whole name
#   needs no honorific.
#
# Exits 1 and lists what is missing. Runs on the bash 3.2 that macOS ships.
set -euo pipefail

list=false
if [ "${1:-}" = "--list" ]; then
  list=true
  shift
fi
root=$(cd "$(dirname "$0")/../.." && pwd)
content=${1:-$root/content}
glossary="$content/GLOSSARY.md"
if [ ! -f "$glossary" ]; then
  echo "error: $glossary not found" >&2
  exit 2
fi

# The glossary row whose first cell is exactly $1, or nothing.
row() {
  awk -v t="| $1 |" 'index($0, t) == 1 { print; exit }' "$glossary"
}

# The glossary row whose EN cell (second column) is exactly $1, or nothing.
row_en() {
  awk -F'|' -v t="$1" '/^\|/ { c = $3; gsub(/^ +| +$/, "", c); if (c == t) { print; exit } }' "$glossary"
}

# The trimmed EN cell (second column) of a row.
en_cell() {
  printf '%s\n' "$1" | awk -F'|' '{ gsub(/^ +| +$/, "", $3); print $3 }'
}

missing=0
checked=0
report() {
  echo "missing: $1"
  missing=$((missing + 1))
}

# ---- island and track names ----
names=$(find "$content" -name pt.toml -not -path '*/bosses/*' | sort)
for pt in $names; do
  dir=$(dirname "$pt")
  pt_name=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$pt")
  checked=$((checked + 1))
  line=$(row "$pt_name")
  if [ -z "$line" ]; then
    report "island or track name \"$pt_name\" (${pt#"$content"/})"
    continue
  fi
  en=$(en_cell "$line")
  if [ -z "$en" ]; then
    report "EN for island or track name \"$pt_name\""
  elif [ -f "$dir/en.toml" ]; then
    en_name=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$dir/en.toml")
    if [ "$en" != "$en_name" ]; then
      report "island or track name \"$pt_name\": glossary says \"$en\", ${dir#"$content"/}/en.toml says \"$en_name\""
    fi
  fi
  if $list; then echo "island/track: $pt_name -> $en"; fi
done

# ---- NPC names ----
# One "kind<TAB>term" line per thing to check, deduplicated.
terms=$(
  find "$content" -name pt.md -print0 |
    xargs -0 sed -n 's/^npc = "\(.*\)"$/\1/p' |
    sort -u |
    while IFS= read -r name; do
      head=${name%%, *}
      if [ "$head" != "$name" ]; then
        printf 'epithet\t%s\n' "${name#*, }"
      fi
      if [[ $head =~ \ (do|da|dos|das)\ ([^ ]+)$ ]]; then
        printf 'qualifier\t%s %s\n' "${BASH_REMATCH[1]}" "${BASH_REMATCH[2]}"
      fi
      if [ -n "$(row "$head")" ]; then
        printf 'no-honorific\t%s\n' "$head"
        continue
      fi
      # Word splitting on purpose: $1, $2, $3 are the name's first words.
      # shellcheck disable=SC2086
      set -- $head
      if [ "${2:-}" = "de" ] && [ -n "${3:-}" ]; then
        printf 'honorific\t%s %s %s\n' "$1" "$2" "$3"
      else
        printf 'honorific\t%s\n' "$1"
      fi
    done | sort -u
  find "$content" -name en.md -print0 |
    xargs -0 sed -n 's/^npc = "\(.*\)"$/\1/p' |
    sort -u |
    while IFS= read -r name; do
      head=${name%%, *}
      if [ "$head" != "$name" ]; then
        printf 'en-epithet\t%s\n' "${name#*, }"
      fi
      if [ -n "$(row_en "$head")" ]; then
        printf 'en-no-honorific\t%s\n' "$head"
        continue
      fi
      if [[ $head =~ \ (of\ .+)$ ]]; then
        printf 'en-qualifier\t%s\n' "${BASH_REMATCH[1]}"
      fi
      # Word splitting on purpose, as above.
      # shellcheck disable=SC2086
      set -- $head
      honorific=$1
      for candidate in "${1:-} ${2:-} ${3:-}" "${1:-} ${2:-}"; do
        if [ -n "$(row_en "$candidate")" ]; then
          honorific=$candidate
          break
        fi
      done
      printf 'en-honorific\t%s\n' "$honorific"
    done | sort -u
)

while IFS=$'\t' read -r kind term; do
  [ -n "$kind" ] || continue
  checked=$((checked + 1))
  case $kind in
    en-*) found=$(row_en "$term") ;;
    *) found=$(row "$term") ;;
  esac
  if [ -z "$found" ]; then
    report "NPC $kind \"$term\""
  elif $list; then
    echo "$kind: $term"
  fi
done <<EOF
$terms
EOF

if [ "$missing" -gt 0 ]; then
  echo "glossary coverage: $missing of $checked terms missing from $glossary" >&2
  exit 1
fi
echo "glossary coverage: all $checked terms found in $glossary"
