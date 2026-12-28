+++
title = "Unit tests with Minitest"
npc = "Master Firmino Balança"
hello = [
  "Cargo that fails the scales does not go aboard.",
  "Weigh every method before you sail, and in any order.",
]
after = "Good weight. Now, when a test falls, you will know how to make it fall again."

[techniques.ruby-random-test-order]
name = "Tests in random order"
desc = "Minitest shuffles the tests on each run, so a dependency between them shows up."

[techniques.ruby-rerun-with-seed]
name = "Replay a failure with its seed"
desc = "The report's `--seed` line, passed back in `SEED=`, repeats the same order."

[techniques.ruby-plain-object-fake]
name = "A fake made of a plain object"
desc = "A small class that answers the methods used stands in for the real collaborator."
+++

# The first test

- Class, `test_` method and assertion.
- Reading a failure.

## ideia.md

```md
# The first test
- Minitest comes with Ruby as a bundled gem. `require \"minitest/autorun\"` runs the tests when the file ends.
- Tests live in a class that inherits from `Minitest::Test`. Only methods whose name starts with `test_` are tests.
- `assert_equal expected, actual` compares with `==`. The order matters in the failure message.
- In the report, `.` is a test that passed, `F` a failure and `E` an unexpected exception.
- See the Minitest docs, `Minitest::Test` and `Minitest::Assertions`. Compare: the `#[test]` functions in `crates/shared/src/account.rs`.
```

## toll_test.rb

```ruby
require "minitest/autorun"

def toll(tons) = tons > 10 ? 50 : 20

class TollTest < Minitest::Test
  def test_light_boat
    assert_equal 20, toll(4)
  end

  def test_heavy_boat
    assert_equal 50, toll(30)
  end
end
```

```output
Run options: --seed 0

# Running:

..

Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.

2 runs, 2 assertions, 0 failures, 0 errors, 0 skips
```

```notes
7 = "Expected first, actual second."
```

## discount_test.rb

```ruby
require "minitest/autorun"

def discounted(price) = price - 10

class DiscountTest < Minitest::Test
  def test_ten_percent
    assert_equal 180, discounted(200), "10% off 200"
  end
end
```

```output
Run options: --seed 0

# Running:

F

Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.

  1) Failure:
DiscountTest#test_ten_percent [discount_test.rb:7]:
10% off 200.
Expected: 180
  Actual: 190

1 runs, 1 assertions, 1 failures, 0 errors, 0 skips
```

```notes
7 = "The last argument is the message, shown on failure."
```

# Set up and assert

- `setup` and `teardown`.
- Errors, floats and negations.

## ideia.md

```md
# Set up and assert
- `setup` runs before each test, and `teardown` after each one. Each test uses a new object of the class, so `@` variables do not travel from one to another.
- `assert_raises(Class) { ... }` passes if the block raises that class or a subclass, and returns the exception for you to examine.
- Float arithmetic is often not exact: compare with `assert_in_delta expected, actual, slack`.
- Many assertions have a negation: `refute`, `refute_equal`, `refute_nil`, `refute_empty`.
```

## logbook_test.rb

```ruby
require "minitest/autorun"
require "tmpdir"

class LogbookTest < Minitest::Test
  def setup
    @folder = Dir.mktmpdir
    @path = File.join(@folder, "logbook.txt")
    File.write(@path, "docked\n")
  end

  def teardown = FileUtils.remove_entry(@folder)

  def test_one_line
    assert_equal 1, File.readlines(@path).size
    refute_empty File.read(@path)
  end

  def test_missing_file
    assert_raises(Errno::ENOENT) { File.read("#{@path}.old") }
  end

  def test_average
    assert_in_delta 1.1, (1.0 + 1.1 + 1.2) / 3, 0.001
    refute_nil @path
  end
end
```

```output
Run options: --seed 0

# Running:

...

Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.

3 runs, 6 assertions, 0 failures, 0 errors, 0 skips
```

```notes
11 = "Runs even when the test fails."
19 = "The block must raise this error."
```

## incident-average.log

{{quiz:c2-incident-1}}

# Order and seed

- The order is shuffled.
- The seed repeats the shuffle.

## ideia.md

```md
# Order and seed
- Minitest shuffles the order of the tests on each run. The first line of the report, `Run options: --seed N`, keeps the shuffle.
- `SEED=N ruby file_test.rb` repeats the same order, as long as the tests are the same.
- What lives outside the test object, such as constants, global variables, files and `ENV` (`DATABASE_URL`, say), survives from one test to the next.
- The fix is for each test to build what it uses and to undo what it changed outside.
```

## radio_test.rb

```ruby
require "minitest/autorun"

class Radio
  attr_accessor :channel

  def initialize = @channel = 16
end

RADIO = Radio.new

class RadioTest < Minitest::Test
  def test_tunes
    RADIO.channel = 72
    assert_equal 72, RADIO.channel
  end

  def test_default_channel
    assert_equal 16, RADIO.channel
  end
end
```

```output
Run options: --seed 1

# Running:

..

Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.

2 runs, 2 assertions, 0 failures, 0 errors, 0 skips
```

```notes
9 = "One radio for every test."
```

## radio_again_test.rb

```ruby
require "minitest/autorun"

class Radio
  attr_accessor :channel

  def initialize = @channel = 16
end

RADIO = Radio.new

class RadioTest < Minitest::Test
  def test_tunes
    RADIO.channel = 72
    assert_equal 72, RADIO.channel
  end

  def test_default_channel
    assert_equal 16, RADIO.channel
  end
end
```

```output
Run options: --seed 2

# Running:

.F

Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.

  1) Failure:
RadioTest#test_default_channel [radio_again_test.rb:18]:
Expected: 16
  Actual: 72

2 runs, 2 assertions, 1 failures, 0 errors, 0 skips
```

## radio_fresh_test.rb

```ruby
require "minitest/autorun"

class Radio
  attr_accessor :channel

  def initialize = @channel = 16
end

class RadioTest < Minitest::Test
  def setup = @radio = Radio.new

  def test_tunes
    @radio.channel = 72
    assert_equal 72, @radio.channel
  end

  def test_default_channel
    assert_equal 16, @radio.channel
  end
end
```

```output
Run options: --seed 2

# Running:

..

Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.

2 runs, 2 assertions, 0 failures, 0 errors, 0 skips
```

```notes
10 = "Each test gets a new radio."
```

## trap_harbor_test.rb

{{quiz:c3-trap-1}}

## incident-friday.log

{{quiz:c3-incident-1}}

# Fakes without a library

- Duck typing.
- Test your code, not the fake.

## ideia.md

```md
# Fakes without a library
- To test an object that depends on another, receive the collaborator from outside, in `initialize` or as an argument.
- In the test, hand it a **fake**: a plain object that answers the same methods. Ruby asks for no interface and no inheritance.
- A fake may return a fixed value or record the calls it received, for the test to check later.
- Assert on what your code did with the fake's answer.
- `Minitest::Mock`, which checks expected calls, left Minitest 6 for the `minitest-mock` gem.
```

## berth_test.rb

```ruby
require "minitest/autorun"

class Berth
  def initialize(tide) = @tide = tide

  def safe?(draft) = @tide.height > draft
end

class FixedTide
  def initialize(height) = @height = height

  attr_reader :height
end

class BerthTest < Minitest::Test
  def test_low_tide
    refute Berth.new(FixedTide.new(1.5)).safe?(2.0)
  end

  def test_high_tide
    assert Berth.new(FixedTide.new(3.5)).safe?(2.0)
  end
end
```

```output
Run options: --seed 0

# Running:

..

Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.

2 runs, 2 assertions, 0 failures, 0 errors, 0 skips
```

```notes
9 = "A plain object that answers `height`."
```

## incident-rate.log

{{quiz:c4-incident-1}}

# Extra: spec and a single test

- `describe` and `it`.
- Run one by name.

## ideia.md

```md
# Extra: spec and a single test
- Minitest also has a spec syntax: `describe`, `it`, `before` and `after`. Underneath, each `describe` becomes a class and each `it` a test method.
- There, an assertion starts at `_(value)`: `must_equal`, `must_be_empty`, `must_include`, and the `wont_` forms.
- `-n name` runs only the test with that name, and `-n /piece/` every one that matches the regular expression.
- Use it to investigate a failure. In CI, run the whole suite.
```

## crane_test.rb

```ruby
require "minitest/autorun"

describe "crane" do
  before { @load = [] }

  it "starts empty" do
    _(@load).must_be_empty
  end

  it "counts what it lifted" do
    @load.push("barrel", "net")
    _(@load.size).must_equal 2
  end
end
```

```output
Run options: --seed 0

# Running:

..

Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.

2 runs, 3 assertions, 0 failures, 0 errors, 0 skips
```

## one_test.sh

```bash
ruby toll_test.rb -n test_light_boat
ruby toll_test.rb -n /heavy/
```

## incident-count.log

{{quiz:c5-incident-1}}
