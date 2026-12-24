+++
title = "Exemplos"
npc = "Mestra Lia"
hello = ["Vamos rodar Ruby."]
after = "Cada saída veio de uma execução."
+++

# Exemplos do executor

- Cada arquivo roda sozinho.

## unused.rb

```ruby
def total(cents)
  result = cents.sum
  cents.sum
end

puts total([150, 275])
```

```output
Inspecting 1 file
W

Offenses:

unused.rb:2:3: W: [Correctable] Lint/UselessAssignment: Useless assignment to variable - result.
  result = cents.sum
  ^^^^^^

1 file inspected, 1 offense detected, 1 offense autocorrectable
```

## price_test.rb

```ruby
require "minitest/autorun"

def total(cents) = cents.sum

class TotalTest < Minitest::Test
  def test_adds
    assert_equal(425, total([150, 275]))
  end

  def test_empty_list
    assert_equal(1, total([]))
  end
end
```

```output
Run options: --seed 0

# Running:

F.

Finished in 0.000412s, 4854.0000 runs/s, 4854.0000 assertions/s.

  1) Failure:
TotalTest#test_empty_list [price_test.rb:11]:
Expected: 1
  Actual: 0

2 runs, 2 assertions, 1 failures, 0 errors, 0 skips
```

## price_spec.rb

```ruby
def total(cents) = cents.sum

RSpec.describe "total" do
  it "adds the cents" do
    expect(total([150, 275])).to eq(425)
  end

  it "is one for an empty list" do
    expect(total([])).to eq(1)
  end
end
```

```output
total
  adds the cents
  is one for an empty list (FAILED - 1)

Failures:

  1) total is one for an empty list
     Failure/Error: expect(total([])).to eq(1)

       expected: 1
            got: 0

       (compared using ==)
     # ./price_spec.rb:9:in 'block (2 levels) in <top (required)>'

Finished in 0.00391 seconds (files took 0.0512 seconds to load)
2 examples, 1 failure

Failed examples:

rspec ./price_spec.rb:8 # total is one for an empty list
```
