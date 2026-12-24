+++
title = "Exemplos"
npc = "Mestra Lia"
hello = ["Vamos rodar Ruby."]
after = "Cada saída veio de uma execução."
+++

# Exemplos do executor

- Cada arquivo roda sozinho.

## hello.rb

```ruby
name = "Ana"
cents = 150 + 275
puts "#{name} has #{cents} cents."
p [name, cents]
p Object.new
```

```output
Ana has 425 cents.
["Ana", 425]
#<Object:0x000000012f0a3b10>
```

## nil_error.rb

```ruby
def shout(name)
  name.upcase
end

puts "start"
shout(nil)
```

```output
start
nil_error.rb:2:in 'Object#shout': undefined method 'upcase' for nil (NoMethodError)

  name.upcase
      ^^^^^^^
	from nil_error.rb:6:in '<main>'
```

## broken.rb

```ruby
def total(cents)
  cents.sum
```

```output
ruby: broken.rb:2: syntax errors found (SyntaxError)
> 1 | def total(cents)
    | ^~~ expected an `end` to close the `def` statement
> 2 |   cents.sum
    |            ^ unexpected end-of-input, assuming it is closing the parent top level context
```
