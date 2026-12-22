#!/usr/bin/env bash
# May this commit be published to staging?
#
#   SHA=<commit> GITHUB_REPOSITORY=<owner>/<repo> .github/scripts/deploy-gate.sh
#
# Run from a clone with the full history of SHA, with an SSH host `staging`.
# It asks the VM which commit the server container was made from, and allows
# SHA only if it is that commit or a descendant of it, so staging never goes
# back. If the VM has no server container, only the head of main is allowed.
# main having moved past SHA is fine: merges come faster than `ci` runs, so
# waiting for the head would never publish anything.
#
# With REQUIRE_PUBLISHED=1 (the client job), SHA must be exactly the commit
# the server runs: an old client is never put next to a newer server.
#
# When allowed, the last line is `quiz_before=<value>`, for $GITHUB_OUTPUT:
# empty when SHA is the head of main (fetch the newest quiz), else SHA's
# commit time in Unix seconds (fetch the quiz as it was then).
#
# Otherwise, and whenever something cannot be read, it exits 1 (fail closed),
# so a run that publishes nothing is red, never a green "deploy".
set -euo pipefail

refuse() {
  echo "::error::Not published: $1"
  if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
    echo "**Not published:** $1" >> "$GITHUB_STEP_SUMMARY"
  fi
  exit 1
}

if [ -z "${SHA:-}" ] || [ -z "${GITHUB_REPOSITORY:-}" ]; then
  refuse "SHA and GITHUB_REPOSITORY must be set"
fi

# The container's configured image keeps the tag it was created with. The
# .env file would not do: it is written before the import, which may fail.
# shellcheck disable=SC2016 # Expanded by the shell on the VM.
remote='ids=$(docker ps -aq \
  --filter label=com.docker.compose.project=lambdaria \
  --filter label=com.docker.compose.service=server \
  --filter label=com.docker.compose.oneoff=False) || exit 1
if [ -n "$ids" ]; then docker inspect --format "{{.Config.Image}}" $ids; fi'
# shellcheck disable=SC2029 # The whole script is meant to be sent as it is.
if ! image=$(ssh staging "$remote"); then
  refuse "could not read the published commit from the VM"
fi

url="https://github.com/${GITHUB_REPOSITORY}.git"
# --exit-code: a missing branch is a failure too, not an empty answer.
if ! answer=$(git ls-remote --exit-code "$url" refs/heads/main); then
  refuse "could not read the head of main from ${url}"
fi
head=$(awk '$2 == "refs/heads/main" { print $1 }' <<< "$answer")
if ! [[ "$head" =~ ^[0-9a-f]{40}$ ]]; then
  refuse "unexpected answer from git ls-remote for main"
fi

if [ -z "$image" ]; then
  [ "${REQUIRE_PUBLISHED:-0}" != 1 ] || refuse "the VM has no server container"
  [ "$head" = "$SHA" ] || refuse "the VM has no server container, so only the head of main (${head}) may be published"
  echo "No server is published yet; ${SHA} is the head of main."
else
  pattern=':([0-9a-f]{40})$'
  # More than one container gives several lines: refused too.
  if [[ "$image" == *$'\n'* ]] || ! [[ "$image" =~ $pattern ]]; then
    refuse "cannot tell the published commit from the server's image"
  fi
  published=${BASH_REMATCH[1]}

  if [ "${REQUIRE_PUBLISHED:-0}" = 1 ]; then
    [ "$published" = "$SHA" ] || refuse "the server now runs ${published}, not ${SHA}"
  else
    # Exit 0: ancestor (or the same commit). 1: not. Anything else: git
    # could not answer, for example an unknown commit.
    status=0
    git merge-base --is-ancestor "$published" "$SHA" || status=$?
    case "$status" in
      0) ;;
      1) refuse "${SHA} is older than, or not a descendant of, the published ${published}" ;;
      *) refuse "cannot compare ${SHA} with the published ${published}" ;;
    esac
  fi
  echo "Published: ${published}; publishing ${SHA}."
fi

if [ "$head" = "$SHA" ]; then
  echo "quiz_before="
else
  if ! time=$(git show --no-patch --format=%ct "$SHA"); then
    refuse "cannot read the commit time of ${SHA}"
  fi
  echo "quiz_before=${time}"
fi
