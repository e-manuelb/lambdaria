#!/usr/bin/env bash
# Prints, on stdout, the JSON list of the incidents turned on (for example
# `["slow-database"]`): the incident suites present in stage-tests/tests/
# (put there by fetch-suites.sh) that some issue of this repository, open or
# closed, asks for. An issue asks for incident <id> in one of two ways:
# - it has the label `lambdaria-incident:<id>`, whoever opened it;
# - its text has the marker `<!-- lambdaria-incident:<id> -->` and its author
#   is the repository's owner. Anyone can open an issue in a public
#   repository, so a marker by somebody else is ignored. In a repository
#   owned by an organization no author is the owner: use the label there.
#
# The text of an issue is untrusted. Only `jq` reads it, as data, and only
# marker names made of a-z, 0-9 and `-` come out, to be compared with the
# suites' own ids. No other part of it reaches the shell.
#
# Needs `gh` (with GH_TOKEN) and `jq`, plus GITHUB_REPOSITORY and
# GITHUB_REPOSITORY_OWNER_ID, which GitHub Actions sets in every job.
#
# Usage, from the project root:
#   scripts/active-incidents.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"

# One name per line, `lambdaria-incident:<id>`, among the other labels. The
# API's list of issues has pull requests too: left out. `pipefail` makes a
# failed `gh` end the script, even though `jq` is the last of the pipe.
names=$(
  gh api --paginate "repos/$GITHUB_REPOSITORY/issues?state=all&per_page=100" |
    jq -r --argjson owner "$GITHUB_REPOSITORY_OWNER_ID" '
      .[]
      | select(has("pull_request") | not)
      | .labels[].name,
        (select(.user.id == $owner)
          | .body // ""
          | scan("<!-- (lambdaria-incident:[a-z0-9-]+) -->")[0])
    '
)

active=()
for suite in "$root"/stage-tests/tests/incident_*.rs; do
  [ -f "$suite" ] || continue
  id=$(basename "$suite" .rs)
  id=${id#incident_}
  id=${id//_/-}
  if grep -qxF "lambdaria-incident:$id" <<< "$names"; then
    active+=("\"$id\"")
  fi
done
list=$(IFS=,; echo "${active[*]-}")
echo "[$list]"
