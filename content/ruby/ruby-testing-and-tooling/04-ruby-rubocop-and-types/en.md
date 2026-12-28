+++
title = "RuboCop, warnings and types"
npc = "Master Olavo Prumo"
hello = [
  "A plumb line shows what the eye lets pass.",
  "Let the tool point, and you decide what it means.",
]
after = "Straight as a plumb line. Keep the machine reading your code on every change."

[techniques.ruby-lint-cops-in-ci]
name = "Lint cops in CI"
desc = "CI runs RuboCop, so a likely bug it can see stops the change."

[techniques.ruby-warnings-in-ci]
name = "Ruby warnings in CI"
desc = "`ruby -w` shows what the parser suspects, and CI must treat that text as a failure."

[techniques.ruby-shared-rubocop-config]
name = "A shared RuboCop config"
desc = "A committed `.rubocop.yml` settles the style once, for every machine."
+++

# RuboCop and its departments

- Lint, Style, Layout and Metrics.
- Reading an offense report.

## idea.md

```md
# RuboCop and its departments
- RuboCop reads Ruby code without running it and reports **offenses**. Add it to the `Gemfile`, and run `bundle exec rubocop`.
- Each check is a **cop**, grouped in departments. `Lint` points at likely bugs, `Style` at conventions, `Layout` at spacing, and `Metrics` at size.
- A report line reads file, line, column, a severity letter (`C` convention, `W` warning, `E` error), the cop and the message.
- A `Style` offense is a preference the team agreed on. A `Lint` offense deserves a look at what the code does.
- `--only` limits a run to the departments or cops you name, and `--except` leaves them out.
- See the RuboCop docs, "Basic usage" and the `Lint` department. Compare: `cargo clippy --all-targets -- -D warnings` in `.github/workflows/ci.yml`.
```

## harbor.rb

```ruby
def berth_fee(length)
  rate = 4
  spare = 10
  return length*rate
end
```

```output
Inspecting 1 file
W

Offenses:

harbor.rb:3:3: W: [Correctable] Lint/UselessAssignment: Useless assignment to variable - spare.
  spare = 10
  ^^^^^
harbor.rb:4:3: C: [Correctable] Style/RedundantReturn: Redundant return detected.
  return length*rate
  ^^^^^^
harbor.rb:4:16: C: [Correctable] Layout/SpaceAroundOperators: Surrounding space missing for operator *.
  return length*rate
               ^

1 file inspected, 3 offenses detected, 3 offenses autocorrectable
```

```notes
3 = "Assigned and never read."
4 = "`return` and the spacing are conventions."
```

# Configuration and autocorrect

- `.rubocop.yml`.
- Disabling a cop, and `-a`.

## idea.md

```md
# Configuration and autocorrect
- `.rubocop.yml`, committed with the code, holds the choices. `TargetRubyVersion` says which Ruby the code is for, and `NewCops: enable` turns on cops added by upgrades.
- A cop can be switched off in that file with `Enabled: false`. A whole department can be named too. Write a comment saying why.
- A comment `# rubocop:disable Department/Cop` at the end of a line silences it for that line. Name one cop, and give the reason after `--`. On a line of its own, the comment covers what follows, up to `# rubocop:enable`.
- Each inline disable hides that cop for good on that code, so prefer fixing the code.
- `rubocop -a` applies the corrections marked safe, and `-A` also the unsafe ones. Read the diff either way.
- See the RuboCop docs, "Configuration".
```

## .rubocop.yml

```yaml
AllCops:
  TargetRubyVersion: 4.0
  NewCops: enable

# One file per script: the class comment would only repeat the name.
Style/Documentation:
  Enabled: false
Style/FrozenStringLiteralComment:
  Enabled: false
```

## tariff.rb

```ruby
# Every tariff is called with the length and the zone.
def flat_fee(length, zone) # rubocop:disable Lint/UnusedMethodArgument -- shared signature
  length * 3
end
```

```output
Inspecting 1 file
.

1 file inspected, no offenses detected
```

```notes
2 = "One cop, one line, and the reason."
```

## autocorrect.sh

```bash
# Transcript: the harbor.rb of chapter 1, corrected in place.
bundle exec rubocop -a harbor.rb
cat harbor.rb
```

```output
Inspecting 1 file
W

Offenses:

harbor.rb:3:3: W: [Corrected] Lint/UselessAssignment: Useless assignment to variable - spare.
  spare = 10
  ^^^^^
harbor.rb:3:3: W: [Corrected] Lint/Void: Literal 10 used in void context.
  10
  ^^
harbor.rb:4:3: C: [Corrected] Style/RedundantReturn: Redundant return detected.
  return length*rate
  ^^^^^^
harbor.rb:4:16: C: [Corrected] Layout/SpaceAroundOperators: Surrounding space missing for operator *.
  return length*rate
               ^

1 file inspected, 4 offenses detected, 4 offenses corrected
def berth_fee(length)
  rate = 4
  length * rate
end
```

## trap_rates.rb

{{quiz:c2-trap-1}}

# Warnings and the parser

- `ruby -w`.
- What Prism sees.

## idea.md

```md
# Warnings and the parser
- `ruby -w file.rb` turns on warnings. Some come from reading the code: a local that is never used, an ambiguous argument, `=` where `==` was likely meant.
- A warning goes to the error output and does not change the exit status. To stop a CI job, the job itself must look for it.
- Ruby reads code with the Prism parser. `Prism.parse(text)` returns the syntax tree, with its errors and warnings.
- Not every suspicion has a warning: a block parameter that hides an outer local passes `ruby -w`. RuboCop has `Lint/ShadowingOuterLocalVariable` for it, a cop that comes disabled.
- See the Ruby docs, "Prism".
```

## warnings.rb

```ruby
def dock_number(code)
  spare = code + 1 # rubocop:disable Lint/UselessAssignment -- shown to ruby -w
  code * 10
end

size = 3
puts [1, 2].map { |size| size * 2 }.sum
puts size
puts dock_number(4)
```

```output
6
3
40
warnings.rb:2: warning: assigned but unused variable - spare
```

```notes
2 = "Reported by `ruby -w`."
7 = "Hides the outer `size`: no warning from Ruby."
```

## check.rb

```ruby
require "prism"

source = "def total\n  tax = 2\n  10\nend\n"
result = Prism.parse(source)

puts result.success?
puts result.warnings.map(&:message)
```

```output
true
assigned but unused variable - tax
```

```notes
4 = "Parses the text without running it."
```

## incident-discount.log

{{quiz:c3-incident-1}}

# Types as an idea

- RBS signatures.
- What a checker adds.

## idea.md

```md
# Types as an idea
- RBS is a language for describing the types of Ruby code, in `.rbs` files apart from the code.
- `def name: (Integer) -> String` reads: takes an `Integer`, returns a `String`. `String?` is a `String` or `nil`, and `Array[String]` a list of them.
- Ruby runs the program without reading those files. A separate type checker, such as Steep, compares code with signatures.
- Signatures help most at the edges of a service: what a method accepts, returns and may leave as `nil`.
- See the RBS docs on syntax.
```

## tide.rbs

```rbs
class Tide
  def initialize: (Array[Float] heights) -> void
  def highest: () -> Float?
  def label: (Integer hour) -> String
end
```

## runtime.rb

```ruby
# tide.rbs could declare: def crates_for: (Integer) -> Integer
def crates_for(kilos) = kilos / 50

p crates_for(120)
p crates_for(120.0)
```

```output
2
2.4
```

```notes
5 = "A `Float` goes in and comes out: nothing checked."
```

## incident-captain.log

{{quiz:c4-incident-1}}

# Extra: the pipeline

- Lint, tests and audit on every change.
- One config for everyone.

## idea.md

```md
# Extra: the pipeline
- A CI job repeats the same checks on every change: lint, tests, and an audit of the gems.
- `ruby/setup-ruby` reads `.ruby-version`, and `bundler-cache: true` installs from the lockfile.
- In GitHub's default shell, a `run` step stops at its first failing command, and that fails the job.
- `needs` lists the jobs that must succeed before a job starts.
- `bundler-audit` compares the lockfile with published advisories. Add it to the `Gemfile` first.
```

## ci.yml

```yaml
name: ci
on: [push, pull_request]
jobs:
  checks:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: ruby/setup-ruby@v1
        with:
          bundler-cache: true
      - run: bundle exec rubocop
      - run: |
          bundle exec rspec 2> rspec.err
          ! grep "warning:" rspec.err
        env:
          RUBYOPT: -w
      - run: bundle exec bundler-audit check --update
```

```notes
11 = "Exits with a failure when there are offenses."
14 = "Fails the step if a warning was printed."
```

## incident-quotes.log

{{quiz:c5-incident-1}}
