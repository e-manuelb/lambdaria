#!/usr/bin/env bash
# Tests for content-scope.sh. Run from the repository root:
#   .github/scripts/content-scope-test.sh
# The core cases use real masters of this repository plus a throwaway git
# repository for the "deleted file" and "variant" cases.
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/content-scope.sh"
root=$(git rev-parse --show-toplevel)
failures=0

# check <name> <expected output, space separated> <files, newline separated>
check() {
  local name=$1 expected=$2 files=$3 got
  got=$(cd "${DIR:-$root}" && printf '%s\n' "$files" | "$script" | tr '\n' ' ' | sed 's/ $//')
  if [ "$got" = "$expected" ]; then
    echo "ok   $name"
  else
    echo "FAIL $name: expected '$expected', got '$got'"
    failures=$((failures + 1))
  fi
}

core=content/core/networking/01-how-the-internet-works
check "empty list (push to main) runs all" "java=true rust=true" ""
check "java only" "java=true rust=false" "content/java/jvm/01-a/pt.md"
check "rust only" "java=false rust=true" "content/rust/x/01-a/pt.md"
check "java and rust" "java=true rust=true" $'content/java/a\ncontent/rust/b'
check "go only" "java=false rust=false" "content/go/go-errors/01-a/pt.md"
check "python only" "java=false rust=false" "content/python/a/pt.md"
check "content README" "java=false rust=false" "content/README.md"
check "content LICENSE" "java=false rust=false" "content/LICENSE"
check "golden only" "java=false rust=false" "crates/content/tests/golden/c0-java-views.txt"
check "core master with java code" "java=true rust=false" "$core/pt.md"
check "core master meta" "java=true rust=false" "$core/meta.toml"
check "core island file" "java=true rust=false" "content/core/networking/pt.toml"
check "golden + core" "java=true rust=false" $'crates/content/tests/golden/c0-java-views.txt\n'"$core/en.md"
check "i18n.toml runs all" "java=true rust=true" "content/i18n.toml"
check "crates file runs all" "java=true rust=true" "crates/server/src/main.rs"
check "workflow runs all" "java=true rust=true" ".github/workflows/content.yml"
check "content tool + go" "java=true rust=true" $'content/go/a\ncrates/content/src/run/mod.rs'

# Fixtures: a core master that only has Rust, one deleted master, one
# with a variant block.
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
(
  cd "$tmp"
  git init -q .
  git config user.email t@example.com
  git config user.name t
  mkdir -p content/core/i/01-rust content/core/i/02-gone content/core/i/03-text
  # shellcheck disable=SC2016 # backticks are literal Markdown fences

  printf '```rust\nfn main() {}\n```\n' > content/core/i/01-rust/pt.md
  # shellcheck disable=SC2016

  printf '```java\nclass A {}\n```\n' > content/core/i/02-gone/pt.md
  printf 'Just prose.\n' > content/core/i/03-text/pt.md
  git add . && git commit -qm base
  git rm -rq content/core/i/02-gone
  git commit -qm 'delete a master'
)
DIR=$tmp check "core master with rust code only" "java=false rust=true" "content/core/i/01-rust/pt.md"
DIR=$tmp check "core master without code" "java=false rust=false" "content/core/i/03-text/pt.md"
DIR=$tmp check "deleted core master uses base" "java=true rust=false" "content/core/i/02-gone/pt.md"

if [ "$failures" -ne 0 ]; then
  echo "$failures failure(s)"
  exit 1
fi
echo "all passed"
