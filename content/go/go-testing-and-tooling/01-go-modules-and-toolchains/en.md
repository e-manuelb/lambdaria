+++
title = "Modules and toolchains"
npc = "Master Tobias Manifest"
hello = [
  "Every project that leaves this harbor carries a manifest. I read it before anything sails.",
  "What you do not write down, somebody else will choose for you.",
]
after = "Manifest stamped. You know what `go.mod` and `go.sum` promise, how a version gets picked and which Go builds your code."

[techniques.commit-go-sum-with-go-mod]
name = "Commit `go.sum` with `go.mod`"
desc = "Both files go into the repository, so every machine checks the same hashes against what it downloads."

[techniques.import-a-new-major-by-its-new-path]
name = "A new major has a new path"
desc = "Version 2 and later put `/v2` in the module path: change the imports on purpose, or stay where you are."

[techniques.scan-dependencies-with-govulncheck]
name = "Scan dependencies with `govulncheck`"
desc = "Run `govulncheck ./...` on a schedule: it reports the known vulnerabilities that your code can reach."
+++

# go.mod, line by line

- A module names itself and its Go.
- `require` lists exact versions.
- Commands edit the file.

## ideia.md

```md
# go.mod, line by line
- `module` is the path that imports of your packages start with.
- `go` is the oldest Go that may build the module.
- `require` names each module and its version; `// indirect` marks one that none of your packages imports.
- `tool` records a program the project runs, such as a code generator. `go tool` starts it.
- `go get` adds or changes a version; `go mod tidy` adds what is missing and drops what is unused.
- See the Go docs, "Go Modules Reference".
- Compare Lambdaria's `Cargo.toml` and `Cargo.lock`, and `crates/content/data/go-examples/`.
- `replace` swaps a module for a folder or another version; only the main module obeys it.
- `exclude` forbids one version, and `retract` lets an author withdraw a release already published.
```

```panel
kind = "table"
title = "Directives of go.mod"
header = [
  "Line",
  "What it says",
]
rows = [
  ["module", "the path of this module"],
  ["go", "the oldest Go that builds it"],
  ["toolchain", "the preferred release"],
  ["require", "a module and its minimum version"],
  ["tool", "a program the project runs"],
  ["replace", "use something else in place of a module"],
  ["exclude", "never pick this version"],
  ["retract", "a release its author withdrew"],
]
```

## go.mod

```text
module example.com/shop

go 1.27.0

require golang.org/x/sync v0.25.0

tool golang.org/x/tools/cmd/stringer

require (
	golang.org/x/mod v0.44.0 // indirect
	golang.org/x/tools v0.54.0 // indirect
)
```

```notes
1 = "Every package of yours starts with this path."
7 = "Run it with `go tool stringer`."
10 = "No package of the shop imports it."
```

## edit_deps.sh

```bash
go get golang.org/x/sync@v0.25.0
go get -tool golang.org/x/tools/cmd/stringer
go mod tidy
```

```notes
1 = "The `@` picks the version."
```

## replace.txt

```text
// go.mod, while you debug a dependency
require example.test/tide v1.6.0

replace example.test/tide => ../tide
```

```notes
4 = "Builds use your folder. Remove it before you commit."
```

# go.sum and build info

- `go.sum` holds hashes.
- A wrong hash stops the build.
- A binary knows its modules.

## ideia.md

```md
# go.sum and build info
- `go.sum` records a hash of each module version's files and of its `go.mod`.
- A download that differs from the recorded hash is refused with `SECURITY ERROR`.
- A hash new to you is checked against the public checksum database, `sum.golang.org`.
- Without the line it needs, a build fails with `missing go.sum entry`.
- `go mod verify` checks that downloaded files were not edited since.
- `runtime/debug.ReadBuildInfo` tells a running program which module versions it was built with.
```

```panel
kind = "table"
title = "Two lines per version in go.sum"
header = [
  "Line ends in",
  "Hash of",
]
rows = [
  ["v1.6.0 h1:...", "every file of the module"],
  ["v1.6.0/go.mod h1:...", "only its go.mod"],
]
caption = "The go.mod alone is enough to choose versions, so some modules have only that line."
```

## build_info.go

```go
package main

import (
	"fmt"
	"runtime/debug"

	"golang.org/x/sync/errgroup"
)

func main() {
	var g errgroup.Group
	g.Go(func() error { return nil })
	fmt.Println("group:", g.Wait())

	info, ok := debug.ReadBuildInfo()
	if !ok {
		return
	}
	for _, dep := range info.Deps {
		fmt.Println(dep.Path, dep.Version)
	}
}
```

```output
group: <nil>
golang.org/x/sync v0.25.0
```

```notes
15 = "Read from the binary itself."
19 = "Only the modules linked into the program."
```

## module_hash.go

```go
package main

import (
	"crypto/sha256"
	"encoding/base64"
	"fmt"
	"maps"
	"slices"
)

func treeHash(files map[string]string) string {
	list := sha256.New()
	for _, name := range slices.Sorted(maps.Keys(files)) {
		sum := sha256.Sum256([]byte(files[name]))
		fmt.Fprintf(list, "%x  %s\n", sum, name)
	}
	return "h1:" + base64.StdEncoding.EncodeToString(list.Sum(nil))
}

func main() {
	files := map[string]string{
		"tide@v1.0.0/go.mod":  "module tide\n",
		"tide@v1.0.0/tide.go": "package tide\n",
	}
	fmt.Println(treeHash(files))

	files["tide@v1.0.0/tide.go"] = "package tide \n"
	fmt.Println(treeHash(files))
}
```

```output
h1:AM2zCROdVtLMWmk5suoshEFTwnJSSfOB5qODwzbz0Zk=
h1:RgeVVaxygYCYIOoq91SVhcHoIsgwDYBaDLfnIeRGUio=
```

```notes
15 = "One hash per file, then one hash of the list."
27 = "One extra space changes everything."
```

## mismatch.txt

```text
verifying example.test/tax@v1.0.0: checksum mismatch
	downloaded: h1:lirFsvBs/QiwWV6um/G/lflY0M08I0vrSir+JZ9BT4g=
	go.sum:     h1:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=

SECURITY ERROR
This download does NOT match an earlier download recorded in go.sum.
```

```notes
3 = "What was trusted before."
```

## ignore_list.txt

{{quiz:c2-trap-1}}

# Choosing a version

- The highest minimum wins.
- Upgrades are asked for.
- A new major is a new path.

## ideia.md

```md
# Choosing a version
- Minimal version selection: the build uses, for each module, the highest version that some `go.mod` in the graph requires.
- A newer release changes nothing until somebody asks for it with `go get`.
- `go list -m -u all` shows what could be upgraded; `go mod why -m` shows why a module is there.
- From v2 on, the path ends in `/v2`, as in `example.test/money/v2`. It is a different module, and both can be in one build.
```

```panel
kind = "table"
title = "Reading a version"
header = [
  "Version",
  "Meaning",
]
rows = [
  ["v1.4.2", "major 1, minor 4, patch 2"],
  ["v0.9.0", "v0: the API may still change"],
  ["v1.5.0-rc.1", "a pre-release, before v1.5.0"],
  ["v0.0.0-20260101120000-abcdef123456", "a commit without a tag"],
  ["v2.0.0+incompatible", "an old tag without /v2 support"],
]
```

## select_versions.go

```go
package main

import (
	"fmt"
	"maps"
	"slices"
)

type need struct {
	module string
	minor  int
}

func main() {
	needs := []need{{"money", 2}, {"money", 3}, {"log", 1}}
	latest := map[string]int{"money": 4, "log": 1}

	chosen := map[string]int{}
	for _, n := range needs {
		chosen[n.module] = max(chosen[n.module], n.minor)
	}
	for _, m := range slices.Sorted(maps.Keys(chosen)) {
		fmt.Printf("%s: use v1.%d (latest v1.%d)\n", m, chosen[m], latest[m])
	}
}
```

```output
log: use v1.1 (latest v1.1)
money: use v1.3 (latest v1.4)
```

```notes
20 = "The highest of the minimums."
23 = "The latest release is only reported."
```

## upgrades.txt

```text
$ go list -m -u all
example.com/shop
example.test/cart v1.0.0
example.test/money v1.3.0 [v1.4.0]
example.test/tax v1.0.0
```

```notes
4 = "Available, not used."
```

## mod_why.txt

```text
$ go mod why -m example.test/tide
# example.test/tide
example.com/shop
example.test/tide
```

```notes
3 = "The chain of imports: your package first, the module asked about last."
```

## incident_major.log

{{quiz:c3-incident-1}}

# Which Go builds it

- `go` is a requirement.
- `toolchain` is a suggestion.
- `GOTOOLCHAIN` decides.

## ideia.md

```md
# Which Go builds it
- The `go` line is a hard minimum: an older Go does not build the module. It also selects the language rules.
- The `toolchain` line names a preferred release, used when it is newer than the one you have.
- With `GOTOOLCHAIN=auto`, the default, the `go` command downloads the needed release and runs it.
- With `GOTOOLCHAIN=local` it only uses the installed one, and stops if that is too old.
- A dependency that needs a newer Go raises the requirement for you too.
```

```panel
kind = "table"
title = "GOTOOLCHAIN"
header = [
  "Value",
  "Which Go runs",
]
rows = [
  ["auto", "the installed one, or a newer one it downloads"],
  ["local", "only the installed one"],
  ["go1.28.0", "exactly that release"],
  ["go1.28.0+auto", "that one, or newer if the module asks"],
]
caption = "`go env GOTOOLCHAIN` shows the value in force."
```

## go.mod

```text
module example.com/shop

go 1.27.0

toolchain go1.27.5
```

```notes
5 = "A machine with 1.27.2 would fetch 1.27.5."
```

## language.go

```go
package main

import (
	"fmt"
	"go/version"
)

func main() {
	for _, have := range []string{"go1.26.9", "go1.27.0", "go1.27.5"} {
		enough := version.Compare(have, "go1.27.0") >= 0
		fmt.Println(have, version.Lang(have), enough)
	}
}
```

```output
go1.26.9 go1.26 false
go1.27.0 go1.27 true
go1.27.5 go1.27 true
```

```notes
10 = "Is this release at least the `go` line?"
11 = "The language version, without the patch."
```

## too_old.txt

```text
$ GOTOOLCHAIN=local go run .
go: go.mod requires go >= 1.28 (running go 1.27.5; GOTOOLCHAIN=local)
```

```notes
2 = "A module asking for a future release."
```

## incident_toolchain.log

{{quiz:c4-incident-1}}

# Extra: workspaces and supply chain

- `go.work` joins local modules.
- `govulncheck` finds known holes.
- A dependency is code you run.

## ideia.md

```md
# Extra: workspaces and supply chain
- `go work init ./app ./lib` writes a `go.work`: local changes in `lib` reach `app` without publishing.
- `govulncheck ./...` reports known vulnerabilities in code that your program can actually call.
- A look-alike path is a classic trap, called typosquatting: read the path before `go get`.
- Modules come through the proxy `proxy.golang.org`; `GOPRIVATE` keeps your own private paths away from it and from the checksum database.
- See the Go docs, "Go Vulnerability Management".
```

```panel
kind = "flow"
title = "Before adding a dependency"
steps = [
  "is it in the standard library?",
  "read the path letter by letter",
  "check who maintains it and since when",
  "`go get` and read the diff of go.mod",
  "`govulncheck ./...`",
]
```

## go.work

```text
go 1.27.5

use (
	./app
	./lib
)
```

```notes
5 = "The folder of a module on your disk."
```

## scan.sh

```bash
go install golang.org/x/vuln/cmd/govulncheck@latest
govulncheck ./...
```

```notes
2 = "Run it in CI and also on a schedule."
```

## incident_vuln.log

{{quiz:c5-incident-1}}
