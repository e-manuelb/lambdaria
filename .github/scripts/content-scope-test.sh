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
key=core/networking/01-how-the-internet-works
# Every track runs its full set (empty master lists).
full="java=true java_masters= rust=true rust_masters= kotlin=true kotlin_masters= python=true python_masters= js-ts=true js-ts_masters= go=true go_masters= csharp=true csharp_masters= php=true php_masters= c-cpp=true c-cpp_masters= ruby=true ruby_masters="
check "empty list (push to main) runs all" "$full" ""
check "java only" "java=true java_masters=java/jvm/01-a rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/java/jvm/01-a/pt.md"
check "rust only" "java=false java_masters= rust=true rust_masters=rust/x/01-a kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/rust/x/01-a/pt.md"
check "java and rust track files run full sets" "java=true java_masters= rust=true rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" $'content/java/a\ncontent/rust/b'
check "java island file runs the full java set" "java=true java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/java/jvm/pt.toml"
check "a workshop exercise is no master" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=true python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/python/workshop/01-ticket-total/start.py"
check "java master + java island file" "java=true java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" $'content/java/jvm/01-a/pt.md\ncontent/java/jvm/pt.toml'
check "two java masters" "java=true java_masters=java/jvm/01-a,java/jvm/02-b rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" $'content/java/jvm/02-b/en.md\ncontent/java/jvm/01-a/pt.md\ncontent/java/jvm/01-a/en.md'
check "kotlin only" "java=false java_masters= rust=false rust_masters= kotlin=true kotlin_masters=kotlin/kotlin-errors/01-a python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/kotlin/kotlin-errors/01-a/pt.md"
check "kotlin island file runs the full kotlin set" "java=false java_masters= rust=false rust_masters= kotlin=true kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/kotlin/kotlin-errors/pt.toml"
check "go only" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=true go_masters=go/go-errors/01-a csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/go/go-errors/01-a/pt.md"
check "go island file runs the full go set" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=true go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/go/go-errors/pt.toml"
check "csharp only" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=true csharp_masters=csharp/csharp-tooling/01-a php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/csharp/csharp-tooling/01-a/pt.md"
check "csharp island file runs the full csharp set" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=true csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/csharp/csharp-tooling/pt.toml"
check "php only" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=true php_masters=php/php-tooling/01-a c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/php/php-tooling/01-a/pt.md"
check "php island file runs the full php set" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=true php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/php/php-tooling/pt.toml"
check "c-cpp only" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=true c-cpp_masters=c-cpp/c-tooling/01-a ruby=false ruby_masters=" "content/c-cpp/c-tooling/01-a/pt.md"
check "c-cpp island file runs the full c-cpp set" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=true c-cpp_masters= ruby=false ruby_masters=" "content/c-cpp/c-tooling/pt.toml"
check "ruby only" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=true ruby_masters=ruby/ruby-tooling/01-a" "content/ruby/ruby-tooling/01-a/pt.md"
check "ruby island file runs the full ruby set" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=true ruby_masters=" "content/ruby/ruby-tooling/pt.toml"
check "python track file runs the full python set" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=true python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/python/a/pt.md"
check "python only" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=true python_masters=python/python-basics/01-a js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/python/python-basics/01-a/pt.md"
check "python island file runs the full python set" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=true python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/python/python-basics/pt.toml"
check "js-ts only" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=true js-ts_masters=js-ts/js-basics/01-a go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/js-ts/js-basics/01-a/pt.md"
check "js-ts island file runs the full js-ts set" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=true js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/js-ts/js-basics/pt.toml"
check "content README" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/README.md"
check "content LICENSE" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/LICENSE"
check "golden only" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "crates/content/tests/golden/c0-java-views.txt"
check "core master with java code" "java=true java_masters=$key rust=true rust_masters=$key kotlin=true kotlin_masters=$key python=true python_masters=$key js-ts=true js-ts_masters=$key go=true go_masters=$key csharp=false csharp_masters= php=true php_masters=$key c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "$core/pt.md"
check "core master meta" "java=true java_masters=$key rust=true rust_masters=$key kotlin=true kotlin_masters=$key python=true python_masters=$key js-ts=true js-ts_masters=$key go=true go_masters=$key csharp=false csharp_masters= php=true php_masters=$key c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "$core/meta.toml"
check "two core masters" "java=true java_masters=$key,core/networking/02-dns-and-hosting rust=true rust_masters=$key,core/networking/02-dns-and-hosting kotlin=true kotlin_masters=$key,core/networking/02-dns-and-hosting python=true python_masters=$key,core/networking/02-dns-and-hosting js-ts=true js-ts_masters=$key,core/networking/02-dns-and-hosting go=true go_masters=$key,core/networking/02-dns-and-hosting csharp=false csharp_masters= php=true php_masters=$key,core/networking/02-dns-and-hosting c-cpp=false c-cpp_masters= ruby=false ruby_masters=" $'content/core/networking/02-dns-and-hosting/pt.md\n'"$core/en.md"
check "core island file runs the full set" "java=true java_masters= rust=true rust_masters= kotlin=true kotlin_masters= python=true python_masters= js-ts=true js-ts_masters= go=true go_masters= csharp=false csharp_masters= php=true php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/networking/pt.toml"
check "core master + island file runs the full set" "java=true java_masters= rust=true rust_masters= kotlin=true kotlin_masters= python=true python_masters= js-ts=true js-ts_masters= go=true go_masters= csharp=false csharp_masters= php=true php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "$core/pt.md"$'\ncontent/core/networking/pt.toml'
check "core root file runs the full java set" "java=true java_masters= rust=true rust_masters= kotlin=true kotlin_masters= python=true python_masters= js-ts=true js-ts_masters= go=true go_masters= csharp=false csharp_masters= php=true php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/pt.toml"
check "golden + core" "java=true java_masters=$key rust=true rust_masters=$key kotlin=true kotlin_masters=$key python=true python_masters=$key js-ts=true js-ts_masters=$key go=true go_masters=$key csharp=false csharp_masters= php=true php_masters=$key c-cpp=false c-cpp_masters= ruby=false ruby_masters=" $'crates/content/tests/golden/c0-java-views.txt\n'"$core/en.md"
check "core master + java master" "java=true java_masters=$key,java/jvm/01-a rust=true rust_masters=$key kotlin=true kotlin_masters=$key python=true python_masters=$key js-ts=true js-ts_masters=$key go=true go_masters=$key csharp=false csharp_masters= php=true php_masters=$key c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "$core/pt.md"$'\ncontent/java/jvm/01-a/pt.md'
check "i18n.toml runs all" "$full" "content/i18n.toml"
check "retired ids run nothing" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/retired-ids.txt"
check "crates file runs all" "$full" "crates/server/src/main.rs"
check "workflow runs all" "$full" ".github/workflows/content.yml"
check "core master + non-content file runs all" "$full" "$core/pt.md"$'\ncrates/server/src/main.rs'
check "content tool + go" "$full" $'content/go/a\ncrates/content/src/run/mod.rs'

# Fixtures: a core master that only has Rust, one deleted master, one
# with a variant block.
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
(
  cd "$tmp"
  git init -q .
  git config user.email t@example.com
  git config user.name t
  mkdir -p content/core/i/01-rust content/core/i/02-gone content/core/i/03-text content/core/i/04-kotlin \
    content/core/i/05-python content/core/i/06-py content/core/i/07-typescript content/core/i/08-js content/core/i/09-go content/core/i/10-csharp content/core/i/11-cs content/core/i/12-php \
    content/core/i/13-c content/core/i/14-cpp content/core/i/15-rb
  # shellcheck disable=SC2016 # backticks are literal Markdown fences

  printf '```rust\nfn main() {}\n```\n' > content/core/i/01-rust/pt.md
  # shellcheck disable=SC2016

  printf '```java\nclass A {}\n```\n' > content/core/i/02-gone/pt.md
  printf 'Just prose.\n' > content/core/i/03-text/pt.md
  # shellcheck disable=SC2016

  printf '```kt\nfun main() {}\n```\n' > content/core/i/04-kotlin/pt.md
  # shellcheck disable=SC2016

  printf '```python name=a.py\nprint(1)\n```\n' > content/core/i/05-python/pt.md
  # shellcheck disable=SC2016

  printf '```py\nprint(1)\n```\n' > content/core/i/06-py/pt.md
  # shellcheck disable=SC2016

  printf '```typescript name=a.ts\nconsole.log(1);\n```\n' > content/core/i/07-typescript/pt.md
  # shellcheck disable=SC2016

  printf '```js\nconsole.log(1);\n```\n' > content/core/i/08-js/pt.md
  # shellcheck disable=SC2016

  printf '```go name=main.go\npackage main\n```\n' > content/core/i/09-go/pt.md
  printf '```csharp name=Main.cs\nConsole.WriteLine(1);\n```\n' > content/core/i/10-csharp/pt.md
  printf '```cs\nConsole.WriteLine(1);\n```\n' > content/core/i/11-cs/pt.md
  printf '```php name=a.php\n<?php echo 1;\n```\n' > content/core/i/12-php/pt.md
  # shellcheck disable=SC2016
  printf '```c name=a.c\nint main(void) { return 0; }\n```\n' > content/core/i/13-c/pt.md
  # shellcheck disable=SC2016
  printf '```c++ name=a.cpp\nint main() {}\n```\n' > content/core/i/14-cpp/pt.md
  # shellcheck disable=SC2016
  printf '```rb name=a.rb\nputs 1\n```\n' > content/core/i/15-rb/pt.md
  git add . && git commit -qm base
  git rm -rq content/core/i/02-gone
  git commit -qm 'delete a master'
)
DIR=$tmp check "core master with rust code only" "java=false java_masters= rust=true rust_masters=core/i/01-rust kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/01-rust/pt.md"
DIR=$tmp check "core master without code" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/03-text/pt.md"
DIR=$tmp check "core master with kotlin code" "java=false java_masters= rust=false rust_masters= kotlin=true kotlin_masters=core/i/04-kotlin python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/04-kotlin/pt.md"
DIR=$tmp check "core master without kotlin code" "java=false java_masters= rust=true rust_masters=core/i/01-rust kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/01-rust/en.md"
DIR=$tmp check "core master with python code" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=true python_masters=core/i/05-python js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/05-python/pt.md"
DIR=$tmp check "core master with py code" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=true python_masters=core/i/06-py js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/06-py/en.md"
DIR=$tmp check "core master without python code" "java=false java_masters= rust=false rust_masters= kotlin=true kotlin_masters=core/i/04-kotlin python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/04-kotlin/pt.md"
DIR=$tmp check "core master with typescript code" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=true js-ts_masters=core/i/07-typescript go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/07-typescript/pt.md"
DIR=$tmp check "core master with js code" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=true js-ts_masters=core/i/08-js go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/08-js/en.md"
DIR=$tmp check "core master without js-ts code" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=true python_masters=core/i/05-python js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/05-python/pt.md"
DIR=$tmp check "core master with go code" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=true go_masters=core/i/09-go csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/09-go/pt.md"
DIR=$tmp check "core master without go code" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=true js-ts_masters=core/i/08-js go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/08-js/pt.md"
DIR=$tmp check "core master with c code" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=true c-cpp_masters=core/i/13-c ruby=false ruby_masters=" "content/core/i/13-c/pt.md"
DIR=$tmp check "core master with c++ code" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=true c-cpp_masters=core/i/14-cpp ruby=false ruby_masters=" "content/core/i/14-cpp/en.md"
DIR=$tmp check "core master with csharp code" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=true csharp_masters=core/i/10-csharp php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/10-csharp/pt.md"
DIR=$tmp check "core master with cs code" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=true csharp_masters=core/i/11-cs php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/11-cs/en.md"
DIR=$tmp check "core master without csharp code" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=true js-ts_masters=core/i/08-js go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/08-js/pt.md"
DIR=$tmp check "core master with php code" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=true php_masters=core/i/12-php c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/12-php/pt.md"
DIR=$tmp check "core master with rb code" "java=false java_masters= rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=true ruby_masters=core/i/15-rb" "content/core/i/15-rb/pt.md"
# The runner warns about a key that names no master and skips it, so a
# deleted master can stay in the list.
DIR=$tmp check "deleted core master uses base" "java=true java_masters=core/i/02-gone rust=false rust_masters= kotlin=false kotlin_masters= python=false python_masters= js-ts=false js-ts_masters= go=false go_masters= csharp=false csharp_masters= php=false php_masters= c-cpp=false c-cpp_masters= ruby=false ruby_masters=" "content/core/i/02-gone/pt.md"

if [ "$failures" -ne 0 ]; then
  echo "$failures failure(s)"
  exit 1
fi
echo "all passed"
