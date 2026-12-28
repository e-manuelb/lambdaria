+++
title = "Gems, Bundler and lockfiles"
npc = "Master Violeta Selo"
hello = [
  "Every crate that comes aboard has a number and a seal. So does a gem.",
  "Learn to load the very same cargo on any machine.",
]
after = "Well done. Now you know what came aboard, and how to check it."

[techniques.ruby-commit-lockfile-checksums]
name = "Commit the lockfile, checksums included"
desc = "A committed `Gemfile.lock` fixes the resolved versions, and the checksums verify the file of each gem."

[techniques.ruby-pin-version-file]
name = "Pin Ruby with `.ruby-version`"
desc = "A file in the repository says which Ruby to use on every desk, in CI and on the server."

[techniques.ruby-pessimistic-constraint]
name = "Constrain with `~>`"
desc = "The operator accepts updates inside a range and stops at the next step."

[techniques.ruby-bundle-exec]
name = "Run with `bundle exec`"
desc = "The command runs with the lockfile's versions, not with whatever the machine has."
+++

# What a gem is

- Code, a version and dependencies.
- `require` searches `$LOAD_PATH`.

## ideia.md

```md
# What a gem is
- A gem is a package: Ruby code, a version number and the list of gems it needs.
- `require` looks for the file in the folders of `$LOAD_PATH`, one by one, and loads the first copy it finds. Activating a gem puts its `lib` folder in that list.
- `require` does not read again a file it has already loaded.
- **Default** gems, such as `json`, ship with Ruby and can be required without being in the `Gemfile`.
- **Bundled** gems, such as `minitest`, `bigdecimal` and `logger`, are installed too, but under Bundler they only load if they are part of the bundle. `bigdecimal` became bundled in Ruby 3.4, and `logger` in 4.0.
- See the RubyGems guides, \"What is a gem?\", and the Ruby 4.0 NEWS, \"Stdlib updates\".
```

## loading.rb

```ruby
require "rack"

puts Rack.release
p require("rack")
p $LOADED_FEATURES.grep(%r{/rack\.rb\z}).size
```

```output
3.2.9
false
1
```

```notes
4 = "Already loaded: nothing is read again."
```

## default_and_bundled.rb

```ruby
%w[json bigdecimal].each do |name|
  require name
  puts "#{name}: loaded"
rescue LoadError
  puts "#{name}: not in the bundle"
end
```

```output
json: loaded
bigdecimal: not in the bundle
```

```notes
2 = "This program runs under a Gemfile that only has `rack`."
```

# Gemfile and Gemfile.lock

- The request and the result.
- `~>` bounds the range.

## ideia.md

```md
# Gemfile and Gemfile.lock
- The `Gemfile` is the request: which gems, in which version range. The `Gemfile.lock` is the result: the exact version of each one, dependencies of dependencies included.
- `~> 1.4.2` accepts from 1.4.2 up to, not including, 1.5. `~> 1.4` accepts from 1.4 up to, not including, 2.0: the last number written may grow.
- Groups set apart what only development and tests use. Production can install without them.
- `bundle install` installs what the lockfile says and only resolves what changed in the `Gemfile`. `bundle update` resolves again and may move versions up.
- In a library, prefer `~>` to an exact version: the people who use your gem still get fixes.
- See the Bundler docs, \"Gemfile\" and \"bundle install\". Compare: `Cargo.lock` at the root of Lambdaria plays the same part, and `cargo run -p lambdaria-content --locked`, in `.github/workflows/ci.yml`, refuses a stale lockfile.
```

## Gemfile

```ruby
source "https://rubygems.org"

gem "rack", "~> 3.2"
gem "pg", "~> 1.7"

group :development, :test do
  gem "rspec", "~> 3.13"
end
```

## Gemfile.lock

```text
GEM
  remote: https://rubygems.org/
  specs:
    pg (1.7.1)
    rack (3.2.9)

DEPENDENCIES
  pg (~> 1.7)
  rack (~> 3.2)

# excerpt: rspec and the gems it depends on are left out
```

## constraint.rb

```ruby
rule = Gem::Requirement.new("~> 1.4.2")

["1.4.2", "1.4.9", "1.5.0"].each do |text|
  version = Gem::Version.new(text)
  puts "#{text} #{rule.satisfied_by?(version)}"
end
```

```output
1.4.2 true
1.4.9 true
1.5.0 false
```

```notes
1 = "From 1.4.2 up to, not including, 1.5."
```

## incident-version.log

{{quiz:c2-incident-1}}

# Reproducible installs

- Checksums and platforms.
- `.ruby-version` and `bundle exec`.

## ideia.md

```md
# Reproducible installs
- Commit the `Gemfile.lock` of an application. Without it, each machine resolves the versions on the day it installs.
- Lockfiles created by Bundler 4 carry a `CHECKSUMS` section, with the SHA-256 of each gem. If a downloaded file does not match, the install stops.
- `PLATFORMS` lists the systems the lockfile was resolved for: gems with compiled code differ from one to another. `bundle lock --add-platform` adds one.
- `.ruby-version` names the project's Ruby, and version managers read it. In the `Gemfile`, `ruby file: \".ruby-version\"` makes Bundler refuse another Ruby.
- A bare command, such as `rubocop`, activates the newest version installed on the machine. `bundle exec rubocop` uses the lockfile's one.
- See the Bundler docs, \"bundle lock\", and the RubyGems guides, \"Patterns\".
```

## Gemfile.lock

```text
PLATFORMS
  arm64-darwin
  x86_64-linux

CHECKSUMS
  rack (3.2.9) sha256=8235c1d08f0c461bedcff4413bbeba888173e5b09e1332ae951c98f0ee460dcc
```

## .ruby-version

```text
4.0.10
```

## loaded_version.rb

```ruby
require "rack"

locked = Gem.loaded_specs.fetch("rack")
puts "#{locked.name} #{locked.version}"
p Gem.loaded_specs.key?("rspec-core")
p Bundler.default_gemfile.basename.to_s
```

```output
rack 3.2.9
false
"Gemfile"
```

```notes
3 = "The specification Bundler activated."
5 = "`rspec` is not in this bundle."
```

## trap-checks.rb

{{quiz:c3-trap-1}}

## incident-server.log

{{quiz:c3-incident-1}}

# The supply chain

- A gem is someone else's code.
- Review it before adding it.

## ideia.md

```md
# The supply chain
- A gem runs with the same permissions as your application: it reads environment variables, opens connections, writes files. A native extension runs code at install time already.
- **Typosquatting**: publishing a name almost equal to a known gem's and waiting for a typo.
- Before adding one: check the name letter by letter, who maintains it, the repository, the dependencies and whether it has extensions.
- `bundler-audit` compares the versions in `Gemfile.lock` with a database of published security advisories.
- Read the lockfile diff in review: a new dependency shows up there.
```

## review.rb

```ruby
require "rack"

sheet = Gem.loaded_specs.fetch("rack")
puts "licenses: #{sheet.licenses.join(", ")}"
puts "native extensions: #{sheet.extensions.size}"
puts "dependencies: #{sheet.runtime_dependencies.size}"
```

```output
licenses: MIT
native extensions: 0
dependencies: 0
```

## audit.sh

```bash
gem install bundler-audit
bundle audit check --update
```

## incident-secrets.log

{{quiz:c4-incident-1}}

# Extra: inside a gem

- `.gemspec`, `lib/` and the version.
- Semantic versioning.

## ideia.md

```md
# Extra: inside a gem
- The `.gemspec` describes the gem: name, version, files and dependencies.
- `lib/` is the folder that goes into `$LOAD_PATH`. The version usually lives in a constant, in `version.rb`.
- `add_dependency` applies to whoever installs the gem. `add_development_dependency` only matters to those who work on it.
- Semantic versioning, `MAJOR.MINOR.PATCH`: MAJOR breaks users, MINOR adds without breaking, PATCH fixes. It is a promise by the publisher, not a guarantee.
- A suffix with letters, such as `.pre1`, marks a prerelease, which comes before the final one.
```

## tree.txt

```text
tide/
├── tide.gemspec
├── lib/
│   ├── tide.rb
│   └── tide/
│       └── version.rb
└── test/
    └── tide_test.rb
```

## tide.gemspec

```ruby
require_relative "lib/tide/version"

Gem::Specification.new do |s|
  s.name = "tide"
  s.version = Tide::VERSION
  s.summary = "Tide tables"
  s.authors = ["Harbor crew"]
  s.files = Dir["lib/**/*.rb"]
  s.add_dependency "rack", "~> 3.2"
end
```

## version_order.rb

```ruby
texts = ["1.10.0", "2.0.0", "1.9.3", "2.0.0.pre1"]
puts texts.map { |text| Gem::Version.new(text) }.sort
```

```output
1.9.3
1.10.0
2.0.0.pre1
2.0.0
```

```notes
2 = "Compares number by number, not letter by letter."
```
