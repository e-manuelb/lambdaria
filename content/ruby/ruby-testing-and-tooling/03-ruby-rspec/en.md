+++
title = "Specs with RSpec"
npc = "Master Dalia Roteiro"
hello = [
  "A good spec reads like the ship's standing orders.",
  "Say what you describe, in which case, and what you expect.",
]
after = "Now your doubles answer only to what the real crew can do."

[techniques.ruby-verifying-double]
name = "Verifying double"
desc = "`instance_double` of a loaded class refuses to stub a method the class does not have."

[techniques.ruby-injected-clock]
name = "Injected clock"
desc = "The code asks a clock it received for the time, and the spec moves that clock."

[techniques.ruby-let-over-instance-variables]
name = "let instead of instance variables"
desc = "A `let` helper builds its value on use, and a misspelled name raises instead of reading `nil`."

[techniques.ruby-aggregate-failures]
name = "Aggregate related checks"
desc = "`aggregate_failures` runs every check in its block and reports all that failed."
+++

# describe, context and it

- Grouping examples by case.
- Reading the report.

## ideia.md

```md
# describe, context and it
- RSpec is a gem of its own: add `rspec` to the `Gemfile`.
- `puts` still works in a spec file, handy to see when a line runs.
- `describe` names what is tested, `context` the case, and `it` one behaviour.
- `expect(actual).to eq(expected)` compares with `==`. `not_to` negates it.
- `--format documentation` prints the names as an outline. Without it, each passing example is a dot and each failure an `F`.
- See the RSpec docs, `rspec-core` and `rspec-expectations`.
```

## ferry_spec.rb

```ruby
def fare(age) = age < 6 ? 0 : 12

RSpec.describe "ferry fare" do
  context "for a small child" do
    it "is free" do
      expect(fare(4)).to eq(0)
    end
  end

  context "for an adult" do
    it "costs twelve" do
      expect(fare(30)).to eq(12)
    end
  end
end
```

```output
ferry fare
  for a small child
    is free
  for an adult
    costs twelve

Finished in 0 seconds (files took 0 seconds to load)
2 examples, 0 failures
```

```notes
4 = "The case."
6 = "Actual on the left, expected inside `eq`."
```

## mooring_spec.rb

```ruby
def rope_length(depth) = depth * 2

RSpec.describe "mooring" do
  it "asks for three times the depth" do
    expect(rope_length(3)).to eq(9)
  end
end
```

```output
F

Failures:

  1) mooring asks for three times the depth
     Failure/Error: expect(rope_length(3)).to eq(9)

       expected: 9
            got: 6

       (compared using ==)
     # ./mooring_spec.rb:5:in 'block (2 levels) in <top (required)>'

Finished in 0 seconds (files took 0 seconds to load)
1 example, 1 failure

Failed examples:

rspec ./mooring_spec.rb:4 # mooring asks for three times the depth
```

## incident-suite.log

{{quiz:c1-incident-1}}

# let, before and matchers

- When each piece runs.
- Matchers that say what you mean.

## ideia.md

```md
# let, before and matchers
- `let(:name) { ... }` defines a helper whose block runs when an example first calls it. `let!` also calls it before each example.
- `before` runs its block before each example, in the order the hooks were declared.
- Prefer `let` to instance variables: a misspelled `@name` is just `nil`, while a misspelled helper raises an error.
- Matchers: `include`, `match` (a regular expression), `have_attributes`, `raise_error(Class)` and `change { ... }.by(n)`.
```

## lazy_spec.rb

```ruby
RSpec.describe "when things are built" do
  let(:chart) { puts "chart built" }
  let!(:compass) { puts "compass built" }
  before { puts "before ran" }

  it "never calls chart" do
    puts "inside the example"
  end
end
```

```output
compass built
before ran
inside the example
.

Finished in 0 seconds (files took 0 seconds to load)
1 example, 0 failures
```

```notes
2 = "Lazy: nobody calls it here."
3 = "Built before the example."
```

## hold_spec.rb

```ruby
Crate = Data.define(:label, :kilos)

RSpec.describe "the hold" do
  let(:hold) { [Crate.new(label: "tea-07", kilos: 30)] }

  it "looks inside collections and strings" do
    expect(%w[net rope]).to include("rope")
    expect(hold.first.label).to match(/\Atea-\d+\z/)
  end

  it "checks several attributes" do
    expect(hold.first).to have_attributes(label: "tea-07", kilos: 30)
  end

  it "watches errors and changes" do
    expect { Integer("ten") }.to raise_error(ArgumentError)
    expect { hold.pop }.to(change { hold.size }.by(-1))
  end
end
```

```output
the hold
  looks inside collections and strings
  checks several attributes
  watches errors and changes

Finished in 0 seconds (files took 0 seconds to load)
3 examples, 0 failures
```

## incident-cart.log

{{quiz:c2-incident-1}}

# Doubles that check

- `double` and `instance_double`.
- `allow` and `expect ... to receive`.

## ideia.md

```md
# Doubles that check
- A double stands in for a collaborator. `double("horn")` accepts whatever you stub on it.
- `instance_double(Horn)` is a verifying double: stubbing a method that `Horn` instances lack fails the example, and so does a wrong number of arguments.
- `allow(x).to receive(:m)` permits the call. `expect(x).to receive(:m)`, set before the action, also fails the example if the call never comes.
- `and_return(value)` chooses the answer.
- See the RSpec docs, `rspec-mocks`, "Verifying doubles".
```

## horn_spec.rb

```ruby
class Horn
  def blow(times) = "toot " * times
end

class Departure
  def initialize(horn) = @horn = horn

  def announce = @horn.sound(2)
end

RSpec.describe Departure do
  it "sounds the horn twice" do
    horn = double("horn")
    expect(horn).to receive(:sound).with(2)
    Departure.new(horn).announce
  end
end
```

```output
.

Finished in 0 seconds (files took 0 seconds to load)
1 example, 0 failures
```

```notes
2 = "`sound` was renamed to `blow`."
13 = "A plain double does not know `Horn`."
```

## verified_horn_spec.rb

```ruby
class Horn
  def blow(times) = "toot " * times
end

class Departure
  def initialize(horn) = @horn = horn

  def announce = @horn.sound(2)
end

RSpec.describe Departure do
  it "sounds the horn twice" do
    horn = instance_double(Horn)
    expect(horn).to receive(:sound).with(2)
    Departure.new(horn).announce
  end
end
```

```output
F

Failures:

  1) Departure sounds the horn twice
     Failure/Error: expect(horn).to receive(:sound).with(2)
       the Horn class does not implement the instance method: sound
     # ./verified_horn_spec.rb:14:in 'block (2 levels) in <top (required)>'

Finished in 0 seconds (files took 0 seconds to load)
1 example, 1 failure

Failed examples:

rspec ./verified_horn_spec.rb:12 # Departure sounds the horn twice
```

```notes
13 = "Now the double is checked against `Horn`."
```

## trap_post_spec.rb

{{quiz:c3-trap-1}}

# Time and flaky specs

- A clock you control.
- Several checks and random order.

## ideia.md

```md
# Time and flaky specs
- A flaky spec passes and fails with the same code. Real time and leftover state are common causes.
- `sleep` and `Time.now` tie the result to how busy the machine is. Pass the clock in, and hand the spec a fake one.
- `aggregate_failures { ... }` keeps going after a failed check and reports each of them.
- Unless configured otherwise, RSpec runs examples in the order they are written. `--order random` shuffles them and prints a seed, and `--seed N` repeats it.
```

## lamp_spec.rb

```ruby
class Lamp
  def initialize(clock: Time)
    @clock = clock
    @lit_at = clock.now
  end

  def burnt_out? = @clock.now - @lit_at >= 3600
end

FakeClock = Struct.new(:now)

RSpec.describe Lamp do
  it "burns for an hour" do
    clock = FakeClock.new(0)
    lamp = Lamp.new(clock: clock)
    clock.now = 3599
    expect(lamp).not_to be_burnt_out
    clock.now = 3600
    expect(lamp).to be_burnt_out
  end
end
```

```output
.

Finished in 0 seconds (files took 0 seconds to load)
1 example, 0 failures
```

```notes
2 = "Production uses `Time`."
16 = "No waiting: the spec sets the time."
19 = "`be_burnt_out` calls `burnt_out?`."
```

## sheet_spec.rb

```ruby
RSpec.describe "vessel sheet" do
  it "is filled in" do
    sheet = { name: "Albatross", masts: 1, flag: "" }
    aggregate_failures do
      expect(sheet[:name]).to eq("Albatross")
      expect(sheet[:masts]).to eq(2)
      expect(sheet[:flag]).not_to be_empty
    end
  end
end
```

```output
F

Failures:

  1) vessel sheet is filled in
     Got 2 failures from failure aggregation block.
     # ./sheet_spec.rb:4:in 'block (2 levels) in <top (required)>'

     1.1) Failure/Error: expect(sheet[:masts]).to eq(2)

            expected: 2
                 got: 1

            (compared using ==)
          # ./sheet_spec.rb:6:in 'block (3 levels) in <top (required)>'

     1.2) Failure/Error: expect(sheet[:flag]).not_to be_empty
            expected `"".empty?` to be falsey, got true
          # ./sheet_spec.rb:7:in 'block (3 levels) in <top (required)>'

Finished in 0 seconds (files took 0 seconds to load)
1 example, 1 failure

Failed examples:

rspec ./sheet_spec.rb:2 # vessel sheet is filled in
```

## incident-expiry.log

{{quiz:c4-incident-1}}

# Extra: requests and shared examples

- `Rack::Test`.
- One set of examples for several cases.

## ideia.md

```md
# Extra: requests and shared examples
- `rack-test` calls a Rack app in the same process, without a server. Include `Rack::Test::Methods` and define `app`.
- `get "/path"` makes the request, and `last_response` holds the answer.
- `shared_examples "name"` stores examples, and `it_behaves_like "name"` runs them where it is written, using the helpers defined there.
```

## gate_spec.rb

```ruby
require "rack/test"

GATE = lambda do |env|
  known = env["PATH_INFO"] == "/tide"
  body = known ? "high" : "unknown"
  [known ? 200 : 404, { "content-type" => "text/plain" }, [body]]
end

RSpec.shared_examples "a text reply" do
  it "says it is plain text" do
    expect(last_response.content_type).to eq("text/plain")
  end
end

RSpec.describe "gate" do
  include Rack::Test::Methods

  def app = GATE

  context "with a known path" do
    before { get "/tide" }

    it_behaves_like "a text reply"

    it "answers 200" do
      expect(last_response.status).to eq(200)
    end
  end

  context "with another path" do
    before { get "/wind" }

    it_behaves_like "a text reply"
  end
end
```

```output
gate
  with a known path
    answers 200
    behaves like a text reply
      says it is plain text
  with another path
    behaves like a text reply
      says it is plain text

Finished in 0 seconds (files took 0 seconds to load)
3 examples, 0 failures
```

```notes
18 = "The app under test."
23 = "Same examples, other request."
```

## incident-gatehouse.log

{{quiz:c5-incident-1}}
